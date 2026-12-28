#![allow(dead_code, non_snake_case)]
use crate::cursor::{self, Hearing};
use crate::follower::{Follower, MouseSample, P2};
use crate::gfx::{Brush, Pen};
use crate::maths::*;
use crate::model;
use crate::pose::Act;
use crate::renderer::{self, Surface};
use crate::rig;
use crate::still;
use crate::style::{self, Plaything};
use crate::win::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Layer {
    pub hwnd: Hwnd,
    pub surface: Option<Surface>,
}
impl Layer {
    pub fn new(clickable: bool) -> Layer {
        let ex = WS_EX_LAYERED
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | if clickable { 0 } else { WS_EX_TRANSPARENT };
        let hwnd = create_window(
            ex,
            WS_POPUP,
            "Cat Cursor layer",
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            Box::new(|h, m, w, l| unsafe {
                if m == WM_ERASEBKGND {
                    return 1;
                }
                DefWindowProcW(h, m, w, l)
            }),
        );
        Layer {
            hwnd,
            surface: None,
        }
    }
    pub fn canvas(&mut self, w: i32, h: i32) -> &Surface {
        let need = match &self.surface {
            Some(s) => s.w != w || s.h != h,
            None => true,
        };
        if need {
            self.surface = Some(Surface::new(w, h));
        }
        self.surface.as_ref().unwrap()
    }
    pub fn present(&self, x: i32, y: i32, alpha: f64) {
        let Some(s) = &self.surface else {
            return;
        };
        let mut at = POINT { x, y };
        let mut zero = POINT { x: 0, y: 0 };
        let mut size = SIZE { w: s.w, h: s.h };
        let mut b = BLEND {
            op: 0,
            flags: 0,
            alpha: (255.0 * alpha.max(0.0).min(1.0)).round() as u8,
            format: 1,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                std::ptr::null_mut(),
                &mut at,
                &mut size,
                s.dc,
                &mut zero,
                0,
                &mut b,
                2,
            );
        }
    }
    pub fn show(&self, on: bool) {
        unsafe {
            ShowWindow(self.hwnd, if on { SW_SHOWNA } else { SW_HIDE });
        }
    }
    pub fn raise(&self) {
        unsafe {
            SetWindowPos(self.hwnd, -1isize as Hwnd, 0, 0, 0, 0, 0x413);
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
        self.surface = None;
    }
}

