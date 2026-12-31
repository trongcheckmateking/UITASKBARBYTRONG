@echo off
setlocal EnableExtensions DisableDelayedExpansion
title Luu Ly - Mo ban trong thu muc nay
set "LL_NEW_ROOT=%~dp0"
if not exist "%~dp0LuuLy.exe" goto incomplete
if not exist "%~dp0SHA256SUMS.txt" goto incomplete
if not exist "%~dp0Engine\smooth.exe" goto incomplete
if not exist "%~dp0Art\Alpenglow.png" goto incomplete
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command ^
  "$ErrorActionPreference='Stop';" ^
  "try {" ^
  "$root=$env:LL_NEW_ROOT; $exe=[IO.Path]::Combine($root,'LuuLy.exe');" ^
  "if($exe.Length -gt 208){ throw 'Duong dan qua dai. Hay giai nen vao thu muc ngan hon.' };" ^
  "$list=Get-Content -LiteralPath ([IO.Path]::Combine($root,'SHA256SUMS.txt'));" ^
  "function ReadDigest($file){ $sha=[Security.Cryptography.SHA256]::Create(); try{ $stream=[IO.File]::OpenRead($file); try{ return [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','') }finally{ $stream.Dispose() } }finally{ $sha.Dispose() } };" ^
  "foreach($rel in @('LuuLy.exe','Engine/smooth.exe')){" ^
  "  $row=@($list | Where-Object { $_ -match ('^[0-9a-f]{64}  '+[regex]::Escape($rel)+'$') });" ^
  "  $bin=[IO.Path]::Combine($root,$rel);" ^
  "  if($row.Count -ne 1 -or (ReadDigest $bin) -ne $row[0].Substring(0,64)){ throw ('Tep sai phien ban. Hay giai nen lai goi moi vao thu muc rieng. '+$rel) };" ^
  "};" ^
  "function VersionOf($file){ $info=[Diagnostics.FileVersionInfo]::GetVersionInfo($file); if($info.ProductName -ne 'Luu Ly Desktop' -or $info.OriginalFilename -ne 'LuuLy.exe'){ throw ('Khong xac dinh duoc ban Luu Ly. '+$file) }; return [version]$info.FileVersion };" ^
  "$ver=VersionOf $exe; Write-Host ('Se mo Luu Ly '+$ver) -ForegroundColor Cyan; Write-Host $exe;" ^
  "$sid=[Diagnostics.Process]::GetCurrentProcess().SessionId;" ^
  "function Panels { Get-Process -Name LuuLy -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $sid } };" ^
  "$live=@(Panels); if($live.Count -gt 1){ throw 'Co nhieu phien. Hay chon Thoat han trong khay he thong roi thu lai.' };" ^
  "function Launch([string]$flags){ $psi=New-Object Diagnostics.ProcessStartInfo; $psi.FileName=$exe; $psi.WorkingDirectory=$root; $psi.Arguments=$flags; $psi.UseShellExecute=($flags -eq ''); return [Diagnostics.Process]::Start($psi) };" ^
  "$same=$false;" ^
  "if($live.Count -eq 1){" ^
  "  $old=$live[0]; $src=$old.Path; if(!$src){ throw 'Khong doc duoc duong dan. Hay chon Thoat han trong ban cu.' };" ^
  "  $current=VersionOf $src; $same=($src -eq $exe); Write-Host ('Dang chay '+$current+'  '+$src);" ^
  "  if($current -gt $ver){ throw 'Ban dang chay moi hon. Khong ha phien ban.' };" ^
  "  if(!$same){" ^
  "    $yes=Read-Host 'Dung han phien dang chay va mo ban da chon? Go Y va nhan Enter de dong y (Y/N)';" ^
  "    if($yes -ne 'Y'){ Write-Host 'Da huy. Giu nguyen ban dang chay.'; exit 2 };" ^
  "    $check=@(Panels); if($old.HasExited -or $check.Count -ne 1 -or $check[0].Id -ne $old.Id){throw 'Phien dang chay da thay doi. Hay thu lai.'};" ^
  "    $stop=Launch '--quit';" ^
  "    if(!$stop.WaitForExit(10000)){ throw 'Lenh thoat chua hoan tat. Hay kiem tra ban dang chay.' };" ^
  "    if($stop.ExitCode -ne 0){ throw ('Lenh thoat bi tu choi. Ma loi '+$stop.ExitCode) };" ^
  "    if(!$old.WaitForExit(25000)){ throw 'Ban cu chua thoat. Hay chon Thoat han trong cua so cu roi thu lai.' };" ^
  "    $engine=[IO.Path]::Combine([IO.Path]::GetDirectoryName($src),'Engine\smooth.exe');" ^
  "    foreach($dock in @(Get-Process -Name smooth -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $sid -and $_.Path -eq $engine })){" ^
  "      if(!$dock.WaitForExit(6000)){ throw 'Dock cu van con chay. Chay Khoi-phuc.cmd roi thu lai.' };" ^
  "    };" ^
  "  };" ^
  "};" ^
  "if(!$same -and @(Panels).Count){ throw 'Mot phien khac vua khoi dong. Hay thu lai.' };" ^
  "$p=Launch ''; if($same){$p=$old};" ^
  "for($i=0;$i -lt 120;$i++){ $p.Refresh(); if($p.HasExited -or $p.MainWindowTitle -like 'L* Ly Desktop'){break}; Start-Sleep -Milliseconds 100 };" ^
  "$now=@(Panels); if($p.HasExited -or $p.MainWindowTitle -notlike 'L* Ly Desktop' -or $p.Path -ne $exe -or !($now.Id -contains $p.Id)){ throw 'Chua xac nhan duoc cua so moi. Kiem tra khay he thong va so phien ban.' };" ^
  "Write-Host ('Da mo dung Luu Ly '+$ver+'  PID '+$p.Id) -ForegroundColor Green;" ^
  "$run=(Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name LuuLyDesktop -ErrorAction SilentlyContinue).LuuLyDesktop;" ^
  "if($run -and $run -ne ([string][char]34+$exe+[char]34+' --background')){" ^
  " Write-Warning ('Khoi dong cung Windows dang tro den duong dan khac. '+$run);" ^
  " Write-Host 'Neu muon tu mo ban moi, bat Khoi dong cung Windows trong Cai dat dock cua ban moi.';" ^
  " [void](Read-Host 'Nhan Enter de dong cua so nay');" ^
  "}; exit 0" ^
  "} catch { Write-Host $_.Exception.Message -ForegroundColor Yellow; exit 1 }"
set "rc=%errorlevel%"
if "%rc%"=="0" exit /b 0
if "%rc%"=="2" exit /b 2
echo Khong ep tat tien trinh. Ban co the chon Thoat han roi mo LuuLy.exe thu cong.
pause
exit /b 1
:incomplete
echo Hay giai nen tat ca tep trong goi Luu Ly vao mot thu muc moi, sau do chay lai.
pause
exit /b 1
