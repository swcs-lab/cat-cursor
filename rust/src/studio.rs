#![allow(dead_code, non_snake_case)]
use crate::gfx;
use crate::lang;
use crate::maths::*;
use crate::model;
use crate::overlay::Overlay;
use crate::pose::{Act, Animator, ACTS};
use crate::renderer;
use crate::renderer::Surface;
use crate::still;
use crate::style::{self, Accessory, Animal, Pattern, Plaything, Style};
use crate::win::*;
use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const ID_BASE_FORM: i32 = 4000;
const CB_STYLE: u32 = 6000;
const SL_STYLE: u32 = 7000;
const CB_ENUM: u32 = 8000;
const ED_TEXT: u32 = 9000;
const CK_BOOL: u32 = 9500;
const BTN_SURPRISE: u32 = 1100;
const BTN_COPY: u32 = 1101;
const BTN_DELETE: u32 = 1102;
const BTN_POWER: u32 = 1200;
const BTN_AUDIO: u32 = 1201;
const BTN_LANG: u32 = 1202;
const BTN_YARN: u32 = 1203;
const BTN_PARTS: u32 = 1204;
const BTN_BONE: u32 = 1205;
const LB_STYLES: u32 = 1300;
const BTN_ACT: u32 = 1400;
const TAB_BASE: u32 = 1500;
const BTN_PICTURE: u32 = 1600;

const PRE_X: i32 = 20;
const PRE_Y: i32 = 48;
const PRE_W: i32 = 436;
const PRE_H: i32 = 326;
const PANEL_X: i32 = 480;
const PANEL_W: i32 = 470;

#[repr(C)]
struct InitCommonControlsEx {
    size: u32,
    icc: u32,
}
#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(p: *const InitCommonControlsEx) -> i32;
}

// GDI+ / Win32 colour helpers
fn colorref(hex: &str) -> u32 {
    let (r, g, b) = style::rgb(hex);
    ((b as u32) << 16) | ((g as u32) << 8) | r as u32
}
fn style_hex_to_ref(hex: &str) -> u32 {
    colorref(hex)
}

#[derive(Clone, Copy, Debug)]
enum StyleField {
    Fur,
    Fur2,
    Inner,
    Eye,
    Pupil,
    Accent,
    AccessoryColor,
    Outline,
}
impl StyleField {
    fn from_code(c: u32) -> Option<StyleField> {
        Some(match c {
            0 => StyleField::Fur,
            1 => StyleField::Fur2,
            2 => StyleField::Inner,
            3 => StyleField::Eye,
            4 => StyleField::Pupil,
            5 => StyleField::Accent,
            6 => StyleField::AccessoryColor,
            7 => StyleField::Outline,
            _ => return None,
        })
    }
    fn get(&self, s: &Style) -> String {
        match self {
            StyleField::Fur => s.fur.clone(),
            StyleField::Fur2 => s.fur2.clone(),
            StyleField::Inner => s.inner.clone(),
            StyleField::Eye => s.eye.clone(),
            StyleField::Pupil => s.pupil.clone(),
            StyleField::Accent => s.accent.clone(),
            StyleField::AccessoryColor => s.accessory_color.clone(),
            StyleField::Outline => s.outline.clone(),
        }
    }
    fn set(&self, s: &mut Style, v: String) {
        match self {
            StyleField::Fur => s.fur = v,
            StyleField::Fur2 => s.fur2 = v,
            StyleField::Inner => s.inner = v,
            StyleField::Eye => s.eye = v,
            StyleField::Pupil => s.pupil = v,
            StyleField::Accent => s.accent = v,
            StyleField::AccessoryColor => s.accessory_color = v,
            StyleField::Outline => s.outline = v,
        }
    }
    fn id(&self) -> u32 {
        match self {
            StyleField::Fur => 0,
            StyleField::Fur2 => 1,
            StyleField::Inner => 2,
            StyleField::Eye => 3,
            StyleField::Pupil => 4,
            StyleField::Accent => 5,
            StyleField::AccessoryColor => 6,
            StyleField::Outline => 7,
        }
    }
    fn label(&self) -> String {
        match self {
            StyleField::Fur => lang::l("edit.mainColour", &[]),
            StyleField::Fur2 => lang::l("edit.secondColour", &[]),
            StyleField::Inner => lang::l("edit.insideEars", &[]),
            StyleField::Eye => lang::l("edit.eyes", &[]),
            StyleField::Pupil => lang::l("edit.pupils", &[]),
            StyleField::Accent => lang::l("edit.hearts", &[]),
            StyleField::AccessoryColor => lang::l("edit.itsColour", &[]),
            StyleField::Outline => lang::l("edit.edgeColour", &[]),
        }
    }
}

const PALETTE: [&str; 9] = [
    "050505", "FFFFFF", "8A5A3C", "F08A2C", "F3CB57", "D8382E", "F2A0B5", "8E4FD0", "3E86D0",
];

#[derive(Clone, Copy, Debug)]
enum SettingField {
    Size,
    Opacity,
    Volume,
}
#[derive(Clone, Copy, Debug)]
enum SliderField {
    EyeSize,
    PupilSize,
    Chub,
    Head,
    Ears,
    Tail,
    Fluff,
    OutlineWidth,
    Size,
    Opacity,
    Volume,
}
impl SliderField {
    fn code(self) -> u32 {
        match self {
            SliderField::EyeSize => 0,
            SliderField::PupilSize => 1,
            SliderField::Chub => 2,
            SliderField::Head => 3,
            SliderField::Ears => 4,
            SliderField::Tail => 5,
            SliderField::Fluff => 6,
            SliderField::OutlineWidth => 7,
            SliderField::Size => 8,
            SliderField::Opacity => 9,
            SliderField::Volume => 10,
        }
    }
    fn range(self) -> (f64, f64) {
        match self {
            SliderField::EyeSize => (0.6, 1.4),
            SliderField::PupilSize => (0.3, 0.95),
            SliderField::Chub => (0.8, 1.35),
            SliderField::Head => (0.8, 1.25),
            SliderField::Ears => (0.5, 1.5),
            SliderField::Tail => (0.4, 1.3),
            SliderField::Fluff => (0.8, 3.0),
            SliderField::OutlineWidth => (0.0, 2.0),
            SliderField::Size => (36.0, 150.0),
            SliderField::Opacity => (0.3, 1.0),
            SliderField::Volume => (0.05, 1.0),
        }
    }
    fn label(self) -> String {
        match self {
            SliderField::EyeSize => lang::l("edit.eyeSize", &[]),
            SliderField::PupilSize => lang::l("edit.pupilSize", &[]),
            SliderField::Chub => lang::l("edit.body", &[]),
            SliderField::Head => lang::l("edit.head", &[]),
            SliderField::Ears => lang::l("edit.ears", &[]),
            SliderField::Tail => lang::l("edit.tail", &[]),
            SliderField::Fluff => lang::l("edit.fluff", &[]),
            SliderField::OutlineWidth => lang::l("edit.edgeWidth", &[]),
            SliderField::Size => lang::l("cursor.size", &[]),
            SliderField::Opacity => lang::l("cursor.opacity", &[]),
            SliderField::Volume => lang::l("cursor.volume", &[]),
        }
    }
    fn value(self, s: &Style, set: &model::Settings) -> f64 {
        match self {
            SliderField::EyeSize => s.eye_size as f64,
            SliderField::PupilSize => s.pupil_size as f64,
            SliderField::Chub => s.chub as f64,
            SliderField::Head => s.head as f64,
            SliderField::Ears => s.ears as f64,
            SliderField::Tail => s.tail as f64,
            SliderField::Fluff => s.fluff as f64,
            SliderField::OutlineWidth => s.outline_width as f64,
            SliderField::Size => set.size,
            SliderField::Opacity => set.opacity,
            SliderField::Volume => set.sound_volume,
        }
    }
}
#[derive(Clone, Copy)]
struct SliderInfo {
    hwnd: Hwnd,
    field: SliderField,
}

