$ErrorActionPreference='Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_OS -ne 'Windows' -or $env:GITHUB_REF -ne 'refs/heads/qa/luuly-win11') { throw 'Hosted QA branch only' }
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$env:SMOOTH_HOME = Join-Path $env:RUNNER_TEMP "LuuLy-Settings"
$exe = Resolve-Path dock\target\x86_64-pc-windows-msvc\release\smooth.exe
$bg = [System.Drawing.Image]::FromFile((Resolve-Path Art\Alpenglow.png).Path)
$window = [System.Windows.Forms.Form]::new()
$window.FormBorderStyle='None'
$window.StartPosition='Manual'
$screen=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$window.Bounds=$screen
$window.BackgroundImage=$bg
$window.BackgroundImageLayout='Stretch'
$window.TopMost=$true
try {
  $window.Show()
  $window.Activate()
  $window.Refresh()
  [System.Windows.Forms.Application]::DoEvents()
  foreach ($k in '1.25','1') {
    $report="qa-output/probe-$k.txt"
    $seen=@{}
    $p=Start-Process $exe -ArgumentList '--render','ll-start-probe',$report,'vi',"scale=$k" -PassThru
    $timeout=[datetime]::UtcNow.AddSeconds(45)
    while (!$p.HasExited -and [datetime]::UtcNow -lt $timeout) {
      [System.Windows.Forms.Application]::DoEvents()
      if (Test-Path $report) {
        $line=Get-Content -LiteralPath $report -Tail 1
        if ($line -match '^FRAME ([a-z-]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+)$') {
          $label=$Matches[1]
          if (!$seen.ContainsKey($label) -and $window.ContainsFocus) {
            $x=[int]$Matches[2]; $y=[int]$Matches[3]; $w=[int]$Matches[4]; $h=[int]$Matches[5]
            $roi=[System.Drawing.Rectangle]::new($x,$y,$w,$h)
            if (!$window.Bounds.Contains($roi)) { throw 'Test panel outside synthetic background' }
            $bitmap=[System.Drawing.Bitmap]::new($w,$h)
            $g=[System.Drawing.Graphics]::FromImage($bitmap)
            try {
              $g.CopyFromScreen($x,$y,0,0,$bitmap.Size)
              $bitmap.Save((Join-Path $pwd "qa-output/actual-$k-$label.png"),[System.Drawing.Imaging.ImageFormat]::Png)
              $seen[$label]=$true
            } finally { $g.Dispose();$bitmap.Dispose() }
          }
        }
      }
      Start-Sleep -Milliseconds 12
    }
    if (!$p.HasExited) { $p.Kill();throw 'Timed out waiting for diagnostic process' }
    Get-Content -LiteralPath $report
    Write-Host "Captured $($seen.Count) test panel crops from synthetic background"
    if ($p.ExitCode -or !(Select-String -Quiet -Path $report -Pattern 'PASS 16 group')) {throw "Start navigation probe failed ($($p.ExitCode))"}
    if (!$seen.ContainsKey('small') -or !$seen.ContainsKey('many') -or !$seen.ContainsKey('settled')) { throw 'Panel images missing' }
  }
} finally {
  $window.Close()
  $window.Dispose()
  $bg.Dispose()
}
