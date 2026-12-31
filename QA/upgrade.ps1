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
if ((Get-FileHash -LiteralPath $previous.FullName).Hash -ne 'ddcff731d65b96e6e3a2181d636e1b7a4255211ba01393a0d41ae9065896c81b'){ throw 'Incorrect original 3.5.0 archive' }
Write-Host "New SHA256 $((Get-FileHash -LiteralPath $release.FullName).Hash)"
$dir=Join-Path $env:RUNNER_TEMP 'Luu Ly native test'
Expand-Archive -LiteralPath $previous.FullName -DestinationPath "$dir\old"
Expand-Archive -LiteralPath $release.FullName -DestinationPath "$dir\Mới & (1)"
$src="$dir\old\LuuLy"
$dst="$dir\Mới & (1)\LuuLy"
$old="$src\LuuLy.exe"
$new="$dst\LuuLy.exe"
if ((Get-Item $old).VersionInfo.FileVersion -ne '3.5.0' -or (Get-Item $new).VersionInfo.FileVersion -ne '3.6.2.1') { throw 'Unexpected file versions' }
foreach($folder in @($src,$dst)){
 foreach($row in (Get-Content -LiteralPath "$folder\SHA256SUMS.txt")){
    $hash,$path=$row -split '  '
    if ((Get-FileHash -LiteralPath "$folder\$path").Hash -ne $hash) {throw "Wrong hash for $path"}
 }
}
Write-Host 'PASS original 3.5.0 and native 3.6.2.1 executable checks'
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
function WaitFor($label,[ScriptBlock]$test,[int]$seconds=17) {
 $watch=[Diagnostics.Stopwatch]::StartNew()
 do {
    if (& $test) {Write-Host "PASS $label";return}
    Start-Sleep -Milliseconds 120
 } while ($watch.Elapsed.TotalSeconds -lt $seconds)
 Get-Process LuuLy,smooth -ErrorAction SilentlyContinue | Format-List Id,Path,MainWindowTitle | Out-Host
 throw "Timed out waiting for $label"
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
 return (Test-Path "$profileDir\settings.ini") -and ((Get-Content -Raw -Encoding unicode -LiteralPath "$profileDir\settings.ini") -like '*upgradedPath=*')
}
try {
 foreach ($folder in @($profileDir,$desk,$menu,$pinned,$reg,$approved)) {if (!(Test-Path $folder)) {New-Item -Path $folder -ItemType Directory -Force | Out-Null}}
 SeedLogin
 SeedLinks
 Set-Content -Encoding unicode -LiteralPath "$profileDir\settings.ini" -Value "[LuuLy]`nnotice3=1`nmode=1`nwidget=1`nquickPage=0`nfocus=2`n"
 $first=Start-Process -FilePath $old -WorkingDirectory $src -PassThru
 WaitFor '3.5.0 visible before update' { (Live $old) -and [LL.Win]::IsWindowVisible((Panel)) }
 Start-Sleep -Milliseconds 350
 ClickPanel 136 635
 WaitFor '3.5.0 trial dock started' { DockIs $src }
 Start-Sleep -Milliseconds 1400
 [void][LL.Win]::PostMessage((Panel),16,0,0)
 Start-Sleep -Milliseconds 300
 if ($first.HasExited) {throw 'Old controller exited when closing its window'}
 $next=Start-Process -FilePath $new -WorkingDirectory $dst -PassThru
 WaitFor '3.5.0 -> 3.6.2.1 without prompt, no duplicate instance' { $first.HasExited -and (Live $new) -and [LL.Win]::IsWindowVisible((Panel)) -and @(Get-Process LuuLy).Count -eq 1 } 40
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
 EndPanel
 Remove-ItemProperty -Path $reg -Name LuuLyDesktop
 Start-Process -FilePath $old
 WaitFor '3.5.0 stopped dock case' {Live $old}
 Start-Process -FilePath $new
 WaitFor '3.6.2.1 starts without enabling automatic login' {Live $new}
 Start-Sleep -Seconds 1
 if ((Entry $reg) -or (DockIs $dst)) {throw 'Enabled disabled feature'}
 EndPanel
 SeedLogin
 [byte[]]$disabled=3,0,0,0,0,0,0,0,0,0,0,0
 New-ItemProperty -Path $approved -Name LuuLyDesktop -Value $disabled -PropertyType Binary -Force|Out-Null
 SeedLinks
 Start-Process -FilePath $new
 WaitFor 'Offline migration after closing old copy' { (Live $new) -and ((Entry $reg) -eq $newcmd) -and ([ShortcutInfo]::new($links[0]).TargetPath -eq $new) }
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
