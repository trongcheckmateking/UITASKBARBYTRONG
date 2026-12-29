// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
//! Catalog grouping, recent downloads and four-side docking geometry.
use crate::{rect, Rect};
pub const LABELS: [&str; 9] = [
    "AI",
    "Microsoft",
    "Lập trình",
    "Sáng tạo",
    "Liên lạc",
    "Giải trí",
    "Trình duyệt",
    "Công cụ",
    "Khác",
];
pub fn category(name: &str, id: &str) -> usize {
    let name = name.to_lowercase();
    let id = id.to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| name.contains(k) || id.contains(k));
    let token = |k: &str| name.split(|c: char| !c.is_alphanumeric()).any(|s| s == k);
    if has(&[
        "chatgpt",
        "openai.",
        "claude",
        "gemini",
        "copilot",
        "perplexity",
        "deepseek",
        "ollama",
        "lm studio",
        "anthropic",
        "mistral",
        "grok",
        "qwen",
        "notebooklm",
        "codex",
        "comfyui",
        "cursor ai",
    ]) || token("ai")
    {
        0
    } else if name.starts_with("microsoft ")
        || id.starts_with("microsoft.")
        || id.starts_with("microsoft_")
        || has(&[
            "microsoftoffice",
            "msedge",
            "microsoftteams",
            "onedrive",
            "outlook",
            "onenote",
            "powerpoint",
            "excel",
            "visual studio",
            "windows terminal",
            "windows security",
        ])
        || token("word")
        || token("office")
    {
        1
    } else if has(&[
        "python",
        "jetbrains",
        "pycharm",
        "android studio",
        "github",
        "git bash",
        "sublime text",
        "docker",
        "postman",
        "node.js",
        "intellij",
        "rustup",
        "eclipse",
        "vscode",
        "xampp",
        "cursor",
    ]) {
        2
    } else if has(&[
        "adobe",
        "photoshop",
        "illustrator",
        "figma",
        "canva",
        "capcut",
        "lightroom",
        "blender",
        "davinci resolve",
        "affinity",
        "krita",
        "inkscape",
        "gimp",
        "obs studio",
    ]) {
        3
    } else if has(&[
        "telegram",
        "zalo",
        "discord",
        "slack",
        "wechat",
        "whatsapp",
        "messenger",
        "zoom",
        "viber",
        "thunderbird",
    ]) {
        4
    } else if has(&[
        "steam",
        "spotify",
        "netflix",
        "epic games",
        "riot games",
        "vlc",
        "youtube",
        "music",
        "xbox",
        "mpv",
        "game",
    ]) {
        5
    } else if has(&[
        "chrome",
        "firefox",
        "brave",
        "opera",
        "cốc cốc",
        "vivaldi",
        "browser",
    ]) {
        6
    } else if has(&[
        "windows",
        "terminal",
        "7-zip",
        "winrar",
        "notepad",
        "calculator",
        "power toys",
        "powertoys",
        "uninstall",
        "control panel",
        "settings",
        "snipping",
        "task manager",
        "explorer",
        "paint",
        "tệp",
        "cài đặt",
        "máy tính",
    ]) {
        7
    } else {
        8
    }
}
pub fn catalog<'a>(apps: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<Vec<String>> {
    let mut groups = vec![Vec::new(); LABELS.len()];
    for (name, id) in apps {
        groups[category(name, id)].push(id.to_owned());
    }
    groups
}
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub bytes: u64,
    pub stamp: u64,
}
pub fn scan(dir: &std::path::Path) -> std::io::Result<Shelf> {
    use std::time::UNIX_EPOCH;
    let mut list = Shelf::default();
    for entry in std::fs::read_dir(dir)?.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let lower = name.to_lowercase();
        if lower == "desktop.ini"
            || lower == "thumbs.db"
            || lower.starts_with(['.', '~'])
            || [
                ".tmp",
                ".crdownload",
                ".part",
                ".download",
                ".opdownload",
                ".partial",
                ".filepart",
                ".aria2",
            ]
            .iter()
            .any(|e| lower.ends_with(e))
        {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            // Do not surface hidden, system or reparse-point entries.
            if meta.file_attributes() & (0x2 | 0x4 | 0x400) != 0 { continue; }
        }
        if !meta.file_type().is_file() {
            continue;
        }
        let Some(path) = entry.path().to_str().map(str::to_owned) else {
            continue;
        };
        let stamp = meta
            .modified()
            .into_iter()
            .chain(meta.created())
            .max()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |t| t.as_millis() as u64);
        let file = FileEntry {
            path,
            name,
            bytes: meta.len(),
            stamp,
        };
        list.add(file);
    }
    Ok(list)
}
pub fn size(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1048576 {
        format!("{:.0} KB", n as f64 / 1024.)
    } else if n < 1073741824 {
        format!("{:.1} MB", n as f64 / 1048576.)
    } else {
        format!("{:.1} GB", n as f64 / 1073741824.)
    }
}
/// 0 bottom, 1 top, 2 left, 3 right. The same reference frame is used for dragging and snapping.
pub fn snap(x: f32, y: f32, w: f32, h: f32) -> (u8, u8) {
    let (x, y) = (x.clamp(0., w.max(1.)), y.clamp(0., h.max(1.)));
    let distances = [h - y, y, x, w - x];
    let side = (0..4)
        .min_by(|a, b| distances[*a].total_cmp(&distances[*b]))
        .unwrap();
    let t = if side < 2 {
        x / w.max(1.)
    } else {
        y / h.max(1.)
    };
    (
        side as u8,
        if t < 0.30 {
            1
        } else if t > 0.70 {
            2
        } else {
            0
        },
    )
}
pub fn rail(w: f32, h: f32, side: u8, align: u8, count: usize) -> Rect {
    let size = (count as f32 * 46. + 32.).min((h - 16.).max(1.));
    let y = match align {
        1 => 8.,
        2 => h - 8. - size,
        _ => (h - size) * 0.5,
    };
    rect(if side == 2 { 8. } else { w - 62. }, y.round(), 54., size)
}
pub fn beside(w: f32, h: f32, side: u8, anchor: Rect, size: (f32, f32)) -> Rect {
    let width = size.0.min((w - 88.).max(1.));
    let height = size.1.min((h - 16.).max(1.));
    rect(
        if side == 2 { 76. } else { w - 76. - width },
        (anchor.cy() - height * 0.5).clamp(8., (h - height - 8.).max(8.)),
        width,
        height,
    )
}

