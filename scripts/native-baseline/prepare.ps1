# Once per VM, as the person: installs the app, makes the workspace, opens it once and keeps the state every run goes back to.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\guest.ps1"
Assert-BaselineStore $store
New-Item -ItemType Directory -Force $store | Out-Null
New-Item -ItemType File -Force (Join-Path $store $BaselineMark) | Out-Null
$setup = Get-ChildItem $PSScriptRoot -Filter '*-setup.exe' | Select-Object -First 1
Start-Process $setup.FullName -ArgumentList '/S' -Wait
New-Item -ItemType Directory -Force "$room\made", "$room\kept" | Out-Null
& "$PSScriptRoot\tisty-gauge.exe" workspace --into "$room\made" | Out-File "$out\workspace.txt" -Encoding utf8
if ($LASTEXITCODE -ne 0) { throw 'the workspace was not made' }
Copy-Item "$room\made\workspace.json" $out
# For Probe.cs to read the disk with before each cold start; not zeros, which a disk may keep as nothing.
$bytes = New-Object byte[] 268435456
(New-Object Random 1).NextBytes($bytes)
[IO.File]::WriteAllBytes("$room\disk.bin", $bytes)
Copy-Whole "$room\made\data" "$store\data"
Copy-Whole "$room\made\config" "$store\config"
robocopy "$room\made\home" $env:USERPROFILE /E /NFL /NDL /NJH /NJS /NP | Out-Null
Start-Tisty | Out-Null
# The welcome is answered and the assistants' files are brought into AGENTS as a person does it, by the names in views.json.
foreach ($step in $views.prepare) { Press-Name $step | Out-Null }
Start-Sleep -Seconds 10
Save-Shot 'prepared'
Stop-Tisty
# Opened once more, so what the first start leaves to do is not done inside a measure.
Start-Tisty | Out-Null
Start-Sleep -Seconds 15
Save-Shot 'prepared-again'
Stop-Tisty
Save-State
"prepared: $((Get-Item "$app\tisty-gui.exe").Length) bytes, sha256 $((Get-FileHash $setup.FullName).Hash)"
