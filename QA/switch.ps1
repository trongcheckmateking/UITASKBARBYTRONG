# Only run on a new, disposable Windows runner with no previous Luu Ly session.
$ErrorActionPreference = 'Stop'
$os=Get-CimInstance Win32_OperatingSystem
Write-Host "$($os.Caption) $($os.Version) $env:RUNNER_ARCH"
if ($os.Caption -notmatch 'Windows 11' -or (Get-Process LuuLy -ErrorAction SilentlyContinue)) {throw 'Need fresh Win11 guest'}
$zip=Get-Item archive/*.zip
if ((Get-FileHash -LiteralPath $zip.FullName).Hash -ne '1866d676e6f701d34e5430f32d66f44574892796d30254c0ca5a4560419d08aa'){throw 'Unexpected package'}
$dir=Join-Path $env:RUNNER_TEMP 'test luu ly'
Expand-Archive -LiteralPath $zip.FullName -DestinationPath $dir
$old=Join-Path $dir 'LuuLy'
$new=Join-Path $dir 'Mới & test (1) !'
Copy-Item -LiteralPath $old -Destination $new -Recurse
$cmd=Join-Path $new 'Mo-ban-moi.cmd'
$src=[IO.File]::ReadAllText((Get-Item Mo-ban-moi.cmd).FullName)
[IO.File]::WriteAllText($cmd,($src -replace "\r?\n","$([char]13)$([char]10)"),[Text.Encoding]::ASCII)
$oldexe=Join-Path $old 'LuuLy.exe'
$exe=Join-Path $new 'LuuLy.exe'
Set-Location -LiteralPath $new
function CheckLaunch($answer, $code) {
    Write-Host "Launching with $answer, expecting code $code"
    Set-Content -Path 'answer.txt' -Value $answer -Encoding ascii
    $output='test-'+[Guid]::NewGuid().ToString('N')+'.txt'
    & cmd.exe /d /c "Mo-ban-moi.cmd <answer.txt >$output 2>&1"
    $lines=Get-Content -LiteralPath $output
    $lines | Out-Host
    if ($code -eq 1 -and !(($lines -join ' ') -match 'Tep sai phien ban|Hay giai nen tat ca')){throw 'Unexpected preflight failure'}
    if ($LASTEXITCODE -ne $code){throw "Unexpected exit code $LASTEXITCODE, wanted $code"}
}
Add-Type -Name Win -Namespace LL -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)] public static extern System.IntPtr FindWindow(string name, string title);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsIconic(System.IntPtr hwnd);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr hwnd);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr hwnd, out uint pid);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr hwnd, uint msg, System.IntPtr wp, System.IntPtr lp);
'@
function PanelHandle { return [LL.Win]::FindWindow('LuuLyDesk.V1','Lưu Ly Desktop') }
function ConfirmPanel($which) {
    $live=@(Get-Process -Name LuuLy -ErrorAction SilentlyContinue)
    $h=PanelHandle
    [uint32] $ownerId=0
    [void][LL.Win]::GetWindowThreadProcessId($h,[ref]$ownerId)
    if ($live.Count -ne 1 -or $live[0].Path -ne $which -or $ownerId -ne $live[0].Id -or ![LL.Win]::IsWindowVisible($h)) {throw "Unexpected panel for $which"}
    return $live[0].Id
}
try {
    $before=Start-Process -FilePath $oldexe -WorkingDirectory $old -PassThru
    Start-Sleep 2
    if ((ConfirmPanel $oldexe) -ne $before.Id){throw 'Setup failed'}
    Rename-Item -LiteralPath 'Art\Alpenglow.png' -NewName 'save.png'
    CheckLaunch 'N' 1
    Rename-Item -LiteralPath 'Art\save.png' -NewName 'Alpenglow.png'
    $manifest=Get-Content -Raw SHA256SUMS.txt
    Set-Content SHA256SUMS.txt -Value ('0'*64+'  LuuLy.exe') -Encoding ascii
    CheckLaunch 'N' 1
    Set-Content SHA256SUMS.txt -Value $manifest -Encoding ascii
    if ((ConfirmPanel $oldexe) -ne $before.Id){throw 'Preflight stopped original'}
    Write-Host 'PASS incomplete folder and hash mismatch both preserve old instance'
    CheckLaunch 'N' 2
    if ((ConfirmPanel $oldexe) -ne $before.Id){throw 'Cancellation stopped original'}
    Write-Host 'PASS decline preserves old PID'
    $handle=PanelHandle
    if (![LL.Win]::PostMessage($handle,16,[IntPtr]::Zero,[IntPtr]::Zero)){ throw 'Cannot close panel' }
    Start-Sleep -Milliseconds 500
    if ($before.HasExited -or (PanelHandle) -ne $handle){throw 'Expected resident session'}
    if (![LL.Win]::IsWindowVisible($handle)) {
        Write-Host 'PASS original controller is resident and hidden after close'
    } elseif ([LL.Win]::IsIconic($handle)) {
        Write-Host 'PASS original controller is resident and minimized after close'
    } else { throw 'Original panel still visible' }
    CheckLaunch 'Y' 0
    if (!$before.WaitForExit(3000)){throw 'Original still open'}
    $newId=ConfirmPanel $exe
    Write-Host 'PASS old instance exited, new folder and visible window verified'
    CheckLaunch 'N' 0
    Start-Sleep -Milliseconds 400
    if ((ConfirmPanel $exe) -ne $newId){throw 'Duplicate panel'}
    Write-Host 'PASS opening twice preserves new PID'
    Start-Process -FilePath $exe -ArgumentList '--quit' -Wait
    Start-Sleep -Seconds 1
    CheckLaunch 'N' 0
    $newId=ConfirmPanel $exe
    Write-Host 'PASS fresh launch without old instance'
} finally {
    Start-Process -FilePath $exe -ArgumentList '--quit' -Wait
}
