//! C interface for the iPhone/iPad app and its content filter. Matches
//! `include/pity.h`. Swift owns no logic: every decision is made here.

use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use pity_core::{Device, Verdict};

pub struct PityDevice {
    dir: PathBuf,
    inner: Mutex<Device>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// # Safety
/// `s` must be NULL or a valid NUL-terminated string.
unsafe fn text(s: *const c_char) -> String {
    if s.is_null() {
        return String::new();
    }
    CStr::from_ptr(s).to_string_lossy().into_owned()
}

/// # Safety
/// `dir` must be NULL or a valid NUL-terminated path.
#[no_mangle]
pub unsafe extern "C" fn pity_open(dir: *const c_char) -> *mut PityDevice {
    let dir = PathBuf::from(text(dir));
    let inner = Mutex::new(Device::open(&dir, now()));
    Box::into_raw(Box::new(PityDevice { dir, inner }))
}

/// # Safety
/// `d` must come from `pity_open` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn pity_close(d: *mut PityDevice) {
    if !d.is_null() {
        drop(Box::from_raw(d));
    }
}

/// # Safety
/// `d` from `pity_open`; `host` NULL or NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn pity_decide(d: *mut PityDevice, host: *const c_char) -> i32 {
    let Some(d) = d.as_ref() else { return 0 };
    match d.inner.lock().unwrap().decide(&text(host)) {
        Verdict::Allow => 0,
        Verdict::Block => 1,
        Verdict::Rewrite(_) => 2,
        Verdict::NxDomain => 3,
    }
}

/// # Safety
/// `d` from `pity_open`; `line` NULL or NUL-terminated. Free the result with `pity_free_string`.
#[no_mangle]
pub unsafe extern "C" fn pity_command(d: *mut PityDevice, line: *const c_char) -> *mut c_char {
    let reply = match d.as_ref() {
        Some(d) => {
            let r = d.inner.lock().unwrap().command(&text(line), now());
            format!("{}\n{}", r.outcome.word(), r.text)
        }
        None => "err\nNot ready.\n".into(),
    };
    CString::new(reply.replace('\0', "")).unwrap_or_default().into_raw()
}

/// # Safety
/// `s` must come from `pity_command`.
#[no_mangle]
pub unsafe extern "C" fn pity_free_string(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}

/// # Safety
/// `d` from `pity_open`.
#[no_mangle]
pub unsafe extern "C" fn pity_may_remove(d: *mut PityDevice) -> bool {
    d.as_ref().is_some_and(|d| d.inner.lock().unwrap().state.lock.may_remove())
}

/// # Safety
/// `d` from `pity_open`; `list` NULL or NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn pity_accept_list(d: *mut PityDevice, list: *const c_char) -> bool {
    d.as_ref().is_some_and(|d| d.inner.lock().unwrap().accept_list(&text(list)))
}

/// # Safety
/// `d` from `pity_open`.
#[no_mangle]
pub unsafe extern "C" fn pity_reload(d: *mut PityDevice) {
    if let Some(d) = d.as_ref() {
        *d.inner.lock().unwrap() = Device::open(&d.dir, now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_interface_round_trip() {
        let dir = std::env::temp_dir().join(format!("pity-apple-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cdir = CString::new(dir.to_string_lossy().as_bytes()).unwrap();
        unsafe {
            let d = pity_open(cdir.as_ptr());
            let add = CString::new("add mine.example").unwrap();
            let r = pity_command(d, add.as_ptr());
            assert!(CStr::from_ptr(r).to_str().unwrap().starts_with("ok\n"));
            pity_free_string(r);
            let host = |h: &str| pity_decide(d, CString::new(h).unwrap().as_ptr());
            assert_eq!(host("www.mine.example"), 1);
            assert_eq!(host("example.org"), 0);
            assert_eq!(host("www.google.com"), 2);
            assert_eq!(host("mask.icloud.com"), 3);
            assert!(!pity_may_remove(d));
            // A second handle (the filter) sees what the app saved.
            let filter = pity_open(cdir.as_ptr());
            assert_eq!(pity_decide(filter, CString::new("mine.example").unwrap().as_ptr()), 1);
            pity_close(filter);
            pity_close(d);
            assert_eq!(pity_decide(std::ptr::null_mut(), std::ptr::null()), 0);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
