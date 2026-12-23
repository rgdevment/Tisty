# One phase of the baseline, a line of JSON per run in %TVM_OUT%. Round 0 is the warm-up: written down, never counted.
param(
  [Parameter(Mandatory)][ValidateSet('cold', 'warm', 'views', 'saves', 'diagrams', 'over', 'opens', 'mcp')][string]$Phase,
  [int]$First = 0, [int]$Rounds = 13,
  # Starts vary the most of all, so a round may take several.
  [int]$Starts = 1,
  # Only these views, by their id and with commas between them: a baseline takes all of them.
  [string]$Only
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\guest.ps1"

function Get-Weight($id) {
  $now = [Probe]::Weigh($id)
  @{ workingSet = $now.WorkingSet; private = $now.Private; main = $now.Main; processes = $now.Processes }
}
function Get-Drawn($one) { @{ first = $one.First; done = $one.Done; legible = $one.Legible; step = $one.Step; frames = $one.Frames; still = $one.Still; curve = $one.Curve } }

# The names are looked up in a launch of their own: a window asked for its accessible tree keeps building it, and slower.
function Get-Places {
  # Kept under the hash of the names, so one changed there is looked up again.
  $names = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes(($views.views | ConvertTo-Json -Depth 6)))
  $print = (Get-FileHash -InputStream $names).Hash.Substring(0, 12)
  $kept = "$room\places-$print.json"
  $keptCounts = "$room\places-$print-counts.json"
  if ((Test-Path $kept) -and (Test-Path $keptCounts)) {
    Copy-Item $keptCounts "$out\counts.json"
    return Get-Content $kept -Raw | ConvertFrom-Json
  }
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
  [IO.File]::WriteAllText($keptCounts, ($counts | ConvertTo-Json -Compress), (New-Object Text.UTF8Encoding $false))
  Copy-Item $keptCounts "$out\counts.json"
  Get-Content $kept -Raw | ConvertFrom-Json
}

function Open-View($steps, $view) {
  $at = [Probe]::Place($script:window)
  foreach ($step in @($steps | Select-Object -SkipLast 1)) {
    [Probe]::Press($at.Left + $step.x, $at.Top + $step.y)
    Start-Sleep -Seconds 2
  }
  $last = $steps | Select-Object -Last 1
  $region = $views.region
  $width = $at.Right - $at.Left - $region.left - $region.right
  $height = $at.Bottom - $at.Top - $region.top - $region.bottom
  # One that keeps turning is never still, so a pause of it is not taken as its end in one build and not in another.
  $quiet = if ($view.turns) { $view.watched } else { 1500 }
  [Probe]::Click($at.Left + $last.x, $at.Top + $last.y, $at.Left + $region.left, $at.Top + $region.top, $width, $height, $quiet, $view.watched, $true, ($at.Left + $last.x), ($at.Top + $last.y))
}

function Measure-Views {
  $places = Get-Places
  $wanted = @($views.views | Where-Object { -not $Only -or $_.id -in $Only.Split(',') })
  $many = $wanted.Count
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    for ($turn = 0; $turn -lt $many; $turn++) {
      # Each view goes first, second, third and last in turn, so none always follows the same one.
      $view = $wanted[($round + $turn) % $many]
      Restore-State
      $row = [ordered]@{ round = $round; view = $view.id; pulse = [Probe]::Pulse() }
      $one = Start-Tisty
      Start-Sleep -Seconds 10
      $row.restCpu = [Probe]::Busy($one.Process, 10000)
      $row.rest = Get-Weight $one.Process
      $row.open = Get-Drawn (Open-View $places.($view.id) $view)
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
    for ($n = 0; $n -lt $Starts; $n++) {
      Restore-State
      $row = [ordered]@{ round = $round; pulse = [Probe]::Pulse() }
      if ($Cold) { Clear-FileCache; $row.disk = [Probe]::Disk("$room\disk.bin") }
      $one = Start-Tisty
      $row.window = $one.Window; $row.start = Get-Drawn $one.Drawn
      Add-Result $file $row
    }
  }
}

