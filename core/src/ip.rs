//! IPv4/UDP framing for Android's VPN interface, which hands over whole IP
//! packets. Only DNS is routed into the interface, so only UDP is handled.

#[derive(Debug, PartialEq, Eq)]
pub struct Udp4<'a> {
    pub src: [u8; 4],
    pub dst: [u8; 4],
    pub sport: u16,
    pub dport: u16,
    pub payload: &'a [u8],
}

/// Read an IPv4 UDP packet. None for anything else (IPv6, TCP, fragments, junk).
pub fn parse_udp4(pkt: &[u8]) -> Option<Udp4<'_>> {
    if pkt.len() < 28 || pkt[0] >> 4 != 4 || pkt[9] != 17 {
        return None;
    }
    let ihl = ((pkt[0] & 0x0F) as usize) * 4;
    let total = u16::from_be_bytes([pkt[2], pkt[3]]) as usize;
    let frag = u16::from_be_bytes([pkt[6], pkt[7]]) & 0x3FFF;
    if ihl < 20 || frag != 0 || total > pkt.len() || total < ihl + 8 {
        return None;
    }
    let u = &pkt[ihl..total];
    let ulen = u16::from_be_bytes([u[4], u[5]]) as usize;
    if ulen < 8 || ulen > u.len() {
        return None;
    }
    Some(Udp4 {
        src: pkt[12..16].try_into().ok()?,
        dst: pkt[16..20].try_into().ok()?,
        sport: u16::from_be_bytes([u[0], u[1]]),
        dport: u16::from_be_bytes([u[2], u[3]]),
        payload: &u[8..ulen],
    })
}

/// The reply packet: addresses and ports swapped, `payload` inside.
pub fn reply_udp4(request: &Udp4<'_>, payload: &[u8]) -> Vec<u8> {
    let total = 28 + payload.len();
    let mut p = Vec::with_capacity(total);
    p.extend_from_slice(&[0x45, 0]);
    p.extend_from_slice(&(total as u16).to_be_bytes());
    p.extend_from_slice(&[0, 0, 0x40, 0, 64, 17, 0, 0]); // id 0, don't fragment, TTL 64, UDP
    p.extend_from_slice(&request.dst);
    p.extend_from_slice(&request.src);
    let sum = checksum(&p[0..20]);
    p[10..12].copy_from_slice(&sum.to_be_bytes());
    p.extend_from_slice(&request.dport.to_be_bytes());
    p.extend_from_slice(&request.sport.to_be_bytes());
    p.extend_from_slice(&((8 + payload.len()) as u16).to_be_bytes());
    p.extend_from_slice(&[0, 0]); // UDP checksum is optional over IPv4
    p.extend_from_slice(payload);
    p
}

fn checksum(header: &[u8]) -> u16 {
    let mut sum: u32 = header.chunks(2).map(|c| u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)]) as u32).sum();
    while sum > 0xFFFF {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(payload: &[u8]) -> Vec<u8> {
        let r = Udp4 { src: [10, 111, 222, 2], dst: [10, 111, 222, 1], sport: 53, dport: 40000, payload };
        reply_udp4(&r, payload) // a packet from 10.111.222.1:40000 to 10.111.222.2:53
    }

    #[test]
    fn roundtrip_and_valid_checksum() {
        let p = packet(b"hello dns");
        assert_eq!(checksum(&p[0..20]), 0, "header checksum must verify to zero");
        let u = parse_udp4(&p).unwrap();
        assert_eq!((u.src, u.dst, u.sport, u.dport), ([10, 111, 222, 1], [10, 111, 222, 2], 40000, 53));
        assert_eq!(u.payload, b"hello dns");
        let reply = reply_udp4(&u, b"answer");
        let back = parse_udp4(&reply).unwrap();
        assert_eq!((back.src, back.dport, back.payload), ([10, 111, 222, 2], 40000, &b"answer"[..]));
    }

    #[test]
    fn ignores_non_udp_and_junk() {
        let mut p = packet(b"x");
        p[9] = 6; // TCP
        assert!(parse_udp4(&p).is_none());
        assert!(parse_udp4(&[0x60; 40]).is_none()); // IPv6
        assert!(parse_udp4(&[0x45, 0, 0]).is_none());
        let mut f = packet(b"x");
        f[6] = 0x20; // more fragments
        assert!(parse_udp4(&f).is_none());
    }
}
