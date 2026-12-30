@echo off
setlocal
cd /d C:\LuuLyQA || exit /b 1
call Kiem-tra-Win11.cmd --sandbox
set "RC=%errorlevel%"
echo Luu Ly Desktop 3.5.0 exit %RC% > "C:\LuuLyOutput\Tong-hop.txt"
echo Da xong. Xem Run-3.5.0\Ket-qua.txt trong thu muc ket qua tren may chinh.
pause
exit /b %RC%
