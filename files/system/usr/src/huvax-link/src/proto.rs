#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use x25519_dalek::PublicKey as X25519PublicKey;

use crate::crypto::{
    derive_session_keys, new_ephemeral, random_bytes_32, verify_sig, AeadChannel, Identity,
    HANDSHAKE_DOMAIN,
};

pub const MAX_FRAME_LEN: usize = 8 * 1024 * 1024;
pub const DISCOVERY_PORT: u16 = 47800;
pub const P2P_PORT: u16 = 47801;
pub const CONTROL_PORT: u16 = 47810;
pub const VOICE_PORT_BASE: u16 = 47820;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BeaconPacket {
    pub magic: String,
    pub number: String,
    pub pubkey_hex: String,
    pub name: String,
    pub tcp_port: u16,
    pub ts: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HandshakeHello {
    pub id_pub_hex: String,
    pub eph_pub_hex: String,
    pub nonce_hex: String,
    pub name: String,
    pub number: String,
    pub sig_hex: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PeerMeta {
    pub pubkey_hex: String,
    pub number: String,
    pub name: String,
    pub addr: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WireMsg {
    Chat {
        id: String,
        from_num: String,
        from_name: String,
        text: String,
        ts: u64,
    },
    RoomChat {
        id: String,
        room_id: String,
        room_name: String,
        from_num: String,
        from_name: String,
        text: String,
        ts: u64,
    },
    RoomInvite {
        room_id: String,
        room_name: String,
        members: Vec<String>,
        from_num: String,
        from_name: String,
    },
    FileStart {
        transfer_id: String,
        name: String,
        size: u64,
        sha256: String,
        from_num: String,
        from_name: String,
    },
    FileChunk {
        transfer_id: String,
        offset: u64,
        data_b64: String,
    },
    FileEnd {
        transfer_id: String,
    },
    FileAck {
        transfer_id: String,
        ok: bool,
        message: String,
    },
    CallInvite {
        call_id: String,
        mode: String,
        from_num: String,
        from_name: String,
        udp_port: u16,
        key_hex: String,
    },
    CallAnswer {
        call_id: String,
        accept: bool,
        udp_port: u16,
    },
    CallEnd {
        call_id: String,
    },
    Ping,
    Pong,
}

pub fn write_raw_frame(stream: &mut TcpStream, data: &[u8]) -> Result<(), String> {
    if data.len() > MAX_FRAME_LEN {
        return Err("frame exceeds max size".to_string());
    }
    let len = (data.len() as u32).to_be_bytes();
    stream.write_all(&len).map_err(|e| e.to_string())?;
    stream.write_all(data).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())
}

pub fn read_raw_frame(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut len_b = [0u8; 4];
    stream.read_exact(&mut len_b).map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(len_b) as usize;
    if len == 0 || len > MAX_FRAME_LEN {
        return Err(format!("invalid frame length: {len}"));
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

pub fn write_encrypted(
    stream: &mut TcpStream,
    chan: &mut AeadChannel,
    msg: &WireMsg,
) -> Result<(), String> {
    let json = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
    let ct = chan.encrypt(&json)?;
    write_raw_frame(stream, &ct)
}

pub fn read_encrypted(stream: &mut TcpStream, chan: &mut AeadChannel) -> Result<WireMsg, String> {
    let ct = read_raw_frame(stream)?;
    let pt = chan.decrypt(&ct)?;
    serde_json::from_slice(&pt).map_err(|e| e.to_string())
}

fn hex_to_32(s: &str) -> Result<[u8; 32], String> {
    let b = hex::decode(s).map_err(|e| e.to_string())?;
    if b.len() != 32 {
        return Err("expected 32-byte hex".to_string());
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&b);
    Ok(out)
}

fn hex_to_64(s: &str) -> Result<[u8; 64], String> {
    let b = hex::decode(s).map_err(|e| e.to_string())?;
    if b.len() != 64 {
        return Err("expected 64-byte hex".to_string());
    }
    let mut out = [0u8; 64];
    out.copy_from_slice(&b);
    Ok(out)
}

pub fn client_handshake(
    stream: &mut TcpStream,
    id: &Identity,
    peer_addr: SocketAddr,
) -> Result<(PeerMeta, AeadChannel), String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let (eph_sec, eph_pub) = new_ephemeral();
    let my_nonce = random_bytes_32();
    let sig = id.sign(&[HANDSHAKE_DOMAIN, b"init", &id.pubkey_bytes, &eph_pub, &my_nonce]);

    let hello = HandshakeHello {
        id_pub_hex: id.pubkey_hex.clone(),
        eph_pub_hex: hex::encode(eph_pub),
        nonce_hex: hex::encode(my_nonce),
        name: id.display_name.clone(),
        number: id.huvax_number.clone(),
        sig_hex: hex::encode(sig),
    };
    let hello_bytes = serde_json::to_vec(&hello).map_err(|e| e.to_string())?;
    write_raw_frame(stream, &hello_bytes)?;

    let resp_bytes = read_raw_frame(stream)?;
    let resp: HandshakeHello = serde_json::from_slice(&resp_bytes).map_err(|e| e.to_string())?;
    let resp_id = hex_to_32(&resp.id_pub_hex)?;
    let resp_eph = hex_to_32(&resp.eph_pub_hex)?;
    let resp_nonce = hex_to_32(&resp.nonce_hex)?;
    let resp_sig = hex_to_64(&resp.sig_hex)?;

    if !verify_sig(
        &resp_id,
        &resp_sig,
        &[HANDSHAKE_DOMAIN, b"resp", &my_nonce, &resp_id, &resp_eph, &resp_nonce],
    ) {
        return Err("responder signature verification failed".to_string());
    }

    let shared = eph_sec.diffie_hellman(&X25519PublicKey::from(resp_eph));
    let (i2r, r2i) = derive_session_keys(
        shared.as_bytes(),
        &id.pubkey_bytes,
        &resp_id,
        &eph_pub,
        &resp_eph,
        &my_nonce,
        &resp_nonce,
    );

    let meta = PeerMeta {
        pubkey_hex: resp.id_pub_hex,
        number: resp.number,
        name: resp.name,
        addr: peer_addr.to_string(),
    };
    Ok((meta, AeadChannel::new(i2r, r2i)))
}

pub fn server_handshake(
    stream: &mut TcpStream,
    id: &Identity,
    peer_addr: SocketAddr,
) -> Result<(PeerMeta, AeadChannel), String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let init_bytes = read_raw_frame(stream)?;
    let init: HandshakeHello = serde_json::from_slice(&init_bytes).map_err(|e| e.to_string())?;
    let init_id = hex_to_32(&init.id_pub_hex)?;
    let init_eph = hex_to_32(&init.eph_pub_hex)?;
    let init_nonce = hex_to_32(&init.nonce_hex)?;
    let init_sig = hex_to_64(&init.sig_hex)?;

    if !verify_sig(
        &init_id,
        &init_sig,
        &[HANDSHAKE_DOMAIN, b"init", &init_id, &init_eph, &init_nonce],
    ) {
        return Err("initiator signature verification failed".to_string());
    }

    let (eph_sec, eph_pub) = new_ephemeral();
    let my_nonce = random_bytes_32();
    let sig = id.sign(&[
        HANDSHAKE_DOMAIN,
        b"resp",
        &init_nonce,
        &id.pubkey_bytes,
        &eph_pub,
        &my_nonce,
    ]);

    let resp = HandshakeHello {
        id_pub_hex: id.pubkey_hex.clone(),
        eph_pub_hex: hex::encode(eph_pub),
        nonce_hex: hex::encode(my_nonce),
        name: id.display_name.clone(),
        number: id.huvax_number.clone(),
        sig_hex: hex::encode(sig),
    };
    let resp_bytes = serde_json::to_vec(&resp).map_err(|e| e.to_string())?;
    write_raw_frame(stream, &resp_bytes)?;

    let shared = eph_sec.diffie_hellman(&X25519PublicKey::from(init_eph));
    let (i2r, r2i) = derive_session_keys(
        shared.as_bytes(),
        &init_id,
        &id.pubkey_bytes,
        &init_eph,
        &eph_pub,
        &init_nonce,
        &my_nonce,
    );

    let meta = PeerMeta {
        pubkey_hex: init.id_pub_hex,
        number: init.number,
        name: init.name,
        addr: peer_addr.to_string(),
    };
    Ok((meta, AeadChannel::new(r2i, i2r)))
}

pub fn sanitize_filename(name: &str) -> String {
    let base = name
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("file.bin");
    let cleaned: String = base
        .chars()
        .filter(|c| !matches!(c, '\0'..='\x1f' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .take(120)
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "received_file.bin".to_string()
    } else {
        cleaned
    }
}