struct StudioState {
    overlay: Arc<Mutex<Overlay>>,
    quit: Arc<AtomicBool>,
    hwnd: Hwnd,
    anim: Animator,
    act: Act,
    bones: bool,
    tab: usize,
    canvas: Option<Surface>,
    last: Instant,
    all: Vec<Hwnd>,
    form: Vec<Hwnd>,
    sliders: Vec<SliderInfo>,
    gallery: Hwnd,
    gallery_list: Vec<Style>,
    gallery_sel: i32,
    shown_key: String,
    shown_selected: String,
    shown_lang: String,
    syncing: bool,
    closed: bool,
    treasure: Option<Hwnd>,
    popup_lang: Option<Hwnd>,
    labels: std::collections::HashMap<u32, String>,
    page_brush: Hbmp,
    page_ref: u32,
}

unsafe fn send_text(h: Hwnd, s: &str) {
    let w = wide(s);
    SendMessageW(h, 0x000C, 0, w.as_ptr() as isize);
}
unsafe fn get_text(h: Hwnd) -> String {
    let mut buf = vec![0u16; 512];
    let n = SendMessageW(h, 0x000D, buf.len() as usize, buf.as_mut_ptr() as isize) as usize;
    if n == 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..n.min(511)])
    }
}

fn child(
    class: &str,
    ex_extra: u32,
    style: u32,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: Hwnd,
    id: u32,
) -> Hwnd {
    let cls = wide(class);
    let t = wide(text);
    let st = 0x4000_0000 | 0x1000_0000 | style;
    let ex = 0x0000_0004 | ex_extra;
    unsafe {
        CreateWindowExW(
            ex,
            cls.as_ptr(),
            t.as_ptr(),
            st,
            x,
            y,
            w,
            h,
            parent,
            id as usize as Hmenu,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null_mut(),
        )
    }
}

fn add_font_control(_h: Hwnd) {}

impl StudioState {
    fn new(overlay: Arc<Mutex<Overlay>>, quit: Arc<AtomicBool>, hwnd: Hwnd) -> StudioState {
        StudioState {
            overlay,
            quit,
            hwnd,
            anim: Animator::default(),
            act: Act::Idle,
            bones: false,
            tab: 0,
            canvas: None,
            last: Instant::now(),
            all: Vec::new(),
            form: Vec::new(),
            sliders: Vec::new(),
            gallery: std::ptr::null_mut(),
            gallery_list: Vec::new(),
            gallery_sel: -1,
            shown_key: String::new(),
            shown_selected: String::new(),
            shown_lang: String::new(),
            syncing: false,
            closed: false,
            treasure: None,
            popup_lang: None,
            labels: std::collections::HashMap::new(),
            page_brush: std::ptr::null_mut(),
            page_ref: 0,
        }
    }
    fn track(&mut self, h: Hwnd) -> Hwnd {
        self.all.push(h);
        h
    }
    fn form_ctl(&mut self, h: Hwnd) -> Hwnd {
        self.all.push(h);
        self.form.push(h);
        h
    }
    fn clear_form(&mut self) {
        for h in self.form.drain(..) {
            unsafe {
                DestroyWindow(h);
            }
            self.all.retain(|x| *x != h);
        }
        self.sliders.clear();
    }
    fn clear_all(&mut self) {
        self.clear_form();
        for h in self.all.drain(..) {
            unsafe {
                DestroyWindow(h);
            }
        }
        self.all.clear();
        self.gallery = std::ptr::null_mut();
    }
}
fn push_label(st: &mut StudioState, text: &str, x: i32, y: i32, w: i32, h: i32) -> Hwnd {
    let hw = child("STATIC", 0, 0, text, x, y, w, h, st.hwnd, 0);
    st.form_ctl(hw)
}
fn make_button(st: &mut StudioState, text: &str, x: i32, y: i32, w: i32, h: i32, id: u32) -> Hwnd {
    let hw = child("BUTTON", 0, 0, text, x, y, w, h, st.hwnd, id);
    st.form_ctl(hw)
}
fn fixed_button(st: &mut StudioState, text: &str, x: i32, y: i32, w: i32, h: i32, id: u32) -> Hwnd {
    let hw = child("BUTTON", 0, 0, text, x, y, w, h, st.hwnd, id);
    st.track(hw)
}
fn top_button(st: &mut StudioState, text: &str, x: i32, y: i32, w: i32, h: i32, id: u32) -> Hwnd {
    let hw = child("BUTTON", 0, 0, text, x, y, w, h, st.hwnd, id);
    st.track(hw)
}
fn update_top_buttons(st: &mut StudioState) {
    let (enabled, sounds, look, lang) = model::get(|m| {
        (
            m.settings.enabled,
            m.settings.sounds,
            m.settings.look.clone(),
            lang::now_name(),
        )
    });
    let set = |st: &mut StudioState, id: u32, s: String| {
        if st.labels.get(&id).map(|x| x != &s).unwrap_or(true) {
            st.labels.insert(id, s.clone());
            if let Some(h) = st
                .all
                .iter()
                .copied()
                .find(|h| unsafe { GetDlgCtrlIDSafe(*h) } == id as i32)
            {
                unsafe {
                    send_text(h, &s);
                }
            }
        }
    };
    set(
        st,
        BTN_POWER,
        format!(
            "{}: {}",
            lang::l("stage.power", &[]).replace("stage.power", "Power"),
            if enabled {
                lang::l("state.on", &[])
            } else {
                lang::l("state.off", &[])
            }
        ),
    );
    set(
        st,
        BTN_AUDIO,
        format!("Audio: {}", if sounds { "On" } else { "Off" }),
    );
    set(
        st,
        BTN_LANG,
        format!("{}: {}", lang::l("language.title", &[]), lang),
    );
}
trait GetDlgCtrlID {
    fn get_dlg_id(&self) -> i32;
}
unsafe fn GetDlgCtrlIDSafe(h: Hwnd) -> i32 {
    GetDlgCtrlID(h)
}
#[link(name = "user32")]
extern "system" {
    fn GetDlgCtrlID(h: Hwnd) -> i32;
}
fn sync_shown(st: &mut StudioState) {
    st.shown_key = model::get(|m| m.current.key());
    st.shown_selected = model::get(|m| m.settings.selected.clone());
    st.shown_lang = lang::now_id();
}
fn apply_style(st: &mut StudioState, f: impl FnOnce(&mut Style)) {
    model::change(|m| m.edit(f));
    sync_shown(st);
    refresh_gallery(st);
}

