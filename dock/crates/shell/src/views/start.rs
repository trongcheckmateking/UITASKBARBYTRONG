// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.0 · modified 2026-12-29. See LUULY.md.
//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

use smooth_core::desktop::{tiles,Tile,GROUPS};
fn tile_count(st:&State)->usize{
    if let Some(ids)=category_ids(st){return ids.len();}
    if st.search_page {return pinned(st).len().min(COLS);}
    tiles(&pinned(st),&st.cfg.bar.start_groups,st.folder).len()
}
const PAD: f32 = 18.0;
const COLS: usize = 6;
use smooth_core::start_layout::{Catalog, Grid, CARD_ROW, HEADER, TILE};
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps && st.folder.is_none() && !st.search_page {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let margin = if st.cfg.bar.rail >= 2 { 88. } else { 24. };
    let width = 640.0f32.min((ctx.w - margin).max(1.));
    let grid = grid(st, width - PAD * 2.);
    (width, grid.preferred.min((ctx.h - 24.).max(1.)))
}

fn grid(st: &State, width: f32) -> Grid {
    let catalog = if listed(st).is_empty() {
        Catalog::None
    } else if grouped(st) {
        Catalog::Groups(st.catalog.iter().filter(|g| !g.is_empty()).count())
    } else {
        Catalog::Apps(listed(st).len())
    };
    Grid::new(width, tile_count(st), recent(st), !resume(st).is_empty(), catalog, st.folder.is_some())
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut top = a.cut_top(48.0);
    if st.folder.is_some() || st.search_page || searching(st) {
        ui.icon_button(top.cut_left(42.0).center(36.0,36.0),g::BACK,"Start",Act::Folder(None));
    }
    ui.icon_button(top.cut_right(42.0).center(36.0,36.0),g::CLOSE,tr("Close"),Act::Close);
    ui.field(top, Field::Search, ll("Tìm ứng dụng, tệp hoặc cài đặt", "Search apps, files and settings"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    ui.out.body = Some((a, grid(st, a.w).height));

    if st.search_page {
        let width = foot.w / 3.;
        for (ic,name,act) in [
            (g::DOWNLOAD,ll("Tải xuống","Downloads"),Act::Downloads),
            (g::WINDOW,ll("Cửa sổ","Windows"),Act::Desktop(Desk::Overview)),
            (g::SETTINGS,ll("Cài đặt","Settings"),Act::Url("ms-settings:".into()))
        ] {
            let b=foot.cut_left(width).inset(4.0,2.0);
            ui.button(b,Some(ic),name,Kind::Primary,act);
        }
        return;
    }
    let me = foot.cut_left((foot.w - 124.).clamp(0., 260.));
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent && st.folder.is_none() {
        st.recent.len().min(6)
    } else {
        0
    }
}

// Register the card first. Page::hit searches back to front, so the
// icon itself launches the app and a click on the title opens its group.
fn shortcut(ui: &mut Ui, r: Rect, id: &str) {
    let label = ui.st.app_name(id);
    let spot = ui.spot(r, &label, 9., Act::Launch(id.into()));
    spot.alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    spot.tip = Some(format!("{} · {label}", tr("Open")));
}
fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    // Keep every spot available to keyboard navigation. Only request
    // and paint icons intersecting the current composition strip.
    if !ui.p.sees(q) { return; }
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let (columns, groups) = Grid::tracks(a.w);
    let mut head=a.cut_top(HEADER).inset(6.0,0.0);
    let title=if let Some(i)=st.folder.and_then(|k|k.checked_sub(32)).and_then(|i|smooth_core::desk::LABELS.get(i as usize)){*i}else if st.search_page {ll("Truy cập nhanh","Quick access")}else{st.folder.and_then(|g| GROUPS.get(g as usize).copied()).unwrap_or_else(||tr("Pinned"))};
    if let Some(items) = category_ids(st) {
        ui.right(&items.len().to_string(), head.cut_right(60.), 13., 600, c.dim);
    } else if head.w >= 410. {
        ui.right(ll("Chuột phải để xếp nhóm","Right-click to group"),head.cut_right(214.0),12.0,400,c.faint);
    }
    ui.text(title,head,14.0,600,c.text);
    let ids=pinned(st);
    let pins=if let Some(items)=category_ids(st){items.iter().map(|id|Tile::App(id.as_str())).collect()}else if st.search_page {ids.iter().take(COLS).map(|id|Tile::App(id)).collect()}else{tiles(&ids,&st.cfg.bar.start_groups,st.folder)};
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(columns) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(columns, 0.0)) {
            match id {
                Tile::App(name)=>tile(ui,r,name),
                Tile::Group(g,items)=>{
                    let label=GROUPS[*g as usize];
                    let q=r.inset(4.0,3.0);
                    let folder = ui.spot(q,label,16.0,Act::Folder(Some(*g)));
                    folder.tip = Some(format!("{} · {}", label, items.len()));
                    let boxr=rect(q.cx()-30.,q.y+1.,60.,60.);
                    ui.p.fill(boxr,14.0,c.track);
                    for (i,name) in items.iter().take(4).enumerate(){
                        let mini = rect(boxr.x+5.+26.*(i%2) as f32,boxr.y+5.+26.*(i/2) as f32,24.,24.);
                        shortcut(ui, mini, name);
                        let key=st.cfg.bar.icons.get(*name).map_or(*name,|s|s.as_str());
                        ui.picture(&IconRef::App(key.into()),mini.center(21.,21.));
                    }
                    ui.center(label,rect(q.x+2.0,q.bottom()-28.0,q.w-4.0,20.0),12.0,500,c.text);
                }
            }
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    catalog_view(ui, a, columns, groups);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

fn grouped(st: &State) -> bool {
    st.cfg.bar.group_catalog && st.catalog.iter().any(|g| !g.is_empty())
}
fn category_ids(st: &State) -> Option<&[String]> {
    let n = st.folder?.checked_sub(32)?;
    st.catalog.get(n as usize).map(|g| g.as_slice())
}
fn resume(st:&State)->&[String] {
    if st.cfg.bar.resume_apps && !listed(st).is_empty() {st.resume.items()} else {&[]}
}
fn catalog_view(ui: &mut Ui, mut a: Rect, columns: usize, group_columns: usize) {
    let (st, c) = (ui.st, ui.c);
    if listed(st).is_empty() {
        return;
    }
    let ids=resume(st);
    if !ids.is_empty(){
        ui.text(ll("Vừa dùng","Recent apps"),a.cut_top(26.).inset(6.,0.),13.,600,c.dim);
        for (id,r) in ids.iter().zip(a.cut_top(50.).columns(3,6.)){
            let name=st.app_name(id);
            let mut q=r.inset(3.,4.);
            ui.p.fill(q,12.,c.track);
            let sp=ui.spot(q,&name,12.,Act::ResumeApp(id.clone()));
            sp.alt=Act::Open(What::Menu(Menu::StartApp(id.clone())));
            let key=st.cfg.bar.icons.get(id).unwrap_or(id);
            ui.picture(&IconRef::App(key.clone()),q.cut_left(42.).center(25.,25.));
            ui.text(&name,q.inset(4.,0.),12.5,600,c.text);
        }
    }
    let mut head = a.cut_top(if grouped(st) { 40. } else { 34. }).inset(6., 0.);
    let toggle = if grouped(st) {
        ll("Danh sách", "List")
    } else {
        ll("Theo nhóm", "Categories")
    };
    ui.button(
        head.cut_right(118.).inset(1., 3.),
        Some(g::APPS),
        toggle,
        Kind::Primary,
        Act::Set(std::rc::Rc::new(|c| c.bar.group_catalog ^= true)),
    );
    ui.text(tr("All apps"), head, 14., 600, c.text);
    if !grouped(st) {
        for row in listed(st).chunks(columns) {
            for (app, r) in row.iter().zip(a.cut_top(TILE).columns(columns, 0.)) {
                tile(ui, r, &app.id);
            }
        }
        return;
    }
    let groups: Vec<_> = st
        .catalog
        .iter()
        .enumerate()
        .filter(|(_, items)| !items.is_empty())
        .collect();
    for group in groups.chunks(group_columns) {
        for ((i, items), boxr) in group.iter().zip(a.cut_top(CARD_ROW).columns(group_columns, 4.)) {
            let label = smooth_core::desk::LABELS[*i];
            let mut card = boxr.inset(3., 4.);
            ui.p.fill_gradient(
                card,
                17.,
                &[(0., c.accent.alpha(0.15)), (1., c.card)],
                false,
            );
            ui.p.stroke(card.inset(0.5, 0.5), 16.5, 1., c.line);
            // The card owns the border, title, count and every gap. Give the
            // painted 1-DIP outline an extra 2 DIPs outside for imprecise clicks.
            let open = ui.spot(card.inset(-2., -2.), label, 18., Act::Folder(Some(32 + *i as u8)));
            open.tip = Some(format!("{} · {}",label,items.len()));
            card = card.inset(13., 10.);
            let mut title = card.cut_top(24.);
            ui.right(
                &items.len().to_string(),
                title.cut_right(36.),
                12.,
                600,
                c.dim,
            );
            ui.text(label, title, 13.5, 600, c.text);
            for (id, r) in items.iter().take(4).zip(card.columns(4, 5.)) {
                let key = st.cfg.bar.icons.get(id).unwrap_or(id);
                let d = r.w.min(r.h).min(32.);
                // Avoid invisible launch regions stretching into empty card
                // space on wide layouts. Keep the hit box around its icon.
                let target = r.center((d + 4.).min(r.w), (d + 4.).min(r.h));
                shortcut(ui, target, id);
                ui.picture(&IconRef::App(key.clone()), target.center(d, d));
            }
        }
    }
}
