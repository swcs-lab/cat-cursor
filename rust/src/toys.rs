#![allow(dead_code)]
use crate::gfx::*;
use crate::maths::*;
use crate::pose::{Act, Animator, Pose};
use crate::rig::{CANVAS_H, CANVAS_W};
use crate::style::{self, Plaything};

#[derive(Clone, Copy, Default)]
pub struct Spot {
    pub p: V3,
    pub turn: f32,
    pub back: bool,
}

pub fn real() -> [Plaything; 4] {
    [
        Plaything::Yarn,
        Plaything::Mouse,
        Plaything::Feather,
        Plaything::Fish,
    ]
}
pub fn pick(p: Plaything) -> Plaything {
    match p {
        Plaything::Any => real()[(random(0.0, 4.0) as usize).min(3)],
        Plaything::None => Plaything::Yarn,
        other => other,
    }
}
pub fn happy(toy: Plaything, t: f32) -> bool {
    match toy {
        Plaything::Mouse => {
            let u = t % 5.6;
            u > 3.2 && u < 4.6
        }
        Plaything::Fish => {
            let u = t % 6.4;
            u > 2.6 && u < 5.3
        }
        _ => false,
    }
}
fn bat(t: f32) -> (f32, f32, bool) {
    let c = t / 0.75;
    let n = c as i32;
    let side = if n % 2 == 0 { 1.0 } else { -1.0 };
    let q = frac(c);
    let high = n % 5 == 4;
    (side, q, high)
}
pub fn at(toy: Plaything, t: f32) -> Spot {
    let mut s = Spot::default();
    match toy {
        Plaything::Mouse => {
            let u = t % 5.6;
            let g = 2.0 * PI * smooth(u / 2.8);
            s.p = V3::new(48.0 + 7.0 * sin(2.0 * g), 22.0 * sin(g), 5.0);
            s.back = u < 2.8 && g.cos() < 0.0;
            if u > 3.1 && u < 4.6 {
                s.p.y = (t * 42.0).sin() * 0.7;
                s.turn = (t * 31.0).sin() * 0.05;
            }
        }
        Plaything::Feather => {
            s.p = V3::new(
                37.0 + 3.0 * (t * 2.3).sin(),
                15.0 * (t * 1.9).sin(),
                47.0 + 9.0 * (t * 3.1).sin(),
            );
            s.turn = 0.45 * (t * 1.9 + 1.2).sin() + 0.12 * (t * 9.0).sin();
        }
        Plaything::Fish => {
            let u = t % 6.4;
            let floor = V3::new(42.0, 0.0, 6.0);
            let held = V3::new(-1.0, 0.0, 53.0);
            if u < 2.1 {
                let q = frac(u / 0.7);
                let hop = 4.0 * q * (1.0 - q);
                s.p = floor + V3::new(0.0, 0.0, 13.0 * hop);
                s.turn = (q * 2.0 * PI).sin() * 0.5;
            } else if u < 5.4 {
                let k = smooth((u - 2.1) / 0.4);
                s.p = V3::mix(floor, held, k)
                    + V3::new(
                        0.0,
                        (t * 15.0).sin() * 0.8 * k,
                        (t * 15.0).sin() * 1.2 * k + 10.0 * (k * PI).sin(),
                    );
                s.turn = k * (0.25 + (t * 15.0).sin() * 0.09);
            } else {
                let k = smooth((u - 5.4) / 0.5);
                s.p = V3::mix(held, floor, k) + V3::new(0.0, 0.0, 10.0 * (k * PI).sin());
                s.turn = (1.0 - k) * 0.25;
            }
        }
        _ => {
            let (a, q, high) = bat(t);
            let e = 1.0 - (1.0 - q) * (1.0 - q);
            s.p = V3::new(
                42.0,
                a * 12.0 * (1.0 - 2.0 * e),
                8.5 + (if high { 34.0 } else { 4.0 }) * 4.0 * q * (1.0 - q),
            );
            s.turn = -s.p.y / 8.5;
        }
    }
    s
}
pub fn pose(toy: Plaything, p: &mut Pose, t: f32) {
    let spot = at(toy, t);
    let y = spot.p.y;
    let z = spot.p.z;
    p.tail_base = V3::new(-13.0, 0.0, -4.0);
    p.tail_up = 0.35;
    p.tail_curl = 0.1;
    p.tail_side = (t * 5.0).sin() * 0.6;
    p.tail_side_curl = (t * 5.0 - 0.9).sin() * 0.12;
    match toy {
        Plaything::Mouse => {
            let u = t % 5.6;
            p.tail_base = V3::new(-11.0, 0.0, 5.0);
            p.tail_up = 1.0;
            if u < 2.8 {
                let w = if u > 1.7 { 1.0 } else { 0.3 };
                p.hip = V3::new(-15.0, (t * 17.0).sin() * 2.6 * w, 33.0);
                p.chest = V3::new(9.0, 0.0, 20.0);
                p.head = V3::new(20.0, y * 0.22, 35.0);
                p.head_pitch = -0.12;
                p.head_yaw = y * 0.034;
                p.fl = V3::new(25.0, 6.0, 5.0);
                p.fr = V3::new(25.0, -6.0, 5.0);
                p.tail_side = (t * 9.0).sin() * 0.5;
            } else if u < 3.1 {
                p.lift = 15.0 * ((u - 2.8) / 0.3 * PI).sin();
                p.squash = 0.07;
                p.hip = V3::new(-10.0, 0.0, 35.0);
                p.chest = V3::new(15.0, 0.0, 33.0);
                p.head = V3::new(28.0, 0.0, 49.0);
                p.head_pitch = -0.25;
                p.fl = V3::new(36.0, 6.0, 20.0);
                p.fr = V3::new(36.0, -6.0, 20.0);
            } else if u < 4.6 {
                let b = (t * 12.0).sin() * 1.3;
                p.hip = V3::new(-13.0, 0.0, 36.0);
                p.chest = V3::new(15.0, 0.0, 21.0);
                p.head = V3::new(25.0, 0.0, 38.0 + b);
                p.head_pitch = -0.3 + b * 0.04;
                p.head_roll = (t * 6.0).sin() * 0.12;
                p.fl = V3::new(42.0, 6.0, 7.0);
                p.fr = V3::new(42.0, -6.0, 7.0);
                p.squash = if u < 3.25 { -0.1 } else { 0.0 };
                p.tail_side = (t * 11.0).sin() * 0.5;
            } else {
                p.hip = V3::new(-14.0, 0.0, 28.0);
                p.chest = V3::new(6.0, 0.0, 29.0);
                p.head = V3::new(17.0, 0.0, 51.0);
                p.head_roll = 0.2;
                p.head_pitch = -0.1;
                p.fl = V3::new(24.0, 7.0, 5.0);
                p.fr = V3::new(20.0, -7.0, 5.0);
            }
        }
        Plaything::Feather => {
            let c = t / 0.7;
            let q = frac(c);
            let jump = (c as i32) % 4 == 3;
            let left = y > 0.0;
            p.hip = V3::new(-9.0, 0.0, 18.0);
            p.chest = V3::new(3.0, 0.0, 38.0);
            p.head = V3::new(9.0, y * 0.18, 63.0);
            p.hip_r = 18.0;
            p.chest_r = 14.0;
            p.fl = V3::new(13.0, 6.0, 5.0);
            p.fr = V3::new(13.0, -6.0, 5.0);
            p.hl = V3::new(3.0, 11.0, 5.0);
            p.hr = V3::new(3.0, -11.0, 5.0);
            p.head_yaw = y * 0.03;
            p.head_pitch = 0.1 + (z - 47.0) * 0.02;
            p.head_roll = y * 0.01;
            if jump && q < 0.6 {
                let k = (q / 0.6 * PI).sin();
                p.lift = 9.0 * k;
                p.hip.z += 8.0 * k;
                p.squash = 0.06 * k;
                p.fl = V3::new(31.0, y + 5.0, z - 8.0);
                p.fr = V3::new(31.0, y - 5.0, z - 8.0);
            } else {
                let to = if q < 0.45 {
                    V3::new(30.0, y, z - 6.0 + 6.0 * (q / 0.45 * PI).cos())
                } else {
                    V3::new(23.0, if left { 8.0 } else { -8.0 }, 27.0)
                };
                if left {
                    p.fl = to;
                } else {
                    p.fr = to;
                }
            }
        }
        Plaything::Fish => {
            let u = t % 6.4;
            if u < 2.1 {
                let q = frac(u / 0.7);
                let left = ((u / 0.7) as i32) % 2 == 0;
                crouch(p);
                p.head.z += (z - 6.0) * 0.35;
                p.head_pitch = -0.3 + (z - 6.0) * 0.025;
                let paw = if q < 0.25 {
                    V3::new(38.0, if left { 3.0 } else { -3.0 }, 9.0)
                } else {
                    V3::new(
                        28.0,
                        if left { 7.0 } else { -7.0 },
                        5.0 + 14.0 * smooth((q - 0.6) / 0.3),
                    )
                };
                if left {
                    p.fl = paw;
                } else {
                    p.fr = paw;
                }
            } else if u < 5.4 {
                let k = (t * 15.0).sin() * 6.0;
                p.roll_x = PI * 0.92;
                p.lift = 2.0;
                p.hip = V3::new(-16.0, 0.0, 33.0);
                p.chest = V3::new(12.0, 0.0, 34.0);
                p.head = V3::new(31.0, 0.0, 33.0);
                p.head_pitch = -0.6;
                p.head_yaw = 0.3;
                p.fl = V3::new(13.0, 9.0, -4.0);
                p.fr = V3::new(13.0, -9.0, -4.0);
                p.hl = V3::new(-15.0 + k, 7.0, -2.0);
                p.hr = V3::new(-15.0 - k, -7.0, -2.0);
                p.tail_up = 0.0;
                p.tail_curl = 0.03;
                p.tail_base = V3::new(-13.0, 0.0, 0.0);
            } else {
                crouch(p);
            }
        }
        _ => {
            let (a, q, high) = bat(t);
            crouch(p);
            p.head.y = y * 0.3;
            p.head_yaw = y * 0.035;
            p.head_roll = -y * 0.008;
            if high {
                p.head.z += (z - 8.0) * 0.3;
                p.head_pitch += (z - 8.0) * 0.022;
            }
            let hit = V3::new(36.0, a * (12.0 - 10.0 * min(1.0, q / 0.25)), 11.0);
            let wait = V3::new(30.0, -a * 13.0, 7.0 + 11.0 * smooth((q - 0.45) / 0.3));
            if q < 0.35 {
                if a > 0.0 {
                    p.fl = hit;
                } else {
                    p.fr = hit;
                }
            }
            if q > 0.45 {
                if a > 0.0 {
                    p.fr = wait;
                } else {
                    p.fl = wait;
                }
            }
        }
    }
}
fn crouch(p: &mut Pose) {
    p.hip = V3::new(-11.0, 0.0, 18.0);
    p.chest = V3::new(6.0, 0.0, 30.0);
    p.head = V3::new(17.0, 0.0, 50.0);
    p.hip_r = 18.0;
    p.chest_r = 14.0;
    p.head_pitch = -0.22;
    p.fl = V3::new(19.0, 7.0, 5.0);
    p.fr = V3::new(19.0, -7.0, 5.0);
    p.hl = V3::new(-1.0, 11.0, 5.0);
    p.hr = V3::new(-1.0, -11.0, 5.0);
}

