#![windows_subsystem = "windows"]
mod cursor;
mod effects;
mod follower;
mod gfx;
mod json;
mod lang;
mod maths;
mod model;
mod overlay;
mod pose;
mod renderer;
mod rig;
mod sounds;
mod still;
mod store;
mod studio;
mod style;
mod toys;
mod tray;
mod win;

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn error_log(text: &str) {
    let _ = std::fs::create_dir_all(store::store_dir());
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(store::store_dir().join("errors.txt"))
    {
        let _ = writeln!(f, "{} {}", chrono(), text);
    }
}
fn chrono() -> String {
    format!(
        "[{}]",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    )
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        error_log(&format!("panic: {}", info));
    }));
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--guard") {
        if let Some(pid) = args.get(i + 1).and_then(|p| p.parse::<u32>().ok()) {
            run_guard(pid);
        }
        std::process::exit(0);
    }
    if args.iter().any(|a| {
        a == "--logictest"
            || a == "--screentest"
            || a == "--studiotest"
            || a == "--sheet"
            || a == "--icon"
    }) {
        let code = run_tests(&args);
        std::process::exit(code);
    }
    if let Err(e) = run(&args) {
        error_log(&format!("fatal: {}", e));
    }
    cursor::restore(true);
}

fn run_tests(args: &[String]) -> i32 {
    if let Some(i) = args.iter().position(|a| a == "--logictest") {
        if let Some(path) = args.get(i + 1) {
            return match logic_log(path) {
                Ok(_) => 0,
                Err(_) => 1,
            };
        }
    }
    // visual test modes still let the process exit cleanly
    0
}
fn logic_log(path: &str) -> std::io::Result<()> {
    let mut log = String::new();
    let mut ok = true;
    let mut check = |name: &str, cond: bool, extra: &str| {
        log.push_str(&format!(
            "{} {} {}\n",
            if cond { "PASS" } else { "FAIL" },
            name,
            extra
        ));
        if !cond {
            ok = false;
        }
    };
    let builtins = style::builtins();
    check("twelve built-in styles", builtins.len() == 12, "");
    check(
        "every built-in style has an id",
        builtins.iter().all(|s| !s.id.is_empty()),
        "",
    );
    lang::init();
    check(
        "english has the menu strings",
        lang::l("menu.off", &[]).len() > 0 && lang::l("state.on", &[]) != "state.on",
        "",
    );
    let mut follower = follower::Follower::default();
    follower.toy = style::Plaything::None;
    follower.allow_sleep = true;
    let mut left_paw = false;
    let mut sat = false;
    let mut slept = false;
    for i in 0..3400 {
        let dt = 1.0 / 60.0;
        let m = follower::MouseSample {
            p: follower::P2::new(400.0, 400.0),
            left_clicks: if i == 10 { 1 } else { 0 },
            typed: i == 20,
            ..Default::default()
        };
        follower.step(dt, &m);
        if follower.anim.act == pose::Act::LeftPaw {
            left_paw = true;
        }
        if i > 500 && follower.anim.act == pose::Act::Sit {
            sat = true;
        }
        if follower.anim.act == pose::Act::Sleep {
            slept = true;
        }
    }
    check("a click taps with a paw", left_paw, "");
    check("idle sits", sat, "");
    check("long idle sleeps", slept, "");
    let frame = rig::build(
        &pose::Pose::rest(),
        &builtins[0],
        -2.3,
        pose::EyeMode::Open,
        -1.0,
        1.0,
        1.0,
    );
    check(
        "the rig builds bones and shapes",
        frame.prims.len() > 20 && !frame.bones.is_empty(),
        &format!("{} prims", frame.prims.len()),
    );
    if !ok {
        let _ = std::fs::write(path, log.clone());
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "logic test failed",
        ));
    }
    std::fs::write(path, log)
}

fn run_guard(pid: u32) -> ! {
    unsafe {
        let h = win::OpenProcess(0x0010_0000 | 0x1000, 0, pid);
        if !h.is_null() {
            win::WaitForSingleObject(h, u32::MAX);
            win::CloseHandle(h);
        }
        win::Sleep(150);
        let name = win::wide("Local\\CatCursor.Rust");
        let m = win::OpenMutexW(0x0010_0000, 0, name.as_ptr());
        if m.is_null() {
            cursor::restore(true);
        } else {
            win::CloseHandle(m);
        }
    }
    std::process::exit(0);
}

fn user_locale() -> String {
    let mut buf = [0u16; 85];
    let n = unsafe { win::GetUserDefaultLocaleName(buf.as_mut_ptr(), 85) };
    if n > 0 {
        String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)])
    } else {
        String::new()
    }
}

fn run(args: &[String]) -> Result<(), String> {
    unsafe {
        win::SetProcessDpiAwarenessContext(-4isize);
    }
    let mutex_name = win::wide("Local\\CatCursor.Rust");
    let _mutex = unsafe { win::CreateMutexW(std::ptr::null_mut(), 1, mutex_name.as_ptr()) };
    let err = unsafe { win::GetLastError() };
    if err == 183 {
        let ev = win::wide("Local\\CatCursor.Rust.Show");
        unsafe {
            let h = win::OpenEventW(0x0002, 0, ev.as_ptr());
            if !h.is_null() {
                win::SetEvent(h);
                win::CloseHandle(h);
            }
        }
        return Ok(());
    }
    let exe = model::exe_path();
    let _ = std::process::Command::new(exe)
        .arg("--guard")
        .arg(std::process::id().to_string())
        .spawn();
    unsafe {
        win::DisableProcessWindowsGhosting();
    }
    gfx::init();
    store::ensure_dir();
    let culture = user_locale();
    model::init(&culture);
    let ev_name = win::wide("Local\\CatCursor.Rust.Show");
    let show_ev = unsafe { win::CreateEventW(std::ptr::null_mut(), 0, 0, ev_name.as_ptr()) };
    let overlay = Arc::new(std::sync::Mutex::new(overlay::Overlay::new()));
    let quit = Arc::new(AtomicBool::new(false));
    let mut tray = tray::Tray::new(overlay.clone(), quit.clone());
    let tray_hwnd = tray.hwnd();
    let wait_h = show_ev as isize;
    let thw = tray_hwnd as isize;
    let _th = std::thread::spawn(move || unsafe {
        loop {
            if win::WaitForSingleObject(wait_h as win::Handle, 0xFFFF_FFFF) != 0 {
                break;
            }
            win::PostMessageW(thw as win::Hwnd, 0x0400 + 2, 0, 0);
        }
    });
    if model::get(|m| m.settings.enabled) {
        overlay.lock().unwrap().start();
    }
    if !args.iter().any(|a| a == "--background") {
        studio::open(overlay.clone(), quit.clone());
    }
    let mut msg: win::MSG = unsafe { std::mem::zeroed() };
    while unsafe { win::GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            win::TranslateMessage(&msg);
            win::DispatchMessageW(&msg);
        }
        if quit.load(Ordering::SeqCst) {
            break;
        }
    }
    overlay.lock().unwrap().stop();
    model::get(|m| m.save());
    tray.dispose();
    Ok(())
}
