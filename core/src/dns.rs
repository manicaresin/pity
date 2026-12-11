//! Minimal DNS wire handling: read the name in a query, write a blocking
//! answer. Every platform layer (Android VpnService, Apple network
//! extensions, Windows/macOS/Linux local resolver) feeds raw packets here,
//! so the rules live in one place.

use crate::blocklist::{Blocklist, Verdict};

pub const TYPE_A: u16 = 1;
pub const TYPE_AAAA: u16 = 28;

#[derive(Debug, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    pub qtype: u16,
    /// Byte offset just past the question section.
    end: usize,
}

/// Parse the first question of a standard query. Returns None for anything
/// malformed; the caller then forwards nothing and drops the packet.
pub fn parse_query(pkt: &[u8]) -> Option<Question> {
    if pkt.len() < 12 || pkt[2] & 0x80 != 0 {
        return None; // too short, or already a response
    }
    let qdcount = u16::from_be_bytes([pkt[4], pkt[5]]);
    if qdcount == 0 {
        return None;
    }
    let mut i = 12;
    let mut labels: Vec<String> = Vec::new();
    loop {
        let len = *pkt.get(i)? as usize;
        if len == 0 {
            i += 1;
            break;
        }
        if len > 63 {
            return None; // compression pointers do not appear in queries we accept
        }
        let label = pkt.get(i + 1..i + 1 + len)?;
        labels.push(String::from_utf8_lossy(label).to_ascii_lowercase());
        i += 1 + len;
        if i > 12 + 255 {
            return None;
        }
    }
    let qtype = u16::from_be_bytes([*pkt.get(i)?, *pkt.get(i + 1)?]);
    pkt.get(i + 3)?; // qclass present
    Some(Question { name: labels.join("."), qtype, end: i + 4 })
}

/// Build a reply that blocks: 0.0.0.0 for A, :: for AAAA, empty for other
/// types, or NXDOMAIN when asked.
pub fn block_reply(query: &[u8], q: &Question, nxdomain: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(q.end + 28);
    out.extend_from_slice(&query[0..2]); // same id
    let rd = query[2] & 0x01;
    out.push(0x80 | (query[2] & 0x78) | rd); // QR=1, keep opcode and RD
    out.push(0x80 | if nxdomain { 3 } else { 0 }); // RA=1, rcode
    out.extend_from_slice(&[0, 1]); // one question
    let addr: &[u8] = match (nxdomain, q.qtype) {
        (false, TYPE_A) => &[0, 0, 0, 0],
        (false, TYPE_AAAA) => &[0; 16],
        _ => &[],
    };
    out.extend_from_slice(&[0, if addr.is_empty() { 0 } else { 1 }]); // answers
    out.extend_from_slice(&[0, 0, 0, 0]); // authority, additional
    out.extend_from_slice(&query[12..q.end]); // echo the question
    if !addr.is_empty() {
        out.extend_from_slice(&[0xC0, 12]); // name: pointer to the question
        out.extend_from_slice(&q.qtype.to_be_bytes());
        out.extend_from_slice(&[0, 1]); // class IN
        out.extend_from_slice(&300u32.to_be_bytes()); // TTL 5 minutes
        out.extend_from_slice(&(addr.len() as u16).to_be_bytes());
        out.extend_from_slice(addr);
    }
    out
}

/// What the platform layer should do with one packet.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// Send this reply back to the asker; do not forward.
    Reply(Vec<u8>),
    /// Forward the query unchanged to the upstream resolver.
    Forward,
    /// Resolve this name instead and answer with its addresses.
    ResolveInstead(&'static str),
    /// Not a query we understand.
    Drop,
}

pub fn handle(list: &Blocklist, pkt: &[u8]) -> Action {
    let Some(q) = parse_query(pkt) else { return Action::Drop };
    match list.decide(&q.name) {
        Verdict::Allow => Action::Forward,
        Verdict::Block => Action::Reply(block_reply(pkt, &q, false)),
        Verdict::NxDomain => Action::Reply(block_reply(pkt, &q, true)),
        Verdict::Rewrite(target) => Action::ResolveInstead(target),
    }
}

