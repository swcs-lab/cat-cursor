#![allow(dead_code)]
use crate::maths::*;
use crate::pose::{EyeMode, Pose};
use crate::style::{Accessory, Animal, Style};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Prim {
    pub a: V4,
    pub b: V4,
    pub sh: V4,
    pub up: V4,
    pub info: V4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uniforms {
    pub view: V4,
    pub head_c: V4,
    pub head_f: V4,
    pub head_l: V4,
    pub head_u: V4,
    pub fur: V4,
    pub fur2: V4,
    pub eye: V4,
    pub pupil: V4,
    pub outline: V4,
    pub line: V4,
    pub inner: V4,
    pub acc: V4,
    pub p1: V4,
    pub p2: V4,
    pub p3: V4,
}

pub const CANVAS_W: f32 = 240.0;
pub const CANVAS_H: f32 = 220.0;
pub const ORIGIN_X: f32 = 120.0;
pub const ORIGIN_Y: f32 = 58.0;
const CAM_S: f32 = 0.42;
const CAM_C: f32 = 0.9075;

#[derive(Clone)]
pub struct RigFrame {
    pub prims: Vec<Prim>,
    pub u: Uniforms,
    pub head: V2,
    pub ear_top: V2,
    pub paw: V2,
    pub bones: Vec<Vec<V2>>,
}

#[derive(Clone, Copy)]
enum Part {
    Body,
    Neck,
    Head,
    Foreleg,
    Forelow,
    Hindleg,
    Hindlow,
    Paw,
    Ear,
    Tail,
    Acc,
    White,
    Muzzle,
}
impl Part {
    fn id(self) -> f32 {
        match self {
            Part::Body => 0.0,
            Part::Neck => 1.0,
            Part::Head => 2.0,
            Part::Foreleg => 3.0,
            Part::Forelow => 4.0,
            Part::Hindleg => 5.0,
            Part::Hindlow => 6.0,
            Part::Paw => 7.0,
            Part::Ear => 8.0,
            Part::Tail => 9.0,
            Part::Acc => 10.0,
            Part::White => 11.0,
            Part::Muzzle => 12.0,
        }
    }
}

pub fn project_ground(x: f32, y: f32) -> V2 {
    V2::new(x, y * CAM_S)
}

struct Rig<'a> {
    pose: &'a Pose,
    ch: f32,
    sh: f32,
    cx: f32,
    sx: f32,
    cy: f32,
    sy: f32,
    rolling: bool,
    f: V3,
    l: V3,
    u: V3,
    hs: f32,
    o: RigFrame,
}
impl<'a> Rig<'a> {
    fn new(p: &'a Pose, heading: f32) -> Self {
        let mut o = RigFrame {
            prims: Vec::with_capacity(80),
            u: unsafe { std::mem::zeroed() },
            head: V2::default(),
            ear_top: V2::default(),
            paw: V2::default(),
            bones: Vec::new(),
        };
        o.u.line.w = 1.0;
        Rig {
            pose: p,
            ch: heading.cos(),
            sh: heading.sin(),
            cx: p.roll_x.cos(),
            sx: p.roll_x.sin(),
            cy: p.roll_y.cos(),
            sy: p.roll_y.sin(),
            rolling: abs(p.roll_x) > 0.01 || abs(p.roll_y) > 0.01,
            f: V3::default(),
            l: V3::default(),
            u: V3::default(),
            hs: 1.0,
            o,
        }
    }
    fn rot(&self, v: V3) -> V3 {
        if !self.rolling {
            return v;
        }
        let a = V3::new(
            v.x * self.cy + v.z * self.sy,
            v.y,
            -v.x * self.sy + v.z * self.cy,
        );
        V3::new(
            a.x,
            a.y * self.cx - a.z * self.sx,
            a.y * self.sx + a.z * self.cx,
        )
    }
    fn world(&self, mut q: V3) -> V3 {
        const PIVOT: f32 = 23.0;
        q.z -= PIVOT;
        q = self.rot(q);
        q.z += PIVOT;
        q.x *= 1.0 - self.pose.squash * 0.5;
        q.y *= 1.0 - self.pose.squash * 0.5;
        q.z = q.z * (1.0 + self.pose.squash) + self.pose.lift;
        V3::new(
            q.x * self.ch - q.y * self.sh,
            q.x * self.sh + q.y * self.ch,
            q.z,
        )
    }
    fn view_dir(&self, d: V3) -> V3 {
        let q = self.rot(d);
        let w = V3::new(
            q.x * self.ch - q.y * self.sh,
            q.x * self.sh + q.y * self.ch,
            q.z,
        );
        V3::new(w.x, w.y * CAM_S + w.z * CAM_C, -w.y * CAM_C + w.z * CAM_S)
    }
    fn proj(w: V3) -> V3 {
        V3::new(
            w.x + ORIGIN_X,
            w.y * CAM_S + w.z * CAM_C + ORIGIN_Y,
            -w.y * CAM_C + w.z * CAM_S,
        )
    }
    fn ground(w: V3) -> V2 {
        V2::new(
            w.x + w.z * 0.24 + ORIGIN_X,
            (w.y - w.z * 0.02) * CAM_S + ORIGIN_Y - 1.0,
        )
    }
    fn flat(&self, p: V3) -> V2 {
        let q = Self::proj(self.world(p));
        V2::new(q.x, q.y)
    }
    fn h(&self, f: f32, l: f32, u: f32) -> V3 {
        self.pose.head + (self.f * f + self.l * l + self.u * u) * self.hs
    }
    fn add(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32) {
        self.add_p(a, ra, b, rb, part, k, None, 0.0, 1.0, 0.0);
    }
    fn add_p(
        &mut self,
        a: V3,
        ra: f32,
        b: V3,
        rb: f32,
        part: Part,
        k: f32,
        up: Option<V3>,
        t0: f32,
        t1: f32,
        side: f32,
    ) {
        let (wa, wb) = (self.world(a), self.world(b));
        let (ga, gb) = (Self::ground(wa), Self::ground(wb));
        let up = up.unwrap_or(V3::new(0.0, 0.0, 1.0));
        self.o.prims.push(Prim {
            a: V4::from_v3(Self::proj(wa), ra),
            b: V4::from_v3(Self::proj(wb), rb),
            sh: V4::new(ga.x, ga.y, gb.x, gb.y),
            up: V4::from_v3(self.view_dir(up), k),
            info: V4::new(part.id(), t0, t1, side),
        });
    }
    fn leg(&mut self, root: V3, paw: V3, front: bool) {
        let knee = V3::mix(root, paw, 0.52) + V3::new(if front { -2.0 } else { 4.0 }, 0.0, 0.0);
        let foot = paw + V3::new(3.2, 0.0, 0.0);
        let p = if front { Part::Foreleg } else { Part::Hindleg };
        self.add_p(
            root,
            if front { 8.0 } else { 9.4 },
            knee,
            6.7,
            p,
            6.0,
            None,
            0.0,
            0.5,
            0.0,
        );
        let p2 = if front { Part::Forelow } else { Part::Hindlow };
        self.add_p(knee, 6.7, paw, 6.0, p2, 4.0, None, 0.5, 1.0, 0.0);
        self.add(paw, 6.2, foot, 6.0, Part::Paw, 2.0);
        self.o.bones.push(vec![
            self.flat(root),
            self.flat(knee),
            self.flat(paw),
            self.flat(foot),
        ]);
    }
    fn run(mut self, s: &Style, eyes: EyeMode, spinner: f32, time: f32, shadow: f32) -> RigFrame {
        let pose = self.pose;
        let axis = (pose.chest - pose.hip).unit();
        let dorsal = (V3::new(-axis.z, 0.0, axis.x) + V3::new(0.0, 0.0, 0.001)).unit();
        let hr = pose.hip_r * s.chub;
        let cr = pose.chest_r * s.chub;
        self.add_p(
            pose.hip,
            hr,
            pose.chest,
            cr,
            Part::Body,
            0.0,
            Some(dorsal),
            0.0,
            1.0,
            0.0,
        );
        let (cyaw, syaw, cp, sp, cr2, sr) = (
            cos(pose.head_yaw),
            sin(pose.head_yaw),
            cos(pose.head_pitch),
            sin(pose.head_pitch),
            cos(pose.head_roll),
            sin(pose.head_roll),
        );
        self.f = V3::new(cyaw * cp, syaw * cp, sp);
        let l0 = V3::new(-syaw, cyaw, 0.0);
        let u0 = V3::cross(self.f, l0);
        self.l = l0 * cr2 + u0 * sr;
        self.u = u0 * cr2 - l0 * sr;
        self.hs = s.head * 1.1;
        let neck_end = V3::mix(pose.chest, pose.head, 0.6);
        self.add_p(
            pose.chest,
            cr * 0.92,
            neck_end,
            13.0 * self.hs,
            Part::Neck,
            9.0,
            Some(dorsal),
            0.0,
            1.0,
            0.0,
        );
        let r = 19.0 * self.hs;
        self.add_p(
            self.h(-1.5, 0.0, 2.0),
            18.0 * self.hs,
            self.h(3.0, 0.0, -3.0),
            16.0 * self.hs,
            Part::Head,
            8.0,
            Some(self.u),
            0.0,
            1.0,
            0.0,
        );
        let fox = s.animal == Animal::Fox;
        if fox || s.animal == Animal::Dog {
            self.add_p(
                self.h(8.0, 0.0, -6.0),
                10.0 * self.hs,
                self.h(if fox { 23.0 } else { 19.0 }, 0.0, -7.0),
                (if fox { 3.2 } else { 7.0 }) * self.hs,
                Part::Muzzle,
                5.0,
                Some(self.u),
                0.0,
                1.0,
                0.0,
            );
        }
        if s.animal == Animal::Bear {
            self.add_p(
                self.h(8.0, 0.0, -6.0),
                9.0 * self.hs,
                self.h(15.0, 0.0, -6.0),
                7.0 * self.hs,
                Part::Muzzle,
                3.0,
                Some(self.u),
                0.0,
                1.0,
                0.0,
            );
        }
        let e = s.ears;
        let back = pose.ear_back;
        for side in [1.0f32, -1.0] {
            if s.animal == Animal::Bunny {
                let flop = 0.12 + back * 0.7;
                let mid = self.h(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e);
                let tip = self.h(
                    -4.0 - 46.0 * flop,
                    side * (11.0 + 6.0 * flop),
                    10.0 + 46.0 * e * (1.0 - flop * 0.5),
                );
                self.add_p(
                    self.h(-1.0, side * 7.0, 11.0),
                    6.0,
                    mid,
                    7.2,
                    Part::Ear,
                    5.0,
                    Some(self.f),
                    0.0,
                    0.5,
                    side,
                );
                self.add_p(
                    mid,
                    7.2,
                    tip,
                    3.6,
                    Part::Ear,
                    3.0,
                    Some(self.f),
                    0.5,
                    1.0,
                    side,
                );
            } else if s.animal == Animal::Bear {
                self.add_p(
                    self.h(-2.0, side * 12.0, 12.0),
                    7.0 * e,
                    self.h(-3.0 - 4.0 * back, side * 14.0, 17.0),
                    7.0 * e,
                    Part::Ear,
                    2.0,
                    Some(self.f),
                    0.0,
                    1.0,
                    side,
                );
            } else if s.animal == Animal::Dog {
                self.add_p(
                    self.h(-2.0, side * 13.0, 12.0),
                    6.0,
                    self.h(-3.0 - 6.0 * back, side * 20.0, 6.0),
                    7.5 * e,
                    Part::Ear,
                    3.0,
                    Some(self.f),
                    0.0,
                    0.5,
                    side,
                );
                self.add_p(
                    self.h(-3.0 - 6.0 * back, side * 20.0, 6.0),
                    7.5 * e,
                    self.h(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e),
                    6.0 * e,
                    Part::Ear,
                    2.0,
                    Some(self.f),
                    0.5,
                    1.0,
                    side,
                );
            } else {
                let tall = (24.0 - 6.0 * back) * e * (1.0 - pose.tuck * 0.55);
                let mid = self.h(
                    -2.5 - 4.0 * back,
                    side * (11.0 + 2.0 * back),
                    9.0 + tall * 0.5,
                );
                let tip = self.h(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall);
                self.add_p(
                    self.h(-2.0, side * 9.0, 7.0),
                    10.5,
                    mid,
                    6.9,
                    Part::Ear,
                    6.0,
                    Some(self.f),
                    0.0,
                    0.5,
                    side,
                );
                self.add_p(
                    mid,
                    6.9,
                    tip,
                    1.5 + pose.tuck * 3.0,
                    Part::Ear,
                    5.0,
                    Some(self.f),
                    0.5,
                    1.0,
                    side,
                );
            }
        }
        self.leg(pose.chest + V3::new(0.0, 6.0, -3.0), pose.fl, true);
        self.leg(pose.chest + V3::new(0.0, -6.0, -3.0), pose.fr, true);
        self.leg(pose.hip + V3::new(-1.0, 7.0, -3.0), pose.hl, false);
        self.leg(pose.hip + V3::new(-1.0, -7.0, -3.0), pose.hr, false);
        let mut tp = pose.hip + pose.tail_base;
        let mut el = pose.tail_up;
        let mut sd = pose.tail_side;
        let mut tail = vec![self.flat(pose.hip), self.flat(tp)];
        if s.animal == Animal::Bunny || s.animal == Animal::Bear {
            let n = pose.hip + V3::new(-hr * 0.95, 0.0, 4.0);
            self.add_p(
                n,
                7.0 * s.tail,
                n + V3::new(-1.0, 0.0, 1.0),
                7.0 * s.tail,
                if s.animal == Animal::Bunny {
                    Part::White
                } else {
                    Part::Tail
                },
                1.0,
                None,
                0.0,
                1.0,
                0.0,
            );
        } else {
            const N: usize = 18;
            let seg = 60.0 * s.tail * (1.0 - pose.tuck * 0.55) / N as f32;
            let rad = |t: f32| -> f32 {
                5.2 - 2.2 * t
                    + (s.fluff - 1.0) * 4.2 * sin(PI * min(1.0, 0.12 + t * 0.86))
                    + if t == 0.0 { 0.8 } else { 0.0 }
            };
            for i in 0..N {
                let q = tp + V3::new(-el.cos() * sd.cos(), el.cos() * sd.sin(), el.sin()) * seg;
                let mut q = q;
                if !self.rolling {
                    q.z = max(q.z, 4.5);
                }
                let t0 = i as f32 / N as f32;
                let t1 = (i + 1) as f32 / N as f32;
                self.add_p(
                    tp,
                    rad(t0),
                    q,
                    rad(t1),
                    Part::Tail,
                    if i == 0 { 7.0 } else { 1.5 },
                    Some(V3::new(-1.0, 0.0, 0.0)),
                    t0,
                    t1,
                    0.0,
                );
                tp = q;
                tail.push(self.flat(q));
                let w = i as f32 / (N - 1) as f32;
                let share = 7.0 / N as f32 * (0.55 + 0.9 * w);
                el += pose.tail_curl * 1.16 * share;
                sd += (pose.tail_side_curl + pose.tail_wave * sin(time * 3.2 - w * 3.4)) * share;
            }
        }
        match s.accessory {
            Accessory::Collar | Accessory::Bow => {
                let n = V3::mix(pose.chest, pose.head, 0.42);
                let f = (pose.head - pose.chest).unit();
                let fw = (V3::new(f.z, 0.0, -f.x) + V3::new(0.001, 0.0, 0.0)).unit();
                let r = 12.6 * max(s.chub, self.hs);
                let mut prev = n + fw * (r * 0.9);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI;
                    let q = n + (fw * (a.cos() * 0.9) + V3::new(0.0, 1.0, 0.0) * a.sin()) * r;
                    self.add(prev, 2.6, q, 2.6, Part::Acc, 0.0);
                    prev = q;
                }
                let c = n + fw * (r + 2.5) - f;
                if s.accessory == Accessory::Collar {
                    self.add(c - f * 2.5, 4.0, c - f * 3.0, 4.0, Part::White, 0.0);
                } else {
                    for y in [1.0f32, -1.0] {
                        self.add(
                            c + V3::new(0.0, y, 0.0),
                            1.6,
                            c + V3::new(0.0, y * 8.5, 0.0) + f * 0.5,
                            5.0,
                            Part::Acc,
                            0.0,
                        );
                    }
                    self.add(c + fw * 2.0, 2.6, c + fw * 2.0, 2.5, Part::White, 0.0);
                }
            }
            Accessory::Santa => {
                let tilt = sin(time * 2.0) * 2.0;
                let mut prev = self.h(1.0, 12.5, 14.5);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI;
                    let q = self.h(1.0 + 10.0 * -(a.sin()), 12.5 * a.cos(), 14.5);
                    self.add(prev, 3.6, q, 3.6, Part::White, 0.0);
                    prev = q;
                }
                self.add(
                    self.h(0.0, 0.0, 17.0),
                    11.5,
                    self.h(-5.0, 4.0, 33.0),
                    5.5,
                    Part::Acc,
                    0.0,
                );
                self.add(
                    self.h(-5.0, 4.0, 33.0),
                    5.5,
                    self.h(-12.0, 14.0 + tilt, 34.0),
                    2.6,
                    Part::Acc,
                    1.0,
                );
                self.add(
                    self.h(-13.0, 18.0 + tilt, 30.0),
                    4.8,
                    self.h(-13.0, 18.0 + tilt, 30.1),
                    4.8,
                    Part::White,
                    0.0,
                );
            }
            _ => {}
        }
        let hc = Self::proj(self.world(self.h(1.2, 0.0, 0.0)));
        let fur = crate::style::vec4(&s.fur);
        let lum = fur.x * 0.3 + fur.y * 0.59 + fur.z * 0.11;
        let line = |x: f32| {
            if lum < 0.25 {
                x + (1.0 - x) * 0.26
            } else {
                x * 0.72
            }
        };
        let vf = V4::from_v3(self.view_dir(self.f), 0.0);
        let vl = V4::from_v3(self.view_dir(self.l), 0.0);
        let vu = V4::from_v3(self.view_dir(self.u), 0.0);
        let fur2 = crate::style::vec4(&s.fur2);
        let eye = crate::style::vec4(&s.eye);
        let pupil = crate::style::vec4(&s.pupil);
        let outline = crate::style::vec4(&s.outline);
        let inner = crate::style::vec4(&s.inner);
        let acc = crate::style::vec4(&s.accessory_color);
        let linec = V4::new(line(fur.x), line(fur.y), line(fur.z), 1.0);
        let p1 = V4::new(
            s.pattern as i32 as f32,
            3.4 * s.outline_width,
            eyes as i32 as f32,
            pose.eye_open,
        );
        let p2 = V4::new(
            pose.mouth,
            spinner,
            if s.nose { 1.0 } else { 0.0 },
            s.eye_size,
        );
        let p3 = V4::new(0.17 * shadow, s.pupil_size, s.animal as i32 as f32, 0.0);
        let ear_top = V2::new(
            hc.x,
            max(
                self.flat(self.h(-4.0, 13.0, 38.0)).y,
                self.flat(self.h(-4.0, -13.0, 38.0)).y,
            ),
        );
        let paw = self.flat(
            V3::mix(
                pose.fl,
                pose.fr,
                clamp01((pose.fr.x - pose.fl.x) / 12.0 + 0.5),
            ) + V3::new(5.0, 0.0, -4.0),
        );
        let b1 = vec![
            self.flat(pose.hip),
            self.flat(V3::mix(pose.hip, pose.chest, 0.5)),
            self.flat(pose.chest),
            self.flat(neck_end),
            self.flat(pose.head),
        ];
        let b2 = vec![
            self.flat(pose.head),
            self.flat(self.h(-2.0, 9.0, 14.0)),
            self.flat(self.h(-4.0, 13.0, 36.0)),
        ];
        let b3 = vec![
            self.flat(pose.head),
            self.flat(self.h(-2.0, -9.0, 14.0)),
            self.flat(self.h(-4.0, -13.0, 36.0)),
        ];
        let o = &mut self.o;
        o.u.head_c = V4::from_v3(hc, r);
        o.u.head_f = vf;
        o.u.head_l = vl;
        o.u.head_u = vu;
        o.u.fur = fur;
        o.u.fur2 = fur2;
        o.u.eye = eye;
        o.u.pupil = pupil;
        o.u.outline = outline;
        o.u.inner = inner;
        o.u.acc = acc;
        o.u.line = linec;
        o.u.p1 = p1;
        o.u.p2 = p2;
        o.u.p3 = p3;
        o.u.view.z = o.prims.len() as f32;
        o.u.view.w = time;
        o.head = V2::new(hc.x, hc.y);
        o.ear_top = ear_top;
        o.paw = paw;
        o.bones.push(tail);
        o.bones.push(b1);
        o.bones.push(b2);
        o.bones.push(b3);
        self.o
    }
}

pub fn build(
    pose: &Pose,
    s: &Style,
    heading: f32,
    eyes: EyeMode,
    spinner: f32,
    time: f32,
    shadow: f32,
) -> RigFrame {
    Rig::new(pose, heading).run(s, eyes, spinner, time, shadow)
}
