#![allow(dead_code, non_snake_case)]
use std::ffi::c_void;
use std::sync::OnceLock;

pub type Gp = *mut c_void;
pub const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E200B;
pub const SMOOTHING_ANTIALIAS: i32 = 4;
pub const PIXEL_OFFSET_HALF: i32 = 4;
pub const INTERP_HIGH_QUALITY_BICUBIC: i32 = 7;
pub const LINECAP_ROUND: i32 = 2;
pub const LINEJOIN_ROUND: i32 = 2;
pub const FILL_ALTERNATE: i32 = 0;
pub const COMBINE_INTERSECT: i32 = 1;
pub const UNIT_PIXEL: i32 = 2;
pub const STRING_FORMAT_GENERIC_TYPOGRAPHIC: bool = true; // just a marker
pub const FONTSTYLE_REGULAR: i32 = 0;
pub const FONTSTYLE_BOLD: i32 = 1;
pub const FLUSH_IN_PIXELS: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl RectF {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
}

#[repr(C)]
struct StartupInput {
    version: u32,
    callback: *mut c_void,
    no_thread: i32,
    no_codecs: i32,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const StartupInput, output: *mut c_void) -> i32;
    fn GdipCreateBitmapFromScan0(
        w: i32,
        h: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut Gp,
    ) -> i32;
    fn GdipCreateBitmapFromFile(name: *const u16, bitmap: *mut Gp) -> i32;
    fn GdipDisposeImage(image: Gp) -> i32;
    fn GdipGetImageWidth(image: Gp, w: *mut u32) -> i32;
    fn GdipGetImageHeight(image: Gp, h: *mut u32) -> i32;
    fn GdipGetImageGraphicsContext(image: Gp, g: *mut Gp) -> i32;
    fn GdipDeleteGraphics(g: Gp) -> i32;
    fn GdipGraphicsClear(g: Gp, color: u32) -> i32;
    fn GdipFlush(g: Gp, intent: i32) -> i32;
    fn GdipSetSmoothingMode(g: Gp, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(g: Gp, mode: i32) -> i32;
    fn GdipSetInterpolationMode(g: Gp, mode: i32) -> i32;
    fn GdipSetCompositingMode(g: Gp, mode: i32) -> i32;
    fn GdipSetCompositingQuality(g: Gp, mode: i32) -> i32;
    fn GdipResetWorldTransform(g: Gp) -> i32;
    fn GdipTranslateWorldTransform(g: Gp, dx: f32, dy: f32, order: i32) -> i32;
    fn GdipScaleWorldTransform(g: Gp, sx: f32, sy: f32, order: i32) -> i32;
    fn GdipRotateWorldTransform(g: Gp, angle: f32, order: i32) -> i32;
    fn GdipSaveGraphics(g: Gp, state: *mut u32) -> i32;
    fn GdipRestoreGraphics(g: Gp, state: u32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut Gp) -> i32;
    fn GdipDeleteBrush(brush: Gp) -> i32;
    fn GdipFillEllipse(g: Gp, brush: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillRectangle(g: Gp, brush: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillPath(g: Gp, brush: Gp, path: Gp) -> i32;
    fn GdipFillPolygon(g: Gp, brush: Gp, pts: *const PointF, count: i32, mode: i32) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut Gp) -> i32;
    fn GdipDeletePen(pen: Gp) -> i32;
    fn GdipSetPenStartCap(pen: Gp, cap: i32) -> i32;
    fn GdipSetPenEndCap(pen: Gp, cap: i32) -> i32;
    fn GdipSetPenLineJoin(pen: Gp, join: i32) -> i32;
    fn GdipSetPenDashStyle(pen: Gp, style: i32) -> i32;
    fn GdipSetPenDashPattern(pen: Gp, pat: *const f32, count: i32) -> i32;
    fn GdipDrawLine(g: Gp, pen: Gp, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipDrawLines(g: Gp, pen: Gp, pts: *const PointF, count: i32) -> i32;
    fn GdipDrawEllipse(g: Gp, pen: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawBezier(
        g: Gp,
        pen: Gp,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
    ) -> i32;
    fn GdipDrawPath(g: Gp, pen: Gp, path: Gp) -> i32;
    fn GdipDrawArc(g: Gp, pen: Gp, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipCreatePath(mode: i32, path: *mut Gp) -> i32;
    fn GdipDeletePath(path: Gp) -> i32;
    fn GdipAddPathEllipse(path: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipAddPathLine(path: Gp, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipAddPathLine2(path: Gp, pts: *const PointF, count: i32) -> i32;
    fn GdipAddPathBezier(
        path: Gp,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
    ) -> i32;
    fn GdipAddPathPolygon(path: Gp, pts: *const PointF, count: i32) -> i32;
    fn GdipAddPathString(
        path: Gp,
        s: *const u16,
        len: i32,
        family: Gp,
        style: i32,
        size: f32,
        layout: *const RectF,
        format: Gp,
        origin: PointF,
    ) -> i32;
    fn GdipClosePathFigure(path: Gp) -> i32;
    fn GdipStartPathFigure(path: Gp) -> i32;
    fn GdipGetPathWorldBounds(path: Gp, bounds: *mut RectF, matrix: Gp, pen: Gp) -> i32;
    fn GdipSetClipPath(g: Gp, path: Gp, combine: i32) -> i32;
    fn GdipResetClip(g: Gp) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, collection: Gp, family: *mut Gp) -> i32;
    fn GdipDeleteFontFamily(family: Gp) -> i32;
    fn GdipStringFormatGetGenericTypographic(fmt: *mut Gp) -> i32;
    fn GdipDeleteStringFormat(fmt: Gp) -> i32;
    fn GdipCreateFont(family: Gp, size: f32, style: i32, unit: i32, font: *mut Gp) -> i32;
    fn GdipDeleteFont(font: Gp) -> i32;
    fn GdipDrawString(
        g: Gp,
        s: *const u16,
        len: i32,
        font: Gp,
        layout: *mut RectF,
        fmt: Gp,
        brush: Gp,
    ) -> i32;
    fn GdipMeasureString(
        g: Gp,
        s: *const u16,
        len: i32,
        font: Gp,
        layout: *mut RectF,
        fmt: Gp,
        bounds: *mut RectF,
        codepoints: *mut i32,
        lines: *mut i32,
    ) -> i32;
    fn GdipCreateImageAttributes(attrs: *mut Gp) -> i32;
    fn GdipDisposeImageAttributes(attrs: Gp) -> i32;
    fn GdipSetImageAttributesColorMatrix(
        attrs: Gp,
        typ: i32,
        enable: i32,
        matrix: *const f32,
        gray: *const f32,
        flags: i32,
    ) -> i32;
    fn GdipDrawImageRectRect(
        g: Gp,
        image: Gp,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
        sx: f32,
        sy: f32,
        sw: f32,
        sh: f32,
        unit: i32,
        attrs: Gp,
        cb: *mut c_void,
        data: *mut c_void,
    ) -> i32;
    fn GdipDrawImagePointsRect(
        g: Gp,
        image: Gp,
        pts: *const PointF,
        count: i32,
        sx: f32,
        sy: f32,
        sw: f32,
        sh: f32,
        unit: i32,
        attrs: Gp,
        cb: *mut c_void,
        data: *mut c_void,
    ) -> i32;
    fn GdipGetGenericFontFamilySansSerif(family: *mut Gp) -> i32;
    fn GdipGetGenericFontFamilySerif(family: *mut Gp) -> i32;
}

static TOKEN: OnceLock<usize> = OnceLock::new();
pub fn init() {
    TOKEN.get_or_init(|| {
        let inp = StartupInput {
            version: 1,
            callback: std::ptr::null_mut(),
            no_thread: 0,
            no_codecs: 0,
        };
        let mut tok = 0usize;
        let st = unsafe { GdiplusStartup(&mut tok, &inp, std::ptr::null_mut()) };
        if st != 0 {
            tok = 0;
        }
        tok
    });
}

pub struct Image {
    pub ptr: Gp,
}
impl Image {
    pub fn from_scan0(w: i32, h: i32, stride: i32, format: i32, scan0: *mut u8) -> Option<Image> {
        let mut p = std::ptr::null_mut();
        let st = unsafe { GdipCreateBitmapFromScan0(w, h, stride, format, scan0, &mut p) };
        if st == 0 && !p.is_null() {
            Some(Image { ptr: p })
        } else {
            None
        }
    }
    pub fn from_file(path: &str) -> Option<Image> {
        let p16 = crate::win::wide(path);
        let mut p = std::ptr::null_mut();
        let st = unsafe { GdipCreateBitmapFromFile(p16.as_ptr(), &mut p) };
        if st == 0 && !p.is_null() {
            Some(Image { ptr: p })
        } else {
            None
        }
    }
    pub fn size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0u32, 0u32);
        unsafe {
            GdipGetImageWidth(self.ptr, &mut w);
            GdipGetImageHeight(self.ptr, &mut h);
        }
        (w as i32, h as i32)
    }
    pub fn graphics(&self) -> Option<Graphics> {
        let mut g = std::ptr::null_mut();
        let st = unsafe { GdipGetImageGraphicsContext(self.ptr, &mut g) };
        if st == 0 && !g.is_null() {
            let gr = Graphics {
                ptr: g,
                image: self.ptr,
            };
            gr.setup();
            Some(gr)
        } else {
            None
        }
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDisposeImage(self.ptr);
            }
        }
    }
}

pub struct Graphics {
    pub ptr: Gp,
    pub image: Gp,
}
impl Graphics {
    fn setup(&self) {
        unsafe {
            GdipSetSmoothingMode(self.ptr, SMOOTHING_ANTIALIAS);
            GdipSetPixelOffsetMode(self.ptr, PIXEL_OFFSET_HALF);
            GdipSetInterpolationMode(self.ptr, INTERP_HIGH_QUALITY_BICUBIC);
        }
    }
    pub fn clear(&self, color: u32) {
        unsafe {
            GdipGraphicsClear(self.ptr, color);
        }
    }
    pub fn flush(&self) {
        unsafe {
            GdipFlush(self.ptr, FLUSH_IN_PIXELS);
        }
    }
    pub fn reset_transform(&self) {
        unsafe {
            GdipResetWorldTransform(self.ptr);
        }
    }
    pub fn translate(&self, x: f32, y: f32) {
        unsafe {
            GdipTranslateWorldTransform(self.ptr, x, y, 0);
        }
    }
    pub fn scale(&self, x: f32, y: f32) {
        unsafe {
            GdipScaleWorldTransform(self.ptr, x, y, 0);
        }
    }
    pub fn rotate(&self, deg: f32) {
        unsafe {
            GdipRotateWorldTransform(self.ptr, deg, 0);
        }
    }
    pub fn set_clip(&self, path: &Path) {
        unsafe {
            GdipSetClipPath(self.ptr, path.ptr, COMBINE_INTERSECT);
        }
    }
    pub fn reset_clip(&self) {
        unsafe {
            GdipResetClip(self.ptr);
        }
    }
    pub fn save(&self) -> u32 {
        let mut st = 0u32;
        unsafe {
            GdipSaveGraphics(self.ptr, &mut st);
        }
        st
    }
    pub fn restore(&self, st: u32) {
        unsafe {
            GdipRestoreGraphics(self.ptr, st);
        }
    }
    pub fn fill_ellipse(&self, b: &Brush, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            GdipFillEllipse(self.ptr, b.ptr, x, y, w, h);
        }
    }
    pub fn fill_rect(&self, b: &Brush, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            GdipFillRectangle(self.ptr, b.ptr, x, y, w, h);
        }
    }
    pub fn fill_path(&self, b: &Brush, p: &Path) {
        unsafe {
            GdipFillPath(self.ptr, b.ptr, p.ptr);
        }
    }
    pub fn fill_polygon(&self, b: &Brush, pts: &[PointF]) {
        unsafe {
            GdipFillPolygon(
                self.ptr,
                b.ptr,
                pts.as_ptr(),
                pts.len() as i32,
                FILL_ALTERNATE,
            );
        }
    }
    pub fn draw_ellipse(&self, p: &Pen, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            GdipDrawEllipse(self.ptr, p.ptr, x, y, w, h);
        }
    }
    pub fn draw_line(&self, p: &Pen, x1: f32, y1: f32, x2: f32, y2: f32) {
        unsafe {
            GdipDrawLine(self.ptr, p.ptr, x1, y1, x2, y2);
        }
    }
    pub fn draw_lines(&self, p: &Pen, pts: &[PointF]) {
        if !pts.is_empty() {
            unsafe {
                GdipDrawLines(self.ptr, p.ptr, pts.as_ptr(), pts.len() as i32);
            }
        }
    }
    pub fn draw_bezier(
        &self,
        p: &Pen,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
    ) {
        unsafe {
            GdipDrawBezier(self.ptr, p.ptr, x1, y1, x2, y2, x3, y3, x4, y4);
        }
    }
    pub fn draw_path(&self, p: &Pen, path: &Path) {
        unsafe {
            GdipDrawPath(self.ptr, p.ptr, path.ptr);
        }
    }
    pub fn draw_arc(&self, p: &Pen, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) {
        unsafe {
            GdipDrawArc(self.ptr, p.ptr, x, y, w, h, start, sweep);
        }
    }
    pub fn draw_image_rect(
        &self,
        img: &Image,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
        sx: f32,
        sy: f32,
        sw: f32,
        sh: f32,
        attrs: Option<Gp>,
    ) {
        unsafe {
            GdipDrawImageRectRect(
                self.ptr,
                img.ptr,
                dx,
                dy,
                dw,
                dh,
                sx,
                sy,
                sw,
                sh,
                UNIT_PIXEL,
                attrs.unwrap_or(std::ptr::null_mut()),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
        }
    }
    pub fn draw_image_points(
        &self,
        img: &Image,
        pts: &[PointF],
        sx: f32,
        sy: f32,
        sw: f32,
        sh: f32,
        attrs: Option<Gp>,
    ) {
        unsafe {
            GdipDrawImagePointsRect(
                self.ptr,
                img.ptr,
                pts.as_ptr(),
                pts.len() as i32,
                sx,
                sy,
                sw,
                sh,
                UNIT_PIXEL,
                attrs.unwrap_or(std::ptr::null_mut()),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
        }
    }
    pub fn draw_text(
        &self,
        text: &str,
        family: &str,
        size: f32,
        bold: bool,
        color: u32,
        rect: &mut RectF,
        align_center: bool,
    ) -> (f32, f32) {
        let fam = FontFamily::new(family);
        let font = Font::new(
            &fam,
            size,
            if bold {
                FONTSTYLE_BOLD
            } else {
                FONTSTYLE_REGULAR
            },
        );
        let mut fmt = std::ptr::null_mut();
        if align_center {
            unsafe {
                GdipStringFormatGetGenericTypographic(&mut fmt);
            }
        }
        let b = Brush::new(color);
        let w = crate::win::wide(text);
        let mut r = *rect;
        let mut bounds = RectF::default();
        let mut lines = 0i32;
        let mut chars = 0i32;
        unsafe {
            if align_center {
                // typographic generic is left aligned; set center via string format not available here; caller can position manually
            }
            if let Some(f) = font.as_ref() {
                if let Some(br) = b.as_ref() {
                    GdipDrawString(
                        self.ptr,
                        w.as_ptr(),
                        (w.len() - 1) as i32,
                        f.ptr,
                        &mut r,
                        fmt,
                        br.ptr,
                    );
                    GdipMeasureString(
                        self.ptr,
                        w.as_ptr(),
                        (w.len() - 1) as i32,
                        f.ptr,
                        &mut r,
                        fmt,
                        &mut bounds,
                        &mut chars,
                        &mut lines,
                    );
                }
            }
        }
        if !fmt.is_null() {
            unsafe {
                GdipDeleteStringFormat(fmt);
            }
        }
        (bounds.w, bounds.h)
    }
}
impl Drop for Graphics {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            self.flush();
            unsafe {
                GdipDeleteGraphics(self.ptr);
            }
        }
    }
}

