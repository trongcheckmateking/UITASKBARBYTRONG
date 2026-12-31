// Lưu Ly Desktop 3.6.2 build 1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.2 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.1 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-29. See LUULY.md.
// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

const DESKTOP_VERSION: &str = "3.6.2";
pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, ll("Cài đặt nhanh", "Quick settings")),
        Page::Motion => (g::PLAY, ll("Hiệu ứng", "Motion")),
        Page::Pointer => ('\u{E962}', ll("Chuột và touchpad", "Mouse & touchpad")),
        Page::Tray => (g::CLOCK, ll("Khay hệ thống", "System tray")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, ll("Thanh tác vụ", "Taskbar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let compact = a.w < 640.;
    let tight = a.w < 790.;
    let query = ui.st.draft(Field::SettingsQuery).trim();
    let searching = !query.is_empty();
    let (brand, group, row) = smooth_core::settings::navigation(a.h);
    let mut nav = a
        .cut_left(if compact {
            60.
        } else if tight {
            188.
        } else {
            NAV
        })
        .inset(if compact { 8. } else { 12. }, 12.);
    if brand > 0. {
        let mut top = nav.cut_top(brand).inset(10., 0.);
        mark(ui, top.cut_left(22.).center(21., 21.));
        if !compact {
            top.cut_left(10.);
            ui.text("Lưu Ly", top, 17., 600, c.text);
            ui.right(DESKTOP_VERSION, top, 11., 500, c.faint);
        }
    }
    for (index, x) in Page::NAV.into_iter().enumerate() {
        if group > 0. && matches!(index, 0 | 5 | 10) {
            let label = match index {
                0 => ll("ĐIỀU KHIỂN", "CONTROLS"),
                5 => ll("CÁ NHÂN HÓA", "PERSONALIZE"),
                _ => ll("HỆ THỐNG", "SYSTEM"),
            };
            let title = nav.cut_top(group).inset(10., 0.);
            if compact {
                ui.p.fill(rect(title.x, title.cy(), title.w, 1.), 0., c.line);
            } else {
                ui.text(label, title, 10.5, 600, c.faint);
            }
        }
        let r = nav.cut_top(row).inset(0., 1.5);
        let on = x == p && !searching;
        let (gl, name) = page(x);
        if on {
            ui.p.fill(r, 11., c.accent.alpha(0.13));
            ui.out.ring = Some((r, 11.));
        }
        let spot = ui.spot(r, name, 11., Act::Open(What::Settings(x)));
        spot.role = Role::Radio(on);
        if compact || tight {
            spot.tip = Some(name.to_owned());
        }
        let mut q = r.inset(11., 0.);
        let icon = if compact { r.center(18., 18.) } else { q.cut_left(18.) };
        ui.p.icon(gl, icon, 15., if on { c.accent } else { c.dim });
        if !compact {
            q.cut_left(if tight { 7. } else { 10. });
            ui.text(name, q, if tight { 12. } else { 13. }, if on { 600 } else { 400 }, if on { c.accent } else { c.text });
        }
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 10., r.cy(), 3., c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16., 1., a.h - 32.), 0., c.line);
    let mut a = a.inset(if tight { 14. } else { 24. }, 14.);
    let mut head = a.cut_top(44.);
    ui.icon_button(head.cut_right(34.).center(32., 32.), g::CLOSE, tr("Close"), Act::Close);
    head.cut_right(8.);
    let width = if head.w < 348. { head.w } else { (head.w * 0.49).clamp(184., 266.) };
    let mut search = head.cut_right(width).inset(0., 3.);
    if searching {
        ui.icon_button(search.cut_right(34.).center(30., 30.), g::BACK, ll("Xóa tìm kiếm", "Clear search"), Act::ClearSettingsQuery);
        search.cut_right(3.);
    }
    let hint = if search.w > 212. { ll("Tìm cài đặt      Ctrl + F", "Find a setting     Ctrl + F") } else { ll("Tìm cài đặt", "Find settings") };
    ui.field(search, Field::SettingsQuery, hint, Some(g::SEARCH), 13.);
    if head.w > 0. {
        let title = if searching { ll("Kết quả", "Results") } else { page(p).1 };
        ui.text(title, head.inset(2., 0.), if tight { 17. } else { 20. }, 600, c.text);
    }
    a.cut_top(4.);
    let h = layout(ui, p, rect(0., 0., a.w, 1e5), true);
    ui.out.body = Some((a, h + 12.));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    layout(ui, p, a, false);
}

