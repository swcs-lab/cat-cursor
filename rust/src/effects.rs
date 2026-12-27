#![allow(dead_code, non_snake_case)]
use crate::gfx::*;
use crate::maths::*;
use crate::pose::{Act, Animator, EyeMode, Pose};
use crate::rig::{RigFrame, CANVAS_H, CANVAS_W};
use crate::style::{self, Style};

pub fn active(a: &Animator) -> bool {
    a.toy_show > 0.02
        || matches!(
            a.act,
            Act::LeftPaw
                | Act::RightPaw
                | Act::BothPaws
                | Act::Sleep
                | Act::Meow
                | Act::Purr
                | Act::Fall
        )
}
pub fn setup(g: &Graphics, h: i32, scale: f32, ox: f32, oy: f32) {
    g.reset_transform();
    g.translate(-ox * scale, h as f32 + oy * scale);
    g.scale(scale, -scale);
}
fn fade(c: u32, k: f64) -> u32 {
    let a = ((c >> 24) & 255) as f64 * clamp01(k as f32) as f64;
    (((a.max(0.0).min(255.0)) as u32) << 24) | (c & 0x00ff_ffff)
}
fn grey(w: f64, k: f64) -> u32 {
    let v = (w * 255.0) as u32;
    fade((255 << 24) | (v << 16) | (v << 8) | v, k)
}
fn round_pen(c: u32, w: f32) -> Pen {
    Pen::new(c, w, true)
}
fn bubble_family(text: &str) -> String {
    for c in text.chars() {
        let u = c as u32;
        if (0x3040..0x3100).contains(&u) {
            return "Yu Gothic UI".into();
        }
        if (0x2E80..0xA000).contains(&u) || (0xFF00..0xFFEF).contains(&u) {
            return if lang_is_ja() {
                "Yu Gothic UI".into()
            } else {
                "Microsoft YaHei".into()
            };
        }
        if (0xAC00..0xD7B0).contains(&u) {
            return "Malgun Gothic".into();
        }
        if (0x0900..0x0E00).contains(&u) {
            return "Nirmala UI".into();
        }
        if (0x0E00..0x0F00).contains(&u) {
            return "Leelawadee UI".into();
        }
    }
    for n in ["Comic Sans MS", "Segoe Print", "Segoe UI Black", "Segoe UI"] {
        if FontFamily::new(n).is_some() {
            return n.into();
        }
    }
    "Segoe UI".into()
}
fn lang_is_ja() -> bool {
    crate::lang::now_code().starts_with("ja")
}

