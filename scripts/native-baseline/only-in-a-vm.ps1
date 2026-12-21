# Loaded by every script here before it does anything: they end Tisty, replace the person's .tisty and move the clock.
# There is no way round it on purpose. This file only defines: loading it alone, on any computer, does nothing.
$BaselineFolder = 'C:\baseline\in'
$BaselineMark = '.native-baseline'

# Why the scripts may not run here, or nothing when they may. Both have to hold, and what is not known counts as no.
function Get-BaselineRefusal([string]$Maker, [string]$Model, [string]$From) {
  $virtual = $Model -match '^Virtual Machine$|VMware|VirtualBox|KVM|QEMU|HVM domU|Parallels' -or $Maker -match '^(QEMU|Xen|Parallels.*|VMware.*|innotek GmbH)$'
  if (-not $virtual) { return "this computer is not a virtual machine ('$Maker', '$Model'), and these scripts replace the person's Tisty" }
  if ($From.TrimEnd('\') -ne $BaselineFolder) { return "these scripts only run from $BaselineFolder, and this is '$From'" }
}

function Assert-BaselineMachine([string]$From) {
  $ErrorActionPreference = 'Stop'
  $here = Get-CimInstance Win32_ComputerSystem
  $why = Get-BaselineRefusal $here.Manufacturer $here.Model $From
  if ($why) { throw "native baseline refused: $why. Nothing was changed." }
}

# A .tisty is only ever replaced when an earlier run of these scripts made it, which its mark says.
function Assert-BaselineStore([string]$Store) {
  $ErrorActionPreference = 'Stop'
  if ((Test-Path -LiteralPath $Store) -and -not (Test-Path -LiteralPath (Join-Path $Store $BaselineMark))) {
    throw "native baseline refused: $Store was not made by these scripts, and they would replace it. Nothing was changed."
  }
}