pub struct Brush {
    pub ptr: Gp,
}
impl Brush {
    pub fn new(color: u32) -> Option<Brush> {
        let mut p = std::ptr::null_mut();
        let st = unsafe { GdipCreateSolidFill(color, &mut p) };
        if st == 0 && !p.is_null() {
            Some(Brush { ptr: p })
        } else {
            None
        }
    }
    pub fn from(color: u32) -> Brush {
        Brush::new(color).unwrap()
    }
}
impl Drop for Brush {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDeleteBrush(self.ptr);
            }
        }
    }
}

pub struct Pen {
    pub ptr: Gp,
}
impl Pen {
    pub fn new(color: u32, width: f32, round: bool) -> Pen {
        let mut p = std::ptr::null_mut();
        let st = unsafe { GdipCreatePen1(color, width, 0, &mut p) };
        if st != 0 || p.is_null() {
            p = std::ptr::null_mut();
        }
        if round && !p.is_null() {
            unsafe {
                GdipSetPenStartCap(p, LINECAP_ROUND);
                GdipSetPenEndCap(p, LINECAP_ROUND);
                GdipSetPenLineJoin(p, LINEJOIN_ROUND);
            }
        }
        Pen { ptr: p }
    }
    pub fn dashed(color: u32, width: f32, pattern: &[f32]) -> Pen {
        let p = Pen::new(color, width, false);
        if !p.ptr.is_null() {
            unsafe {
                GdipSetPenDashStyle(p.ptr, 0);
                GdipSetPenDashPattern(p.ptr, pattern.as_ptr(), pattern.len() as i32);
                GdipSetPenStartCap(p.ptr, 1);
                GdipSetPenEndCap(p.ptr, 1);
            }
        }
        p
    }
}
impl Drop for Pen {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDeletePen(self.ptr);
            }
        }
    }
}

