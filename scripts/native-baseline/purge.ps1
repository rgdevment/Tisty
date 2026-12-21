# Runs elevated beside the measures: empties Windows' file cache each time C:\baseline\purge.ask appears.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\only-in-a-vm.ps1"
Assert-BaselineMachine $PSScriptRoot
Add-Type @'
using System; using System.ComponentModel; using System.Runtime.InteropServices;
public static class Cache {
  [StructLayout(LayoutKind.Sequential, Pack = 1)] struct Privilege { public int Count; public long Luid; public int Attributes; }
  [DllImport("advapi32.dll", SetLastError = true)] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
  [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool LookupPrivilegeValue(string system, string name, out long luid);
  [DllImport("advapi32.dll", SetLastError = true)] static extern bool AdjustTokenPrivileges(IntPtr token, bool none, ref Privilege now, int size, IntPtr was, IntPtr length);
  [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
  [DllImport("ntdll.dll")] static extern int NtSetSystemInformation(int what, ref int command, int size);
  public static void Allowed() {
    IntPtr token; Privilege one = new Privilege { Count = 1, Attributes = 2 };
    if (!OpenProcessToken(GetCurrentProcess(), 0x28, out token)) throw new Win32Exception();
    if (!LookupPrivilegeValue(null, "SeProfileSingleProcessPrivilege", out one.Luid)) throw new Win32Exception();
    if (!AdjustTokenPrivileges(token, false, ref one, 0, IntPtr.Zero, IntPtr.Zero) || Marshal.GetLastWin32Error() != 0) throw new Win32Exception();
  }
  // 80 is the memory list; 3 writes what changed to the disk and 4 lets go of the standby pages.
  public static void Empty() {
    foreach (int step in new[] { 3, 4 }) {
      int command = step, said = NtSetSystemInformation(80, ref command, 4);
      if (said != 0) throw new Exception("NtSetSystemInformation said 0x" + said.ToString("x8"));
    }
  }
}
'@
[Cache]::Allowed()
New-Item -ItemType Directory -Force C:\baseline | Out-Null
'ready' | Out-File C:\baseline\purge.ready
while ($true) {
  if (Test-Path C:\baseline\purge.ask) { [Cache]::Empty(); Remove-Item C:\baseline\purge.ask }
  Start-Sleep -Milliseconds 50
}