#[derive(Default)]
struct EarsState {
    left: i32,
    right: i32,
    other: i32,
    events: i32,
    scroll: f64,
}
pub struct Ears {
    hwnd: Hwnd,
    state: Rc<RefCell<EarsState>>,
    pub registered: bool,
}
impl Ears {
    pub fn new() -> Ears {
        let state = Rc::new(RefCell::new(EarsState::default()));
        let s2 = state.clone();
        let hwnd = create_window(
            0,
            0,
            "",
            0,
            0,
            0,
            0,
            -3isize as Hwnd,
            Box::new(move |h, m, w, l| unsafe {
                if m == WM_INPUT {
                    let mut b = [0u8; 128];
                    let mut n = b.len() as u32;
                    let head = 8 + 2 * std::mem::size_of::<usize>() as u32;
                    if GetRawInputData(l as Hwnd, 0x10000003, b.as_mut_ptr(), &mut n, head) > 0
                        && i32::from_le_bytes([b[0], b[1], b[2], b[3]]) == 0
                    {
                        let mut st = s2.borrow_mut();
                        st.events += 1;
                        let f = u16::from_le_bytes([b[head as usize + 4], b[head as usize + 5]]);
                        let d = i16::from_le_bytes([b[head as usize + 6], b[head as usize + 7]]);
                        if f & 1 != 0 {
                            st.left += 1;
                        }
                        if f & 4 != 0 {
                            st.right += 1;
                        }
                        if f & 0x10 != 0 {
                            st.other += 1;
                        }
                        if f & 0xC00 != 0 {
                            st.scroll += d as f64 / 120.0 * 6.0;
                        }
                    }
                }
                DefWindowProcW(h, m, w, l)
            }),
        );
        let dev = RAWDEVICE {
            page: 1,
            usage: 2,
            flags: 0x100,
            target: hwnd,
        };
        let registered = unsafe {
            RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWDEVICE>() as u32) != 0
        };
        Ears {
            hwnd,
            state,
            registered,
        }
    }
    pub fn take(&self) -> EarsState {
        let mut s = self.state.borrow_mut();
        let out = EarsState {
            left: s.left,
            right: s.right,
            other: s.other,
            events: s.events,
            scroll: s.scroll,
        };
        s.left = 0;
        s.right = 0;
        s.other = 0;
        s.events = 0;
        s.scroll = 0.0;
        out
    }
}
impl Drop for Ears {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

struct AskerState {
    stop: AtomicBool,
    game: AtomicBool,
    volume: Mutex<Option<f32>>,
    failed: Mutex<Option<String>>,
}
pub struct Asker {
    state: Arc<AskerState>,
    _handle: Option<std::thread::JoinHandle<()>>,
}
impl Asker {
    pub fn new() -> Asker {
        let state = Arc::new(AskerState {
            stop: AtomicBool::new(false),
            game: AtomicBool::new(false),
            volume: Mutex::new(None),
            failed: Mutex::new(None),
        });
        let st = state.clone();
        let handle = std::thread::Builder::new()
            .name("asker".into())
            .spawn(move || {
                while !st.stop.load(Ordering::Relaxed) {
                    let v = cursor::volume_read();
                    *st.volume.lock().unwrap() = v;
                    let mut q = 0i32;
                    let game = unsafe { SHQueryUserNotificationState(&mut q) == 0 && q == 3 };
                    st.game.store(game, Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(200));
                }
            })
            .ok();
        Asker {
            state,
            _handle: handle,
        }
    }
    pub fn volume(&self) -> Option<f32> {
        *self.state.volume.lock().unwrap()
    }
    pub fn game(&self) -> bool {
        self.state.game.load(Ordering::Relaxed)
    }
    pub fn failed(&self) -> Option<String> {
        self.state.failed.lock().unwrap().clone()
    }
}
impl Drop for Asker {
    fn drop(&mut self) {
        self.state.stop.store(true, Ordering::Relaxed);
    }
}

pub struct Overlay {
    stop: Arc<AtomicBool>,
    yarn_req: Arc<AtomicBool>,
    yarn_present: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
    pub failed: Arc<Mutex<Option<String>>>,
}
impl Overlay {
    pub fn new() -> Overlay {
        Overlay {
            stop: Arc::new(AtomicBool::new(false)),
            yarn_req: Arc::new(AtomicBool::new(false)),
            yarn_present: Arc::new(AtomicBool::new(false)),
            handle: None,
            failed: Arc::new(Mutex::new(None)),
        }
    }
    pub fn running(&self) -> bool {
        self.handle.is_some()
    }
    pub fn has_yarn(&self) -> bool {
        self.yarn_present.load(Ordering::Relaxed)
    }
    pub fn toggle_yarn(&self) {
        self.yarn_req.store(true, Ordering::Relaxed);
    }
    pub fn start(&mut self) {
        if self.handle.is_some() {
            return;
        }
        self.stop.store(false, Ordering::Relaxed);
        let stop = self.stop.clone();
        let yarn_req = self.yarn_req.clone();
        let yarn_present = self.yarn_present.clone();
        let failed = self.failed.clone();
        self.handle = std::thread::Builder::new()
            .name("cat".into())
            .spawn(move || {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    loop_run(stop, yarn_req, yarn_present)
                }));
                if let Err(e) = r {
                    let msg = if let Some(s) = e.downcast_ref::<String>() {
                        s.clone()
                    } else if let Some(s) = e.downcast_ref::<&str>() {
                        s.to_string()
                    } else {
                        "overlay failed".into()
                    };
                    *failed.lock().unwrap() = Some(msg);
                    cursor::restore(true);
                }
            })
            .ok();
    }
    pub fn stop(&mut self) {
        if self.handle.is_none() {
            return;
        }
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        self.yarn_present.store(false, Ordering::Relaxed);
        cursor::restore(false);
        renderer::unload();
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        self.stop();
    }
}

