Lưu Ly Desktop 3.4.3 for Windows 11 x64

Run python tools/build.py from the outer directory. See README.md for
the toolchain. This builds the full archive including the Rust dock, its
Windows tests and the C++17 Win32 controller.

The modified Smooth 0.6.0 dock, its Cargo.lock, changes and notices are
in dock/. Original project https://github.com/fursonek/smooth/tree/v0.6.0
See dock/LICENSE (GPL-3.0-only) and dock/LUULY.md.

The build script stages a copy of the controller sources, runs PinEngine.py
on that copy to bind it to the freshly built Engine/smooth.exe, builds the
controller and creates the matching Windows QA script. The source in the
portable archive is the pinned copy. To rebuild only the controller in an
extracted archive, run Source\Build.cmd with Zig 0.13.0 on Windows. It
writes LuuLy-rebuilt.exe. Build the full archive again to refresh all four
checksums and the QA launcher after modifying any executable.

The 3.4.3 browser companion is optional and uses per-site permissions.
Source/test_tabs.py covers the preview, test_tab_motion.py uses a mock
extension interface, and test_browser.py requires CHROME_FOR_TESTING.
The Windows-only integration sequence is in Kiem-tra-Chuyen-dong.cmd.
