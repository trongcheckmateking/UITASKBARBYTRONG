// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
// Lưu Ly Desktop 3.1 · 2026-12-29
//! Non-interactive window transitions. Never resize, hide, capture or change the attributes
//! of an application window. Only the existing Lưu Ly surface receives a visual.
use crate::overlay::{Overlay, Side, Slot};
use crate::state::State;
use smooth_compose::{Gfx, Layer, glass::span};
use smooth_core::{
    Rect,
    config::Island,
    flight::{self, Effect, Path, Sample},
    rect,
};
use smooth_motion::Motion;
use smooth_platform::{util, wins};
use std::{
    collections::HashMap,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};
use windows::UI::Composition::*;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
use windows::core::*;

include!("window_watch.rs");
#[derive(Clone, Copy)]
struct Job {
    source: isize,
    pid: u32,
    host: isize,
    curve: Path,
    start: Instant,
    time: Duration,
    serial: u64,
}
impl Job {
    fn progress(self, now: Instant) -> f32 {
        (now.saturating_duration_since(self.start).as_secs_f32() / self.time.as_secs_f32())
            .clamp(0., 1.)
    }
}
struct Thumbnail(isize);
impl Drop for Thumbnail {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.0);
        }
    }
}
struct Mail {
    slot: Mutex<Option<Job>>,
    serial: AtomicU64,
    frames: AtomicU64,
}
struct Feed {
    mail: Arc<Mail>,
    wake: SyncSender<()>,
}
impl Feed {
    fn start() -> Option<Self> {
        let (wake, rx) = mpsc::sync_channel(1);
        let mail = Arc::new(Mail {
            slot: Mutex::new(None),
            serial: AtomicU64::new(0),
            frames: AtomicU64::new(0),
        });
        let thread = mail.clone();
        std::thread::Builder::new()
            .name("LuuLy DWM".into())
            .spawn(move || {
                while rx.recv().is_ok() {
                    let job = thread.slot.lock().ok().and_then(|mut x| x.take());
                    if let Some(j) = job {
                        let _ = Self::render(&thread, j);
                    }
                }
            })
            .ok()?;
        Some(Self { mail, wake })
    }
    fn cancel(&self) {
        self.mail.serial.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut slot) = self.mail.slot.lock() {
            *slot = None;
        }
    }
    fn send(&self, mut j: Job) {
        j.serial = self.mail.serial.fetch_add(1, Ordering::AcqRel) + 1;
        if let Ok(mut slot) = self.mail.slot.lock() {
            *slot = Some(j);
        }
        let _ = self.wake.try_send(());
    }
    fn render(mail: &Mail, j: Job) -> Result<()> {
        let (source, host) = (util::hwnd(j.source), util::hwnd(j.host));
        if j.progress(Instant::now()) >= 1.
            || wins::pid(source) != j.pid
            || j.pid == 0
            || wins::pid(host) != std::process::id()
            || !wins::can_preview(j.source)
        {
            return Ok(());
        }
        unsafe {
            let thumbnail = Thumbnail(DwmRegisterThumbnail(host, source)?);
            let size = DwmQueryThumbnailSourceSize(thumbnail.0)?;
            if size.cx <= 0 || size.cy <= 0 {
                return Ok(());
            }
            let mut misses = 0;
            loop {
                let now = Instant::now();
                let t = j.progress(now);
                if t >= 1.
                    || mail.serial.load(Ordering::Acquire) != j.serial
                    || !IsWindowVisible(host).as_bool()
                    || wins::pid(source) != j.pid
                    || !wins::can_preview(j.source)
                {
                    break;
                }
                let s = j.curve.sample(t);
                if s.opacity <= 0.001 && t > 0.5 { break; }
                let q = s.area;
                let ratio = (q.w / size.cx as f32).min(q.h / size.cy as f32).min(1.);
                let dest = q.center(
                    (size.cx as f32 * ratio).max(1.),
                    (size.cy as f32 * ratio).max(1.),
                );
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_OPACITY | DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE,
                    rcDestination: RECT {
                        left: dest.x.floor() as i32,
                        top: dest.y.floor() as i32,
                        right: dest.right().ceil() as i32,
                        bottom: dest.bottom().ceil() as i32,
                    },
                    opacity: (s.opacity * if j.curve.kind.inward() { 228. } else { 152. }) as u8,
                    fVisible: true.into(),
                    ..Default::default()
                };
                DwmUpdateThumbnailProperties(thumbnail.0, &p)?;
                mail.frames.fetch_add(1, Ordering::Relaxed);
                // This call can block. It never runs on the UI or input threads.
                DwmFlush()?;
                let dt = now.elapsed();
                if dt < Duration::from_millis(3) {
                    std::thread::sleep(Duration::from_millis(3) - dt);
                }
                if dt > Duration::from_millis(42) {
                    misses += 1;
                    if misses >= 2 {
                        break;
                    }
                } else {
                    misses = 0;
                }
            }
        }
        Ok(())
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.cancel();
    }
}

