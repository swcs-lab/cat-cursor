#![allow(dead_code, non_snake_case)]
use crate::effects;
use crate::gfx::*;
use crate::maths::*;
use crate::pose::{Act, Animator, Pose};
use crate::renderer::{self, Surface};
use crate::rig;
use crate::style::{self, Animal, Style};

pub const WHOLE: RectF = RectF {
    x: 0.0,
    y: 0.0,
    w: 240.0,
    h: 220.0,
};

pub fn live(to: &Surface, a: &Animator, s: &Style, scale: f32, ox: f32, oy: f32, bones: bool) {
    let pic = s.animal == Animal::Picture;
    let f = rig::build(
        &a.pose,
        s,
        a.heading + a.spin(),
        a.eyes(),
        if a.act == Act::Loading {
            frac(a.time * 1.1)
        } else {
            -1.0
        },
        a.time,
        1.0,
    );
    if pic {
        to.clear();
    } else {
        renderer::draw(&f, to, scale, ox, oy);
    }
    if !pic && !bones && !effects::active(a) {
        return;
    }
    if let Some(g) = to.graphics() {
        effects::setup(&g, to.h, scale, ox, oy);
        if pic {
            sticker::draw(&g, a, s);
        }
        effects::draw(&g, a, &f, s, bones && !pic);
        g.flush();
    }
    unsafe {
        crate::win::GdiFlush();
    }
}

pub fn image(
    s: &Style,
    act: Act,
    t: f32,
    heading: f32,
    scale: f32,
    crop: Option<RectF>,
    shadow: f32,
    bones: bool,
    tweak: Option<&dyn Fn(Pose) -> Pose>,
) -> Surface {
    let r = crop.unwrap_or(WHOLE);
    let w = max(1.0, (r.w * scale) as i32 as f32) as i32;
    let h = max(1.0, (r.h * scale) as i32 as f32) as i32;
    let mut a = Animator::default();
    a.heading = heading;
    if act == Act::Walk {
        a.gait = 1.6;
    } else if act == Act::Run {
        a.gait = 2.6;
    }
    a.play(act, false);
    a.seek(t);
    let to = Surface::new(w, h);
    if s.animal == Animal::Picture {
        to.clear();
        if let Some(g) = to.graphics() {
            effects::setup(&g, h, scale, r.x, r.y);
            sticker::put(&g, s, 60.0, 46.0, 120.0, 120.0);
            g.flush();
        }
    } else {
        let pose = match tweak {
            Some(f) => f(a.pose),
            None => a.pose,
        };
        let frame = rig::build(
            &pose,
            s,
            heading + a.spin(),
            a.eyes(),
            if act == Act::Loading { frac(t) } else { -1.0 },
            t,
            shadow,
        );
        renderer::draw(&frame, &to, scale, r.x, r.y);
        if let Some(g) = to.graphics() {
            effects::setup(&g, h, scale, r.x, r.y);
            effects::draw(&g, &a, &frame, s, bones);
            g.flush();
        }
    }
    unsafe {
        crate::win::GdiFlush();
    }
    to
}

pub fn thumb_picture(s: &Style, px: i32) -> Surface {
    let crop = if s.animal == Animal::Picture {
        RectF::new(52.0, 40.0, 136.0, 136.0)
    } else {
        RectF::new(52.0, 38.0, 142.0, 142.0)
    };
    let scale = px as f32
        / if s.animal == Animal::Picture {
            136.0
        } else {
            142.0
        }
        + 0.0001;
    image(s, Act::Idle, 0.0, -2.2, scale, Some(crop), 1.0, false, None)
}

pub fn head(s: &Style, px: i32) -> Surface {
    let side = if s.animal == Animal::Bunny {
        106.0
    } else {
        78.0
    };
    if s.animal == Animal::Picture {
        let b = Surface::new(px, px);
        b.clear();
        if let Some(g) = b.graphics() {
            effects::setup(&g, px, 1.0, 0.0, 0.0);
            sticker::put(&g, s, 0.0, 0.0, px as f32, px as f32);
            g.flush();
        }
        return b;
    }
    let tweak = |mut p: Pose| -> Pose {
        p.head_pitch = 0.3;
        p.head_roll = 0.1;
        p.eye_open = 1.0;
        p.ear_back = 0.0;
        p
    };
    image(
        s,
        Act::Sit,
        0.0,
        -1.75,
        px as f32 / side + 0.0001,
        Some(RectF::new(120.0 - side / 2.0, 92.0, side, side)),
        0.0,
        false,
        Some(&tweak),
    )
}