fn make_edit(st: &mut StudioState, text: &str, x: i32, y: i32, w: i32, id: u32, max: i32) -> Hwnd {
    let hw = child("EDIT", 0x200, 0x80, text, x, y, w, 24, st.hwnd, id);
    unsafe {
        SendMessageW(hw, 0x00C5, max as usize, 0);
    }
    st.form_ctl(hw)
}
fn make_combo(
    st: &mut StudioState,
    items: &[String],
    sel: usize,
    x: i32,
    y: i32,
    w: i32,
    id: u32,
) -> Hwnd {
    let hw = child(
        "COMBOBOX",
        0,
        0x3 | 0x0200_0000,
        "",
        x,
        y,
        w,
        200,
        st.hwnd,
        id,
    );
    for it in items {
        let ww = wide(it);
        unsafe {
            SendMessageW(hw, 0x143, 0, ww.as_ptr() as isize);
        }
    }
    unsafe {
        SendMessageW(hw, 0x14E, sel, 0);
    }
    st.form_ctl(hw)
}
fn make_check(st: &mut StudioState, text: &str, on: bool, x: i32, y: i32, w: i32, id: u32) -> Hwnd {
    let hw = child("BUTTON", 0, 0x3, text, x, y, w, 22, st.hwnd, id);
    unsafe {
        SendMessageW(hw, 0x00F1, if on { 1 } else { 0 }, 0);
    }
    st.form_ctl(hw)
}
fn make_slider(
    st: &mut StudioState,
    field: SliderField,
    value: f64,
    x: i32,
    y: i32,
    w: i32,
    id: u32,
) -> Hwnd {
    let (lo, hi) = field.range();
    let pos = (((value - lo) / (hi - lo)) * 1000.0)
        .round()
        .clamp(0.0, 1000.0) as i32;
    let hw = child("msctls_trackbar32", 0, 0x10, "", x, y, w, 28, st.hwnd, id);
    unsafe {
        SendMessageW(hw, 0x0401, 1, ((0i32 & 0xffff) | (1000 << 16)) as isize);
        SendMessageW(hw, 0x0405, 1, pos as isize);
    }
    st.sliders.push(SliderInfo { hwnd: hw, field });
    st.form_ctl(hw)
}
fn make_color(st: &mut StudioState, field: StyleField, current: &str, x: i32, y: i32, w: i32) {
    let label = field.label();
    push_label(st, &label, x, y, w, 18);
    let mut items: Vec<String> = PALETTE.iter().map(|s| s.to_string()).collect();
    items.push("Any other colour...".into());
    let sel = PALETTE
        .iter()
        .position(|p| p.eq_ignore_ascii_case(current))
        .unwrap_or(9);
    make_combo(
        st,
        &items,
        sel,
        x,
        y + 20,
        w.min(200),
        CB_STYLE + field.id(),
    );
}