fn loop_run(stop: Arc<AtomicBool>, yarn_req: Arc<AtomicBool>, yarn_present: Arc<AtomicBool>) {
    unsafe {
        timeBeginPeriod(1);
    }
    let mut win = Layer::new(false);
    let ears = Ears::new();
    let asker = Asker::new();
    let mut yarn = Yarn::new();
    let mut follower = Follower::default();
    let mut at = POINT::default();
    unsafe {
        GetCursorPos(&mut at);
    }
    let mut prev_at = at;
    let mut raw_ok = ears.registered;
    let mut raw_misses = 0u32;
    let mut prev_mouse_down = false;
    let mut last_mouse = -10.0f64;
    let mut type_tick: Option<f64> = None;
    let mut s = scale(at);
    let mut before = 0.0f64;
    let mut slow = 1.0;
    let mut raise_v = 0.0;
    let mut fade = 1.0f64;
    follower.jump(P2::new(at.x as f64 / s + 60.0, -(at.y as f64) / s + 30.0));
    win.canvas(8, 8).clear();
    win.present(at.x, at.y, 0.0);
    win.show(true);
    let mut volume: Option<f32> = None;
    let mut said: Option<f32> = None;
    let mut busy = false;
    let mut menu = false;
    let mut typing = false;
    let mut away = false;
    let mut swapped = false;
    let mut deaf = false;
    let mut last_input = 0u32;
    let mut pointer = String::new();
    let mut clock = Instant::now();
    let mut unloaded = false;
    while !stop.load(Ordering::Relaxed) {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if yarn_req.swap(false, Ordering::Relaxed) {
            if yarn.present() {
                yarn.remove();
            } else {
                yarn.toss();
            }
        }
        let now = clock.elapsed().as_secs_f64();
        let dt = (now - before).max(0.001).min(0.05);
        before = now;
        slow += dt;
        raise_v += dt;
        let mut ci: CURSORINFO = unsafe { std::mem::zeroed() };
        ci.size = std::mem::size_of::<CURSORINFO>() as i32;
        let known;
        let cursor;
        unsafe {
            GetCursorPos(&mut at);
            known = GetCursorInfo(&mut ci) != 0;
            cursor = ci.cursor;
        }
        if slow > 0.2 {
            slow = 0.0;
            swapped = unsafe { GetSystemMetrics(23) } != 0;
            let s2 = scale(at);
            if (s2 - s).abs() > 1e-6 {
                follower.jump(P2::new(follower.pos.x * s / s2, follower.pos.y * s / s2));
                s = s2;
            }
            let v = asker.volume();
            if let (Some(a), Some(b)) = (v, volume) {
                if (a - b).abs() > 0.004 {
                    said = Some(a);
                }
            }
            volume = v;
            busy = known && (cursor == cursor::starting() || cursor == cursor::wait_cursor());
            let mut gt: GUITHREAD = unsafe { std::mem::zeroed() };
            gt.size = std::mem::size_of::<GUITHREAD>() as i32;
            menu = unsafe { GetGUIThreadInfo(0, &mut gt) != 0 && (gt.flags & 0x14) != 0 };
            away = asker.game();
            let hears = cursor::reach_now();
            deaf = hears != Hearing::All;
            away |= hears == Hearing::Elsewhere;
            if !away {
                win.raise();
            }
        }
        let mut li: LASTINPUT = unsafe { std::mem::zeroed() };
        li.size = 8;
        unsafe {
            GetLastInputInfo(&mut li);
        }
        let mouse_moved = at.x != prev_at.x || at.y != prev_at.y;
        prev_at = at;
        let mouse_down = down(1) || down(2) || down(4);
        let mouse_pressed = mouse_down && !prev_mouse_down;
        prev_mouse_down = mouse_down;
        if mouse_moved || mouse_down {
            last_mouse = now;
        }
        let last_changed = li.time != last_input;
        let raw_events = ears.state.borrow().events;
        if raw_ok && raw_events > 0 {
            raw_misses = 0;
        } else if raw_ok && last_changed && (mouse_moved || mouse_pressed) {
            raw_misses += 1;
            if raw_misses >= 2 {
                raw_ok = false;
            }
        }
        let typed = last_changed
            && raw_events == 0
            && raw_ok
            && !mouse_down
            && now - last_mouse > 0.35;
        last_input = li.time;
        if mouse_moved || mouse_down || !raw_ok || deaf {
            type_tick = None;
        }
        if typed && !deaf && model::get(|mm| mm.settings.hide_typing) {
            match type_tick {
                Some(t) if now - t <= 2.0 => {
                    type_tick = None;
                    if follower.idle > 0.3 {
                        typing = true;
                    }
                }
                _ => type_tick = Some(now),
            }
        }
        let ears_data = ears.take();
        let m = MouseSample {
            p: P2::new(at.x as f64 / s, -(at.y as f64) / s),
            left: down(if swapped { 2 } else { 1 }),
            right: down(if swapped { 1 } else { 2 }),
            other: down(4),
            left_clicks: if swapped {
                ears_data.right
            } else {
                ears_data.left
            },
            right_clicks: if swapped {
                ears_data.left
            } else {
                ears_data.right
            },
            other_clicks: ears_data.other,
            scroll: ears_data.scroll,
            volume: said.take(),
            busy,
            small: menu,
            typed,
        };
        let (set, style) = model::get(|mm| (mm.settings.clone(), mm.current.clone()));
        if !set.hide_typing {
            typing = false;
        }
        let k = set.size / 100.0;
        follower.size = k;
        follower.allow_sleep = set.naps;
        follower.toy = Plaything::from_saved(&set.toy);
        let was = follower.pos;
        follower.step(dt, &m);
        if let Some(cue) = follower.cue {
            if set.sounds {
                crate::sounds::play(cue, style.animal, set.sound_volume as f32);
            }
        }
        if follower.idle < 0.05 || deaf || follower.calm > 30.0 && follower.anim.act == Act::Play {
            typing = false;
        }
        let want = if !set.hide_pointer || away {
            "own".to_string()
        } else {
            format!(
                "{}{}",
                if set.show_dot && !typing {
                    "dot"
                } else {
                    "none"
                },
                s
            )
        };
        if want != pointer || raise_v > 2.0 {
            if want == "own" {
                cursor::restore(false);
            } else {
                cursor::replace(want.starts_with("dot"), s);
            }
            pointer = want.clone();
        }
        if raise_v > 2.0 {
            raise_v = 0.0;
        }
        fade += ((if typing || away { 0.0 } else { 1.0 }) - fade) * (1.0 - (-10.0 * dt).exp());
        let z = s * k * follower.shrink;
        let x0 = follower.pos.x * s - rig::ORIGIN_X as f64 * z;
        let y0 = -follower.pos.y * s + rig::ORIGIN_Y as f64 * z;
        let left = x0.floor() as i32;
        let bottom = y0.ceil() as i32;
        let w = (rig::CANVAS_W as f64 * z).ceil() as i32 + 1;
        let h = (rig::CANVAS_H as f64 * z).ceil() as i32 + 1;
        if fade > 0.01 {
            let c = win.canvas(w, h);
            still::live(
                c,
                &follower.anim,
                &style,
                z as f32,
                ((left as f64 - x0) / z) as f32,
                ((y0 - bottom as f64) / z) as f32,
                false,
            );
            win.present(left, bottom - h, fade * set.opacity);
            unloaded = false;
        } else {
            win.present(left, bottom - h, 0.0);
            if !unloaded && !model::STUDIO_OPEN.load(Ordering::Relaxed) {
                renderer::unload();
                unloaded = true;
            }
        }
        yarn.step(dt, at, m.left, s);
        yarn_present.store(yarn.present(), Ordering::Relaxed);
        let quiet = follower.idle > 1.5
            && hypot64(follower.pos.x - was.x, follower.pos.y - was.y) < 0.05
            && !yarn.moving()
            && follower.anim.act != Act::Play;
        if follower.anim.act == Act::Sleep && follower.idle > 45.0 || fade < 0.01 {
            std::thread::sleep(Duration::from_millis(55));
        } else if quiet {
            std::thread::sleep(Duration::from_millis(26));
        } else if unsafe { DwmFlush() } != 0 {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    yarn.remove();
}

pub struct Yarn {
    win: Option<Layer>,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    spin: f64,
    lx: f64,
    ly: f64,
    s: f64,
    grabbed: Rc<Cell<bool>>,
    gone: Rc<Cell<bool>>,
    red: bool,
}
impl Yarn {
    pub fn new() -> Yarn {
        Yarn {
            win: None,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
            lx: 0.0,
            ly: 0.0,
            s: 1.0,
            grabbed: Rc::new(Cell::new(false)),
            gone: Rc::new(Cell::new(false)),
            red: false,
        }
    }
    pub fn present(&self) -> bool {
        self.win.is_some()
    }
    pub fn moving(&self) -> bool {
        self.win.is_some() && (self.grabbed.get() || hypot64(self.vx, self.vy) > 3.0)
    }
    pub fn toss(&mut self) {
        let mut p = POINT::default();
        unsafe {
            GetCursorPos(&mut p);
        }
        self.s = scale(p);
        self.gone.set(false);
        if self.win.is_none() {
            let grabbed = self.grabbed.clone();
            let gone = self.gone.clone();
            let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
            let hwnd = create_window(
                ex,
                WS_POPUP,
                "Cat Cursor yarn",
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                Box::new(move |h, m, w, l| unsafe {
                    if m == 0x201 {
                        grabbed.set(true);
                        return 0;
                    }
                    if m == 0x204 {
                        gone.set(true);
                        return 0;
                    }
                    if m == WM_ERASEBKGND {
                        return 1;
                    }
                    DefWindowProcW(h, m, w, l)
                }),
            );
            self.win = Some(Layer {
                hwnd,
                surface: None,
            });
        }
        self.x = p.x as f64;
        self.y = p.y as f64;
        self.lx = self.x;
        self.ly = self.y;
        let dir = if random(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
        self.vx = random(380.0, 620.0) * dir * self.s;
        self.vy = random(-300.0, 300.0) * self.s;
        self.paint();
        if let Some(w) = &self.win {
            w.show(true);
            w.raise();
        }
    }
    pub fn remove(&mut self) {
        self.win = None;
        self.grabbed.set(false);
    }
    pub fn step(&mut self, dt: f64, p: POINT, held: bool, scale: f64) {
        if self.win.is_none() {
            return;
        }
        if self.gone.get() {
            self.remove();
            return;
        }
        let px = (p.x as f64 - self.lx) / dt;
        let py = (p.y as f64 - self.ly) / dt;
        let r = 17.0 * self.s;
        self.lx = p.x as f64;
        self.ly = p.y as f64;
        let was = self.moving();
        if self.grabbed.get() {
            if held {
                self.vx += (px - self.vx) * 0.35;
                self.vy += (py - self.vy) * 0.35;
                self.spin += (p.x as f64 - self.x) / r;
                self.x = p.x as f64;
                self.y = p.y as f64;
            } else {
                self.grabbed.set(false);
                let sp = hypot64(self.vx, self.vy);
                let top = 1600.0 * self.s;
                if sp > top {
                    self.vx *= top / sp;
                    self.vy *= top / sp;
                }
            }
        } else {
            let ox = self.x - p.x as f64;
            let oy = self.y - p.y as f64;
            let d = hypot64(ox, oy);
            let sp = hypot64(px, py);
            if !held && d < r + 4.0 && sp > 420.0 * self.s {
                let n = d.max(1.0);
                let push = min(700.0 * self.s as f32, (sp * 0.45) as f32) as f64;
                self.vx = ox / n * push * 0.4 + px / sp * push;
                self.vy = oy / n * push * 0.4 + py / sp * push;
            }
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            self.spin += self.vx * dt / r;
            let f = (-1.5 * dt).exp();
            self.vx *= f;
            self.vy *= f;
            if hypot64(self.vx, self.vy) < 3.0 {
                self.vx = 0.0;
                self.vy = 0.0;
            }
            let mut i = MONITORINFO {
                size: 40,
                ..Default::default()
            };
            let mon = unsafe {
                MonitorFromPoint(
                    POINT {
                        x: self.x as i32,
                        y: self.y as i32,
                    },
                    2,
                )
            };
            unsafe {
                GetMonitorInfoW(mon, &mut i);
            }
            let b = i.work;
            if self.x < b.l as f64 + r {
                self.x = b.l as f64 + r;
                self.vx = self.vx.abs() * 0.7;
            }
            if self.x > b.r as f64 - r {
                self.x = b.r as f64 - r;
                self.vx = -self.vx.abs() * 0.7;
            }
            if self.y < b.t as f64 + r {
                self.y = b.t as f64 + r;
                self.vy = self.vy.abs() * 0.7;
            }
            if self.y > b.b as f64 - r {
                self.y = b.b as f64 - r;
                self.vy = -self.vy.abs() * 0.7;
            }
        }
        if self.moving() || was || self.red != model::red() {
            self.paint();
        }
    }
    fn paint(&mut self) {
        self.red = model::red();
        let n = (64.0 * self.s) as i32;
        let Some(w) = &mut self.win else {
            return;
        };
        let c = w.canvas(n, n);
        c.clear();
        if let Some(g) = c.graphics() {
            crate::effects::setup(&g, n, self.s as f32, 0.0, 0.0);
            let gold = style::argb(if self.red { "C23A54" } else { "E5B437" }, 1.0);
            let dark = style::argb(if self.red { "8E2239" } else { "B98A1E" }, 1.0);
            if let Some(b) = Brush::new(0x24000000) {
                g.fill_ellipse(&b, 20.0, 11.0, 34.0, 11.0);
            }
            let white = Pen::new(0xFFFFFFFF, 4.6, true);
            g.draw_bezier(&white, 38.0, 18.0, 48.0, 8.0, 52.0, 22.0, 61.0, 15.0);
            if let Some(b) = Brush::new(0xFFFFFFFF) {
                g.fill_ellipse(
                    &b,
                    32.0 - 16.0 - 1.8,
                    32.0 - 16.0 - 1.8,
                    32.0 + 3.6,
                    32.0 + 3.6,
                );
            }
            let thread = Pen::new(gold, 2.0, true);
            g.draw_bezier(&thread, 38.0, 18.0, 48.0, 8.0, 52.0, 22.0, 61.0, 15.0);
            if let Some(b) = Brush::new(gold) {
                g.fill_ellipse(&b, 16.0, 16.0, 32.0, 32.0);
            }
            let clip = crate::gfx::Path::new();
            clip.ellipse(32.0 - 16.0 + 0.4, 32.0 - 16.0 + 0.4, 31.2, 31.2);
            g.set_clip(&clip);
            let dpen = Pen::new(dark, 1.1, false);
            for (turn, lines) in [(0.5f32, 5), (-1.0, 4), (2.2, 4)] {
                let st = g.save();
                g.translate(32.0, 32.0);
                g.rotate((turn - self.spin as f32) * 57.29578);
                for i in 0..lines {
                    let q = 3.0 + i as f32 * 3.2;
                    g.draw_bezier(
                        &dpen,
                        -16.0,
                        q - 5.0,
                        -16.0 / 3.0,
                        q + 3.0,
                        16.0 * 0.23,
                        q + 3.7,
                        16.0 * 0.7,
                        q - 3.0,
                    );
                }
                g.restore(st);
            }
            g.reset_clip();
            g.flush();
        }
        w.present(
            (self.x - n as f64 / 2.0) as i32,
            (self.y - n as f64 / 2.0) as i32,
            1.0,
        );
    }
}
