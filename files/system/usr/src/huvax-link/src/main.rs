#![forbid(unsafe_code)]

mod crypto;
mod proto;
mod voice;

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crypto::{
    b64_decode, b64_encode, random_bytes_32, write_private_file, Identity,
};
use proto::{
    client_handshake, read_encrypted, sanitize_filename, server_handshake, write_encrypted,
    BeaconPacket, WireMsg, CONTROL_PORT, DISCOVERY_PORT, P2P_PORT, VOICE_PORT_BASE,
};
use voice::VoiceSession;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PeerInfo {
    number: String,
    name: String,
    pubkey_hex: String,
    addr: String,
    last_seen: u64,
    source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ChatRecord {
    id: String,
    scope: String, // "dm" or "room"
    target: String, // peer number or room id
    from_num: String,
    from_name: String,
    outgoing: bool,
    text: String,
    ts: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RoomInfo {
    room_id: String,
    name: String,
    members: Vec<String>, // peer numbers
    created_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TransferRecord {
    transfer_id: String,
    direction: String, // "send" or "recv"
    peer_num: String,
    peer_name: String,
    filename: String,
    size: u64,
    done: u64,
    sha256: String,
    verified: bool,
    status: String, // "active", "done", "failed"
    saved_path: String,
    ts: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CallState {
    call_id: String,
    peer_num: String,
    peer_name: String,
    peer_ip: String,
    mode: String,   // "voice" or "video"
    status: String, // "ringing_in", "ringing_out", "active"
    local_udp_port: u16,
    remote_udp_port: u16,
    key_hex: String,
    muted: bool,
    started_at: u64,
}

struct IncomingFile {
    file: File,
    path: PathBuf,
    expected_sha: String,
    expected_size: u64,
    received: u64,
    hasher: Sha256,
    transfer_id: String,
    filename: String,
    from_num: String,
    from_name: String,
}

struct NodeState {
    identity: Identity,
    data_dir: PathBuf,
    downloads_dir: PathBuf,
    local_ip: String,
    tcp_port: u16,
    discovery_enabled: bool,
    peers: HashMap<String, PeerInfo>, // keyed by huvax_number
    messages: Vec<ChatRecord>,
    rooms: HashMap<String, RoomInfo>,
    transfers: HashMap<String, TransferRecord>,
    incoming_files: HashMap<String, IncomingFile>,
    active_call: Option<CallState>,
    voice_session: Option<VoiceSession>,
    control_token: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn default_data_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/huvax-link")
}

fn default_downloads_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join("Downloads/HuvaxLink")
}

fn default_display_name() -> String {
    let user = std::env::var("USER").unwrap_or_else(|_| "huvax".to_string());
    let host = fs::read_to_string("/etc/hostname")
        .or_else(|_| fs::read_to_string("/proc/sys/kernel/hostname"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "node".to_string());
    format!("{user}@{host}")
}

fn detect_local_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("1.1.1.1:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
        if sock.connect("10.0.0.1:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn load_or_create_token(data_dir: &Path) -> String {
    let p = data_dir.join("control.token");
    if let Ok(existing) = fs::read_to_string(&p) {
        let t = existing.trim().to_string();
        if t.len() >= 32 {
            return t;
        }
    }
    let tok = hex::encode(random_bytes_32());
    let _ = write_private_file(&p, tok.as_bytes());
    tok
}

fn append_history(data_dir: &Path, rec: &ChatRecord) {
    let _ = fs::create_dir_all(data_dir);
    let path = data_dir.join("history.jsonl");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        if let Ok(line) = serde_json::to_string(rec) {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn load_history(data_dir: &Path) -> Vec<ChatRecord> {
    let path = data_dir.join("history.jsonl");
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut all: Vec<ChatRecord> = raw
        .lines()
        .filter_map(|l| serde_json::from_str::<ChatRecord>(l).ok())
        .collect();
    if all.len() > 500 {
        all = all.split_off(all.len() - 500);
    }
    all
}

fn load_rooms(data_dir: &Path) -> HashMap<String, RoomInfo> {
    let path = data_dir.join("rooms.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_rooms(data_dir: &Path, rooms: &HashMap<String, RoomInfo>) {
    if let Ok(raw) = serde_json::to_string_pretty(rooms) {
        let _ = write_private_file(&data_dir.join("rooms.json"), raw.as_bytes());
    }
}

fn make_invite(id: &Identity, ip: &str, port: u16) -> String {
    format!("huvax://peer/{}@{ip}:{port}", id.pubkey_hex)
}

fn parse_target_addr(state: &NodeState, target: &str) -> Result<SocketAddr, String> {
    let t = target.trim();
    if let Some(rest) = t.strip_prefix("huvax://peer/") {
        if let Some((_pub, addr_s)) = rest.split_once('@') {
            return addr_s.parse::<SocketAddr>().map_err(|e| e.to_string());
        }
    }
    if let Some(peer) = state.peers.get(t) {
        return peer.addr.parse::<SocketAddr>().map_err(|e| e.to_string());
    }
    // Check case-insensitive by display name or number prefix
    for peer in state.peers.values() {
        if peer.number.eq_ignore_ascii_case(t) || peer.name.eq_ignore_ascii_case(t) {
            return peer.addr.parse::<SocketAddr>().map_err(|e| e.to_string());
        }
    }
    if t.contains(':') {
        t.parse::<SocketAddr>().map_err(|e| e.to_string())
    } else {
        format!("{t}:{P2P_PORT}")
            .parse::<SocketAddr>()
            .map_err(|e| e.to_string())
    }
}

fn extract_ip(addr: &str) -> String {
    addr.parse::<SocketAddr>()
        .map(|s| s.ip().to_string())
        .unwrap_or_else(|_| {
            addr.split(':')
                .next()
                .unwrap_or("127.0.0.1")
                .to_string()
        })
}

fn send_wire_one_shot(id: &Identity, addr: SocketAddr, msg: &WireMsg) -> Result<Option<WireMsg>, String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| format!("connect {addr} failed: {e}"))?;
    let (_meta, mut chan) = client_handshake(&mut stream, id, addr)?;
    write_encrypted(&mut stream, &mut chan, msg)?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    Ok(read_encrypted(&mut stream, &mut chan).ok())
}

fn handle_incoming_conn(state: Arc<Mutex<NodeState>>, mut stream: TcpStream, peer_addr: SocketAddr) {
    let id = {
        let st = state.lock().unwrap();
        st.identity.clone()
    };
    let (meta, mut chan) = match server_handshake(&mut stream, &id, peer_addr) {
        Ok(res) => res,
        Err(_) => return,
    };

    // Remember authenticated peer
    {
        let mut st = state.lock().unwrap();
        let entry = st.peers.entry(meta.number.clone()).or_insert_with(|| PeerInfo {
            number: meta.number.clone(),
            name: meta.name.clone(),
            pubkey_hex: meta.pubkey_hex.clone(),
            addr: format!("{}:{}", peer_addr.ip(), P2P_PORT),
            last_seen: now_secs(),
            source: "direct".to_string(),
        });
        entry.name = meta.name.clone();
        entry.pubkey_hex = meta.pubkey_hex.clone();
        entry.last_seen = now_secs();
    }

    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    while let Ok(msg) = read_encrypted(&mut stream, &mut chan) {
        match msg {
            WireMsg::Ping => {
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::Chat {
                id: mid,
                from_num,
                from_name,
                text,
                ts,
            } => {
                let rec = ChatRecord {
                    id: mid,
                    scope: "dm".to_string(),
                    target: from_num.clone(),
                    from_num,
                    from_name,
                    outgoing: false,
                    text,
                    ts,
                };
                let mut st = state.lock().unwrap();
                append_history(&st.data_dir, &rec);
                st.messages.push(rec);
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::RoomInvite {
                room_id,
                room_name,
                members,
                from_num,
                from_name: _,
            } => {
                let mut st = state.lock().unwrap();
                let mut mset = members;
                if !mset.contains(&from_num) {
                    mset.push(from_num);
                }
                let my_num = st.identity.huvax_number.clone();
                if !mset.contains(&my_num) {
                    mset.push(my_num);
                }
                let r = st.rooms.entry(room_id.clone()).or_insert_with(|| RoomInfo {
                    room_id: room_id.clone(),
                    name: room_name.clone(),
                    members: mset.clone(),
                    created_at: now_secs(),
                });
                r.name = room_name;
                for m in mset {
                    if !r.members.contains(&m) {
                        r.members.push(m);
                    }
                }
                let rooms_clone = st.rooms.clone();
                save_rooms(&st.data_dir, &rooms_clone);
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::RoomChat {
                id: mid,
                room_id,
                room_name,
                from_num,
                from_name,
                text,
                ts,
            } => {
                let mut st = state.lock().unwrap();
                if !st.rooms.contains_key(&room_id) {
                    let my_num = st.identity.huvax_number.clone();
                    st.rooms.insert(
                        room_id.clone(),
                        RoomInfo {
                            room_id: room_id.clone(),
                            name: room_name,
                            members: vec![my_num, from_num.clone()],
                            created_at: now_secs(),
                        },
                    );
                    let rc = st.rooms.clone();
                    save_rooms(&st.data_dir, &rc);
                }
                let rec = ChatRecord {
                    id: mid,
                    scope: "room".to_string(),
                    target: room_id,
                    from_num,
                    from_name,
                    outgoing: false,
                    text,
                    ts,
                };
                append_history(&st.data_dir, &rec);
                st.messages.push(rec);
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::FileStart {
                transfer_id,
                name,
                size,
                sha256,
                from_num,
                from_name,
            } => {
                let safe_name = sanitize_filename(&name);
                let mut st = state.lock().unwrap();
                let _ = fs::create_dir_all(&st.downloads_dir);
                let mut dest = st.downloads_dir.join(&safe_name);
                if dest.exists() {
                    let ts = now_secs();
                    dest = st.downloads_dir.join(format!("{ts}_{safe_name}"));
                }
                match File::create(&dest) {
                    Ok(f) => {
                        let rec = TransferRecord {
                            transfer_id: transfer_id.clone(),
                            direction: "recv".to_string(),
                            peer_num: from_num.clone(),
                            peer_name: from_name.clone(),
                            filename: safe_name.clone(),
                            size,
                            done: 0,
                            sha256: sha256.clone(),
                            verified: false,
                            status: "active".to_string(),
                            saved_path: dest.to_string_lossy().into_owned(),
                            ts: now_secs(),
                        };
                        st.transfers.insert(transfer_id.clone(), rec);
                        st.incoming_files.insert(
                            transfer_id,
                            IncomingFile {
                                file: f,
                                path: dest,
                                expected_sha: sha256,
                                expected_size: size,
                                received: 0,
                                hasher: Sha256::new(),
                                transfer_id: String::new(),
                                filename: safe_name,
                                from_num,
                                from_name,
                            },
                        );
                    }
                    Err(e) => {
                        let _ = write_encrypted(
                            &mut stream,
                            &mut chan,
                            &WireMsg::FileAck {
                                transfer_id,
                                ok: false,
                                message: format!("create failed: {e}"),
                            },
                        );
                    }
                }
            }
            WireMsg::FileChunk {
                transfer_id,
                offset: _,
                data_b64,
            } => {
                if let Ok(bytes) = b64_decode(&data_b64) {
                    let mut st = state.lock().unwrap();
                    if let Some(inc) = st.incoming_files.get_mut(&transfer_id) {
                        if inc.file.write_all(&bytes).is_ok() {
                            inc.hasher.update(&bytes);
                            inc.received = inc.received.saturating_add(bytes.len() as u64);
                            let rx = inc.received;
                            if let Some(tr) = st.transfers.get_mut(&transfer_id) {
                                tr.done = rx;
                            }
                        }
                    }
                }
            }
            WireMsg::FileEnd { transfer_id } => {
                let ack = {
                    let mut st = state.lock().unwrap();
                    if let Some(mut inc) = st.incoming_files.remove(&transfer_id) {
                        let _ = inc.file.flush();
                        let got_sha = hex::encode(inc.hasher.finalize());
                        let ok = got_sha == inc.expected_sha && inc.received == inc.expected_size;
                        let saved = inc.path.to_string_lossy().into_owned();
                        if !ok {
                            let _ = fs::remove_file(&inc.path);
                        }
                        if let Some(tr) = st.transfers.get_mut(&transfer_id) {
                            tr.done = inc.received;
                            tr.verified = ok;
                            tr.status = if ok { "done" } else { "failed" }.to_string();
                        }
                        let _ = inc.transfer_id;
                        let _ = inc.filename;
                        let _ = inc.from_num;
                        let _ = inc.from_name;
                        WireMsg::FileAck {
                            transfer_id,
                            ok,
                            message: if ok {
                                format!("saved & verified: {saved}")
                            } else {
                                "SHA-256 verification failed".to_string()
                            },
                        }
                    } else {
                        WireMsg::FileAck {
                            transfer_id,
                            ok: false,
                            message: "unknown transfer".to_string(),
                        }
                    }
                };
                let _ = write_encrypted(&mut stream, &mut chan, &ack);
            }
            WireMsg::CallInvite {
                call_id,
                mode,
                from_num,
                from_name,
                udp_port,
                key_hex,
            } => {
                let mut st = state.lock().unwrap();
                st.active_call = Some(CallState {
                    call_id,
                    peer_num: from_num,
                    peer_name: from_name,
                    peer_ip: peer_addr.ip().to_string(),
                    mode,
                    status: "ringing_in".to_string(),
                    local_udp_port: VOICE_PORT_BASE + 1,
                    remote_udp_port: udp_port,
                    key_hex,
                    muted: false,
                    started_at: now_secs(),
                });
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::CallAnswer {
                call_id,
                accept,
                udp_port,
            } => {
                let mut st = state.lock().unwrap();
                if accept {
                    if let Some(mut cs) = st.active_call.take() {
                        if cs.call_id == call_id {
                            cs.status = "active".to_string();
                            cs.remote_udp_port = udp_port;
                            cs.started_at = now_secs();
                            if let Ok(kb) = hex::decode(&cs.key_hex) {
                                if kb.len() == 32 {
                                    let mut key = [0u8; 32];
                                    key.copy_from_slice(&kb);
                                    let remote = format!("{}:{}", cs.peer_ip, cs.remote_udp_port);
                                    if let Ok(vs) = VoiceSession::start(cs.local_udp_port, remote, key) {
                                        st.voice_session = Some(vs);
                                    }
                                }
                            }
                            st.active_call = Some(cs);
                        }
                    }
                } else {
                    if let Some(mut vs) = st.voice_session.take() {
                        vs.stop();
                    }
                    st.active_call = None;
                }
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            WireMsg::CallEnd { call_id: _ } => {
                let mut st = state.lock().unwrap();
                if let Some(mut vs) = st.voice_session.take() {
                    vs.stop();
                }
                st.active_call = None;
                let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Pong);
            }
            _ => {}
        }
    }
}

fn spawn_discovery_threads(state: Arc<Mutex<NodeState>>) {
    // Broadcaster
    let st_tx = Arc::clone(&state);
    thread::spawn(move || {
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
            return;
        };
        let _ = sock.set_broadcast(true);
        let bcast = format!("255.255.255.255:{DISCOVERY_PORT}");
        loop {
            let pkt = {
                let st = st_tx.lock().unwrap();
                if !st.discovery_enabled {
                    None
                } else {
                    Some(BeaconPacket {
                        magic: "HUVAX-LINK-V2".to_string(),
                        number: st.identity.huvax_number.clone(),
                        pubkey_hex: st.identity.pubkey_hex.clone(),
                        name: st.identity.display_name.clone(),
                        tcp_port: st.tcp_port,
                        ts: now_secs(),
                    })
                }
            };
            if let Some(b) = pkt {
                if let Ok(bytes) = serde_json::to_vec(&b) {
                    let _ = sock.send_to(&bytes, &bcast);
                }
            }
            thread::sleep(Duration::from_secs(3));
        }
    });

    // Listener
    let st_rx = Arc::clone(&state);
    thread::spawn(move || {
        let Ok(sock) = UdpSocket::bind(format!("0.0.0.0:{DISCOVERY_PORT}")) else {
            return;
        };
        let mut buf = [0u8; 2048];
        loop {
            let Ok((n, src)) = sock.recv_from(&mut buf) else {
                thread::sleep(Duration::from_millis(100));
                continue;
            };
            let Ok(b) = serde_json::from_slice::<BeaconPacket>(&buf[..n]) else {
                continue;
            };
            if b.magic != "HUVAX-LINK-V2" {
                continue;
            }
            let mut st = st_rx.lock().unwrap();
            if b.pubkey_hex == st.identity.pubkey_hex {
                continue;
            }
            let addr = format!("{}:{}", src.ip(), b.tcp_port);
            st.peers.insert(
                b.number.clone(),
                PeerInfo {
                    number: b.number,
                    name: b.name,
                    pubkey_hex: b.pubkey_hex,
                    addr,
                    last_seen: now_secs(),
                    source: "lan".to_string(),
                },
            );
        }
    });
}

fn do_send_file(state: Arc<Mutex<NodeState>>, target: &str, file_path: &str) -> Result<serde_json::Value, String> {
    let p = PathBuf::from(file_path);
    let mut f = File::open(&p).map_err(|e| format!("open file failed: {e}"))?;
    let meta = f.metadata().map_err(|e| e.to_string())?;
    let size = meta.len();
    let filename = p
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file.bin".to_string());

    // Precompute SHA-256
    let mut hasher = Sha256::new();
    let mut tmp_buf = [0u8; 65536];
    loop {
        let n = f.read(&mut tmp_buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&tmp_buf[..n]);
    }
    let sha_hex = hex::encode(hasher.finalize());
    drop(f);

    let (id, addr, peer_num, peer_name) = {
        let st = state.lock().unwrap();
        let addr = parse_target_addr(&st, target)?;
        let (pn, pname) = st
            .peers
            .values()
            .find(|p| p.addr == addr.to_string() || p.number == target)
            .map(|p| (p.number.clone(), p.name.clone()))
            .unwrap_or_else(|| (target.to_string(), target.to_string()));
        (st.identity.clone(), addr, pn, pname)
    };

    let transfer_id = hex::encode(&random_bytes_32()[..8]);
    {
        let mut st = state.lock().unwrap();
        st.transfers.insert(
            transfer_id.clone(),
            TransferRecord {
                transfer_id: transfer_id.clone(),
                direction: "send".to_string(),
                peer_num,
                peer_name,
                filename: filename.clone(),
                size,
                done: 0,
                sha256: sha_hex.clone(),
                verified: false,
                status: "active".to_string(),
                saved_path: file_path.to_string(),
                ts: now_secs(),
            },
        );
    }

    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(6))
        .map_err(|e| format!("connect failed: {e}"))?;
    let (_peer, mut chan) = client_handshake(&mut stream, &id, addr)?;
    write_encrypted(
        &mut stream,
        &mut chan,
        &WireMsg::FileStart {
            transfer_id: transfer_id.clone(),
            name: filename,
            size,
            sha256: sha_hex.clone(),
            from_num: id.huvax_number.clone(),
            from_name: id.display_name.clone(),
        },
    )?;

    let mut f2 = File::open(&p).map_err(|e| e.to_string())?;
    let mut offset: u64 = 0;
    let mut chunk_buf = [0u8; 49152]; // 48 KiB raw -> ~64 KiB base64
    loop {
        let n = f2.read(&mut chunk_buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        write_encrypted(
            &mut stream,
            &mut chan,
            &WireMsg::FileChunk {
                transfer_id: transfer_id.clone(),
                offset,
                data_b64: b64_encode(&chunk_buf[..n]),
            },
        )?;
        offset += n as u64;
        let mut st = state.lock().unwrap();
        if let Some(tr) = st.transfers.get_mut(&transfer_id) {
            tr.done = offset;
        }
    }

    write_encrypted(
        &mut stream,
        &mut chan,
        &WireMsg::FileEnd {
            transfer_id: transfer_id.clone(),
        },
    )?;

    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let (ok, msg) = match read_encrypted(&mut stream, &mut chan) {
        Ok(WireMsg::FileAck { ok, message, .. }) => (ok, message),
        _ => (false, "no ack from peer".to_string()),
    };

    let mut st = state.lock().unwrap();
    if let Some(tr) = st.transfers.get_mut(&transfer_id) {
        tr.verified = ok;
        tr.status = if ok { "done" } else { "failed" }.to_string();
    }

    Ok(serde_json::json!({
        "ok": ok,
        "transfer_id": transfer_id,
        "sha256": sha_hex,
        "size": size,
        "message": msg
    }))
}

fn handle_control_cmd(state: Arc<Mutex<NodeState>>, req: serde_json::Value) -> serde_json::Value {
    let cmd = req.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
    match cmd {
        "status" => {
            let st = state.lock().unwrap();
            let now = now_secs();
            let mut peers: Vec<PeerInfo> = st
                .peers
                .values()
                .filter(|p| p.source != "lan" || now.saturating_sub(p.last_seen) < 45)
                .cloned()
                .collect();
            peers.sort_by(|a, b| a.name.cmp(&b.name));
            let mut rooms: Vec<RoomInfo> = st.rooms.values().cloned().collect();
            rooms.sort_by(|a, b| a.name.cmp(&b.name));
            let mut transfers: Vec<TransferRecord> = st.transfers.values().cloned().collect();
            transfers.sort_by(|a, b| b.ts.cmp(&a.ts));
            serde_json::json!({
                "ok": true,
                "number": st.identity.huvax_number,
                "name": st.identity.display_name,
                "pubkey_hex": st.identity.pubkey_hex,
                "fingerprint": st.identity.fingerprint,
                "local_ip": st.local_ip,
                "tcp_port": st.tcp_port,
                "invite": make_invite(&st.identity, &st.local_ip, st.tcp_port),
                "discovery_enabled": st.discovery_enabled,
                "audio_backend": voice::audio_backend_name(),
                "downloads_dir": st.downloads_dir.to_string_lossy(),
                "peers": peers,
                "rooms": rooms,
                "messages": st.messages,
                "transfers": transfers,
                "active_call": st.active_call,
            })
        }
        "set_name" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let mut st = state.lock().unwrap();
            let dd = st.data_dir.clone();
            st.identity.save_name(&dd, name);
            serde_json::json!({ "ok": true, "name": st.identity.display_name })
        }
        "set_discovery" => {
            let on = req.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
            let mut st = state.lock().unwrap();
            st.discovery_enabled = on;
            serde_json::json!({ "ok": true, "discovery_enabled": on })
        }
        "add_peer" => {
            let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("").trim();
            let (id, addr) = {
                let st = state.lock().unwrap();
                match parse_target_addr(&st, target) {
                    Ok(a) => (st.identity.clone(), a),
                    Err(e) => return serde_json::json!({ "ok": false, "error": e }),
                }
            };
            let mut stream = match TcpStream::connect_timeout(&addr, Duration::from_secs(5)) {
                Ok(s) => s,
                Err(e) => return serde_json::json!({ "ok": false, "error": e.to_string() }),
            };
            match client_handshake(&mut stream, &id, addr) {
                Ok((meta, mut chan)) => {
                    let _ = write_encrypted(&mut stream, &mut chan, &WireMsg::Ping);
                    let mut st = state.lock().unwrap();
                    let info = PeerInfo {
                        number: meta.number.clone(),
                        name: meta.name.clone(),
                        pubkey_hex: meta.pubkey_hex,
                        addr: addr.to_string(),
                        last_seen: now_secs(),
                        source: "direct".to_string(),
                    };
                    st.peers.insert(meta.number, info.clone());
                    serde_json::json!({ "ok": true, "peer": info })
                }
                Err(e) => serde_json::json!({ "ok": false, "error": e }),
            }
        }
        "send_chat" => {
            let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let text = req.get("text").and_then(|v| v.as_str()).unwrap_or("").trim();
            if text.is_empty() {
                return serde_json::json!({ "ok": false, "error": "empty message" });
            }
            let (id, addr, peer_num) = {
                let st = state.lock().unwrap();
                let addr = match parse_target_addr(&st, target) {
                    Ok(a) => a,
                    Err(e) => return serde_json::json!({ "ok": false, "error": e }),
                };
                let pn = st
                    .peers
                    .values()
                    .find(|p| p.addr == addr.to_string() || p.number == target)
                    .map(|p| p.number.clone())
                    .unwrap_or_else(|| target.to_string());
                (st.identity.clone(), addr, pn)
            };
            let mid = hex::encode(&random_bytes_32()[..8]);
            let ts = now_secs();
            let msg = WireMsg::Chat {
                id: mid.clone(),
                from_num: id.huvax_number.clone(),
                from_name: id.display_name.clone(),
                text: text.to_string(),
                ts,
            };
            match send_wire_one_shot(&id, addr, &msg) {
                Ok(_) => {
                    let rec = ChatRecord {
                        id: mid,
                        scope: "dm".to_string(),
                        target: peer_num,
                        from_num: id.huvax_number,
                        from_name: id.display_name,
                        outgoing: true,
                        text: text.to_string(),
                        ts,
                    };
                    let mut st = state.lock().unwrap();
                    append_history(&st.data_dir, &rec);
                    st.messages.push(rec.clone());
                    serde_json::json!({ "ok": true, "message": rec })
                }
                Err(e) => serde_json::json!({ "ok": false, "error": e }),
            }
        }
        "send_file" => {
            let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let path = req.get("path").and_then(|v| v.as_str()).unwrap_or("");
            match do_send_file(Arc::clone(&state), target, path) {
                Ok(v) => v,
                Err(e) => serde_json::json!({ "ok": false, "error": e }),
            }
        }
        "room_create" => {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("Huvax Room").trim();
            let members_in: Vec<String> = req
                .get("members")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let room_id = format!(
                "HX-ROOM-{}",
                hex::encode(&random_bytes_32()[..3]).to_uppercase()
            );
            let (id, info, targets) = {
                let mut st = state.lock().unwrap();
                let mut members = vec![st.identity.huvax_number.clone()];
                for m in members_in {
                    if !members.contains(&m) {
                        members.push(m);
                    }
                }
                let info = RoomInfo {
                    room_id: room_id.clone(),
                    name: name.to_string(),
                    members: members.clone(),
                    created_at: now_secs(),
                };
                st.rooms.insert(room_id.clone(), info.clone());
                let rc = st.rooms.clone();
                save_rooms(&st.data_dir, &rc);
                let addrs: Vec<SocketAddr> = members
                    .iter()
                    .filter(|m| **m != st.identity.huvax_number)
                    .filter_map(|m| parse_target_addr(&st, m).ok())
                    .collect();
                (st.identity.clone(), info, addrs)
            };
            let inv = WireMsg::RoomInvite {
                room_id: info.room_id.clone(),
                room_name: info.name.clone(),
                members: info.members.clone(),
                from_num: id.huvax_number.clone(),
                from_name: id.display_name.clone(),
            };
            for addr in targets {
                let _ = send_wire_one_shot(&id, addr, &inv);
            }
            serde_json::json!({ "ok": true, "room": info })
        }
        "room_send" => {
            let room_id = req.get("room_id").and_then(|v| v.as_str()).unwrap_or("");
            let text = req.get("text").and_then(|v| v.as_str()).unwrap_or("").trim();
            if text.is_empty() {
                return serde_json::json!({ "ok": false, "error": "empty message" });
            }
            let (id, room_name, targets) = {
                let st = state.lock().unwrap();
                let Some(room) = st.rooms.get(room_id) else {
                    return serde_json::json!({ "ok": false, "error": "room not found" });
                };
                let addrs: Vec<SocketAddr> = room
                    .members
                    .iter()
                    .filter(|m| **m != st.identity.huvax_number)
                    .filter_map(|m| parse_target_addr(&st, m).ok())
                    .collect();
                (st.identity.clone(), room.name.clone(), addrs)
            };
            let mid = hex::encode(&random_bytes_32()[..8]);
            let ts = now_secs();
            let msg = WireMsg::RoomChat {
                id: mid.clone(),
                room_id: room_id.to_string(),
                room_name,
                from_num: id.huvax_number.clone(),
                from_name: id.display_name.clone(),
                text: text.to_string(),
                ts,
            };
            let mut delivered = 0usize;
            for addr in &targets {
                if send_wire_one_shot(&id, *addr, &msg).is_ok() {
                    delivered += 1;
                }
            }
            let rec = ChatRecord {
                id: mid,
                scope: "room".to_string(),
                target: room_id.to_string(),
                from_num: id.huvax_number,
                from_name: id.display_name,
                outgoing: true,
                text: text.to_string(),
                ts,
            };
            let mut st = state.lock().unwrap();
            append_history(&st.data_dir, &rec);
            st.messages.push(rec);
            serde_json::json!({ "ok": true, "delivered": delivered, "total_peers": targets.len() })
        }
        "call_start" => {
            let target = req.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let mode = req.get("mode").and_then(|v| v.as_str()).unwrap_or("voice");
            let (id, addr, peer_num, peer_name) = {
                let st = state.lock().unwrap();
                let addr = match parse_target_addr(&st, target) {
                    Ok(a) => a,
                    Err(e) => return serde_json::json!({ "ok": false, "error": e }),
                };
                let (pn, pname) = st
                    .peers
                    .values()
                    .find(|p| p.addr == addr.to_string() || p.number == target)
                    .map(|p| (p.number.clone(), p.name.clone()))
                    .unwrap_or_else(|| (target.to_string(), target.to_string()));
                (st.identity.clone(), addr, pn, pname)
            };
            let call_id = hex::encode(&random_bytes_32()[..8]);
            let key_hex = hex::encode(random_bytes_32());
            let invite = WireMsg::CallInvite {
                call_id: call_id.clone(),
                mode: mode.to_string(),
                from_num: id.huvax_number.clone(),
                from_name: id.display_name.clone(),
                udp_port: VOICE_PORT_BASE,
                key_hex: key_hex.clone(),
            };
            match send_wire_one_shot(&id, addr, &invite) {
                Ok(_) => {
                    let cs = CallState {
                        call_id,
                        peer_num,
                        peer_name,
                        peer_ip: extract_ip(&addr.to_string()),
                        mode: mode.to_string(),
                        status: "ringing_out".to_string(),
                        local_udp_port: VOICE_PORT_BASE,
                        remote_udp_port: VOICE_PORT_BASE + 1,
                        key_hex,
                        muted: false,
                        started_at: now_secs(),
                    };
                    let mut st = state.lock().unwrap();
                    st.active_call = Some(cs.clone());
                    serde_json::json!({ "ok": true, "call": cs })
                }
                Err(e) => serde_json::json!({ "ok": false, "error": e }),
            }
        }
        "call_answer" => {
            let accept = req.get("accept").and_then(|v| v.as_bool()).unwrap_or(false);
            let (id, addr_opt, answer_opt) = {
                let mut st = state.lock().unwrap();
                if let Some(mut cs) = st.active_call.take() {
                    let addr = format!("{}:{P2P_PORT}", cs.peer_ip).parse::<SocketAddr>().ok();
                    let ans = WireMsg::CallAnswer {
                        call_id: cs.call_id.clone(),
                        accept,
                        udp_port: cs.local_udp_port,
                    };
                    if accept {
                        cs.status = "active".to_string();
                        cs.started_at = now_secs();
                        if let Ok(kb) = hex::decode(&cs.key_hex) {
                            if kb.len() == 32 {
                                let mut key = [0u8; 32];
                                key.copy_from_slice(&kb);
                                let remote = format!("{}:{}", cs.peer_ip, cs.remote_udp_port);
                                if let Ok(vs) = VoiceSession::start(cs.local_udp_port, remote, key) {
                                    st.voice_session = Some(vs);
                                }
                            }
                        }
                        st.active_call = Some(cs);
                    }
                    (st.identity.clone(), addr, Some(ans))
                } else {
                    (st.identity.clone(), None, None)
                }
            };
            if let (Some(addr), Some(ans)) = (addr_opt, answer_opt) {
                let _ = send_wire_one_shot(&id, addr, &ans);
            }
            serde_json::json!({ "ok": true, "accepted": accept })
        }
        "call_mute" => {
            let muted = req.get("muted").and_then(|v| v.as_bool()).unwrap_or(false);
            let mut st = state.lock().unwrap();
            if let Some(ref vs) = st.voice_session {
                vs.set_muted(muted);
            }
            if let Some(ref mut cs) = st.active_call {
                cs.muted = muted;
            }
            serde_json::json!({ "ok": true, "muted": muted })
        }
        "call_end" => {
            let (id, target_opt, call_id_opt) = {
                let mut st = state.lock().unwrap();
                if let Some(mut vs) = st.voice_session.take() {
                    vs.stop();
                }
                let prev = st.active_call.take();
                let target = prev
                    .as_ref()
                    .and_then(|c| format!("{}:{P2P_PORT}", c.peer_ip).parse::<SocketAddr>().ok());
                let cid = prev.map(|c| c.call_id);
                (st.identity.clone(), target, cid)
            };
            if let (Some(addr), Some(cid)) = (target_opt, call_id_opt) {
                let _ = send_wire_one_shot(&id, addr, &WireMsg::CallEnd { call_id: cid });
            }
            serde_json::json!({ "ok": true })
        }
        _ => serde_json::json!({ "ok": false, "error": format!("unknown cmd: {cmd}") }),
    }
}

fn run_daemon() -> Result<(), String> {
    let data_dir = default_data_dir();
    let downloads_dir = default_downloads_dir();
    let _ = fs::create_dir_all(&data_dir);
    let _ = fs::create_dir_all(&downloads_dir);

    let identity = Identity::load_or_create(&data_dir, &default_display_name());
    let local_ip = detect_local_ip();
    let control_token = load_or_create_token(&data_dir);
    let messages = load_history(&data_dir);
    let rooms = load_rooms(&data_dir);

    println!(
        "Huvax Link v2.0 daemon started\n  Number: {}\n  Name:   {}\n  P2P:    {}:{}\n  API:    127.0.0.1:{}\n  Audio:  {}",
        identity.huvax_number,
        identity.display_name,
        local_ip,
        P2P_PORT,
        CONTROL_PORT,
        voice::audio_backend_name()
    );

    let state = Arc::new(Mutex::new(NodeState {
        identity,
        data_dir,
        downloads_dir,
        local_ip,
        tcp_port: P2P_PORT,
        discovery_enabled: true,
        peers: HashMap::new(),
        messages,
        rooms,
        transfers: HashMap::new(),
        incoming_files: HashMap::new(),
        active_call: None,
        voice_session: None,
        control_token,
    }));

    // Start LAN discovery
    spawn_discovery_threads(Arc::clone(&state));

    // Start P2P listener
    let p2p_listener = TcpListener::bind(format!("0.0.0.0:{P2P_PORT}"))
        .map_err(|e| format!("P2P bind failed on :{P2P_PORT}: {e}"))?;
    let st_p2p = Arc::clone(&state);
    thread::spawn(move || {
        for stream in p2p_listener.incoming() {
            if let Ok(s) = stream {
                if let Ok(addr) = s.peer_addr() {
                    let st_c = Arc::clone(&st_p2p);
                    thread::spawn(move || handle_incoming_conn(st_c, s, addr));
                }
            }
        }
    });

    // Loopback-only authenticated control API (for huvax-link-ui, CLI, huvax-hub)
    let ctl_listener = TcpListener::bind(format!("127.0.0.1:{CONTROL_PORT}"))
        .map_err(|e| format!("Control API bind failed on 127.0.0.1:{CONTROL_PORT}: {e}"))?;

    for conn in ctl_listener.incoming() {
        let Ok(mut stream) = conn else { continue };
        let st_c = Arc::clone(&state);
        thread::spawn(move || {
            let mut reader = BufReader::new(match stream.try_clone() {
                Ok(c) => c,
                Err(_) => return,
            });
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                return;
            }
            let Ok(req) = serde_json::from_str::<serde_json::Value>(&line) else {
                let _ = writeln!(stream, r#"{{"ok":false,"error":"invalid json"}}"#);
                return;
            };
            let expected = {
                let st = st_c.lock().unwrap();
                st.control_token.clone()
            };
            let provided = req.get("token").and_then(|v| v.as_str()).unwrap_or("");
            if provided != expected {
                let _ = writeln!(stream, r#"{{"ok":false,"error":"unauthorized"}}"#);
                return;
            }
            let resp = handle_control_cmd(st_c, req);
            let _ = writeln!(stream, "{resp}");
        });
    }
    Ok(())
}

fn call_daemon(mut payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let data_dir = default_data_dir();
    let token = fs::read_to_string(data_dir.join("control.token"))
        .map(|s| s.trim().to_string())
        .map_err(|_| "daemon not running (start with: huvax-link daemon)".to_string())?;
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("token".to_string(), serde_json::Value::String(token));
    }
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{CONTROL_PORT}").parse().unwrap(),
        Duration::from_secs(2),
    )
    .map_err(|_| "daemon not running (start with: huvax-link daemon)".to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    writeln!(stream, "{payload}").map_err(|e| e.to_string())?;
    let _ = stream.flush();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    serde_json::from_str(&line).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("id");

    let res: Result<(), String> = match sub {
        "daemon" => run_daemon(),
        "id" => {
            let dd = default_data_dir();
            let id = Identity::load_or_create(&dd, &default_display_name());
            let ip = detect_local_ip();
            println!("=== Huvax Link v2.0 Identity ===");
            println!("  Huvax Number: {}", id.huvax_number);
            println!("  Display Name: {}", id.display_name);
            println!("  Fingerprint:  {}", id.fingerprint);
            println!("  LAN Address:  {ip}:{P2P_PORT}");
            println!("  Invite Code:  {}", make_invite(&id, &ip, P2P_PORT));
            println!("  Audio Engine: {}", voice::audio_backend_name());
            Ok(())
        }
        "status" => call_daemon(serde_json::json!({ "cmd": "status" })).map(|v| {
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        }),
        "peers" => call_daemon(serde_json::json!({ "cmd": "status" })).map(|v| {
            if let Some(arr) = v.get("peers").and_then(|x| x.as_array()) {
                if arr.is_empty() {
                    println!("No peers discovered yet. Start another Huvax Link node on your LAN or add by IP.");
                } else {
                    for p in arr {
                        println!(
                            "  {}  |  {}  |  {} ({})",
                            p.get("number").and_then(|x| x.as_str()).unwrap_or(""),
                            p.get("name").and_then(|x| x.as_str()).unwrap_or(""),
                            p.get("addr").and_then(|x| x.as_str()).unwrap_or(""),
                            p.get("source").and_then(|x| x.as_str()).unwrap_or("")
                        );
                    }
                }
            }
        }),
        "send" if args.len() >= 4 => {
            let target = &args[2];
            let text = args[3..].join(" ");
            call_daemon(serde_json::json!({ "cmd": "send_chat", "target": target, "text": text }))
                .map(|v| println!("{v}"))
        }
        "send-file" if args.len() >= 4 => {
            let target = &args[2];
            let path = &args[3];
            call_daemon(serde_json::json!({ "cmd": "send_file", "target": target, "path": path }))
                .map(|v| println!("{v}"))
        }
        "room-create" if args.len() >= 3 => {
            let name = args[2..].join(" ");
            call_daemon(serde_json::json!({ "cmd": "room_create", "name": name }))
                .map(|v| println!("{v}"))
        }
        "room-send" if args.len() >= 4 => {
            let rid = &args[2];
            let text = args[3..].join(" ");
            call_daemon(serde_json::json!({ "cmd": "room_send", "room_id": rid, "text": text }))
                .map(|v| println!("{v}"))
        }
        "call" if args.len() >= 3 => {
            let target = &args[2];
            let mode = args.get(3).map(|s| s.as_str()).unwrap_or("voice");
            call_daemon(serde_json::json!({ "cmd": "call_start", "target": target, "mode": mode }))
                .map(|v| println!("{v}"))
        }
        "doctor" => {
            println!("=== Huvax Link Diagnostics ===");
            println!("  Identity dir:  {}", default_data_dir().display());
            println!("  Downloads dir: {}", default_downloads_dir().display());
            println!("  Local IP:      {}", detect_local_ip());
            println!("  Audio backend: {}", voice::audio_backend_name());
            println!("  Ports:         UDP {DISCOVERY_PORT} (LAN discovery), TCP {P2P_PORT} (E2EE P2P), UDP {VOICE_PORT_BASE}-{} (Voice)", VOICE_PORT_BASE + 1);
            println!("  Cipher suite:  Ed25519 + X25519 + ChaCha20-Poly1305 + SHA-256");
            println!("  Firewall tip:  sudo firewall-cmd --add-port={DISCOVERY_PORT}/udp --add-port={P2P_PORT}/tcp --add-port={VOICE_PORT_BASE}-{}/udp --permanent && sudo firewall-cmd --reload", VOICE_PORT_BASE + 1);
            Ok(())
        }
        _ => {
            println!("Huvax Link v2.0 — Serverless Encrypted P2P Suite");
            println!("Usage:");
            println!("  huvax-link id                          Show your Huvax Number & invite code");
            println!("  huvax-link daemon                      Run background P2P node");
            println!("  huvax-link peers                       List LAN & connected peers");
            println!("  huvax-link send <peer|ip> <message>    Send encrypted chat message");
            println!("  huvax-link send-file <peer|ip> <file>  Send SHA-256 verified file");
            println!("  huvax-link room-create <name>          Create serverless mesh room");
            println!("  huvax-link room-send <room_id> <msg>   Send message to room mesh");
            println!("  huvax-link call <peer|ip> [voice|video] Start encrypted call");
            println!("  huvax-link status                      Print daemon JSON state");
            println!("  huvax-link doctor                      Check audio, IP, and firewall ports");
            Ok(())
        }
    };

    if let Err(e) = res {
        eprintln!("ERROR: {e}");
        std::process::exit(1);
    }
}