/// Both passes build the very same controls, including inside the filtered list.
fn layout(ui: &mut Ui, p: Page, a: Rect, dry: bool) -> f32 {
    let query = smooth_core::settings::Query::new(ui.st.draft(Field::SettingsQuery).trim());
    let mut list = List { ui, a, dry, query, source: p, section_name: String::new(), heading: false, count: 0 };
    if list.query.active() {
        for source in Page::NAV {
            if source == Page::About {
                continue;
            }
            list.source = source;
            list.heading = true;
            list.section_name.clear();
            rows(&mut list, source);
        }
        if list.count == 0 {
            let slot = list.a.cut_top(150.);
            if !dry {
                list.ui.p.icon(g::SEARCH, rect(slot.cx() - 14., slot.y + 26., 28., 28.), 25., list.ui.c.dim);
                list.ui.center(ll("Không tìm thấy cài đặt", "No settings found"), rect(slot.x, slot.y + 60., slot.w, 26.), 15., 600, list.ui.c.text);
                list.ui.center(ll("Thử “tự ẩn”, “chuột” hoặc “Win Tab”", "Try “hide”, “mouse” or “Win Tab”"), rect(slot.x, slot.y + 90., slot.w, 22.), 13., 400, list.ui.c.dim);
            }
        }
    } else {
        rows(&mut list, p);
    }
    a.h - list.a.h
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    query: smooth_core::settings::Query,
    source: Page,
    section_name: String,
    heading: bool,
    count: usize,
}

