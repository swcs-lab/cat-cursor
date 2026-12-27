#![allow(dead_code, non_snake_case)]
use crate::style::Animal;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct WaveFormat {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct WaveHeader {
    data: *mut c_void,
    length: u32,
    recorded: u32,
    user: *mut c_void,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    reserved: *mut c_void,
}

#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(
        h: *mut *mut c_void,
        device: u32,
        f: *const WaveFormat,
        cb: usize,
        inst: usize,
        flags: u32,
    ) -> i32;
    fn waveOutPrepareHeader(h: *mut c_void, hdr: *mut WaveHeader, size: u32) -> i32;
    fn waveOutUnprepareHeader(h: *mut c_void, hdr: *mut WaveHeader, size: u32) -> i32;
    fn waveOutWrite(h: *mut c_void, hdr: *mut WaveHeader, size: u32) -> i32;
    fn waveOutReset(h: *mut c_void) -> i32;
    fn waveOutClose(h: *mut c_void) -> i32;
}

const SOUND_DATA: &[(&str, &[u8])] = &[
    ("tap", include_bytes!("../../Sounds/tap.wav")),
    ("tap2", include_bytes!("../../Sounds/tap2.wav")),
    ("roll", include_bytes!("../../Sounds/roll.wav")),
    ("purr", include_bytes!("../../Sounds/purr.wav")),
    ("fall", include_bytes!("../../Sounds/fall.wav")),
    ("voice-cat", include_bytes!("../../Sounds/voice-cat.wav")),
    ("voice-fox", include_bytes!("../../Sounds/voice-fox.wav")),
    (
        "voice-bunny",
        include_bytes!("../../Sounds/voice-bunny.wav"),
    ),
    ("voice-bear", include_bytes!("../../Sounds/voice-bear.wav")),
    ("voice-dog", include_bytes!("../../Sounds/voice-dog.wav")),
    (
        "voice-picture",
        include_bytes!("../../Sounds/voice-picture.wav"),
    ),
];

fn sound_name(act: crate::pose::Act, animal: Animal) -> Option<&'static str> {
    use crate::pose::Act::*;
    Some(match act {
        LeftPaw | BothPaws => "tap",
        RightPaw => "tap2",
        Roll => "roll",
        Purr => "purr",
        Fall => "fall",
        Meow => match animal {
            Animal::Cat => "voice-cat",
            Animal::Fox => "voice-fox",
            Animal::Bunny => "voice-bunny",
            Animal::Bear => "voice-bear",
            Animal::Dog => "voice-dog",
            Animal::Picture => "voice-picture",
        },
        _ => return None,
    })
}
fn load(name: &str) -> Option<(WaveFormat, Vec<i16>)> {
    let data = SOUND_DATA.iter().find(|(n, _)| *n == name)?.1;
    let mut i = 12usize;
    let mut fmt = WaveFormat::default();
    let mut samples: Option<Vec<i16>> = None;
    while i + 8 <= data.len() {
        let id = &data[i..i + 4];
        let size =
            u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]) as usize;
        i += 8;
        if id == b"fmt " {
            fmt.tag = u16::from_le_bytes([data[i], data[i + 1]]);
            fmt.channels = u16::from_le_bytes([data[i + 2], data[i + 3]]);
            fmt.rate = u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]);
            fmt.bytes = u32::from_le_bytes([data[i + 8], data[i + 9], data[i + 10], data[i + 11]]);
            fmt.align = u16::from_le_bytes([data[i + 12], data[i + 13]]);
            fmt.bits = u16::from_le_bytes([data[i + 14], data[i + 15]]);
        } else if id == b"data" {
            let n = size / 2;
            let mut v = Vec::with_capacity(n);
            for k in 0..n {
                let p = i + k * 2;
                if p + 1 < data.len() {
                    v.push(i16::from_le_bytes([data[p], data[p + 1]]));
                }
            }
            samples = Some(v);
            break;
        }
        i += size;
    }
    samples.map(|s| (fmt, s))
}

static BEGIN: OnceLock<Mutex<std::collections::HashMap<&'static str, Instant>>> = OnceLock::new();
static PLAYING: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub fn play(act: crate::pose::Act, animal: Animal, volume: f32) {
    let Some(name) = sound_name(act, animal) else {
        return;
    };
    {
        let m = BEGIN.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
        let mut g = m.lock().unwrap();
        if !name.starts_with("tap") {
            if let Some(t) = g.get(name) {
                if t.elapsed().as_secs_f32() < 0.45 {
                    return;
                }
            }
        }
        if PLAYING.load(std::sync::atomic::Ordering::Relaxed) >= 6 {
            return;
        }
        g.insert(name, Instant::now());
        PLAYING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    std::thread::spawn(move || {
        let _ = out(name, volume);
        PLAYING.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    });
}
fn out(name: &str, volume: f32) -> bool {
    let Some((fmt, base)) = load(name) else {
        return false;
    };
    let samples: Vec<i16> = base.iter().map(|x| (*x as f32 * volume) as i16).collect();
    let mut h: *mut c_void = std::ptr::null_mut();
    if unsafe { waveOutOpen(&mut h, u32::MAX, &fmt as *const WaveFormat, 0, 0, 0) } != 0 {
        return false;
    }
    let size = std::mem::size_of::<WaveHeader>() as u32;
    let mut hdr = Box::new(WaveHeader {
        data: samples.as_ptr() as *mut c_void,
        length: samples.len() as u32 * 2,
        recorded: 0,
        user: std::ptr::null_mut(),
        flags: 0,
        loops: 0,
        next: std::ptr::null_mut(),
        reserved: std::ptr::null_mut(),
    });
    let hdrp = hdr.as_mut() as *mut WaveHeader;
    let ok =
        unsafe { waveOutPrepareHeader(h, hdrp, size) == 0 && waveOutWrite(h, hdrp, size) == 0 };
    if ok {
        let secs = samples.len() as f64 / fmt.channels.max(1) as f64 / fmt.rate.max(1) as f64 + 2.0;
        let end = Instant::now() + Duration::from_secs_f64(secs);
        while (hdr.flags & 1) == 0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    unsafe {
        waveOutReset(h);
        waveOutUnprepareHeader(h, hdrp, size);
        waveOutClose(h);
    }
    ok
}
