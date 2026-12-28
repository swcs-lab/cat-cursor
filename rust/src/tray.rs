#![allow(dead_code, non_snake_case)]
use crate::model;
use crate::overlay::Overlay;
use crate::still;
use crate::studio;
use crate::win::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const WM_TRAY: u32 = WM_USER + 1;
const WM_SHOW_STUDIO: u32 = WM_USER + 2;
const HOTKEY_ID: i32 = 1;
fn td(_s: &str) {}

struct Inner {
    hwnd: Hwnd,
    overlay: Arc<Mutex<Overlay>>,
    quit: Arc<AtomicBool>,
    icon: Hicon,
    drawn: String,
}
pub struct Tray {
    inner: Rc<RefCell<Inner>>,
    pub hwnd: Hwnd,
}

impl Tray {
    pub fn new(overlay: Arc<Mutex<Overlay>>, quit: Arc<AtomicBool>) -> Tray {
        td("new start");
        let inner = Rc::new(RefCell::new(Inner {
            hwnd: std::ptr::null_mut(),
            overlay,
            quit,
            icon: std::ptr::null_mut(),
            drawn: String::new(),
        }));
        let i2 = inner.clone();
        let hwnd = create_window(
            0,
            0,
            "Cat Cursor",
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            Box::new(move |h, m, w, l| {
                td("handler enter");
                let mut g = match i2.try_borrow_mut() {
                    Ok(g) => g,
                    Err(_) => return unsafe { DefWindowProcW(h, m, w, l) },
                };
                td("handler borrowed");
                match m {
                    WM_TRAY => {
                        let msg = (l & 0xFFFF) as u32;
                        if msg == WM_LBUTTONUP {
                            let ov = g.overlay.clone();
                            let q = g.quit.clone();
                            drop(g);
                            studio::open(ov, q);
                        } else if msg == WM_RBUTTONUP {
                            let menu = build_menu(&g);
                            let pos = unsafe { GetMessagePos() };
                            let x = (pos & 0xffff) as i16 as i32;
                            let y = ((pos >> 16) & 0xffff) as i16 as i32;
                            drop(g);
                            let id = run_menu(menu, x, y, h);
                            if id > 0 {
                                if let Ok(mut g2) = i2.try_borrow_mut() {
                                    command(&mut g2, id);
                                }
                            }
                        }
                        return 0;
                    }
                    WM_HOTKEY => {
                        let ov = g.overlay.clone();
                        drop(g);
                        toggle_cat(&ov);
                        return 0;
                    }
                    WM_TIMER => {
                        update_icon(&mut g);
                        return 0;
                    }
                    WM_SHOW_STUDIO => {
                        let ov = g.overlay.clone();
                        let q = g.quit.clone();
                        drop(g);
                        studio::open(ov, q);
                        return 0;
                    }
                    WM_COMMAND => {
                        command(&mut g, (w & 0xFFFF) as u32);
                        return 0;
                    }
                    _ => {}
                }
                td(&format!("before default m={:#x}", m));
                let r = unsafe { DefWindowProcW(h, m, w, l) };
                td("after default");
                r
            }),
        );
        td("window created");
        {
            let mut g = inner.borrow_mut();
            g.hwnd = hwnd;
            td("borrowed");
            unsafe {
                RegisterHotKey(hwnd, HOTKEY_ID, 0x4000 | 1 | 2 | 4, 'C' as u32);
                SetTimer(hwnd, 1, 500, 0);
            }
            td("hotkey timer");
            let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
            nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = hwnd;
            nid.id = 1;
            nid.flags = 1 | 2 | 4;
            nid.callback = WM_TRAY;
            for (i, c) in wide("Cat Cursor").iter().take(127).enumerate() {
                nid.tip[i] = *c;
            }
            unsafe {
                Shell_NotifyIconW(0, &mut nid);
            }
            td("notify add");
            update_icon(&mut g);
            td("icon updated");
        }
        Tray { inner, hwnd }
    }
    pub fn hwnd(&self) -> Hwnd {
        self.hwnd
    }
    pub fn dispose(&mut self) {
        let mut g = self.inner.borrow_mut();
        unsafe {
            UnregisterHotKey(g.hwnd, HOTKEY_ID);
            KillTimer(g.hwnd, 1);
        }
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = g.hwnd;
        nid.id = 1;
        unsafe {
            Shell_NotifyIconW(2, &mut nid);
            DestroyWindow(g.hwnd);
            if !g.icon.is_null() {
                DestroyIcon(g.icon);
            }
        }
    }
}
fn toggle_cat(overlay: &Arc<Mutex<Overlay>>) {
    let now = model::get(|m| m.settings.enabled);
    let enabled = !now;
    model::change(|m| m.toggle(enabled));
    let mut o = overlay.lock().unwrap();
    if enabled {
        o.start();
    } else {
        o.stop();
    }
}
fn update_icon(inner: &mut Inner) {
    let s = model::get(|m| m.current.clone());
    td("got model");
    if inner.drawn == s.key() && !inner.icon.is_null() {
        return;
    }
    inner.drawn = s.key();
    let px = 16.max(unsafe { GetSystemMetrics(49) } as i32);
    td("before head");
    let head = still::head(&s, px);
    td("after head");
    let new_icon = hicon_from_surface(&head);
    if new_icon.is_null() {
        return;
    }
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hwnd = inner.hwnd;
    nid.id = 1;
    nid.flags = 2;
    nid.icon = new_icon;
    nid.callback = WM_TRAY;
    unsafe {
        Shell_NotifyIconW(1, &mut nid);
    }
    if !inner.icon.is_null() {
        unsafe {
            DestroyIcon(inner.icon);
        }
    }
    inner.icon = new_icon;
    if !model::get(|m| m.settings.enabled) && !model::STUDIO_OPEN.load(Ordering::Relaxed) {
        crate::renderer::unload();
    }
}
fn command(inner: &mut Inner, id: u32) {
    match id {
        1 => toggle_cat(&inner.overlay),
        2 => {
            if let Ok(o) = inner.overlay.lock() {
                o.toggle_yarn();
            }
        }
        3 => {
            model::change(|m| {
                m.settings.sounds = !m.settings.sounds;
                m.save();
                if m.settings.sounds {
                    m.sound(crate::pose::Act::Meow);
                }
            });
        }
        4 => studio::open(inner.overlay.clone(), inner.quit.clone()),
        5 => {
            inner.quit.store(true, Ordering::SeqCst);
            unsafe {
                PostQuitMessage(0);
            }
        }
        n if n >= 100 => {
            let styles = model::get(|m| m.all());
            if let Some(s) = styles.get((n - 100) as usize) {
                let sid = s.id.clone();
                model::change(|m| m.select(&sid));
            }
        }
        _ => {}
    }
}
fn build_menu(inner: &Inner) -> Hmenu {
    let enabled = model::get(|m| m.settings.enabled);
    let sounds = model::get(|m| m.settings.sounds);
    let yarn = inner.overlay.lock().map(|o| o.has_yarn()).unwrap_or(false);
    let (styles, selected) = model::get(|m| (m.all(), m.current.id.clone()));
    let text = |k: &str| crate::lang::l(k, &[]);
    unsafe {
        let menu = CreatePopupMenu();
        let w = wide(&text(if enabled { "menu.off" } else { "menu.on" }));
        AppendMenuW(menu, 0, 1, w.as_ptr());
        AppendMenuW(menu, 0x800, 0, std::ptr::null());
        let style_menu = CreatePopupMenu();
        for (i, s) in styles.iter().enumerate() {
            let w = wide(&s.title());
            AppendMenuW(
                style_menu,
                if s.id == selected { 0x8 } else { 0 },
                100 + i,
                w.as_ptr(),
            );
        }
        let stw = wide(&text("menu.style"));
        AppendMenuW(menu, 0x10, style_menu as usize, stw.as_ptr());
        let wy = wide(&text(if yarn {
            "menu.yarnAway"
        } else {
            "menu.yarnThrow"
        }));
        AppendMenuW(menu, if enabled { 0 } else { 2 }, 2, wy.as_ptr());
        let ws = wide(&format!(
            "{} ({})",
            if sounds { "Audio On" } else { "Audio Off" },
            text("menu.sounds")
        ));
        AppendMenuW(menu, if sounds { 0x8 } else { 0 }, 3, ws.as_ptr());
        AppendMenuW(menu, 0x800, 0, std::ptr::null());
        let wc = wide(&text("menu.customize"));
        AppendMenuW(menu, 0, 4, wc.as_ptr());
        let wq = wide(&text("menu.quit"));
        AppendMenuW(menu, 0, 5, wq.as_ptr());
        menu
    }
}
fn run_menu(menu: Hmenu, x: i32, y: i32, hwnd: Hwnd) -> u32 {
    unsafe {
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenuEx(menu, 0x100 | 0x2, x, y, hwnd, std::ptr::null());
        PostMessageW(hwnd, 0, 0, 0);
        DestroyMenu(menu);
        if id > 0 {
            id as u32
        } else {
            0
        }
    }
}
