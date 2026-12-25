#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::UdpSocket;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::crypto::{decrypt_udp_packet, encrypt_udp_packet};

pub struct VoiceSession {
    pub running: Arc<AtomicBool>,
    pub muted: Arc<AtomicBool>,
    recorder: Option<Child>,
    player: Option<Child>,
}

impl VoiceSession {
    pub fn start(local_udp_port: u16, remote_addr: String, key: [u8; 32]) -> Result<Self, String> {
        let sock = UdpSocket::bind(format!("0.0.0.0:{local_udp_port}"))
            .map_err(|e| format!("UDP bind failed on {local_udp_port}: {e}"))?;
        let _ = sock.set_read_timeout(Some(Duration::from_millis(200)));
        let sock_recv = sock.try_clone().map_err(|e| e.to_string())?;

        let running = Arc::new(AtomicBool::new(true));
        let muted = Arc::new(AtomicBool::new(false));

        // Prefer native PipeWire on KDE Plasma 6; fall back cleanly to ALSA
        let mut recorder = spawn_audio_recorder();
        let mut player = spawn_audio_player();

        // Sender thread: read 16kHz mono s16le chunks (640B = 20ms) and send encrypted UDP
        if let Some(ref mut rec) = recorder {
            if let Some(mut stdout) = rec.stdout.take() {
                let run_tx = Arc::clone(&running);
                let mute_tx = Arc::clone(&muted);
                let remote = remote_addr.clone();
                thread::spawn(move || {
                    let mut buf = [0u8; 640];
                    let mut seq: u64 = 0;
                    while run_tx.load(Ordering::Relaxed) {
                        match stdout.read_exact(&mut buf) {
                            Ok(()) => {
                                if mute_tx.load(Ordering::Relaxed) {
                                    continue;
                                }
                                if let Ok(pkt) = encrypt_udp_packet(&key, seq, &buf) {
                                    let _ = sock.send_to(&pkt, &remote);
                                    seq = seq.wrapping_add(1);
                                }
                            }
                            Err(_) => {
                                thread::sleep(Duration::from_millis(20));
                            }
                        }
                    }
                });
            }
        }

        // Receiver thread: decrypt incoming UDP audio frames and feed player stdin
        if let Some(ref mut ply) = player {
            if let Some(mut stdin) = ply.stdin.take() {
                let run_rx = Arc::clone(&running);
                thread::spawn(move || {
                    let mut buf = [0u8; 2048];
                    let mut last_seq: Option<u64> = None;
                    while run_rx.load(Ordering::Relaxed) {
                        match sock_recv.recv_from(&mut buf) {
                            Ok((n, _src)) => {
                                if let Ok((seq, pt)) = decrypt_udp_packet(&key, &buf[..n]) {
                                    if let Some(prev) = last_seq {
                                        if seq <= prev && prev.wrapping_sub(seq) < 10_000 {
                                            continue; // drop replayed/stale packet
                                        }
                                    }
                                    last_seq = Some(seq);
                                    let _ = stdin.write_all(&pt);
                                }
                            }
                            Err(_) => {}
                        }
                    }
                });
            }
        }

        Ok(Self {
            running,
            muted,
            recorder,
            player,
        })
    }

    pub fn set_muted(&self, val: bool) {
        self.muted.store(val, Ordering::Relaxed);
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(mut c) = self.recorder.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(mut c) = self.player.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for VoiceSession {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn audio_backend_name() -> &'static str {
    if which("pw-record") && which("pw-play") {
        "pipewire"
    } else if which("arecord") && which("aplay") {
        "alsa"
    } else {
        "none"
    }
}

fn which(cmd: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|p| p.join(cmd).is_file())
}

fn spawn_audio_recorder() -> Option<Child> {
    if which("pw-record") {
        Command::new("pw-record")
            .args(["--format", "s16", "--rate", "16000", "--channels", "1", "-"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    } else if which("arecord") {
        Command::new("arecord")
            .args(["-q", "-f", "S16_LE", "-r", "16000", "-c", "1", "-t", "raw"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    } else {
        None
    }
}

fn spawn_audio_player() -> Option<Child> {
    if which("pw-play") {
        Command::new("pw-play")
            .args(["--format", "s16", "--rate", "16000", "--channels", "1", "-"])
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    } else if which("aplay") {
        Command::new("aplay")
            .args(["-q", "-f", "S16_LE", "-r", "16000", "-c", "1", "-t", "raw"])
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    } else {
        None
    }
}
