#![allow(dead_code, non_snake_case)]
use std::ffi::c_void;
pub type Hwnd = *mut c_void;
pub type Hdc = *mut c_void;
pub type Hinst = *mut c_void;
pub type Hmenu = *mut c_void;
pub type Hicon = *mut c_void;
pub type Hbmp = *mut c_void;
pub type Handle = *mut c_void;
pub type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub w: i32,
    pub h: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BLEND {
    pub op: u8,
    pub flags: u8,
    pub alpha: u8,
    pub format: u8,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: Hwnd,
    pub message: u32,
    pub w: usize,
    pub l: isize,
    pub time: u32,
    pub p: POINT,
    pub extra: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CURSORINFO {
    pub size: i32,
    pub flags: i32,
    pub cursor: Hicon,
    pub p: POINT,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWDEVICE {
    pub page: u16,
    pub usage: u16,
    pub flags: i32,
    pub target: Hwnd,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LASTINPUT {
    pub size: i32,
    pub time: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GUITHREAD {
    pub size: i32,
    pub flags: i32,
    pub active: Hwnd,
    pub focus: Hwnd,
    pub capture: Hwnd,
    pub menu_owner: Hwnd,
    pub move_size: Hwnd,
    pub caret: Hwnd,
    pub rc: RECT,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ICONINFO {
    pub icon: i32,
    pub x: i32,
    pub y: i32,
    pub mask: Hbmp,
    pub color: Hbmp,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MOUSEINPUT {
    pub typ: usize,
    pub dx: i32,
    pub dy: i32,
    pub data: i32,
    pub flags: i32,
    pub time: i32,
    pub extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MONITORINFO {
    pub size: i32,
    pub all: RECT,
    pub work: RECT,
    pub flags: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFO {
    pub size: i32,
    pub w: i32,
    pub h: i32,
    pub planes: i16,
    pub bpp: i16,
    pub compression: i32,
    pub image: i32,
    pub xppm: i32,
    pub yppm: i32,
    pub used: i32,
    pub important: i32,
    pub color: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct WNDCLASSEXW {
    pub cb_size: u32,
    pub style: u32,
    pub wnd_proc: Option<WndProc>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: Hinst,
    pub icon: Hicon,
    pub cursor: Hicon,
    pub background: *mut c_void,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub icon_small: Hicon,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PAINTSTRUCT {
    pub hdc: Hdc,
    pub erase: i32,
    pub rc: RECT,
    pub restore: i32,
    pub inc_update: i32,
    pub rgb_reserved: [u8; 32],
}

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_HSCROLL: u32 = 0x0114;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_INPUT: u32 = 0x00FF;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_USER: u32 = 0x0400;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
pub const SW_SHOWNA: i32 = 8;
pub const SW_HIDE: i32 = 0;

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex: u32,
        cls: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: Hmenu,
        inst: Hinst,
        param: *mut c_void,
    ) -> Hwnd;
    pub fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    pub fn DestroyWindow(h: Hwnd) -> i32;
    pub fn ShowWindow(h: Hwnd, how: i32) -> i32;
    pub fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn UpdateLayeredWindow(
        h: Hwnd,
        dst: Hdc,
        at: *mut POINT,
        size: *mut SIZE,
        src: Hdc,
        from: *mut POINT,
        key: i32,
        blend: *mut BLEND,
        flags: u32,
    ) -> i32;
    pub fn PeekMessageW(m: *mut MSG, h: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    pub fn GetMessageW(m: *mut MSG, h: Hwnd, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(m: *const MSG) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> isize;
    pub fn PostMessageW(h: Hwnd, m: u32, w: usize, l: isize) -> i32;
    pub fn PostQuitMessage(code: i32);
    pub fn SendMessageW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    pub fn GetCursorPos(p: *mut POINT) -> i32;
    pub fn GetCursorInfo(c: *mut CURSORINFO) -> i32;
    pub fn LoadCursorW(inst: Hinst, name: *const u16) -> Hicon;
    pub fn SetSystemCursor(c: Hicon, id: u32) -> i32;
    pub fn CreateIconIndirect(i: *const ICONINFO) -> Hicon;
    pub fn DestroyIcon(i: Hicon) -> i32;
    pub fn DrawIconEx(
        dc: Hdc,
        x: i32,
        y: i32,
        icon: Hicon,
        w: i32,
        h: i32,
        step: i32,
        brush: *mut c_void,
        flags: u32,
    ) -> i32;
    pub fn SystemParametersInfoW(action: u32, p: u32, v: *mut c_void, win_ini: u32) -> i32;
    pub fn GetAsyncKeyState(k: i32) -> i16;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn RegisterRawInputDevices(d: *const RAWDEVICE, n: u32, size: u32) -> i32;
    pub fn GetRawInputData(h: Hwnd, cmd: u32, data: *mut u8, size: *mut u32, header: u32) -> u32;
    pub fn GetLastInputInfo(l: *mut LASTINPUT) -> i32;
    pub fn GetGUIThreadInfo(t: u32, g: *mut GUITHREAD) -> i32;
    pub fn GetForegroundWindow() -> Hwnd;
    pub fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
    pub fn OpenInputDesktop(flags: u32, inherit: i32, access: u32) -> Handle;
    pub fn CloseDesktop(d: Handle) -> i32;
    pub fn MonitorFromPoint(p: POINT, flags: u32) -> Handle;
    pub fn GetMonitorInfoW(m: Handle, i: *mut MONITORINFO) -> i32;
    pub fn RegisterHotKey(h: Hwnd, id: i32, mods: u32, key: u32) -> i32;
    pub fn UnregisterHotKey(h: Hwnd, id: i32) -> i32;
    pub fn SendInput(n: u32, i: *const MOUSEINPUT, size: i32) -> u32;
    pub fn SetForegroundWindow(h: Hwnd) -> i32;
    pub fn GetClientRect(h: Hwnd, r: *mut RECT) -> i32;
    pub fn GetWindowRect(h: Hwnd, r: *mut RECT) -> i32;
    pub fn InvalidateRect(h: Hwnd, r: *const RECT, erase: i32) -> i32;
    pub fn BeginPaint(h: Hwnd, p: *mut PAINTSTRUCT) -> Hdc;
    pub fn EndPaint(h: Hwnd, p: *const PAINTSTRUCT) -> i32;
    pub fn GetDC(h: Hwnd) -> Hdc;
    pub fn ReleaseDC(h: Hwnd, dc: Hdc) -> i32;
    pub fn FillRect(dc: Hdc, r: *const RECT, brush: Hbmp) -> i32;
    pub fn DrawTextW(dc: Hdc, s: *const u16, n: i32, r: *mut RECT, fmt: u32) -> i32;
    pub fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    pub fn GetDpiForWindow(h: Hwnd) -> u32;
    pub fn GetWindowLongPtrW(h: Hwnd, idx: i32) -> isize;
    pub fn SetWindowLongPtrW(h: Hwnd, idx: i32, val: isize) -> isize;
    pub fn LoadIconW(inst: Hinst, name: *const u16) -> Hicon;
    pub fn SetTimer(h: Hwnd, id: usize, ms: u32, cb: usize) -> usize;
    pub fn KillTimer(h: Hwnd, id: usize) -> i32;
    pub fn GetMessageTime() -> u32;
    pub fn SetFocus(h: Hwnd) -> Hwnd;
    pub fn SetCapture(h: Hwnd) -> Hwnd;
    pub fn ReleaseCapture() -> i32;
    pub fn ScreenToClient(h: Hwnd, p: *mut POINT) -> i32;
    pub fn ClientToScreen(h: Hwnd, p: *mut POINT) -> i32;
    pub fn MoveWindow(h: Hwnd, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    pub fn EnableWindow(h: Hwnd, en: i32) -> i32;
    pub fn SetWindowTextW(h: Hwnd, s: *const u16) -> i32;
    pub fn GetWindowTextW(h: Hwnd, s: *mut u16, n: i32) -> i32;
    pub fn IsWindowVisible(h: Hwnd) -> i32;
    pub fn IsWindow(h: Hwnd) -> i32;
    pub fn DisableProcessWindowsGhosting();
    pub fn MessageBoxW(h: Hwnd, text: *const u16, caption: *const u16, typ: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: Hdc) -> Hdc;
    pub fn CreateDIBSection(
        dc: Hdc,
        bi: *const BITMAPINFO,
        usage: u32,
        bits: *mut *mut c_void,
        section: Handle,
        offset: u32,
    ) -> Hbmp;
    pub fn SelectObject(dc: Hdc, o: *mut c_void) -> *mut c_void;
    pub fn DeleteObject(o: *mut c_void) -> i32;
    pub fn DeleteDC(dc: Hdc) -> i32;
    pub fn GdiFlush() -> i32;
    pub fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const u8) -> Hbmp;
    pub fn CreateSolidBrush(color: u32) -> Hbmp;
    pub fn SetTextColor(dc: Hdc, color: u32) -> u32;
    pub fn SetBkColor(dc: Hdc, color: u32) -> u32;
    pub fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    pub fn BitBlt(
        dst: Hdc,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: Hdc,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    pub fn GetCurrentProcess() -> Handle;
    pub fn CloseHandle(h: Handle) -> i32;
    pub fn OpenProcessToken(proc: Handle, access: u32, token: *mut Handle) -> i32;
    pub fn GetTokenInformation(
        token: Handle,
        what: i32,
        value: *mut c_void,
        size: u32,
        used: *mut u32,
    ) -> i32;
    pub fn GetModuleHandleW(name: *const u16) -> Hinst;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetCurrentThreadId() -> u32;
    pub fn Sleep(ms: u32);
    pub fn GetTickCount64() -> u64;
    pub fn SetEvent(e: Handle) -> i32;
    pub fn CreateEventW(attr: *mut c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
    pub fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
}
#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(
        key: Handle,
        sub: *const u16,
        opt: u32,
        access: u32,
        out: *mut Handle,
    ) -> i32;
    pub fn RegSetValueExW(
        key: Handle,
        name: *const u16,
        r: u32,
        typ: u32,
        data: *const u8,
        len: u32,
    ) -> i32;
    pub fn RegDeleteValueW(key: Handle, name: *const u16) -> i32;
    pub fn RegCloseKey(key: Handle) -> i32;
    pub fn RegQueryValueExW(
        key: Handle,
        name: *const u16,
        r: *mut u32,
        typ: *mut u32,
        data: *mut u8,
        len: *mut u32,
    ) -> i32;
}
#[link(name = "shcore")]
extern "system" {
    pub fn GetDpiForMonitor(m: Handle, typ: u32, x: *mut u32, y: *mut u32) -> i32;
}
#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmFlush() -> i32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn SHQueryUserNotificationState(state: *mut i32) -> i32;
}
#[link(name = "winmm")]
extern "system" {
    pub fn timeBeginPeriod(ms: u32) -> u32;
}
#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(ofn: *mut c_void) -> i32;
    pub fn GetSaveFileNameW(ofn: *mut c_void) -> i32;
    pub fn ChooseColorW(cc: *mut c_void) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(
        hwnd: Hwnd,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> Hwnd;
    pub fn Shell_NotifyIconW(msg: u32, data: *mut NOTIFYICONDATAW) -> i32;
}
#[link(name = "user32")]
extern "system" {
    pub fn CreatePopupMenu() -> Hmenu;
    pub fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenuEx(
        menu: Hmenu,
        flags: u32,
        x: i32,
        y: i32,
        hwnd: Hwnd,
        tpm: *const c_void,
    ) -> i32;
    pub fn DestroyMenu(menu: Hmenu) -> i32;
    pub fn CheckMenuItem(menu: Hmenu, id: u32, flags: u32) -> u32;
    pub fn GetMessagePos() -> u32;
    pub fn SetProcessDPIAware() -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(attr: *mut c_void, owner: i32, name: *const u16) -> Handle;
    pub fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> Handle;
    pub fn GetLastError() -> u32;
    pub fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> Handle;
    pub fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cb_size: u32,
    pub hwnd: Hwnd,
    pub id: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: Hicon,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub timeout_or_version: u32,
    pub info_title: [u16; 64],
    pub info_flags: u32,
    pub guid: [u32; 4],
    pub balloon_icon: Hicon,
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
pub fn hicon_from_surface(s: &crate::renderer::Surface) -> Hicon {
    let w = s.w;
    let h = s.h;
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    unsafe {
        std::ptr::copy_nonoverlapping(s.bits, pixels.as_mut_ptr(), pixels.len());
    }
    let row = (w + 15) / 16 * 2;
    let mask = vec![0u8; (row * h) as usize];
    unsafe {
        let info = ICONINFO {
            icon: 1,
            x: w / 2,
            y: h / 2,
            mask: CreateBitmap(w, h, 1, 1, mask.as_ptr()),
            color: CreateBitmap(w, h, 1, 32, pixels.as_ptr()),
        };
        let c = CreateIconIndirect(&info);
        DeleteObject(info.mask);
        DeleteObject(info.color);
        c
    }
}
pub type Handler = Box<dyn FnMut(Hwnd, u32, usize, isize) -> isize>;
static CLASS_ONCE: std::sync::Once = std::sync::Once::new();
unsafe extern "system" fn generic_proc(hwnd: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    if msg == 0x0081 {
        // WM_NCCREATE: lparam is CREATESTRUCTW*, whose first field is our handler pointer
        let params = *(l as *const isize);
        SetWindowLongPtrW(hwnd, -21, params);
        return 1;
    }
    let ptr = GetWindowLongPtrW(hwnd, -21) as *mut Handler;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let res = unsafe { (*ptr)(hwnd, msg, w, l) };
    if msg == 0x0082 {
        // WM_NCDESTROY
        SetWindowLongPtrW(hwnd, -21, 0);
        drop(unsafe { Box::from_raw(ptr) });
    }
    res
}
pub fn ensure_class() {
    CLASS_ONCE.call_once(|| unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let name = wide("CatCursorRustWindow");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            wnd_proc: Some(generic_proc),
            instance: inst,
            cursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
            class_name: name.as_ptr(),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        // remember name for life
        std::mem::forget(name);
    });
}
pub fn create_window(
    ex: u32,
    style: u32,
    title: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: Hwnd,
    handler: Handler,
) -> Hwnd {
    ensure_class();
    let cls = wide("CatCursorRustWindow");
    let t = wide(title);
    let p = Box::into_raw(Box::new(handler));
    unsafe {
        CreateWindowExW(
            ex,
            cls.as_ptr(),
            t.as_ptr(),
            style,
            x,
            y,
            w,
            h,
            parent,
            std::ptr::null_mut(),
            GetModuleHandleW(std::ptr::null()),
            p as *mut c_void,
        )
    }
}
pub const HKEY_CURRENT_USER: Handle = (0x80000001u32 as i32 as isize) as *mut c_void;
pub fn scale(p: POINT) -> f64 {
    let m = unsafe { MonitorFromPoint(p, 2) };
    let mut x = 0u32;
    let mut y = 0u32;
    if !m.is_null() && unsafe { GetDpiForMonitor(m, 0, &mut x, &mut y) } == 0 && x > 0 {
        x as f64 / 96.0
    } else {
        1.0
    }
}
pub fn down(key: i32) -> bool {
    (unsafe { GetAsyncKeyState(key) } as u32 & 0x8000) != 0
}
