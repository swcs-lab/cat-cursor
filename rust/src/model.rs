#![allow(dead_code)]
use crate::json::Json;
use crate::lang;
use crate::style::{self, Style};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug)]
pub struct Settings {
    pub selected: String,
    pub language: String,
    pub look: String,
    pub toy: String,
    pub enabled: bool,
    pub hide_pointer: bool,
    pub show_dot: bool,
    pub hide_typing: bool,
    pub naps: bool,
    pub sounds: bool,
    pub size: f64,
    pub opacity: f64,
    pub sound_volume: f64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            selected: "midnight".into(),
            language: "".into(),
            look: "yarn".into(),
            toy: "yarn".into(),
            enabled: true,
            hide_pointer: true,
            show_dot: true,
            hide_typing: true,
            naps: true,
            sounds: true,
            size: 72.0,
            opacity: 1.0,
            sound_volume: 0.5,
        }
    }
}
impl Settings {
    pub fn to_json(&self) -> Json {
        let mut o: Vec<(String, Json)> = vec![];
        o.push(("selected".into(), Json::Str(self.selected.clone())));
        o.push(("language".into(), Json::Str(self.language.clone())));
        o.push(("look".into(), Json::Str(self.look.clone())));
        o.push(("toy".into(), Json::Str(self.toy.clone())));
        o.push(("enabled".into(), Json::Bool(self.enabled)));
        o.push(("hidePointer".into(), Json::Bool(self.hide_pointer)));
        o.push(("showDot".into(), Json::Bool(self.show_dot)));
        o.push(("hideTyping".into(), Json::Bool(self.hide_typing)));
        o.push(("naps".into(), Json::Bool(self.naps)));
        o.push(("sounds".into(), Json::Bool(self.sounds)));
        o.push(("size".into(), Json::Num(self.size)));
        o.push(("opacity".into(), Json::Num(self.opacity)));
        o.push(("soundVolume".into(), Json::Num(self.sound_volume)));
        Json::Obj(o)
    }
    pub fn from_json(v: &Json) -> Settings {
        let mut s = Settings::default();
        if let Some(x) = v.get("selected").and_then(|x| x.as_str()) {
            s.selected = x.into();
        }
        if let Some(x) = v.get("language").and_then(|x| x.as_str()) {
            s.language = x.into();
        }
        if let Some(x) = v.get("look").and_then(|x| x.as_str()) {
            s.look = x.into();
        }
        if let Some(x) = v.get("toy").and_then(|x| x.as_str()) {
            s.toy = x.into();
        }
        if let Some(x) = v.get("enabled").and_then(|x| x.as_bool()) {
            s.enabled = x;
        }
        if let Some(x) = v.get("hidePointer").and_then(|x| x.as_bool()) {
            s.hide_pointer = x;
        }
        if let Some(x) = v.get("showDot").and_then(|x| x.as_bool()) {
            s.show_dot = x;
        }
        if let Some(x) = v.get("hideTyping").and_then(|x| x.as_bool()) {
            s.hide_typing = x;
        }
        if let Some(x) = v.get("naps").and_then(|x| x.as_bool()) {
            s.naps = x;
        }
        if let Some(x) = v.get("sounds").and_then(|x| x.as_bool()) {
            s.sounds = x;
        }
        if let Some(x) = v.get("size").and_then(|x| x.as_f64()) {
            s.size = x;
        }
        if let Some(x) = v.get("opacity").and_then(|x| x.as_f64()) {
            s.opacity = x;
        }
        if let Some(x) = v.get("soundVolume").and_then(|x| x.as_f64()) {
            s.sound_volume = x;
        }
        s.size = s.size.clamp(36.0, 150.0);
        s.opacity = s.opacity.clamp(0.3, 1.0);
        s.sound_volume = s.sound_volume.clamp(0.05, 1.0);
        s
    }
}

