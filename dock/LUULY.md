# Lưu Ly Desktop 3.6.4 · 2027-01-01

The shell version labels and diagnostic heading were updated in shell/build.rs, shell/src/views/settings.rs and shell/src/diagnostics.rs. The controller now preserves the dock-specific icon size, marquee and focus preferences on restart.

# Lưu Ly Desktop 3.6.3 · 2027-01-01

The portable dock delegates updates to the Lưu Ly controller. The About page requests a check only. The upstream single-binary replacement flow is disabled in the desktop bundle. Changes in shell/src and shell/build.rs.

# Lưu Ly Desktop 3.6.2 build 1 · 2026-12-31

This build updates the settings and about labels, applies a separate reading material, reuses a compositor light animation, smooths pointer magnification and extends the Windows interaction check. Modified sources are in compose/src and shell/src.

# Lưu Ly Dock 3.6.2

Modified version of the supplied Smooth 0.6.0 sources by the Lưu Ly Desktop project, 2026-12-29. GNU GPL v3 only. See LICENSE. Upstream credits are retained.

Changes include native Windows shortcuts, desktop and tools menus, a session-only native taskbar switch, status and tray controls, window group counts and previews, drag activation, trial-mode work area placement, settings, dock animation, controller profile tests and disabling upstream updates. See Source/README.txt in the distribution for build steps.

## 2.2 input handling and diagnostic overlay

Modified by the Lưu Ly Desktop project, 2026-12-29. Retains GPL-3.0-only.
Changed gesture handling, drag cancellation and modifier sampling. Hit
testing now walks the existing layers without per-move temporary vectors.
Added a Windows composition diagnostic based on test data and a console
entry point for the separate unit test binary.

## 2.1 input, motion and test coverage

Added configurable buttons, independent clock and status items, app count
and preview controls, a motion master switch and per-effect settings.
The input handler limits volume to the speaker hit region and accumulates
horizontal and vertical steps independently by target. A touchpad preset
damps touchpad inertia, changes dwell time and raises the drag threshold.
The --render ll-qa entry exercises synthetic offscreen checks on Windows.
Core and motion tests can run on Linux. See Kiem-thu.txt in the distribution.

## Changed code

- crates/compose/src/parts.rs
- crates/compose/src/play.rs
- crates/core/src/config.rs
- crates/motion/src/lib.rs
- crates/platform/src/keys.rs
- crates/platform/src/util.rs
- crates/shell/build.rs
- crates/shell/src/acts.rs
- crates/shell/src/app.rs
- crates/shell/src/input.rs
- crates/shell/src/layout.rs
- crates/shell/src/state.rs
- crates/shell/src/surface.rs
- crates/shell/src/ui.rs
- crates/shell/src/views/bar.rs
- crates/shell/src/views/menu.rs
- crates/shell/src/views/quick.rs
- crates/shell/src/views/settings.rs

- crates/core/src/lib.rs
- crates/core/src/pointer.rs
- crates/core/tests/luuly.rs
- crates/core/tests/luuly21.toml
- crates/shell/src/overlay.rs
- crates/shell/src/render.rs
- crates/shell/src/win.rs

- crates/core/tests/luuly22.toml
- crates/core/tests/luuly_pointer.rs
- crates/shell/src/diagnostics.rs
- crates/shell/src/main.rs

## 3.0 · 2026-12-29

This derivative adds shared desktop commands for dock clicks and global keys,
a persistent window overview, folder membership in Start, search without
Vietnamese tone marks, Downloads, panel navigation, edge alignment, custom
composition transitions, tests and diagnostic views. The trial keeps the
system keyboard bindings. The upstream crate version is retained.

Changed or added since 2.2

- crates/compose/src/glass.rs
- crates/core/src/config.rs
- crates/core/src/desktop.rs
- crates/core/src/lib.rs
- crates/core/src/search.rs
- crates/core/tests/desktop30.rs
- crates/core/tests/luuly30.toml
- crates/platform/src/keys.rs
- crates/shell/build.rs
- crates/shell/src/acts.rs
- crates/shell/src/app.rs
- crates/shell/src/diagnostics.rs
- crates/shell/src/input.rs
- crates/shell/src/layout.rs
- crates/shell/src/overlay.rs
- crates/shell/src/render.rs
- crates/shell/src/search.rs
- crates/shell/src/state.rs
- crates/shell/src/surface.rs
- crates/shell/src/views/bar.rs
- crates/shell/src/views/menu.rs
- crates/shell/src/views/mod.rs
- crates/shell/src/views/settings.rs
- crates/shell/src/views/start.rs
- crates/shell/src/views/switcher.rs
- crates/shell/src/win.rs


