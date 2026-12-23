# Several builds measured in turns in one VM, each with its own app and its own kept state, one round of each at a time:
#   compare.ps1 [-First 0] [-Rounds 13] [-Phases cold,warm,views,diagrams,over,opens,saves]
#   compare.ps1 -Use <build>     leaves that build in place, to look at it by hand
# in\builds\<name> holds the installer of each, with a views.json of its own when it calls things by other names.
param(
  [int]$First = 0, [int]$Rounds = 13, [string]$Phases = 'cold,warm,views,diagrams,over,opens,saves',
  [string]$Only = 'diario,ideas,cerebro,agents', [string]$Use
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\guest.ps1"
$apart = "$room\apart"
$base = $out
$builds = @(Get-ChildItem "$PSScriptRoot\builds" -Directory | Sort-Object Name | ForEach-Object Name)
if ($builds.Count -lt 1) { throw 'no build in in\builds' }

function Invoke-Script($name, $script, [string[]]$with) {
  $own = "$PSScriptRoot\builds\$name\views.json"
  $env:BASELINE_VIEWS = if (Test-Path $own) { $own } else { '' }
  $env:TVM_OUT = "$base\$name"
  New-Item -ItemType Directory -Force $env:TVM_OUT | Out-Null
  try { & powershell -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\$script" @with }
  finally { $env:TVM_OUT = $base; $env:BASELINE_VIEWS = '' }
  if ($LASTEXITCODE -ne 0) { throw "$script failed for $name" }
}

function Remove-Whole($at) { if (Test-Path -LiteralPath $at) { Remove-Item -LiteralPath $at -Recurse -Force } }

# The assistants' files are the person's, not the app's: one build would find what another wrote in them as changed from outside.
function Copy-Homes($made, $from, $to) {
  foreach ($one in Get-ChildItem "$made\home" -Directory -Force) { Copy-Whole "$from\$($one.Name)" "$to\$($one.Name)" }
}

# The build in use goes back to its own folder, with the state it was measured from.
function Clear-Build {
  Stop-Tisty
  $now = "$room\now.txt"
  if (-not (Test-Path $now)) { return }
  $was = Get-Content $now
  foreach ($one in 'kept', 'made') { Move-Item "$room\$one" "$apart\$was\$one" }
  Get-ChildItem $room -Filter 'places-*.json' | Move-Item -Destination "$apart\$was" -Force
  Remove-Item $now
}

function Set-Build($name) {
  $now = "$room\now.txt"
  if ((Test-Path $now) -and (Get-Content $now) -eq $name) { return }
  Clear-Build
  # Left by a change of build that was cut half way: what is moved now would land inside it.
  if ((Test-Path "$room\kept") -or (Test-Path "$room\made")) { throw "a build was left half in place in ${room}: start from a clean VM" }
  Copy-Whole "$apart\$name\app" $app
  foreach ($one in 'kept', 'made') { Move-Item "$apart\$name\$one" "$room\$one" }
  Get-ChildItem "$apart\$name" -Filter 'places-*.json' | Move-Item -Destination $room -Force
  Copy-Homes "$room\made" "$apart\$name\home" $env:USERPROFILE
  $name | Out-File $now -Encoding ascii
}

function Install-Build($name) {
  Assert-BaselineStore $store
  Clear-Build
  if (Test-Path "$app\uninstall.exe") {
    Start-Process "$app\uninstall.exe" -ArgumentList '/S' -Wait
    Start-Sleep -Seconds 5
  }
  # Also what a try that failed half way left, which is still in the room.
  $homes = @(Get-Item "$room\made\home", "$apart\*\made\home" -ErrorAction SilentlyContinue)
  foreach ($one in $homes | Get-ChildItem -Directory -Force) { Remove-Whole "$env:USERPROFILE\$($one.Name)" }
  foreach ($at in $app, $web, $store, "$room\made", "$room\kept", "$apart\$name") { Remove-Whole $at }
  Get-ChildItem $PSScriptRoot -Filter '*-setup.exe' | Remove-Item
  $setup = @(Get-ChildItem "$PSScriptRoot\builds\$name" -Filter '*.exe')
  if ($setup.Count -ne 1) { throw "in\builds\$name holds $($setup.Count) installers, and it takes one" }
  Copy-Item $setup[0].FullName "$PSScriptRoot\$name-setup.exe"
  Invoke-Script $name 'prepare.ps1' @()
  Remove-Item "$PSScriptRoot\$name-setup.exe"
  New-Item -ItemType Directory -Force "$apart\$name" | Out-Null
  Copy-Whole $app "$apart\$name\app"
  Copy-Homes "$room\made" $env:USERPROFILE "$apart\$name\home"
  Move-Item "$room\made" "$apart\$name\made"
  Move-Item "$room\kept" "$apart\$name\kept"
  'ready' | Out-File "$apart\$name\ready.txt" -Encoding ascii
}

foreach ($name in $builds) { if (-not (Test-Path "$apart\$name\ready.txt")) { Install-Build $name } }
if ($Use) {
  if ($Use -notin $builds) { throw "no build named '$Use'" }
  Set-Build $Use
  Restore-State
  return "$Use is in place"
}
for ($round = $First; $round -lt $First + $Rounds; $round++) {
  for ($turn = 0; $turn -lt $builds.Count; $turn++) {
    $name = $builds[($round + $turn) % $builds.Count]
    Set-Build $name
    foreach ($phase in $Phases.Split(',')) {
      $with = @('-Phase', $phase, '-First', "$round", '-Rounds', '1')
      if ($phase -eq 'views') { $with += @('-Only', $Only) }
      if ($phase -in 'cold', 'warm') { $with += @('-Starts', '3') }
      Invoke-Script $name 'measure.ps1' $with
    }
  }
}
'compared'
