@echo off
setlocal
if not exist "%~dp0LuuLy.exe" (
  echo Hay giai nen day du thu muc Luu Ly truoc khi khoi phuc.
  pause
  exit /b 1
)
start "" /wait "%~dp0LuuLy.exe" --restore
exit /b %errorlevel%
