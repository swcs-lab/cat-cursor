#![allow(dead_code)]
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const EN: &str = include_str!("../../Languages/en.json");
const ES: &str = include_str!("../../Languages/es.json");
const FR: &str = include_str!("../../Languages/fr.json");
const JA: &str = include_str!("../../Languages/ja.json");
const ZH: &str = include_str!("../../Languages/zh-Hans.json");

#[derive(Clone, Debug)]
pub struct Language {
    pub id: String,
    pub code: String,
    pub name: String,
    pub author: String,
    pub file: Option<String>,
    pub texts: HashMap<String, String>,
}

impl Language {
    pub fn base(k: &str) -> &str {
        if let Some(s) = k.strip_suffix(".mac") {
            s
        } else if let Some(s) = k.strip_suffix(".windows") {
            s
        } else {
            k
        }
    }
    fn slots(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'{' {
                if let Some(end) = s[i + 1..].find('}') {
                    let k = &s[i + 1..i + 1 + end];
                    if !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase()) {
                        out.push(format!("{{{k}}}"));
                    }
                    i += end + 2;
                    continue;
                }
            }
            i += 1;
        }
        out
    }
    fn clean(x: &str) -> String {
        let s: String = x.chars().filter(|c| !c.is_control()).collect();
        let s = s.trim();
        if s.chars().count() > 40 {
            s.chars().take(40).collect()
        } else {
            s.to_string()
        }
    }
    pub fn from_json(
        json: &str,
        id: &str,
        file: Option<String>,
        english: Option<&HashMap<String, String>>,
    ) -> Result<Language, &'static str> {
        if json.len() >= 1_000_000 {
            return Err("language.badJson");
        }
        let v = crate::json::parse(json).map_err(|_| "language.badJson")?;
        let name = Self::clean(v.get("language").and_then(|x| x.as_str()).unwrap_or(""));
        let code = Self::clean(v.get("code").and_then(|x| x.as_str()).unwrap_or(""));
        let author = Self::clean(v.get("author").and_then(|x| x.as_str()).unwrap_or(""));
        let mut texts = HashMap::new();
        if let Some(crate::json::Json::Obj(o)) = v.get("texts") {
            for (k, val) in o {
                if let Some(s) = val.as_str() {
                    if let Some(en) = english {
                        let original = en.get(k).or_else(|| en.get(Self::base(k)));
                        if original.is_none() || s.trim().is_empty() || s.chars().count() > 600 {
                            continue;
                        }
                        let need = Self::slots(original.unwrap());
                        let have = Self::slots(s);
                        if !need.iter().all(|x| have.contains(x)) {
                            continue;
                        }
                    }
                    texts.insert(k.clone(), s.to_string());
                }
            }
        }
        if name.is_empty() || texts.is_empty() {
            return Err("language.badEmpty");
        }
        Ok(Language {
            id: id.to_string(),
            code,
            name,
            author,
            file,
            texts,
        })
    }
}

struct LangState {
    now: String,
    all: Vec<Language>,
}
static STATE: OnceLock<Mutex<LangState>> = OnceLock::new();
fn english() -> &'static Language {
    static EN_L: OnceLock<Language> = OnceLock::new();
    EN_L.get_or_init(|| Language::from_json(EN, "en", None, None).expect("en.json"))
}

fn load_all() -> Vec<Language> {
    let en = english();
    let mut list: Vec<Language> = vec![en.clone()];
    for (id, src) in [("es", ES), ("fr", FR), ("ja", JA), ("zh-Hans", ZH)] {
        if let Ok(l) = Language::from_json(src, id, None, Some(&en.texts)) {
            list.push(l);
        }
    }
    let folder = crate::store::store_dir().join("Languages");
    if let Ok(rd) = std::fs::read_dir(&folder) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            if let Ok(txt) = std::fs::read_to_string(&p) {
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if let Ok(l) = Language::from_json(
                    &txt,
                    &format!("added/{}", name),
                    Some(p.to_string_lossy().to_string()),
                    Some(&en.texts),
                ) {
                    list.push(l);
                }
            }
        }
    }
    let mut rest: Vec<Language> = list.split_off(1);
    rest.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list.extend(rest);
    list
}