// ---- drawings, canvas units, y up
pub fn draw(g: &Graphics, a: &Animator) {
    let s = at(a.toy, a.toy_time);
    let h = a.heading;
    let k = a.toy_show;
    let on = |v: V3| -> PointF {
        PointF {
            x: 120.0 + v.x * h.cos() - v.y * h.sin(),
            y: 58.0 + (v.x * h.sin() + v.y * h.cos()) * 0.42 + v.z * 0.9075,
        }
    };
    let p = on(s.p);
    let low = on(V3::new(s.p.x, s.p.y, 0.0));
    let far = max(0.4, 1.0 - s.p.z / 90.0);
    let w = if a.toy == Plaything::Fish { 26.0 } else { 19.0 };
    if let Some(b) = Brush::new(style::argb(
        "000000",
        (clamp01(0.15 * k * far) * 255.0) as f64 / 255.0,
    )) {
        g.fill_ellipse(
            &b,
            low.x - w / 2.0 * far + 2.0,
            low.y - 4.0,
            w * far,
            6.5 * far,
        );
    }
    if a.toy == Plaything::Feather {
        let top = PointF {
            x: 120.0 + (p.x - 120.0) * 0.45,
            y: CANVAS_H - 4.0,
        };
        let q = |q: f32| -> PointF {
            PointF {
                x: p.x + (top.x - p.x) * q * q,
                y: p.y + (top.y - p.y) * q,
            }
        };
        for i in 0..14 {
            let pen = Pen::new(
                style::argb(
                    "8A6A5A",
                    (clamp01((1.0 - i as f32 / 14.0) * 0.9 * k)) as f64,
                ),
                1.3,
                true,
            );
            let a0 = q(i as f32 / 14.0);
            let a1 = q((i + 1) as f32 / 14.0);
            g.draw_line(&pen, a0.x, a0.y, a1.x, a1.y);
        }
    }
    if k < 0.02 {
        return;
    }
    let st = g.save();
    g.translate(p.x, p.y);
    g.scale(if s.back { -k } else { k }, k);
    g.rotate(s.turn * if h.cos() <= 0.0 { -1.0 } else { 1.0 } * 57.29578);
    paint(a.toy, g, a.toy_time);
    g.restore(st);
}
fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Path {
    let p = Path::new();
    p.ellipse(x - rx, y - ry, 2.0 * rx, 2.0 * ry);
    p
}
fn curve(p1: PointF, p2: PointF, p3: PointF, p4: PointF) -> Path {
    let p = Path::new();
    p.bezier(p1, p2, p3, p4);
    p
}
fn bow(p: &Path, a: PointF, b: PointF, c: PointF) {
    p.bezier(
        a,
        PointF {
            x: a.x + (b.x - a.x) * 2.0 / 3.0,
            y: a.y + (b.y - a.y) * 2.0 / 3.0,
        },
        PointF {
            x: c.x + (b.x - c.x) * 2.0 / 3.0,
            y: c.y + (b.y - c.y) * 2.0 / 3.0,
        },
        c,
    );
}
fn arc(a: PointF, b: PointF, c: PointF) -> Path {
    let p = Path::new();
    bow(&p, a, b, c);
    p
}
#[allow(non_snake_case)]
fn P(x: f32, y: f32) -> PointF {
    PointF { x, y }
}

