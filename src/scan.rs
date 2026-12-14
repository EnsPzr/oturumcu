//! Oturum listesini hızlıca çıkarır: her dosyanın başını (cwd, ilk istek) ve
//! sonunu (başlıklar) okur; 180 MB'lık dosyaları baştan sona taramaz.

use memchr::memmem;
use rayon::prelude::*;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const HEAD: u64 = 512 * 1024;
const TAIL: u64 = 1024 * 1024;

#[derive(Clone)]
pub struct Session {
    pub id: String,
    pub path: PathBuf,
    pub cwd: String,
    pub title: String,
    pub mtime: SystemTime,
    pub size: u64,
    /// Arama için küçük harfli birleşik metin.
    pub haystack: String,
}

pub fn scan(root: &Path, all: bool) -> Vec<Session> {
    let mut files = Vec::new();
    let Ok(dirs) = fs::read_dir(root) else {
        return Vec::new();
    };
    for d in dirs.flatten() {
        let name = d.file_name().to_string_lossy().to_string();
        if !all && is_noise_dir(&name) {
            continue;
        }
        let Ok(entries) = fs::read_dir(d.path()) else {
            continue;
        };
        for f in entries.flatten() {
            let p = f.path();
            if p.extension().is_some_and(|e| e == "jsonl") && p.is_file() {
                files.push((p, name.clone()));
            }
        }
    }
    let mut v: Vec<Session> = files
        .par_iter()
        .filter_map(|(p, dir)| scan_file(p, dir))
        .collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.mtime));
    v
}

fn is_noise_dir(name: &str) -> bool {
    name.contains("claude-mem-observer")
        || name.starts_with("-private-var-folders")
        || name.starts_with("-tmp-")
        || name.contains("-AppData-Local-Temp-")
}

fn read_range(f: &mut File, start: u64, len: u64) -> Option<Vec<u8>> {
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut buf = Vec::with_capacity(len as usize);
    f.take(len).read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn scan_file(path: &Path, dir: &str) -> Option<Session> {
    let mut f = File::open(path).ok()?;
    let meta = f.metadata().ok()?;
    let size = meta.len();
    let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let id = path.file_stem()?.to_string_lossy().to_string();

    let (head, tail) = if size <= HEAD + TAIL {
        (read_range(&mut f, 0, size)?, None)
    } else {
        (
            read_range(&mut f, 0, HEAD)?,
            Some(read_range(&mut f, size - TAIL, TAIL)?),
        )
    };

    let cwd_pat = memmem::Finder::new(b"\"cwd\":");
    let user_pat = memmem::Finder::new(b"\"type\":\"user\"");
    let ai_pat = memmem::Finder::new(b"\"type\":\"ai-title\"");
    let custom_pat = memmem::Finder::new(b"\"type\":\"custom-title\"");

    let mut cwd = String::new();
    let mut first_prompt = String::new();
    let mut ai_title = String::new();
    let mut custom_title = String::new();

    let titles = |line: &[u8], ai: &mut String, custom: &mut String| {
        if ai_pat.find(line).is_some() {
            if let Some(t) = parse(line).and_then(|v| str_of(&v, "aiTitle")) {
                *ai = t;
            }
        } else if custom_pat.find(line).is_some()
            && let Some(t) = parse(line).and_then(|v| str_of(&v, "customTitle")) {
                *custom = t;
            }
    };

    for line in head.split(|&b| b == b'\n') {
        if cwd.is_empty() && cwd_pat.find(line).is_some()
            && let Some(c) = parse(line).and_then(|v| str_of(&v, "cwd")) {
                cwd = c;
            }
        if first_prompt.is_empty() && user_pat.find(line).is_some()
            && let Some(v) = parse(line)
                && let Some(p) = prompt_text(&v) {
                    first_prompt = p;
                }
        titles(line, &mut ai_title, &mut custom_title);
    }
    if let Some(tail) = &tail {
        // İlk satır yarım olabilir; split sonucu parse edilemezse zaten atlanır.
        for line in tail.split(|&b| b == b'\n') {
            titles(line, &mut ai_title, &mut custom_title);
        }
    }

    if first_prompt.is_empty() && ai_title.is_empty() && custom_title.is_empty() {
        return None; // boş/yarım oturum
    }
    if cwd.is_empty() {
        cwd = decode_dir(dir);
    }
    let title = [custom_title, ai_title, first_line(&first_prompt)]
        .into_iter()
        .find(|s| !s.trim().is_empty())
        .unwrap_or_default();
    let haystack = format!("{} {} {} {}", title, cwd, first_prompt, id).to_lowercase();

    Some(Session {
        id,
        path: path.to_path_buf(),
        cwd,
        title,
        mtime,
        size,
        haystack,
    })
}

fn parse(line: &[u8]) -> Option<Value> {
    serde_json::from_slice(line).ok()
}

fn str_of(v: &Value, k: &str) -> Option<String> {
    v.get(k)?.as_str().map(str::to_string)
}

/// Kullanıcının gerçekten yazdığı bir istek mi? Öyleyse metnini döndürür.
fn prompt_text(v: &Value) -> Option<String> {
    if v.get("isMeta").and_then(Value::as_bool) == Some(true)
        || v.get("isSidechain").and_then(Value::as_bool) == Some(true)
    {
        return None;
    }
    let c = v.get("message")?.get("content")?;
    let s = match c {
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .find(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .and_then(|b| b.get("text")?.as_str().map(str::to_string))?,
        _ => return None,
    };
    let s = crate::convo::strip_tag(&s, "system-reminder");
    let t = s.trim();
    if t.is_empty() || t.starts_with('<') {
        return None;
    }
    Some(t.to_string())
}

fn first_line(s: &str) -> String {
    s.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string()
}

/// Klasör adından yolu kabaca geri çıkar (cwd bulunamazsa).
fn decode_dir(name: &str) -> String {
    name.replace('-', "/")
}

pub fn short_path(p: &str) -> String {
    if let Some(home) = dirs::home_dir() {
        let h = home.to_string_lossy();
        if let Some(rest) = p.strip_prefix(h.as_ref()) {
            return format!("~{rest}");
        }
    }
    p.to_string()
}