struct Active {
    job: Job,
    layer: Layer,
}
#[derive(Default)]
pub struct Stage {
    active: Option<Active>,
    feed: Option<Feed>,
}
impl Stage {
    pub fn stop(&mut self, parent: &ContainerVisual) {
        if let Some(f) = &self.feed {
            f.cancel();
        }
        if let Some(a) = self.active.take() {
            let _ = parent.Children().and_then(|c| c.Remove(&a.layer.visual));
        }
    }
    pub fn tick(&mut self, parent: &ContainerVisual, now: Instant) -> Option<Instant> {
        let a = self.active.as_ref()?;
        let end = a.job.start + a.job.time;
        if now >= end {
            self.stop(parent);
            None
        } else {
            Some(end)
        }
    }
    pub fn frames(&self) -> u64 {
        self.feed
            .as_ref()
            .map_or(0, |f| f.mail.frames.load(Ordering::Relaxed))
    }
    pub fn idle(&self) -> bool {
        self.active.is_none()
    }
}

impl Overlay {
    pub fn transition(&mut self, st: &State, motion: Motion, ev: Change, id: &str) -> Result<bool> {
        if self.side != Side::Here
            || self.m.id != ev.monitor
            || motion.reduced
            || !ev.effect.enabled(&st.cfg.bar)
        {
            return Ok(false);
        }
        let monitor = rect(
            self.m.x as f32,
            self.m.y as f32,
            self.m.w as f32,
            self.m.h as f32,
        );
        let Some(win) = flight::on_screen(ev.bounds, monitor) else {
            return Ok(false);
        };
        let Some(apps) = self.surface(Slot::Bar(Island::Apps)) else {
            return Ok(false);
        };
        let button = apps
            .page
            .out
            .spots
            .iter()
            .find(|s| s.pic.as_deref() == Some(id))
            .map(|s| s.r.offset(apps.rect.x, apps.rect.y))
            .unwrap_or_else(|| apps.rect.center(38., 38.));
        let button = crate::surface::px(button, self.scale);
        let now = Instant::now();
        let last =
            self.external.active.as_ref().filter(|a| {
                a.job.source == ev.hwnd && a.job.pid == ev.pid && a.job.progress(now) < 1.
            });
        let from = last.map(|a| a.job.curve.sample(a.job.progress(now)));
        let Some(curve) = Path::new(ev.effect, win, button, from) else {
            return Ok(false);
        };
        let curve = curve.side_dock(st.cfg.bar.rail >= 2);
        let duration = motion.external(ev.effect.milliseconds(), from.is_some());
        if duration.is_zero() {
            return Ok(false);
        }
        self.external.stop(&self.external_root);
        let live = st.cfg.bar.external_live
            && ev.effect != Effect::Close
            && motion.style != smooth_motion::Style::Calm
            && wins::can_preview(ev.hwnd)
            && wins::pid(util::hwnd(ev.hwnd)) == ev.pid;
        let layer = card(&self.gfx, st, id, win, curve, duration, live)?;
        self.external_root.Children()?.InsertAtTop(&layer.visual)?;
        let job = Job {
            source: ev.hwnd,
            pid: ev.pid,
            host: self.show,
            curve,
            time: duration,
            start: Instant::now(),
            serial: 0,
        };
        if live {
            if self.external.feed.is_none() {
                self.external.feed = Feed::start();
            }
            if let Some(f) = &self.external.feed {
                f.send(job);
            }
        }
        self.external.active = Some(Active { job, layer });
        Ok(true)
    }
}

/// Paint a low-cost, resolution-independent proxy once per transition. All subsequent
/// transforms run in Windows Composition. This stays visible if DWM declines a preview.
fn card(
    gfx: &Rc<Gfx>,
    st: &State,
    id: &str,
    win: Rect,
    curve: Path,
    duration: Duration,
    live: bool,
) -> Result<Layer> {
    let layer = gfx.layer()?;
    let ratio = (460. / win.w).min(290. / win.h).min(1.);
    let w = (win.w * ratio).round().max(2.);
    let h = (win.h * ratio).round().max(2.);
    let key = st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    let icon = st.icon(key);
    let pal = &st.pal;
    layer.paint(w, h, 1., |p| {
        let a = p.area();
        let radius = (w.min(h) * 0.06).clamp(1., 13.);
        p.fill_gradient(
            a,
            radius,
            &[
                (0., pal.accent.alpha(0.50)),
                (0.45, pal.card.alpha(0.66)),
                (1., pal.accent.alpha(0.22)),
            ],
            false,
        );
        p.stroke(a.inset(0.75, 0.75), radius, 1.1, pal.accent.alpha(0.68));
        let d = (w.min(h) * 0.30).min(52.);
        if let Some(b) = icon.as_deref() {
            p.image_fit(b, a.center(d, d), 0.95);
        } else {
            p.fill(a.center(d, d * 0.72), d * 0.14, pal.accent.alpha(0.75));
        }
    })?;
    let c = &gfx.compositor;
    let linear = c.CreateLinearEasingFunction()?;
    let tracks = [
        h!("Offset.X"),
        h!("Offset.Y"),
        h!("Scale.X"),
        h!("Scale.Y"),
        h!("Opacity"),
    ];
    let mut values = Vec::with_capacity(5);
    for _ in &tracks {
        values.push(c.CreateScalarKeyFrameAnimation()?);
    }
    for i in 0..=20 {
        let t = i as f32 / 20.;
        let Sample { area, opacity } = curve.sample(t);
        let row = [
            area.x,
            area.y,
            area.w / w,
            area.h / h,
            opacity * if live { 0.56 } else { 0.86 },
        ];
        for (a, v) in values.iter().zip(row) {
            a.InsertKeyFrameWithEasingFunction(t, v, &linear)?;
        }
    }
    for (name, a) in tracks.iter().zip(values.iter()) {
        a.SetDuration(span(duration))?;
        layer.visual.StartAnimation(name, a)?;
    }
    Ok(layer)
}
