//! Lưu Ly Desktop 3.4.1 · 2026-12-30. Settings navigation and local search.
use crate::search::fold;

/// The first eleven slots are stable profile IDs. Never use their position in the sidebar as a storage key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
    Motion,
    Pointer,
    Tray,
}

pub const COUNT: usize = 14;

impl Page {
    pub const ALL: [Self; COUNT] =
        [Self::General, Self::Look, Self::Bar, Self::Home, Self::Search, Self::Alerts, Self::Keys, Self::Ai, Self::Feeds, Self::Privacy, Self::About, Self::Motion, Self::Pointer, Self::Tray];
    pub const NAV: [Self; COUNT] =
        [Self::General, Self::Bar, Self::Motion, Self::Pointer, Self::Keys, Self::Look, Self::Search, Self::Tray, Self::Home, Self::Alerts, Self::Feeds, Self::Ai, Self::Privacy, Self::About];
    pub fn index(self) -> usize {
        Self::NAV.iter().position(|p| *p == self).unwrap_or_default()
    }
}

/// Accept the shorter array written by previous releases, preserving every original slot.
pub fn scrolls<'de, D: serde::Deserializer<'de>>(de: D) -> Result<[u32; COUNT], D::Error> {
    use serde::Deserialize;
    let values = Vec::<u32>::deserialize(de)?;
    let mut slots = [0; COUNT];
    let n = COUNT.min(values.len());
    slots[..n].copy_from_slice(&values[..n]);
    Ok(slots)
}

#[derive(Default)]
pub struct Query(Vec<String>);

fn clean(text: &str) -> String {
    text.chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).map(|c| if c.is_alphanumeric() { fold(c) } else { ' ' }).collect()
}

impl Query {
    pub fn new(text: &str) -> Self {
        let text = clean(text);
        let mut words: Vec<_> = text.split_whitespace().take(16).map(str::to_owned).collect();
        if words.is_empty() && !text.is_empty() {
            words.push(String::from("\0"));
        }
        Self(words)
    }
    pub fn active(&self) -> bool {
        !self.0.is_empty()
    }
    /// Match word prefixes, including unaccented Vietnamese and joined shortcut names like WinTab.
    pub fn matches(&self, fields: &[&str]) -> bool {
        if !self.active() {
            return true;
        }
        let raw = clean(&fields.join(" "));
        let mut joined = String::new();
        self.0.iter().all(|word| {
            raw.split_whitespace().any(|w| w.starts_with(word))
                || word.len() >= 4 && {
                    if joined.is_empty() {
                        joined.extend(raw.chars().filter(|c| *c != ' '));
                    }
                    joined.contains(word)
                }
        })
    }
}

/// A short viewport compresses the gaps and then the rows. All 14 groups stay reachable.
pub fn navigation(height: f32) -> (f32, f32, f32) {
    let space = (height - 24.).max(0.);
    let brand = if space >= 458. { 44. } else { 0. };
    let group = if space >= 544. { 24. } else { 0. };
    let row = ((space - brand - 3. * group) / COUNT as f32).min(38.);
    (brand, group, row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    #[test]
    fn legacy_positions_are_read_by_id() {
        let c: Config = toml::from_str("[bar]\nsettings_tab=4\nsettings_scroll=[0,1,2,3,845,5,6,7,8,9,10]\nanimations=false").unwrap();
        assert_eq!(Page::ALL[c.bar.settings_tab as usize], Page::Search);
        assert_eq!(c.bar.settings_scroll[Page::Search as usize], 845);
        assert_eq!(c.bar.settings_scroll[Page::Motion as usize], 0);
        assert!(!c.bar.animations);
        assert_eq!(toml::from_str::<Config>(&toml::to_string(&c).unwrap()).unwrap(), c);
    }
    #[test]
    fn sidebar_and_storage_both_cover_every_page() {
        for (id, p) in Page::ALL.iter().enumerate() {
            assert_eq!(*p as usize, id);
            assert_eq!(Page::NAV[p.index()], *p);
            assert_eq!(Page::NAV.iter().filter(|&q| q == p).count(), 1);
        }
        for (i, p) in Page::NAV.iter().enumerate() {
            let j = crate::switching::cycle(p.index(), COUNT, false).unwrap();
            assert_eq!(j, (i + 1) % COUNT);
            assert_eq!(crate::switching::cycle(j, COUNT, true), Some(i));
        }
    }
    #[test]
    fn for_every_height_the_last_item_remains_visible() {
        for height in 360..=740 {
            let (b, g, row) = navigation(height as f32);
            assert!(row >= 23. && row <= 38.);
            assert!(b + 3. * g + row * (COUNT as f32) <= height as f32 - 23.9);
        }
    }
    #[test]
    fn query_supports_vietnamese_and_shortcuts() {
        for term in ["tu an", "TỰ ẨN", "a\u{302}\u{309}n tự", "an tu", "tự-ẩn"] {
            assert!(Query::new(term).matches(&["Tự ẩn dock"]));
        }
        for term in ["win tab", "WinTab", "WIN+TAB", "win + ta"] {
            assert!(Query::new(term).matches(&["Tản và gom cửa sổ", "Win + Tab"]));
        }
        assert!(Query::new("chuot").matches(&["Chuột và vuốt"]));
        assert!(Query::new("do").matches(&["Độ trong"]));
        assert!(!Query::new("tu an").matches(&["Ứng dụng toàn màn hình"]));
        assert!(!Query::new("win tab").matches(&["Alt+Tab"]));
        assert!(!Query::new("???").matches(&["Windows"]));
    }
}
