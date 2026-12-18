<#
  Prova no Windows reaproveitando uma pasta fixa (sem clonar nem recompilar tudo a cada item).

  Uso:  powershell -File scripts\windows\prova_fixa.ps1 -Ramo claude/meu-ramo [-Pasta "D:\Projetos\Tabela SIGTAP\_prova_cache"]
  Cria/atualiza <Pasta>\repo (clone) e usa <Pasta>\target (CARGO_TARGET_DIR) para compilar só o que mudou.
  Nunca apaga nada. Saída: <Pasta>\target\release\sa-cli.exe e sigtap-aberto.exe (se compilou o app).
  Escrito sem execução no Windows: confira na primeira rodada.
#>
param(
  [Parameter(Mandatory = $true)][string]$Ramo,
  [string]$Pasta = "D:\Projetos\Tabela SIGTAP\_prova_cache",
  [string]$Origem = "https://github.com/NovaGenTecnologia/SIGTAP-aberto.git",
  [switch]$SemApp
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $Pasta | Out-Null
$Repo = Join-Path $Pasta "repo"
$env:CARGO_TARGET_DIR = Join-Path $Pasta "target"
git config --global --add safe.directory ($Repo -replace '\\', '/') | Out-Null
if (-not (Test-Path (Join-Path $Repo ".git"))) { git clone $Origem $Repo }
git -C $Repo fetch origin $Ramo
git -C $Repo checkout -B prova FETCH_HEAD
if (-not $SemApp -and (Test-Path (Join-Path $Repo "crates\app\web\package.json"))) {
  Push-Location (Join-Path $Repo "crates\app\web"); npm ci --silent; npm run build --silent; Pop-Location
}
Push-Location $Repo
cargo build --release -p sa-cli
if (-not $SemApp) { cargo build --release -p sa-app }
Pop-Location
Write-Host "Pronto em $env:CARGO_TARGET_DIR\release"
