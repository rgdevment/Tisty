# Elevated, once per VM: the clock, the installer and the workspace. The clock comes first, as the workspace is dated by it.
param([string]$At = '2026-12-20T12:00:00')
$ErrorActionPreference = 'Stop'
Stop-Service vmictimesync -Force -ErrorAction SilentlyContinue
Set-Service vmictimesync -StartupType Disabled
Stop-Service w32time -Force -ErrorAction SilentlyContinue
Set-TimeZone -Id 'Pacific SA Standard Time'
Set-Date $At | Out-Null
"the clock says $(Get-Date -Format o)"
