//! WebSocket framing (RFC 6455) for the persistent PTY daemon: the upgrade
//! handshake (SHA-1 + base64 accept key), a frame codec (text / binary /
//! close / ping / pong, client masking handled), and the attach/detach
//! session loop. A disconnect detaches the reader; the PTY session itself
//! keeps running in the daemon (sessions survive disconnects).

#![allow(dead_code)]

use std::io::{BufRead, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use crate::AppState;

pub const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// The `Sec-WebSocket-Accept` value for a client handshake key.
pub fn accept_key(client_key: &str) -> String {
    crate::api::sha2::base64(&crate::api::sha2::sha1(
        format!("{}{}", client_key, WS_GUID).as_bytes(),
    ))
}

/// The 101 handshake response, ready for the raw socket.
pub fn handshake_response(accept: &str) -> crate::httpd::Response {
    crate::httpd::Response {
        status: 101,
        content_type: "text/plain",
        headers: vec![
            ("upgrade".to_string(), "websocket".to_string()),
            ("connection".to_string(), "Upgrade".to_string()),
            ("sec-websocket-accept".to_string(), accept.to_string()),
        ],
        body: vec![],
        sse: true, // raw stream: no content-length framing
        stream: "ws",
    }
}

/// True when the request asks for a WebSocket upgrade with a key.
pub fn wants_upgrade(req: &crate::httpd::Request) -> bool {
    req.header("upgrade")
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false)
        && req.header("sec-websocket-key").is_some()
}

/// A parsed client frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    Text(Vec<u8>),
    Binary(Vec<u8>),
    Close(u16, String),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
}

fn read_exact(reader: &mut impl Read, n: usize) -> std::io::Result<Vec<u8>> {
    let mut buf = vec![0u8; n];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

/// Read one complete client frame (masked, per RFC 6455 §5.3). Fragmented
/// frames are reassembled into one payload (continuation records appended).
pub fn read_frame(reader: &mut (impl Read + BufRead)) -> std::io::Result<Option<Frame>> {
    let mut payload: Vec<u8> = Vec::new();
    let mut opcode = 0u8;
    loop {
        let h = read_exact(reader, 2)?;
        let fin = h[0] & 0x80 != 0;
        let op = h[0] & 0x0f;
        let masked = h[1] & 0x80 != 0;
        let len7 = (h[1] & 0x7f) as usize;
        let len = match len7 {
            126 => u16::from_be_bytes(read_exact(reader, 2)?.try_into().unwrap()) as usize,
            127 => u64::from_be_bytes(read_exact(reader, 8)?.try_into().unwrap()) as usize,
            n => n,
        };
        if len > 16 * 1024 * 1024 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "frame too large",
            ));
        }
        let mask = if masked {
            read_exact(reader, 4)?.try_into().unwrap()
        } else {
            [0u8; 4]
        };
        let mut data = read_exact(reader, len)?;
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
        match op {
            0x1 | 0x2 => {
                opcode = op;
                payload.extend_from_slice(&data);
            }
            0x0 => payload.extend_from_slice(&data), // continuation
            0x8 => {
                let code = if data.len() >= 2 {
                    u16::from_be_bytes([data[0], data[1]])
                } else {
                    1005
                };
                let reason = String::from_utf8_lossy(data.get(2..).unwrap_or(&[])).into_owned();
                return Ok(Some(Frame::Close(code, reason)));
            }
            0x9 => return Ok(Some(Frame::Ping(data))),
            0xA => return Ok(Some(Frame::Pong(data))),
            _ => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad opcode")),
        }
        if fin {
            break;
        }
    }
    Ok(Some(match opcode {
        0x2 => Frame::Binary(payload),
        _ => Frame::Text(payload),
    }))
}

