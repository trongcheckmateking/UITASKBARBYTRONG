// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
//! Lưu Ly 3.4 · tab routing and precision horizontal scrolling.
pub fn cycle(current: usize, count: usize, backwards: bool) -> Option<usize> {
    if count < 2 || current >= count {
        return None;
    }
    Some(if backwards {
        if current == 0 {
            count - 1
        } else {
            current - 1
        }
    } else {
        (current + 1) % count
    })
}
pub fn direction(a: usize, b: usize, count: usize) -> f32 {
    if a == b {
        0.
    } else if count > 2 && a == count - 1 && b == 0 {
        1.
    } else if count > 2 && b == count - 1 && a == 0 {
        -1.
    } else if a < b {
        1.
    } else {
        -1.
    }
}
/// Search only real thumbnail slots. Toolbar, text and close buttons do not
/// correspond to window indices. A filtered or missing HWND must never wrap.
pub fn neighbor(rows: &[(isize, crate::Rect)], current: isize, down: bool) -> Option<isize> {
    let here = rows.iter().find(|(h, _)| *h == current)?.1;
    let dy = if down { 1. } else { -1. };
    let score = |r: crate::Rect| (r.y - here.y).abs() * 10. + (r.cx() - here.cx()).abs();
    rows.iter().filter(|(_, r)| (r.y - here.y) * dy > 1.).min_by(|a, b| score(a.1).total_cmp(&score(b.1))).map(|(h, _)| *h)
}
/// WM_MOUSEHWHEEL uses 120 units per detent. Accumulate signed deltas so
/// backing up across the threshold cancels the preview. One switch per burst.
#[derive(Default)]
pub struct Swipe {
    last: Option<u64>,
    sum: i32,
    spent: bool,
}
#[derive(Debug, PartialEq)]
pub enum Change {
    Follow(f32),
    Commit(isize),
    Ignore,
}
impl Swipe {
    pub const IDLE: u64 = 112;
    pub fn pending(&self) -> bool {
        self.sum != 0
    }
    /// WM_MOUSEWHEEL may be interleaved with the horizontal gesture. Do not
    /// transfer that vertical tail into the next selection or mouse notch.
    pub fn owns_axis(&self, ms: u64) -> bool {
        self.pending() || self.spent && self.last.is_some_and(|last| ms >= last && ms - last <= Self::IDLE)
    }
    pub fn vertical_commit(&mut self, ms: u64) {
        self.sum = 0;
        self.spent = true;
        self.last = Some(ms);
    }
    pub fn push(&mut self, ms: u64, delta: i32) -> Change {
        if delta == 0 {
            return Change::Ignore;
        }
        if self.last.is_none_or(|t| ms < t || ms - t > 235) {
            *self = Self::default();
        }
        self.last = Some(ms);
        if self.spent {
            return Change::Ignore;
        }
        self.sum += delta.clamp(-120, 120);
        if self.sum.abs() >= 120 {
            self.spent = true;
            let step = self.sum.signum();
            self.sum = 0;
            return Change::Commit(step as isize);
        }
        Change::Follow(self.sum as f32 / 120.)
    }
    pub fn release(&mut self) -> isize {
        let d = std::mem::take(&mut self.sum);
        if d.abs() >= 64 {
            self.spent = true;
            d.signum() as isize
        } else {
            0
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opposite_movements_cancel_without_a_jump() {
        let mut s = Swipe::default();
        assert_eq!(s.push(0, 78), Change::Follow(0.65));
        assert_eq!(s.push(14, -30), Change::Follow(0.4));
        assert_eq!(s.release(), 0);
        assert!(!s.pending());
    }
    #[test]
    fn swipes_do_not_repeat_on_the_inertial_tail() {
        for sign in [-1, 1] {
            let mut s = Swipe::default();
            assert_eq!(s.push(100, sign * 120), Change::Commit(sign as isize));
            for t in 101..400 {
                assert_eq!(s.push(t, sign * 4), Change::Ignore);
            }
            assert_eq!(s.release(), 0);
            assert_eq!(s.push(650, -sign * 120), Change::Commit(-sign as isize));
        }
    }
    #[test]
    fn diagonal_input_commits_only_one_axis() {
        let mut s = Swipe::default();
        s.push(10, 72);
        assert!(s.owns_axis(20));
        assert_eq!(s.push(30, 48), Change::Commit(1));
        assert!(s.owns_axis(41));
        assert!(!s.owns_axis(200));
        s.vertical_commit(300);
        assert_eq!(s.push(322, -120), Change::Ignore);
        assert_eq!(s.push(602, -120), Change::Commit(-1));
    }
    #[test]
    fn release_and_clock_wrap() {
        for d in -119i32..120 {
            let mut s = Swipe::default();
            s.push(u32::MAX as u64, d);
            assert_eq!(s.release(), if d.abs() >= 64 { d.signum() as isize } else { 0 });
            assert_eq!(s.push(2, -120), Change::Commit(-1));
        }
    }
    #[test]
    fn vertical_movement_uses_window_identity_and_short_rows() {
        let slots = [(9, crate::rect(20., 50., 100., 88.)), (4, crate::rect(145., 50., 100., 88.)), (7, crate::rect(130., 158., 100., 88.))];
        assert_eq!(neighbor(&slots, 4, true), Some(7));
        assert_eq!(neighbor(&slots, 7, false), Some(4));
        assert_eq!(neighbor(&slots, 9, false), None);
        assert_eq!(neighbor(&slots, 55, true), None);
        assert_eq!(neighbor(&[], 55, false), None);
    }
    #[test]
    fn orders_preserve_direction_at_wrap() {
        for n in 3..=100 {
            for i in 0..n {
                for back in [false, true] {
                    let j = cycle(i, n, back).unwrap();
                    assert_eq!(cycle(j, n, !back), Some(i));
                    assert_eq!(direction(i, j, n), if back { -1. } else { 1. });
                }
            }
        }
        assert_eq!(cycle(0, 0, false), None);
        assert_eq!(cycle(0, 1, true), None);
        assert_eq!(cycle(4, 3, true), None);
    }
}
