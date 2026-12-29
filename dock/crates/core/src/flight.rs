// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.1 · 2026-12-29
//! Deterministic motion shared by the compositor, DWM thumbnails and replay tests.
use crate::{Rect, rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Open,
    Restore,
    Minimize,
    Close,
}
impl Effect {
    pub fn inward(self) -> bool {
        matches!(self, Self::Minimize | Self::Close)
    }
    pub fn milliseconds(self) -> f32 {
        match self {
            Self::Open => 235.,
            Self::Restore => 265.,
            Self::Minimize => 285.,
            Self::Close => 175.,
        }
    }
    pub fn enabled(self, b: &crate::config::Bar) -> bool {
        b.animations
            && match self {
                Self::Open => b.external_open,
                Self::Minimize | Self::Restore => b.external_minimize,
                Self::Close => b.external_close,
            }
    }
}

/// Closed means the previous handle was destroyed, not that an app was asked to close.
pub fn classify(
    before: Option<bool>,
    after: Option<bool>,
    destroyed: bool,
    front: bool,
) -> Option<Effect> {
    match (before, after) {
        (None, Some(false)) if front => Some(Effect::Open),
        (Some(true), Some(false)) if front => Some(Effect::Restore),
        (Some(false), Some(true)) => Some(Effect::Minimize),
        (Some(false), None) if destroyed => Some(Effect::Close),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub area: Rect,
    pub opacity: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub side: bool,
    pub kind: Effect,
    pub from: Rect,
    pub to: Rect,
    pub start_alpha: f32,
}
fn smooth(v: f32) -> f32 {
    let q = v.clamp(0., 1.);
    q * q * (3. - 2. * q)
}
fn valid(r: Rect) -> bool {
    [r.x, r.y, r.w, r.h]
        .iter()
        .all(|n| n.is_finite() && n.abs() < 1_000_000.)
        && r.w > 0.
        && r.h > 0.
}
pub fn on_screen(frame: Rect, monitor: Rect) -> Option<Rect> {
    if !(valid(frame) && valid(monitor)) {
        return None;
    }
    let x = monitor.x.max(frame.x);
    let y = monitor.y.max(frame.y);
    let w = monitor.right().min(frame.right()) - x;
    let h = monitor.bottom().min(frame.bottom()) - y;
    if w < 64. || h < 44. || w * h < frame.w * frame.h * 0.48 {
        return None;
    }
    Some(rect(x - monitor.x, y - monitor.y, w, h))
}
impl Path {
    pub fn new(
        kind: Effect,
        window: Rect,
        button: Rect,
        interrupt: Option<Sample>,
    ) -> Option<Self> {
        if !valid(window) || !valid(button) {
            return None;
        }
        let k = (button.w / window.w).min(button.h / window.h).min(1.);
        let icon = button.center((window.w * k).max(2.), (window.h * k).max(2.));
        let (mut from, to) = if kind.inward() {
            (window, icon)
        } else {
            (icon, window)
        };
        let mut start_alpha = if kind.inward() { 0.70 } else { 0.12 };
        if let Some(s) = interrupt.filter(|s| valid(s.area) && s.opacity.is_finite()) {
            from = s.area;
            start_alpha = s.opacity.clamp(0., 1.);
        }
        Some(Self {
            kind,
            side: false,
            from,
            to,
            start_alpha,
        })
    }
    /// The axis parallel to the dock narrows first. Time is normalized so a
    /// frame skip never lengthens the motion or changes the destination.
    pub fn side_dock(mut self, side: bool) -> Self {
        self.side = side;
        self
    }
    pub fn sample(self, t: f32) -> Sample {
        let t = if t.is_finite() { t.clamp(0., 1.) } else { 1. };
        let a = self.from;
        let b = self.to;
        if t == 0. {
            return Sample {
                area: a,
                opacity: self.start_alpha,
            };
        }
        if t == 1. {
            return Sample {
                area: b,
                opacity: 0.,
            };
        }
        let retreat = self.kind.inward();
        let phase = if retreat { t } else { 1. - t };
        let state = |bias: f32| {
            let p = smooth(phase + bias * phase * (1. - phase));
            if retreat { p } else { 1. - p }
        };
        let lerp = |x: f32, y: f32, p: f32| x + (y - x) * p;
        // Opening expands promptly. A dismissed window recedes and fades
        // near its original location. Minimize and restore are time reversals.
        let (along, across, width, height, peak, fade_at, end) = match self.kind {
            Effect::Open => (-0.22, -0.48, -0.17, -0.36, 0.64, 0.36, 0.94),
            Effect::Close => (-0.32, -0.47, -0.06, -0.15, 0.71, 0.10, 0.71),
            Effect::Minimize => (0.33, -0.24, 0.43, 0.03, 0.88, 0.60, 1.),
            Effect::Restore => (0.33, -0.24, 0.43, 0.03, 0.72, 0.44, 1.),
        };
        let x = lerp(a.cx(), b.cx(), state(if self.side { across } else { along }));
        let y = lerp(a.cy(), b.cy(), state(if self.side { along } else { across }));
        let w = lerp(a.w, b.w, state(if self.side { height } else { width })).max(1.);
        let h = lerp(a.h, b.h, state(if self.side { width } else { height })).max(1.);
        let opacity = lerp(self.start_alpha, peak, smooth(t * 4.2))
            * (1. - smooth((t - fade_at) / (end - fade_at)));
        Sample {
            area: rect(x - w * 0.5, y - h * 0.5, w, h),
            opacity,
        }
    }
}

/// A confirmed window refresh keeps the highlighted window if it is still available.
pub fn selection(before: Option<isize>, index: usize, items: &[isize]) -> usize {
    before
        .and_then(|h| items.iter().position(|x| *x == h))
        .unwrap_or_else(|| index.min(items.len().saturating_sub(1)))
}
