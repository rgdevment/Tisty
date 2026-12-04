param(
  [Parameter(Mandatory)][string]$Setup,
  [switch]$Force
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$Setup = (Resolve-Path -LiteralPath $Setup).Path
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\Tisty'
$tisty = Join-Path $installDir 'tisty.exe'
$gui = Join-Path $installDir 'tisty-gui.exe'
$stores = @((Join-Path $env:USERPROFILE '.tisty'), (Join-Path $env:LOCALAPPDATA 'Tisty'))
$word = 'smokezebra' + [guid]::NewGuid().ToString('N').Substring(0, 8)
$failures = New-Object System.Collections.Generic.List[string]
$script:app = $null
$script:server = $null
$script:next = 0

function Check([string]$name, [scriptblock]$body) {
  try {
    & $body
    Write-Host "ok    $name"
  } catch {
    $failures.Add($name)
    Write-Host "FAIL  $name -- $($_.Exception.Message)"
  }
}

function Expect([bool]$condition, [string]$what) {
  if (-not $condition) { throw $what }
}

function OnUserPath {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
  try {
    $raw = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
  } finally {
    $key.Close()
  }
  $entries = $raw -split ';' | Where-Object { $_ } | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') }
  @($entries | Where-Object { $_ -ieq $installDir }).Count -gt 0
}

function StoresWithData {
  @($stores | Where-Object { Test-Path (Join-Path $_ 'data') })
}

function WaitFor([string]$what, [scriptblock]$ready, [int]$seconds) {
  $until = (Get-Date).AddSeconds($seconds)
  while (-not (& $ready)) {
    if ((Get-Date) -gt $until) { throw "gave up waiting for $what after ${seconds}s" }
    Start-Sleep -Milliseconds 500
  }
}

function Spawn([string]$exe, [string]$arguments) {
  $psi = New-Object System.Diagnostics.ProcessStartInfo
  $psi.FileName = $exe
  $psi.Arguments = $arguments
  $psi.RedirectStandardInput = $true
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  $psi.UseShellExecute = $false
  $psi.CreateNoWindow = $true
  $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
  [System.Diagnostics.Process]::Start($psi)
}

function McpStart {
  $script:server = Spawn $tisty 'mcp'
  # A full stderr pipe would stop the server.
  $script:errors = $script:server.StandardError.ReadToEndAsync()
  $script:writer = New-Object System.IO.StreamWriter($script:server.StandardInput.BaseStream, (New-Object Text.UTF8Encoding $false))
  $script:writer.AutoFlush = $true
}

function McpSend([string]$method, $params) {
  $script:next++
  $id = $script:next
  $message = @{ jsonrpc = '2.0'; id = $id; method = $method }
  if ($null -ne $params) { $message.params = $params }
  $script:writer.WriteLine(($message | ConvertTo-Json -Depth 20 -Compress))
  while ($true) {
    $read = $script:server.StandardOutput.ReadLineAsync()
    if (-not $read.Wait(60000)) { throw "no answer to $method within 60s" }
    if ($null -eq $read.Result) { throw "the server closed its output at $method. stderr: $($script:errors.Result)" }
    $parsed = $null
    try { $parsed = $read.Result | ConvertFrom-Json } catch { continue }
    if ($parsed.PSObject.Properties.Name -contains 'id' -and $parsed.id -eq $id) { return $parsed }
  }
}

function McpCall([string]$tool, $arguments) {
  $reply = McpSend 'tools/call' @{ name = $tool; arguments = $arguments }
  if ($reply.PSObject.Properties.Name -contains 'error') { throw "$tool failed: $($reply.error | ConvertTo-Json -Compress)" }
  $text = (@($reply.result.content) | ForEach-Object { $_.text }) -join "`n"
  if ($reply.result.PSObject.Properties.Name -contains 'isError' -and $reply.result.isError) { throw "$tool refused: $text" }
  $text
}

function McpStop {
  if (-not $script:server) { return }
  try { $script:server.StandardInput.Close() } catch { Write-Verbose 'stdin was already closed' }
  if (-not $script:server.WaitForExit(10000)) { $script:server.Kill() }
  $script:server = $null
}

function StopApp {
  if ($script:app -and -not $script:app.HasExited) { Stop-Process -Id $script:app.Id -Force -ErrorAction SilentlyContinue }
}

function IdOf([string]$text) {
  $found = [regex]::Matches($text, '\[([0-9A-Za-z][0-9A-Za-z-]{6,})\]')
  Expect ($found.Count -gt 0) "no id in the answer: $text"
  $found[$found.Count - 1].Groups[1].Value
}

if (-not $Force -and ((Test-Path $installDir) -or @(StoresWithData).Count -gt 0)) {
  throw "this machine already has Tisty ($installDir or $($stores -join ', ')): use a clean one, or -Force to go on anyway"
}

try {
  Check 'C1 the silent install finishes' {
    $run = Start-Process -FilePath $Setup -ArgumentList '/S' -Wait -PassThru
    Expect ($run.ExitCode -eq 0) "the installer ended with $($run.ExitCode)"
  }

  Check 'C1 tisty-gui.exe and tisty.exe are in the install folder' {
    Expect (Test-Path $gui) "missing $gui"
    Expect (Test-Path $tisty) "missing $tisty"
  }

  # The installer does neither: the first start registers the assistant door and, once it has, puts tisty.exe on the PATH.
  Check 'C1 the first start puts tisty.exe on the PATH' {
    $script:app = Start-Process -FilePath $gui -ArgumentList '--hushed' -PassThru
    WaitFor 'the app to put tisty.exe on the PATH' { OnUserPath } 90
  }

  Check 'C4 initialize and tools/list answer with the tools of each family' {
    McpStart
    $hello = McpSend 'initialize' @{ protocolVersion = '2025-06-18'; capabilities = @{}; clientInfo = @{ name = 'claude-code'; version = '2.0' } }
    Expect ($null -ne $hello.result.serverInfo) 'initialize carries no serverInfo'
    $script:writer.WriteLine((@{ jsonrpc = '2.0'; method = 'notifications/initialized' } | ConvertTo-Json -Compress))
    $tools = @((McpSend 'tools/list' $null).result.tools | ForEach-Object { $_.name })
    foreach ($family in 'workspace_', 'task_', 'doc_') {
      Expect (@($tools | Where-Object { $_.StartsWith($family) }).Count -gt 0) "no $family* tool in: $($tools -join ', ')"
    }
    Expect ($tools -contains 'file_transfer') 'no file_transfer tool'
  }

  Check 'C5 a task goes from creation to resolved and every read shows it' {
    $id = IdOf (McpCall 'task_create' @{ title = "Smoke $word"; for = 'agent'; steps = @('first step', 'second step') })
    $read = McpCall 'workspace_read' @{ task = $id }
    Expect ($read -match 'first step' -and $read -match 'second step') "the steps are not in the task: $read"
    $null = McpCall 'task_edit_steps' @{ task = $id; action = 'tick'; steps = @('first step'); state = 'smoke: one of two' }
    $read = McpCall 'workspace_read' @{ task = $id }
    Expect ($read -match 'smoke: one of two') "the state did not show after ticking: $read"
    $null = McpCall 'task_edit_steps' @{ task = $id; action = 'tick'; steps = @('second step') }
    $null = McpCall 'task_note' @{ task = $id; action = 'add'; body = "note $word" }
    $read = McpCall 'workspace_read' @{ task = $id }
    Expect ($read -match "note $word") "the note did not show: $read"
    $null = McpCall 'task_resolve' @{ task = $id; outcome = 'done'; body = 'smoke: resolved by the installer test' }
    $read = McpCall 'workspace_read' @{ task = $id }
    Expect ($read -match 'smoke: resolved by the installer test') "the resolution did not show: $read"
  }

  Check 'C6 a document is created, edited in place, read and found' {
    $id = IdOf (McpCall 'doc_create' @{ body = "Smoke document $word`nfirst line of the body" })
    $null = McpCall 'doc_edit' @{ doc = $id; mode = 'append'; content = "the body now says $word" }
    $read = McpCall 'workspace_read' @{ doc = $id }
    Expect ($read -match "the body now says $word") "the edit did not show: $read"
    $found = McpCall 'workspace_search' @{ query = $word }
    Expect ($found -match [regex]::Escape($id)) "the search for $word did not find the document: $found"
  }
  McpStop

  Check 'C7 what the MCP wrote is in a store of the user' {
    $script:kept = @(StoresWithData)
    Expect ($script:kept.Count -gt 0) "no data folder in: $($stores -join ', ')"
  }

  Check 'C8 the stop hook ends with 0 on a minimal payload' {
    $hook = Spawn $tisty 'hook claude-code stop'
    $out = $hook.StandardOutput.ReadToEndAsync()
    $err = $hook.StandardError.ReadToEndAsync()
    $hook.StandardInput.Write('{"session_id":"smoke","hook_event_name":"Stop","stop_hook_active":false}')
    $hook.StandardInput.Close()
    Expect ($hook.WaitForExit(60000)) 'the hook did not end within 60s'
    Expect ($hook.ExitCode -eq 0) "the hook ended with $($hook.ExitCode). stderr: $($err.Result) stdout: $($out.Result)"
  }

  StopApp

  Check 'C9 the silent uninstall takes tisty.exe off the PATH and leaves the data' {
    $uninstaller = Join-Path $installDir 'uninstall.exe'
    Expect (Test-Path $uninstaller) "no uninstaller at $uninstaller"
    # Without _?= the uninstaller copies itself elsewhere and returns before it has removed anything.
    $run = Start-Process -FilePath $uninstaller -ArgumentList '/S', "_?=$installDir" -Wait -PassThru
    Expect ($run.ExitCode -eq 0) "the uninstaller ended with $($run.ExitCode)"
    Expect (-not (OnUserPath)) "$installDir is still on the user's PATH"
    Expect (-not (Test-Path $tisty)) "$tisty is still there"
    foreach ($one in $script:kept) { Expect (Test-Path (Join-Path $one 'data')) "$one\data is gone" }
  }
} finally {
  McpStop
  StopApp
}

if ($failures.Count -gt 0) {
  Write-Host "`n$($failures.Count) failed: $($failures -join '; ')"
  exit 1
}
Write-Host "`nevery check passed"