## 3.1 · 2026-12-29

Modified by Lưu Ly Desktop under GPL-3.0-only. New optional external window
transitions, bounded DWM preview worker, per-effect switches, confirmed close
and stable overview selection, isolated diagnostic window and replay tests.
Upstream version numbers in Cargo metadata identify the original base.

- crates/core/src/config.rs
- crates/core/src/flight.rs
- crates/core/src/lib.rs
- crates/core/tests/flight.rs
- crates/core/tests/window_events.rs
- crates/motion/src/lib.rs
- crates/platform/src/wins.rs
- crates/shell/build.rs
- crates/shell/src/acts.rs
- crates/shell/src/app.rs
- crates/shell/src/diagnostics.rs
- crates/shell/src/input.rs
- crates/shell/src/main.rs
- crates/shell/src/overlay.rs
- crates/shell/src/render.rs
- crates/shell/src/scene.rs
- crates/shell/src/views/settings.rs
- crates/shell/src/window_watch.rs

## 3.2 · 2026-12-29

Lưu Ly Desktop modifies the supplied sources under GPL-3.0-only. This
release adds a vertical layout, edge grip, contextual animation paths,
recent downloads, per-page settings, grouped categories, larger previews
and an explicit login option for the portable controller. Build and
test instructions are in Source/README.txt of the main distribution.
The following files changed relative to 3.1.

- crates/compose/src/glass.rs
- crates/compose/src/parts.rs
- crates/core/src/config.rs
- crates/core/src/desk.rs
- crates/core/src/flight.rs
- crates/core/src/lib.rs
- crates/core/tests/desk32.rs
- crates/core/tests/flight.rs
- crates/platform/src/apps.rs
- crates/platform/src/taskbar.rs
- crates/shell/build.rs
- crates/shell/src/acts.rs
- crates/shell/src/app.rs
- crates/shell/src/diagnostics.rs
- crates/shell/src/input.rs
- crates/shell/src/install.rs
- crates/shell/src/jobs.rs
- crates/shell/src/layout.rs
- crates/shell/src/overlay.rs
- crates/shell/src/render.rs
- crates/shell/src/scene.rs
- crates/shell/src/state.rs
- crates/shell/src/surface.rs
- crates/shell/src/take.rs
- crates/shell/src/views/bar.rs
- crates/shell/src/views/downloads.rs
- crates/shell/src/views/mod.rs
- crates/shell/src/views/settings.rs
- crates/shell/src/views/start.rs
- crates/shell/src/views/widgets.rs

## 3.3 · 2026-12-29

Lưu Ly Desktop modifies the supplied Smooth 0.6.0 sources under GPL-3.0-only.
Added a per-session foreground app strip, a single-pass top-eight file
index for each Downloads tab, a compact performance panel and additional
host tests. The corresponding source remains in this directory. Build
from the outer repository with tools/build.py or follow Source/README.txt
in the portable archive. See the repository README for design references.

Changed files since 3.2

- crates/core/src/config.rs
- crates/core/src/desk.rs
- crates/core/tests/desk33.rs
- crates/platform/src/apps.rs
- crates/shell/build.rs
- crates/shell/src/acts.rs
- crates/shell/src/app.rs
- crates/shell/src/diagnostics.rs
- crates/shell/src/jobs.rs
- crates/shell/src/overlay.rs
- crates/shell/src/render.rs
- crates/shell/src/state.rs
- crates/shell/src/views/bar.rs
- crates/shell/src/views/downloads.rs
- crates/shell/src/views/menu.rs
- crates/shell/src/views/mod.rs
- crates/shell/src/views/pulse.rs
- crates/shell/src/views/settings.rs
- crates/shell/src/views/start.rs

## 3.4 · 2026-12-30

Modified by the Lưu Ly Desktop project. Retains GPL-3.0-only.