pub fn init() {
    STATE.get_or_init(|| {
        let all = load_all();
        Mutex::new(LangState {
            now: "en".into(),
            all,
        })
    });
}
fn with<T>(f: impl FnOnce(&LangState) -> T) -> T {
    init();
    let g = STATE.get().unwrap().lock().unwrap();
    f(&g)
}
fn plain(s: &str) -> String {
    let s = s.replace('_', "-").to_lowercase();
    if s != "zh" && !s.starts_with("zh-") {
        return s;
    }
    if s.contains("hant")
        || (!s.contains("hans") && ["-tw", "-hk", "-mo"].iter().any(|x| s.ends_with(x)))
    {
        "zh-hant".into()
    } else {
        "zh-hans".into()
    }
}
fn root(s: &str) -> &str {
    if s.starts_with("zh") {
        s
    } else {
        s.split('-').next().unwrap_or(s)
    }
}
pub fn match_tag(wanted: &str) -> Option<String> {
    with(|st| {
        let w = plain(wanted);
        if w.is_empty() {
            return None;
        }
        st.all
            .iter()
            .find(|l| plain(&l.code) == w)
            .or_else(|| {
                st.all
                    .iter()
                    .find(|l| !l.code.is_empty() && root(&plain(&l.code)) == root(&w))
            })
            .map(|l| l.id.clone())
    })
}
pub fn use_language(id: &str, culture: &str) {
    init();
    let mut g = STATE.get().unwrap().lock().unwrap();
    let pick = g
        .all
        .iter()
        .find(|l| l.id == id)
        .map(|l| l.id.clone())
        .or_else(|| {
            let w = plain(culture);
            g.all
                .iter()
                .find(|l| plain(&l.code) == w)
                .map(|l| l.id.clone())
        })
        .or_else(|| {
            let w = plain(culture);
            let r = root(&w).to_string();
            g.all
                .iter()
                .find(|l| !l.code.is_empty() && root(&plain(&l.code)) == r)
                .map(|l| l.id.clone())
        })
        .unwrap_or_else(|| "en".into());
    g.now = pick;
}
pub fn now_id() -> String {
    with(|st| st.now.clone())
}
pub fn now_code() -> String {
    with(|st| {
        st.all
            .iter()
            .find(|l| l.id == st.now)
            .map(|l| l.code.clone())
            .unwrap_or_default()
    })
}
pub fn now_name() -> String {
    with(|st| {
        st.all
            .iter()
            .find(|l| l.id == st.now)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| "English".into())
    })
}
pub fn all() -> Vec<Language> {
    with(|st| st.all.clone())
}
pub fn l(key: &str, fill: &[(&str, &str)]) -> String {
    let (n, e) = with(|st| {
        let cur = st
            .all
            .iter()
            .find(|x| x.id == st.now)
            .map(|x| x.texts.clone())
            .unwrap_or_default();
        let en = english().texts.clone();
        (cur, en)
    });
    let s = n
        .get(&format!("{key}.windows"))
        .or_else(|| n.get(key))
        .or_else(|| e.get(&format!("{key}.windows")).or_else(|| e.get(key)));
    let Some(s) = s else {
        return key.to_string();
    };
    if fill.is_empty() {
        return s.clone();
    }
    let mut out = String::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' {
            if let Some(end) = s[i + 1..].find('}') {
                let k = &s[i + 1..i + 1 + end];
                if let Some(p) = fill.iter().position(|(n, _)| *n == k) {
                    out.push_str(fill[p].1);
                    i += end + 2;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
pub fn font() -> String {
    let c = now_code();
    format!(
        "Segoe UI{}",
        if c.starts_with("ja") {
            ", Yu Gothic UI, Meiryo UI"
        } else if c.starts_with("zh-Hant") {
            ", Microsoft JhengHei UI"
        } else if c.starts_with("zh") {
            ", Microsoft YaHei UI"
        } else if c.starts_with("ko") {
            ", Malgun Gothic"
        } else {
            ""
        }
    )
}
pub fn template() -> String {
    EN.replace("\"language\": \"English\"", "\"language\": \"My language\"")
        .replace("\"code\": \"en\"", "\"code\": \"\"")
        .replace("\"author\": \"brocketdesign\"", "\"author\": \"\"")
}
pub fn add_language(path: &str) -> Result<Language, String> {
    let meta = std::fs::metadata(path).map_err(|_| "language.badJson")?;
    if meta.len() > 1_000_000 {
        return Err("language.badJson".into());
    }
    let json = std::fs::read_to_string(path).map_err(|_| "language.badJson")?;
    let en = english();
    let l = Language::from_json(&json, "", None, Some(&en.texts)).map_err(|e| e.to_string())?;
    let clean = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric() || *c == '-')
            .collect()
    };
    let mut name = vec![
        if l.code.is_empty() {
            clean(&l.name)
        } else {
            clean(&l.code)
        },
        clean(&l.author),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join("-");
    if name.is_empty() {
        name = "language".into();
    }
    let folder = crate::store::store_dir().join("Languages");
    let _ = std::fs::create_dir_all(&folder);
    let dest = folder.join(format!("{}.json", name));
    std::fs::write(&dest, &json).map_err(|e| e.to_string())?;
    reload();
    let id = format!("added/{}", name);
    let all = all();
    all.into_iter()
        .find(|x| x.id == id)
        .or(Some(l))
        .ok_or_else(|| "language.badEmpty".into())
}
pub fn remove_language(l: &Language) -> Result<(), String> {
    let Some(file) = &l.file else {
        return Ok(());
    };
    let _ = std::fs::copy(file, format!("{}.removed", file));
    let _ = std::fs::remove_file(file);
    reload();
    Ok(())
}
pub fn reload() {
    init();
    let all = load_all();
    let mut g = STATE.get().unwrap().lock().unwrap();
    if !all.iter().any(|x| x.id == g.now) {
        g.now = "en".into();
    }
    g.all = all;
}