fn width(text: &str, size: f32) -> f32 {
    let p = Path::new();
    p.add_string(text, &bubble_family(text), FONTSTYLE_BOLD, size);
    p.bounds().w
}
fn text(g: &Graphics, s: &str, x: f32, y: f32, size: f32, c: u32, halo: Option<u32>, tilt: f32) {
    if s.is_empty() || (c >> 24) == 0 {
        return;
    }
    let p = Path::new();
    p.add_string(s, &bubble_family(s), FONTSTYLE_BOLD, size);
    let b = p.bounds();
    let st = g.save();
    g.translate(x, y);
    g.rotate(tilt * 57.3);
    g.scale(1.0, -1.0);
    g.translate(-b.x - b.w / 2.0, -b.y - b.h / 2.0);
    if let Some(h) = halo {
        let pen = round_pen(fade(h, ((c >> 24) as f64 / 255.0) * 0.9), size * 0.2);
        g.draw_path(&pen, &p);
    }
    if let Some(b) = Brush::new(c) {
        g.fill_path(&b, &p);
    }
    g.restore(st);
}
fn shape(g: &Graphics, p: &Path, c: u32, halo: u32) {
    let pen = round_pen(halo, 2.4);
    g.draw_path(&pen, p);
    if let Some(b) = Brush::new(c) {
        g.fill_path(&b, p);
    }
}
fn heart(g: &Graphics, x: f32, y: f32, r: f32, c: u32, halo: u32) {
    let q = |a: f32, b: f32| PointF {
        x: x + a * r,
        y: y + b * r,
    };
    let p = Path::new();
    p.bezier(q(0.0, -0.9), q(-1.5, 0.1), q(-0.8, 1.25), q(0.0, 0.5));
    p.bezier(q(0.0, 0.5), q(0.8, 1.25), q(1.5, 0.1), q(0.0, -0.9));
    p.close();
    shape(g, &p, c, halo);
}
fn star(g: &Graphics, x: f32, y: f32, r: f32, c: u32, halo: u32) {
    let p = Path::new();
    let mut pts = Vec::new();
    for i in 0..10 {
        let q = i as f32 / 10.0 * 2.0 * PI + PI / 2.0;
        let k = if i % 2 == 0 { r } else { r * 0.48 };
        pts.push(PointF {
            x: x + q.cos() * k,
            y: y + q.sin() * k,
        });
    }
    p.polygon(&pts);
    shape(g, &p, c, halo);
}
fn line(g: &Graphics, pts: &[PointF], c: u32, w: f32, halo: Option<u32>) {
    if let Some(h) = halo {
        let p = round_pen(h, w + 2.4);
        g.draw_lines(&p, pts);
    }
    let p = round_pen(c, w);
    g.draw_lines(&p, pts);
}
fn oval(g: &Graphics, r: RectF, w: f32, al: f64) {
    if let Some(b) = Brush::new(fade(0xFFFFFFFF, al)) {
        g.fill_ellipse(&b, r.x, r.y, r.w, r.h);
    }
    let p = Pen::new(grey(0.04, al), w, false);
    g.draw_ellipse(&p, r.x, r.y, r.w, r.h);
    if r.w > 30.0 {
        let p = Pen::new(grey(0.04, al), w * 0.55, false);
        let mut q = r;
        q.x -= 0.6;
        q.y += 1.0;
        q.w += 1.2;
        q.h -= 2.0;
        g.draw_ellipse(&p, q.x + 1.1, q.y - 0.8, q.w, q.h);
    }
}

