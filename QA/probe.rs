
// Test-only entry point appended to the diagnostics module in the hosted VM.
// Emits only panel rectangles and timing marks. No global hooks or OS input.
pub fn start_probe(gfx: &Rc<Gfx>, st: &mut State, file: &str, scale: f32) -> Result<()> {
    use crate::state::Act;
    let mut p=Probe{file: std::fs::File::create(file)?,times:Vec::with_capacity(900),last:Instant::now()};
    win::register()?;
    let mut display=util::monitors().into_iter().find(|m|m.primary).ok_or_else(Error::from_thread)?;
    util::within_work_area(&mut display);
    display.scale=scale;
    st.monitor=display.id;
    st.main=display.id;
    st.cfg.bar.magnify=true;
    st.cfg.bar.floating_panels=true;
    st.cfg.bar.animations=true;
    st.cfg.bar.fold_panels=true;
    st.cfg.bar.show_start=true;
    st.cfg.look.liquid=true;
    crate::render::sample_catalog(st);
    let sys=util::system_look();
    st.pal=smooth_core::color::Palette::material(true,st.accent,0.45,true);
    let motion=Motion{style:smooth_motion::Style::Springy,reduced:false,..Default::default()};
    p.note(&format!("QA synthetic fixture {}x{} scale {} system transparency {} animations {}",
        display.w, display.h, scale, sys.transparency, sys.animations))?;
    let mut screen=Overlay::new(gfx,st,&display)?;
    let mut shown=Shown::default();
    screen.restyle(st,motion,false,None)?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    let from=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
    p.wait(&mut screen,400)?;
    shown.panel=Some(Panel{what:What::Start,monitor:display.id,from});
    screen.refresh(st,motion,&shown,topic::ALL)?;
    let mark=|p:&mut Probe,s:&Overlay,label:&str|->Result<()> {
        let pop=s.surface(Slot::Pop).ok_or_else(Error::from_thread)?;
        let r=crate::surface::px(pop.rect,s.scale);
        check(r.x>=0. && r.y>=0. && r.right()<=s.m.w as f32 && r.bottom()<=s.m.h as f32)?;
        p.note(&format!("FRAME {label} {} {} {} {}",r.x as i32+s.m.x,r.y as i32+s.m.y,r.w as i32,r.h as i32))
    };
    p.wait(&mut screen,540)?;
    mark(&mut p,&screen,"home")?;
    p.wait(&mut screen,320)?;
    let mut updates=vec![];
    let mut sample=vec![];
    for i in 0..16 {
        let (target,label)=match i%4 {
            0=>(Some(33),"many"),1=>(None,"back-many"),2=>(Some(34),"small"),_=>(None,"back-small")
        };
        let view=screen.surface(Slot::Pop).ok_or_else(Error::from_thread)?;
        let place=view.page.order().into_iter().find(|&place|view.page.spot(place).is_some_and(|s|matches!(s.act,Act::Folder(q) if q==target))).ok_or_else(Error::from_thread)?;
        let (_,spot)=screen.spot(Slot::Pop,place).ok_or_else(Error::from_thread)?;
        let (x,y)=spot.center_point();
        let (slot,Some(hit))=screen.hit(st,x,y).ok_or_else(Error::from_thread)? else{return check(false)};
        check(slot==Slot::Pop && hit==place)?;
        let point=(x-view.rect.x,y-view.rect.y);
        screen.with(st,motion,slot,|cx,s|->Result<()>{
            s.page.hover(cx,Some(hit))?;
            s.page.press(cx,hit,Some(point))?;
            s.page.press(cx,hit,None)
        }).ok_or_else(Error::from_thread)??;
        let Some((spot,_))=screen.spot(slot,hit) else{return check(false)};
        let Act::Folder(id)=spot.act else{return check(false)};
        st.folder=id;
        let t0=Instant::now();
        let begin=p.times.len();
        screen.refresh(st,motion,&shown,topic::ALL)?;
        let us=t0.elapsed().as_micros();
        updates.push(us);
        if i<4 {
            p.wait(&mut screen,60)?;
            mark(&mut p,&screen,&format!("{label}-moving"))?;
            p.wait(&mut screen,450)?;
            mark(&mut p,&screen,label)?;
            p.wait(&mut screen,330)?;
            if i==0 {
                check(screen.with(st,motion,slot,|cx,s|s.page.scroll(cx,&What::Start,10000.)).ok_or_else(Error::from_thread)??)?;
                p.wait(&mut screen,430)?;
                mark(&mut p,&screen,"last-row")?;
                p.wait(&mut screen,330)?;
            }
        } else {
            p.wait(&mut screen,if i < 12 {255} else {68})?;
            sample.extend_from_slice(&p.times[begin..]);
        }
        p.note(&format!("PASS hit {i} {label} ({x:.1},{y:.1}) refresh_us={us}"))?;
    }
    p.wait(&mut screen,550)?;
    mark(&mut p,&screen,"settled")?;
    p.wait(&mut screen,300)?;
    updates.sort_unstable();sample.sort_unstable();
    let n=sample.len();
    check(n>2)?;
    p.note(&format!("PASS 16 group navigation hits. Refresh CPU us median={} max={}. DwmFlush loop n={} median_us={} p95_us={} max_us={}",
        updates[8],updates[15],n,sample[n/2],sample[(n-1)*95/100],sample[n-1]))
}
