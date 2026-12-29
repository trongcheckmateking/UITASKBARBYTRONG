// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.0 · modified 2026-12-29. See LUULY.md.
// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
//! Right-click menus.
use crate::search;
use smooth_platform::keys::ShellAction as Os;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';
/// Leaves the place of the icon empty.
const NONE: char = '\0';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    let native_bar=||{
        if st.trial_mode || !st.cfg.general.replace_taskbar {
            i(g::SETTINGS,ll("Cài đặt thanh Windows","Windows taskbar settings"),Act::Url("ms-settings:taskbar".into()))
        }else{
            let title=if st.alongside {ll("Chỉ hiện dock","Show dock only")} else {ll("Hiện thêm thanh Windows","Show Windows taskbar too")};
            i(g::SCREEN,title,Act::NativeBar)
        }
    };
    match m {
        Menu::Windows => vec![
            i(g::HOME,"Start · Windows 11",Act::Shell(Os::Start)),
            native_bar(),
            i(g::APPS,ll("Menu ứng dụng Lưu Ly","Lưu Ly app menu"),Act::Open(What::Start)),
            i(g::SEARCH,ll("Tìm kiếm   ·   Win + S","Search"),Act::Desktop(Desk::Search)),
            i(g::WINDOW,ll("Tổng quan   ·   Win + Tab","Overview"),Act::Desktop(Desk::Overview)),
            i(g::DOWNLOAD,ll("Tải xuống","Downloads"),Act::Downloads),
            i(g::SPEED,ll("Hiệu năng","Performance"),Act::Open(What::Pulse)),
            i(g::WINDOW,ll("Cửa sổ và desktop","Task view and desktops"),Act::Open(What::Menu(Menu::Desktops))),
            i(g::PICTURE,"Widgets   ·   Win + W",Act::Desktop(Desk::Widgets)),None,
            i(g::BELL,ll("Thông báo và lịch","Notifications and calendar"),Act::Shell(Os::Calendar)),
            i(g::WIFI[4],ll("Cài đặt nhanh Windows","Windows quick settings"),Act::Shell(Os::Quick)),
            i(g::MORE,ll("Công cụ khác","More tools"),Act::Open(What::Menu(Menu::Tools))),
            i(g::SPEED,tr("Task Manager"),Act::Url("taskmgr.exe".into())),
            i(g::SETTINGS,ll("Menu hệ thống   ·   Win + X","System menu   ·   Win + X"),Act::Shell(Os::System)),None,
            i(g::POWER,tr("Power"),Act::Open(What::Menu(Menu::Power))),
        ],
        Menu::Desktops => vec![
            i(g::WINDOW,ll("Xem tác vụ Windows","Windows Task View"),Act::Shell(Os::TaskView)),
            i(g::ADD,ll("Tạo desktop mới","New desktop"),Act::Shell(Os::NewDesktop)),
            i(g::LEFT,ll("Desktop trước","Previous desktop"),Act::Shell(Os::PreviousDesktop)),
            i(g::RIGHT,ll("Desktop tiếp theo","Next desktop"),Act::Shell(Os::NextDesktop)),None,
            i(g::SCREEN,tr("Show desktop"),Act::ShowDesktop),
            i(g::SETTINGS,ll("Đa nhiệm","Multitasking"),Act::Url("ms-settings:multitasking".into())),
        ],
        Menu::Tools => vec![
            i(g::KEYBOARD,ll("Đổi ngôn ngữ nhập","Switch input language"),Act::Shell(Os::Language)),
            i(g::EDIT,ll("Biểu tượng cảm xúc","Emoji panel"),Act::Shell(Os::Emoji)),
            i(g::CAMERA,ll("Chụp màn hình","Screen snip"),Act::Shell(Os::Snip)),
            i(g::COPY,ll("Bảng tạm Windows","Windows clipboard"),Act::Shell(Os::History)),
            i(g::CAST,ll("Truyền màn hình","Cast"),Act::Shell(Os::Cast)),None,
            i(g::SPEAKER,ll("Bộ trộn âm lượng","Volume mixer"),Act::Url("ms-settings:apps-volume".into())),
            i(g::SETTINGS,ll("Cài đặt Windows","Windows Settings"),Act::Shell(Os::Settings)),
            i(g::BRUSH,ll("Thanh tác vụ Windows","Windows taskbar"),Act::Url("ms-settings:taskbar".into())),
        ],
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::Folders(id)=>{
            let mut choices=Vec::new();
            for (n,name) in smooth_core::desktop::GROUPS.iter().enumerate(){
                let active=st.cfg.bar.start_groups.get(id)==Some(&(n as u8));
                choices.push(i(if active{g::APPS}else{g::FOLDER},name,Act::Assign(id.clone(),Some(n as u8))));
            }
            if st.cfg.bar.start_groups.contains_key(id){
                choices.push(None);
                choices.push(i(g::BACK,ll("Đưa ra ngoài nhóm","Remove from folder"),Act::Assign(id.clone(),None)));
            }
            choices
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.push(i(g::FOLDER,ll("Xếp vào nhóm…","Move to folder…"),Act::Open(What::Menu(Menu::Folders(id.clone())))));
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Bar => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            v.extend([
                i(g::HOME,"Windows 11",Act::Open(What::Menu(Menu::Windows))),
                native_bar(),
                i(g::WINDOW,ll("Desktop ảo","Virtual desktops"),Act::Open(What::Menu(Menu::Desktops))),
                i(g::MORE,ll("Công cụ khác","More tools"),Act::Open(What::Menu(Menu::Tools))),
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                None,
                i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Language => {
            let now = st.cfg.general.language.as_str();
            let line = |code: &str, label: &str| {
                let chosen = code.to_string();
                let act = Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| c.general.language = chosen.clone()));
                i(if now == code { g::CHECK } else { NONE }, label, act)
            };
            let mut v = vec![line(smooth_core::i18n::AUTO, tr("Auto"))];
            v.extend(smooth_core::i18n::locales().iter().map(|l| line(l.code, l.name())));
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    (w.ceil() + 68.0, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, ui.ctx.monitor, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        ui.spot(r, &i.label, 11.0, i.act);
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        let place = q.cut_left(16.0);
        if i.glyph != NONE {
            ui.p.icon(i.glyph, place, 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
