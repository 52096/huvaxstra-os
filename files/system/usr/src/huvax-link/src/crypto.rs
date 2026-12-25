#![forbid(unsafe_code)]

use std::fs;
use std::path::PathBuf;

use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, Key, KeyInit, Nonce};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret};

pub const HANDSHAKE_DOMAIN: &[u8] = b"huvax-link-v2-handshake";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredIdentity {
    pub secret_hex: String,
    pub display_name: String,
}

#[derive(Clone)]
pub struct Identity {
    pub signing: SigningKey,
    pub pubkey_bytes: [u8; 32],
    pub pubkey_hex: String,
    pub fingerprint: String,
    pub huvax_number: String,
    pub display_name: String,
}

impl Identity {
    pub fn from_signing(signing: SigningKey, display_name: String) -> Self {
        let vk = signing.verifying_key();
        let pubkey_bytes = vk.to_bytes();
        let pubkey_hex = hex::encode(pubkey_bytes);
        let fp_bytes = sha256(&[&pubkey_bytes]);
        let fingerprint = hex::encode(fp_bytes);
        let huvax_number = format_huvax_number(&fp_bytes);
        Self {
            signing,
            pubkey_bytes,
            pubkey_hex,
            fingerprint,
            huvax_number,
            display_name,
        }
    }

    pub fn load_or_create(data_dir: &PathBuf, default_name: &str) -> Self {
        let _ = fs::create_dir_all(data_dir);
        let path = data_dir.join("identity.json");
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(stored) = serde_json::from_str::<StoredIdentity>(&raw) {
                if let Ok(bytes) = hex::decode(&stored.secret_hex) {
                    if bytes.len() == 32 {
                        let mut arr = [0u8; 32];
                        arr.copy_from_slice(&bytes);
                        let signing = SigningKey::from_bytes(&arr);
                        let name = if stored.display_name.trim().is_empty() {
                            default_name.to_string()
                        } else {
                            stored.display_name
                        };
                        return Self::from_signing(signing, name);
                    }
                }
            }
        }
        let mut arr = [0u8; 32];
        OsRng.fill_bytes(&mut arr);
        let signing = SigningKey::from_bytes(&arr);
        let stored = StoredIdentity {
            secret_hex: hex::encode(arr),
            display_name: default_name.to_string(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&stored) {
            let _ = write_private_file(&path, json.as_bytes());
        }
        Self::from_signing(signing, default_name.to_string())
    }

    pub fn save_name(&mut self, data_dir: &PathBuf, new_name: &str) {
        let clean: String = new_name.trim().chars().take(48).collect();
        if clean.is_empty() {
            return;
        }
        self.display_name = clean.clone();
        let stored = StoredIdentity {
            secret_hex: hex::encode(self.signing.to_bytes()),
            display_name: clean,
        };
        if let Ok(json) = serde_json::to_string_pretty(&stored) {
            let _ = write_private_file(&data_dir.join("identity.json"), json.as_bytes());
        }
    }

    pub fn sign(&self, parts: &[&[u8]]) -> [u8; 64] {
        let mut buf = Vec::new();
        for p in parts {
            buf.extend_from_slice(p);
        }
        self.signing.sign(&buf).to_bytes()
    }
}

pub fn format_huvax_number(hash: &[u8; 32]) -> String {
    let a = u16::from_be_bytes([hash[0], hash[1]]) % 10000;
    let b = u16::from_be_bytes([hash[2], hash[3]]) % 10000;
    format!("HX-{a:04}-{b:04}")
}

pub fn number_from_pubkey_hex(pub_hex: &str) -> String {
    let Ok(bytes) = hex::decode(pub_hex) else {
        return "HX-0000-0000".to_string();
    };
    let h = sha256(&[&bytes]);
    format_huvax_number(&h)
}

pub fn verify_sig(pubkey_bytes: &[u8; 32], sig_bytes: &[u8; 64], parts: &[&[u8]]) -> bool {
    let Ok(vk) = VerifyingKey::from_bytes(pubkey_bytes) else {
        return false;
    };
    let sig = Signature::from_bytes(sig_bytes);
    let mut buf = Vec::new();
    for p in parts {
        buf.extend_from_slice(p);
    }
    vk.verify(&buf, &sig).is_ok()
}

pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

pub fn random_bytes_32() -> [u8; 32] {
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    b
}

pub fn new_ephemeral() -> (StaticSecret, [u8; 32]) {
    let bytes = random_bytes_32();
    let sec = StaticSecret::from(bytes);
    let pubk = X25519PublicKey::from(&sec);
    (sec, *pubk.as_bytes())
}

