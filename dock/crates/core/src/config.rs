// Lưu Ly Desktop 3.6.2 build 1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.2 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.1 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid, Clear });
choice!(Refraction { Soft, Off, Strong });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// Clear tint and specular edges on every transparent surface.
    pub liquid: bool,
    pub refraction: Refraction,
    /// None retains the earlier Clear/Live choice and three-level lens setting.
    pub glass_blur: Option<u8>,
    pub lens_strength: Option<u8>,
    pub night: bool,
    pub warmth: u8,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub native_start: bool,
    pub show_downloads: bool,
    pub show_pulse: bool,
    pub resume_apps: bool,
    pub dock_align: u8,
    pub rail:u8,
    // 3.6.0 always persisted side_grid=true, even with an untouched profile.
    // A wide dock now requires an explicit choice. Preserve the other settings.
    #[serde(rename = "wide_side_dock")]
    pub side_grid: bool,
    pub move_dock:bool,
    pub group_catalog:bool,
    pub settings_tab:u8,
    #[serde(deserialize_with = "crate::settings::scrolls")]
    pub settings_scroll: [u32; crate::settings::COUNT],
    pub large_preview:bool,
    pub fold_panels:bool,
    pub spread_windows:bool,
    pub switch_lens:bool,
    pub tab_slide:bool,
    pub space_depth:bool,
    pub scrub_windows:bool,
    pub fullscreen_hide:bool,
    pub download_popup:bool,
    pub navigate: bool,
    pub external_open: bool,
    pub external_minimize: bool,
    pub external_close: bool,
    pub external_live: bool,
    pub start_groups: BTreeMap<String,u8>,
    pub group_picker: bool,
    pub large_lens: bool,
    pub windows_buttons: bool,
    pub windows_status: bool,
    pub show_start: bool,
    pub show_search: bool,
    pub show_tasks: bool,
    pub show_widgets: bool,
    pub show_home: bool,
    pub show_tray: bool,
    pub show_language: bool,
    pub show_network: bool,
    pub show_sound: bool,
    pub show_battery: bool,
    pub show_time: bool,
    pub show_bell: bool,
    pub show_desktop: bool,
    pub wheel_volume: bool,
    pub wheel_guard: bool,
    pub scroll_apps: bool,
    pub horizontal_apps: bool,
    pub touchpad: bool,
    pub reorder: bool,
    pub file_hover: bool,
    pub middle_enabled: bool,
    pub animations: bool,
    pub bounce_icons: bool,
    pub window_hover: bool,
    pub window_count: bool,
    pub show_date: bool,
    pub show_pins: bool,
    pub slow_hover: bool,
    pub hover_lift: bool,
    pub press_effect: bool,
    pub entry_wave: bool,
    pub light_effect: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: false,
        }
    }
}
impl Look {
    pub fn clarity(&self) -> u8 {
        (((0.95 - self.tint) / 0.65).clamp(0.,1.)*100.).round() as u8
    }
    pub fn blur(&self) -> u8 {
        if self.glass == Glass::Clear { 0 } else { self.glass_blur.unwrap_or(40).min(100) }
    }
    pub fn lens(&self) -> u8 {
        self.lens_strength.unwrap_or(match self.refraction {
            Refraction::Off => 0, Refraction::Soft => 32, Refraction::Strong => 76,
        }).min(100)
    }
    pub fn set_blur(&mut self, value: u8) {
        self.glass_blur=Some(value.min(100));
        if matches!(self.glass, Glass::Live | Glass::Clear) {
            self.glass=if value==0 { Glass::Clear } else { Glass::Live };
        }
    }
    pub fn direct(&mut self) {
        self.glass=if self.glass_blur==Some(0) { Glass::Clear } else { Glass::Live };
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            liquid: false,
            refraction: Refraction::Soft,
            glass_blur: None,
            lens_strength: None,
            night: false,
            warmth: 2,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            native_start: false,
            show_downloads: true, show_pulse:true, resume_apps:true, dock_align: 0,
            rail:0,side_grid:false,move_dock:true,group_catalog:true,settings_tab:0,settings_scroll:[0;crate::settings::COUNT],large_preview:true,fold_panels:true,spread_windows:true,switch_lens:true,tab_slide:true,space_depth:true,scrub_windows:true,fullscreen_hide:true,download_popup:true, navigate: true,
            external_open:false,external_minimize:false,external_close:false,external_live:false,
            start_groups: BTreeMap::new(),
            group_picker: true,
            large_lens: true,
            windows_buttons: true,
            windows_status: true,
            show_start: true,
            show_search: true,
            show_tasks: true,
            show_widgets: true,
            show_home: true,
            show_tray: true,
            show_language: true,
            show_network: true,
            show_sound: true,
            show_battery: true,
            show_time: true,
            show_bell: true,
            show_desktop: true,
            wheel_volume: true,
            wheel_guard: false,
            scroll_apps: false,
            horizontal_apps: true,
            touchpad: false,
            reorder: true,
            file_hover: true,
            middle_enabled: true,
            animations: true,
            bounce_icons: true,
            window_hover: true,
            window_count: true,
            show_date: true,
            show_pins: true,
            slow_hover: false,
            hover_lift: true,
            press_effect: true,
            entry_wave: true,
            light_effect: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        if !matches!(self.bar.rail,2|3){self.bar.rail=0;}
        if self.bar.settings_tab as usize >= crate::settings::COUNT{self.bar.settings_tab=0;}
        self.general.updates = false; // The original updater cannot replace a fork.
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.warmth = self.look.warmth.clamp(1, 3);
        self.look.glass_blur = self.look.glass_blur.map(|x|x.min(100));
        self.look.lens_strength = self.look.lens_strength.map(|x|x.min(100));
        if self.look.glass==Glass::Clear { self.look.glass_blur=Some(0); }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;
    #[test]
    fn old_profiles_keep_their_appearance_and_liquid_round_trips() {
        let mut c: Config = toml::from_str("[look]\nglass = 'wallpaper'\ntint = 0.52").unwrap();
        assert!(!c.look.liquid);
        assert_eq!(c.look.refraction, Refraction::Soft);
        for value in Refraction::ALL {
            c.look.refraction = *value;
            let copy: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
            assert_eq!(copy.look.refraction, *value);
        }
        c.look.liquid = true;
        let saved: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert!(saved.look.liquid);
        assert_eq!((saved.look.glass, saved.look.tint), (Glass::Wallpaper, 0.52));
    }
}

#[cfg(test)]
mod clear_tests {
    use super::*;
    #[test]
    fn independent_background_modes_survive_restart() {
        for (key, mode) in [("live",Glass::Live),("solid",Glass::Solid),("wallpaper",Glass::Wallpaper),("clear",Glass::Clear)] {
            let c=Config::parse(&format!("[look]\nglass = \"{key}\"\ntint=0.43\nliquid=true\nrefraction=\"strong\"\n"));
            assert_eq!(c.look.glass,mode);
            let saved=Config::parse(&toml::to_string(&c).unwrap());
            assert_eq!(saved.look.glass,mode);
            assert_eq!(saved.look.refraction,Refraction::Strong);
        }
    }
}

#[cfg(test)]
mod glass_slider_tests {
    use super::*;
    #[test]
    fn migrate_and_preserve_independent_sliders() {
        let mut c=Config::parse("[look]\nglass=\"clear\"\nliquid=true\nrefraction=\"off\"\n");
        assert_eq!((c.look.blur(), c.look.lens()), (0,0));
        for pc in 0..=100u8 {
            c.look.tint=0.95-0.65*(pc as f32/100.);
            c.look.set_blur(pc);
            c.look.lens_strength=Some(100-pc);
            let live=c.look.glass;
            assert_eq!(live, if pc==0 { Glass::Clear } else { Glass::Live });
            c.look.glass=Glass::Wallpaper;
            assert_eq!(c.look.blur(),pc);
            c.look.glass=Glass::Solid;
            let mut s=Config::parse(&toml::to_string(&c).unwrap());
            s.look.direct();
            assert_eq!((s.look.clarity(),s.look.blur(),s.look.lens()),(pc,pc,100-pc));
            assert_eq!(s.look.glass,live);
            c=s;
        }
        let c=Config::parse("[look]\nglass=\"live\"\nglass_blur=172\nlens_strength=155\n");
        assert_eq!((c.look.blur(),c.look.lens()),(100,100));
    }
}
