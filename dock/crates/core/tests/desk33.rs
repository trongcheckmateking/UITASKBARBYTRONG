// Lưu Ly Desktop 3.6.1 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
// Lưu Ly Desktop 3.3 · 2026-12-29
use smooth_core::{config::{Config,Bar},desk::*};
fn entry(name:&str,stamp:u64)->FileEntry{
    FileEntry{name:name.into(),path:name.into(),bytes:13,stamp}
}
#[test]
fn media_do_not_evict_older_documents(){
    let mut s=Shelf::default();
    s.add(entry("bài tập.PDF",1));
    s.add(entry("archive.7Z",3));
    for i in 11..2500 {s.add(entry(&format!("ảnh-{i}.webp"),i));}
    assert_eq!(s.tab(0).len(),8);
    assert_eq!(s.tab(0)[0].stamp,2499);
    assert_eq!(s.tab(1)[0].name,"bài tập.PDF");
    assert_eq!(s.tab(2)[7].stamp,2492);
    assert_eq!(s.tab(3)[0].name,"archive.7Z");
}
#[test]
fn ties_are_stable_and_unknown_tab_recovers(){
    let mut s=Shelf::default();
    for name in ["z.pDF","c.jpg","b.pdf","a.pdf","file.exe"]{s.add(entry(name,80));}
    assert_eq!(s.tab(1).iter().map(|f|f.name.as_str()).collect::<Vec<_>>(),["a.pdf","b.pdf","z.pDF"]);
    assert_eq!(s.tab(222).len(),5);
}
#[test]
fn classify_last_extension_only(){
    for (name,g) in [("bài.PDF.exe",0),("file",0),("a.tar.GZ",3),("b.XLSX",1),("b.HEIC",2),("b.CRDOWNLOAD",0)]{
        assert_eq!(file_group(name),g);
    }
}
#[test]
fn scan_groups_directory_and_skips_pending(){
    let path=std::env::temp_dir().join(format!("luuly33-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&path).unwrap();
    for n in ["bài.docx","ảnh mới.png","tệp.zip","tệp khác","~draft.txt","test.crdownload","partial.part",".tmp.pdf"]{
        std::fs::write(path.join(n),b"ok").unwrap();
    }
    std::fs::create_dir(path.join("folder.docx")).unwrap();
    let s=scan(&path).unwrap();
    assert_eq!((0..4).map(|i|s.tab(i).len()).collect::<Vec<_>>(),[4,1,1,1]);
    std::fs::remove_dir_all(&path).unwrap();
    assert!(scan(&path).is_err());
}
#[test]
fn foreground_order_is_unique_and_bounded(){
    let mut r=Resume::default();
    for id in ["A","B","C","D","C","C","B","","hidden"]{r.visit(id,true,|key|key!="hidden");}
    assert_eq!(r.items(),["B","C","D"]);
    r.prune(|id|id!="C");
    assert_eq!(r.items(),["B","D"]);
}
#[test]
fn do_not_record_when_disabled_or_repeat_lookups(){
    let mut r=Resume::default();
    r.visit("A",true,|_|true);
    r.visit("A",true,|_|panic!("no catalog scan on the same focus"));
    r.visit("B",false,|_|panic!("disabled"));
    assert!(r.items().is_empty());
}
#[test]
fn resume_data_stays_out_of_user_profile(){
    let mut c=Config::parse("[bar]\nrail=2\n");
    assert!(c.bar.show_pulse&&c.bar.resume_apps);
    c.bar.resume_apps=false;c.bar.show_pulse=false;
    let saved=toml::to_string(&c).unwrap();
    assert_eq!(Config::parse(&saved).bar,c.bar);
    assert!(!saved.contains("resume_ids"));
}
#[test]
fn pulse_fits_with_four_core_shortcuts(){
    let mut b=Bar::default();b.windows_buttons=true;b.show_pulse=true;
    for (edge,w,h) in [(0,1280.,720.),(0,1279.,1080.),(2,700.,650.),(3,1366.,649.)]{
        b.rail=edge;
        b.side_grid=false;
        let expected=if edge<2 {w>=1280.}else{h>=650.};
        assert_eq!(show_pulse(&b,w,h),expected);
        b.side_grid=true;
        assert_eq!(show_pulse(&b,w,h),edge>=2 || w>=1280.);
        assert_eq!(rail_extra(&b), if edge>=2 {36.}else{0.});
        b.windows_buttons=false;assert!(!show_pulse(&b,w,h));b.windows_buttons=true;
        b.show_pulse=false;assert!(!show_pulse(&b,w,h));b.show_pulse=true;
    }
}
#[test]
fn history_is_finite_and_right_aligned(){
    assert_eq!(history(&Default::default()),[0.;60]);
    let mut h=[0.2,f32::NAN,-1.,1.5,0.75].into();
    assert_eq!(&history(&h)[55..],&[0.2,0.,0.,1.,0.75]);
    for i in 0..100 {h.push_back(i as f32/100.);}
    let values=history(&h);
    assert_eq!(values[0],0.4);assert_eq!(values[59],0.99);
}
#[test]
fn ram_handles_missing_and_out_of_range_data(){
    assert_eq!(memory_fraction(11,0),0.);
    assert_eq!(memory_fraction(11,10),1.);
    assert_eq!(memory_fraction(3,4),0.75);
}

#[test]
fn slim_side_dock_migrates_without_resetting_other_preferences() {
    assert!(!Bar::default().side_grid);
    for edge in [2,3] {
        for old in [false,true] {
            let mut cfg=Config::parse(&format!("[bar]\nrail={edge}\nside_grid={old}\nshow_sound=false\n"));
            assert_eq!(cfg.bar.rail,edge);
            assert!(!cfg.bar.side_grid && !cfg.bar.show_sound);
            assert_eq!(rail_extra(&cfg.bar),0.);
            cfg.bar.side_grid=true;
            let saved=toml::to_string(&cfg).unwrap();
            assert!(!saved.contains("side_grid"));
            assert_eq!(Config::parse(&saved).bar,cfg.bar);
        }
    }
}
