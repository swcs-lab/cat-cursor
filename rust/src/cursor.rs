#![allow(dead_code, non_snake_case)]
use crate::renderer::Surface;
use crate::win::*;
use std::ffi::c_void;
use std::sync::Mutex;

static ARROW: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
pub fn arrow() -> Hicon {
    let mut v = ARROW.load(std::sync::atomic::Ordering::Relaxed);
    if v == 0 {
        let h = unsafe { LoadCursorW(std::ptr::null_mut(), 32512 as *const u16) };
        ARROW.store(h as isize, std::sync::atomic::Ordering::Relaxed);
        v = h as isize;
    }
    v as Hicon
}
pub fn starting() -> Hicon {
    unsafe { LoadCursorW(std::ptr::null_mut(), 32650 as *const u16) }
}
pub fn wait_cursor() -> Hicon {
    unsafe { LoadCursorW(std::ptr::null_mut(), 32514 as *const u16) }
}

static POINTER_CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const IDS: [u32; 2] = [32512, 32650];

pub fn replace(dot: bool, scale: f64) {
    for id in IDS {
        let c = make_pointer(dot, scale);
        if !c.is_null() && unsafe { SetSystemCursor(c, id) } == 0 {
            unsafe {
                DestroyIcon(c);
            }
        }
    }
    POINTER_CHANGED.store(true, std::sync::atomic::Ordering::SeqCst);
}
pub fn restore(force: bool) {
    if !force && !POINTER_CHANGED.swap(false, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    POINTER_CHANGED.store(false, std::sync::atomic::Ordering::SeqCst);
    unsafe {
        SystemParametersInfoW(0x57, 0, std::ptr::null_mut(), 0);
    }
}
fn make_pointer(dot: bool, scale: f64) -> Hicon {
    let n = unsafe { GetSystemMetrics(13) }.max(32);
    let s = Surface::new(n, n);
    s.clear();
    if dot {
        if let Some(g) = s.graphics() {
            let r = 4.5 * scale as f32;
            let m = n as f32 / 2.0;
            if let Some(b) = crate::gfx::Brush::new(0xFFFFFFFF) {
                g.fill_ellipse(&b, m - r, m - r, 2.0 * r, 2.0 * r);
            }
            if let Some(b) = crate::gfx::Brush::new(0xFF404040) {
                let q = r - 1.5 * scale as f32;
                g.fill_ellipse(&b, m - q, m - q, 2.0 * q, 2.0 * q);
            }
            g.flush();
        }
    }
    unsafe {
        GdiFlush();
    }
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    unsafe {
        std::ptr::copy_nonoverlapping(s.bits, pixels.as_mut_ptr(), pixels.len());
    }
    let row = (n + 15) / 16 * 2;
    let mask = vec![255u8; (row * n) as usize];
    let info = ICONINFO {
        icon: 0,
        x: n / 2,
        y: n / 2,
        mask: unsafe { CreateBitmap(n, n, 1, 1, mask.as_ptr()) },
        color: unsafe { CreateBitmap(n, n, 1, 32, pixels.as_ptr()) },
    };
    let c = unsafe { CreateIconIndirect(&info) };
    unsafe {
        DeleteObject(info.mask);
        DeleteObject(info.color);
    }
    c
}
pub fn fingerprint() -> i64 {
    let s = Surface::new(64, 64);
    s.clear();
    unsafe {
        DrawIconEx(s.dc, 0, 0, arrow(), 64, 64, 0, std::ptr::null_mut(), 3);
        GdiFlush();
    }
    let p = unsafe { std::slice::from_raw_parts(s.bits as *const u32, 64 * 64) };
    let mut h: i64 = 17;
    for v in p {
        h = h.wrapping_mul(31).wrapping_add(*v as i64);
    }
    h
}

// How much of the mouse Windows lets us hear.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hearing {
    All,
    Administrator,
    Elsewhere,
}

static ADMIN_CHECK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
static LAST_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LAST_ANSWER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn admin_process(proc: Handle) -> bool {
    let mut tok: Handle = std::ptr::null_mut();
    if unsafe { OpenProcessToken(proc, 8, &mut tok) } == 0 {
        return true;
    }
    let mut on = 0i32;
    let mut used = 0u32;
    let res =
        unsafe { GetTokenInformation(tok, 20, &mut on as *mut i32 as *mut c_void, 4, &mut used) };
    unsafe {
        CloseHandle(tok);
    }
    res == 0 || on != 0
}
pub fn reach_now() -> Hearing {
    let Some_ADMIN = *ADMIN_CHECK.get_or_init(|| admin_process(unsafe { GetCurrentProcess() }));
    let d = unsafe { OpenInputDesktop(0, 0, 1) };
    if d.is_null() {
        return Hearing::Elsewhere;
    }
    unsafe {
        CloseDesktop(d);
    }
    if Some_ADMIN {
        return Hearing::All;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    }
    if pid == 0 {
        return Hearing::All;
    }
    if pid != LAST_PID.load(std::sync::atomic::Ordering::Relaxed) {
        let p = unsafe { OpenProcess(0x1000, 0, pid) };
        let ans = p.is_null() || admin_process(p);
        LAST_ANSWER.store(ans, std::sync::atomic::Ordering::Relaxed);
        LAST_PID.store(pid, std::sync::atomic::Ordering::Relaxed);
        if !p.is_null() {
            unsafe {
                CloseHandle(p);
            }
        }
    }
    if LAST_ANSWER.load(std::sync::atomic::Ordering::Relaxed) {
        Hearing::Administrator
    } else {
        Hearing::All
    }
}

pub fn volume_read() -> Option<f32> {
    None
}
