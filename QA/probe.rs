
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
    st.refresh_catalog();
    // Only the dedicated Windows VM build gets this tiny fixture app.
    let helper=std::env::current_dir().map_err(|_| Error::from_thread())?.join("LLSample.exe");
    let marker=helper.with_extension("ok");
    let path=helper.to_string_lossy().to_string();
    check(helper.is_file() && !marker.exists())?;
    st.catalog[1][0]=path.clone();
    let sys=util::system_look();
    st.pal=smooth_core::color::Palette::material(true,st.accent,0.43,true);
    let motion=Motion{style:smooth_motion::Style::Springy,reduced:false,..Default::default()};
    p.note(&format!("QA synthetic fixture {}x{} scale {} system transparency {} animations {}",
        display.w, display.h, scale, sys.transparency, sys.animations))?;
    let mut screen=Overlay::new(gfx,st,&display)?;
    let mut shown=Shown::default();
    screen.restyle(st,motion,false,None)?;
    let root=screen.external_root.Parent()?;
    root.SetSize(windows_numerics::Vector2{X:display.w as f32,Y:display.h as f32})?;
    let bg=smooth_platform::image::load("Art/Alpenglow.png",1600)?;
    let image=smooth_compose::Bitmap::new(bg.w,bg.h,bg.bgra);
    let wall=gfx.layer()?;
    wall.paint(display.w as f32,display.h as f32,1.,|q|q.image(&image,q.area(),0.,1.))?;
    root.Children()?.InsertAtBottom(&wall.visual)?;
    p.note("QA test background attached. Starting visual capture.")?;
    let device=capture_device()?;
    let item=std::cell::RefCell::new(GraphicsCaptureItem::CreateFromVisual(&root)?);
    let capturing_hwnd=std::cell::Cell::new(false);
    p.note(&format!("Visual size {} x {}",item.borrow().Size()?.Width,item.borrow().Size()?.Height))?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    let from=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
    p.wait(&mut screen,400)?;
    shown.panel=Some(Panel{what:What::Start,monitor:display.id,from});
    screen.refresh(st,motion,&shown,topic::ALL)?;
    let mark=|p:&mut Probe,s:&Overlay,label:&str|->Result<()> {
        let pop=s.surface(Slot::Pop).ok_or_else(Error::from_thread)?;
        let r=crate::surface::px(pop.rect,s.scale);
        check(r.x>=0. && r.y>=0. && r.right()<=s.m.w as f32 && r.bottom()<=s.m.h as f32)?;
        let path=std::path::Path::new(file).with_file_name(format!("actual-{scale}-{label}.png"));
        let grab=||get_png(&item.borrow(),&device,&path,r.x as usize,r.y as usize,r.w as usize,r.h as usize,&gfx.compositor);
        if let Err(e)=grab(){
            if !capturing_hwnd.replace(true) {
                p.note(&format!("Switch to own test overlay HWND: {e:?}"))?;
                use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
                let interop=windows::core::factory::<GraphicsCaptureItem,IGraphicsCaptureItemInterop>()?;
                let from_window:GraphicsCaptureItem=unsafe{interop.CreateForWindow(util::hwnd(s.show))?};
                item.replace(from_window);
                grab().inspect_err(|e|{let _=p.note(&format!("Window capture error {e:?}"));})?;
            } else {
            p.note(&format!("ERROR {label}: {e:?}"))?;
            return Err(e)
            }
        }
        p.note(&format!("FRAME {label} {} {} {} {}",r.x as i32+s.m.x,r.y as i32+s.m.y,r.w as i32,r.h as i32))
    };
    p.wait(&mut screen,540)?;
    mark(&mut p,&screen,"home")?;
    check_group_targets(st,&screen)?;
    let pop=Slot::Pop;
    let page=&screen.surface(pop).ok_or_else(Error::from_thread)?.page;
    let place=page.order().into_iter().find(|&p|matches!(page.spot(p).map(|s|&s.act),Some(Act::Launch(id)) if id==&path)).ok_or_else(Error::from_thread)?;
    let (_,area)=screen.spot(pop,place).ok_or_else(Error::from_thread)?;
    let Some((_, Some(hit)))=screen.hit(st,area.cx(),area.cy()) else {return check(false)};
    let (spot,_)=screen.spot(pop,hit).ok_or_else(Error::from_thread)?;
    let Act::Launch(id)=&spot.act else {return check(false)};
    check(id==&path && st.folder.is_none())?;
    check(smooth_platform::apps::launch(id,false))?;
    for _ in 0..50 {
        if marker.exists(){break;}
        p.wait(&mut screen,60)?;
    }
    check(std::fs::read_to_string(&marker).ok().as_deref()==Some("LuuLyOk"))?;
    p.note("PASS direct launch of fixture EXE from collapsed Start group, file marker verified")?;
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
        let (x,y)=if target.is_some() {(spot.cx(),spot.y+17.)} else {spot.center_point()};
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
    // Close halfway and reverse from the current presentation value.
    let mut opens = Vec::new();
    let mut reused = 0;
    let mut root_before = screen.surface(Slot::Pop).unwrap().glass.root.clone();
    for i in 0..20 {
        shown.panel = None;
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen, if i%2==0 {54} else {84})?;
        check(screen.surface(Slot::Pop).is_none())?;
        shown.panel = Some(Panel{what:What::Start,monitor:display.id,from});
        let start = Instant::now();
        screen.refresh(st,motion,&shown,topic::ALL)?;
        let us = start.elapsed().as_micros();
        let root_now = screen.surface(Slot::Pop).unwrap().glass.root.clone();
        if root_before==root_now {reused+=1;}
        root_before=root_now;
        opens.push(us);
        p.wait(&mut screen, if i%2==0 {75} else {150})?;
    }
    p.note(&format!("REVERSE reused={reused}/20 reopen_us={opens:?}"))?;
    p.wait(&mut screen,420)?;
    mark(&mut p,&screen,"reopened")?;
    #[cfg(luuly35)]
    p.note(&format!("LIVE native effect attached={}",screen.surface(Slot::Pop).unwrap().glass.refracting()))?;
    // Full-colour wallpaper, plus a registered optical target. Only the
    // background changes between the two series, not the source scene.
    let mut target=vec![];
    for y in 0..display.h {
        for x in 0..display.w {
            let a=(x+2*y).rem_euclid(39);
            let b=(2*x-y).rem_euclid(71);
            let color:[u8;4]=if a<4 {[235,184,122,255]} else if b<3 {[139,136,222,255]} else {[95,48,28,255]};
            target.extend_from_slice(&color);
        }
    }
    let grid=smooth_compose::Bitmap::new(display.w as u32,display.h as u32,target);
    for (bg,name) in [(&image,"wall"),(&grid,"grid")] {
        for mode in ["off","soft","strong"] {
            #[cfg(luuly35)] {
                use smooth_core::config::Refraction;
                st.cfg.look.refraction = match mode {
                    "off" => Refraction::Off, "soft" => Refraction::Soft, _=> Refraction::Strong
                };
            }
            screen.restyle(st,motion,false,Some(bg))?;
            screen.refresh(st,motion,&shown,topic::ALL)?;
            p.wait(&mut screen,280)?;
            mark(&mut p,&screen,&format!("{name}-{mode}"))?;
            #[cfg(luuly35)] {
                let active=screen.surface(Slot::Pop).unwrap().glass.refracting();
                p.note(&format!("OPTICS {name} {mode} enabled={active}"))?;
                check(active==(mode!="off"))?;
            }
        }
    }
    // Same composition, two solid reference wallpapers. The RGB delta
    // measures backdrop transmission in the captured surface.
    for (v,label) in [(0u8,"black"),(255,"white")] {
        let pixels=[v,v,v,255].repeat((display.w*display.h) as usize);
        let flat=smooth_compose::Bitmap::new(display.w as u32,display.h as u32,pixels);
        screen.restyle(st,motion,false,Some(&flat))?;
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen,450)?;
        mark(&mut p,&screen,label)?;
    }
    // New Clear profile. Hold the optical input fixed while only changing
    // the actual layer underneath. Opaque or faux-glass centres fail this.
    st.cfg.look.glass=smooth_core::config::Glass::Clear;
    for (bg,label) in [(&image,"clear-wall"),(&grid,"clear-grid")] {
        wall.paint(display.w as f32,display.h as f32,1.,|q|q.image(bg,q.area(),0.,1.))?;
        screen.restyle(st,motion,false,Some(bg))?;
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen,400)?;
        mark(&mut p,&screen,label)?;
    }
    screen.restyle(st,motion,false,Some(&image))?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    for (v,label) in [(0u8,"clear-black"),(255,"clear-white")] {
        let pixels=[v,v,v,255].repeat((display.w*display.h) as usize);
        let flat=smooth_compose::Bitmap::new(display.w as u32,display.h as u32,pixels);
        wall.paint(display.w as f32,display.h as f32,1.,|q|q.image(&flat,q.area(),0.,1.))?;
        p.wait(&mut screen,450)?;
        mark(&mut p,&screen,label)?;
    }
    wall.paint(display.w as f32,display.h as f32,1.,|q|q.image(&image,q.area(),0.,1.))?;
    st.cfg.look.glass=smooth_core::config::Glass::Live;
    p.note("PASS clear test cases, constant lens texture and changing underlay")?;
    // Feed the live backdrop visual a known pattern in this diagnostic
    // build only. A host backdrop is absent from isolated visual captures.
    for mode in ["off","strong"] {
        #[cfg(luuly35)] {
            use smooth_core::config::Refraction;
            st.cfg.look.refraction=if mode=="off"{Refraction::Off}else{Refraction::Strong};
        }
        screen.restyle(st,motion,false,None)?;
        screen.refresh(st,motion,&shown,topic::ALL)?;
        let panel=screen.surface(Slot::Pop).unwrap();
        let rect=crate::surface::px(panel.rect,screen.scale);
        let target=gfx.layer()?;
        target.paint(rect.w,rect.h,1.,|q|q.image(&grid,q.area(),0.,1.))?;
        panel.glass.qa_pattern(&target)?;
        #[cfg(luuly35)] {
            p.note(&format!("VISUAL {mode} enabled={}",panel.glass.refracting()))?;
            check(panel.glass.refracting()==(mode=="strong"))?;
        }
        p.wait(&mut screen,320)?;
        mark(&mut p,&screen,&format!("visual-{mode}"))?;
    }
    st.cfg.look.night = true;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    p.wait(&mut screen,400)?;
    mark(&mut p,&screen,"warm")?;
    st.cfg.look.night = false;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    p.wait(&mut screen,400)?;
    mark(&mut p,&screen,"cool")?;
    screen.restyle(st,motion,true,None)?;
    screen.refresh(st,motion,&shown,topic::ALL)?;
    p.wait(&mut screen,200)?;
    mark(&mut p,&screen,"solid")?;
    #[cfg(luuly35)] check(!screen.surface(Slot::Pop).unwrap().glass.refracting())?;
    p.note("PASS solid fallback, wallpaper and lens target")?;
    shown.panel = None;
    st.cfg.look.glass=smooth_core::config::Glass::Clear;
    check(!st.cfg.bar.side_grid)?;
    st.tasks = (1..=5).map(|i|smooth_core::tasks::Task {id:format!("App {i}"),windows:vec![],pinned:true}).collect();
    st.cfg.bar.order.push(Island::ShowDesktop);
    screen.restyle(st,motion,false,Some(&image))?;
    for rail in [2,3] {
        st.cfg.bar.rail = rail;
        screen.refresh(st,motion,&shown,topic::ALL)?;
        p.wait(&mut screen,650)?;
        let path=std::path::Path::new(file).with_file_name(format!("dock-{scale}-{rail}.png"));
        get_png(&item.borrow(),&device,&path,0,0,display.w as usize,display.h as usize,&gfx.compositor)?;
    }
    let dock=screen.island(Island::Apps).ok_or_else(Error::from_thread)?;
    let dock=crate::surface::px(dock,screen.scale);
    for (v,name) in [(0u8,"black"),(255,"white")] {
        let pixels=[v,v,v,255].repeat((display.w*display.h) as usize);
        let flat=smooth_compose::Bitmap::new(display.w as u32,display.h as u32,pixels);
        wall.paint(display.w as f32,display.h as f32,1.,|q|q.image(&flat,q.area(),0.,1.))?;
        p.wait(&mut screen,420)?;
        let path=std::path::Path::new(file).with_file_name(format!("rail-{scale}-{name}.png"));
        get_png(&item.borrow(),&device,&path,dock.x as usize,dock.y as usize,dock.w as usize,dock.h as usize,&gfx.compositor)?;
    }
    updates.sort_unstable();sample.sort_unstable();
    let n=sample.len();
    check(n>2)?;
    p.note(&format!("PASS 16 group navigation hits. Refresh CPU us median={} max={}. DwmFlush loop n={} median_us={} p95_us={} max_us={}",
        updates[8],updates[15],n,sample[n/2],sample[(n-1)*95/100],sample[n-1]))
}

