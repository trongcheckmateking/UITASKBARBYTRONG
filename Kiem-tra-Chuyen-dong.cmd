@echo off
setlocal EnableExtensions DisableDelayedExpansion
call "%~dp0Kiem-tra-Win11.cmd" --live
exit /b %errorlevel%
