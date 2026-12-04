param(
  [Parameter(Mandatory = $true)]
  [string]$Thumbprint,

  [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
  [string[]]$Files
)

$ErrorActionPreference = "Stop"

$signtool = Get-ChildItem -Path "C:\Program Files (x86)\Windows Kits\10\bin" `
  -Recurse -Filter "signtool.exe" |
  Where-Object { $_.FullName -match "\\x64\\" } |
  Sort-Object FullName -Descending |
  Select-Object -First 1

if (-not $signtool) {
  Write-Error "signtool.exe (x64) not found under Windows Kits"
  exit 1
}

$tsas = @(
  "http://timestamp.digicert.com",
  "http://timestamp.sectigo.com",
  "http://time.certum.pl",
  "http://tsa.globalsign.com/tsa/r6advanced1"
)

foreach ($tsa in $tsas) {
  Write-Host "Signing $($Files -join ', ') with TSA $tsa"
  & $signtool.FullName sign /sha1 $Thumbprint /fd sha256 /tr $tsa /td sha256 @Files
  if ($LASTEXITCODE -eq 0) {
    exit 0
  }
  Write-Warning "signtool failed with TSA $tsa (exit $LASTEXITCODE); trying next server"
  Start-Sleep -Seconds 3
}

Write-Error "signing failed across all timestamp servers"
exit 1