/// Write one server frame (unmasked, per RFC 6455 §5.1). Generic over the
/// stream so the tests can drive it through an in-memory buffer.
pub fn write_frame(stream: &mut impl Write, frame: &Frame) -> std::io::Result<()> {
    let close_payload: Vec<u8>;
    let (opcode, payload): (u8, &[u8]) = match frame {
        Frame::Text(d) => (0x1, d),
        Frame::Binary(d) => (0x2, d),
        Frame::Close(code, reason) => {
            let mut p = code.to_be_bytes().to_vec();
            p.extend_from_slice(reason.as_bytes());
            close_payload = p;
            (0x8, &close_payload[..])
        }
        Frame::Ping(d) => (0x9, d),
        Frame::Pong(d) => (0xA, d),
    };
    let mut head = vec![0x80u8 | opcode]; // FIN + opcode
    if payload.len() < 126 {
        head.push(payload.len() as u8);
    } else if payload.len() < 65536 {
        head.push(126);
        head.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        head.push(127);
        head.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    stream.write_all(&head)?;
    stream.write_all(payload)?;
    stream.flush()
}

/// The persistent PTY WebSocket session: replay first, then live output
/// frames in, client text frames out to the PTY master; a disconnect (or a
/// close frame) detaches the reader and the daemon session keeps running.
pub fn run_pty_socket(
    writer: &mut TcpStream,
    state: &Arc<AppState>,
    req: &crate::httpd::Request,
) {
    let pty_id = req
        .path
        .split('/')
        .filter(|s| !s.is_empty())
        .nth(2)
        .unwrap_or_default()
        .to_string(); // /api/pty/:ptyID/ws -> ["api","pty",ptyID,"ws"]
    eprintln!("[romacode] ws: attach to {} (stream takeover)", pty_id);
    let from_offset = req
        .query
        .get("replayFrom")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let (reader_id, rx) = match crate::api::ptyd::attach(state, &pty_id, from_offset) {
        Some((id, rx)) => (id, rx),
        None => {
            let _ = write_frame(
                writer,
                &Frame::Text(
                    json_doc(&[
                        ("event", "error"),
                        ("message", &format!("pty not found: {}", pty_id)),
                    ])
                    .into_bytes(),
                ),
            );
            let _ = write_frame(writer, &Frame::Close(1008, "not found".to_string()));
            return;
        }
    };
    // replay frame (what happened while nobody was attached)
    let replay = crate::api::ptyd::replay(state, &pty_id, from_offset);
    eprintln!(
        "[romacode] ws: attached reader {}, replay {} bytes",
        reader_id,
        replay.0.len()
    );
    let _ = write_frame(
        writer,
        &Frame::Text(
            json_doc(&[
                ("event", "replay"),
                ("offset", &replay.1.to_string()),
                ("data", &String::from_utf8_lossy(&replay.0)),
            ])
            .into_bytes(),
        ),
    );
    let mut alive = true;
    // one buffered reader for the whole session: bytes a poll pulled into the
    // buffer but that belong to the next frame must survive the iteration
    let mut client = reader_of(writer);
    while alive {
        // 1) drain daemon output into frames (the receiver lives with the
        // attached client; a disconnect drops it and the session survives)
        loop {
            let chunk = match rx.try_recv() {
                Ok(b) => b,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    alive = false;
                    break;
                }
            };
            if write_frame(
                writer,
                &Frame::Text(
                    json_doc(&[
                        ("event", "output"),
                        ("data", &String::from_utf8_lossy(&chunk)),
                    ])
                    .into_bytes(),
                ),
            )
            .is_err()
            {
                alive = false;
                break;
            }
        }
        // 2) non-blocking-ish read of client frames: one byte of lookahead
        //    via a short poll — a plain read blocks, so we poll the socket
        //    readability through a tiny timeout read on a clone.
        match poll_client(&mut client, &mut alive) {
            Some(frame) => match frame {
                Frame::Text(data) => {
                    let _ = crate::api::ptyd::write_input(state, &pty_id, &data);
                }
                Frame::Binary(data) => {
                    let _ = crate::api::ptyd::write_input(state, &pty_id, &data);
                }
                Frame::Ping(d) => {
                    let _ = write_frame(writer, &Frame::Pong(d));
                }
                Frame::Close(code, reason) => {
                    let _ = write_frame(writer, &Frame::Close(1000, String::new()));
                    alive = false;
                    let _ = (code, reason);
                }
                Frame::Pong(_) => {}
            },
            None => {}
        }
        if !alive {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    let _ = crate::api::ptyd::detach(state, &pty_id, &reader_id);
}

// The writer stream and the buffered reader clone share the same socket; the
// reader is built once per session so buffered bytes survive iterations.
fn reader_of(writer: &mut TcpStream) -> std::io::BufReader<TcpStream> {
    std::io::BufReader::new(writer.try_clone().expect("clone for ws read"))
}

/// Non-blocking client frame poll (public: the browser tunnel and the
/// machine-link session run the same attach loop shape as the pty socket).
/// Returns None when no full frame is ready this cycle (`alive` flipped to
/// false when the client went away). The reader is passed `&mut` on purpose:
/// bytes buffered beyond the frame just parsed belong to the next frame.
pub fn poll_client(reader: &mut std::io::BufReader<TcpStream>, alive: &mut bool) -> Option<Frame> {
    // non-blocking peek: with no bytes ready there is no client frame this
    // cycle (WouldBlock keeps the session attached)
    // non-blocking peek: flip the socket nonblocking, peek the buffer, flip
    // back (each step in its own borrow scope; WouldBlock keeps the session)
    {
        let stream = reader.get_mut();
        let _ = stream.set_nonblocking(true);
    }
    let has_data = match reader.fill_buf() {
        Ok(buf) if !buf.is_empty() => true,
        Ok(_) => false,
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => false,
        Err(_) => {
            *alive = false; // client went away: detach, session survives
            {
                let stream = reader.get_mut();
                let _ = stream.set_nonblocking(false);
            }
            return None;
        }
    };
    {
        let stream = reader.get_mut();
        let _ = stream.set_nonblocking(false);
    }
    if !has_data {
        return None;
    }
    match read_frame(reader) {
        Ok(Some(f)) => Some(f),
        Ok(None) => {
            *alive = false;
            None
        }
        Err(_) => {
            *alive = false;
            None
        }
    }
}

fn json_doc(pairs: &[(&str, &str)]) -> String {
    let inner: Vec<String> = pairs
        .iter()
        .map(|(k, v)| format!("\"{}\":\"{}\"", k, v.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    format!("{{{}}}", inner.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_key_matches_rfc6455() {
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    #[test]
    fn frame_roundtrip_text() {
        // write into a buffer, parse back out
        let mut buf: Vec<u8> = Vec::new();
        let mut fake = FakeStream(&mut buf);
        write_frame(&mut fake, &Frame::Text("hello pty".as_bytes().to_vec())).unwrap();
        let mut reader = std::io::BufReader::new(std::io::Cursor::new(buf));
        assert_eq!(
            read_frame(&mut reader).unwrap(),
            Some(Frame::Text(b"hello pty".to_vec()))
        );
    }

    #[test]
    fn frame_roundtrip_large_masked() {
        // 60_000 fits the 16-bit extended length (126); 70_000 would not
        let payload = vec![b'x'; 60_000];
        let mut raw = vec![0x81u8]; // FIN + text
        raw.push(0x80 | 126); // masked, 16-bit length
        raw.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        let mask = [0x11u8, 0x22, 0x33, 0x44];
        raw.extend_from_slice(&mask);
        for (i, b) in payload.iter().enumerate() {
            raw.push(b ^ mask[i % 4]);
        }
        let mut reader = std::io::BufReader::new(std::io::Cursor::new(raw));
        assert_eq!(read_frame(&mut reader).unwrap(), Some(Frame::Text(payload)));
    }

    /// A `Write` adapter over a Vec so write_frame can be tested without a socket.
    struct FakeStream<'a>(&'a mut Vec<u8>);
    impl std::io::Write for FakeStream<'_> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}
