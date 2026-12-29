// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 2.0, 2026-12-29.
use smooth_core::config::{Config,Island};
#[test]
fn preview_defaults_are_readable() {
    let c=Config::parse(include_str!("luuly.toml"));
    assert!(c.bar.native_start && c.bar.windows_buttons && c.bar.windows_status && c.bar.group_picker);
    assert!(c.bar.large_lens && c.bar.magnify && c.bar.all_screens && c.bar.labels);
    assert_eq!(c.general.language,"vi");
    assert!(!c.general.win_key && !c.general.updates && !c.general.alt_tab);
    assert!(!c.home.stash && !c.reads_notifications());
    assert_eq!(c.home.focus_minutes,25);
    assert_eq!(c.bar.order,vec![Island::Pill,Island::Apps,Island::Tray,Island::Status,Island::ShowDesktop]);
    assert_eq!(c.bar.icon_size,29.0);
}

#[test]
fn toggles_round_trip_independently(){
 let initial=Config::parse(include_str!("luuly.toml"));
 {
 let mut c=initial.clone();
 c.bar.native_start^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"native_start");
 }
 {
 let mut c=initial.clone();
 c.bar.windows_buttons^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"windows_buttons");
 }
 {
 let mut c=initial.clone();
 c.bar.windows_status^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"windows_status");
 }
 {
 let mut c=initial.clone();
 c.bar.group_picker^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"group_picker");
 }
 {
 let mut c=initial.clone();
 c.bar.large_lens^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"large_lens");
 }
 {
 let mut c=initial.clone();
 c.bar.all_screens^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"all_screens");
 }
 {
 let mut c=initial.clone();
 c.bar.labels^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"labels");
 }
 {
 let mut c=initial.clone();
 c.bar.show_start^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_start");
 }
 {
 let mut c=initial.clone();
 c.bar.show_search^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_search");
 }
 {
 let mut c=initial.clone();
 c.bar.show_tasks^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_tasks");
 }
 {
 let mut c=initial.clone();
 c.bar.show_widgets^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_widgets");
 }
 {
 let mut c=initial.clone();
 c.bar.show_home^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_home");
 }
 {
 let mut c=initial.clone();
 c.bar.show_tray^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_tray");
 }
 {
 let mut c=initial.clone();
 c.bar.show_language^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_language");
 }
 {
 let mut c=initial.clone();
 c.bar.show_network^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_network");
 }
 {
 let mut c=initial.clone();
 c.bar.show_sound^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_sound");
 }
 {
 let mut c=initial.clone();
 c.bar.show_battery^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_battery");
 }
 {
 let mut c=initial.clone();
 c.bar.show_time^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_time");
 }
 {
 let mut c=initial.clone();
 c.bar.show_bell^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_bell");
 }
 {
 let mut c=initial.clone();
 c.bar.show_desktop^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_desktop");
 }
 {
 let mut c=initial.clone();
 c.bar.wheel_volume^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"wheel_volume");
 }
 {
 let mut c=initial.clone();
 c.bar.wheel_guard^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"wheel_guard");
 }
 {
 let mut c=initial.clone();
 c.bar.scroll_apps^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"scroll_apps");
 }
 {
 let mut c=initial.clone();
 c.bar.horizontal_apps^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"horizontal_apps");
 }
 {
 let mut c=initial.clone();
 c.bar.touchpad^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"touchpad");
 }
 {
 let mut c=initial.clone();
 c.bar.reorder^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"reorder");
 }
 {
 let mut c=initial.clone();
 c.bar.file_hover^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"file_hover");
 }
 {
 let mut c=initial.clone();
 c.bar.middle_enabled^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"middle_enabled");
 }
 {
 let mut c=initial.clone();
 c.bar.animations^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"animations");
 }
 {
 let mut c=initial.clone();
 c.bar.bounce_icons^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"bounce_icons");
 }
 {
 let mut c=initial.clone();
 c.bar.window_hover^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"window_hover");
 }
 {
 let mut c=initial.clone();
 c.bar.window_count^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"window_count");
 }
 {
 let mut c=initial.clone();
 c.bar.show_date^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_date");
 }
 {
 let mut c=initial.clone();
 c.bar.show_pins^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"show_pins");
 }
 {
 let mut c=initial.clone();
 c.bar.slow_hover^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"slow_hover");
 }
 {
 let mut c=initial.clone();
 c.bar.hover_lift^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"hover_lift");
 }
 {
 let mut c=initial.clone();
 c.bar.middle_click_closes^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"middle_click_closes");
 }
 {
 let mut c=initial.clone();
 c.bar.press_effect^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"press_effect");
 }
 {
 let mut c=initial.clone();
 c.bar.entry_wave^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"entry_wave");
 }
 {
 let mut c=initial.clone();
 c.bar.light_effect^=true;
 let saved=toml::to_string(&c).unwrap();
 assert_eq!(Config::parse(&saved).bar,c.bar,"light_effect");
 }
}

