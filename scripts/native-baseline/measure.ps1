# One phase of the baseline, a line of JSON per run in %TVM_OUT%. Round 0 is the warm-up: written down, never counted.
param(
  [Parameter(Mandatory)][ValidateSet('cold', 'warm', 'views', 'saves', 'mcp')][string]$Phase,
  [int]$First = 0, [int]$Rounds = 13,
  # Only one view, to look into it: a baseline takes all of them.
  [string]$Only
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\guest.ps1"

function Get-Weight($id) {
  $now = [Probe]::Weigh($id)
  @{ workingSet = $now.WorkingSet; private = $now.Private; main = $now.Main; processes = $now.Processes }
}
function Get-Drawn($one) { @{ first = $one.First; done = $one.Done; step = $one.Step; frames = $one.Frames; still = $one.Still; curve = $one.Curve } }

# The names are looked up in a launch of their own: a window asked for its accessible tree keeps building it, and slower.
function Get-Places {
  # Kept under the hash of views.json, so a name changed there is looked up again.
  $print = (Get-FileHash "$PSScriptRoot\views.json").Hash.Substring(0, 12)
  $kept = "$room\places-$print.json"
  if (Test-Path $kept) { return Get-Content $kept -Raw | ConvertFrom-Json }
  $all = @{}
  $counts = @{}
  foreach ($view in $views.views) {
    Restore-State
    Start-Tisty | Out-Null
    Start-Sleep -Seconds 3
    $steps = @(foreach ($step in @($view.before) + $view.open | Where-Object { $_ }) {
      $one = Press-Name $step
      @{ x = $one.x; y = $one.y }
    })
    Save-Shot "view-$($view.id)"
    $all[$view.id] = $steps
    # A plugin may be let see less than the native view, so what is drawn is written down beside what drawing it took.
    if ($view.counted) {
      $said = (Find-Name $view.counted.name $view.counted.kind).name
      $numbers = @([regex]::Matches($said, '\d[\d.,]*') | ForEach-Object { [int]($_.Value -replace '\D', '') })
      $counts[$view.id] = @{ nodes = $numbers[0]; links = $numbers[1] }
    }
  }
  Stop-Tisty
  $all | ConvertTo-Json -Depth 5 | Out-File $kept -Encoding utf8
  Copy-Item $kept $out
  [IO.File]::WriteAllText((Join-Path $out 'counts.json'), ($counts | ConvertTo-Json -Compress), (New-Object Text.UTF8Encoding $false))
  Get-Content $kept -Raw | ConvertFrom-Json
}

function Open-View($steps, $most) {
  $at = [Probe]::Place($script:window)
  foreach ($step in @($steps | Select-Object -SkipLast 1)) {
    [Probe]::Press($at.Left + $step.x, $at.Top + $step.y)
    Start-Sleep -Seconds 2
  }
  $last = $steps | Select-Object -Last 1
  $region = $views.region
  $width = $at.Right - $at.Left - $region.left - $region.right
  $height = $at.Bottom - $at.Top - $region.top - $region.bottom
  [Probe]::Click($at.Left + $last.x, $at.Top + $last.y, $at.Left + $region.left, $at.Top + $region.top, $width, $height, 1500, $most)
}

function Measure-Views {
  $places = Get-Places
  $many = $views.views.Count
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    for ($turn = 0; $turn -lt $many; $turn++) {
      # Each view goes first, second, third and last in turn, so none always follows the same one.
      $view = $views.views[($round + $turn) % $many]
      if ($Only -and $view.id -ne $Only) { continue }
      Restore-State
      $row = [ordered]@{ round = $round; view = $view.id; pulse = [Probe]::Pulse() }
      $one = Start-Tisty
      Start-Sleep -Seconds 10
      $row.restCpu = [Probe]::Busy($one.Process, 10000)
      $row.rest = Get-Weight $one.Process
      $row.open = Get-Drawn (Open-View $places.($view.id) $view.watched)
      Start-Sleep -Seconds 5
      $row.viewCpu = [Probe]::Busy($one.Process, 5000)
      $row.opened = Get-Weight $one.Process
      if ($round -eq $First) { Save-Shot "measured-$($view.id)" }
      Add-Result 'views.jsonl' $row
    }
  }
}

function Measure-Starts($file, [switch]$Cold) {
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    Restore-State
    $row = [ordered]@{ round = $round; pulse = [Probe]::Pulse() }
    if ($Cold) { Clear-FileCache; $row.disk = [Probe]::Disk("$room\disk.bin") }
    $one = Start-Tisty
    $row.window = $one.Window; $row.start = Get-Drawn $one.Drawn
    Add-Result $file $row
  }
}