fn build_ui(st: &mut StudioState) {
    st.syncing = true;
    st.clear_all();
    let hwnd = st.hwnd;
    let title = child("STATIC", 0, 0, "Cat Cursor", 20, 12, 160, 24, hwnd, 0);
    st.track(title);
    top_button(st, "Power: On", 826, 10, 150, 28, BTN_POWER);
    top_button(st, "Audio: On", 696, 10, 124, 28, BTN_AUDIO);
    top_button(st, "Language: English", 548, 10, 142, 28, BTN_LANG);
    top_button(st, &lang::l("look.yarn", &[]), 398, 10, 58, 28, BTN_YARN);
    top_button(st, &lang::l("look.parts", &[]), 462, 10, 80, 28, BTN_PARTS);
    // acts
    for (i, a) in ACTS.iter().enumerate() {
        let x = 20 + (i % 5) as i32 * 86;
        let y = 380 + (i / 5) as i32 * 28;
        fixed_button(st, &a.label(), x, y, 82, 25, BTN_ACT + i as u32);
    }
    fixed_button(st, &lang::l("stage.bones", &[]), 20, 496, 110, 24, BTN_BONE);
    // gallery
    push_label(st, &lang::l("gallery.title", &[]), PANEL_X, 44, 120, 20);
    fixed_button(
        st,
        &lang::l("gallery.surprise", &[]),
        PANEL_X + 150,
        40,
        110,
        26,
        BTN_SURPRISE,
    );
    fixed_button(
        st,
        &lang::l("gallery.copy", &[]),
        PANEL_X + 262,
        40,
        120,
        26,
        BTN_COPY,
    );
    fixed_button(
        st,
        &lang::l("gallery.delete", &[]),
        PANEL_X + 384,
        40,
        86,
        26,
        BTN_DELETE,
    );
    let lb = child(
        "LISTBOX",
        0,
        0x0001 | 0x0100 | 0x0020_0000,
        "",
        PANEL_X,
        70,
        PANEL_W,
        82,
        hwnd,
        LB_STYLES,
    );
    st.gallery = lb;
    st.track(lb);
    // tabs
    let names = [
        "edit.coat",
        "edit.face",
        "edit.shape",
        "edit.extras",
        "edit.sticker",
        "tab.cursor",
    ];
    for i in 0..6 {
        fixed_button(
            st,
            &lang::l(names[i], &[]),
            PANEL_X + i as i32 * 78,
            158,
            76,
            26,
            TAB_BASE + i as u32,
        );
    }
    st.syncing = false;
    refresh_gallery(st);
    fill_form(st);
    update_top_buttons(st);
    st.shown_key = model::get(|m| m.current.key());
    st.shown_selected = model::get(|m| m.settings.selected.clone());
    st.shown_lang = lang::now_id();
    let _ = hwnd;
}
fn refresh_gallery(st: &mut StudioState) {
    let (styles, selected) = model::get(|m| (m.all(), m.settings.selected.clone()));
    let changed = st.gallery_list.len() != styles.len()
        || st
            .gallery_list
            .iter()
            .zip(styles.iter())
            .any(|(a, b)| a.id != b.id || a.title() != b.title());
    st.gallery_list = styles.clone();
    if changed {
        st.syncing = true;
        unsafe {
            SendMessageW(st.gallery, 0x14B, 0, 0);
        }
        for s in &styles {
            let w = wide(&s.title());
            unsafe {
                SendMessageW(st.gallery, 0x180, 0, w.as_ptr() as isize);
            }
        }
        st.syncing = false;
    }
    let sel = styles
        .iter()
        .position(|s| s.id == selected)
        .map(|i| i as i32)
        .unwrap_or(0);
    if st.gallery_sel != sel {
        st.gallery_sel = sel;
        st.syncing = true;
        unsafe {
            SendMessageW(st.gallery, 0x186, sel as usize, 0);
        }
        st.syncing = false;
    }
}
fn fill_form(st: &mut StudioState) {
    st.clear_form();
    st.syncing = true;
    let (s, set) = model::get(|m| (m.current.clone(), m.settings.clone()));
    let (x, w) = (PANEL_X, PANEL_W);
    let mut y = 194;
    let mut label = |st: &mut StudioState, key: String, y: &mut i32| {
        push_label(st, &key, x, *y, w, 18);
        *y += 20;
    };
    let mut slider =
        |st: &mut StudioState, key: String, field: SliderField, value: f64, y: &mut i32| {
            push_label(st, &key, x, *y, w, 18);
            *y += 20;
            make_slider(st, field, value, x, *y, w, SL_STYLE + field.code());
            *y += 34;
        };
    match st.tab {
        0 => {
            label(st, lang::l("edit.name", &[]), &mut y);
            make_edit(st, &s.name, x, y, w, ED_TEXT + 1, 40);
            y += 34;
            if s.is_builtin() {
                push_label(st, &lang::l("edit.copyNote", &[]), x, y, w, 18);
                y += 24;
            }
            label(st, lang::l("edit.character", &[]), &mut y);
            let animals = ["cat", "fox", "bunny", "bear", "dog", "picture"]
                .iter()
                .map(|n| lang::l(&format!("animal.{}", n), &[]))
                .collect::<Vec<_>>();
            make_combo(st, &animals, s.animal as usize, x, y, 220, CB_ENUM + 1);
            y += 38;
            if s.animal == Animal::Picture {
                label(st, lang::l("edit.emoji", &[]), &mut y);
                make_edit(st, &s.emoji, x, y, 180, ED_TEXT + 2, 8);
                y += 34;
                make_button(
                    st,
                    &lang::l("edit.ownPicture", &[]),
                    x,
                    y,
                    180,
                    26,
                    BTN_PICTURE,
                );
                y += 34;
                push_label(st, &lang::l("edit.emojiNote", &[]), x, y, w, 34);
                y += 38;
            } else {
                label(st, lang::l("edit.pattern", &[]), &mut y);
                let pats = Pattern::names()
                    .iter()
                    .map(|n| lang::l(&format!("pattern.{}", n), &[]))
                    .collect::<Vec<_>>();
                make_combo(st, &pats, s.pattern as usize, x, y, 220, CB_ENUM + 2);
                y += 38;
                make_color(st, StyleField::Fur, &s.fur, x, y, w);
                y += 66;
                make_color(st, StyleField::Fur2, &s.fur2, x, y, w);
                y += 66;
                make_color(st, StyleField::Inner, &s.inner, x, y, w);
                y += 66;
            }
        }
        1 => {
            slider(
                st,
                lang::l("edit.eyeSize", &[]),
                SliderField::EyeSize,
                s.eye_size as f64,
                &mut y,
            );
            slider(
                st,
                lang::l("edit.pupilSize", &[]),
                SliderField::PupilSize,
                s.pupil_size as f64,
                &mut y,
            );
            make_color(st, StyleField::Eye, &s.eye, x, y, w);
            y += 66;
            make_color(st, StyleField::Pupil, &s.pupil, x, y, w);
            y += 66;
            if matches!(s.animal, Animal::Cat | Animal::Bunny | Animal::Bear) {
                make_check(
                    st,
                    &lang::l("edit.nose", &[]),
                    s.nose,
                    x,
                    y,
                    200,
                    CK_BOOL + 1,
                );
                y += 30;
            }
        }
        2 => {
            slider(
                st,
                lang::l("edit.body", &[]),
                SliderField::Chub,
                s.chub as f64,
                &mut y,
            );
            slider(
                st,
                lang::l("edit.head", &[]),
                SliderField::Head,
                s.head as f64,
                &mut y,
            );
            slider(
                st,
                lang::l("edit.ears", &[]),
                SliderField::Ears,
                s.ears as f64,
                &mut y,
            );
            slider(
                st,
                lang::l("edit.tail", &[]),
                SliderField::Tail,
                s.tail as f64,
                &mut y,
            );
            if !matches!(s.animal, Animal::Bunny | Animal::Bear) {
                slider(
                    st,
                    lang::l("edit.fluff", &[]),
                    SliderField::Fluff,
                    s.fluff as f64,
                    &mut y,
                );
            }
        }
        3 => {
            label(st, lang::l("edit.wearing", &[]), &mut y);
            let accs = Accessory::names()
                .iter()
                .map(|n| lang::l(&format!("wear.{}", n), &[]))
                .collect::<Vec<_>>();
            make_combo(st, &accs, s.accessory as usize, x, y, 220, CB_ENUM + 3);
            y += 40;
            if s.accessory != Accessory::None {
                make_color(st, StyleField::AccessoryColor, &s.accessory_color, x, y, w);
            }
        }
        4 => {
            slider(
                st,
                lang::l("edit.edgeWidth", &[]),
                SliderField::OutlineWidth,
                s.outline_width as f64,
                &mut y,
            );
            make_color(st, StyleField::Outline, &s.outline, x, y, w);
            y += 66;
            label(st, lang::l("edit.says", &[]), &mut y);
            make_edit(st, &s.word, x, y, w, ED_TEXT + 3, 10);
            y += 34;
            make_color(st, StyleField::Accent, &s.accent, x, y, w);
        }
        _ => {
            slider(
                st,
                lang::l("cursor.size", &[]),
                SliderField::Size,
                set.size,
                &mut y,
            );
            slider(
                st,
                lang::l("cursor.opacity", &[]),
                SliderField::Opacity,
                set.opacity,
                &mut y,
            );
            label(st, lang::l("cursor.volume", &[]), &mut y);
            make_slider(
                st,
                SliderField::Volume,
                set.sound_volume,
                x,
                y,
                w,
                SL_STYLE + SliderField::Volume.code(),
            );
            y += 34;
            make_check(
                st,
                &lang::l("cursor.hideArrow", &[]),
                set.hide_pointer,
                x,
                y,
                w,
                CK_BOOL + 2,
            );
            y += 26;
            make_check(
                st,
                &lang::l("cursor.dot", &[]),
                set.show_dot,
                x,
                y,
                w,
                CK_BOOL + 3,
            );
            y += 26;
            make_check(
                st,
                &lang::l("cursor.typing", &[]),
                set.hide_typing,
                x,
                y,
                w,
                CK_BOOL + 4,
            );
            y += 26;
            make_check(
                st,
                &lang::l("cursor.naps", &[]),
                set.naps,
                x,
                y,
                w,
                CK_BOOL + 5,
            );
            y += 26;
            make_check(
                st,
                &format!("Audio: {}", if set.sounds { "On" } else { "Off" }),
                set.sounds,
                x,
                y,
                w,
                CK_BOOL + 6,
            );
            y += 26;
            make_check(
                st,
                &lang::l("cursor.login", &[]),
                model::get(|m| m.at_login()),
                x,
                y,
                w,
                CK_BOOL + 7,
            );
            y += 32;
            label(st, lang::l("toy.title", &[]), &mut y);
            let toys = Plaything::names()
                .iter()
                .map(|n| lang::l(&format!("toy.{}", n), &[]))
                .collect::<Vec<_>>();
            let ts = Plaything::from_saved(&set.toy) as usize;
            make_combo(st, &toys, ts, x, y, 260, CB_ENUM + 4);
            y += 36;
            push_label(st, &lang::l("toy.note", &[]), x, y, w, 34);
            y += 38;
            push_label(st, &lang::l("cursor.reactsTitle", &[]), x, y, w, 18);
            y += 22;
            let reacts = [
                "click", "drag", "scroll", "volume", "gentle", "hard", "opening", "alone",
            ]
            .iter()
            .map(|k| lang::l(&format!("reacts.{}", k), &[]))
            .collect::<Vec<_>>()
            .join("\n");
            push_label(st, &reacts, x, y, w, 110);
            y += 116;
            push_label(
                st,
                &lang::l("cursor.shortcut", &[("keys", "Ctrl + Alt + Shift + C")]),
                x,
                y,
                w,
                40,
            );
        }
    }
    st.syncing = false;
}

fn choose_color(hwnd: Hwnd, current: &str) -> Option<String> {
    #[repr(C)]
    struct ChooseColor {
        size: u32,
        owner: Hwnd,
        instance: Hinst,
        result: u32,
        custom: *mut u32,
        flags: u32,
        cust_data: isize,
        hook: *mut c_void,
        template: *const u16,
    }
    let (r, g, b) = style::rgb(current);
    let mut custom = [0u32; 16];
    let mut cc = ChooseColor {
        size: std::mem::size_of::<ChooseColor>() as u32,
        owner: hwnd,
        instance: std::ptr::null_mut(),
        result: ((b as u32) << 16) | ((g as u32) << 8) | r as u32,
        custom: custom.as_mut_ptr(),
        flags: 0x1 | 0x2 | 0x4,
        cust_data: 0,
        hook: std::ptr::null_mut(),
        template: std::ptr::null(),
    };
    let ok = unsafe { ChooseColorW(&mut cc as *mut _ as *mut c_void) };
    if ok != 0 {
        let c = cc.result;
        Some(style::hex(
            (c & 255) as i32,
            ((c >> 8) & 255) as i32,
            ((c >> 16) & 255) as i32,
        ))
    } else {
        None
    }
}

