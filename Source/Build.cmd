@echo off
setlocal
pushd "%~dp0" || exit /b 1
where zig >nul 2>&1 || (echo Can Zig 0.13.0 trong PATH. & popd & exit /b 1)
zig rc /fo ll.res ll.rc || (popd & exit /b 1)
zig c++ -target x86_64-windows-gnu -nostdlib++ -std=c++17 -fno-exceptions -fno-rtti -O2 -s -municode -Wl,--subsystem,windows -lgdiplus -luser32 -lgdi32 -lshell32 -lole32 -ldwmapi -lcomdlg32 -ladvapi32 -lcomctl32 -luxtheme -lshlwapi -lbcrypt main.cpp ll.res -luuid -lversion -lwinhttp -Wall -Wextra -o ..\LuuLy-rebuilt.exe
set "result=%errorlevel%"
popd
exit /b %result%
