@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
title Luu Ly 3.6.1 - Windows Sandbox
set "PS=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if not exist "%PS%" goto failed
echo Luu Ly Desktop 3.6.1 - Thu trong Windows Sandbox
echo Chay ban 3.3 trong may ao.
echo Can Windows 11 x64 da bat Windows Sandbox.
echo May ao se tat mang va clipboard, chi ghi vao thu muc ket qua moi.
echo Qua trinh khong bat tinh nang Windows hay thay doi thanh tac vu tren may chinh.
"%PS%" -NoLogo -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; if(-not (Test-Path 'Registry::HKEY_CLASSES_ROOT\.wsb') -and -not (Get-Command WindowsSandbox.exe -ErrorAction SilentlyContinue)){throw 'Chua tim thay Windows Sandbox'}; $t=Join-Path ([IO.Path]::GetTempPath()) ('LuuLy-Sandbox-'+[guid]::NewGuid().ToString('N')); $a=Join-Path $t 'App'; $b=Join-Path $t 'Ket-qua'; $f=Join-Path $t 'LuuLy.wsb'; foreach ($d in @($t,$a,$b,(Join-Path $a 'Art'),(Join-Path $a 'Engine'),(Join-Path $a 'QA'))){[void][IO.Directory]::CreateDirectory($d)}; $items=@('LuuLy.exe','Kiem-tra-Win11.cmd','Engine\smooth.exe','Engine\LICENSE.txt','QA\ShellTests.exe','QA\Run-Guest.cmd','Art\Alpenglow.png','Xem-truoc.html','Khoi-phuc.cmd','Huong-dan.txt','Kiem-thu.txt'); foreach($x in $items){Copy-Item -LiteralPath $x -Destination (Join-Path $a $x)}; Copy-Item -LiteralPath 'QA\PlatformTests.exe' -Destination (Join-Path $a 'QA\PlatformTests.exe'); $xml=Get-Content -Raw -LiteralPath 'QA\Sandbox.xml'; $xml=$xml.Replace('__LL_APP__',[System.Security.SecurityElement]::Escape($a)).Replace('__LL_OUTPUT__',[System.Security.SecurityElement]::Escape($b)); [void]([xml]$xml); Set-Content -LiteralPath $f -Value $xml -Encoding UTF8; Write-Host ('Thu muc ket qua tren may chinh: '+$b); Write-Host ('Cau hinh: '+$f); Start-Process -FilePath $f; Start-Process -FilePath explorer.exe -ArgumentList (' '+[char]34+$b+[char]34)"
if not "%errorlevel%"=="0" goto failed
echo Cho den khi cua so trong may ao bao da xong. Nhan Esc trong luc thu chuyen dong de dung phan do.
echo Neu khong thay ket qua, xem Kiem-thu.txt. Khong chay tep chuong trinh trong thu muc ket qua.
pause
popd
exit /b 0
:failed
echo Khong mo duoc Windows Sandbox. Xem Kiem-thu.txt hoac dung Kiem-tra-Win11.cmd tren Windows 11.
pause
popd
exit /b 1
