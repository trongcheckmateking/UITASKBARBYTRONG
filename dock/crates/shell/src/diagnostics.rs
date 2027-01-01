// Lưu Ly Desktop 3.6.4 · modified 2027-01-01. See LUULY.md.
// Lưu Ly Desktop 3.6.3 · modified 2027-01-01. See LUULY.md.
// Lưu Ly Desktop 3.6.3 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.5.0 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.3 · modified 2026-12-29. See LUULY.md.
// Luu Ly Desktop 3.1, 2026-12-29. Explicit --render ll-live diagnostics.
// Render synthetic content in this process's own overlay. No global input,
// taskbar takeover, global hooks, file enumeration or screenshots.
use crate::overlay::{Overlay, Panel, Shown, Side, Slot};
use crate::state::{State, What, Quick, Menu};
use crate::surface::{Place, Poke, LEAP};
use crate::{win, views::topic};
use smooth_compose::Gfx;
use smooth_core::config::Island;
use smooth_motion::Motion;
use smooth_platform::util;
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::{Error, Result};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::*;

fn check(ok: bool) -> Result<()> {
    if ok {Ok(())} else {Err(Error::new(windows::Win32::Foundation::E_FAIL, "Diagnostic assertion failed"))}
}
struct Probe {
    file: std::fs::File,
    times: Vec<u64>,
    last: Instant,
}
impl Probe {
    fn note(&mut self, s: &str) -> Result<()> {
        writeln!(self.file, "{s}\r")?;
        self.file.flush()?;
        Ok(())
    }
    fn frame(&mut self, screen: &mut Overlay) -> Result<()> {
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m,None,0,0,PM_REMOVE).as_bool() {
                check(m.message!=WM_QUIT)?;
                let _=TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            while win::next().is_some() {}
            check(!win::held(VK_ESCAPE))?;
            screen.tick(Instant::now());
            // Synchronization samples include scheduler and guest delays.
            // These are not application FPS or an input latency metric.
            DwmFlush()?;
        }
        let now=Instant::now();
        self.times.push(now.duration_since(self.last).as_micros() as u64);
        self.last=now;
        Ok(())
    }
    fn wait(&mut self, screen:&mut Overlay, ms:u64) -> Result<()> {
        let end=Instant::now()+Duration::from_millis(ms);
        while Instant::now()<end {self.frame(screen)?;}
        Ok(())
    }
}

// Test against the actual scrolled page and the catalog IDs. A check
// against spot centres alone cannot catch a card covering a shortcut.
fn check_group_targets(st: &State, screen: &Overlay) -> Result<()> {
    use crate::state::Act;
    let pop = Slot::Pop;
    let page = &screen.surface(pop).ok_or_else(Error::from_thread)?.page;
    let mut count = 0;
    for place in page.order() {
        let Some((sp, frame)) = screen.spot(pop, place) else { continue };
        let Act::Folder(Some(index)) = &sp.act else { continue };
        if *index < 32 { continue; }
        let ids = &st.catalog[(*index - 32) as usize];
        let card = frame.inset(2., 2.);
        let hits = |x,y,p| screen.hit(st,x,y) == Some((pop,Some(p)));
        for (x,y) in [(card.x+0.5,card.cy()), (card.right()-0.5,card.cy()),
                      (card.cx(),card.y+0.5), (card.cx(),card.bottom()-0.5),
                      (card.cx(),card.y+18.), (card.right()-23.,card.y+20.)] {
            check(hits(x,y,place))?;
        }
        let mut last_edge: Option<f32> = None;
        let mut seen = 0;
        for child in page.order() {
            let Some((target, r)) = screen.spot(pop,child) else { continue };
            let Act::Launch(app) = &target.act else { continue };
            if !card.contains(r.cx(), r.cy()) { continue; }
            check(ids.get(seen) == Some(app))?;
            for (x,y) in [(r.cx(),r.cy()),(r.x+1.,r.cy()),(r.right()-1.,r.cy()),
                          (r.cx(),r.y+1.),(r.cx(),r.bottom()-1.)] {
                check(hits(x,y,child))?;
            }
            if let Some(edge) = last_edge {
                check(hits((edge + r.x)*0.5,r.cy(),place))?;
            }
            last_edge=Some(r.right());
            seen += 1;
        }
        check(seen==ids.len().min(4))?;
        count+=seen;
    }
    check(count==8)
}