# By its title in the search box: its link would open the viewer, which does not write. Says whether it was listed.
function Search-Doc($at, $title) {
  $list = @(($at.Left + $views.found.x - 60), ($at.Top + $views.found.y - 20), 400, 32)
  $before = [Probe]::Shown($list[0], $list[1], $list[2], $list[3])
  [Probe]::Press($at.Left + $views.search.x, $at.Top + $views.search.y)
  Start-Sleep -Milliseconds 500
  [Probe]::Chord(0x41)
  foreach ($one in $title.ToCharArray()) { [Probe]::Type($one); Start-Sleep -Milliseconds 30 }
  # The first search of a launch may take many seconds, and a click opens nothing on a list not there yet or being redone.
  $took = [Probe]::Written($before, $list[0], $list[1], $list[2], $list[3], 3000, 60000)
  if ($took -lt 0) { Save-Shot 'not-listed' }
  $took -ge 0
}

function Get-Region($at) {
  $region = $views.region
  $left = $at.Left + $region.left; $top = $at.Top + $region.top
  @{ left = $left; top = $top; width = $at.Right - $left - $region.right; height = $at.Bottom - $top - $region.bottom }
}

# Each document is weighed at its most, as it opens and as it is read to its end, and at rest once read, with the pointer
# kept beside the diagrams.
# By the search, as its address opens the light viewer, where no plugin draws.
function Measure-Diagrams {
  $many = $views.diagrams.Count
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    for ($turn = 0; $turn -lt $many; $turn++) {
      $doc = $views.diagrams[($round + $turn) % $many]
      # One whose end was not seen is launched anew, as what it weighs says nothing.
      for ($try = 1; $try -le 3; $try++) {
        Restore-State
        $row = [ordered]@{ round = $round; many = $doc.many; tries = $try; pulse = [Probe]::Pulse() }
        $one = Start-Tisty
        Start-Sleep -Seconds 10
        $row.rest = Get-Weight $one.Process
        $at = [Probe]::Place($script:window)
        $box = Get-Region $at
        $middle = $box.top + [int]($box.height / 2)
        if (-not (Search-Doc $at $doc.title)) { continue }
        $scale = New-Object Scale $one.Process
        try {
          [Probe]::Press($at.Left + $views.found.x, $at.Top + $views.found.y)
          Start-Sleep -Milliseconds 30
          [Probe]::SetCursorPos($at.Left + $views.aside.x, $at.Top + $views.aside.y) | Out-Null
          Start-Sleep -Seconds 12
          $row.openedMost = $scale.Taken()
          $row.opened = Get-Weight $one.Process
          if ($round -eq $First) { Save-Shot "diagrams-$($doc.many)" }
          $scale.Taken() | Out-Null
          $row.screens = [Probe]::Read($at.Left + $views.aside.x, $middle, $box.left, $box.top, $box.width, $box.height, 200)
          $row.readMost = $scale.Taken()
          Start-Sleep -Seconds 10
          $row.read = Get-Weight $one.Process
          if ($round -eq $First) { Save-Shot "diagrams-$($doc.many)-read" }
        } finally { $scale.Dispose() }
        # Asked once everything is weighed, as asking for the names makes the browser keep them.
        $row.whole = [bool](Find-Name "*$($views.last) $($doc.title).*" 'Text' -Maybe)
        if ($row.whole) { break }
      }
      Add-Result 'diagrams.jsonl' $row
    }
  }
}

# What each keeps 20 s after it opens, as WebView2 holds on to an empty process for some ten; and the most it takes read
# with the pointer over its diagrams, as a person reads: a plugin may wake each one it reaches.
function Measure-Over {
  $many = $views.diagrams.Count
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    for ($turn = 0; $turn -lt $many; $turn++) {
      $doc = $views.diagrams[($round + $turn) % $many]
      for ($try = 1; $try -le 3; $try++) {
        Restore-State
        $row = [ordered]@{ round = $round; many = $doc.many; tries = $try; pulse = [Probe]::Pulse() }
        $one = Start-Tisty
        Start-Sleep -Seconds 5
        $at = [Probe]::Place($script:window)
        $box = Get-Region $at
        if (-not (Search-Doc $at $doc.title)) { continue }
        [Probe]::Press($at.Left + $views.found.x, $at.Top + $views.found.y)
        Start-Sleep -Milliseconds 30
        [Probe]::SetCursorPos($at.Left + $views.aside.x, $at.Top + $views.aside.y) | Out-Null
        Start-Sleep -Seconds 20
        $row.settled = Get-Weight $one.Process
        if ($round -eq $First) { Save-Shot "settled-$($doc.many)" }
        $scale = New-Object Scale $one.Process
        try {
          $row.screens = [Probe]::Read($at.Left + $views.words.x, $box.top + [int]($box.height / 2), $box.left, $box.top, $box.width, $box.height, 200)
          $row.most = $scale.Taken()
        } finally { $scale.Dispose() }
        if ($round -eq $First) { Save-Shot "over-$($doc.many)" }
        $row.whole = [bool](Find-Name "*$($views.last) $($doc.title).*" 'Text' -Maybe)
        if ($row.whole) { break }
      }
      Add-Result 'over.jsonl' $row
    }
  }
}