// Capture this test's composition surface only. Never read the desktop or other windows.
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice;
use windows::Graphics::Imaging::SoftwareBitmap;
use windows::Storage::Streams::{Buffer, DataReader};

fn capture_device()->Result<IDirect3DDevice> {
    unsafe {
        let mut dev = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, windows::Win32::Foundation::HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
        let dxgi = dev.ok_or_else(Error::empty)?.cast::<IDXGIDevice>()?;
        CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()
    }
}
fn get_png(item:&GraphicsCaptureItem, device:&IDirect3DDevice, path:&std::path::Path, x:usize,y:usize,w:usize,h:usize,c:&windows::UI::Composition::Compositor)->Result<()> {
    let size=item.Size()?;
    let pool=Direct3D11CaptureFramePool::CreateFreeThreaded(device,DirectXPixelFormat::B8G8R8A8UIntNormalized,2,size)?;
    let session=pool.CreateCaptureSession(item)?;
    session.StartCapture()?;
    // A visual capture requires a commit from the dispatcher hosting that visual.
    let _commit=c.RequestCommitAsync()?;
    let end=Instant::now()+Duration::from_secs(2);
    let frame=loop {
        if let Ok(f)=pool.TryGetNextFrame(){break f}
        if Instant::now()>=end {
            let _=session.Close();
            let _=pool.Close();
            return Err(Error::new(windows::Win32::Foundation::E_FAIL,"Frame pool timeout"))
        }
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m,None,0,0,PM_REMOVE).as_bool() {
                check(m.message!=WM_QUIT)?;
                let _=TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            DwmFlush()?;
        }
    };
    let copy=SoftwareBitmap::CreateCopyFromSurfaceAsync(&frame.Surface()?)?;
    let bit=copy.join()?;
    frame.Close()?;
    session.Close()?;
    pool.Close()?;
    let (width,height)=(bit.PixelWidth()? as usize,bit.PixelHeight()? as usize);
    check(x+w<=width && y+h<=height)?;
    let buffer=Buffer::Create((4*width*height) as u32)?;
    bit.CopyToBuffer(&buffer)?;
    let mut pixels=vec![0;4*width*height];
    DataReader::FromBuffer(&buffer)?.ReadBytes(&mut pixels)?;
    bit.Close()?;
    let mut bgra=Vec::with_capacity(4*w*h);
    for j in y..y+h {
        let start=4*(j*width+x);
        bgra.extend_from_slice(&pixels[start..start+4*w]);
    }
    smooth_platform::image::save_png(path,&smooth_platform::image::Pixels{w:w as u32,h:h as u32,bgra})
}