fn apply_slider(st: &mut StudioState, hwnd: Hwnd) {
    let Some(info) = st.sliders.iter().find(|x| x.hwnd == hwnd).copied() else {
        return;
    };
    let pos = unsafe { SendMessageW(hwnd, 0x0400, 0, 0) } as f64 / 1000.0;
    let (lo, hi) = info.field.range();
    let v = lo + (hi - lo) * pos;
    match info.field {
        SliderField::Size | SliderField::Opacity | SliderField::Volume => {
            model::change(|m| {
                match info.field {
                    SliderField::Size => m.settings.size = v,
                    SliderField::Opacity => m.settings.opacity = v,
                    SliderField::Volume => {
                        m.settings.sound_volume = v;
                    }
                    _ => {}
                }
                m.save();
            });
            if matches!(info.field, SliderField::Volume) {
                model::change(|m| m.sound(Act::Meow));
            }
        }
        _ => model::change(|m| {
            m.edit(|s| match info.field {
                SliderField::EyeSize => s.eye_size = v as f32,
                SliderField::PupilSize => s.pupil_size = v as f32,
                SliderField::Chub => s.chub = v as f32,
                SliderField::Head => s.head = v as f32,
                SliderField::Ears => s.ears = v as f32,
                SliderField::Tail => s.tail = v as f32,
                SliderField::Fluff => s.fluff = v as f32,
                SliderField::OutlineWidth => s.outline_width = v as f32,
                _ => {}
            })
        }),
    }
    st.shown_key = model::get(|m| m.current.key());
    st.shown_selected = model::get(|m| m.settings.selected.clone());
}