pub fn draw(g: &Graphics, a: &Animator, f: &RigFrame, s: &Style, bones: bool) {
    let t = a.t;
    let hx = f.head.x;
    let hy = f.head.y;
    let top = f.ear_top.y;
    let accent = style::argb(&s.accent, 1.0);
    if a.toy_show > 0.02 {
        crate::toys::draw(g, a);
    }
    match a.act {
        Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
            let k = (t - 0.09) / 0.3;
            if k <= 0.0 || k >= 1.0 {
                return;
            }
            let way = (a.heading.sin() * 0.42).atan2(a.heading.cos());
            for i in -2..=2 {
                let q = way + i as f32 * 0.5;
                let r0 = 9.0 + 7.0 * k;
                let r1 = r0 + 7.0 * (1.0 - k * 0.6);
                let (ux, uy) = (q.cos(), q.sin() * 0.75);
                let pts = [
                    PointF {
                        x: f.paw.x + ux * r0,
                        y: f.paw.y + uy * r0,
                    },
                    PointF {
                        x: f.paw.x + ux * r1,
                        y: f.paw.y + uy * r1,
                    },
                ];
                line(
                    g,
                    &pts,
                    grey(0.1, 1.0 - k as f64),
                    1.7,
                    Some(fade(0xFFFFFFFF, 0.8 * (1.0 - k as f64))),
                );
            }
        }
        Act::Sleep if t > 1.2 => {
            for i in 0..3 {
                let k = ((t - 1.2) / 2.7 + i as f32 / 3.0) % 1.0;
                text(
                    g,
                    "Z",
                    hx + 12.0 + 17.0 * k + (k * 7.0).sin() * 2.0,
                    top + 2.0 + 36.0 * k,
                    9.0 + 9.0 * k,
                    grey(0.15, (min(1.0, k * 6.0) * (1.0 - k)) as f64),
                    Some(0xFFFFFFFF),
                    0.15,
                );
            }
        }
        Act::Meow => {
            let pop = min(1.0, t / 0.13);
            let fade_v = max(0.0, (t - 0.88) / 0.22);
            let size = (0.62 + 0.5 * a.loudness)
                * (if pop < 1.0 { pop * 1.12 } else { 1.0 })
                * (1.0 - fade_v * 0.35);
            let al = 1.0 - fade_v;
            if size <= 0.05 {
                return;
            }
            let left = if a.heading.cos() > 0.2 { 1.0 } else { -1.0 };
            let bubble_says = s.says();
            let w = max(60.0, width(&bubble_says, 23.0) + 28.0);
            let half = w / 2.0 * size;
            let x = min(max(hx + left * 26.0, half + 4.0), CANVAS_W - half - 4.0);
            let y = min(top + 24.0, CANVAS_H - 21.0);
            let st = g.save();
            g.translate(x, y);
            g.scale(size, size);
            for (dx, dy, r) in [(-left * 14.0, -24.0, 4.2), (-left * 18.0, -32.0, 2.6)] {
                oval(
                    g,
                    RectF::new(dx - r, dy - r * 0.85, 2.0 * r, 1.7 * r),
                    2.0,
                    al as f64,
                );
            }
            g.rotate(((t * 18.0).sin() * 0.02 + 0.02) * 57.3);
            oval(g, RectF::new(-w / 2.0, -17.0, w, 34.0), 3.0, al as f64);
            text(
                g,
                &bubble_says,
                0.0,
                0.0,
                23.0,
                grey(0.04, al as f64),
                None,
                0.03,
            );
            g.restore(st);
        }
        Act::Purr => {
            for i in 0..4 {
                let k = t / 1.5 - i as f32 * 0.16;
                if k <= 0.0 || k >= 1.0 {
                    continue;
                }
                heart(
                    g,
                    hx + (if i % 2 == 0 { 1.0 } else { -1.0 }) * (17.0 + i as f32 * 4.0)
                        + (k * 8.0).sin() * 2.0,
                    top - 8.0 + 34.0 * k,
                    5.5 + (i % 3) as f32 * 1.6,
                    fade(accent, (1.0 - k * k) as f64),
                    fade(0xFFFFFFFF, (1.0 - k * k) as f64),
                );
            }
            let v = (t * 45.0).sin();
            for side in [-1.0f32, 1.0] {
                for i in 0..2 {
                    let x = 120.0 + side * (if i == 0 { 46.0 } else { 51.0 } + v);
                    let c = x + side * 10.0 / 3.0;
                    let pen = round_pen(grey(0.45, if i == 0 { 0.75 } else { 0.35 }), 1.6);
                    g.draw_bezier(&pen, x, 82.0, c, 89.3, c, 96.7, x, 104.0);
                }
            }
        }
        Act::Fall if t > 0.8 => {
            let fade_v = min(1.0, (t - 0.8) * 5.0) * min(1.0, max(0.0, (2.6 - t) * 4.0));
            for i in 0..5 {
                let q = i as f32 / 5.0 * 2.0 * PI + t * 4.0;
                star(
                    g,
                    hx + q.cos() * 23.0,
                    hy + 27.0 + q.sin() * 7.0,
                    4.2 - q.sin(),
                    fade(accent, fade_v as f64),
                    fade(0xFFFFFFFF, fade_v as f64),
                );
            }
        }
        _ => {}
    }
    if !bones {
        return;
    }
    let cols = [
        "E8536B", "4FB3E0", "E8536B", "4FB3E0", "9A6BE8", "E5B437", "62D08C", "62D08C",
    ];
    for (i, bone) in f.bones.iter().enumerate() {
        let col = style::argb(cols[i % cols.len()], 1.0);
        let pts: Vec<PointF> = bone.iter().map(|p| PointF { x: p.x, y: p.y }).collect();
        line(g, &pts, col, 1.3, None);
        let pen = Pen::new(col, 0.7, false);
        for q in &pts {
            g.fill_ellipse(&Brush::from(0xFFFFFFFF), q.x - 1.5, q.y - 1.5, 3.0, 3.0);
            g.draw_ellipse(&pen, q.x - 1.5, q.y - 1.5, 3.0, 3.0);
        }
    }
}