pub fn derive_session_keys(
    shared: &[u8; 32],
    init_id: &[u8; 32],
    resp_id: &[u8; 32],
    init_eph: &[u8; 32],
    resp_eph: &[u8; 32],
    init_nonce: &[u8; 32],
    resp_nonce: &[u8; 32],
) -> ([u8; 32], [u8; 32]) {
    let th = sha256(&[
        HANDSHAKE_DOMAIN,
        init_id,
        resp_id,
        init_eph,
        resp_eph,
        init_nonce,
        resp_nonce,
    ]);
    let i2r = sha256(&[shared, &th, b"i2r"]);
    let r2i = sha256(&[shared, &th, b"r2i"]);
    (i2r, r2i)
}

pub struct AeadChannel {
    send_key: [u8; 32],
    recv_key: [u8; 32],
    send_seq: u64,
    recv_seq: u64,
}

impl AeadChannel {
    pub fn new(send_key: [u8; 32], recv_key: [u8; 32]) -> Self {
        Self {
            send_key,
            recv_key,
            send_seq: 0,
            recv_seq: 0,
        }
    }

    fn make_nonce(seq: u64) -> [u8; 12] {
        let mut n = [0u8; 12];
        n[4..12].copy_from_slice(&seq.to_be_bytes());
        n
    }

    pub fn encrypt(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, String> {
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.send_key));
        let nonce_bytes = Self::make_nonce(self.send_seq);
        let nonce = Nonce::from_slice(&nonce_bytes);
        self.send_seq = self.send_seq.checked_add(1).ok_or("nonce exhausted")?;
        cipher
            .encrypt(nonce, plaintext)
            .map_err(|_| "AEAD encrypt failed".to_string())
    }

    pub fn decrypt(&mut self, ciphertext: &[u8]) -> Result<Vec<u8>, String> {
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.recv_key));
        let nonce_bytes = Self::make_nonce(self.recv_seq);
        let nonce = Nonce::from_slice(&nonce_bytes);
        self.recv_seq = self.recv_seq.checked_add(1).ok_or("nonce exhausted")?;
        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| "AEAD decrypt/auth failed".to_string())
    }
}

/// Encrypt/decrypt standalone UDP voice packets with a monotonic u64 sequence prefix.
pub fn encrypt_udp_packet(key: &[u8; 32], seq: u64, payload: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut n = [0u8; 12];
    n[4..12].copy_from_slice(&seq.to_be_bytes());
    let ct = cipher
        .encrypt(Nonce::from_slice(&n), payload)
        .map_err(|_| "udp encrypt failed".to_string())?;
    let mut out = Vec::with_capacity(8 + ct.len());
    out.extend_from_slice(&seq.to_be_bytes());
    out.extend_from_slice(&ct);
    Ok(out)
}

pub fn decrypt_udp_packet(key: &[u8; 32], pkt: &[u8]) -> Result<(u64, Vec<u8>), String> {
    if pkt.len() < 8 + 16 {
        return Err("udp packet too short".to_string());
    }
    let mut seq_b = [0u8; 8];
    seq_b.copy_from_slice(&pkt[..8]);
    let seq = u64::from_be_bytes(seq_b);
    let mut n = [0u8; 12];
    n[4..12].copy_from_slice(&seq_b);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let pt = cipher
        .decrypt(Nonce::from_slice(&n), &pkt[8..])
        .map_err(|_| "udp decrypt failed".to_string())?;
    Ok((seq, pt))
}

pub fn write_private_file(path: &PathBuf, content: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

// Compact pure-Rust Base64 (no extra dependency)
const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((triple >> 18) & 0x3f) as usize] as char);
        out.push(B64_CHARS[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_CHARS[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_CHARS[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    fn val(b: u8) -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.len() % 4 != 0 {
        return Err("invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    for chunk in bytes.chunks_exact(4) {
        let a = val(chunk[0]).ok_or("bad b64 char")?;
        let b = val(chunk[1]).ok_or("bad b64 char")?;
        let c = if chunk[2] == b'=' {
            0
        } else {
            val(chunk[2]).ok_or("bad b64 char")?
        };
        let d = if chunk[3] == b'=' {
            0
        } else {
            val(chunk[3]).ok_or("bad b64 char")?
        };
        let t = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((t >> 16) & 0xff) as u8);
        if chunk[2] != b'=' {
            out.push(((t >> 8) & 0xff) as u8);
        }
        if chunk[3] != b'=' {
            out.push((t & 0xff) as u8);
        }
    }
    Ok(out)
}