pub struct Model {
    pub settings: Settings,
    pub custom: Vec<Style>,
    pub current: Style,
}
static MODEL: OnceLock<Mutex<Model>> = OnceLock::new();
static RED: AtomicBool = AtomicBool::new(true);
pub static STUDIO_OPEN: AtomicBool = AtomicBool::new(false);
pub fn red() -> bool {
    RED.load(Ordering::Relaxed)
}
pub fn set_red(v: bool) {
    RED.store(v, Ordering::Relaxed);
}
pub fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

impl Model {
    fn load(culture: &str) -> Model {
        let settings_path = crate::store::store_dir().join("settings.json");
        let styles_path = crate::store::store_dir().join("styles.json");
        let settings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| crate::json::parse(&s).ok())
            .map(|v| Settings::from_json(&v))
            .unwrap_or_default();
        lang::use_language(&settings.language, culture);
        set_red(settings.look != "parts");
        let mut custom = Vec::new();
        if let Ok(txt) = std::fs::read_to_string(&styles_path) {
            if let Ok(Json::Arr(a)) = crate::json::parse(&txt) {
                for v in a {
                    custom.push(Style::from_json(&v));
                }
            } else {
                let _ = std::fs::copy(
                    &styles_path,
                    crate::store::store_dir()
                        .join(format!("styles-unreadable-{}.json", chrono_stamp())),
                );
            }
        }
        let mut m = Model {
            settings,
            custom,
            current: Style::default(),
        };
        m.current = m.find();
        m
    }
    pub fn find(&self) -> Style {
        self.custom
            .iter()
            .find(|x| x.id == self.settings.selected)
            .or_else(|| {
                style::builtins()
                    .iter()
                    .find(|x| x.id == self.settings.selected)
            })
            .cloned()
            .unwrap_or_else(|| style::builtins()[0].clone())
    }
    pub fn all(&self) -> Vec<Style> {
        style::builtins()
            .iter()
            .cloned()
            .chain(self.custom.iter().cloned())
            .collect()
    }
    pub fn select(&mut self, id: &str) {
        self.settings.selected = id.into();
        self.current = self.find();
        self.save();
    }
    pub fn touch(&mut self) {
        self.current = self.find();
        self.save();
    }
    pub fn edit(&mut self, f: impl FnOnce(&mut Style)) {
        let old = self.current.clone();
        let mut s = old.clone();
        f(&mut s);
        if s.key() == old.key() {
            return;
        }
        if s.is_builtin() {
            s.id = style::new_id();
            if s.name == old.name {
                s.name = lang::l("edit.copyName", &[("name", &old.title())]);
            }
            self.settings.selected = s.id.clone();
            self.custom.push(s.clone());
            self.current = s;
        } else if let Some(i) = self.custom.iter().position(|x| x.id == s.id) {
            self.custom[i] = s.clone();
            self.current = s;
        }
        self.save();
    }
    pub fn add(&mut self, s: Style) {
        let id = s.id.clone();
        self.custom.push(s);
        self.settings.selected = id;
        self.current = self.find();
        self.save();
    }
    pub fn duplicate(&mut self) {
        let mut s = self.current.copy();
        s.id = style::new_id();
        s.name = copy_name(&self.current.title());
        self.add(s);
    }
    pub fn remove(&mut self, s: &Style) {
        self.custom.retain(|x| x.id != s.id);
        if self.settings.selected == s.id {
            self.settings.selected = "midnight".into();
        }
        self.touch();
    }
    pub fn dress(&mut self, look: &str) {
        self.settings.look = look.into();
        set_red(look != "parts");
        self.save();
    }
    pub fn toggle(&mut self, on: bool) {
        if self.settings.enabled == on {
            return;
        }
        self.settings.enabled = on;
        self.save();
    }
    pub fn sound(&self, a: crate::pose::Act) {
        if self.settings.sounds {
            crate::sounds::play(a, self.current.animal, self.settings.sound_volume as f32);
        }
    }
    pub fn speak(&mut self, id: &str, culture: &str) {
        self.settings.language = id.into();
        lang::use_language(id, culture);
        self.save();
    }
    pub fn use_picture(&mut self, path: &str) {
        let nid = style::new_id();
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("png");
        let name = format!("{}.{}", nid, ext);
        let _ = std::fs::copy(path, crate::store::store_dir().join(&name));
        self.edit(|s| {
            s.animal = crate::style::Animal::Picture;
            s.image_file = Some(name.clone());
        });
    }
    pub fn save(&self) {
        let _ = crate::store::write_json("settings.json", &self.settings.to_json());
        let arr = Json::Arr(self.custom.iter().map(|s| s.to_json()).collect());
        let _ = crate::store::write_json("styles.json", &arr);
    }
    pub fn at_login(&self) -> bool {
        let key = crate::win::wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let name = crate::win::wide("Cat Cursor");
        unsafe {
            let mut h: crate::win::Handle = std::ptr::null_mut();
            if crate::win::RegOpenKeyExW(
                crate::win::HKEY_CURRENT_USER,
                key.as_ptr(),
                0,
                0x20019,
                &mut h,
            ) != 0
            {
                return false;
            }
            let mut typ = 0u32;
            let mut size = 0u32;
            let r = crate::win::RegQueryValueExW(
                h,
                name.as_ptr(),
                std::ptr::null_mut(),
                &mut typ,
                std::ptr::null_mut(),
                &mut size,
            );
            let mut ok = false;
            if r == 0 && (typ == 1 || typ == 2) && size > 2 {
                let mut buf = vec![0u8; size as usize];
                let mut s2 = size;
                if crate::win::RegQueryValueExW(
                    h,
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    &mut typ,
                    buf.as_mut_ptr(),
                    &mut s2,
                ) == 0
                {
                    let w: Vec<u16> = buf
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect();
                    let exe = exe_path();
                    let val = String::from_utf16_lossy(&w[..w.len().saturating_sub(1)]);
                    ok = val.to_lowercase().contains(&exe.to_lowercase());
                }
            }
            crate::win::RegCloseKey(h);
            ok
        }
    }
    pub fn set_at_login(&self, on: bool) -> Result<(), String> {
        let key = crate::win::wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let name = crate::win::wide("Cat Cursor");
        unsafe {
            let mut h: crate::win::Handle = std::ptr::null_mut();
            let r = crate::win::RegOpenKeyExW(
                crate::win::HKEY_CURRENT_USER,
                key.as_ptr(),
                0,
                0x20006,
                &mut h,
            );
            if r != 0 {
                return Err(format!("registry error {}", r));
            }
            let res = if on {
                let val = crate::win::wide(&format!("\"{}\" --background", exe_path()));
                let bytes: Vec<u8> = val.iter().flat_map(|c| c.to_le_bytes()).collect();
                let r = crate::win::RegSetValueExW(
                    h,
                    name.as_ptr(),
                    0,
                    1,
                    bytes.as_ptr(),
                    bytes.len() as u32,
                );
                if r == 0 {
                    Ok(())
                } else {
                    Err(format!("registry error {}", r))
                }
            } else {
                let r = crate::win::RegDeleteValueW(h, name.as_ptr());
                if r == 0 || r == 2 {
                    Ok(())
                } else {
                    Err(format!("registry error {}", r))
                }
            };
            crate::win::RegCloseKey(h);
            res
        }
    }
}
fn copy_name(n: &str) -> String {
    let t = lang::l("edit.copyName", &[]);
    let parts: Vec<&str> = t.split("{name}").collect();
    let a = parts[0];
    let b = parts[parts.len() - 1];
    if a.to_string() + b != "" && n.starts_with(a) && n.ends_with(b) && n.len() > a.len() + b.len()
    {
        n.into()
    } else {
        lang::l("edit.copyName", &[("name", n)])
    }
}
fn chrono_stamp() -> String {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{}", t)
}

pub fn init(culture: &str) {
    lang::init();
    MODEL.get_or_init(|| Mutex::new(Model::load(culture)));
}
pub fn get<T>(f: impl FnOnce(&Model) -> T) -> T {
    let m = MODEL.get().expect("model init");
    f(&m.lock().unwrap())
}
pub fn change<T>(f: impl FnOnce(&mut Model) -> T) -> T {
    let m = MODEL.get().expect("model init");
    f(&mut m.lock().unwrap())
}