/// A standard recursive query for `name`, used to ask upstream about the
/// SafeSearch target in place of the name the app asked for.
pub fn query_for(id: u16, name: &str, qtype: u16) -> Vec<u8> {
    let mut p = Vec::with_capacity(18 + name.len());
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]); // RD, one question
    for label in name.split('.').filter(|l| !l.is_empty()) {
        p.push(label.len().min(63) as u8);
        p.extend_from_slice(&label.as_bytes()[..label.len().min(63)]);
    }
    p.push(0);
    p.extend_from_slice(&qtype.to_be_bytes());
    p.extend_from_slice(&[0, 1]);
    p
}

/// Skip a (possibly compressed) name starting at `i`; returns the index after it.
fn skip_name(pkt: &[u8], mut i: usize) -> Option<usize> {
    loop {
        let len = *pkt.get(i)?;
        if len & 0xC0 == 0xC0 {
            return Some(i + 2);
        }
        if len == 0 {
            return Some(i + 1);
        }
        i += 1 + len as usize;
    }
}

/// Turn upstream's answer about the SafeSearch target into an answer for the
/// original question: the same A/AAAA addresses, owned by the name the app
/// asked for. HTTPS keeps working because the browser still sends the original
/// host name, and the SafeSearch servers serve that name's certificate.
pub fn answer_from(query: &[u8], upstream: &[u8]) -> Option<Vec<u8>> {
    let q = parse_query(query)?;
    if upstream.len() < 12 {
        return None;
    }
    let qd = u16::from_be_bytes([upstream[4], upstream[5]]);
    let an = u16::from_be_bytes([upstream[6], upstream[7]]);
    let mut i = 12;
    for _ in 0..qd {
        i = skip_name(upstream, i)? + 4;
    }
    let mut records: Vec<(u32, &[u8])> = Vec::new();
    for _ in 0..an {
        i = skip_name(upstream, i)?;
        let h = upstream.get(i..i + 10)?;
        let rtype = u16::from_be_bytes([h[0], h[1]]);
        let ttl = u32::from_be_bytes([h[4], h[5], h[6], h[7]]);
        let len = u16::from_be_bytes([h[8], h[9]]) as usize;
        let data = upstream.get(i + 10..i + 10 + len)?;
        if rtype == q.qtype && (rtype == TYPE_A || rtype == TYPE_AAAA) {
            records.push((ttl, data));
        }
        i += 10 + len;
    }
    let mut out = Vec::with_capacity(q.end + records.len() * 28);
    out.extend_from_slice(&query[0..2]);
    out.push(0x80 | (query[2] & 0x79)); // QR, keep opcode and RD
    out.push(0x80); // RA, NOERROR
    out.extend_from_slice(&[0, 1]);
    out.extend_from_slice(&(records.len() as u16).to_be_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&query[12..q.end]);
    for (ttl, data) in records {
        out.extend_from_slice(&[0xC0, 12]);
        out.extend_from_slice(&q.qtype.to_be_bytes());
        out.extend_from_slice(&[0, 1]);
        out.extend_from_slice(&ttl.to_be_bytes());
        out.extend_from_slice(&(data.len() as u16).to_be_bytes());
        out.extend_from_slice(data);
    }
    Some(out)
}

/// For `Action::ResolveInstead`: the query to send upstream instead.
pub fn rewrite_query(query: &[u8], target: &str) -> Option<Vec<u8>> {
    let q = parse_query(query)?;
    Some(query_for(u16::from_be_bytes([query[0], query[1]]), target, q.qtype))
}

/// "Server failure" for a query we could not resolve, so the app gives up
/// (or tries again) at once instead of waiting for a timeout.
pub fn servfail(query: &[u8]) -> Option<Vec<u8>> {
    let q = parse_query(query)?;
    let mut out = query[..q.end].to_vec();
    out[2] = 0x80 | (query[2] & 0x79);
    out[3] = 0x80 | 2;
    out[4..12].copy_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0]);
    Some(out)
}

