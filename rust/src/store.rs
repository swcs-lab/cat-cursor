#![allow(dead_code)]
use std::fs;
use std::path::PathBuf;

pub fn store_dir() -> PathBuf {
    if let Ok(d) = std::env::var("CATCURSOR_DIR") {
        return PathBuf::from(d);
    }
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("Cat Cursor")
}
pub fn ensure_dir() {
    let _ = fs::create_dir_all(store_dir());
}
pub fn write_json(name: &str, json: &crate::json::Json) -> std::io::Result<()> {
    ensure_dir();
    let p = store_dir().join(name);
    let t = store_dir().join(format!("{}.new", name));
    fs::write(&t, json.to_string())?;
    if p.exists() {
        let _ = fs::remove_file(&p);
    }
    fs::rename(&t, p)
}