pub struct Path {
    pub ptr: Gp,
}
impl Path {
    pub fn new() -> Path {
        let mut p = std::ptr::null_mut();
        unsafe {
            GdipCreatePath(FILL_ALTERNATE, &mut p);
        }
        Path { ptr: p }
    }
    pub fn ellipse(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            GdipAddPathEllipse(self.ptr, x, y, w, h);
        }
    }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        unsafe {
            GdipAddPathLine(self.ptr, x1, y1, x2, y2);
        }
    }
    pub fn bezier(&self, p1: PointF, p2: PointF, p3: PointF, p4: PointF) {
        unsafe {
            GdipAddPathBezier(self.ptr, p1.x, p1.y, p2.x, p2.y, p3.x, p3.y, p4.x, p4.y);
        }
    }
    pub fn polygon(&self, pts: &[PointF]) {
        unsafe {
            GdipAddPathPolygon(self.ptr, pts.as_ptr(), pts.len() as i32);
        }
    }
    pub fn start(&self) {
        unsafe {
            GdipStartPathFigure(self.ptr);
        }
    }
    pub fn close(&self) {
        unsafe {
            GdipClosePathFigure(self.ptr);
        }
    }
    pub fn bounds(&self) -> RectF {
        let mut r = RectF::default();
        unsafe {
            GdipGetPathWorldBounds(self.ptr, &mut r, std::ptr::null_mut(), std::ptr::null_mut());
        }
        r
    }
    pub fn add_string(&self, text: &str, family: &str, style: i32, size: f32) {
        let fam = FontFamily::new(family);
        let mut fmt = std::ptr::null_mut();
        unsafe {
            GdipStringFormatGetGenericTypographic(&mut fmt);
        }
        let w = crate::win::wide(text);
        if let Some(f) = fam.as_ref() {
            unsafe {
                GdipAddPathString(
                    self.ptr,
                    w.as_ptr(),
                    (w.len() - 1) as i32,
                    f.ptr,
                    style,
                    size,
                    std::ptr::null(),
                    fmt,
                    PointF { x: 0.0, y: 0.0 },
                );
            }
        }
        if !fmt.is_null() {
            unsafe {
                GdipDeleteStringFormat(fmt);
            }
        }
    }
}
impl Drop for Path {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDeletePath(self.ptr);
            }
        }
    }
}

