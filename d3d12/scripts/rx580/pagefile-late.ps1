# polaris-port: turns on a page file on another drive after Windows starts.
# On some PCs Windows lists a page file on a second drive (System > Advanced > Virtual memory) but does not create it
# at boot (the drive comes up too late), while it does create it with the PC running: the same call the Virtual
# memory window makes when OK is clicked (NtCreatePagingFile). This runs that call. Needs an administrator or SYSTEM.
# Seen on a PC whose second SSD came up some seconds after the system drive (2026-12-02).
#
#   Install (once, PowerShell as administrator), e.g. for E: with 16 to 40 GB:
#     powershell -ExecutionPolicy Bypass -File pagefile-late.ps1 -Drive E -Install
#   Remove:
#     powershell -ExecutionPolicy Bypass -File pagefile-late.ps1 -Uninstall
#   Once, now:
#     powershell -ExecutionPolicy Bypass -File pagefile-late.ps1 -Drive E
param(
    [ValidatePattern('^[A-Za-z]$')][string]$Drive,
    [int]$InitialMB = 16384,
    [int]$MaximumMB = 40960,
    [switch]$Install,
    [switch]$Uninstall
)
$task = 'polaris-port late page file'

if ($Uninstall) {
    Unregister-ScheduledTask -TaskName $task -Confirm:$false
    Write-Host "Task '$task' removed."
    return
}
if (-not $Drive) { Write-Host '-Drive <letter> is needed, e.g. -Drive E'; exit 1 }
$file = "$($Drive.ToUpper()):\pagefile.sys"

if ($Install) {
    $action = New-ScheduledTaskAction -Execute 'powershell.exe' `
        -Argument "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -Drive $Drive -InitialMB $InitialMB -MaximumMB $MaximumMB"
    $trigger = New-ScheduledTaskTrigger -AtStartup
    $trigger.Delay = 'PT30S'
    $who = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest
    Register-ScheduledTask -TaskName $task -Action $action -Trigger $trigger -Principal $who -Force | Out-Null
    Write-Host "Task '$task' installed: $file ($InitialMB-$MaximumMB MB), 30 s after each start."
    return
}

$on = Get-CimInstance Win32_PageFileUsage | Where-Object { $_.Name -ieq $file }
if ($on) { Write-Host "$file is on already ($($on.AllocatedBaseSize) MB)."; return }

Add-Type -Namespace PolarisPort -Name Paging -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct UNICODE_STRING { public ushort Length; public ushort MaximumLength; public IntPtr Buffer; }
[DllImport("ntdll.dll")]
public static extern int RtlAdjustPrivilege(int privilege, bool enable, bool thread, out bool was);
[DllImport("ntdll.dll")]
public static extern int NtCreatePagingFile(ref UNICODE_STRING name, ref long minimum, ref long maximum, uint priority);
'@

$was = $false
# 15: SeCreatePagefilePrivilege
$st = [PolarisPort.Paging]::RtlAdjustPrivilege(15, $true, $false, [ref]$was)
if ($st -ne 0) { Write-Host ("No privilege to make a page file (0x{0:X8}): run as administrator." -f $st); exit 1 }

$path = "\??\$file"
$buf = [Runtime.InteropServices.Marshal]::StringToHGlobalUni($path)
try {
    $us = New-Object PolarisPort.Paging+UNICODE_STRING
    $us.Length = [uint16]($path.Length * 2)
    $us.MaximumLength = [uint16]($path.Length * 2 + 2)
    $us.Buffer = $buf
    $min = [long]$InitialMB * 1MB
    $max = [long]$MaximumMB * 1MB
    $st = [PolarisPort.Paging]::NtCreatePagingFile([ref]$us, [ref]$min, [ref]$max, 0)
} finally {
    [Runtime.InteropServices.Marshal]::FreeHGlobal($buf)
}
if ($st -eq 0) { Write-Host "$file on ($InitialMB-$MaximumMB MB)." }
else { Write-Host ("Windows refused $file (0x{0:X8})." -f $st); exit 1 }