fn on_command(st: &mut StudioState, id: u32, code: u32, lparam: Hwnd) {
    if st.syncing {
        return;
    }
    match id {
        BTN_POWER => {
            let on = !model::get(|m| m.settings.enabled);
            model::change(|m| m.toggle(on));
            let ov = st.overlay.clone();
            let mut o = ov.lock().unwrap();
            if on {
                o.start();
            } else {
                o.stop();
            }
            update_top_buttons(st);
        }
        BTN_AUDIO => {
            model::change(|m| {
                m.settings.sounds = !m.settings.sounds;
                m.save();
                if m.settings.sounds {
                    m.sound(Act::Meow);
                }
            });
            update_top_buttons(st);
            if st.tab == 5 {
                fill_form(st);
            }
        }
        BTN_LANG => {
            open_language_picker(st);
        }
        BTN_YARN => {
            model::change(|m| m.dress("yarn"));
            build_ui(st);
        }
        BTN_PARTS => {
            model::change(|m| m.dress("parts"));
            build_ui(st);
        }
        BTN_BONE => {
            st.bones = !st.bones;
        }
        BTN_SURPRISE => {
            model::change(|m| m.add(Style::surprise()));
            sync_shown(st);
            refresh_gallery(st);
            fill_form(st);
        }
        BTN_COPY => {
            model::change(|m| m.duplicate());
            sync_shown(st);
            refresh_gallery(st);
            fill_form(st);
        }
        BTN_DELETE => {
            let s = model::get(|m| m.current.clone());
            if !s.is_builtin() {
                model::change(|m| m.remove(&s));
                sync_shown(st);
                refresh_gallery(st);
                fill_form(st);
            }
        }
        BTN_PICTURE => {
            let mut file = vec![0u16; 260];
            let mut title = wide("Pick a picture");
            #[repr(C)]
            struct OpenFileName {
                size: u32,
                owner: Hwnd,
                instance: Hinst,
                filter: *const u16,
                custom: *mut u16,
                max_custom: u32,
                filter_index: u32,
                file: *mut u16,
                max_file: u32,
                file_title: *mut u16,
                max_title: u32,
                initial_dir: *const u16,
                title: *const u16,
                flags: u32,
                file_offset: u16,
                file_ext: u16,
                def_ext: *const u16,
                cust_data: isize,
                hook: *mut c_void,
                template: *const u16,
                reserved: *mut c_void,
                reserved2: u32,
                flags_ex: u32,
            }
            let filter = wide("Pictures\0*.png;*.jpg;*.jpeg;*.gif;*.bmp;*.tif;*.tiff\0All\0*.*\0");
            let mut ofn: OpenFileName = unsafe { std::mem::zeroed() };
            ofn.size = std::mem::size_of::<OpenFileName>() as u32;
            ofn.owner = st.hwnd;
            ofn.filter = filter.as_ptr();
            ofn.file = file.as_mut_ptr();
            ofn.max_file = file.len() as u32;
            ofn.title = title.as_ptr();
            ofn.flags = 0x800 | 0x1000 | 0x8000;
            if unsafe { GetOpenFileNameW(&mut ofn as *mut _ as *mut c_void) } != 0 {
                let len = file.iter().position(|c| *c == 0).unwrap_or(0);
                let path = String::from_utf16_lossy(&file[..len]);
                model::change(|m| m.use_picture(&path));
                refresh_gallery(st);
                fill_form(st);
            }
        }
        LB_STYLES => {
            if code == 1 {
                let sel = unsafe { SendMessageW(st.gallery, 0x188, 0, 0) } as usize;
                let styles = model::get(|m| m.all());
                if let Some(s) = styles.get(sel) {
                    let sid = s.id.clone();
                    model::change(|m| m.select(&sid));
                    st.gallery_sel = sel as i32;
                    sync_shown(st);
                    fill_form(st);
                }
            }
        }
        TAB_BASE..=TAB_BASE_UPPER if id < TAB_BASE + 6 => {
            st.tab = (id - TAB_BASE) as usize;
            fill_form(st);
        }
        BTN_ACT..=BTN_ACT_UPPER if id < BTN_ACT + ACTS.len() as u32 => {
            let idx = (id - BTN_ACT) as usize;
            let act = ACTS[idx];
            st.act = act;
            st.anim.play(act, true);
            if act == Act::Play {
                st.anim.toys = Plaything::from_saved(&model::get(|m| m.settings.toy.clone()));
            }
            model::get(|m| m.sound(act));
        }
        _ => {
            if id >= CB_STYLE && id < CB_STYLE + 10 {
                let field = StyleField::from_code(id - CB_STYLE).unwrap();
                let sel = unsafe { SendMessageW(lparam, 0x147, 0, 0) } as usize;
                if sel == 9 {
                    let cur = model::get(|m| field.get(&m.current.clone()));
                    if let Some(hex) = choose_color(st.hwnd, &cur) {
                        apply_style(st, |s| field.set(s, hex));
                    } else {
                        fill_form(st);
                    }
                } else if sel < PALETTE.len() {
                    apply_style(st, |s| field.set(s, PALETTE[sel].to_string()));
                }
            } else if id >= CB_ENUM && id < CB_ENUM + 10 && code == 1 {
                let sel = unsafe { SendMessageW(lparam, 0x147, 0, 0) } as i32;
                if sel < 0 {
                    return;
                }
                match id - CB_ENUM {
                    1 => {
                        let a = [
                            Animal::Cat,
                            Animal::Fox,
                            Animal::Bunny,
                            Animal::Bear,
                            Animal::Dog,
                            Animal::Picture,
                        ][(sel.min(5)) as usize];
                        model::change(|m| {
                            m.edit(|s| {
                                let old = s.animal;
                                if s.word == old.word() {
                                    s.word = a.word().into();
                                }
                                if a == Animal::Fox {
                                    s.fluff = 2.4;
                                } else if old == Animal::Fox {
                                    s.fluff = 1.0;
                                }
                                s.animal = a;
                                if a == Animal::Picture
                                    && s.emoji.is_empty()
                                    && s.image_file.is_none()
                                {
                                    s.emoji = "\u{1F438}".into();
                                }
                            })
                        });
                        refresh_gallery(st);
                        fill_form(st);
                    }
                    2 => {
                        let p = [
                            Pattern::Solid,
                            Pattern::Tabby,
                            Pattern::Tuxedo,
                            Pattern::Patches,
                            Pattern::Points,
                            Pattern::Spots,
                        ][sel.min(5) as usize];
                        model::change(|m| m.edit(|s| s.pattern = p));
                        refresh_gallery(st);
                        fill_form(st);
                    }
                    3 => {
                        let a = [
                            Accessory::None,
                            Accessory::Collar,
                            Accessory::Bow,
                            Accessory::Santa,
                        ][sel.min(3) as usize];
                        model::change(|m| m.edit(|s| s.accessory = a));
                        refresh_gallery(st);
                        fill_form(st);
                    }
                    4 => {
                        let t = Plaything::names()[sel.min(5) as usize];
                        model::change(|m| {
                            m.settings.toy = t.into();
                            m.save();
                        });
                    }
                    _ => {}
                }
            } else if id >= ED_TEXT && id < ED_TEXT + 10 {
                if code == 0x300 {
                    // EN_CHANGE
                    let text = unsafe { get_text(lparam) };
                    match id - ED_TEXT {
                        1 => apply_style(st, |s| {
                            if s.name != text {
                                s.name = text.trim().to_string();
                            }
                        }),
                        2 => apply_style(st, |s| {
                            s.emoji = text.clone();
                            s.image_file = None;
                        }),
                        3 => apply_style(st, |s| {
                            if s.word != text {
                                s.word = text.clone();
                            }
                        }),
                        _ => {}
                    }
                    refresh_gallery(st);
                }
            } else if id >= CK_BOOL && id < CK_BOOL + 10 && code == 0 {
                let on = unsafe { SendMessageW(lparam, 0x00F0, 0, 0) } == 1;
                match id - CK_BOOL {
                    1 => apply_style(st, |s| s.nose = on),
                    2 => {
                        model::change(|m| {
                            m.settings.hide_pointer = on;
                            m.save();
                        });
                    }
                    3 => {
                        model::change(|m| {
                            m.settings.show_dot = on;
                            m.save();
                        });
                    }
                    4 => {
                        model::change(|m| {
                            m.settings.hide_typing = on;
                            m.save();
                        });
                    }
                    5 => {
                        model::change(|m| {
                            m.settings.naps = on;
                            m.save();
                        });
                    }
                    6 => {
                        model::change(|m| {
                            m.settings.sounds = on;
                            m.save();
                            if on {
                                m.sound(Act::Meow);
                            }
                        });
                        update_top_buttons(st);
                    }
                    7 => {
                        let r = model::get(|m| m.set_at_login(on));
                        if let Err(e) = r {
                            unsafe {
                                let msg = wide(&e);
                                let cap = wide("Cat Cursor");
                                MessageBoxW(st.hwnd, msg.as_ptr(), cap.as_ptr(), 0x30);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let _ = SettingField::Size;
    let _ = StyleField::Fur.id();
}
const TAB_BASE_UPPER: u32 = TAB_BASE + 5;
const BTN_ACT_UPPER: u32 = BTN_ACT + 16;

impl Style {
    fn AnimalDefaultWord() -> &'static str {
        "MEOW!"
    }
}

fn paint_rect(st: &mut StudioState, _hwnd: Hwnd) {
    let (r, g, b) = style::rgb(if model::red() { "EDC5C3" } else { "F1E0B2" });
    let c = ((b as u32) << 16) | ((g as u32) << 8) | r as u32;
    if c != st.page_ref || st.page_brush.is_null() {
        if !st.page_brush.is_null() {
            unsafe {
                DeleteObject(st.page_brush);
            }
        }
        st.page_brush = unsafe { CreateSolidBrush(c) };
        st.page_ref = c;
    }
}
fn paint_studio(st: &mut StudioState, hwnd: Hwnd) {
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        if st.page_brush.is_null() {
            paint_rect(st, hwnd);
        }
        FillRect(dc, &rc, st.page_brush);
        if let Some(c) = &st.canvas {
            BitBlt(dc, PRE_X, PRE_Y, PRE_W, PRE_H, c.dc, 0, 57, 0x00CC0020);
        }
        EndPaint(hwnd, &ps);
    }
}
trait PagePipe {
    fn pipe_page(&self) -> String;
}
impl PagePipe for String {
    fn pipe_page(&self) -> String {
        if self == "parts" {
            "F1E0B2".into()
        } else {
            "EDC5C3".into()
        }
    }
}

fn timer_tick(st: &mut StudioState) {
    let now = Instant::now();
    let dt = ((now - st.last).as_secs_f32()).clamp(0.001, 0.05);
    st.last = now;
    st.anim.step(dt);
    if let Some(d) = st.act.duration() {
        if st.anim.finished() {
            st.act = Act::Idle;
            st.anim.play(Act::Idle, false);
        }
    }
    let (style, selected, now_lang, look) = model::get(|m| {
        (
            m.current.clone(),
            m.settings.selected.clone(),
            lang::now_id(),
            m.settings.look.clone(),
        )
    });
    if selected != st.shown_selected || now_lang != st.shown_lang {
        build_ui(st);
    } else {
        let key = style.key();
        if key != st.shown_key {
            st.shown_key = key;
            refresh_gallery(st);
        }
        update_top_buttons(st);
        let _ = look;
    }
    if st.canvas.is_none() {
        st.canvas = Some(Surface::new(PRE_W, PRE_H + 74));
    }
    if let Some(c) = &st.canvas {
        let z = PRE_W as f32 / 240.0;
        still::live(c, &st.anim, &style, z, 0.0, 0.0, st.bones);
        unsafe {
            let (br, bg, bb) = style::rgb(if model::red() { "EDC5C3" } else { "F1E0B2" });
            let p = std::slice::from_raw_parts_mut(c.bits as *mut u32, (c.w * c.h) as usize);
            for v in p.iter_mut() {
                let x = *v;
                let a = (x >> 24) as u32;
                let inv = 255 - a;
                let b0 = (x & 255) as u32;
                let g0 = ((x >> 8) & 255) as u32;
                let r0 = ((x >> 16) & 255) as u32;
                let r = ((r0 * 255 + br as u32 * inv) / 255).min(255);
                let g = ((g0 * 255 + bg as u32 * inv) / 255).min(255);
                let b = ((b0 * 255 + bb as u32 * inv) / 255).min(255);
                *v = 0xFF00_0000 | (r << 16) | (g << 8) | b;
            }
            let preview = RECT {
                l: PRE_X,
                t: PRE_Y,
                r: PRE_X + PRE_W,
                b: PRE_Y + PRE_H,
            };
            InvalidateRect(st.hwnd, &preview, 0);
        }
    }
}

#[repr(C)]
struct OpenFileNameW {
    size: u32,
    owner: Hwnd,
    instance: Hinst,
    filter: *const u16,
    custom: *mut u16,
    max_custom: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_title: u32,
    initial_dir: *const u16,
    title: *const u16,
    flags: u32,
    file_offset: u16,
    file_ext: u16,
    def_ext: *const u16,
    cust_data: isize,
    hook: *mut c_void,
    template: *const u16,
    reserved: *mut c_void,
    reserved2: u32,
    flags_ex: u32,
}
fn file_dialog(
    owner: Hwnd,
    save: bool,
    title: &str,
    filter: &str,
    default_name: &str,
    ext: &str,
) -> Option<String> {
    let mut file = vec![0u16; 1024];
    for (i, c) in default_name.encode_utf16().enumerate() {
        if i < 1023 {
            file[i] = c;
        }
    }
    let t = wide(title);
    let f = wide(filter);
    let e = wide(ext);
    let mut ofn: OpenFileNameW = unsafe { std::mem::zeroed() };
    ofn.size = std::mem::size_of::<OpenFileNameW>() as u32;
    ofn.owner = owner;
    ofn.filter = f.as_ptr();
    ofn.file = file.as_mut_ptr();
    ofn.max_file = file.len() as u32;
    ofn.title = t.as_ptr();
    ofn.flags = 0x80000 | 0x800 | 0x1000 | if save { 0x2 } else { 0 };
    ofn.def_ext = if ext.is_empty() {
        std::ptr::null()
    } else {
        e.as_ptr()
    };
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn as *mut _ as *mut c_void)
        } else {
            GetOpenFileNameW(&mut ofn as *mut _ as *mut c_void)
        }
    };
    if ok == 0 {
        return None;
    }
    let len = file.iter().position(|c| *c == 0).unwrap_or(0);
    Some(String::from_utf16_lossy(&file[..len]))
}

static PICKER_HWND: AtomicIsize = AtomicIsize::new(0);
struct PickerState {
    hwnd: Hwnd,
    list: Hwnd,
    syncing: bool,
}
fn picker_fill(st: &mut PickerState) {
    let all = lang::all();
    let current = model::get(|m| m.settings.language.clone());
    st.syncing = true;
    unsafe {
        SendMessageW(st.list, 0x14B, 0, 0);
        let w0 = wide(&lang::l("language.auto", &[]));
        SendMessageW(st.list, 0x180, 0, w0.as_ptr() as isize);
        let mut sel = 0usize;
        for (i, l) in all.iter().enumerate() {
            let name = if l.file.is_none() {
                l.name.clone()
            } else if l.author.is_empty() {
                l.name.clone()
            } else {
                format!("{} ({})", l.name, l.author)
            };
            let w = wide(&name);
            SendMessageW(st.list, 0x180, 0, w.as_ptr() as isize);
            if current == l.id {
                sel = i + 1;
            }
        }
        SendMessageW(st.list, 0x186, sel, 0);
    }
    st.syncing = false;
}
impl PickerState {
    fn select(&self, sel: usize) {
        let all = lang::all();
        let id = if sel == 0 {
            String::new()
        } else {
            all.get(sel - 1).map(|l| l.id.clone()).unwrap_or_default()
        };
        model::change(|m| m.speak(&id, "en"));
    }
}
fn open_language_picker(st: &mut StudioState) {
    let cur = PICKER_HWND.load(Ordering::SeqCst);
    if cur != 0 && unsafe { IsWindow(cur as Hwnd) } != 0 {
        unsafe {
            SetForegroundWindow(cur as Hwnd);
        }
        return;
    }
    let pst = Rc::new(RefCell::new(PickerState {
        hwnd: std::ptr::null_mut(),
        list: std::ptr::null_mut(),
        syncing: false,
    }));
    let p2 = pst.clone();
    let hwnd = create_window(
        0,
        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        &lang::l("language.title", &[]),
        180,
        120,
        380,
        440,
        std::ptr::null_mut(),
        Box::new(move |h, m, w, l| unsafe {
            let mut ps = match p2.try_borrow_mut() {
                Ok(x) => x,
                Err(_) => return DefWindowProcW(h, m, w, l),
            };
            match m {
                WM_COMMAND => {
                    let id = (w & 0xffff) as u32;
                    let code = ((w >> 16) & 0xffff) as u32;
                    if ps.syncing {
                        return 0;
                    }
                    match id {
                        2001 if code == 1 => {
                            let sel = SendMessageW(ps.list, 0x188, 0, 0) as usize;
                            ps.select(sel);
                        }
                        2002 => {
                            if let Some(path) = file_dialog(
                                h,
                                false,
                                &lang::l("language.pick", &[]),
                                &format!(
                                    "{}|*.json|\0",
                                    lang::l("language.pick", &[]).replace("|", "")
                                ),
                                "",
                                "json",
                            ) {
                                match lang::add_language(&path) {
                                    Ok(l) => {
                                        let english = lang::all()
                                            .into_iter()
                                            .find(|x| x.id == "en")
                                            .map(|x| x.texts)
                                            .unwrap_or_default();
                                        let total = english
                                            .keys()
                                            .filter(|k| lang::Language::base(k) == k.as_str())
                                            .count();
                                        let done = english
                                            .keys()
                                            .filter(|k| {
                                                lang::Language::base(k) == k.as_str()
                                                    && l.texts.contains_key(*k)
                                            })
                                            .count();
                                        model::change(|m| m.speak(&l.id, "en"));
                                        picker_fill(&mut ps);
                                        let msg = lang::l(
                                            "language.added",
                                            &[
                                                ("name", &l.name),
                                                ("done", &done.to_string()),
                                                ("total", &total.to_string()),
                                            ],
                                        );
                                        let mw = wide(&msg);
                                        let cap = wide("Cat Cursor");
                                        MessageBoxW(h, mw.as_ptr(), cap.as_ptr(), 0x40);
                                    }
                                    Err(e) => {
                                        let msg = wide(&lang::l(
                                            "language.bad",
                                            &[("reason", &lang::l(&e, &[]))],
                                        ));
                                        let cap = wide("Cat Cursor");
                                        MessageBoxW(h, mw_ptr(&msg), cap.as_ptr(), 0x30);
                                    }
                                }
                            }
                        }
                        2003 => {
                            if let Some(path) = file_dialog(
                                h,
                                true,
                                &lang::l("language.create", &[]),
                                &format!("JSON|*.json|\0"),
                                "my-language.json",
                                "json",
                            ) {
                                if std::fs::write(&path, lang::template()).is_ok() {
                                    let params = wide(&format!("/select,\"{}\"", path));
                                    let exe = wide("explorer.exe");
                                    ShellExecuteW(
                                        h,
                                        std::ptr::null(),
                                        exe.as_ptr(),
                                        params.as_ptr(),
                                        std::ptr::null(),
                                        1,
                                    );
                                    let msg = wide(&lang::l("language.created", &[]));
                                    let cap = wide("Cat Cursor");
                                    MessageBoxW(h, msg.as_ptr(), cap.as_ptr(), 0x40);
                                }
                            }
                        }
                        2004 => {
                            let sel = SendMessageW(ps.list, 0x188, 0, 0) as usize;
                            let all = lang::all();
                            if sel >= 1 {
                                if let Some(l) = all.get(sel - 1) {
                                    if l.file.is_some() {
                                        let _ = lang::remove_language(l);
                                        model::change(|m| m.speak("", "en"));
                                        picker_fill(&mut ps);
                                    }
                                }
                            }
                        }
                        2005 => {
                            DestroyWindow(h);
                        }
                        _ => {}
                    }
                    return 0;
                }
                WM_CLOSE => {
                    DestroyWindow(h);
                    return 0;
                }
                WM_DESTROY => {
                    PICKER_HWND.store(0, Ordering::SeqCst);
                    return 0;
                }
                0x0014 => {
                    return 1;
                }
                _ => {}
            }
            DefWindowProcW(h, m, w, l)
        }),
    );
    PICKER_HWND.store(hwnd as isize, Ordering::SeqCst);
    let list = child(
        "LISTBOX",
        0,
        0x0001 | 0x0100 | 0x0020_0000,
        "",
        12,
        12,
        340,
        290,
        hwnd,
        2001,
    );
    let add = child(
        "BUTTON",
        0,
        0,
        &lang::l("language.add", &[]),
        12,
        312,
        160,
        28,
        hwnd,
        2002,
    );
    let create = child(
        "BUTTON",
        0,
        0,
        &lang::l("language.create", &[]),
        178,
        312,
        174,
        28,
        hwnd,
        2003,
    );
    let remove = child(
        "BUTTON",
        0,
        0,
        &lang::l("language.remove", &[]),
        12,
        348,
        200,
        28,
        hwnd,
        2004,
    );
    let close = child(
        "BUTTON",
        0,
        0,
        &lang::l("menu.close", &[]),
        270,
        348,
        82,
        28,
        hwnd,
        2005,
    );
    let _ = (add, create, remove, close);
    {
        let mut p = pst.borrow_mut();
        p.hwnd = hwnd;
        p.list = list;
        picker_fill(&mut p);
    }
    let _ = st;
}
fn mw_ptr(v: &[u16]) -> *const u16 {
    v.as_ptr()
}

static STUDIO_HWND: AtomicIsize = AtomicIsize::new(0);
fn studio_proc(
    st_rc: &Rc<RefCell<StudioState>>,
    hwnd: Hwnd,
    msg: u32,
    w: usize,
    l: isize,
) -> isize {
    let mut st = match st_rc.try_borrow_mut() {
        Ok(s) => s,
        Err(_) => {
            return unsafe { DefWindowProcW(hwnd, msg, w, l) };
        }
    };
    match msg {
        0x0138 => {
            // WM_CTLCOLORSTATIC: let labels sit on the page colour
            let dc = w as Hdc;
            if st.page_brush.is_null() {
                paint_rect(&mut st, hwnd);
            }
            unsafe {
                SetTextColor(dc, 0);
                SetBkColor(dc, st.page_ref);
                SetBkMode(dc, 1);
            }
            let _ = l;
            return st.page_brush as isize;
        }
        0x0113 => {
            if w == 1 {
                timer_tick(&mut st);
                return 0;
            }
        }
        0x000F => {
            paint_studio(&mut st, hwnd);
            return 0;
        }
        WM_HSCROLL => {
            apply_slider(&mut st, l as Hwnd);
            return 0;
        }
        WM_COMMAND => {
            on_command(
                &mut st,
                (w & 0xffff) as u32,
                ((w >> 16) & 0xffff) as u32,
                l as Hwnd,
            );
            return 0;
        }
        0x0201 => {
            // preview drag start
            let x = (l & 0xffff) as i16 as i32;
            let y = ((l >> 16) & 0xffff) as i16 as i32;
            if x >= PRE_X && x < PRE_X + PRE_W && y >= PRE_Y && y < PRE_Y + PRE_H {
                unsafe {
                    SetCapture(hwnd);
                }
            }
            return 0;
        }
        0x0200 => {
            if (w & 1) != 0 {
                st.anim.heading =
                    wrap_angle(st.anim.heading + (((l & 0xffff) as i16 as i32) as f32) * 0.014);
            }
            return 0;
        }
        0x0202 => {
            unsafe {
                ReleaseCapture();
            }
            return 0;
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        WM_DESTROY => {
            st.closed = true;
            unsafe {
                KillTimer(hwnd, 1);
                if !st.page_brush.is_null() {
                    DeleteObject(st.page_brush);
                    st.page_brush = std::ptr::null_mut();
                }
                if PICKER_HWND.load(Ordering::SeqCst) != 0 {
                    DestroyWindow(PICKER_HWND.load(Ordering::SeqCst) as Hwnd);
                }
            }
            STUDIO_HWND.store(0, Ordering::SeqCst);
            model::STUDIO_OPEN.store(false, Ordering::SeqCst);
            model::get(|m| m.save());
            let ov = st.overlay.clone();
            if !ov.lock().unwrap().running() {
                renderer::unload();
            }
            return 0;
        }
        0x0014 => {
            return 1;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

pub fn open(overlay: Arc<Mutex<Overlay>>, quit: Arc<AtomicBool>) {
    let cur = STUDIO_HWND.load(Ordering::SeqCst);
    if cur != 0 {
        unsafe {
            ShowWindow(cur as Hwnd, 1);
            SetForegroundWindow(cur as Hwnd);
        }
        return;
    }
    unsafe {
        let icc = InitCommonControlsEx {
            size: std::mem::size_of::<InitCommonControlsEx>() as u32,
            icc: 0x4,
        };
        InitCommonControlsEx(&icc);
    }
    let state = Rc::new(RefCell::new(StudioState {
        overlay,
        quit,
        hwnd: std::ptr::null_mut(),
        anim: Animator::default(),
        act: Act::Idle,
        bones: false,
        tab: 0,
        canvas: None,
        last: Instant::now(),
        all: Vec::new(),
        form: Vec::new(),
        sliders: Vec::new(),
        gallery: std::ptr::null_mut(),
        gallery_list: Vec::new(),
        gallery_sel: -1,
        shown_key: String::new(),
        shown_selected: String::new(),
        shown_lang: String::new(),
        syncing: false,
        closed: false,
        treasure: None,
        popup_lang: None,
        labels: std::collections::HashMap::new(),
        page_brush: std::ptr::null_mut(),
        page_ref: 0,
    }));
    let s2 = state.clone();
    let hwnd = create_window(
        0,
        WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
        "Cat Cursor",
        60,
        40,
        1010,
        790,
        std::ptr::null_mut(),
        Box::new(move |h, m, w, l| studio_proc(&s2, h, m, w, l)),
    );
    unsafe {
        let title = wide("Cat Cursor");
        SetWindowTextW(hwnd, title.as_ptr());
        let st = model::get(|m| m.current.clone());
        let head = still::head(&st, 32);
        let ic = hicon_from_surface(&head);
        if !ic.is_null() {
            SendMessageW(hwnd, 0x0080, 1, ic as isize);
            SendMessageW(hwnd, 0x0080, 0, ic as isize);
        }
    }
    STUDIO_HWND.store(hwnd as isize, Ordering::SeqCst);
    model::STUDIO_OPEN.store(true, Ordering::SeqCst);
    state.borrow_mut().hwnd = hwnd;
    {
        let mut st = state.borrow_mut();
        build_ui(&mut st);
    }
    unsafe {
        SetTimer(hwnd, 1, 33, 0);
    }
    let ov = { state.borrow().overlay.clone() };
    if model::get(|m| m.settings.enabled) && !ov.lock().unwrap().running() {
        ov.lock().unwrap().start();
    }
}
