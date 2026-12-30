// Lưu Ly Desktop 3.4.3 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
//! One set of logical dimensions for Start painting, scrolling and hit targets.
use crate::Rect;

pub const TILE: f32 = 92.;
pub const CARD_ROW: f32 = 108.;
pub const HEADER: f32 = 30.;
pub const CHROME: f32 = 18. + 48. + 12. + 10. + 40. + 18.;

pub enum Catalog {
    None,
    Apps(usize),
    Groups(usize),
}

#[derive(Clone, Copy)]
pub struct Grid {
    pub columns: usize,
    pub groups: usize,
    pub height: f32,
    pub preferred: f32,
}

impl Grid {
    pub fn tracks(width: f32) -> (usize, usize) {
        (((width / 88.) as usize).clamp(1, 6), ((width / 176.) as usize).clamp(1, 3))
    }

    pub fn new(width: f32, pins: usize, recent: usize, resume: bool, catalog: Catalog, folder: bool) -> Self {
        let (columns, groups) = Self::tracks(width);
        let rows = pins.div_ceil(columns).max(1);
        let files = if recent == 0 { 0. } else { 34. + recent.div_ceil(2) as f32 * 48. };
        let base = HEADER + files + if resume { 76. } else { 0. };
        let (all, preview) = match catalog {
            Catalog::None => (0., 0.),
            Catalog::Apps(n) => {
                let h = n.div_ceil(columns) as f32 * TILE;
                (34. + h, 34. + h.min(3. * TILE))
            }
            Catalog::Groups(n) => {
                let h = n.div_ceil(groups) as f32 * CARD_ROW;
                (40. + h, 40. + h.min(3. * CARD_ROW))
            }
        };
        let height = base + rows as f32 * TILE + all;
        let preferred = base + rows.min(if folder { 5 } else { 3 }) as f32 * TILE + preview;
        Self { columns, groups, height, preferred: preferred + CHROME }
    }
}

/// A visible card in the source page, projected onto the destination. The
/// smaller page can end before the card centre, so use the nearest edge.
pub fn pivot(card: Rect, source: Rect, target: Rect, scale: f32) -> (f32, f32) {
    let x = (source.x + card.cx() - target.x).clamp(0., target.w);
    let y = (source.y + card.cy() - target.y).clamp(0., target.h);
    ((x * scale).round(), (y * scale).round())
}

/// Centre in the scroll layer, in physical pixels. Its Offset.Y is rounded
/// separately by Body::go, so its inverse must use exactly the same rounding.
pub fn scroll_pivot(card: Rect, source: Rect, viewport: Rect, scroll: f32, scale: f32) -> (f32, f32) {
    let (x, y) = pivot(card, source, viewport, scale);
    (x, y + (scroll * scale).round())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rect;

    #[test]
    fn zoom_origin_survives_fractional_scroll_and_clipping() {
        let src = rect(92., 210., 640., 448.);
        let area = rect(110., 288., 604., 302.);
        for k in [1., 1.25, 1.5, 1.75, 2.] {
            for scroll in [0., 4.8, 71.2, 441., 1920.5] {
                for y in [0., 50., 125., 280., 420.] {
                    let q = rect(220., y, 188., 100.);
                    let (x, cy) = scroll_pivot(q, src, area, scroll, k);
                    assert_eq!(cy - (scroll * k).round(), ((y - 28.).clamp(0., area.h) * k).round());
                    assert_eq!(x, (296. * k).round());
                }
            }
        }
    }

    #[test]
    fn includes_resume_and_every_group_row() {
        let grid = Grid::new(604., 6, 6, true, Catalog::Groups(9), false);
        assert_eq!(grid.height, 30. + 92. + 178. + 76. + 40. + 324.);
        assert_eq!(grid.preferred, grid.height + CHROME);
        assert_eq!(Grid::new(604., 0, 0, false, Catalog::None, false).height, 122.);
    }

    #[test]
    fn narrow_panels_and_large_folders_scroll_to_last_row() {
        for w in [292., 352., 478., 527., 528., 604.] {
            for n in [1, 4, 5, 6, 7, 72, 73, 512] {
                let g = Grid::new(w, n, 0, false, Catalog::None, true);
                assert!(w / g.columns as f32 >= 88. && w / g.groups as f32 >= 176.);
                let y = HEADER + ((n - 1) / g.columns) as f32 * TILE;
                let viewport = (g.preferred - CHROME).min(313.);
                let scroll = (g.height - viewport).max(0.);
                assert_eq!(y + TILE - scroll, viewport);
                assert!(y >= scroll);
                assert_eq!(Grid::new(w, 1, 0, false, Catalog::Apps(n), false).height, g.height + TILE + 34.);
            }
        }
    }

    #[test]
    fn card_pivot_on_four_edges_and_fractional_dpi() {
        for k in [1., 1.25, 1.5, 1.75, 2., 2.5] {
            for (x, y, dy) in [(210., 190., 245.), (210., 12., 0.), (76., 70., 115.), (548., 70., 115.)] {
                let home = rect(x, y, 640., 690.);
                let opened = rect(x, y + dy, 640., 445.);
                let card = rect(218., 345., 192., 100.);
                let (px, py) = pivot(card, home, opened, k);
                assert!((px / k + opened.x - home.x - card.cx()).abs() <= 0.5);
                assert!((py / k + opened.y - home.y - card.cy()).abs() <= 0.5);
                assert_eq!(pivot(rect(20., -60., 90., 30.), home, opened, k).1, 0.);
                let top = rect(x, y, 640., 445.);
                assert_eq!(pivot(rect(218., 405., 192., 100.), home, top, k).1, (445. * k).round());
            }
        }
    }
}
