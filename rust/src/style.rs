#![allow(dead_code)]
use crate::json::Json;
use crate::lang;
use crate::maths::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animal {
    Cat = 0,
    Fox = 1,
    Bunny = 2,
    Bear = 3,
    Dog = 4,
    Picture = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Solid = 0,
    Tabby = 1,
    Tuxedo = 2,
    Patches = 3,
    Points = 4,
    Spots = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accessory {
    None = 0,
    Collar = 1,
    Bow = 2,
    Santa = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plaything {
    None = 0,
    Any = 1,
    Yarn = 2,
    Mouse = 3,
    Feather = 4,
    Fish = 5,
}

impl Animal {
    pub fn names() -> [&'static str; 6] {
        ["cat", "fox", "bunny", "bear", "dog", "picture"]
    }
    pub fn from_str(s: &str) -> Option<Animal> {
        Self::names()
            .iter()
            .position(|x| *x == s)
            .map(|i| self_from(i))
    }
    pub fn word(self) -> &'static str {
        ["MEOW!", "YIP!", "SQUEAK!", "ROAR!", "WOOF!", "HEY!"][self as usize]
    }
    pub fn label(self) -> String {
        lang::l(&format!("animal.{}", Self::names()[self as usize]), &[])
    }
}
fn self_from(i: usize) -> Animal {
    [
        Animal::Cat,
        Animal::Fox,
        Animal::Bunny,
        Animal::Bear,
        Animal::Dog,
        Animal::Picture,
    ][i]
}
impl Pattern {
    pub fn names() -> [&'static str; 6] {
        ["solid", "tabby", "tuxedo", "patches", "points", "spots"]
    }
    pub fn label(self) -> String {
        lang::l(&format!("pattern.{}", Self::names()[self as usize]), &[])
    }
}
impl Accessory {
    pub fn names() -> [&'static str; 4] {
        ["none", "collar", "bow", "santa"]
    }
    pub fn label(self) -> String {
        lang::l(&format!("wear.{}", Self::names()[self as usize]), &[])
    }
}
impl Plaything {
    pub fn names() -> [&'static str; 6] {
        ["none", "any", "yarn", "mouse", "feather", "fish"]
    }
    pub fn from_saved(s: &str) -> Plaything {
        Self::names()
            .iter()
            .position(|x| *x == s)
            .map(|i| {
                [
                    Plaything::None,
                    Plaything::Any,
                    Plaything::Yarn,
                    Plaything::Mouse,
                    Plaything::Feather,
                    Plaything::Fish,
                ][i]
            })
            .unwrap_or(Plaything::Yarn)
    }
    pub fn label(self) -> String {
        lang::l(&format!("toy.{}", Self::names()[self as usize]), &[])
    }
}

#[derive(Clone, Debug)]
pub struct Style {
    pub id: String,
    pub name: String,
    pub animal: Animal,
    pub pattern: Pattern,
    pub fur: String,
    pub fur2: String,
    pub eye: String,
    pub pupil: String,
    pub pupil_size: f32,
    pub eye_size: f32,
    pub outline: String,
    pub outline_width: f32,
    pub inner: String,
    pub nose: bool,
    pub accent: String,
    pub accessory: Accessory,
    pub accessory_color: String,
    pub chub: f32,
    pub head: f32,
    pub ears: f32,
    pub tail: f32,
    pub fluff: f32,
    pub word: String,
    pub emoji: String,
    pub image_file: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "Midnight".into(),
            animal: Animal::Cat,
            pattern: Pattern::Solid,
            fur: "050505".into(),
            fur2: "2A2A2A".into(),
            eye: "E5B437".into(),
            pupil: "050505".into(),
            pupil_size: 0.68,
            eye_size: 1.0,
            outline: "FAFAF7".into(),
            outline_width: 1.0,
            inner: "161616".into(),
            nose: false,
            accent: "E5B437".into(),
            accessory: Accessory::None,
            accessory_color: "D8392F".into(),
            chub: 1.0,
            head: 1.0,
            ears: 1.0,
            tail: 1.0,
            fluff: 1.0,
            word: "MEOW!".into(),
            emoji: "\u{1F438}".into(),
            image_file: None,
        }
    }
}

