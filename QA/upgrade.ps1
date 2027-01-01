# Integration test runs ONLY on a disposable, clean Windows 11 Actions VM.
$ErrorActionPreference='Stop'
$os=Get-CimInstance Win32_OperatingSystem
if ($env:GITHUB_ACTIONS -ne 'true' -or $os.Caption -notmatch 'Windows 11') {throw 'Requires a clean Windows 11 VM'}
Write-Host "$($os.Caption) $($os.Version) $env:RUNNER_ARCH"
$profileDir=Join-Path $env:LOCALAPPDATA LuuLyDesktop
$reg='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$approved='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
function Entry($key) { (Get-ItemProperty -LiteralPath $key -Name LuuLyDesktop -ErrorAction SilentlyContinue).LuuLyDesktop }
if ((Test-Path $profileDir) -or (Entry $reg) -or (Entry $approved) -or (Get-Process LuuLy,smooth -ErrorAction SilentlyContinue)) {throw 'Requires empty profile'}
$previous=Get-Item legacy/*.zip
$release=Get-Item current/*.zip
$oldSha=(Get-FileHash -LiteralPath $previous.FullName).Hash
$prior = switch ($oldSha) {
 'ddcff731d65b96e6e3a2181d636e1b7a4255211ba01393a0d41ae9065896c81b' { '3.5.0' }
 '565b05a8b1d32e02b455f0baf7bf9789967752dcafb4f2e3bd4212aea272360e' { '3.6.3.0' }
 default { throw 'Unexpected previous package checksum' }
}
Write-Host "New SHA256 $((Get-FileHash -LiteralPath $release.FullName).Hash)"
$dir=Join-Path $env:RUNNER_TEMP 'Luu Ly native test'
Expand-Archive -LiteralPath $previous.FullName -DestinationPath "$dir\old"
Expand-Archive -LiteralPath $release.FullName -DestinationPath "$dir\Mới & (1)"
$src="$dir\old\LuuLy"
$dst="$dir\Mới & (1)\LuuLy"
$old="$src\LuuLy.exe"
$new="$dst\LuuLy.exe"
if ((Get-Item $old).VersionInfo.FileVersion -ne $prior -or (Get-Item $new).VersionInfo.FileVersion -ne '3.6.4.0') { throw 'Unexpected file versions' }
foreach($folder in @($src,$dst)){
 foreach($row in (Get-Content -LiteralPath "$folder\SHA256SUMS.txt")){
    $hash,$path=$row -split '  '
    if ((Get-FileHash -LiteralPath "$folder\$path").Hash -ne $hash) {throw "Wrong hash for $path"}
 }
}
Write-Host "PASS original $prior and native 3.6.4.0 executable checks"
Add-Type -Name Win -Namespace LL -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)] public static extern System.IntPtr FindWindow(string cls,string title);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr hwnd);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsIconic(System.IntPtr hwnd);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr hwnd,out uint pid);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool GetClientRect(System.IntPtr hwnd,[System.Runtime.InteropServices.Out] int[] r);
[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr hwnd,uint msg,System.IntPtr wp,System.IntPtr lp);
[System.Runtime.InteropServices.DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(System.IntPtr hwnd,uint attr,out int value,int cb);
'@
function Panel { [LL.Win]::FindWindow('LuuLyDesk.V1','Lưu Ly Desktop') }
function Live($exe) {
 $h=Panel
 [uint32]$ownerId=0
 [void][LL.Win]::GetWindowThreadProcessId($h,[ref]$ownerId)
 return $ownerId -and ((Get-Process -Id $ownerId -ErrorAction SilentlyContinue).Path -eq $exe)
}
function WaitFor($description,[ScriptBlock]$test,[int]$seconds=17) {
 $watch=[Diagnostics.Stopwatch]::StartNew()
 do {
    if (& $test) {Write-Host "PASS $description";return}
    Start-Sleep -Milliseconds 120
 } while ($watch.Elapsed.TotalSeconds -lt $seconds)
 Get-CimInstance Win32_Process | Where-Object { $_.Name -in 'LuuLy.exe','smooth.exe' } | Format-List ProcessId,ParentProcessId,CommandLine | Out-Host
 throw "Timed out waiting for $description"
}
function ClickPanel([double]$x,[double]$y) {
 $h=Panel
 [int[]]$size=0,0,0,0
 if (![LL.Win]::GetClientRect($h,$size)) {throw 'Missing window'}
 $pt=([int][Math]::Round($x*$size[2]/544)) + 65536*([int][Math]::Round($y*$size[3]/674))
 [void][LL.Win]::PostMessage($h,513,1,$pt)
 [void][LL.Win]::PostMessage($h,514,0,$pt)
}
function EndPanel {
 $p=Start-Process -FilePath $new -ArgumentList '--quit' -PassThru
 if (!$p.WaitForExit(6000)) {throw 'Quit command timed out'}
 WaitFor 'Controller and dock exited' { !(Get-Process LuuLy,smooth -ErrorAction SilentlyContinue) } 26
}
$shell=New-Object -ComObject WScript.Shell
$desk=[Environment]::GetFolderPath('DesktopDirectory')
$menu=Join-Path ([Environment]::GetFolderPath('Programs')) 'LL QA'
$pinned=Join-Path $env:APPDATA 'Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar'
$links=@("$desk\Đá pha lê.lnk","$menu\Launcher.lnk","$pinned\LuuLy QA.lnk")
$ignore="$desk\LuuLy-other.lnk"
$oldcmd='"'+$old+'" --background'
$newcmd='"'+$new+'" --background'
function SeedLogin {
 New-ItemProperty -Path $reg -Name LuuLyDesktop -Value $oldcmd -PropertyType String -Force | Out-Null
}
function SeedLinks {
 foreach($link in $links){
    if ($link -eq $links[1]) {[ShortcutInfo]::Save($link,$old,$dir,'--restore')}
    else {[ShortcutInfo]::Save($link,$old,$src,'')}
    if (!(Test-Path -LiteralPath $link) -or [ShortcutInfo]::new($link).TargetPath -ne $old){ throw 'Invalid source link' }
 }
 $q=$shell.CreateShortcut($ignore);$q.TargetPath="$env:SystemRoot\System32\notepad.exe";$q.Save()
}
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
[ComImport, Guid("000214F9-0000-0000-C000-000000000046"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface ILinkW {
 void GetPath([Out,MarshalAs(UnmanagedType.LPWStr)] StringBuilder value,int length,IntPtr find,uint flags);
 void GetIDList(out IntPtr v);
 void SetIDList(IntPtr v);
 void GetDescription([Out,MarshalAs(UnmanagedType.LPWStr)] StringBuilder value,int length);
 void SetDescription([MarshalAs(UnmanagedType.LPWStr)] string value);
 void GetWorkingDirectory([Out,MarshalAs(UnmanagedType.LPWStr)] StringBuilder value,int length);
 void SetWorkingDirectory([MarshalAs(UnmanagedType.LPWStr)] string value);
 void GetArguments([Out,MarshalAs(UnmanagedType.LPWStr)] StringBuilder value,int length);
 void SetArguments([MarshalAs(UnmanagedType.LPWStr)] string value);
 void GetHotkey(out short key);
 void SetHotkey(short key);
 void GetShowCmd(out int cmd);
 void SetShowCmd(int cmd);
 void GetIconLocation([Out,MarshalAs(UnmanagedType.LPWStr)] StringBuilder value,int length,out int index);
 void SetIconLocation([MarshalAs(UnmanagedType.LPWStr)] string value,int index);
 void SetRelativePath([MarshalAs(UnmanagedType.LPWStr)] string value,int reserved);
 void Resolve(IntPtr w,uint flags);
 void SetPath([MarshalAs(UnmanagedType.LPWStr)] string value);
}
public class ShortcutInfo {
    public string TargetPath, Description, WorkingDirectory, Arguments, IconLocation;
    public static void Save(string name,string target,string wd,string args) {
        object obj=Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("00021401-0000-0000-C000-000000000046")));
        var link=(ILinkW)obj;
        link.SetPath(target);
        link.SetWorkingDirectory(wd);
        link.SetDescription("Keep description");
        link.SetIconLocation(target,0);
        link.SetArguments(args);
        ((IPersistFile)obj).Save(name,true);
        Marshal.FinalReleaseComObject(obj);
    }
    public ShortcutInfo(string name) {
        object obj=Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("00021401-0000-0000-C000-000000000046")));
        ((IPersistFile)obj).Load(name,0);
        var link=(ILinkW)obj;
        var value=new StringBuilder(1024);
        link.GetPath(value,1024,IntPtr.Zero,4); TargetPath=value.ToString();
        link.GetDescription(value.Clear(),1024); Description=value.ToString();
        link.GetWorkingDirectory(value.Clear(),1024); WorkingDirectory=value.ToString();
        link.GetArguments(value.Clear(),1024); Arguments=value.ToString();
        int index; link.GetIconLocation(value.Clear(),1024,out index); IconLocation=value.ToString();
        Marshal.FinalReleaseComObject(obj);
    }
}
'@
function CheckLinks {
 foreach($link in $links){
    $q=[ShortcutInfo]::new($link)
    Write-Host ($q|ConvertTo-Json -Compress -EscapeHandling EscapeNonAscii)
    if ($q.TargetPath -ne $new -or $q.Description -ne 'Keep description' -or $q.IconLocation -ne $new) {throw 'Shortcut mismatch'}
    if ($link -eq $links[1]){
        if ($q.Arguments -ne '--restore' -or $q.WorkingDirectory -ne $dir){throw 'Lost custom metadata'}
    } elseif ($q.WorkingDirectory -ne $dst){throw 'Wrong working directory'}
 }
 if ($shell.CreateShortcut($ignore).TargetPath -ne "$env:SystemRoot\System32\notepad.exe"){throw 'Unrelated link changed'}
 Write-Host 'PASS desktop, nested Start, taskbar file, custom path, icon, args and unrelated shortcut'
}
function DockIs($base) { return @(Get-Process smooth -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq "$base\Engine\smooth.exe" }).Count -eq 1 }
function Migrated {
 # 3.6.3 may have already written its own path before the new worker starts.
 return (Test-Path "$profileDir\settings.ini") -and ((Get-Content -Encoding unicode -LiteralPath "$profileDir\settings.ini") -contains "upgradedPath=$new")
}
try {
 foreach ($folder in @($profileDir,$desk,$menu,$pinned,$reg,$approved)) {if (!(Test-Path $folder)) {New-Item -Path $folder -ItemType Directory -Force | Out-Null}}
 SeedLogin
 SeedLinks
 Set-Content -Encoding unicode -LiteralPath "$profileDir\settings.ini" -Value "[LuuLy]`nnotice3=1`nmode=1`nwidget=1`nquickPage=0`nfocus=2`n"
 $first=Start-Process -FilePath $old -WorkingDirectory $src -PassThru
 WaitFor "$prior visible before update" { (Live $old) -and [LL.Win]::IsWindowVisible((Panel)) }
 Start-Sleep -Milliseconds 350
 ClickPanel 136 635
 WaitFor "$prior trial dock started" { DockIs $src }
 Start-Sleep -Milliseconds 1400
 [void][LL.Win]::PostMessage((Panel),16,0,0)
 Start-Sleep -Milliseconds 300
 if ($first.HasExited) {throw 'Old controller exited when closing its window'}
 $next=Start-Process -FilePath $new -WorkingDirectory $dst -PassThru
 WaitFor "$prior -> 3.6.4.0 without prompt, no duplicate instance" { $first.HasExited -and (Live $new) -and [LL.Win]::IsWindowVisible((Panel)) -and @(Get-Process LuuLy).Count -eq 1 } 40
 WaitFor 'Trial dock resumed under new path' { (DockIs $dst) -and !(DockIs $src) }
 WaitFor 'Registered login now points at new folder' { (Entry $reg) -eq $newcmd }
 WaitFor 'Shortcut migration committed' { Migrated }
 CheckLinks
 if (!((Get-Content -Raw -Encoding unicode -LiteralPath "$profileDir\settings.ini") -match 'focus=2')){throw 'Lost preference'}
 [int]$style=0
 $hr=[LL.Win]::DwmGetWindowAttribute((Panel),38,[ref]$style,4)
 Write-Host "DWM backdrop hr=$hr type=$style"
 if ($hr -eq 0 -and $style -ne 3) {throw 'Missing frosted material'}
 $extra=Start-Process -FilePath $new -PassThru
 if (!$extra.WaitForExit(8000) -or $next.HasExited){throw 'Duplicate launch'}
 Write-Host 'PASS duplicate native launch and retained user preference'
 Start-Sleep -Milliseconds 1400
 ClickPanel 400 635
 WaitFor 'Dock settings leave no stacked controller' { ![LL.Win]::IsWindowVisible((Panel)) -or [LL.Win]::IsIconic((Panel)) }
 # Drive the real dock's UI Automation controls, then check persisted TOML.
 Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
 WaitFor 'Running dock with accessible settings' {
   $script:inputHwnd=[LL.Win]::FindWindow('SmoothShell','Smooth')
   $script:inputHwnd -ne [IntPtr]::Zero
 }
 function FindControl([string]$label) {
   $scope=[System.Windows.Automation.TreeScope]::Descendants
   $root=[System.Windows.Automation.AutomationElement]::FromHandle($script:inputHwnd)
   $filter=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$label)
   return $root.FindFirst($scope,$filter)
 }
 function GetLevel([string]$label) {
   $element=FindControl $label
   if (!$element) {throw "Cannot find control $label"}
   return $element.GetCurrentPattern([System.Windows.Automation.RangeValuePattern]::Pattern)
 }
 function Choose([string]$label) {
   $element=FindControl $label
   if (!$element) {throw "Cannot find option $label"}
   $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
   Start-Sleep -Milliseconds 600
 }
 WaitFor 'Appearance in native settings' { FindControl 'Giao diện' } 10
 Choose 'Giao diện'
 WaitFor 'All 3 sliders accessible' { (FindControl 'Độ trong') -and (FindControl 'Độ mờ') -and (FindControl 'Khúc xạ') } 8
 foreach($label in @('Độ trong','Độ mờ','Khúc xạ')){
   foreach($level in @(0,100,36)){
     (GetLevel $label).SetValue($level)
     WaitFor "$label value $level" { (GetLevel $label).Current.Value -eq $level } 5
   }
 }
 # Use the slider's accessibility bounds so the drag also works at high DPI.
 Add-Type -Name Pointer -Namespace LL -MemberDefinition @'
 [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool ScreenToClient(System.IntPtr hwnd,[System.Runtime.InteropServices.In,System.Runtime.InteropServices.Out]int[] point);
'@
 function DragGlass([string]$label) {
   $box=(FindControl $label).Current.BoundingRectangle
   if ($box.Width -lt 50 -or $box.Height -lt 10){throw "Invalid slider bounds $box"}
   [int[]]$xy=@([int]$box.X,[int]($box.Y+$box.Height/2))
   if (![LL.Pointer]::ScreenToClient($script:inputHwnd,$xy)){throw 'Cannot map input window'}
   function SendPoint([int]$msg,[double]$x) {
      $pt=([int]($xy[0]+$box.Height/2+($box.Width-$box.Height)*$x) -band 65535) + 65536*$xy[1]
      if (![LL.Win]::PostMessage($script:inputHwnd,$msg,[int]($msg -ne 514),$pt)){throw 'Mouse event failed'}
   }
   SendPoint 513 0.45
   foreach($v in (45..100)+(99..0)+(1..80)) {
     SendPoint 512 ($v/100.0)
     if ($v%5 -eq 0) {Start-Sleep -Milliseconds 8}
   }
   SendPoint 514 0.80
   Start-Sleep -Milliseconds 500
   $got=(GetLevel $label).Current.Value
   Write-Host "Slider after mouse drag $label = $got"
   if ([Math]::Abs($got-80) -gt 1) {throw "Bad drag position for $label"}
 }
 DragGlass 'Khúc xạ'
 (GetLevel 'Khúc xạ').SetValue(36)
 Start-Sleep -Milliseconds 500

 Choose 'Đặc, Nền'
 if (FindControl 'Độ trong') {throw 'Slider still accessible under Solid'}
 Choose 'Ảnh nền, Nền'
 foreach($label in @('Độ trong','Độ mờ','Khúc xạ')){
   if ((GetLevel $label).Current.Value -ne 36){throw "Slider value lost for $label"}
 }
 Choose 'Trực tiếp, Nền'
 (GetLevel 'Độ trong').SetValue(62)
 (GetLevel 'Độ mờ').SetValue(40)
 (GetLevel 'Khúc xạ').SetValue(32)
 WaitFor 'Saved dock values and direct mode' {
   $conf=Get-Content -Raw -LiteralPath "$profileDir\Dock\config.toml"
   $conf -match 'glass_blur\s*=\s*40\b' -and $conf -match 'lens_strength\s*=\s*32\b' -and $conf -match 'glass\s*=\s*"live"' -and (GetLevel 'Độ trong').Current.Value -eq 62
 }
 Write-Host 'PASS native UIA slider endpoints, opacity, blur, edge refraction, solid, wallpaper and live'

 # Change all three values through the running dock, not by editing TOML.
 $titles=(FindControl 'Cuộn tiêu đề dài').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
 if ($titles.Current.ToggleState -eq [System.Windows.Automation.ToggleState]::On) { $titles.Toggle() }
 Start-Sleep -Milliseconds 300
 Choose 'Thanh tác vụ'
 (GetLevel 'Kích thước biểu tượng ứng dụng').SetValue(18.75)
 WaitFor '19 px icon size accepted' { (GetLevel 'Kích thước biểu tượng ứng dụng').Current.Value -eq 19 }
 Choose 'Bảng chính'
 Choose '90, Thời lượng'
 function KeptSettings {
   $s=Get-Content -Raw -LiteralPath "$profileDir\Dock\config.toml"
   return $s -match 'icon_size\s*=\s*19(?:\.0)?\s' -and $s -match 'focus_minutes\s*=\s*90\b' -and $s -match 'marquee\s*=\s*false\b' -and $s -match 'glass_blur\s*=\s*40\b' -and $s -match 'lens_strength\s*=\s*32\b'
 }
 WaitFor 'Selected values saved before restart' { KeptSettings }
 Choose 'Giới thiệu'
 WaitFor 'Check for updates exposed in About' { FindControl 'Kiểm tra cập nhật, Cập nhật Lưu Ly, Kiểm tra bản Windows x64 trên GitHub' }
 Choose 'Kiểm tra cập nhật, Cập nhật Lưu Ly, Kiểm tra bản Windows x64 trên GitHub'
 WaitFor 'About opens controller for update without restarting dock' { [LL.Win]::IsWindowVisible((Panel)) -and (DockIs $dst) }
 EndPanel
 Start-Process -FilePath $new
 WaitFor 'Reopen controller for persisted preferences' { Live $new }
 Start-Sleep -Milliseconds 600
 ClickPanel 136 635
 WaitFor 'Restart trial with changed preferences' { DockIs $dst }
 Start-Sleep -Milliseconds 1600
 if (!(KeptSettings)){throw 'Preferences lost on restart'}
 Write-Host 'PASS restarted dock retained 19 px, 90 minutes, scrolling off, blur and refraction'
 EndPanel
 Remove-ItemProperty -Path $reg -Name LuuLyDesktop
 Start-Process -FilePath $old
 WaitFor "$prior stopped dock case" {Live $old}
 Start-Process -FilePath $new
 WaitFor '3.6.4.0 starts without enabling automatic login' {Live $new}
 Start-Sleep -Seconds 1
 if ((Entry $reg) -or (DockIs $dst)) {throw 'Enabled disabled feature'}
 # Cover a Show request immediately followed by Quit. Show must never
 # launch a second copy which can outlive the controller.
 ClickPanel 136 635
 WaitFor 'Second trial for rapid quit' { DockIs $dst }
 Start-Sleep -Milliseconds 1600
 ClickPanel 400 635
 WaitFor 'Settings request posted' { ![LL.Win]::IsWindowVisible((Panel)) -or [LL.Win]::IsIconic((Panel)) }
 EndPanel
 Start-Sleep -Milliseconds 1800
 if (Get-Process LuuLy,smooth -ErrorAction SilentlyContinue){throw 'Dock resurrected after closing Settings'}
 Write-Host 'PASS immediate Settings then Quit without an orphaned dock'
 SeedLogin
 [byte[]]$disabled=3,0,0,0,0,0,0,0,0,0,0,0
 New-ItemProperty -Path $approved -Name LuuLyDesktop -Value $disabled -PropertyType Binary -Force|Out-Null
 SeedLinks
 # Recreate a profile last used by the old path. Never open a .lnk while
 # the migration worker might still have an exclusive handle on it.
 $iniPath=Join-Path $profileDir 'settings.ini'
 $iniText=Get-Content -LiteralPath $iniPath -Raw -Encoding unicode
 $iniText.Replace("upgradedPath=$new","upgradedPath=$old") | Set-Content -LiteralPath $iniPath -Encoding unicode -NoNewline
 if (Migrated) {throw 'Stale migration marker'}
 Start-Process -FilePath $new
 WaitFor 'Offline migration after closing old copy' { (Live $new) -and ((Entry $reg) -eq $newcmd) -and (Migrated) }
 CheckLinks
 if (((Entry $approved) -join ',') -ne ($disabled -join ',')){throw 'Reactivated disabled auto-start'}
 Write-Host 'PASS disabled StartupApproved bytes unchanged'
 EndPanel
 $sentinel='"C:\Unrelated\Example.exe" --background'
 Set-ItemProperty -Path $reg -Name LuuLyDesktop -Value $sentinel
 Start-Process -FilePath $new
 WaitFor 'Normal reopening' {Live $new}
 Start-Sleep -Seconds 1
 if ((Entry $reg) -ne $sentinel){throw 'Overwrote unrelated command'}
 EndPanel
 Write-Host 'PASS unrelated startup command unchanged'
} finally {
 if ((Panel) -ne [IntPtr]::Zero){Start-Process -FilePath $new -ArgumentList '--quit' -Wait}
 foreach($key in @($reg,$approved)) {Remove-ItemProperty -Path $key -Name LuuLyDesktop -ErrorAction SilentlyContinue}
 foreach($path in ($links+@($ignore))) {Remove-Item -LiteralPath $path -ErrorAction SilentlyContinue}
}
