# Holds the page that was just busy up while real keys and a real click come in, as a machine that stalls does.
# It says `ready` once it can act at once, and acts at the next line it is given.
param([Parameter(Mandatory)][string]$Letters, [Parameter(Mandatory)][int]$X, [Parameter(Mandatory)][int]$Y, [Parameter(Mandatory)][int]$FieldX, [Parameter(Mandatory)][int]$FieldY, [int]$Ms = 200)
$ErrorActionPreference = 'Stop'
Add-Type -Namespace Held -Name Up -MemberDefinition @'
[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(System.IntPtr process);
[DllImport("ntdll.dll")] public static extern int NtResumeProcess(System.IntPtr process);
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr window, out uint process);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint what, uint x, uint y, uint data, System.UIntPtr extra);
[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint what, System.UIntPtr extra);
'@
[Held.Up]::SetProcessDPIAware() | Out-Null
function Press([int]$AtX, [int]$AtY) {
  [Held.Up]::SetCursorPos($AtX, $AtY) | Out-Null
  [Held.Up]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
  [Held.Up]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
# The driver gives the page its focus, but only a real press brings the window to the front, where real keys go.
Press $FieldX $FieldY
$pages = @(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object CommandLine -Match '--type=renderer' | ForEach-Object { Get-Process -Id $_.ProcessId })
$spent = @{}
foreach ($one in $pages) { $spent[$one.Id] = $one.TotalProcessorTime.TotalMilliseconds }
[Console]::Out.WriteLine('ready')
[Console]::In.ReadLine() | Out-Null
$busiest = $pages | ForEach-Object { $_.Refresh(); [pscustomobject]@{ Page = $_; Spent = $_.TotalProcessorTime.TotalMilliseconds - $spent[$_.Id] } } | Sort-Object Spent -Descending | Select-Object -First 1
if ($busiest.Spent -lt 300) { throw "no page was busy: the most was $($busiest.Spent) ms" }
$front = 0
[Held.Up]::GetWindowThreadProcessId([Held.Up]::GetForegroundWindow(), [ref]$front) | Out-Null
$named = (Get-Process -Id $front).ProcessName
if ($named -ne 'tisty-gui') { throw "the keys would go to $named" }
$handle = $busiest.Page.Handle
[Held.Up]::NtSuspendProcess($handle) | Out-Null
try {
  foreach ($key in $Letters.ToUpperInvariant().ToCharArray()) {
    [Held.Up]::keybd_event([byte]$key, 0, 0, [UIntPtr]::Zero)
    [Held.Up]::keybd_event([byte]$key, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 20
  }
  Press $X $Y
  Start-Sleep -Milliseconds $Ms
} finally {
  [Held.Up]::NtResumeProcess($handle) | Out-Null
}
[Console]::Out.WriteLine("held page $($busiest.Page.Id) up for $Ms ms, busy for $([int]$busiest.Spent) ms")
