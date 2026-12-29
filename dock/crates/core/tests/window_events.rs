// Lưu Ly Desktop 3.1 · 2026-12-29
//! Use the production event observer, substituting deterministic Win32 queries.
use smooth_core::{
    Rect,
    flight::{self, Effect, Effect::*},
    rect,
};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
mod wins {
    use super::*;
    pub struct Win {
        pub hwnd: isize,
        pub pid: u32,
        pub monitor: isize,
        pub minimized: bool,
    }
    pub fn foreground() -> isize {
        1
    }
    pub fn root_owner(h: isize) -> isize {
        h
    }
    pub fn animation_bounds(h: isize) -> Option<Rect> {
        (h != 8).then(|| rect(10., 20., 800., 420.))
    }
    pub fn exists(h: isize) -> bool {
        h == 9
    }
}
include!("../../shell/src/window_watch.rs");
fn w(h: isize, m: bool) -> wins::Win {
    wins::Win {
        hwnd: h,
        pid: (h + 20) as u32,
        monitor: 2,
        minimized: m,
    }
}
#[test]
fn startup_and_reset() {
    let mut watch = Watch::default();
    let list = [w(1, false), w(2, true)];
    assert!(watch.update(&[], &list).is_none());
    assert!(watch.update(&list, &list).is_none());
    watch.reset();
    assert!(watch.update(&[], &list).is_none());
}
#[test]
fn open_then_minimize_and_restore() {
    let mut watch = Watch::default();
    let list = [w(1, false)];
    let hidden = [w(1, true)];
    watch.update(&[], &[]);
    assert_eq!(watch.update(&[], &list).unwrap().effect, Open);
    watch.before_minimize(1);
    assert_eq!(watch.observe(&list, &hidden, 0).unwrap().effect, Minimize);
    assert!(watch.observe(&hidden, &hidden, 0).is_none());
    assert_eq!(watch.update(&hidden, &list).unwrap().effect, Restore);
    assert_eq!(watch.observe(&list, &[], 0).unwrap().effect, Close);
}
#[test]
fn list_precedes_focus() {
    let mut watch = Watch::default();
    let list = [w(2, false)];
    let hidden = [w(2, true)];
    watch.observe(&[], &[], 0);
    assert!(watch.observe(&[], &list, 0).is_none());
    assert_eq!(watch.observe(&list, &list, 2).unwrap().effect, Open);
    assert!(watch.observe(&list, &list, 2).is_none());
    assert_eq!(watch.observe(&list, &hidden, 0).unwrap().effect, Minimize);
    assert!(watch.observe(&hidden, &list, 0).is_none());
    assert_eq!(watch.observe(&list, &list, 2).unwrap().effect, Restore);
}
#[test]
fn focus_moves_before_minimize() {
    let mut watch = Watch::default();
    let list = [w(1, false), w(2, false)];
    let changed = [w(2, false), w(1, false)];
    let hidden = [w(2, false), w(1, true)];
    watch.update(&[], &list);
    assert!(watch.observe(&list, &changed, 2).is_none());
    let ev = watch.observe(&changed, &hidden, 2).unwrap();
    assert_eq!((ev.hwnd, ev.effect), (1, Minimize));
}
#[test]
fn focus_moves_before_destroy() {
    let mut watch = Watch::default();
    let list = [w(1, false), w(2, false)];
    watch.update(&[], &list);
    assert!(watch.observe(&list, &list, 2).is_none());
    let e = watch.observe(&list, &[w(2, false)], 2).unwrap();
    assert_eq!((e.effect, e.pid, e.hwnd, e.monitor), (Close, 21, 1, 2));
    assert_eq!(e.bounds, rect(10., 20., 800., 420.));
}
#[test]
fn no_false_close_on_cancel_or_hide() {
    let mut watch = Watch::default();
    let list = [w(9, false)];
    watch.observe(&[], &list, 9);
    watch.request_close(9);
    assert!(watch.observe(&list, &list, 9).is_none());
    assert!(watch.observe(&list, &[], 0).is_none());
}
#[test]
fn no_preview_offscreen_or_after_pid_change() {
    let mut watch = Watch::default();
    let list = [w(1, false)];
    watch.update(&[], &list);
    let mut other = w(1, true);
    other.pid += 1;
    assert!(watch.update(&list, &[other]).is_none());
    assert!(watch.observe(&[], &[w(8, false)], 8).is_none());
}
#[test]
fn pending_open_expires() {
    let mut watch = Watch::default();
    let list = [w(2, false)];
    watch.observe(&[], &[], 0);
    watch.observe(&[], &list, 0);
    watch.pending[0].2 -= Duration::from_secs(1);
    assert!(watch.observe(&list, &list, 2).is_none());
}
#[test]
fn background_request_close() {
    let mut watch = Watch::default();
    let list = [w(1, false), w(2, false)];
    watch.update(&[], &list);
    watch.request_close(2);
    assert!(watch.update(&list, &list).is_none());
    assert_eq!(watch.update(&list, &[w(1, false)]).unwrap().hwnd, 2);
}