pub fn new_id() -> String {
    // pseudo-GUID, uppercase, stable shape like the C# app
    let mut b = [0u8; 16];
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut s = t ^ (random(0.0, 1.0e18) as u64).rotate_left(17);
    for x in b.iter_mut() {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *x = (s >> 33) as u8;
    }
    b[6] = (b[6] & 0x0F) | 0x40;
    b[8] = (b[8] & 0x3F) | 0x80;
    let h: String = b.iter().map(|x| format!("{:02X}", x)).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

pub fn hex(r: i32, g: i32, b: i32) -> String {
    format!(
        "{:02X}{:02X}{:02X}",
        r.clamp(0, 255),
        g.clamp(0, 255),
        b.clamp(0, 255)
    )
}

pub fn rgb(hex: &str) -> (u8, u8, u8) {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    (
        ((v >> 16) & 255) as u8,
        ((v >> 8) & 255) as u8,
        (v & 255) as u8,
    )
}
pub fn argb(hex: &str, alpha: f64) -> u32 {
    let (r, g, b) = rgb(hex);
    let a = (alpha.max(0.0).min(1.0) * 255.0) as u32;
    (a << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}
pub fn vec4(hex: &str) -> V4 {
    let (r, g, b) = rgb(hex);
    V4::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

impl PartialEq for Style {
    fn eq(&self, o: &Self) -> bool {
        self.key() == o.key()
    }
}

impl Style {
    pub fn copy(&self) -> Style {
        self.clone()
    }
    pub fn key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.id,
            self.name,
            Animal::names()[self.animal as usize],
            self.pattern as i32,
            self.fur,
            self.fur2,
            self.eye,
            self.pupil,
            self.pupil_size,
            self.eye_size,
            self.outline,
            self.outline_width,
            self.inner,
            self.nose,
            self.accent,
            Accessory::names()[self.accessory as usize],
            self.accessory_color,
            self.chub,
            self.head,
            self.ears,
            self.tail,
            self.fluff,
            self.word,
            self.emoji,
            self.image_file.clone().unwrap_or_default(),
            ""
        )
    }
    pub fn is_builtin(&self) -> bool {
        builtins().iter().any(|b| b.id == self.id)
    }
    pub fn title(&self) -> String {
        if let Some(b) = builtins().iter().find(|x| x.id == self.id) {
            if b.name == self.name {
                return lang::l(&format!("style.{}", self.id), &[]);
            }
        }
        self.name.clone()
    }
    pub fn says(&self) -> String {
        let map = [
            ("MEOW!", "meow"),
            ("YIP!", "yip"),
            ("SQUEAK!", "squeak"),
            ("ROAR!", "roar"),
            ("WOOF!", "woof"),
            ("HEY!", "hey"),
            ("RIBBIT!", "ribbit"),
            ("ZAP!", "zap"),
            ("FWOOSH!", "fwoosh"),
            ("BRRR!", "brrr"),
            ("BOOM!", "boom"),
            ("POOF!", "poof"),
            ("TA-DA!", "tada"),
        ];
        if let Some((_, k)) = map.iter().find(|(w, _)| *w == self.word) {
            lang::l(&format!("word.{k}"), &[])
        } else {
            self.word.clone()
        }
    }
    pub fn to_json(&self) -> Json {
        let mut o: Vec<(String, Json)> = Vec::new();
        fn s(o: &mut Vec<(String, Json)>, k: &str, v: &str) {
            o.push((k.into(), Json::Str(v.into())));
        }
        fn f(o: &mut Vec<(String, Json)>, k: &str, v: f32) {
            o.push((k.into(), Json::Num(v as f64)));
        }
        s(&mut o, "id", &self.id);
        s(&mut o, "name", &self.name);
        s(&mut o, "animal", Animal::names()[self.animal as usize]);
        o.push(("pattern".into(), Json::Num(self.pattern as i32 as f64)));
        s(&mut o, "fur", &self.fur);
        s(&mut o, "fur2", &self.fur2);
        s(&mut o, "eye", &self.eye);
        s(&mut o, "pupil", &self.pupil);
        f(&mut o, "pupilSize", self.pupil_size);
        f(&mut o, "eyeSize", self.eye_size);
        s(&mut o, "outline", &self.outline);
        f(&mut o, "outlineWidth", self.outline_width);
        s(&mut o, "inner", &self.inner);
        o.push(("nose".into(), Json::Bool(self.nose)));
        s(&mut o, "accent", &self.accent);
        s(
            &mut o,
            "accessory",
            Accessory::names()[self.accessory as usize],
        );
        s(&mut o, "accessoryColor", &self.accessory_color);
        f(&mut o, "chub", self.chub);
        f(&mut o, "head", self.head);
        f(&mut o, "ears", self.ears);
        f(&mut o, "tail", self.tail);
        f(&mut o, "fluff", self.fluff);
        s(&mut o, "word", &self.word);
        s(&mut o, "emoji", &self.emoji);
        if let Some(f) = &self.image_file {
            s(&mut o, "imageFile", f);
        }
        Json::Obj(o)
    }
    pub fn from_json(d: &Json) -> Style {
        let mut s = Style::default();
        let get_s = |k: &str| d.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        if let Some(v) = get_s("id") {
            if !v.is_empty() {
                s.id = v;
            }
        }
        if let Some(v) = get_s("name") {
            s.name = v;
        }
        if let Some(v) = d.get("animal") {
            if let Some(t) = v.as_str().and_then(Animal::from_str) {
                s.animal = t;
            }
        }
        if let Some(v) = d.get("pattern") {
            if let Some(n) = v.as_i64() {
                s.pattern = [
                    Pattern::Solid,
                    Pattern::Tabby,
                    Pattern::Tuxedo,
                    Pattern::Patches,
                    Pattern::Points,
                    Pattern::Spots,
                ][(n.clamp(0, 5)) as usize];
            } else if let Some(t) = v.as_str() {
                if let Some(i) = Pattern::names().iter().position(|x| *x == t) {
                    s.pattern = [
                        Pattern::Solid,
                        Pattern::Tabby,
                        Pattern::Tuxedo,
                        Pattern::Patches,
                        Pattern::Points,
                        Pattern::Spots,
                    ][i];
                }
            }
        }
        for (k, set) in [
            ("fur", 0),
            ("fur2", 1),
            ("eye", 2),
            ("pupil", 3),
            ("outline", 4),
            ("inner", 5),
            ("accent", 6),
            ("accessoryColor", 7),
        ] {
            if let Some(v) = get_s(k) {
                match set {
                    0 => s.fur = v,
                    1 => s.fur2 = v,
                    2 => s.eye = v,
                    3 => s.pupil = v,
                    4 => s.outline = v,
                    5 => s.inner = v,
                    6 => s.accent = v,
                    _ => s.accessory_color = v,
                }
            }
        }
        fn num(v: &Json) -> Option<f32> {
            v.as_f64().map(|x| x as f32).filter(|x| x.is_finite())
        }
        if let Some(v) = d.get("pupilSize").and_then(num) {
            s.pupil_size = v;
        }
        if let Some(v) = d.get("eyeSize").and_then(num) {
            s.eye_size = v;
        }
        if let Some(v) = d.get("outlineWidth").and_then(num) {
            s.outline_width = v;
        }
        if let Some(v) = d.get("nose").and_then(|x| x.as_bool()) {
            s.nose = v;
        }
        if let Some(t) =
            get_s("accessory").and_then(|x| Accessory::names().iter().position(|n| *n == x))
        {
            s.accessory = [
                Accessory::None,
                Accessory::Collar,
                Accessory::Bow,
                Accessory::Santa,
            ][t];
        }
        if let Some(v) = d.get("chub").and_then(num) {
            s.chub = v;
        }
        if let Some(v) = d.get("head").and_then(num) {
            s.head = v;
        }
        if let Some(v) = d.get("ears").and_then(num) {
            s.ears = v;
        }
        if let Some(v) = d.get("tail").and_then(num) {
            s.tail = v;
        }
        if let Some(v) = d.get("fluff").and_then(num) {
            s.fluff = v;
        }
        if let Some(v) = get_s("word") {
            s.word = v;
        }
        if let Some(v) = get_s("emoji") {
            s.emoji = v;
        }
        if let Some(v) = get_s("imageFile") {
            if !v.is_empty() {
                s.image_file = Some(v);
            }
        }
        s
    }
    pub fn surprise() -> Style {
        let names_raw = lang::l("surprise.names", &[]);
        let names: Vec<&str> = names_raw
            .split(|c| c == ',' || c == '，' || c == '、')
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .collect();
        let mut s = Style::default();
        s.name = if names.is_empty() {
            "Biscuit".into()
        } else {
            names[(random(0.0, names.len() as f64) as usize).min(names.len() - 1)].to_string()
        };
        let animals = [
            Animal::Cat,
            Animal::Cat,
            Animal::Cat,
            Animal::Fox,
            Animal::Bunny,
            Animal::Bear,
            Animal::Dog,
        ];
        s.animal = animals[(random(0.0, 7.0) as usize).min(6)];
        s.word = s.animal.word().into();
        s.pattern = [
            Pattern::Solid,
            Pattern::Tabby,
            Pattern::Tuxedo,
            Pattern::Patches,
            Pattern::Points,
            Pattern::Spots,
        ][(random(0.0, 6.0) as usize).min(5)];
        let h = random(0.0, 1.0);
        let dark = random(0.0, 2.0) as usize == 0;
        s.fur = hsb(
            h,
            random(0.15, 0.7),
            if dark {
                random(0.1, 0.35)
            } else {
                random(0.75, 1.0)
            },
        );
        s.fur2 = hsb(
            h + random(-0.08, 0.08),
            random(0.2, 0.7),
            if dark {
                random(0.6, 1.0)
            } else {
                random(0.3, 0.6)
            },
        );
        s.eye = hsb((h + 0.5).rem_euclid(1.0), 0.65, 0.95);
        s.pupil = "101010".into();
        s.pupil_size = random(0.6, 0.85) as f32;
        s.inner = hsb(0.98, 0.3, 0.92);
        s.nose = random(0.0, 2.0) as usize == 0;
        s.accent = s.eye.clone();
        s.accessory = [
            Accessory::None,
            Accessory::Collar,
            Accessory::Bow,
            Accessory::Santa,
        ][(random(0.0, 4.0) as usize).min(3)];
        s.accessory_color = hsb((h + 0.35).rem_euclid(1.0), 0.75, 0.85);
        s.chub = random(0.88, 1.22) as f32;
        s.head = random(0.89, 1.15) as f32;
        s.ears = random(0.8, 1.25) as f32;
        s.tail = random(0.7, 1.2) as f32;
        s.fluff = if s.animal == Animal::Fox {
            2.4
        } else {
            random(0.9, 1.9) as f32
        };
        s
    }
    pub fn head_style() -> Style {
        builtins()[0].clone()
    }
}

fn hsb(mut h: f64, s: f64, b: f64) -> String {
    h = (h - h.floor()) * 6.0;
    let f = |n: f64| -> f64 {
        let k = (n + h) % 6.0;
        b - b * s * (k.min(4.0 - k)).max(0.0).min(1.0)
    };
    hex(
        (f(5.0) * 255.0).round() as i32,
        (f(3.0) * 255.0).round() as i32,
        (f(1.0) * 255.0).round() as i32,
    )
}

static BUILTINS: std::sync::OnceLock<Vec<Style>> = std::sync::OnceLock::new();
pub fn builtins() -> &'static Vec<Style> {
    BUILTINS.get_or_init(|| {
        let mut v = Vec::new();
        let mut add = |f: &dyn Fn(&mut Style)| {
            let mut s = Style {
                id: String::new(),
                ..Default::default()
            };
            f(&mut s);
            v.push(s);
        };
        add(&|s| {
            s.id = "midnight".into();
        });
        add(&|s| {
            s.id = "marmalade".into();
            s.name = "Marmalade".into();
            s.pattern = Pattern::Tabby;
            s.fur = "F08C2E".into();
            s.fur2 = "B9531A".into();
            s.eye = "FFFFFF".into();
            s.pupil = "1A1210".into();
            s.pupil_size = 0.84;
            s.inner = "F6B07A".into();
        });
        add(&|s| {
            s.id = "tuxedo".into();
            s.name = "Tuxedo".into();
            s.pattern = Pattern::Tuxedo;
            s.fur = "17181C".into();
            s.fur2 = "FBFAF6".into();
            s.eye = "8CCB5E".into();
            s.pupil = "0B0B0B".into();
            s.pupil_size = 0.7;
            s.outline = "D9DCE3".into();
            s.inner = "E9A7A7".into();
            s.nose = true;
            s.accessory = Accessory::Bow;
        });
        add(&|s| {
            s.id = "calico".into();
            s.name = "Calico".into();
            s.pattern = Pattern::Patches;
            s.fur = "FBF5EA".into();
            s.fur2 = "E58A3A".into();
            s.eye = "5B9E6B".into();
            s.pupil = "171310".into();
            s.pupil_size = 0.74;
            s.outline = "C9BBA6".into();
            s.inner = "F2B6AC".into();
            s.nose = true;
        });
        add(&|s| {
            s.id = "siamese".into();
            s.name = "Siamese".into();
            s.pattern = Pattern::Points;
            s.fur = "EFE2CC".into();
            s.fur2 = "4A382F".into();
            s.eye = "6FB6E8".into();
            s.pupil = "14202B".into();
            s.pupil_size = 0.62;
            s.inner = "6B5145".into();
        });
        add(&|s| {
            s.id = "smoke".into();
            s.name = "Smoke".into();
            s.pattern = Pattern::Tabby;
            s.fur = "8E97A3".into();
            s.fur2 = "59626F".into();
            s.eye = "F2D24B".into();
            s.pupil = "15181C".into();
            s.pupil_size = 0.66;
            s.inner = "C8A3A6".into();
            s.nose = true;
            s.accessory = Accessory::Collar;
            s.chub = 1.1;
        });
        add(&|s| {
            s.id = "fox".into();
            s.name = "Fox".into();
            s.animal = Animal::Fox;
            s.pattern = Pattern::Tuxedo;
            s.fur = "E2642B".into();
            s.fur2 = "FFF6EA".into();
            s.eye = "2A1712".into();
            s.pupil = "1A0E0A".into();
            s.pupil_size = 0.9;
            s.eye_size = 0.85;
            s.inner = "3A2019".into();
            s.nose = true;
            s.ears = 1.05;
            s.tail = 1.05;
            s.fluff = 2.6;
            s.word = "YIP!".into();
        });
        add(&|s| {
            s.id = "bunny".into();
            s.name = "Bunny".into();
            s.animal = Animal::Bunny;
            s.fur = "FFF9F3".into();
            s.fur2 = "F3DCD3".into();
            s.eye = "3A2B2B".into();
            s.pupil = "241919".into();
            s.pupil_size = 0.9;
            s.outline = "D9C6BF".into();
            s.inner = "F6B8BE".into();
            s.nose = true;
            s.accent = "F08CA0".into();
            s.word = "SQUEAK!".into();
        });
        add(&|s| {
            s.id = "bear".into();
            s.name = "Bear".into();
            s.animal = Animal::Bear;
            s.fur = "8A5A3A".into();
            s.fur2 = "D9B48C".into();
            s.eye = "20130C".into();
            s.pupil = "160C07".into();
            s.pupil_size = 0.9;
            s.eye_size = 0.8;
            s.inner = "D9B48C".into();
            s.nose = true;
            s.chub = 1.18;
            s.word = "ROAR!".into();
        });
        add(&|s| {
            s.id = "puppy".into();
            s.name = "Puppy".into();
            s.animal = Animal::Dog;
            s.pattern = Pattern::Patches;
            s.fur = "FFF4E2".into();
            s.fur2 = "A86A3D".into();
            s.eye = "2A1B12".into();
            s.pupil = "1B110B".into();
            s.pupil_size = 0.9;
            s.outline = "CDB79C".into();
            s.inner = "A86A3D".into();
            s.nose = true;
            s.accessory = Accessory::Collar;
            s.accessory_color = "3E8EDE".into();
            s.word = "WOOF!".into();
        });
        add(&|s| {
            s.id = "santa".into();
            s.name = "Santa Paws".into();
            s.accessory = Accessory::Santa;
        });
        add(&|s| {
            s.id = "frog".into();
            s.name = "Emoji".into();
            s.animal = Animal::Picture;
            s.word = "RIBBIT!".into();
        });
        v
    })
}
