//! JNI bridge for `com.pitypleasure.app.Native`. Java moves bytes; every
//! decision is made here by the shared engine.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jbyteArray, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use pity_core::dns::{self, Action};
use pity_core::ip::{parse_udp4, reply_udp4};
use pity_core::Device;

static DEVICE: Mutex<Option<Device>> = Mutex::new(None);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// What Java should do with one packet from the VPN interface.
const DROP: u8 = 0;
const REPLY: u8 = 1; // rest: an IP packet to write back
const FORWARD: u8 = 2; // rest: a DNS query to send to the resolver
const REWRITTEN: u8 = 3; // rest: a SafeSearch query to send; answer with rewritten=true

/// Pure logic, testable without a JVM.
pub fn query(dev: &Device, packet: &[u8]) -> Vec<u8> {
    let Some(udp) = parse_udp4(packet) else { return vec![DROP] };
    if udp.dport != 53 {
        return vec![DROP];
    }
    let tagged = |tag: u8, body: &[u8]| [&[tag][..], body].concat();
    match dns::handle(dev.list(), udp.payload) {
        Action::Reply(r) => tagged(REPLY, &reply_udp4(&udp, &r)),
        Action::Forward => tagged(FORWARD, udp.payload),
        Action::ResolveInstead(target) => match dns::rewrite_query(udp.payload, target) {
            Some(q) => tagged(REWRITTEN, &q),
            None => vec![DROP],
        },
        Action::Drop => vec![DROP],
    }
}

/// The IP packet answering `packet`, built from the resolver's reply
/// (or "server failure" if there was none or it does not match).
pub fn answer(packet: &[u8], upstream: Option<&[u8]>, rewritten: bool) -> Option<Vec<u8>> {
    let udp = parse_udp4(packet)?;
    let q = udp.payload;
    let good = upstream.filter(|u| u.len() >= 12 && u[0..2] == q[0..2] && u[2] & 0x80 != 0);
    let body = match good {
        Some(u) if rewritten => dns::answer_from(q, u),
        Some(u) => Some(u.to_vec()),
        None => None,
    }
    .or_else(|| dns::servfail(q))?;
    Some(reply_udp4(&udp, &body))
}

fn bytes(env: &mut JNIEnv, arr: &JByteArray) -> Vec<u8> {
    if arr.is_null() {
        return Vec::new();
    }
    env.convert_byte_array(arr).unwrap_or_default()
}

fn out(env: &mut JNIEnv, v: &[u8]) -> jbyteArray {
    env.byte_array_from_slice(v).map(|a| a.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

fn jtext(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_open(mut env: JNIEnv, _: JClass, dir: JString) -> jstring {
    let dir = PathBuf::from(text(&mut env, &dir));
    let dev = Device::open(&dir, now());
    let names = dev.list().len();
    *DEVICE.lock().unwrap() = Some(dev);
    jtext(&mut env, &names.to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_query(
    mut env: JNIEnv,
    _: JClass,
    packet: JByteArray,
) -> jbyteArray {
    let packet = bytes(&mut env, &packet);
    let r = match DEVICE.lock().unwrap().as_ref() {
        Some(dev) => query(dev, &packet),
        None => vec![DROP],
    };
    out(&mut env, &r)
}

#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_answer(
    mut env: JNIEnv,
    _: JClass,
    packet: JByteArray,
    upstream: JByteArray,
    rewritten: jboolean,
) -> jbyteArray {
    let packet = bytes(&mut env, &packet);
    let up = (!upstream.is_null()).then(|| bytes(&mut env, &upstream));
    match answer(&packet, up.as_deref(), rewritten == JNI_TRUE) {
        Some(p) => out(&mut env, &p),
        None => std::ptr::null_mut(),
    }
}

/// "ok|wait|err" + newline + words for the person.
#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_command(mut env: JNIEnv, _: JClass, line: JString) -> jstring {
    let line = text(&mut env, &line);
    let reply = match DEVICE.lock().unwrap().as_mut() {
        Some(dev) => {
            let r = dev.command(&line, now());
            format!("{}\n{}", r.outcome.word(), r.text)
        }
        None => "err\nNot ready yet.\n".into(),
    };
    jtext(&mut env, &reply)
}

#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_mayRemove(_env: JNIEnv, _: JClass) -> jboolean {
    let ok = DEVICE.lock().unwrap().as_ref().is_some_and(|d| d.state.lock.may_remove());
    if ok {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
pub extern "system" fn Java_com_pitypleasure_app_Native_acceptList(
    mut env: JNIEnv,
    _: JClass,
    list: JString,
) -> jboolean {
    let list = text(&mut env, &list);
    let ok = DEVICE.lock().unwrap().as_mut().is_some_and(|d| d.accept_list(&list));
    if ok {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pity_core::dns::{query_for, TYPE_A};

    fn packet(name: &str) -> Vec<u8> {
        let q = query_for(0x1234, name, TYPE_A);
        let mut p = vec![0x45, 0, 0, 0, 0, 0, 0, 0, 64, 17, 0, 0, 10, 111, 222, 1, 10, 111, 222, 2];
        let total = (28 + q.len()) as u16;
        p[2..4].copy_from_slice(&total.to_be_bytes());
        p.extend_from_slice(&40000u16.to_be_bytes());
        p.extend_from_slice(&53u16.to_be_bytes());
        p.extend_from_slice(&((8 + q.len()) as u16).to_be_bytes());
        p.extend_from_slice(&[0, 0]);
        p.extend_from_slice(&q);
        p
    }

    #[test]
    fn packets_are_blocked_forwarded_and_rewritten() {
        let dir = std::env::temp_dir().join(format!("pity-android-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut dev = Device::open(&dir, 1);
        dev.command("add blocked.example", 1);

        let r = query(&dev, &packet("www.blocked.example"));
        assert_eq!(r[0], REPLY);
        let reply = parse_udp4(&r[1..]).unwrap();
        assert_eq!((reply.src, reply.dst, reply.sport, reply.dport), ([10, 111, 222, 2], [10, 111, 222, 1], 53, 40000));
        assert_eq!(&reply.payload[reply.payload.len() - 4..], &[0, 0, 0, 0]);

        let p = packet("example.org");
        let r = query(&dev, &p);
        assert_eq!(r[0], FORWARD);
        // No resolver answer: the app gets "server failure" at once.
        let fail = answer(&p, None, false).unwrap();
        assert_eq!(parse_udp4(&fail).unwrap().payload[3] & 0x0F, 2);
        // A reply with the wrong id is refused.
        let mut wrong = r[1..].to_vec();
        wrong[0] ^= 0xFF;
        wrong[2] |= 0x80;
        assert_eq!(parse_udp4(&answer(&p, Some(&wrong), false).unwrap()).unwrap().payload[3] & 0x0F, 2);

        assert_eq!(query(&dev, &packet("www.google.com"))[0], REWRITTEN);
        assert_eq!(query(&dev, &[1, 2, 3]), vec![DROP]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
