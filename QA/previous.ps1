# End-to-end test with the *released* 3.6.3 launcher on a clean GitHub VM.
# Stop at "Open new version". The separate migration suite tests that launch.
$ErrorActionPreference = 'Stop'
$profileDir = Join-Path $env:LOCALAPPDATA LuuLyDesktop
if ($env:GITHUB_ACTIONS -ne 'true' -or (Get-CimInstance Win32_OperatingSystem).Caption -notmatch 'Windows 11' -or
    (Test-Path -LiteralPath $profileDir) -or (Get-Process LuuLy,smooth -ErrorAction SilentlyContinue)) {
    throw 'Requires a clean Windows 11 VM'
}
$version = ((Get-Content -LiteralPath updates/win-x64.txt -Raw).Trim() -split ' ')[1]
if ($version -notmatch '^\d+\.\d+\.\d+$') {throw 'Unexpected release version'}
$zip = Join-Path $env:RUNNER_TEMP 'previous.zip'
curl.exe -fsSL --retry 3 --proto '=https' --proto-redir '=https' -o $zip 'https://github.com/trongcheckmateking/UITASKBARBYTRONG/releases/download/v3.6.3/LuuLy-Desktop-3.6.3-Win11-x64.zip'
if ($LASTEXITCODE -or (Get-FileHash -LiteralPath $zip).Hash -ne '565b05a8b1d32e02b455f0baf7bf9789967752dcafb4f2e3bd4212aea272360e') {
    throw 'Unrecognized previous release'
}
$dir = Join-Path $env:RUNNER_TEMP 'Previous version'
Expand-Archive -LiteralPath $zip -DestinationPath $dir
$old = Join-Path $dir 'LuuLy\LuuLy.exe'
Add-Type -Name Buttons -Namespace LL -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)] public static extern System.IntPtr FindWindow(string cls,string title);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool GetClientRect(System.IntPtr hwnd,[System.Runtime.InteropServices.Out] int[] rect);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr hwnd,uint msg,System.IntPtr wp,System.IntPtr lp);
'@
function WaitFor([string]$name,[ScriptBlock]$test,[int]$limit=45) {
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do {
        if (& $test) {Write-Host "PASS $name";return}
        Start-Sleep -Milliseconds 250
    } while ($watch.Elapsed.TotalSeconds -lt $limit)
    throw "Timeout waiting for $name"
}
function Panel { [LL.Buttons]::FindWindow('LuuLyDesk.V1','Lưu Ly Desktop') }
function ClickUpdate {
    $hwnd = Panel
    [int[]]$r = 0,0,0,0
    if (![LL.Buttons]::GetClientRect($hwnd,$r)) {throw 'Missing 3.6.3 controller'}
    $pt = [int][Math]::Round(364*$r[2]/544) + 65536*[int][Math]::Round(594*$r[3]/674)
    if (![LL.Buttons]::PostMessage($hwnd,513,1,$pt) -or ![LL.Buttons]::PostMessage($hwnd,514,0,$pt)) {throw 'Update click failed'}
}
$app=Start-Process -FilePath $old -PassThru
try {
    WaitFor '3.6.3 controller' { !$app.HasExited -and (Panel) -ne [IntPtr]::Zero }
    Start-Sleep -Seconds 1
    ClickUpdate
    WaitFor '3.6.3 checked the live channel' {
        (Get-Content -Raw -LiteralPath "$profileDir\settings.ini" -ErrorAction SilentlyContinue) -match 'lastUpdateDay\s*=\s*\d+'
    }
    Start-Sleep -Milliseconds 500
    ClickUpdate
    $folders = "$profileDir\Versions\$version-*"
    WaitFor "3.6.3 fetched and staged $version" {
        (Test-Path "$folders\LuuLy\LuuLy.exe") -and !(Test-Path "$folders\package.zip")
    } 120
    $stage = (Get-Item "$folders\LuuLy").FullName
    if ($app.HasExited -or (Get-Item -LiteralPath "$stage\LuuLy.exe").VersionInfo.FileVersion -ne "$version.0" -or
        !(Test-Path -LiteralPath "$stage\Art\Alpenglow.png")) {throw 'Unexpected staged application'}
    $sums = Get-Content -LiteralPath "$stage\SHA256SUMS.txt"
    if ($sums.Count -ne 4) {throw 'Missing executable hashes'}
    foreach ($row in $sums) {
        $sha,$file=$row -split '  '
        if ((Get-FileHash -LiteralPath "$stage\$file").Hash -ne $sha) {throw "Wrong hash for $file"}
    }
    Write-Host 'PASS 4 staged binary hashes, artwork and previous controller still running'
} finally {
    if (!$app.HasExited) {
        Start-Process -FilePath $old -ArgumentList '--quit' -Wait
        if (!$app.WaitForExit(12000)) {throw 'Previous controller did not quit'}
    }
}