pub fn paint(toy: Plaything, g: &Graphics, t: f32) {
    let edge = |paths: &[&Path]| {
        let n = Pen::new(style::argb("FAFAF7", 1.0), 3.6, true);
        for p in paths {
            g.draw_path(&n, p);
        }
    };
    let fill = |p: &Path, k: &str| {
        if let Some(b) = Brush::new(style::argb(k, 1.0)) {
            g.fill_path(&b, p);
        }
        let n = Pen::new(style::argb("000000", 56.0 / 255.0), 0.7, true);
        g.draw_path(&n, p);
    };
    let line = |p: &Path, k: &str, w: f32, al: f32| {
        let n = Pen::new(style::argb(k, al as f64), w, true);
        g.draw_path(&n, p);
    };
    match toy {
        Plaything::Mouse => {
            let wag = (t * 14.0).sin() * 3.0;
            let w = 1.2 + (t * 9.0).cos().abs() * 3.4;
            let tail = curve(
                P(-10.0, -2.0),
                P(-15.0, -5.0),
                P(-18.0, 5.0 - wag),
                P(-23.0, 1.0 + wag),
            );
            let body = Path::new();
            body.bezier(P(13.0, -2.0), P(8.0, 11.0), P(-11.0, 12.0), P(-11.0, -4.0));
            body.bezier(P(-11.0, -4.0), P(-9.0, -6.0), P(10.0, -6.0), P(13.0, -2.0));
            body.close();
            let key = Path::new();
            key.line(-3.0, 6.0, -3.0, 10.0);
            key.start();
            key.ellipse(-3.0 - w, 10.0, w, 4.4);
            key.start();
            key.ellipse(-3.0, 10.0, w, 4.4);
            let ear = oval(3.5, 6.0, 3.6, 3.8);
            edge(&[&tail, &body, &ear, &key]);
            line(&tail, "E58B98", 1.8, 1.0);
            line(&key, "D9A02B", 1.7, 1.0);
            fill(&body, "9AA6B5");
            fill(&ear, "B9C3CF");
            fill(&oval(3.7, 5.8, 2.0, 2.2), "F0A9B4");
            fill(&oval(8.0, 1.6, 1.2, 1.4), "1D1D1F");
            fill(&oval(13.0, -1.6, 1.4, 1.3), "E58B98");
        }
        Plaything::Feather => {
            let f = (t * 11.0).sin() * 0.06;
            let turns = [-0.62 - f, 0.62 + f, 0.0];
            let mut paths = Vec::new();
            for i in 0..3 {
                let n = if i == 2 { 19.0 } else { 15.0 };
                let ang = turns[i];
                let p = Path::new();
                let rot = |x: f32, y: f32| -> PointF {
                    let (s, c) = (ang.sin(), ang.cos());
                    P(x * c - y * s, x * s + y * c)
                };
                let (a, b, c, d, e) = (
                    rot(0.0, 0.0),
                    rot(-6.5, -n * 0.35),
                    rot(-4.0, -n * 0.9),
                    rot(0.0, -n),
                    rot(0.0, 0.0),
                );
                p.bezier(a, b, c, d);
                p.bezier(d, rot(4.0, -n * 0.9), rot(6.5, -n * 0.35), e);
                p.close();
                paths.push(p);
            }
            let bead = oval(0.0, 0.0, 2.8, 2.8);
            let arr: Vec<&Path> = paths.iter().chain(std::iter::once(&bead)).collect();
            edge(&arr);
            let cols = ["37A6A0", "F0A33A", "E0567A"];
            for i in 0..3 {
                fill(&paths[i], cols[i]);
            }
            for q in turns {
                let p = Path::new();
                p.line(0.0, 0.0, q.sin() * 11.0, -q.cos() * 11.0);
                line(&p, "FFFFFF", 0.9, 0.7);
            }
            fill(&bead, "7A4B2E");
        }
        Plaything::Fish => {
            let w = (t * 13.0).sin() * 2.0;
            let fin = Path::new();
            fin.line(-8.0, 0.0, -16.5, 6.5 + w);
            bow(&fin, P(-16.5, 6.5 + w), P(-12.5, w), P(-16.5, -6.5 + w));
            fin.close();
            let body = Path::new();
            body.bezier(P(14.0, 0.0), P(8.0, 10.5), P(-4.0, 9.0), P(-10.0, 0.0));
            body.bezier(P(-10.0, 0.0), P(-4.0, -9.0), P(8.0, -10.5), P(14.0, 0.0));
            body.close();
            edge(&[&fin, &body]);
            fill(&fin, "F08A4B");
            fill(&body, "4FA9D8");
            for x in [-4.5f32, -0.5, 3.5] {
                let p = arc(P(x, 4.6), P(x + 2.6, 0.0), P(x, -4.6));
                line(&p, "FFFFFF", 1.2, 0.75);
            }
            let eye = Path::new();
            eye.line(7.6, 3.0, 10.0, 0.6);
            eye.start();
            eye.line(10.0, 3.0, 7.6, 0.6);
            line(&eye, "1D1D1F", 1.1, 1.0);
        }
        _ => {
            let k = if crate::model::red() {
                "C23A54"
            } else {
                "E5B437"
            };
            let o = oval(0.0, 0.0, 8.5, 8.5);
            let end = curve(P(6.0, -6.0), P(10.0, -11.0), P(12.0, -1.0), P(17.0, -5.0));
            edge(&[&o, &end]);
            line(&end, k, 1.5, 1.0);
            fill(&o, k);
            let st = g.save();
            g.set_clip(&o);
            for q in [
                arc(P(-2.0, -8.0), P(-6.0, -1.0), P(-1.0, 8.0)),
                arc(P(2.0, -8.0), P(-1.0, -1.0), P(4.0, 7.0)),
            ] {
                line(&q, "000000", 1.0, 0.25);
            }
            for q in [
                arc(P(-8.0, 3.0), P(1.0, 8.0), P(8.0, 1.0)),
                arc(P(-8.0, -1.0), P(1.0, 4.0), P(8.0, -2.0)),
                arc(P(-7.0, -5.0), P(1.0, 0.0), P(7.0, -5.0)),
            ] {
                line(&q, "FFFFFF", 1.0, 0.6);
            }
            g.restore(st);
            g.reset_clip();
        }
    }
}
