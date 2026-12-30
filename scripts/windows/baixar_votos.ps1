<#
  Baixa os votos acumulados no serviço (só o mantenedor). Lê o token cifrado pela sua conta do Windows e o entrega
  só ao processo do comando; ele não fica em variável de ambiente nem no histórico.

  Uso:  powershell -ExecutionPolicy Bypass -File scripts\windows\baixar_votos.ps1 -Saida votos.csv [-Cli CAMINHO] [-Servico https://consenso.novagentecnologia.com.br]
#>
param(
  [Parameter(Mandatory = $true)][string]$Saida,
  [string]$Cli = "",
  [string]$Servico = "https://consenso.novagentecnologia.com.br",
  [string]$ArqToken = (Join-Path $env:USERPROFILE "SIGTAP-chaves-consenso\token-exportar.dpapi")
)
$ErrorActionPreference = "Stop"
$Repo = if (Test-Path (Join-Path $PSScriptRoot "servico\schema.sql")) { $PSScriptRoot } else { (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path }
if (-not $Cli) {
  foreach ($c in @("$Repo\target\release\sigtap-aberto-cli.exe", $(if ($env:CARGO_TARGET_DIR) { "$env:CARGO_TARGET_DIR\release\sigtap-aberto-cli.exe" }), (Join-Path $PSScriptRoot "sigtap-aberto-cli.exe"), $(Get-Command sigtap-aberto-cli.exe -ErrorAction SilentlyContinue | ForEach-Object { $_.Source }))) {
    if ($c -and (Test-Path $c)) { $Cli = $c; break }
  }
}
if (-not $Cli -or -not (Test-Path $Cli)) { Write-Host "PAROU: não achei sigtap-aberto-cli.exe (repositório, CARGO_TARGET_DIR, ao lado do script, PATH); passe -Cli." -ForegroundColor Red; exit 1 }
if (-not (Test-Path $ArqToken)) { Write-Host "PAROU: não achei o token em $ArqToken. Rode antes publicar_consenso.ps1." -ForegroundColor Red; exit 1 }
$seguro = Get-Content $ArqToken | ConvertTo-SecureString
$ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($seguro)
try {
  $env:SA_TOKEN_EXPORTAR = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
  & $Cli tuss-votos-baixar $Servico --saida $Saida
  $codigo = $LASTEXITCODE
} finally {
  Remove-Item Env:\SA_TOKEN_EXPORTAR -ErrorAction SilentlyContinue
  [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
}
exit $codigo