/// One pass over the redirected Downloads folder. Each tab has its own
/// bounded top eight so e.g. nine images never push out the newest PDF.
#[derive(Default)]
pub struct Shelf {
    slots: [Vec<FileEntry>; 4],
}
impl Shelf {
    pub fn tab(&self, i: usize) -> &[FileEntry] {
        self.slots.get(i).unwrap_or(&self.slots[0])
    }
    pub fn add(&mut self, entry: FileEntry) {
        let group = file_group(&entry.name);
        if group != 0 {
            insert_latest(&mut self.slots[group], &entry);
        }
        insert_latest(&mut self.slots[0], &entry);
    }
}
fn insert_latest(list: &mut Vec<FileEntry>, entry: &FileEntry) {
    let pos = list.partition_point(|f| {
        f.stamp > entry.stamp || (f.stamp == entry.stamp && f.name < entry.name)
    });
    if pos < 8 {
        list.insert(pos, entry.clone());
        list.truncate(8);
    }
}
pub fn file_group(name: &str) -> usize {
    let ext = name.rsplit_once('.').map_or("", |(_, suffix)| suffix);
    match ext.to_ascii_lowercase().as_str() {
        "doc" | "docx" | "pdf" | "ppt" | "pptx" | "xls" | "xlsx" | "txt" | "md" | "csv"
        | "rtf" | "odt" | "epub" | "ods" | "odp" => 1,
        "png" | "jpg" | "jpeg" | "heic" | "webp" | "avif" | "gif" | "svg" | "bmp" | "tiff"
        | "tif" | "ico" | "raw" | "dng" => 2,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" | "tgz" | "zst" => 3,
        _ => 0,
    }
}
pub fn recent(dir: &std::path::Path) -> std::io::Result<Vec<FileEntry>> {
    Ok(scan(dir)?.slots.into_iter().next().unwrap_or_default())
}

/// The last three catalogued foreground apps never leave memory.
#[derive(Default)]
pub struct Resume {
    ids: Vec<String>,
}
impl Resume {
    pub fn items(&self) -> &[String] { &self.ids }
    pub fn forget(&mut self) { self.ids.clear(); }
    pub fn prune(&mut self, keep: impl Fn(&str) -> bool) { self.ids.retain(|id|keep(id)); }
    pub fn visit(&mut self, id: &str, enabled: bool, known: impl FnOnce(&str) -> bool) {
        if !enabled { return self.forget(); }
        if id.is_empty() || self.ids.first().is_some_and(|old|old==id) || !known(id) { return; }
        self.ids.retain(|old|old!=id);
        self.ids.insert(0,id.to_owned());
        self.ids.truncate(3);
    }
}

pub fn memory_fraction(used:u64,total:u64)->f32{
    if total==0 {0.} else {used.min(total) as f32 / total as f32}
}

/// The additional button never competes with primary controls on short docks.
pub fn show_pulse(b:&crate::config::Bar,w:f32,h:f32)->bool{
    b.windows_buttons && b.show_pulse && if b.rail>=2 {h>=650.} else {w>=1280.}
}
pub fn history(samples:&std::collections::VecDeque<f32>)->[f32;60]{
    let mut data=[0.;60];
    for (i,s) in samples.iter().rev().take(60).enumerate(){
        data[59-i]=if s.is_finite(){s.clamp(0.,1.)}else{0.};
    }
    data
}