pub struct FontFamily {
    ptr: Gp,
}
impl FontFamily {
    pub fn new(name: &str) -> Option<FontFamily> {
        let w = crate::win::wide(name);
        let mut p = std::ptr::null_mut();
        let st = unsafe { GdipCreateFontFamilyFromName(w.as_ptr(), std::ptr::null_mut(), &mut p) };
        if st == 0 && !p.is_null() {
            Some(FontFamily { ptr: p })
        } else {
            let mut q = std::ptr::null_mut();
            if unsafe { GdipGetGenericFontFamilySansSerif(&mut q) } == 0 && !q.is_null() {
                Some(FontFamily { ptr: q })
            } else {
                None
            }
        }
    }
}
impl Drop for FontFamily {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDeleteFontFamily(self.ptr);
            }
        }
    }
}

pub struct Font {
    ptr: Gp,
}
impl Font {
    pub fn new(family: &Option<FontFamily>, size: f32, style: i32) -> Option<Font> {
        let mut p = std::ptr::null_mut();
        let fam = family
            .as_ref()
            .map(|f| f.ptr)
            .unwrap_or(std::ptr::null_mut());
        let st = unsafe { GdipCreateFont(fam, size, style, 0, &mut p) };
        if st == 0 && !p.is_null() {
            Some(Font { ptr: p })
        } else {
            None
        }
    }
}
impl Drop for Font {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDeleteFont(self.ptr);
            }
        }
    }
}