# The same documents timed as they open, in launches where nothing weighs them.
function Measure-Opens {
  $many = $views.diagrams.Count
  for ($round = $First; $round -lt $First + $Rounds; $round++) {
    for ($turn = 0; $turn -lt $many; $turn++) {
      $doc = $views.diagrams[($round + $turn) % $many]
      for ($try = 1; $try -le 3; $try++) {
        Restore-State
        $row = [ordered]@{ round = $round; many = $doc.many; tries = $try; pulse = [Probe]::Pulse() }
        Start-Tisty | Out-Null
        Start-Sleep -Seconds 3
        $at = [Probe]::Place($script:window)
        # Only the page, as the index beside it comes later and is not the document.
        $page = $views.page
        if (-not (Search-Doc $at $doc.title)) { continue }
        $row.open = Get-Drawn ([Probe]::Click($at.Left + $views.found.x, $at.Top + $views.found.y, ($at.Left + $page.left), ($at.Top + $page.top), $page.width, $page.height, 1500, 5000, $true, ($at.Left + $views.aside.x), ($at.Top + $views.aside.y)))
        if ($round -eq $First) { Save-Shot "opens-$($doc.many)" }
        # The first words tell it opened, and the title that it is the one asked for.
        $row.whole = [bool]((Find-Name $views.first 'Text' -Maybe) -and (Find-Name $doc.title 'Text' -Maybe))
        if ($row.whole) { break }
      }
      Add-Result 'opens.jsonl' $row
    }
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
      if (-not (Search-Doc $at $size[2])) { throw "the search never listed '$($size[2])': see not-listed.png" }
      if ($round -eq $First) { Save-Shot "search-$($size[0])" }
      [Probe]::Press($at.Left + $views.found.x, $at.Top + $views.found.y)
      Start-Sleep -Seconds 3
      [Probe]::Press($at.Left + $views.words.x, $at.Top + $views.words.y)
      Start-Sleep -Milliseconds 800
      if ($round -eq $First) { Save-Shot "saves-$($size[0])" }
      $file = Get-ChildItem "$store\data\docs" -Filter "$($size[1]).md" | Select-Object -First 1
      $row = [ordered]@{ round = $round; size = $size[0]; pulse = [Probe]::Pulse(); typed = @(); took = @() }
      # The line and the two under it, where the letters go as they push the words. Each is a word of its own, spelled
      # right, so no red line comes late and is taken for the next one.
      $strip = $at.Left + $views.region.left
      $line = $at.Top + $views.words.y - 14
      $wide = $at.Right - $strip - $views.region.right
      for ($n = 0; $n -lt 40; $n++) {
        # The space has to be on the screen first, or a slow page would be timed on it and not on the letter.
        [Probe]::Typed(' ', $strip, $line, $wide, 82, 1000) | Out-Null
        Start-Sleep -Milliseconds 200
        $row.typed += [Probe]::Typed('a', $strip, $line, $wide, 82, 5000)
        Start-Sleep -Milliseconds 200
      }
      if ($round -eq $First) { Save-Shot "typed-$($size[0])" }
      # Past the save those keys leave to do.
      Start-Sleep -Milliseconds 2500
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
  'diagrams' { Measure-Diagrams }
  'over' { Measure-Over }
  'opens' { Measure-Opens }
  'mcp' { Measure-Mcp }
}
Stop-Tisty
"$Phase done"