type Pick<'x> = (&'x str, bool, Change);
impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        if self.query.active() {
            self.section_name.clear();
            self.section_name.push_str(s);
            return;
        }
        self.heading(s);
    }
    fn heading(&mut self, s: &str) {
        self.a.cut_top(if self.count > 0 { 10. } else { 2. });
        let r = self.a.cut_top(27.);
        if !self.dry {
            self.ui.text(s, r.inset(4., 0.), 12.5, 600, self.ui.c.dim);
        }
    }
    fn include(&mut self, title: &str, sub: &str) -> bool {
        if !self.query.active() {
            return true;
        }
        let (_, name) = page(self.source);
        let aliases = match self.source {
            Page::Pointer => "mouse chuột touchpad trackpad gestures cử chỉ",
            Page::Motion => "animation motion hoạt ảnh hiệu ứng chuyển động",
            Page::Bar => "taskbar thanh tác vụ dock",
            Page::Tray => "tray khay hệ thống",
            Page::Look => "appearance giao diện",
            Page::Keys => "shortcut phím tắt",
            _ => "",
        };
        let extra = if title == ll("Tự ẩn dock", "Auto-hide dock") {
            "tự động ẩn thanh tác vụ autohide taskbar"
        } else if title == ll("Ẩn khi toàn màn hình", "Hide in fullscreen") {
            "fullscreen full screen toàn màn hình"
        } else if title == ll("Vị trí dock", "Dock position") {
            "cạnh trên dưới trái phải position top bottom left right"
        } else {
            ""
        };
        if !self.query.matches(&[title, sub, name, &self.section_name, aliases, extra]) {
            return false;
        }
        if self.heading {
            self.heading(name);
            self.heading = false;
        }
        true
    }
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        if !self.include(title, sub) {
            return None;
        }
        self.count += 1;
        let available = self.a.w - 2. * ROW_PAD;
        let stacked = ctl > 50. && available - ctl < 158.;
        let base = if sub.is_empty() { 50. } else { 62. };
        let r = self.a.cut_top(base + if stacked { 40. } else { 0. }).inset(0., 3.);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.);
        let w = if stacked { available } else { (available - ctl - 12.).max(0.) };
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, base - 6.), 13.5, 500, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 8., w, 20.), 13.5, 500, c.text);
            self.ui.text(sub, rect(q.x, q.y + 28., w, 18.), 12., 400, c.dim);
        }
        Some(if stacked { rect(r.x, r.bottom() - 45., r.w, 38.) } else { r })
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let available = self.a.w - 2.0 * ROW_PAD;
        let w = (w * items.len() as f32).min(if available < 466. { available } else { available * 0.64 });
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = (self.ui.p.measure(label, 13.0, 600) + 32.0).min(self.a.w - 2. * ROW_PAD);
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * if self.a.w < 400. { 0.75 } else { 0.42 };
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        if self.query.active() {
            return;
        }
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(ll("Hiển thị và vị trí", "Visibility and position"));
            dock_position(l, cfg);
            l.section(ll("Khởi động", "Startup"));
            l.switch(ll("Khởi động cùng Windows", "Start with Windows"), ll("Chạy nền khi đăng nhập", "Start in the background when you sign in"), st.autostart, Act::Autostart(!st.autostart));
            l.section(ll("Thanh tác vụ Windows", "Windows taskbar"));
            l.toggle(tr("Replace the taskbar"), ll("Ẩn thanh Windows sau khi áp dụng dock", "Hide the Windows taskbar when the dock is applied"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
        }
        Page::Bar => {
            l.section(ll("Bố cục và biểu tượng", "Layout and icons"));
            l.pick(ll("Căn dock","Alignment"),"",picks!(cfg.bar.dock_align,bar.dock_align; (if cfg.bar.rail>=2{tr("Top")}else{ll("Trái","Left")})=>1u8,ll("Giữa","Center")=>0u8,(if cfg.bar.rail>=2{tr("Bottom")}else{ll("Phải","Right")})=>2u8));
            l.toggle(ll("Dock dọc hai cột", "Two-column side dock"), ll("Tắt để dùng một cột ở cạnh trái và phải", "Off keeps a single column on either side"), cfg.bar.side_grid, |c| c.bar.side_grid ^= true);
            l.toggle(ll("Kéo dock sang cạnh khác", "Drag dock to an edge"), ll("Giữ và kéo vạch nhỏ trên dock", "Drag the small grip"), cfg.bar.move_dock, |c| c.bar.move_dock ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let span = q.w.min(198.);
                let slider = rect(q.right() - span, q.cy() - 14.0, (span - 66.).max(1.), 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            l.toggle(ll("Đếm cửa sổ", "Window counts"), "", cfg.bar.window_count, |c| c.bar.window_count ^= true);
            l.section(ll("Nút và nhóm", "Buttons and groups"));
            l.toggle(ll("Nút Start", "Start button"), "", cfg.bar.show_start, |c| c.bar.show_start ^= true);
            l.toggle(ll("Start của Windows", "Windows Start menu"), "Ctrl + Esc", cfg.bar.native_start, |c| c.bar.native_start ^= true);
            l.toggle(ll("Nhóm phím tắt", "Shortcut group"), ll("Tìm kiếm, Tổng quan, Widgets và Tải xuống", "Search, Overview, Widgets and Downloads"), cfg.bar.windows_buttons, |c| {
                c.bar.windows_buttons ^= true
            });
            l.toggle(ll("Tìm kiếm", "Search"), "", cfg.bar.show_search, |c| c.bar.show_search ^= true);
            l.toggle(ll("Xem tác vụ", "Task View"), "", cfg.bar.show_tasks, |c| c.bar.show_tasks ^= true);
            l.toggle(ll("Widgets", "Widgets"), "", cfg.bar.show_widgets, |c| c.bar.show_widgets ^= true);
            l.toggle(ll("Tải xuống", "Downloads"), "", cfg.bar.show_downloads, |c| c.bar.show_downloads ^= true);
            l.toggle(ll("Tệp tải xuống gần đây", "Recent downloads"), ll("Tắt để mở thẳng thư mục", "Turn off to open the folder"), cfg.bar.download_popup, |c| {
                c.bar.download_popup ^= true
            });
            l.toggle(ll("Nút Hiệu năng", "Performance button"), ll("CPU, RAM và mạng trên dock đủ chỗ", "CPU, RAM and network when space allows"), cfg.bar.show_pulse, |c| {
                c.bar.show_pulse ^= true
            });
            l.toggle(ll("Lời chào và tiện ích", "Home and media"), "", cfg.bar.show_home, |c| c.bar.show_home ^= true);
            l.toggle(ll("Hiện màn hình nền", "Show desktop"), "", cfg.bar.show_desktop && cfg.bar.order.contains(&Island::ShowDesktop), |c| {
                if !c.bar.order.contains(&Island::ShowDesktop) {
                    c.bar.order.push(Island::ShowDesktop);
                    c.bar.show_desktop = true;
                } else {
                    c.bar.show_desktop ^= true;
                }
            });
            l.section(ll("Màn hình và không gian", "Displays and workspace"));

            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Tray => {
            l.section(ll("Biểu tượng và đồng hồ", "Icons and clock"));
            l.toggle(ll("Phím tắt khay", "Tray shortcut group"), "⌃   ·   ⌨   ·   Win + N", cfg.bar.windows_status, |c| c.bar.windows_status ^= true);
            l.toggle(ll("Mũi tên khay", "Tray arrow"), "", cfg.bar.show_tray, |c| c.bar.show_tray ^= true);
            l.toggle(ll("Bàn phím", "Input language"), "", cfg.bar.show_language, |c| c.bar.show_language ^= true);
            l.toggle(ll("Chuông thông báo", "Notification bell"), "", cfg.bar.show_bell, |c| c.bar.show_bell ^= true);
            l.toggle(ll("Biểu tượng mạng", "Network icon"), "", cfg.bar.show_network, |c| c.bar.show_network ^= true);
            l.toggle(ll("Âm lượng", "Volume"), "", cfg.bar.show_sound, |c| c.bar.show_sound ^= true);
            l.toggle(ll("Pin", "Battery"), "", cfg.bar.show_battery, |c| c.bar.show_battery ^= true);
            l.toggle(ll("Biểu tượng khay ghim", "Pinned tray icons"), "", cfg.bar.show_pins, |c| c.bar.show_pins ^= true);
            l.toggle(ll("Ngày", "Date"), "", cfg.bar.show_date, |c| c.bar.show_date ^= true);
            l.toggle(ll("Giờ", "Time"), "", cfg.bar.show_time, |c| c.bar.show_time ^= true);
            l.section(ll("Tiện ích trên dock", "Dock widgets"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray && *i != Island::ShowDesktop) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
        }
        Page::Pointer => {
            l.section(ll("Vuốt và cuộn", "Gestures and scrolling"));
            l.toggle(ll("Vuốt ngang và nút Back", "Swipe and Back"), "Start · Search · Win + Tab", cfg.bar.navigate, |c| c.bar.navigate ^= true);
            l.toggle(ll("Chế độ touchpad", "Touchpad mode"), ll("Giảm đổi nhầm cửa sổ khi vuốt", "Reduce accidental switching while swiping"), cfg.bar.touchpad, |c| {
                c.bar.touchpad ^= true
            });
            l.toggle(ll("Cuộn trên loa", "Scroll for volume"), "", cfg.bar.wheel_volume, |c| c.bar.wheel_volume ^= true);
            l.toggle(ll("Cần Ctrl để chỉnh âm", "Require Ctrl for volume"), "Ctrl + scroll", cfg.bar.wheel_guard, |c| c.bar.wheel_guard ^= true);
            l.toggle(ll("Cuộn dọc đổi cửa sổ", "Vertical window scroll"), "", cfg.bar.scroll_apps, |c| c.bar.scroll_apps ^= true);
            l.toggle(ll("Vuốt ngang đổi cửa sổ", "Horizontal window scroll"), "", cfg.bar.horizontal_apps, |c| c.bar.horizontal_apps ^= true);
            l.section(ll("Xem trước và kéo thả", "Preview and drag"));
            previews(l, cfg);
            l.toggle(ll("Bản xem trước lớn", "Large previews"), "", cfg.bar.large_preview, |c| c.bar.large_preview ^= true);
            l.toggle(ll("Kéo để sắp xếp", "Reorder by dragging"), "", cfg.bar.reorder, |c| c.bar.reorder ^= true);
            l.toggle(ll("Giữ tệp để mở cửa sổ", "Show window on file hover"), "", cfg.bar.file_hover, |c| c.bar.file_hover ^= true);
            l.toggle(ll("Chờ lâu hơn khi rê", "Longer hover delay"), "", cfg.bar.slow_hover, |c| c.bar.slow_hover ^= true);
            l.section(ll("Nhấp chuột", "Clicks"));
            l.toggle(ll("Dùng chuột giữa", "Enable middle-click"), "", cfg.bar.middle_enabled, |c| c.bar.middle_enabled ^= true);
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            l.toggle(ll("Chọn nhóm cửa sổ", "Group on click"), "Ctrl + click", cfg.bar.group_picker, |c| c.bar.group_picker ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            let hint = if st.look.transparency {
                ll("Kính mờ giúp chữ dễ đọc hơn", "Frosted glass keeps text readable")
            } else {
                ll("Bật hiệu ứng trong suốt trong Windows để dùng kính", "Enable transparency effects in Windows")
            };
            if !st.look.transparency {
                l.button(ll("Kính đang bị tắt", "Transparency is off"), ll("Hiệu ứng trong suốt của Windows", "Windows transparency effects"),
                    ll("Mở tùy chọn", "Open settings"), Act::Url("ms-settings:colors".into()));
            }
            l.toggle("Liquid Glass", hint, cfg.look.liquid && cfg.look.glass != Glass::Solid, |c| {
                c.look.liquid = !c.look.liquid || c.look.glass == Glass::Solid;
                if c.look.liquid {
                    if c.look.glass == Glass::Solid {
                        c.look.glass = Glass::Live;
                        c.look.tint = 0.55;
                    }
                    if c.look.refraction == Refraction::Off { c.look.refraction = Refraction::Strong; }
                }
            });
            if cfg.look.liquid && cfg.look.glass != Glass::Solid {
                l.pick(ll("Khúc xạ", "Refraction"), ll("Uốn nền dọc viền kính", "Bend the background along the rim"),
                    picks!(cfg.look.refraction, look.refraction; ll("Tắt","Off") => Refraction::Off, ll("Nhẹ","Soft") => Refraction::Soft, ll("Rõ","Strong") => Refraction::Strong));
            }
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                ll("Trong giữ dock trong suốt, cài đặt vẫn mờ", "Clear keeps settings frosted"),
                &[
                    (ll("Trong", "Clear"), cfg.look.glass == Glass::Clear, Rc::new(|c| {
                        c.look.glass = Glass::Clear;
                        c.look.liquid = true;
                        c.look.tint = c.look.tint.min(0.43);
                    })),
                    (ll("Mờ", "Blur"), cfg.look.glass == Glass::Live, Rc::new(|c| { c.look.glass = Glass::Live; c.look.tint = c.look.tint.max(0.55); })),
                    (ll("Ảnh nền", "Image"), cfg.look.glass == Glass::Wallpaper, Rc::new(|c| c.look.glass = Glass::Wallpaper)),
                    (ll("Đặc", "Solid"), cfg.look.glass == Glass::Solid, Rc::new(|c| {
                        c.look.glass = Glass::Solid;
                        c.look.liquid = false;
                    })),
                ],
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let w = q.w.min(220.);
                let r = rect(q.right() - w, q.cy() - 15.0, w, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.section(ll("Màu màn hình", "Screen colour"));
            l.toggle(tr("Night light"), ll("Lớp màu ấm của Lưu Ly", "Warm screen tint by Lưu Ly"),
                cfg.look.night, |c| c.look.night ^= true);
            l.pick(ll("Độ ấm", "Warmth"), "", picks!(cfg.look.warmth, look.warmth;
                ll("Nhẹ","Low") => 1, ll("Vừa","Medium") => 2, ll("Đậm","High") => 3));
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(ll("Nội dung", "Content"));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            l.section(tr("Basics"));
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
        }
        Page::Motion => {
            l.section(ll("Hoạt ảnh của Lưu Ly", "Lưu Ly animations"));
            master(l, cfg);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            } else if !cfg.bar.animations {
                l.note(ll("Hiệu ứng đang tắt. Các lựa chọn bên dưới vẫn được lưu.", "Animations are off. The choices below are still saved."));
            }
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(
                ll("Bung và thu bảng", "Expand and fold panels"),
                ll("Start, nhóm, Tải xuống và bản xem trước", "Start, groups, downloads and previews"),
                cfg.bar.fold_panels,
                |c| c.bar.fold_panels ^= true,
            );
            l.section(ll("Chuyển cửa sổ và tab", "Windows and tabs"));
            l.toggle(ll("Thu và bung cửa sổ", "Spread and gather windows"), "Win + Tab", cfg.bar.spread_windows, |c| c.bar.spread_windows ^= true);
            l.toggle(ll("Phóng biểu tượng đang chọn", "Enlarge selected icon"), "Alt + Tab  ·  Win + Tab", cfg.bar.switch_lens, |c| c.bar.switch_lens ^= true);
            l.toggle(ll("Vuốt theo ngón tay", "Follow touchpad swipe"), ll("Vuốt ngắn để hủy trong Tổng quan", "Short swipe cancels in Overview"), cfg.bar.scrub_windows, |c| {
                c.bar.scrub_windows ^= true
            });
            l.toggle(ll("Trượt giữa các tab", "Slide between tabs"), ll("Ctrl + Tab trong Lưu Ly", "Ctrl + Tab in Lưu Ly"), cfg.bar.tab_slide, |c| c.bar.tab_slide ^= true);
            l.toggle(ll("Chiều sâu khi đổi màn hình ảo", "Desktop depth"), "Win + Ctrl + ← / →", cfg.bar.space_depth, |c| c.bar.space_depth ^= true);
            l.section(ll("Biểu tượng và dock", "Icons and dock"));
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(ll("Tăng mức phóng đại", "Wide magnification"), "", cfg.bar.large_lens, |c| c.bar.large_lens ^= true);
            l.toggle(ll("Biểu tượng nảy", "Bounce on open"), "", cfg.bar.bounce_icons, |c| c.bar.bounce_icons ^= true);
            l.toggle(ll("Nâng khi rê", "Lift on hover"), "", cfg.bar.hover_lift, |c| c.bar.hover_lift ^= true);
            l.toggle(ll("Nhún khi nhấn", "Press feedback"), "", cfg.bar.press_effect, |c| c.bar.press_effect ^= true);
            l.toggle(ll("Ánh sáng khi rê và nhấn", "Hover and click glow"), "", cfg.bar.light_effect, |c| c.bar.light_effect ^= true);
            l.toggle(ll("Sóng khi hiện dock", "Reveal wave"), "", cfg.bar.entry_wave, |c| c.bar.entry_wave ^= true);
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(ll("Thông báo trong bảng chính", "Home notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(ll("Ứng dụng vừa dùng", "Recent apps"), ll("Chỉ nhớ trong phiên này", "Only kept in this session"), cfg.bar.resume_apps, |c| c.bar.resume_apps ^= true);
            l.toggle(ll("Nhóm ứng dụng theo chủ đề", "Group all apps"), "AI · Microsoft · …", cfg.bar.group_catalog, |c| c.bar.group_catalog ^= true);
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), "Start, Win+S, Win+W, Win+Tab, Win+1–9, Win+A, Win+N, Win+B", cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
                (false, _, true) => (Claude::Off, tr("Nothing is read")),
                _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
            };
            let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            ways.retain(|w| w.1 != Claude::App || st.found.claude);
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field(ll("Tài khoản GitHub", "GitHub account"), tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(ll("Mã đăng nhập chưa ghim sẽ bị xóa khi thoát hẳn Lưu Ly.", "Unpinned login codes disappear when you quit Lưu Ly."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(ll("Thời tiết, lịch, GitHub và tìm kiếm trên web dùng kết nối mạng khi bạn sử dụng các tính năng này.", "Weather, calendars, GitHub and web searches use your connection when enabled."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section("Lưu Ly");
            l.note(&format!("Lưu Ly Dock {DESKTOP_VERSION} · Smooth {}", Version::own()));
            l.note(ll("Cập nhật bằng gói Lưu Ly.", "Update using the Lưu Ly package."));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    let step = (q.w / choices.len() as f32).min(31.);
    for hex in choices.iter().rev() {
        let r = rect(x - step, q.cy() - 13.0, step, 26.0);
        x -= step;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), (step * 0.34).min(10.), col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), (step * 0.45).min(12.6), 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

fn dock_position(l: &mut List, cfg: &Config) {
    l.pick(
        ll("Tự ẩn dock", "Auto-hide dock"),
        ll("Rê tới cạnh để hiện lại", "Move to the edge to reveal"),
        picks!(cfg.bar.hide,bar.hide;ll("Tắt","Off")=>Hide::Never,ll("Khi bị che","If covered")=>Hide::Covered,ll("Luôn ẩn","Always")=>Hide::Always),
    );
    l.toggle(ll("Ẩn khi toàn màn hình", "Hide in fullscreen"), ll("Dành trọn màn hình cho ứng dụng", "Hide while an app uses the full screen"), cfg.bar.fullscreen_hide, |c| {
        c.bar.fullscreen_hide ^= true
    });
    l.toggle(ll("Ưu tiên game toàn màn hình", "Full-screen games"), ll("Tạm ẩn dock khi chơi", "Step aside while playing"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
    edge_control(l, cfg);
}
fn edge_control(l: &mut List, cfg: &Config) {
    let edge = if cfg.bar.rail >= 2 { cfg.bar.rail } else { (cfg.bar.edge == Edge::Top) as u8 };
    let mut sides: Vec<(&str, bool, Change)> = Vec::new();
    for (n, title) in [tr("Bottom"), tr("Top"), ll("Trái", "Left"), ll("Phải", "Right")].into_iter().enumerate() {
        sides.push((
            title,
            edge == n as u8,
            Rc::new(move |c| {
                c.bar.rail = if n >= 2 { n as u8 } else { 0 };
                if n < 2 {
                    c.bar.edge = if n == 1 { Edge::Top } else { Edge::Bottom };
                }
            }),
        ));
    }
    l.pick(ll("Vị trí dock", "Dock position"), "", &sides);
}
fn previews(l: &mut List, cfg: &Config) {
    l.toggle(ll("Xem trước cửa sổ", "Window previews"), ll("Rê chuột lên biểu tượng ứng dụng", "Hover over an app icon"), cfg.bar.window_hover, |c| c.bar.window_hover ^= true);
}
fn master(l: &mut List, cfg: &Config) {
    l.toggle(ll("Bật hiệu ứng", "Enable animations"), ll("Điều khiển mọi chuyển động của dock", "Control all dock animations"), cfg.bar.animations, |c| c.bar.animations ^= true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::edit::TextBox;
    use windows::Win32::System::WinRT::*;

    #[test]
    fn navigation_and_filtered_settings_use_real_controls() {
        let options = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(options) }.unwrap();
        let gfx = smooth_compose::Gfx::new().unwrap();
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Config::default(), look);
        let ctx = Ctx { apps: 0, monitor: 0, w: 1366., h: 768. };
        for (w, h) in [(880., 620.), (680., 510.), (486., 404.)] {
            gfx.offscreen(w as u32, h as u32, 1., |p| {
                p.inner(rect(0., 0., w, h), |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    draw(&mut ui, Page::General);
                    let mut nav = ui.out.spots.iter().filter(|s| matches!(s.act, Act::Open(What::Settings(_))));
                    for page in Page::NAV {
                        let s = nav.next().unwrap();
                        assert!(matches!(s.act,Act::Open(What::Settings(target)) if target==page));
                        assert!(s.r.y >= 0. && s.r.bottom() <= h);
                    }
                    assert!(nav.next().is_none());
                    assert!(ui.out.edits.iter().any(|(f, _, _)| *f == Field::SettingsQuery));
                })
            })
            .unwrap();
        }
        for query in ["tu an", "WinTab", "touchpad", "xznothingfound"] {
            st.drafts.insert(Field::SettingsQuery, TextBox::new(query));
            gfx.offscreen(616, 540, 1., |p| {
                p.inner(rect(0., 0., 616., 540.), |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    body(&mut ui, Page::General);
                    let mut changes = 0;
                    for s in ui.out.spots {
                        if let Act::Set(change) = s.act {
                            let mut next = st.cfg.clone();
                            change(&mut next);
                            if next != st.cfg {
                                changes += 1;
                            }
                        }
                    }
                    assert_eq!(changes == 0, query == "xznothingfound", "{query}");
                });
            })
            .unwrap();
        }
    }
}
