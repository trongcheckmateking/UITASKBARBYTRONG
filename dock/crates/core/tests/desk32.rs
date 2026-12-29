// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
use smooth_core::{config::*, desk::*, rect};
#[test]
fn priority() {
    assert_eq!(category("Microsoft Copilot", "Microsoft.Copilot"), 0);
    assert_eq!(category("ChatGPT", "OpenAI.ChatGPT"), 0);
    assert_eq!(category("Gemini", "Gemini"), 0);
    assert_eq!(category("Word", "MSWord"), 1);
    assert_eq!(category("Paint", "Microsoft.Paint"), 1);
    assert_eq!(category("Android Studio", "Google.AndroidStudio"), 2);
    assert_eq!(category("Zalo", "ZaloPC"), 4);
    assert_eq!(category("Airline", "AIR"), 8);
}
#[test]
fn no_missing_or_duplicate_ids() {
    let a = [
        ("ChatGPT", "A"),
        ("Edge", "Microsoft.Edge"),
        ("Office", "C"),
        ("Notepad", "D"),
        ("Claude", "E"),
    ];
    let all = catalog(a.into_iter());
    assert_eq!(all[0], ["A", "E"]);
    assert_eq!(all[1], ["Microsoft.Edge", "C"]);
    assert_eq!(all.into_iter().flatten().count(), a.len());
}
#[test]
fn snap_four_sides() {
    for (w, h) in [
        (800., 600.),
        (1366., 768.),
        (1920., 1080.),
        (3840., 2160.),
        (1080., 1920.),
    ] {
        for (f, c) in [(0.15, 1), (0.5, 0), (0.88, 2)] {
            assert_eq!(snap(w * f, h, w, h), (0, c));
            assert_eq!(snap(w * f, 0., w, h), (1, c));
            assert_eq!(snap(0., f * h, w, h), (2, c));
            assert_eq!(snap(w + 100., f * h, w, h), (3, c));
        }
    }
}
#[test]
fn side_dock_and_bubbles_inside() {
    for (w, h) in [
        (800., 600.),
        (1366., 768.),
        (1920., 1080.),
        (3840., 2160.),
        (1080., 1920.),
    ] {
        for side in [2, 3] {
            for a in 0..3 {
                for k in 1..90 {
                    let d = rail(w, h, side, a, k);
                    assert!(d.x >= 8. && d.right() <= w - 8. && d.y >= 8. && d.bottom() <= h - 7.);
                    for y in [0., h / 2., h] {
                        let pop = beside(w, h, side, rect(d.x, y, 40., 40.), (820., 600.));
                        assert!(
                            pop.x >= 8.
                                && pop.y >= 8.
                                && pop.right() <= w - 8.
                                && pop.bottom() <= h - 8.
                        );
                        assert!(pop.right() <= d.x || pop.x >= d.right());
                    }
                }
            }
        }
    }
}
#[test]
fn preferences_roundtrip() {
    let mut c = Config::default();
    c.bar.rail = 3;
    c.bar.dock_align = 1;
    c.bar.settings_tab = 4;
    c.bar.settings_scroll[4] = 1189;
    c.bar.fold_panels = false;
    c.bar.download_popup = false;
    c.bar.fullscreen_hide = false;
    c.bar.large_preview = false;
    c.bar.group_catalog = false;
    c.bar.move_dock = false;
    let text = toml::to_string(&c).unwrap();
    let next: Config = toml::from_str(&text).unwrap();
    assert_eq!(next, c);
}
#[test]
fn migrate_repair() {
    let mut c: Config = toml::from_str("[bar]\ndock_align=1\n").unwrap();
    assert!(
        c.bar.group_catalog
            && c.bar.large_preview
            && c.bar.fold_panels
            && c.bar.download_popup
            && c.bar.move_dock
            && c.bar.fullscreen_hide
    );
    c.bar.rail = 221;
    c.bar.settings_tab = 255;
    c.repair();
    assert_eq!(c.bar.settings_tab, 0);
    assert_eq!(c.bar.rail, 0);
}
fn fixture(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ll-down-{}-{}-{}",
        std::process::id(),
        label,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&path).unwrap();
    path
}
#[test]
fn downloads_only_complete_files() {
    let path = fixture("partial");
    std::fs::create_dir(path.join("folder")).unwrap();
    for s in [
        "movie.crdownload",
        "note.part",
        "x.downLOAD",
        "z.tmp",
        "o.aria2",
        ".temp",
        "~temp",
        "desktop.ini",
        "Thumbs.db",
        "Bài mới 你好.png",
    ] {
        std::fs::write(path.join(s), "abc").unwrap();
    }
    let list = recent(&path).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Bài mới 你好.png");
    assert_eq!(list[0].bytes, 3);
    assert_eq!(size(3), "3 B");
    assert_eq!(size(2097152), "2.0 MB");
    std::fs::remove_dir_all(path).unwrap();
}
#[test]
fn downloads_boundary_and_sort() {
    let path = fixture("order");
    assert!(recent(&path).unwrap().is_empty());
    for k in 1..=400 {
        let f = std::fs::File::create(path.join(format!("{k}.txt"))).unwrap();
        f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(k))
            .unwrap();
    }
    let list = recent(&path).unwrap();
    assert_eq!(list.len(), 8);
    assert_eq!(list[0].name, "400.txt");
    assert_eq!(list[7].name, "393.txt");
    assert!(list.windows(2).all(|pair| pair[0].stamp >= pair[1].stamp));
    std::fs::remove_dir_all(&path).unwrap();
    assert!(recent(&path).is_err());
}