pub fn run(gfx:&Rc<Gfx>, st:&mut State, file:&str) -> Result<()> {
    let mut p=Probe{file: std::fs::File::create(file)?,times:Vec::with_capacity(900),last:Instant::now()};
    p.note("Luu Ly 3.6.4 | Windows composition checks. Esc cancels.")?;
    win::register()?;
    let mut display=util::monitors().into_iter().next().ok_or_else(Error::from_thread)?;
    util::within_work_area(&mut display);
    st.monitor=display.id;
    st.main=display.id;
    st.cfg.bar.magnify=true;
    st.cfg.bar.large_lens=true;
    st.cfg.bar.animations=true;
    st.cfg.bar.show_start=true;
    st.cfg.bar.floating_panels=true;
    st.cfg.bar.start_pins=Some(vec!["demoA".to_string(),"demoB".to_string()]);
    st.cfg.bar.start_groups.insert("demoA".into(),0);
    st.cfg.bar.start_groups.insert("demoB".into(),0);
    st.cfg.bar.show_sound=true;
    let look=util::system_look();
    let motion=Motion{reduced:!look.animations,..Default::default()};
    p.note(&format!("Work area {}x{} scale {:.2} | Reduced motion {}",display.w,display.h,display.scale,motion.reduced))?;
    if motion.reduced {p.note("SKIP animated transitions per system preference. Still checking layouts.")?;}
    st.cfg.look.liquid=true;
    st.cfg.look.glass=smooth_core::config::Glass::Clear;
    st.pal=smooth_core::color::Palette::material(st.pal.dark,st.accent,0.43,look.transparency);
    let mut screen=Overlay::new(gfx,st,&display)?;
    let mut shown=Shown::default();
    screen.restyle(st,motion,!look.transparency,None)?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    let slot=Slot::Bar(Island::Apps);
    let r=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
    let (k,key,centre)=screen.surface(slot).and_then(|s|s.page.out.spots.iter().enumerate()
        .find_map(|(k,spot)|Some((k,spot.pic.clone()?,spot.r.center_point())))).ok_or_else(Error::from_thread)?;
    let start=Place::Chrome(k);
    p.last=Instant::now();
    p.wait(&mut screen,440)?;
    check(screen.hit(st,r.x+centre.0,r.y+centre.1)==Some((slot,Some(start))))?;
    let status=screen.surface(Slot::Bar(Island::Status)).ok_or_else(Error::from_thread)?;
    let (speaker,at)=status.page.out.spots.iter().find_map(|spot|Some((spot,spot.volume_at?))).ok_or_else(Error::from_thread)?;
    check(at>0.0 && at<speaker.r.w)?;
    p.note("PASS entry, dock hit testing and speaker bounds")?;
    let quick = What::Quick(Quick::Main);
    shown.panel = Some(Panel { what: quick, monitor: display.id, from: r });
    for expected in [false, true] {
        screen.refresh(st, motion, &shown, topic::ALL)?;
        p.wait(&mut screen, 370)?;
        let active = screen.surface(Slot::Pop).ok_or_else(Error::from_thread)?;
        let tile = active.page.out.spots.iter().find(|s|s.label == smooth_core::i18n::tr("Night light"))
            .ok_or_else(Error::from_thread)?;
        check(tile.role == crate::ui::Role::Toggle(expected))?;
        let crate::state::Act::Set(change) = tile.act.clone() else { return check(false) };
        change(&mut st.cfg);
        screen.refresh(st, motion, &shown, topic::ALL)?;
        check(st.cfg.look.night != expected && screen.warmth == if expected {0} else {2})?;
    }
    shown.panel = None;
    screen.refresh(st, motion, &shown, topic::ALL)?;
    p.wait(&mut screen, 360)?;
    p.note("PASS night light on and off inside Quick settings")?;
    screen.magnify(Some(r.x+centre.0),motion);
    if !motion.reduced {
        let begin=Instant::now();
        while begin.elapsed().as_millis()<1300 {
            let phase=begin.elapsed().as_secs_f32()/1.3;
            let x=r.cx()-(r.w*0.43)*(phase*std::f32::consts::TAU*2.0).cos();
            screen.lens_to(x);
            if look.transparency {
                let glass=&screen.surface(slot).ok_or_else(Error::from_thread)?.glass;
                check(glass.light_ready())?;
                glass.glint((x-r.x)/r.w.max(1.),0.5,std::time::Duration::from_millis(112))?;
            }
            p.frame(&mut screen)?;
        }
    }
    if !motion.reduced && look.transparency { p.note("PASS continuous pointer light and two lens direction reversals")?; }
    screen.magnify(None,motion);
    if look.transparency {
        for (blur, depth) in [(10u8,0u8), (40,32), (100,100)] {
            st.cfg.look.set_blur(blur);
            st.cfg.look.lens_strength=Some(depth);
            screen.restyle(st,motion,false,None)?;
            screen.refresh(st,motion,&shown,topic::ALL)?;
            p.wait(&mut screen,80)?;
            let rail=screen.surface(slot).ok_or_else(Error::from_thread)?;
            let refracting=rail.glass.refracting();
            p.note(&format!("Live glass blur={blur} refraction={depth} edge_visual={refracting}"))?;
            check(depth!=0 || !refracting)?;
        }
        st.cfg.look.set_blur(40);
        st.cfg.look.lens_strength=Some(32);
        screen.restyle(st,motion,false,None)?;
    }
    screen.lift(st,Island::Status,true,motion);
    p.wait(&mut screen,160)?;
    screen.lift(st,Island::Status,false,motion);
    screen.with(st,motion,slot,|cx,s|->Result<()> {
        s.page.hover(cx,Some(start))?;
        s.page.press(cx,start,Some(centre))?;
        s.page.poke(cx,&key,Poke::Down)
    }).ok_or_else(Error::from_thread)??;
    p.wait(&mut screen,150)?;
    screen.with(st,motion,slot,|cx,s|->Result<()>{
        s.page.press(cx,start,None)?;
        s.page.poke(cx,&key,Poke::Up)?;
        s.page.poke(cx,&key,Poke::Hop(LEAP))?;
        s.page.hover(cx,None)
    }).ok_or_else(Error::from_thread)??;
    p.wait(&mut screen,500)?;
    p.note("PASS lens, hover, press, release and hop calls")?;
    for (what,label) in [(What::Start,"Start"),(What::Start,"Folder"),(What::Start,"Search"),(What::Switcher,"Overview"),(What::Quick(Quick::Main),"Quick"),(What::Home,"Home"),(What::Downloads,"Downloads"),(What::Pulse,"Performance"),(What::Settings(crate::state::Page::General),"Quick settings"),(What::Menu(Menu::Tools),"Tools")] {
        st.folder=(label=="Folder").then_some(0);
        st.search_page=label=="Search";
        st.overview=label=="Overview";
        let panel=Panel{what:what.clone(),monitor:display.id,from:r};
        let layer=if matches!(what,What::Menu(_)){
            shown.menu=Some(panel); Slot::Menu
        } else {shown.panel=Some(panel); if st.overview || matches!(what,What::Settings(_)){Slot::Sheet}else{Slot::Pop}};
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen,360)?;
        check(screen.surface(layer).is_some_and(|s|s.what==what && s.rect.w>0.0 && s.rect.h>0.0))?;
        if label == "Start" {
            let page=&screen.surface(layer).ok_or_else(Error::from_thread)?.page;
            let mut pins = 0;
            for key in page.order() {
                let Some((spot, bounds))=screen.spot(layer,key) else {continue};
                match &spot.act {
                    crate::state::Act::Launch(app) if app=="demoA" || app=="demoB" => {
                        check(screen.hit(st,bounds.cx(),bounds.cy()) == Some((layer,Some(key))))?;
                        pins += 1;
                    }
                    crate::state::Act::Folder(Some(0)) => {
                        check(screen.hit(st,bounds.cx(),bounds.bottom()-12.) == Some((layer,Some(key))))?;
                        pins += 1;
                    }
                    _=>{}
                }
            }
            check(pins==3)?;
            p.note("PASS pinned group title and both app shortcuts")?;
        }
        shown=Shown::default();
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen,195)?;
        check(screen.surface(layer).is_none())?;
        p.note(&format!("PASS open and close {label}"))?;
    }
    // Keep one physical popup alive through every change. Opening a new
    // popup for each scene would skip the page transition that regressed.
    let saved = (st.cfg.clone(), st.apps.clone(), st.catalog.clone(), st.pal.clone());
    crate::render::sample_catalog(st);
    st.cfg.look.liquid = true;
    st.pal = smooth_core::color::Palette::material(st.pal.dark, st.accent, 0.45, look.transparency);
    screen.restyle(st, motion, !look.transparency, None)?;
    shown.panel = Some(Panel { what: What::Start, monitor: display.id, from: r });
    for id in [None, Some(33), None, Some(34), None] {
        st.folder = id;
        screen.refresh(st, motion, &shown, topic::ALL)?;
        p.wait(&mut screen, 400)?;
        let pop = screen.surface(Slot::Pop).ok_or_else(Error::from_thread)?;
        let targets = pop.page.order().into_iter().filter(|&place| {
            pop.page.spot(place).is_some_and(|spot| match &spot.act {
                crate::state::Act::Launch(_) => id.is_some(),
                crate::state::Act::Folder(Some(n)) => id.is_none() && *n >= 32,
                _ => false,
            })
        }).collect::<Vec<_>>();
        check(targets.len() == match id { Some(33) => 72, Some(34) => 5, _ => 2 })?;
        screen.with(st, motion, Slot::Pop, |cx,s| s.page.scroll(cx, &What::Start, 10000.))
            .ok_or_else(Error::from_thread)??;
        p.wait(&mut screen, 350)?;
        let last = *targets.last().ok_or_else(Error::from_thread)?;
        let (_, hit) = screen.spot(Slot::Pop, last).ok_or_else(Error::from_thread)?;
        let y = if id.is_none() { hit.y + 17. } else { hit.cy() };
        check(screen.hit(st, hit.cx(), y) == Some((Slot::Pop, Some(last))))?;
        if id.is_none() {
            check_group_targets(st, &screen)?;
        }
    }
    shown = Shown::default();
    screen.refresh(st, motion, &shown, topic::ALL)?;
    p.wait(&mut screen, 240)?;
    (st.cfg, st.apps, st.catalog, st.pal) = saved;
    screen.restyle(st, motion, !look.transparency, None)?;
    screen.refresh(st, motion, &shown, topic::ALL)?;
    p.note("PASS direct app targets inside collapsed catalog cards | 8 IDs, 40 icon points, 12 frame/title points and 6 gaps")?;
    p.note("PASS Start same-popup round trips and last tile hit in groups of 72 and 5")?;
    screen.step_aside(st,motion,Side::Gone,Some(r.cx()));
    p.wait(&mut screen,560)?;
    screen.step_aside(st,motion,Side::Here,Some(r.cx()));
    p.wait(&mut screen,560)?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    check(screen.side==Side::Here)?;
    p.note("PASS hide and reveal")?;
    for edge in [smooth_core::config::Edge::Top,smooth_core::config::Edge::Bottom]{
        st.cfg.bar.edge=edge;
        for align in [1,2,0]{
            st.cfg.bar.dock_align=align;
            screen.refresh(st,motion,&shown,topic::ALL)?;
            p.wait(&mut screen,380)?;
            let row=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
            check(row.x>=0.0 && row.right()<=screen.ctx.w+1.0)?;
        }
    }
    p.note("PASS six dock positions")?;
    let tasks = std::mem::take(&mut st.tasks);
    st.tasks = (1..=72).map(|i|smooth_core::tasks::Task {
        id: format!("Demo {i}"), pinned: true, windows: vec![],
    }).collect();
    let grid = st.cfg.bar.side_grid;
    check(!grid)?;
    st.cfg.bar.show_battery=true;
    st.cfg.bar.show_network=true;
    for (rail, columns) in [(2,false),(3,false),(2,true),(3,true)] {
        st.cfg.bar.side_grid = columns;
        st.cfg.bar.rail=rail;
        for align in [1,0,2]{
            st.cfg.bar.dock_align=align;
            screen.refresh(st,motion,&shown,topic::ALL)?;
            p.wait(&mut screen,340)?;
            let q=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
            check(q.h>q.w&&q.y>=0.&&q.bottom()<=screen.ctx.h+1.)?;
            let spot=screen.surface(slot).and_then(|s|s.page.out.spots.iter().find(|s|matches!(s.act,crate::state::Act::DockHandle))).ok_or_else(Error::from_thread)?;
            check(screen.hit(st,spot.r.cx()+q.x,spot.r.cy()+q.y).is_some())?;
            let spots = &screen.surface(slot).unwrap().page.out.spots;
            let visible = spots.iter().filter(|s|matches!(s.act,crate::state::Act::App(_))).count();
            check(visible == screen.ctx.apps && visible > 0 && visible < st.tasks.len())?;
            let more = spots.iter().find(|s|matches!(s.act,crate::state::Act::Toggle(What::Widget(Island::Apps))))
                .ok_or_else(Error::from_thread)?.r.offset(q.x,q.y);
            let audio = spots.iter().find(|s|s.volume_at.is_some()).ok_or_else(Error::from_thread)?;
            let charge = spots.iter().find(|s|s.label == crate::ui::ll("Pin", "Battery")).ok_or_else(Error::from_thread)?;
            check(audio.r.bottom() <= charge.r.y + 0.01 && charge.volume_at.is_none())?;
            check(charge.detail == smooth_core::i18n::percent(78))?;
            check(audio.volume_at.unwrap() > audio.r.w * 0.5)?;
            for s in [audio, charge] {
                check(matches!(s.act, crate::state::Act::Toggle(What::Quick(Quick::Main))))?;
            }
            for (i, tile) in spots.iter().enumerate() {
                check(tile.r.y >= 0. && tile.r.bottom() <= q.h + 0.01)?;
                check(screen.hit(st,tile.r.cx()+q.x,tile.r.cy()+q.y)==Some((slot,Some(Place::Chrome(i)))))?;
            }
            if align == 0 {
                let widget = What::Widget(Island::Apps);
                shown.panel = Some(Panel {what: widget.clone(), monitor:display.id, from:more});
                screen.refresh(st,motion,&shown,topic::ALL)?;
                p.wait(&mut screen,400)?;
                screen.with(st,motion,Slot::Pop,|cx,s|s.page.scroll(cx,&widget,10000.)).ok_or_else(Error::from_thread)??;
                p.wait(&mut screen,420)?;
                let page = &screen.surface(Slot::Pop).ok_or_else(Error::from_thread)?.page;
                let targets: Vec<_> = page.order().into_iter().filter(|p|matches!(
                    page.spot(*p).map(|s| &s.act),Some(crate::state::Act::App(_)))).collect();
                check(visible + targets.len() == 72)?;
                let last = *targets.last().ok_or_else(Error::from_thread)?;
                let (_, pos) = screen.spot(Slot::Pop,last).ok_or_else(Error::from_thread)?;
                check(screen.hit(st,pos.cx(),pos.cy())==Some((Slot::Pop,Some(last))))?;
                p.note(&format!("PASS rail {rail} grid={columns} visible={visible}, scrollable={}, last=72",targets.len()))?;
                shown.panel = None;
                screen.refresh(st,motion,&shown,topic::ALL)?;
                p.wait(&mut screen,320)?;
            }
        }
    }
    let battery = st.battery.take();
    st.cfg.bar.side_grid = grid;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    p.wait(&mut screen,330)?;
    let spots=&screen.surface(slot).ok_or_else(Error::from_thread)?.page.out.spots;
    check(!spots.iter().any(|s|s.label==crate::ui::ll("Pin", "Battery")))?;
    check(spots.iter().any(|s|s.volume_at.is_some() && s.detail.contains(&st.net.name)))?;
    st.battery = battery;
    p.note("PASS no-battery desktop hides charge and retains network and volume")?;
    st.tasks = tasks;
    st.cfg.bar.rail=0;
    st.cfg.bar.dock_align=0;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    p.wait(&mut screen,385)?;
    p.note("PASS both side docks and six vertical positions")?;
    p.note("PASS slim default, network, speaker wheel bounds and battery charge target")?;
    external_probe(&mut p,&mut screen,st,motion)?;
    let calm=Motion{reduced:true,..motion};
    st.cfg.bar.animations=false;
    screen.restyle(st,calm,true,None)?;
    screen.refresh(st,calm,&shown,topic::ALL)?;
    p.wait(&mut screen,160)?;
    check(calm.hop().is_zero() && calm.follow().is_none())?;
    p.note("PASS reduced-motion path")?;
    p.times.sort_unstable();
    let n=p.times.len();
    check(n>=2)?;
    p.note(&format!("DwmFlush loop samples {} | median {:.2} ms | p95 {:.2} ms | max {:.2} ms",n,p.times[n/2] as f64/1000.,p.times[(n-1)*95/100] as f64/1000.,p.times[n-1] as f64/1000.))?;
    p.note("PASS runtime sequence. Check visual quality separately.")
}

