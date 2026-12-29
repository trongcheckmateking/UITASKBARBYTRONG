// Lưu Ly Desktop 3.0 · 2026-12-29
use smooth_core::{config::Config,desktop::*,search::score};
fn profile()->Config{toml::from_str(include_str!("luuly30.toml")).unwrap()}
#[test]
fn controller_and_shell_agree(){
    let c=profile();
    assert!(c.general.win_key && !c.bar.native_start && c.bar.navigate);
    assert_eq!(tools(&c.bar,1366.0), [true;4]);
    assert_eq!(c.bar.dock_align,0);
}
#[test]
fn folders_retain_order_and_do_not_duplicate_apps(){
    let mut c=profile();let mut apps=vec!["a".into(),"b".into(),"c".into()];
    for key in ["a","c","a","d"]{assign(&mut apps,&mut c.bar.start_groups,key.into(),Some(3));}
    assert_eq!(tiles(&apps,&c.bar.start_groups,None),[Tile::Group(3,vec!["a","c","d"]),Tile::App("b")]);
    assert_eq!(tiles(&apps,&c.bar.start_groups,Some(3)),[Tile::App("a"),Tile::App("c"),Tile::App("d")]);
    assign(&mut apps,&mut c.bar.start_groups,"a".into(),None);
    assign(&mut apps,&mut c.bar.start_groups,"c".into(),Some(1));
    assert_eq!(tiles(&apps,&c.bar.start_groups,Some(3)),[Tile::App("d")]);
    c.bar.start_pins=Some(apps);
    let value=toml::to_string(&c).unwrap();
    assert_eq!(Config::parse(&value).bar,c.bar);
}
#[test]
fn malformed_groups_and_removed_apps_are_harmless(){
    let mut c=profile();let apps=vec!["x".into()];
    c.bar.start_groups.insert("x".into(),255);
    c.bar.start_groups.insert("uninstalled".into(),2);
    assert_eq!(tiles(&apps,&c.bar.start_groups,None),[Tile::App("x")]);
    assert!(tiles(&apps,&c.bar.start_groups,Some(2)).is_empty());
}
#[test]
fn tool_breakpoints(){
    let mut c=profile();
    for mask in 0..16{
        c.bar.show_search=mask&1>0;c.bar.show_tasks=mask&2>0;c.bar.show_widgets=mask&4>0;c.bar.show_downloads=mask&8>0;
        for (w,n) in [(799,0),(800,1),(960,2),(1100,3),(1160,4)]{
            let on=tools(&c.bar,w as f32);
            assert!(on.iter().filter(|b|**b).count()<=n);
            for (i,k) in on.iter().enumerate(){assert!(!*k||mask&(1<<i)!=0);}
        }
    }
    c.bar.windows_buttons=false;assert_eq!(tools(&c.bar,2000.0),[false;4]);
}
#[test]
fn alignment_preserves_margins(){
    for w in 640..=4096{
        let w=w as f32;
        for a in 0..=2{
            let dx=align_offset(w,8.0,50.0,w-50.0,a);
            assert_eq!(dx, [0.0,-42.0,42.0][a as usize]);
            assert_eq!(align_offset(w,8.0,0.0,w,a),0.0);
        }
    }
}
#[test]
fn vietnamese_queries(){
    for (q,t) in [("tai xuong","Tải xuống"),("cua so","Cửa sổ"),("ghi chu","Ghi chú"),("hoc tap","Học tập"),("dien thoai","Điện thoại"),("tien ich","Tiện ích")]{assert!(score(q,t).is_some(),"{q}");}
}
#[test]
fn one_navigation_per_horizontal_swipe(){
    use smooth_core::pointer::{Gesture,Action};
    for dt in [4,8,12,16,24]{
        let mut g=Gesture::default();
        for sign in [-1,1]{
            let start=if sign<0{0}else{4000};
            let n:i32=(0..90).map(|i|g.feed(start+i*dt,42,"panel",Action::Group,true,sign*23,true)).sum();
            assert_eq!(n,sign);
        }
    }
}
