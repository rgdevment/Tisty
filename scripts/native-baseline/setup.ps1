# Elevated, once per VM and before prepare.ps1: the clock, which dates the workspace.
param([string]$At = '2026-12-20T12:00:00')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\only-in-a-vm.ps1"
Assert-BaselineMachine $PSScriptRoot
Stop-Service vmictimesync -Force -ErrorAction SilentlyContinue
Set-Service vmictimesync -StartupType Disabled
Stop-Service w32time -Force -ErrorAction SilentlyContinue
Set-TimeZone -Id 'Pacific SA Standard Time'
Set-Date $At | Out-Null
"the clock says $(Get-Date -Format o)"