// A separate, temporary top-level window. It declines the first close, just as an
// editor could after the user cancels a save dialog. No input injection or hooks.
pub fn fixture() -> Result<()> {
    use windows::core::{HSTRING, w};
    let mut display = util::monitors()
        .into_iter()
        .next()
        .ok_or_else(Error::from_thread)?;
    util::within_work_area(&mut display);
    let caption = HSTRING::from(format!("Luu Ly QA {}", std::process::id()));
    let start = Instant::now();
    unsafe {
        let h = CreateWindowExW(
            WS_EX_APPWINDOW,
            w!("STATIC"),
            &caption,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            display.x + (display.w - 480) / 2,
            display.y + (display.h - 290) / 2,
            480,
            290,
            None,
            None,
            None,
            None,
        )?;
        check(SetTimer(Some(h), 1, 250, None) != 0)?;
        let mut msg = MSG::default();
        let mut decline = true;
        while IsWindow(Some(h)).as_bool() && start.elapsed() < Duration::from_secs(18) {
            if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                break;
            }
            if decline
                && msg.hwnd == h
                && msg.message == WM_SYSCOMMAND
                && msg.wParam.0 & 0xfff0 == SC_CLOSE as usize
            {
                decline = false;
                SetWindowTextW(h, w!("Luu Ly QA - close declined"))?;
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if IsWindow(Some(h)).as_bool() {
            let _ = DestroyWindow(h);
        }
    }
    Ok(())
}
fn external_probe(p: &mut Probe, screen: &mut Overlay, st: &mut State, motion: Motion) -> Result<()> {
    use crate::scene::Watch;
    use smooth_core::flight::Effect;
    use smooth_platform::wins;
    use windows::core::{HSTRING, w};
    let mut watch = Watch::default();
    let mut before = Vec::new();
    watch.observe(&[], &[], 0);
    p.note("BEGIN external-window probe. Only the temporary child is addressed.")?;
    let mut child = std::process::Command::new(std::env::current_exe()?)
        .arg("--qa-window")
        .spawn()?;
    let pid = child.id();
    let title = HSTRING::from(format!("Luu Ly QA {pid}"));
    let begin = Instant::now();
    let h = loop {
        p.frame(screen)?;
        if let Ok(candidate) = unsafe { FindWindowW(w!("STATIC"), &title) } {
            if wins::pid(candidate) == pid && wins::animation_bounds(util::id(candidate)).is_some()
            {
                break util::id(candidate);
            }
        }
        check(begin.elapsed() < Duration::from_secs(4) && child.try_wait()?.is_none())?;
    };
    let own = || wins::pid(util::hwnd(h)) == pid;
    // Query only this window, even when the user runs --live outside the Sandbox.
    let snapshot = || {
        use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
        let handle = util::hwnd(h);
        let mut list = Vec::new();
        if own() && unsafe { IsWindowVisible(handle).as_bool() } {
            list.push(wins::Win {
                hwnd: h,
                pid,
                monitor: unsafe { MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST).0 as isize },
                minimized: unsafe { IsIconic(handle).as_bool() },
                title: wins::title(h),
                exe: String::new(),
                aumid: String::new(),
            });
        }
        list
    };
    // Only use the disposable test window for the real DWM path. No keyboard
    // input or virtual desktop changes on the host.
    let mut scene = Shown::default();
    let original = std::mem::replace(&mut st.wins, snapshot());
    let selected = st.selected;
    let windows = std::mem::replace(&mut st.switch, vec![h]);
    st.selected = 0;
    for overview in [true, false] {
        st.overview = overview;
        let open = Panel { what: What::Switcher, monitor: screen.m.id, from: smooth_core::rect(0., 0., 0., 0.) };
        for hold in [65, 360] {
            scene.panel = Some(open.clone());
            screen.refresh(st, motion, &scene, topic::ALL)?;
            p.wait(screen, hold)?;
            check(screen.surface(Slot::Sheet).is_some_and(|s| s.page.out.thumbs.iter().any(|(w, _)| *w == h)))?;
            scene.panel = None;
            screen.refresh(st, motion, &scene, topic::ALL)?;
            p.wait(screen, if hold == 65 { 45 } else { 330 })?;
        }
    }
    st.wins = original;
    st.switch = windows;
    st.selected = selected;
    st.overview = false;
    for tab in [0, 1, 3, 2, 0] {
        st.file_tab = tab;
        scene.panel = Some(Panel { what: What::Downloads, monitor: screen.m.id, from: smooth_core::rect(0., 0., 0., 0.) });
        screen.refresh(st, motion, &scene, topic::ALL)?;
        p.wait(screen, 90)?;
    }
    scene.panel = None;
    screen.refresh(st, motion, &scene, topic::ALL)?;
    for forward in [true, false] {
        screen.space_shift(st, motion, forward)?;
        p.wait(screen, 390)?;
    }
    p.note("PASS switcher fixture, tab direction and depth calls")?;
    for effect in [
        Effect::Open,
        Effect::Minimize,
        Effect::Restore,
        Effect::Close,
    ] {
        p.note(&format!("BEGIN {effect:?}"))?;
        check(own())?;
        match effect {
            Effect::Minimize => wins::minimize(h),
            Effect::Restore => {
                check(unsafe { ShowWindowAsync(util::hwnd(h), SW_RESTORE).as_bool() })?
            }
            Effect::Close => {
                watch.request_close(h);
                wins::close(h);
                let start = Instant::now();
                while wins::title(h) != "Luu Ly QA - close declined" {
                    check(own() && start.elapsed() < Duration::from_secs(2))?;
                    p.frame(screen)?;
                }
                let current = snapshot();
                check(current.len() == 1 && watch.observe(&before, &current, h).is_none())?;
                p.note("PASS declined close kept the window")?;
                check(own())?;
                watch.request_close(h);
                wins::close(h);
            }
            Effect::Open => {}
        }
        let start = Instant::now();
        let after = loop {
            p.frame(screen)?;
            check(start.elapsed() < Duration::from_secs(3))?;
            if effect == Effect::Close {
                if !wins::exists(h) && child.try_wait()?.is_some_and(|s| s.success()) {
                    break Vec::new();
                }
                continue;
            }
            check(own())?;
            let minimized = effect == Effect::Minimize;
            if !minimized && wins::animation_bounds(h).is_none() {
                continue;
            }
            let current = snapshot();
            if current.len() == 1 && current[0].minimized == minimized {
                break current;
            }
        };
        // Focus changes are controlled here so the test never needs to steal focus.
        let front = if matches!(effect, Effect::Open | Effect::Restore) {
            h
        } else {
            0
        };
        let change = watch.observe(&before, &after, front).ok_or_else(|| {
            Error::new(windows::Win32::Foundation::E_FAIL, "Missing window event")
        })?;
        check(change.effect == effect && change.pid == pid && change.hwnd == h)?;
        before = after;
        p.wait(screen, 300)?;
        p.note(&format!("PASS fixture {effect:?} | native only, no overlay card"))?;
    }
    p.note("PASS external window lifecycle")
}
