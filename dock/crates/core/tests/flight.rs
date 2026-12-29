// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.1 · 2026-12-29
use Effect::*;
use smooth_core::{config::Bar, flight::*, rect};
const ALL: [Effect; 4] = [Open, Restore, Minimize, Close];
#[test]
fn close_is_confirmed() {
    assert_eq!(classify(Some(false), None, false, false), None);
    assert_eq!(classify(Some(false), None, true, false), Some(Close));
    assert_eq!(classify(Some(false), Some(false), false, true), None);
    assert_eq!(classify(Some(true), None, true, false), None);
}
#[test]
fn external_transitions() {
    assert_eq!(
        classify(Some(false), Some(true), false, false),
        Some(Minimize)
    );
    assert_eq!(
        classify(Some(true), Some(false), false, true),
        Some(Restore)
    );
    assert_eq!(classify(None, Some(false), false, true), Some(Open));
    assert_eq!(classify(None, Some(false), false, false), None);
    assert_eq!(classify(None, Some(true), false, true), None);
}
#[test]
fn toggles_and_motion_master() {
    let mut b = Bar::default();
    for mask in 0..16 {
        b.animations = mask & 1 != 0;
        b.external_open = mask & 2 != 0;
        b.external_minimize = mask & 4 != 0;
        b.external_close = mask & 8 != 0;
        for (k, bit) in [(Open, 2), (Minimize, 4), (Restore, 4), (Close, 8)] {
            assert_eq!(k.enabled(&b), mask & 1 != 0 && mask & bit != 0);
        }
    }
}
#[test]
fn negative_coordinates_and_outside() {
    let m = rect(-1920., -220., 1920., 1080.);
    assert_eq!(
        on_screen(rect(-1910., -200., 800., 500.), m),
        Some(rect(10., 20., 800., 500.))
    );
    assert_eq!(
        on_screen(rect(-1940., -250., 800., 500.), m),
        Some(rect(0., 0., 780., 470.))
    );
    assert_eq!(on_screen(rect(-25., 0., 800., 500.), m), None);
    assert_eq!(on_screen(rect(-32000., -32000., 800., 500.), m), None);
    assert_eq!(on_screen(rect(-1920., 12., 0., 0.), m), None);
}
#[test]
fn all_anchor_and_refresh_rate_combinations() {
    for (w, h) in [
        (800., 600.),
        (1366., 768.),
        (1920., 1080.),
        (3840., 2160.),
        (5120., 1440.),
    ] {
        for scale in [1., 1.25, 1.5, 1.75, 2.] {
            for x in [50., w / 2., w - 50.] {
                for y in [50., h - 50.] {
                    for hz in [60., 90., 120., 144., 165., 240.] {
                        for k in ALL {
                            let frame = rect(20., 30., w * 0.83, h * 0.82);
                            let path = Path::new(
                                k,
                                frame,
                                rect(x - 21. * scale, y - 21. * scale, 42. * scale, 42. * scale),
                                None,
                            )
                            .unwrap();
                            let n = (hz * k.milliseconds() / 1000.).ceil() as u32;
                            let mut old = path.from;
                            for tick in 0..=n {
                                let s = path.sample(tick as f32 / n as f32);
                                assert!(
                                    s.area.w >= 1.
                                        && s.area.h >= 1.
                                        && s.area.cx().is_finite()
                                        && s.area.cy().is_finite()
                                );
                                assert!((0.0..=1.0).contains(&s.opacity));
                                if k.inward() {
                                    assert!(s.area.w <= old.w + 0.01 && s.area.h <= old.h + 0.01)
                                } else {
                                    assert!(s.area.w >= old.w - 0.01 && s.area.h >= old.h - 0.01)
                                }
                                old = s.area;
                            }
                            assert_eq!(old, path.to);
                            assert_eq!(path.sample(4.).opacity, 0.);
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn reversal_is_continuous() {
    let frame = rect(130., 60., 1200., 770.);
    let dock = rect(30., 880., 50., 46.);
    let mut p = Path::new(Minimize, frame, dock, None).unwrap();
    for i in 0..1000 {
        let s = p.sample((i * 43 % 99 + 1) as f32 / 100.);
        p = Path::new(
            if i % 2 == 0 { Restore } else { Minimize },
            frame,
            dock,
            Some(s),
        )
        .unwrap();
        assert_eq!(s.area, p.sample(0.).area);
        assert_eq!(s.opacity, p.sample(0.).opacity);
    }
}
#[test]
fn invalid_geometry_cannot_be_scheduled() {
    for n in [f32::NAN, f32::INFINITY, -1., 0.] {
        assert!(Path::new(Open, rect(0., 0., n, 100.), rect(10., 10., 20., 20.), None).is_none());
    }
}
#[test]
fn overview_keeps_target() {
    assert_eq!(selection(Some(50), 1, &[50, 80]), 0);
    assert_eq!(selection(Some(50), 0, &[90, 50, 80]), 1);
    assert_eq!(selection(Some(50), 2, &[10, 20]), 1);
    assert_eq!(selection(Some(50), 1, &[]), 0);
}

#[test]
fn four_edges_and_axes() {
    let win=rect(170.,90.,990.,520.);
    for (button,side) in [(rect(420.,5.,40.,40.),false),(rect(420.,720.,40.,40.),false),
                          (rect(8.,300.,40.,40.),true),(rect(1300.,300.,40.,40.),true)] {
        let path=|k| Path::new(k,win,button,None).unwrap().side_dock(side);
        let p=path(Minimize);
        let q=path(Restore);
        for i in 0..=100 {
            let t=i as f32/100.;
            let a=p.sample(t).area;
            let b=q.sample(1.-t).area;
            for (x,y) in [(a.x,b.x),(a.y,b.y),(a.w,b.w),(a.h,b.h)] {
                assert!((x-y).abs()<0.001);
            }
        }
        let s=p.sample(0.5).area;
        assert_eq!(s.h/win.h < s.w/win.w,side);
        assert!(path(Open).sample(0.4).area.w>q.sample(0.4).area.w);
        assert!(path(Close).sample(0.6).opacity<p.sample(0.6).opacity*0.25);
    }
}
#[test]
fn desktop_motion_interrupts_from_current_position_on_any_edge(){
    for side in [true,false] {
        for k in ALL {
            let win=rect(12.,500.,222.,333.);
            let button=rect(19.,123.,40.,40.);
            let p=Path::new(k,win,button,None).unwrap().side_dock(side);
            for frame in 1..100 {
                let current=p.sample(frame as f32/100.);
                for next in ALL {
                    let resume=Path::new(next,win,button,Some(current)).unwrap().side_dock(!side).sample(0.);
                    assert_eq!(current.area,resume.area);
                    assert_eq!(current.opacity,resume.opacity);
                }
            }
        }
    }
}
