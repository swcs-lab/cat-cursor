#![allow(dead_code, non_snake_case)]
use crate::gfx::Image;
use crate::rig::{Prim, RigFrame, Uniforms};
use crate::win::*;
use std::ffi::{c_void, CString};
use std::sync::{Mutex, OnceLock};

pub struct Surface {
    pub w: i32,
    pub h: i32,
    pub bits: *mut u8,
    pub dc: Hdc,
    pub image: Option<Image>,
    dib: Hbmp,
    old: *mut c_void,
}
unsafe impl Send for Surface {}
impl Surface {
    pub fn new(w: i32, h: i32) -> Surface {
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let bi = BITMAPINFO {
                size: 40,
                w,
                h: -h,
                planes: 1,
                bpp: 32,
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let dib = CreateDIBSection(dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
            if dib.is_null() {
                panic!("Windows could not make a picture of {} x {}", w, h);
            }
            let old = SelectObject(dc, dib);
            let image = Image::from_scan0(
                w,
                h,
                w * 4,
                crate::gfx::PIXEL_FORMAT_32BPP_PARGB,
                bits as *mut u8,
            );
            Surface {
                w,
                h,
                bits: bits as *mut u8,
                dc,
                image,
                dib,
                old,
            }
        }
    }
    pub fn clear(&self) {
        unsafe {
            std::ptr::write_bytes(self.bits, 0, (self.w * self.h * 4) as usize);
        }
    }
    pub fn graphics(&self) -> Option<crate::gfx::Graphics> {
        self.image.as_ref().and_then(|i| i.graphics())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        self.image.take();
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.dib);
            DeleteDC(self.dc);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Tex2D {
    w: i32,
    h: i32,
    mips: i32,
    array: i32,
    format: i32,
    sample_count: i32,
    sample_quality: i32,
    usage: i32,
    bind: i32,
    cpu: i32,
    misc: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Buf {
    size: i32,
    usage: i32,
    bind: i32,
    cpu: i32,
    misc: i32,
    stride: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Mapped {
    data: *mut u8,
    row: i32,
    depth: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Viewport {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    min: f32,
    max: f32,
}

#[link(name = "d3d11")]
extern "system" {
    fn D3D11CreateDevice(
        adapter: *mut c_void,
        typ: i32,
        sw: *mut c_void,
        flags: u32,
        levels: *const i32,
        n_levels: u32,
        sdk: u32,
        dev: *mut *mut c_void,
        level: *mut i32,
        ctx: *mut *mut c_void,
    ) -> i32;
}
#[link(name = "d3dcompiler_47", kind = "raw-dylib")]
extern "system" {
    fn D3DCompile(
        src: *const u8,
        len: usize,
        name: *const i8,
        defines: *mut c_void,
        include: *mut c_void,
        entry: *const i8,
        target: *const i8,
        f1: u32,
        f2: u32,
        code: *mut *mut c_void,
        errors: *mut *mut c_void,
    ) -> i32;
}

unsafe fn vtbl<T: Copy>(ptr: *mut c_void, idx: usize) -> T {
    let vt = *(ptr as *mut *mut *const c_void);
    let f = *vt.add(idx);
    std::mem::transmute_copy(&f)
}
unsafe fn rel(p: *mut c_void) {
    if !p.is_null() {
        let release: unsafe extern "system" fn(*mut c_void) -> u32 = vtbl(p, 2);
        release(p);
    }
}
unsafe fn blob_ptr(b: *mut c_void) -> *const c_void {
    let f: unsafe extern "system" fn(*mut c_void) -> *const c_void = vtbl(b, 3);
    f(b)
}
unsafe fn blob_size(b: *mut c_void) -> usize {
    let f: unsafe extern "system" fn(*mut c_void) -> usize = vtbl(b, 4);
    f(b)
}
fn ok(hr: i32, what: &str) {
    if hr < 0 {
        panic!("{} failed (0x{:08X})", what, hr as u32);
    }
}

struct Target {
    w: i32,
    h: i32,
    tex: *mut c_void,
    rtv: *mut c_void,
    staging: *mut c_void,
    used: i64,
}
impl Target {
    fn free(&mut self) {
        unsafe {
            rel(self.rtv);
            rel(self.tex);
            rel(self.staging);
        }
        self.rtv = std::ptr::null_mut();
        self.tex = std::ptr::null_mut();
        self.staging = std::ptr::null_mut();
    }
}

pub struct Renderer {
    dev: *mut c_void,
    ctx: *mut c_void,
    vs: *mut c_void,
    ps: *mut c_void,
    cb_u: *mut c_void,
    cb_p: *mut c_void,
    targets: Vec<Target>,
    clock: i64,
    pub software: bool,
}
unsafe impl Send for Renderer {}

impl Renderer {
    fn create() -> Renderer {
        let mut r = Renderer {
            dev: std::ptr::null_mut(),
            ctx: std::ptr::null_mut(),
            vs: std::ptr::null_mut(),
            ps: std::ptr::null_mut(),
            cb_u: std::ptr::null_mut(),
            cb_p: std::ptr::null_mut(),
            targets: Vec::new(),
            clock: 0,
            software: false,
        };
        r.create_device();
        r
    }
    fn create_device(&mut self) {
        let mut hr = unsafe {
            D3D11CreateDevice(
                std::ptr::null_mut(),
                1,
                std::ptr::null_mut(),
                0x20,
                std::ptr::null(),
                0,
                7,
                &mut self.dev,
                &mut 0,
                &mut self.ctx,
            )
        };
        self.software = hr < 0;
        if hr < 0 {
            hr = unsafe {
                D3D11CreateDevice(
                    std::ptr::null_mut(),
                    5,
                    std::ptr::null_mut(),
                    0x20,
                    std::ptr::null(),
                    0,
                    7,
                    &mut self.dev,
                    &mut 0,
                    &mut self.ctx,
                )
            };
            ok(hr, "Starting Direct3D 11");
        }
        unsafe {
            let mut a = self.compile("vs", "vs_4_0");
            let mut b = self.compile("fs", "ps_4_0");
            let mut s: *mut c_void = std::ptr::null_mut();
            let create_vs: unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = vtbl(self.dev, 12);
            ok(
                create_vs(
                    self.dev,
                    blob_ptr(a),
                    blob_size(a),
                    std::ptr::null_mut(),
                    &mut s,
                ),
                "Vertex shader",
            );
            self.vs = s;
            let create_ps: unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = vtbl(self.dev, 15);
            ok(
                create_ps(
                    self.dev,
                    blob_ptr(b),
                    blob_size(b),
                    std::ptr::null_mut(),
                    &mut s,
                ),
                "Pixel shader",
            );
            self.ps = s;
            rel(a);
            rel(b);
        }
        self.cb_u = self.buffer(std::mem::size_of::<Uniforms>() as i32);
        self.cb_p = self.buffer((std::mem::size_of::<Prim>() * 100) as i32);
    }
    fn compile(&self, entry: &str, target: &str) -> *mut c_void {
        let src: &[u8] = include_bytes!("../../windows/cat.hlsl");
        let e = CString::new(entry).unwrap();
        let t = CString::new(target).unwrap();
        let name = CString::new("cat.hlsl").unwrap();
        let mut code = std::ptr::null_mut();
        let mut err = std::ptr::null_mut();
        let hr = unsafe {
            D3DCompile(
                src.as_ptr(),
                src.len(),
                name.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                e.as_ptr(),
                t.as_ptr(),
                1 << 15,
                0,
                &mut code,
                &mut err,
            )
        };
        if hr < 0 {
            panic!("Shader: 0x{:08X}", hr as u32);
        }
        if !err.is_null() {
            unsafe {
                rel(err);
            }
        }
        code
    }
    fn buffer(&mut self, size: i32) -> *mut c_void {
        let sz = (size + 15) / 16 * 16;
        let d = Buf {
            size: sz,
            usage: 0,
            bind: 4,
            cpu: 0,
            misc: 0,
            stride: 0,
        };
        let mut p = std::ptr::null_mut();
        unsafe {
            let f: unsafe extern "system" fn(
                *mut c_void,
                *const Buf,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = vtbl(self.dev, 3);
            ok(f(self.dev, &d, std::ptr::null_mut(), &mut p), "Buffer");
        }
        p
    }
    fn target(&mut self, w: i32, h: i32) -> Option<&mut Target> {
        if let Some(i) = self.targets.iter().position(|t| t.w == w && t.h == h) {
            self.clock += 1;
            self.targets[i].used = self.clock;
            return Some(&mut self.targets[i]);
        }
        if self.targets.len() >= 6 {
            self.targets.sort_by_key(|t| t.used);
            let mut old = self.targets.remove(0);
            old.free();
        }
        unsafe {
            let make: unsafe extern "system" fn(
                *mut c_void,
                *const Tex2D,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = vtbl(self.dev, 5);
            let d = Tex2D {
                w,
                h,
                mips: 1,
                array: 1,
                format: 87,
                sample_count: 1,
                sample_quality: 0,
                usage: 0,
                bind: 0x20,
                cpu: 0,
                misc: 0,
            };
            let mut tex = std::ptr::null_mut();
            if make(self.dev, &d, std::ptr::null_mut(), &mut tex) < 0 {
                return None;
            }
            let d2 = Tex2D {
                usage: 3,
                bind: 0,
                cpu: 0x20000,
                ..d
            };
            let mut staging = std::ptr::null_mut();
            if make(self.dev, &d2, std::ptr::null_mut(), &mut staging) < 0 {
                rel(tex);
                return None;
            }
            let mut rtv = std::ptr::null_mut();
            let mkrtv: unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = vtbl(self.dev, 9);
            if mkrtv(self.dev, tex, std::ptr::null_mut(), &mut rtv) < 0 {
                rel(tex);
                rel(staging);
                return None;
            }
            self.clock += 1;
            self.targets.push(Target {
                w,
                h,
                tex,
                rtv,
                staging,
                used: self.clock,
            });
            Some(self.targets.last_mut().unwrap())
        }
    }
    fn free_all(&mut self) {
        for t in &mut self.targets {
            t.free();
        }
        self.targets.clear();
        unsafe {
            rel(self.cb_u);
            rel(self.cb_p);
            rel(self.vs);
            rel(self.ps);
            rel(self.ctx);
            rel(self.dev);
        }
        self.cb_u = std::ptr::null_mut();
        self.cb_p = std::ptr::null_mut();
        self.vs = std::ptr::null_mut();
        self.ps = std::ptr::null_mut();
        self.ctx = std::ptr::null_mut();
        self.dev = std::ptr::null_mut();
    }
    pub fn reset(&mut self) {
        self.free_all();
        self.create_device();
    }
    pub fn unload(&mut self) {
        if !self.dev.is_null() {
            self.free_all();
        }
    }
    fn try_draw(&mut self, f: &RigFrame, to: &Surface, scale: f32, ox: f32, oy: f32) -> bool {
        let mut u = f.u;
        let n = f.prims.len().min(100);
        u.view.x = scale;
        u.view.y = to.h as f32;
        u.view.z = n as f32;
        u.head_c.x -= ox;
        u.head_c.y -= oy;
        let mut pr = [Prim::default(); 100];
        for i in 0..n {
            let mut q = f.prims[i];
            q.a.x -= ox;
            q.a.y -= oy;
            q.b.x -= ox;
            q.b.y -= oy;
            q.sh.x -= ox;
            q.sh.y -= oy;
            q.sh.z -= ox;
            q.sh.w -= oy;
            pr[i] = q;
        }
        let (rtv, staging, tex);
        unsafe {
            let t = match self.target(to.w, to.h) {
                Some(t) => t,
                None => return false,
            };
            rtv = t.rtv;
            staging = t.staging;
            tex = t.tex;
        }
        unsafe {
            let ctx = self.ctx;
            let update: unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                *mut c_void,
                *const c_void,
                u32,
                u32,
            ) = vtbl(ctx, 48);
            update(
                ctx,
                self.cb_u,
                0,
                std::ptr::null_mut(),
                &u as *const _ as *const c_void,
                0,
                0,
            );
            update(
                ctx,
                self.cb_p,
                0,
                std::ptr::null_mut(),
                pr.as_ptr() as *const c_void,
                0,
                0,
            );
            let mut rtv_slot = rtv;
            let cbs = [self.cb_u, self.cb_p];
            let set_rt: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut c_void) =
                vtbl(ctx, 33);
            set_rt(ctx, 1, &mut rtv_slot, std::ptr::null_mut());
            let v = Viewport {
                x: 0.0,
                y: 0.0,
                w: to.w as f32,
                h: to.h as f32,
                min: 0.0,
                max: 1.0,
            };
            let set_vp: unsafe extern "system" fn(*mut c_void, u32, *const Viewport) =
                vtbl(ctx, 44);
            set_vp(ctx, 1, &v);
            let set_topo: unsafe extern "system" fn(*mut c_void, i32) = vtbl(ctx, 24);
            set_topo(ctx, 4);
            let set_vs: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, u32) =
                vtbl(ctx, 11);
            set_vs(ctx, self.vs, std::ptr::null_mut(), 0);
            let set_ps: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, u32) =
                vtbl(ctx, 9);
            set_ps(ctx, self.ps, std::ptr::null_mut(), 0);
            let set_cbs: unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void) =
                vtbl(ctx, 16);
            set_cbs(ctx, 0, 2, cbs.as_ptr());
            let draw: unsafe extern "system" fn(*mut c_void, u32, u32) = vtbl(ctx, 13);
            draw(ctx, 3, 0);
            let copy: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) =
                vtbl(ctx, 47);
            copy(ctx, staging, tex);
            let mut m = Mapped::default();
            let map: unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                i32,
                u32,
                *mut Mapped,
            ) -> i32 = vtbl(ctx, 14);
            if map(ctx, staging, 0, 1, 0, &mut m) < 0 {
                return false;
            }
            for y in 0..to.h as usize {
                std::ptr::copy_nonoverlapping(
                    (m.data as *const u8).add(y * m.row as usize),
                    to.bits.add(y * to.w as usize * 4),
                    to.w as usize * 4,
                );
            }
            let unmap: unsafe extern "system" fn(*mut c_void, *mut c_void, u32) = vtbl(ctx, 15);
            unmap(ctx, staging, 0);
            true
        }
    }
}

static R: OnceLock<Mutex<Renderer>> = OnceLock::new();
fn with<T>(f: impl FnOnce(&mut Renderer) -> T) -> T {
    let m = R.get_or_init(|| Mutex::new(Renderer::create()));
    let mut r = m.lock().unwrap();
    f(&mut r)
}
pub fn draw(frame: &RigFrame, to: &Surface, scale: f32, ox: f32, oy: f32) {
    with(|r| {
        if r.dev.is_null() {
            r.create_device();
        }
        if !r.try_draw(frame, to, scale, ox, oy) {
            r.reset();
            if !r.try_draw(frame, to, scale, ox, oy) {
                panic!("The graphics driver stopped responding");
            }
        }
    });
}
pub fn unload() {
    if let Some(m) = R.get() {
        let mut r = m.lock().unwrap();
        r.unload();
    }
}
pub fn software() -> bool {
    with(|r| r.software)
}
