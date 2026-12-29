// Lưu Ly Desktop 3.1 · 2026-12-29
#[derive(Clone, Copy)]
pub struct Change {
    pub hwnd: isize,
    pub pid: u32,
    pub monitor: isize,
    pub bounds: Rect,
    pub effect: Effect,
}

#[derive(Default)]
pub struct Watch {
    pub ready: bool,
    boxes: HashMap<isize, (u32, isize, Rect)>,
    front: isize,
    recent: Option<(isize, Instant)>,
    pending: Vec<(isize, u32, Instant, Effect)>,
    requested: Option<(isize, Instant)>,
}
impl Watch {
    fn remember(&mut self, h: isize) {
        if let Some((_, _, bounds)) = self.boxes.get_mut(&h) {
            if let Some(frame) = wins::animation_bounds(h) {
                *bounds = frame;
            }
        }
    }
    pub fn request_close(&mut self, h: isize) {
        self.remember(h);
        self.requested = Some((h, Instant::now()))
    }
    pub fn before_minimize(&mut self, h: isize) {
        self.remember(h);
        self.front = h;
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn update(&mut self, prev: &[wins::Win], list: &[wins::Win]) -> Option<Change> {
        self.observe(prev, list, wins::root_owner(wins::foreground()))
    }
    pub(crate) fn observe(
        &mut self,
        prev: &[wins::Win],
        list: &[wins::Win],
        front: isize,
    ) -> Option<Change> {
        let now = Instant::now();
        self.pending.retain(|(h, pid, at, _)| {
            now.saturating_duration_since(*at) < Duration::from_millis(320)
                && list
                    .iter()
                    .any(|w| w.hwnd == *h && w.pid == *pid && !w.minimized)
        });
        let recent = self
            .recent
            .filter(|(_, t)| now.saturating_duration_since(*t) < Duration::from_millis(420))
            .map_or(0, |x| x.0);
        let previous = self.front;
        let mut event = None;
        let closing = self
            .requested
            .filter(|(_, t)| now.saturating_duration_since(*t) < Duration::from_secs(4))
            .map(|x| x.0);
        // Only a disappeared HWND counts as a close. A hidden window, desktop change
        // or cancelled save prompt must not trigger a closing animation.
        if self.ready {
            for h in [closing.unwrap_or(0), previous, recent] {
                if h == 0 || list.iter().any(|w| w.hwnd == h) {
                    continue;
                }
                let Some(&(pid, monitor, bounds)) = self.boxes.get(&h) else {
                    continue;
                };
                if !prev
                    .iter()
                    .any(|w| w.hwnd == h && w.pid == pid && !w.minimized)
                {
                    continue;
                }
                if let Some(effect) = flight::classify(Some(false), None, !wins::exists(h), false) {
                    event = Some(Change {
                        hwnd: h,
                        pid,
                        monitor,
                        bounds,
                        effect,
                    });
                    if closing == Some(h) {
                        self.requested = None;
                    }
                    break;
                }
            }
        }
        let mut cache = HashMap::with_capacity(list.len().min(128));
        for w in list.iter().take(128) {
            let key = w.hwnd;
            let old = self
                .boxes
                .get(&key)
                .copied()
                .filter(|(pid, _, _)| *pid == w.pid);
            let active = key == front;
            // Keep only bounds and process identity, never a bitmap of user content.
            let item = if w.minimized {
                old
            } else if active || old.is_none() || old.is_some_and(|o| o.1 != w.monitor) {
                wins::animation_bounds(key).map(|r| (w.pid, w.monitor, r))
            } else {
                old
            };
            let Some((pid, monitor, bounds)) = item else {
                continue;
            };
            cache.insert(key, (pid, monitor, bounds));
            if !self.ready {
                continue;
            }
            let before = prev
                .iter()
                .find(|a| a.hwnd == key && a.pid == pid)
                .map(|a| a.minimized);
            // Some programs show the window one notification before receiving focus.
            if !active && !w.minimized {
                if let Some(kind) = flight::classify(before, Some(false), false, true) {
                    if self.pending.len() < 32 {
                        self.pending.push((key, pid, now, kind));
                    }
                }
                continue;
            }
            if w.minimized
                && key != previous
                && key != recent
                && key != prev.first().map_or(0, |a| a.hwnd)
            {
                continue;
            }
            let deferred = self
                .pending
                .iter()
                .position(|(h, p, _, _)| *h == key && *p == pid)
                .map(|i| self.pending.swap_remove(i).3);
            if let Some(effect) =
                flight::classify(before, Some(w.minimized), false, active).or(deferred)
            {
                if active || event.is_none() {
                    event = Some(Change {
                        hwnd: key,
                        pid,
                        monitor,
                        bounds,
                        effect,
                    });
                }
            }
        }
        if previous != 0
            && front != previous
            && cache.contains_key(&front)
            && self.boxes.contains_key(&previous)
        {
            self.recent = Some((previous, now));
        }
        self.boxes = cache;
        if list.iter().any(|w| w.hwnd == front) {
            self.front = front;
        } else if !self.boxes.contains_key(&previous) {
            self.front = 0;
        }
        self.ready = true;
        event
    }
}