- compose/thumbs and motion/travel add interruptible DirectComposition
  transforms on live thumbnails. Large sets and plain DWM use simpler previews.
- core/switching and shell input, app and render route local tab commands,
  precision wheel input and selection by window identity.
- shell overlay, surface, ui, acts and views implement the icon lens, moving
  selection, tab transitions, and two virtual desktop accent layers.
- platform/keys observes the virtual desktop chord without consuming it.
  Explorer controls desktop switching. Ctrl+Tab stays local to the active app.
- core/config, settings and home expose independent controls for all five
  effects. Diagnostics and the build script include the 3.4 fixture and version.
- The optional Browser companion runs independently and needs a per-site grant.

## 3.4.1 · 2026-12-30

Modified by the Lưu Ly Desktop project. Retains GPL-3.0-only.

- core/settings and config separate navigation order from stored page IDs.
  Existing eleven-slot scroll arrays are accepted and padded for three new pages.
- shell/settings, surface, input, acts and app add grouped navigation and local
  accent-insensitive filtering of actual controls. The filter has its own scroll
  state. Switching pages or closing settings discards the query.
- Added render fixtures for pointer, tray, appearance and filtered results,
  plus native tests for navigation, control actions and layout.

## 3.4.2 · 2026-12-30

The Lưu Ly Desktop project modified Start, page transitions, configuration,
settings, glass brushes, palette, diagnostics and tests. GPL-3.0-only.
A pair of pinned parent visuals owns the screen position. Page transitions
animate only the children. Folder pivots account for scrolling and the
destination bounds. Start measures the same grid it paints, updates after
uninstallation and ignores the generic Microsoft.AutoGenerated prefix
when classifying shortcuts. Liquid Glass is opt-in and respects the system
transparency preference. The live check now exercises page changes inside
one popup, including a 72-item catalog and last-tile hit testing.

## 3.4.3 · 2026-12-30

The Lưu Ly Desktop project modified the Start scroll layer, page lifetime,
application lookup, glass reflections, tests and version labels. GPL-3.0-only.
Search and account controls share the same painted surface but follow
the moving upper and lower glass boundaries. Only the clipped grid zooms. A single outgoing page is retained for rapid
changes. Restoring a deep scroll starts directly at the visible strips.
The optional reflection animates the existing gradient brush. No desktop
capture is included in the distributed engine. The QA branch uses a
separate Windows 11 VM fixture to inspect its own synthetic panel.

## 3.6.2 · 2026-12-31

- New Clear material renders through the composition surface into the desktop.
  The central shadow is masked out. A cached wallpaper texture supplies edge
  displacement only, without reading the contents of other windows.
- LuuLy.exe now uses a cached premultiplied BGRA surface, with three panel
  tint levels. It checks for a previous copy before raising its window.

## 3.6.1 · 2026-12-31

- Side docks default to one app column including on upgrade. The optional
  second column uses the new wide_side_dock key. Network, sound and battery
  use the same glyphs as the horizontal status area. Battery shows charge.
- The Start group border opens the entire group. Each visible icon has an
  independent launch target with gaps reserved for opening the group.
- Reduced tint at low strength, refined the edge mask and expanded the
  native tests for icon hit regions and status controls.

## 3.6.0 · 2026-12-31

- The side dock uses a one or two-column layout with scrollable overflow.
  The app bar reserves the matching width and panels clear the rail.
- Group icons launch individual apps. The title and count enter the group.
- Removed external window overlays. Only the diagnostic fixture observes
  window changes. Hover previews and the switcher retain thumbnails.
- Quick settings toggle a click-through warm tint on dock monitors.
  The dock never writes to Windows Night light settings.
- The first controller preset selects refracted wallpaper. A moving
  highlight follows changes in hover targets using compositor keyframes.

## 3.5.0 · 2026-12-30

Lưu Ly Desktop modified the material palette, edge optics, backdrop effects,
configuration, previews, shell, transitions, diagnostics and build metadata.
GPL-3.0-only. The new optical code uses masked affine samples near each edge.
Wallpaper mode reads the user's wallpaper file off the UI thread. Live mode
uses Windows Composition's host backdrop. Neither mode records the desktop.
Reopening a folding panel can reuse its glass while replacing page state.