// Picture/emoji characters.
pub mod sticker {
    use super::*;
    pub fn put(g: &Graphics, s: &Style, x: f32, y: f32, w: f32, h: f32) {
        // draw into the target rect, y down in caller after setup; destination points are bottom-left, bottom-right, top-left
        let pts = [
            PointF { x, y: y + h },
            PointF { x: x + w, y: y + h },
            PointF { x, y },
        ];
        draw_into(g, s, &pts, w, h);
    }
    pub fn draw(g: &Graphics, a: &Animator, s: &Style) {
        let (w, h, x, y, rot) = match a.act {
            Act::Walk | Act::Drag => {
                let w = a.phase * 2.0 * PI;
                (
                    1.0,
                    1.0 + (w * 2.0).sin() * 0.05,
                    0.0,
                    (w.sin().abs()) * 9.0,
                    (w.sin()) * 0.12,
                )
            }
            Act::Run => {
                let w = a.phase * 2.0 * PI;
                (
                    1.0 + ((w * 0.5).sin().abs()) * 0.0,
                    1.0 + w.sin().abs() * 0.1,
                    0.0,
                    (w.sin().abs()) * 16.0,
                    if a.heading.cos() <= 0.0 { 1.0 } else { -1.0 } * 0.2 + w.sin() * 0.08,
                )
            }
            Act::Sleep => {
                let k = min(1.0, a.t * 2.0);
                (
                    1.0 + 0.14 * k,
                    1.0 - 0.28 * k + (a.time * 1.6).sin() * 0.03,
                    0.0,
                    0.0,
                    0.0,
                )
            }
            Act::Play => (
                1.0 + (a.time * 8.0).sin() * 0.05,
                1.0 - (a.time * 8.0).sin() * 0.05,
                0.0,
                (a.time * 4.0).sin().abs() * 7.0,
                0.0,
            ),
            _ => (
                1.0 + (a.time * 2.4).sin() * 0.025,
                1.0 - (a.time * 2.4).sin() * 0.025,
                0.0,
                0.0,
                0.0,
            ),
        };
        let st = g.save();
        // C# Sticker.Draw: y-up canvas units; shadow then translated/scaled picture at (120+x,58+y), rotated
        if let Some(b) = Brush::new(0x22000000) {
            g.fill_ellipse(&b, 122.0 - 28.0 * w, 50.0, 60.0 * w, 16.0);
        }
        g.translate(
            120.0 + x,
            58.0 + y
                + 0.5
                    * (if matches!(a.act, Act::Roll | Act::Fall) {
                        78.0
                    } else {
                        0.0
                    }),
        );
        g.rotate(rot * 57.29578);
        g.scale(w, h);
        let tscl = h / 120.0;
        put(g, s, -39.0, -60.0 * tscl, 78.0, 78.0);
        g.restore(st);
    }
    fn draw_into(g: &Graphics, s: &Style, pts: &[PointF; 3], w: f32, h: f32) {
        if let Some(file) = &s.image_file {
            let path = crate::store::store_dir()
                .join(std::path::Path::new(file).file_name().unwrap_or_default());
            if let Some(img) = Image::from_file(path.to_string_lossy().as_ref()) {
                let (iw, ih) = img.size();
                let k = min(300.0 / iw as f32, 300.0 / ih as f32);
                let src_w = iw as f32 / k;
                let src_h = ih as f32 / k;
                let _ = src_w;
                let _ = src_h;
                // fit image into the destination parallelogram: use a scale transform around points
                let st = g.save();
                // GDI+ points are in current world units; draw parallel to parallelogram
                if let Some(attr) = outline_attrs(s) {
                    g.draw_image_points(&img, pts, 0.0, 0.0, iw as f32, ih as f32, Some(attr.ptr));
                }
                g.draw_image_points(&img, pts, 0.0, 0.0, iw as f32, ih as f32, None);
                g.restore(st);
                return;
            }
        }
        let emoji = if s.emoji.is_empty() {
            "\u{1F43E}"
        } else {
            &s.emoji
        };
        let fam = FontFamily::new("Segoe UI Emoji");
        let f = Font::new(&fam, h * 0.8, 0);
        if let (Some(f), Some(b)) = (f.as_ref(), Brush::new(0xFF000000)) {
            let mut r = RectF::new(pts[2].x, pts[2].y, w, h);
            g.draw_text(
                emoji,
                "Segoe UI Emoji",
                h * 0.8,
                false,
                0xFF000000,
                &mut r,
                true,
            );
            let _ = (f, b);
        }
    }
    struct Attr {
        ptr: *mut std::ffi::c_void,
    }
    impl Drop for Attr {
        fn drop(&mut self) {
            unsafe { /* released by wrapper via ImageAttributes */
            }
        }
    }
    fn outline_attrs(_s: &Style) -> Option<ImageAttributes> {
        None
    }
}
