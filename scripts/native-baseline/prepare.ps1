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
# Written by the app's own server, so each build files them as it does.
$door = New-Object Door "$app\tisty.exe"
# All hold the same words, so what one weighs over another is its diagrams.
$ids = [ordered]@{}
$paragraphs = ($views.diagrams | Measure-Object many -Maximum).Maximum
foreach ($doc in $views.diagrams) {
  $body = @("# $($doc.title)", '') + @(for ($n = 0; $n -lt $paragraphs; $n++) {
    "Frase $($n + 1), la misma en todos los documentos que se miden.", ''
    if ($n -ge $doc.many) { continue }
    $kind = $views.drawings[$n % $views.drawings.Count]
    '```mermaid', ($kind -join "`n").Replace('{n}', "$($n + 1)"), '```', ''
  }) + @($views.last, '') -join "`n"
  $asked = @{ name = 'doc_create'; arguments = @{ body = $body; anyway = $true } } | ConvertTo-Json -Compress -Depth 5
  $door.Ask('tools/call', $asked) | Out-Null
  if ($door.Said.Contains('"isError":true') -or $door.Said.Contains('"error":')) { throw "the document of $($doc.many) diagrams was not made: $($door.Said)" }
  if ($door.Said -notmatch '"doc\\?":\s*\\?"([a-z0-9]{8}-\d{4,})') { throw "no id came for the document of $($doc.many) diagrams: $($door.Said)" }
  $ids["$($doc.many)"] = $Matches[1]
}
$door.Close()
$ids | ConvertTo-Json | Out-File "$room\made\diagrams.json" -Encoding ascii
# The first launch after an install also makes the WebView's folder, which on a busy machine takes minutes.
Start-Tisty -Most 300000 | Out-Null
# The welcome is answered and the assistants' files are brought into AGENTS as a person does it, by the names in views.json.
foreach ($step in $views.prepare) { Press-Name $step | Out-Null }
Start-Sleep -Seconds 10
Save-Shot 'prepared'
Stop-Tisty
# Opened once more, so what the first start leaves to do is not done inside a measure.
Start-Tisty -Most 300000 | Out-Null
Start-Sleep -Seconds 15
foreach ($step in $views.again) { Press-Name $step | Out-Null }
Save-Shot 'prepared-again'
Stop-Tisty
Save-State
"prepared: $((Get-Item "$app\tisty-gui.exe").Length) bytes, sha256 $((Get-FileHash $setup.FullName).Hash)"
