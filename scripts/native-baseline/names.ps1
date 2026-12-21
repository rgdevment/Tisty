# What the window calls each thing now, for views.json: names.ps1 [-Press name,name] writes names.csv and a picture.
param([string[]]$Press = @(), [string]$Shot = 'names')
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\guest.ps1"
Restore-State
Start-Tisty | Out-Null
foreach ($name in $Press) {
  $kind, $said = if ($name -match '^(\w+):(.+)$') { $Matches[1], $Matches[2] } else { 'Button', $name }
  Press-Name @{ name = $said; kind = $kind } | Out-Null
}
Get-Names | Out-Null; Start-Sleep -Seconds 2
Get-Names | Export-Csv "$out\$Shot.csv" -NoTypeInformation -Encoding UTF8
Save-Shot $Shot
Stop-Tisty
