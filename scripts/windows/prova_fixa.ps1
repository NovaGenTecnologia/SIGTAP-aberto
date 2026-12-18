<#
  Prova no Windows reaproveitando uma pasta fixa (sem clonar nem recompilar tudo a cada item).

  Uso:  powershell -File scripts\windows\prova_fixa.ps1 -Ramo claude/meu-ramo [-Pasta "D:\Projetos\Tabela SIGTAP\_prova_cache"] [-Features depuracao-remota]
  Cria/atualiza <Pasta>\repo (clone) e usa <Pasta>\target (CARGO_TARGET_DIR) para compilar só o que mudou.
  Nunca apaga nada e não mexe na configuração global do git. Para no primeiro comando que falhar (git, npm ou cargo)
  e só escreve "Pronto" se tudo deu certo. Saída: <Pasta>\target\release\sigtap-aberto-cli.exe e sigtap-aberto.exe (se compilou o app).
  Escrito sem execução no Windows: confira na primeira rodada.
#>
param(
  [Parameter(Mandatory = $true)][string]$Ramo,
  [string]$Pasta = "D:\Projetos\Tabela SIGTAP\_prova_cache",
  [string]$Origem = "https://github.com/NovaGenTecnologia/SIGTAP-aberto.git",
  [switch]$SemApp,
  # Recursos do aplicativo (cargo --features), separados por vírgula. "desenvolvimento" deixa "Manter arquivos baixados" ligado
  # por padrão (só em prova; os pacotes de release não usam). Para somar a porta de depuração: "desenvolvimento,depuracao-remota".
  [string]$Features = "desenvolvimento"
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $Pasta | Out-Null
$Repo = Join-Path $Pasta "repo"
$env:CARGO_TARGET_DIR = Join-Path $Pasta "target"
$GitSeguro = @("-c", "safe.directory=$($Repo -replace '\\', '/')")

# Roda um comando externo e para se ele devolver código de saída diferente de zero.
function Executar([string]$Nome, [scriptblock]$Comando) {
  # No Windows PowerShell 5.1, o texto que git/npm/cargo escrevem em stderr viraria erro com "Stop": vale só o código de saída.
  $antes = $ErrorActionPreference
  $ErrorActionPreference = "Continue"
  try { & $Comando } finally { $ErrorActionPreference = $antes }
  if ($LASTEXITCODE -ne 0) { throw "$Nome falhou (código de saída $LASTEXITCODE). Confira a mensagem acima." }
}

if (-not (Test-Path (Join-Path $Repo ".git"))) { Executar "git clone" { git clone $Origem $Repo } }
Executar "git fetch" { git @GitSeguro -C $Repo fetch origin $Ramo }
Executar "git checkout" { git @GitSeguro -C $Repo checkout -B prova FETCH_HEAD }
if (-not $SemApp -and (Test-Path (Join-Path $Repo "crates\app\web\package.json"))) {
  Push-Location (Join-Path $Repo "crates\app\web")
  try {
    Executar "npm ci" { npm ci --silent }
    Executar "npm run build" { npm run build --silent }
  } finally { Pop-Location }
}
Push-Location $Repo
try {
  Executar "cargo build sa-cli" { cargo build --release --locked -p sa-cli }
  if (-not $SemApp) {
    $ArgsApp = @("build", "--release", "--locked", "-p", "sa-app")
    if ($Features) { $ArgsApp += @("--features", $Features) }
    Executar "cargo build sa-app" { cargo @ArgsApp }
  }
} finally { Pop-Location }
Write-Host "Pronto em $env:CARGO_TARGET_DIR\release"