// Controller 2.1 compatibility with the native shell
#[test]
fn controller_and_bar_agree() {
    let c=Config::parse(include_str!("luuly22.toml"));
    let b=&c.bar;
    assert_eq!(c.general.language,"vi");
    assert_eq!(b.order,vec![Island::Pill,Island::Apps,Island::Tray,Island::Status,Island::ShowDesktop]);
    assert_eq!(b.native_start,true);
    assert_eq!(b.windows_buttons,true);
    assert_eq!(b.windows_status,true);
    assert_eq!(b.group_picker,true);
    assert_eq!(b.large_lens,true);
    assert_eq!(b.all_screens,true);
    assert_eq!(b.labels,true);
    assert_eq!(b.show_start,true);
    assert_eq!(b.show_search,true);
    assert_eq!(b.show_tasks,true);
    assert_eq!(b.show_widgets,true);
    assert_eq!(b.show_home,true);
    assert_eq!(b.show_tray,true);
    assert_eq!(b.show_language,true);
    assert_eq!(b.show_network,true);
    assert_eq!(b.show_sound,true);
    assert_eq!(b.show_battery,true);
    assert_eq!(b.show_time,true);
    assert_eq!(b.show_bell,true);
    assert_eq!(b.show_desktop,true);
    assert_eq!(b.wheel_volume,true);
    assert_eq!(b.wheel_guard,false);
    assert_eq!(b.scroll_apps,false);
    assert_eq!(b.horizontal_apps,true);
    assert_eq!(b.touchpad,false);
    assert_eq!(b.reorder,true);
    assert_eq!(b.file_hover,true);
    assert_eq!(b.middle_enabled,true);
    assert_eq!(b.animations,true);
    assert_eq!(b.bounce_icons,true);
    assert_eq!(b.window_hover,true);
    assert_eq!(b.window_count,true);
    assert_eq!(b.show_date,true);
    assert_eq!(b.show_pins,true);
    assert_eq!(b.slow_hover,false);
    assert_eq!(b.hover_lift,true);
    assert_eq!(b.middle_click_closes,false);
    assert_eq!(b.press_effect,true);
    assert_eq!(b.entry_wave,true);
    assert_eq!(b.light_effect,true);
}

#[test]
fn all_on_and_all_off_preserve_flags() {
    let mut c=Config::parse(include_str!("luuly22.toml"));
    for active in [false,true] {
        let b=&mut c.bar;
        b.native_start=active;
        b.windows_buttons=active;
        b.windows_status=active;
        b.group_picker=active;
        b.large_lens=active;
        b.all_screens=active;
        b.labels=active;
        b.show_start=active;
        b.show_search=active;
        b.show_tasks=active;
        b.show_widgets=active;
        b.show_home=active;
        b.show_tray=active;
        b.show_language=active;
        b.show_network=active;
        b.show_sound=active;
        b.show_battery=active;
        b.show_time=active;
        b.show_bell=active;
        b.show_desktop=active;
        b.wheel_volume=active;
        b.wheel_guard=active;
        b.scroll_apps=active;
        b.horizontal_apps=active;
        b.touchpad=active;
        b.reorder=active;
        b.file_hover=active;
        b.middle_enabled=active;
        b.animations=active;
        b.bounce_icons=active;
        b.window_hover=active;
        b.window_count=active;
        b.show_date=active;
        b.show_pins=active;
        b.slow_hover=active;
        b.hover_lift=active;
        b.middle_click_closes=active;
        b.press_effect=active;
        b.entry_wave=active;
        b.light_effect=active;
        assert_eq!(b.has_status(),active);
        assert_eq!(b.tools(1920.),[active;3]);
        assert_eq!(b.can_adjust(true),active);
        assert_eq!(b.drag_ready(80.,1.,5.),active);
        let s=toml::to_string(&c).unwrap();
        assert_eq!(Config::parse(&s).bar,c.bar);
    }
}

#[test]
fn migrate_21_profile_without_changing_controls() {
    let old=Config::parse(include_str!("luuly21.toml"));
    let now=Config::parse(include_str!("luuly22.toml"));
    assert_eq!(old.bar,now.bar);
}
