// Lưu Ly Desktop 3.4.2 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4.1 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.4 · modified 2026-12-30. See LUULY.md.
// Lưu Ly Desktop 3.2 · modified 2026-12-29. See LUULY.md.
// Modified by the Luu Ly Desktop project on 2026-12-29. See LUULY.md.
//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod bubble;
pub mod calc;
pub mod codes;
pub mod config;
pub mod pointer;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth";

pub mod desktop;

pub mod flight;
pub mod switching;
pub mod settings;
pub mod start_layout;

pub mod desk;