# The click falls on the words of the page, wherever that is: each key makes one more save.
function Measure-Saves {
  $made = Get-Content "$room\made\workspace.json" -Raw | ConvertFrom-Json
  Restore-State
  $one = Start-Tisty
  Start-Sleep -Seconds 5
  $at = [Probe]::Place($script:window)
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    foreach ($size in @(@('small', $made.smallDoc, 'Documento corto'), @('big', $made.bigDoc, 'Documento grande'))) {
      # By its title in the search box: its link would open the viewer, which does not write.
      [Probe]::Press($at.Left + $views.search.x, $at.Top + $views.search.y)
      Start-Sleep -Milliseconds 500
      [Probe]::Chord(0x41)
      foreach ($one in $size[2].ToCharArray()) { [Probe]::Type($one); Start-Sleep -Milliseconds 30 }
      Start-Sleep -Seconds 2
      if ($round -eq $First) { Save-Shot "search-$($size[0])" }
      [Probe]::Press($at.Left + $views.found.x, $at.Top + $views.found.y)
      Start-Sleep -Seconds 3
      [Probe]::Press($at.Left + $views.words.x, $at.Top + $views.words.y)
      Start-Sleep -Milliseconds 800
      if ($round -eq $First) { Save-Shot "saves-$($size[0])" }
      $file = Get-ChildItem "$store\data\docs" -Filter "$($size[1]).md" | Select-Object -First 1
      $row = [ordered]@{ round = $round; size = $size[0]; pulse = [Probe]::Pulse(); took = @() }
      for ($n = 0; $n -lt 12; $n++) {
        $took = [Probe]::Saved($file.FullName, 'a', 10000)
        if ($took -lt 0 -and $n -eq 0) { Save-Shot 'not-saved'; throw "a key did not reach the $($size[0]) document: see not-saved.png" }
        $row.took += $took
        # Past the page's own pause, so no key joins the save before it.
        Start-Sleep -Milliseconds 900
      }
      Add-Result 'saves.jsonl' $row
    }
  }
}

function Measure-Mcp {
  $made = Get-Content "$room\made\workspace.json" -Raw | ConvertFrom-Json
  Restore-State
  $one = Start-Tisty
  Start-Sleep -Seconds 10
  $page = [regex]::Matches((Get-Content "$store\data\docs\$($made.diary).md" -Raw), 'tisty:doc/([\w-]+)') | Select-Object -Last 1
  $page = $page.Groups[1].Value
  $rule = Get-ChildItem "$store\data\docs" -Filter *.md | Where-Object { (Get-Content $_.FullName -Raw -Encoding UTF8) -match '(?m)^# Regla 1\s*$' }
  $rule = ($rule | Select-Object -First 1).BaseName
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    $door = New-Object Door "$app\tisty.exe"
    $row = [ordered]@{ round = $round; pulse = [Probe]::Pulse(); opened = $door.Opened; tools = $door.Ask('tools/list', '{}'); calls = @() }
    for ($n = 0; $n -lt 5; $n++) {
      foreach ($call in $views.mcp) {
        # Tisty takes few proposals at a time until the person answers them, so those go once a round.
        if ($call.once -and $n -gt 0) { continue }
        $words = ($call.arguments | ConvertTo-Json -Compress -Depth 8).Replace('{diary}', $page).Replace('{book}', $made.diary)
        $words = $words.Replace('{ideas}', $made.ideasSheet).Replace('{plain}', $made.smallDoc).Replace('{rule}', $rule).Replace('{n}', "$round-$n")
        $took = $door.Ask('tools/call', "{`"name`":`"$($call.tool)`",`"arguments`":$words}")
        $refused = $door.Said.Contains('"isError":true') -or $door.Said.Contains('"error":')
        $row.calls += @{ id = $call.id; took = $took; bytes = $door.Said.Length; refused = $refused }
        if ($round -eq $First -and $n -eq 0) { Add-Result 'mcp-said.jsonl' @{ id = $call.id; asked = $words; said = $door.Said } }
      }
    }
    $door.Close()
    Add-Result 'mcp.jsonl' $row
  }
}

switch ($Phase) {
  'cold' { Measure-Starts 'cold.jsonl' -Cold }
  'warm' { Measure-Starts 'warm.jsonl' }
  'views' { Measure-Views }
  'saves' { Measure-Saves }
  'mcp' { Measure-Mcp }
}
Stop-Tisty
"$Phase done"
