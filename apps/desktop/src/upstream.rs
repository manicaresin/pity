//! Ask a real resolver. Tries each upstream in order; first good answer wins.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

const UDP_WAIT: Duration = Duration::from_millis(1500);
const TCP_WAIT: Duration = Duration::from_secs(4);

/// UDP first for UDP clients. TCP clients (large answers) try TCP first and
/// fall back to UDP, because some networks block TCP port 53.
pub fn ask(upstreams: &[SocketAddr], query: &[u8], tcp: bool) -> Option<Vec<u8>> {
    let via_tcp = || upstreams.iter().find_map(|up| ask_tcp(*up, query));
    let via_udp = || upstreams.iter().find_map(|up| ask_udp(*up, query));
    if tcp {
        via_tcp().or_else(via_udp)
    } else {
        via_udp()
    }
}

/// A reply counts only if it comes from the server we asked and carries our id.
fn is_reply_to(query: &[u8], reply: &[u8]) -> bool {
    reply.len() >= 12 && reply[0..2] == query[0..2] && reply[2] & 0x80 != 0
}

fn ask_udp(up: SocketAddr, query: &[u8]) -> Option<Vec<u8>> {
    let bind: SocketAddr = if up.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }.parse().ok()?;
    let sock = UdpSocket::bind(bind).ok()?;
    sock.connect(up).ok()?; // the kernel now drops datagrams from anyone else
    sock.send(query).ok()?;
    let deadline = Instant::now() + UDP_WAIT;
    let mut buf = [0u8; 4096];
    loop {
        let left = deadline.checked_duration_since(Instant::now())?;
        sock.set_read_timeout(Some(left.max(Duration::from_millis(1)))).ok()?;
        let n = sock.recv(&mut buf).ok()?;
        if is_reply_to(query, &buf[..n]) {
            return Some(buf[..n].to_vec());
        }
    }
}

fn ask_tcp(up: SocketAddr, query: &[u8]) -> Option<Vec<u8>> {
    let mut s = TcpStream::connect_timeout(&up, TCP_WAIT).ok()?;
    s.set_read_timeout(Some(TCP_WAIT)).ok()?;
    s.set_write_timeout(Some(TCP_WAIT)).ok()?;
    let mut msg = Vec::with_capacity(query.len() + 2);
    msg.extend_from_slice(&(query.len() as u16).to_be_bytes());
    msg.extend_from_slice(query);
    s.write_all(&msg).ok()?;
    let reply = read_frame(&mut s).ok()??;
    is_reply_to(query, &reply).then_some(reply)
}

/// One length-prefixed DNS message from a TCP stream. Ok(None) on clean EOF.
pub fn read_frame(s: &mut impl Read) -> std::io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 2];
    match s.read_exact(&mut len) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let mut buf = vec![0u8; u16::from_be_bytes(len) as usize];
    s.read_exact(&mut buf)?;
    Ok(Some(buf))
}
