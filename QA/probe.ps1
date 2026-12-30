$ErrorActionPreference='Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_OS -ne 'Windows' -or $env:GITHUB_REF -ne 'refs/heads/qa/luuly-win11') { throw 'Hosted QA branch only' }
$env:SMOOTH_HOME = Join-Path $env:RUNNER_TEMP "LuuLy-Settings"
$exe = Resolve-Path dock\target\x86_64-pc-windows-msvc\release\smooth.exe
foreach ($k in '1.25','1') {
  $report="qa-output/probe-$k.txt"
  $p=Start-Process $exe -ArgumentList '--render','ll-start-probe',$report,'vi',"scale=$k" -PassThru
  if (!$p.WaitForExit(60000)) {$p.Kill();throw 'Timed out waiting for diagnostic process'}
  Get-Content -LiteralPath $report
  if ($p.ExitCode -or !(Select-String -Quiet -Path $report -Pattern 'PASS 16 group')) {throw "Start navigation probe failed ($($p.ExitCode))"}
  if (@(Get-ChildItem -Path qa-output -Filter "actual-$k-*.png").Count -ne 21) {throw "Wrong number of test images"}
}