/// True if a reply was cut short and should be retried over TCP.
pub fn is_truncated(reply: &[u8]) -> bool {
    reply.len() > 2 && reply[2] & 0x02 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servfail_keeps_id_and_question() {
        let q = query("example.com", TYPE_A);
        let r = servfail(&q).unwrap();
        assert_eq!(&r[0..2], &q[0..2]);
        assert_eq!(r[3] & 0x0F, 2);
        assert_eq!(&r[12..], &q[12..]);
        assert!(parse_query(&r).is_none(), "it is a response, not a query");
        assert!(servfail(&[1, 2, 3]).is_none());
    }

    #[test]
    fn safesearch_answer_is_owned_by_the_original_name() {
        let orig = query("www.google.com", TYPE_A);
        let up_q = rewrite_query(&orig, "forcesafesearch.google.com").unwrap();
        assert_eq!(parse_query(&up_q).unwrap().name, "forcesafesearch.google.com");
        assert_eq!(&up_q[0..2], &orig[0..2]);
        // upstream reply: question echoed, then a CNAME and an A record, compressed names
        let mut up = up_q.clone();
        up[2] |= 0x80;
        up[3] = 0x80;
        up[7] = 2; // two answers
        up.extend_from_slice(&[0xC0, 12, 0, 5, 0, 1, 0, 0, 0, 60, 0, 2, 0xC0, 12]); // CNAME (skipped)
        up.extend_from_slice(&[0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 216, 239, 38, 120]);
        let ans = answer_from(&orig, &up).unwrap();
        assert_eq!(
            parse_query(&{
                let mut a = ans.clone();
                a[2] &= 0x7F;
                a
            })
            .unwrap()
            .name,
            "www.google.com"
        );
        assert_eq!(u16::from_be_bytes([ans[6], ans[7]]), 1);
        assert_eq!(&ans[ans.len() - 4..], &[216, 239, 38, 120]);
        assert!(!is_truncated(&ans));
    }

    #[test]
    fn rejects_broken_upstream() {
        let orig = query("www.google.com", TYPE_A);
        assert!(answer_from(&orig, &[1, 2, 3]).is_none());
        let mut up = orig.clone();
        up[7] = 1; // claims an answer that isn't there
        assert!(answer_from(&orig, &up).is_none());
    }

    fn query(name: &str, qtype: u16) -> Vec<u8> {
        let mut p = vec![0xAB, 0xCD, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
        for l in name.split('.') {
            p.push(l.len() as u8);
            p.extend_from_slice(l.as_bytes());
        }
        p.push(0);
        p.extend_from_slice(&qtype.to_be_bytes());
        p.extend_from_slice(&[0, 1]);
        p
    }

    #[test]
    fn parses_name_and_type() {
        let q = parse_query(&query("WWW.Example.com", TYPE_AAAA)).unwrap();
        assert_eq!(q.name, "www.example.com");
        assert_eq!(q.qtype, TYPE_AAAA);
    }

    #[test]
    fn rejects_truncated_and_responses() {
        let p = query("example.com", TYPE_A);
        assert!(parse_query(&p[..p.len() - 3]).is_none());
        let mut r = p.clone();
        r[2] |= 0x80;
        assert!(parse_query(&r).is_none());
    }

    #[test]
    fn blocked_a_gets_zero_address() {
        let list = Blocklist::from_text("adult-example.com");
        let p = query("www.adult-example.com", TYPE_A);
        let Action::Reply(r) = handle(&list, &p) else { panic!("expected reply") };
        assert_eq!(&r[0..2], &[0xAB, 0xCD]); // same id
        assert_eq!(r[3] & 0x0F, 0); // NOERROR
        assert_eq!(u16::from_be_bytes([r[6], r[7]]), 1); // one answer
        assert_eq!(&r[r.len() - 4..], &[0, 0, 0, 0]);
    }

    #[test]
    fn canary_gets_nxdomain_and_others_route_right() {
        let list = Blocklist::from_text("adult-example.com");
        let Action::Reply(r) = handle(&list, &query("use-application-dns.net", TYPE_A)) else { panic!() };
        assert_eq!(r[3] & 0x0F, 3);
        assert_eq!(handle(&list, &query("wikipedia.org", TYPE_A)), Action::Forward);
        assert_eq!(
            handle(&list, &query("www.google.com", TYPE_A)),
            Action::ResolveInstead("forcesafesearch.google.com")
        );
        assert_eq!(handle(&list, &[1, 2, 3]), Action::Drop);
    }
}