pub struct ImageAttributes {
    pub ptr: Gp,
}
impl ImageAttributes {
    pub fn new() -> Option<ImageAttributes> {
        let mut p = std::ptr::null_mut();
        if unsafe { GdipCreateImageAttributes(&mut p) } == 0 && !p.is_null() {
            Some(ImageAttributes { ptr: p })
        } else {
            None
        }
    }
    pub fn set_color_matrix(&self, m: &[f32; 20]) -> bool {
        // GDI+ expects 5x5 ColorMatrix; the C# app builds a 4x5 subsection plus alpha row
        let mut full = [0f32; 25];
        // rows: R,G,B,A,unused; columns: R,G,B,A,offset
        // C#: new[] { new float[5], new float[5], new float[5], new float[] {0,0,0,1,0}, new[] { edge.R/255f, edge.G/255f, edge.B/255f, 0, 1 } }
        // Build from our 20 floats in the same layout as C# passed to SetColorMatrix (5x5 flattened)
        for i in 0..25 {
            full[i] = 0.0;
        }
        for i in 0..20 {
            let r = i / 5;
            let c = i % 5;
            full[r * 5 + c] = m[i];
        }
        unsafe {
            GdipSetImageAttributesColorMatrix(self.ptr, 0, 1, full.as_ptr(), std::ptr::null(), 0)
                == 0
        }
    }
}
impl Drop for ImageAttributes {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                GdipDisposeImageAttributes(self.ptr);
            }
        }
    }
}
