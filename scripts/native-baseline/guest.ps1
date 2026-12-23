# What every script inside the VM shares: where things are, how the app starts and stops, and how its state goes back.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\only-in-a-vm.ps1"
Assert-BaselineMachine $PSScriptRoot
Add-Type -Path "$PSScriptRoot\Probe.cs"
[Probe]::SetProcessDPIAware() | Out-Null
$app = "$env:LOCALAPPDATA\Programs\Tisty"
$room = 'C:\baseline'
$store = "$env:USERPROFILE\.tisty"
$web = "$env:LOCALAPPDATA\dev.rgdevment.tisty"
$views = Get-Content "$PSScriptRoot\views.json" -Raw -Encoding UTF8 | ConvertFrom-Json
# A build that calls things by other names brings only the lists that differ.
if ($env:BASELINE_VIEWS) {
  $own = Get-Content $env:BASELINE_VIEWS -Raw -Encoding UTF8 | ConvertFrom-Json
  foreach ($one in $own.PSObject.Properties) { $views | Add-Member -NotePropertyName $one.Name -NotePropertyValue $one.Value -Force }
}
$out = if ($env:TVM_OUT) { $env:TVM_OUT } else { $room }

function Stop-Tisty {
  $all = @(Get-Process tisty-gui -ErrorAction SilentlyContinue | ForEach-Object { [Probe]::Family($_.Id) })
  foreach ($id in $all) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
  # The next launch would join a browser process that is still leaving, and start faster than it does.
  # Only the app's own: Windows keeps WebView2 processes of its own open.
  $until = (Get-Date).AddSeconds(20)
  while (@($all | Where-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }).Count) {
    if ((Get-Date) -gt $until) { throw 'a process of the app would not end' }
    Start-Sleep -Milliseconds 100
  }
}

function Copy-Whole($from, $to) {
  robocopy $from $to /MIR /NFL /NDL /NJH /NJS /NP /R:5 /W:1 | Out-Null
  if ($LASTEXITCODE -ge 8) { throw "could not copy $from to $to" }
}

function Save-State { Copy-Whole $store "$room\kept\store"; Copy-Whole $web "$room\kept\web" }
function Restore-State { Assert-BaselineStore $store; Stop-Tisty; Copy-Whole "$room\kept\store" $store; Copy-Whole "$room\kept\web" $web }

# purge.ps1, which runs elevated, empties the file cache each time this asks: the launch then reads the disk, as after a boot.
function Clear-FileCache {
  New-Item "$room\purge.ask" -ItemType File -Force | Out-Null
  $until = (Get-Date).AddSeconds(30)
  while (Test-Path "$room\purge.ask") {
    if ((Get-Date) -gt $until) { throw 'nobody emptied the file cache: is purge.ps1 running elevated?' }
    Start-Sleep -Milliseconds 50
  }
}

# Up to five minutes, as on a busy machine the first launch takes more than one: a slow start is written down as it was.
function Start-Tisty {
  $one = [Probe]::Launch("$app\tisty-gui.exe", 3000, 300000)
  $script:window = [Probe]::Window($one.Process, 900)
  [Probe]::SetForegroundWindow($script:window) | Out-Null
  $one
}

function Get-Names {
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  $root = [System.Windows.Automation.AutomationElement]::FromHandle($script:window)
  $at = [Probe]::Place($script:window)
  # Asked for in one trip: each property on its own is a trip to the browser's process.
  $asked = New-Object System.Windows.Automation.CacheRequest
  foreach ($one in 'NameProperty', 'ControlTypeProperty', 'BoundingRectangleProperty', 'IsOffscreenProperty') {
    $asked.Add([System.Windows.Automation.AutomationElement]::$one)
  }
  $asking = $asked.Activate()
  try { $all = $root.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition) } finally { $asking.Dispose() }
  $all | ForEach-Object {
    $now = $_.Cached
    $box = $now.BoundingRectangle
    if ($now.Name -and -not $box.IsEmpty -and -not $now.IsOffscreen) {
      [pscustomobject]@{
        name = $now.Name; kind = $now.ControlType.ProgrammaticName -replace 'ControlType\.', ''
        x = [int]($box.X + $box.Width / 2 - $at.Left); y = [int]($box.Y + $box.Height / 2 - $at.Top)
        w = [int]$box.Width; h = [int]$box.Height
      }
    }
  }
}

# A browser only builds its accessible tree once someone asks, so the first answers are short.
function Find-Name([string]$name, [string]$kind = 'Button', [switch]$Maybe) {
  $until = (Get-Date).AddSeconds($(if ($Maybe) { 10 } else { 60 }))
  while ((Get-Date) -lt $until) {
    $one = Get-Names | Where-Object { $_.name -like $name -and $_.kind -eq $kind } | Select-Object -First 1
    if ($one) { return $one }
    Start-Sleep -Milliseconds 250
  }
  if ($Maybe) { return }
  Save-Shot 'not-found'
  throw "no $kind named '$name' in the window: see not-found.png"
}

function Press-Name($step) {
  $one = Find-Name $step.name $step.kind -Maybe:([bool]$step.maybe)
  if (-not $one) { return }
  if ($step.seen) { return $one }
  # What the window is still writing pushes the rest down, and the click would fall on another thing.
  for ($try = 0; $try -lt 10; $try++) {
    Start-Sleep -Milliseconds 700
    $again = Find-Name $step.name $step.kind -Maybe:([bool]$step.maybe)
    # A notice that closed by itself is a notice answered.
    if (-not $again) { return }
    $quiet = $again.x -eq $one.x -and $again.y -eq $one.y
    $one = $again
    if ($quiet) { break }
  }
  $at = [Probe]::Place($script:window)
  [Probe]::Press($at.Left + $one.x, $at.Top + $one.y)
  Start-Sleep -Milliseconds 2500
  $one
}

function Save-Shot($name) {
  Add-Type -AssemblyName System.Drawing, System.Windows.Forms
  $all = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $picture = New-Object System.Drawing.Bitmap $all.Width, $all.Height
  $pen = [System.Drawing.Graphics]::FromImage($picture)
  $pen.CopyFromScreen($all.Left, $all.Top, 0, 0, $picture.Size)
  $picture.Save((Join-Path $out "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
  $pen.Dispose(); $picture.Dispose()
}

function Add-Result($file, $row) {
  $line = $row | ConvertTo-Json -Compress -Depth 6
  [IO.File]::AppendAllText((Join-Path $out $file), "$line`n", (New-Object Text.UTF8Encoding $false))
}
