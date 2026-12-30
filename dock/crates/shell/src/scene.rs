// Lưu Ly Desktop 3.6.0 · modified 2026-12-31. See LUULY.md.
//! Only diagnostics watch the disposable test window. Actual applications
//! use the platform's native transitions. No second window or icon animation.
use smooth_core::{Rect, flight::{self, Effect}};
use smooth_platform::wins;
use std::{collections::HashMap, time::{Duration, Instant}};

include!("window_watch.rs");
