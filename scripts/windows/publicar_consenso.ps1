<#
  Publica o serviço da base colaborativa na sua conta da Cloudflare. Rode uma vez; pode rodar de novo sem duplicar nada.

  Uso:  powershell -ExecutionPolicy Bypass -File scripts\windows\publicar_consenso.ps1 [-Cli CAMINHO\sigtap-aberto-cli.exe]

  O que faz, nesta ordem (para com mensagem clara no primeiro passo que falhar):
    1. confere o Node.js e a pasta servico\consenso
    2. abre o navegador para você entrar na Cloudflare (só se ainda não entrou)
    3. cria o banco "consenso" (ou reaproveita) e grava o id em servico\consenso\wrangler.local.toml (arquivo local, fora do git)
    4. cria as tabelas
    5. publica o serviço em consenso.novagentecnologia.com.br
    6. cria o token de exportação e o guarda no serviço e, cifrado pela sua conta do Windows (DPAPI), em %USERPROFILE%\SIGTAP-chaves-consenso\token-exportar.dpapi (nunca é mostrado)
    7. gera as chaves de assinatura (pede uma senha sua) em %USERPROFILE%\SIGTAP-chaves-consenso e grava as PÚBLICAS em chaves-publicas.txt (pasta própria) ou catalogo\chaves_consenso.txt (repositório)
  Com -Prova faz só o que não toca a conta (1, tabelas em banco local, 7 em pasta temporária): não entra na Cloudflare e não publica.
#>
param(
  [string]$Cli = "",
  [switch]$Prova
)
$ErrorActionPreference = "Stop"
# Dois formatos: pasta própria (servico\ e o CLI ao lado do script; criada por montar_pasta_publicar.ps1) ou dentro do repositório.
$PastaPropria = Test-Path (Join-Path $PSScriptRoot "servico\schema.sql")
if ($PastaPropria) {
  $Repo = $PSScriptRoot
  $Servico = Join-Path $PSScriptRoot "servico"
  $ArqPublicas = Join-Path $PSScriptRoot "chaves-publicas.txt"
} else {
  $Repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
  $Servico = Join-Path $Repo "servico\consenso"
  $ArqPublicas = Join-Path $Repo "catalogo\chaves_consenso.txt"
}
$Local = Join-Path $Servico "wrangler.local.toml"
$Dominio = "consenso.novagentecnologia.com.br"
$env:WRANGLER_SEND_METRICS = "false"

function Falhar([string]$msg) { Write-Host ""; Write-Host "PAROU: $msg" -ForegroundColor Red; exit 1 }
function Passo([string]$msg) { Write-Host ""; Write-Host "== $msg" -ForegroundColor Cyan }

# Roda um comando externo; devolve a saída como texto e para se o código de saída não for zero.
function Rodar([string]$Nome, [scriptblock]$Comando, [switch]$Mostrar) {
  $antes = $ErrorActionPreference; $ErrorActionPreference = "Continue"
  try { $saida = (& $Comando 2>&1 | Out-String) } finally { $ErrorActionPreference = $antes }
  if ($LASTEXITCODE -ne 0) { Write-Host $saida; Falhar "$Nome falhou (código $LASTEXITCODE). Leia a mensagem acima; se não entender, copie e mande à Claude." }
  if ($Mostrar) { Write-Host $saida }
  return $saida
}
function W { & npx.cmd --yes wrangler@4 @args }

Passo "1. Conferindo o ambiente"
if (-not (Get-Command node -ErrorAction SilentlyContinue)) { Falhar "Node.js não encontrado. Instale a versão LTS (no PowerShell: winget install OpenJS.NodeJS.LTS; ou baixe em https://nodejs.org), feche esta janela, abra de novo e rode este script outra vez." }
if (-not (Test-Path (Join-Path $Servico "schema.sql"))) { Falhar "Não achei $Servico\schema.sql. Rode o script da pasta publicar_consenso ou de dentro do repositório do SIGTAP Aberto." }
if (-not $Cli) {
  foreach ($c in @((Join-Path $PSScriptRoot "sigtap-aberto-cli.exe"), "$Repo\target\release\sigtap-aberto-cli.exe", $(if ($env:CARGO_TARGET_DIR) { "$env:CARGO_TARGET_DIR\release\sigtap-aberto-cli.exe" }), (Join-Path $PSScriptRoot "sigtap-aberto-cli.exe"), $(Get-Command sigtap-aberto-cli.exe -ErrorAction SilentlyContinue | ForEach-Object { $_.Source }))) {
    if ($c -and (Test-Path $c)) { $Cli = $c; break }
  }
}
if (-not $Cli -or -not (Test-Path $Cli)) { Falhar "Não achei sigtap-aberto-cli.exe (procurei em target\release do repositório, CARGO_TARGET_DIR, ao lado do script e no PATH). Passe o caminho: -Cli CAMINHO\sigtap-aberto-cli.exe" }
Write-Host "Node $(node -v); CLI: $Cli (de $((Get-Item $Cli).LastWriteTime))"

if ($Prova) {
  Passo "Prova sem conta: tabelas em banco local"
  Push-Location $Servico
  try {
    $modelo = (Get-Content (Join-Path $Servico "wrangler.toml") -Raw) -replace 'PREENCHER', '00000000-0000-0000-0000-000000000000'
    Set-Content -Path $Local -Value $modelo -Encoding UTF8
    Rodar "criar as tabelas locais" { W d1 execute consenso --local --file=schema.sql -c wrangler.local.toml } | Out-Null
    Write-Host "Tabelas criadas no banco local."
  } finally {
    Pop-Location
    # A prova não deixa nada para trás: o arquivo de configuração fictício e o banco local.
    Remove-Item -Force -ErrorAction SilentlyContinue -LiteralPath $Local
    $locais = Join-Path $Servico ".wrangler"
    if (Test-Path $locais) { Remove-Item -Recurse -Force -ErrorAction SilentlyContinue -LiteralPath $locais }
  }
} else {
  Push-Location $Servico
  try {
    Passo "2. Entrando na Cloudflare"
    $quem = (W whoami 2>&1 | Out-String)
    if ($quem -match "not authenticated|not logged|Not logged") {
      Write-Host "O navegador vai abrir: entre com a conta que tem o domínio e autorize."
      Rodar "o login" { W login } | Out-Null
    } else { Write-Host "Já está conectado." }

    Passo "3. Banco de dados"
    $lista = Rodar "listar os bancos" { W d1 list --json } | ConvertFrom-Json
    $banco = $lista | Where-Object { $_.name -eq "consenso" } | Select-Object -First 1
    if (-not $banco) {
      Rodar "criar o banco" { W d1 create consenso } | Out-Null
      $lista = Rodar "listar os bancos" { W d1 list --json } | ConvertFrom-Json
      $banco = $lista | Where-Object { $_.name -eq "consenso" } | Select-Object -First 1
    }
    if (-not $banco) { Falhar "O banco 'consenso' não apareceu na lista da sua conta." }
    $modelo = (Get-Content (Join-Path $Servico "wrangler.toml") -Raw) -replace 'database_id = "[^"]*"', "database_id = `"$($banco.uuid)`""
    Set-Content -Path $Local -Value $modelo -Encoding UTF8
    Write-Host "Banco 'consenso' pronto (id gravado em wrangler.local.toml)."

    Passo "4. Tabelas"
    Rodar "criar as tabelas" { W d1 execute consenso --remote --file=schema.sql -c wrangler.local.toml } | Out-Null
    Write-Host "Tabelas prontas."

    Passo "5. Publicando o serviço em $Dominio"
    Rodar "a publicação" { W deploy -c wrangler.local.toml } -Mostrar | Out-Null

    Passo "6. Token de exportação"
    $segredos = Rodar "listar os segredos" { W secret list -c wrangler.local.toml }
    $PastaToken = Join-Path $env:USERPROFILE "SIGTAP-chaves-consenso"
    $ArqToken = Join-Path $PastaToken "token-exportar.dpapi"
    $tem = ($segredos -match "TOKEN_EXPORTAR") -and (Test-Path $ArqToken)
    if ($tem) { Write-Host "Token já existe (guardado cifrado em $ArqToken). Nada a fazer." }
    else {
      $b = New-Object byte[] 32
      [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b)
      $token = ($b | ForEach-Object { $_.ToString("x2") }) -join ""
      $antes = $ErrorActionPreference; $ErrorActionPreference = "Continue"
      try { $token | & npx.cmd --yes wrangler@4 secret put TOKEN_EXPORTAR -c wrangler.local.toml 2>&1 | Out-Null } finally { $ErrorActionPreference = $antes }
      if ($LASTEXITCODE -ne 0) { Falhar "Não consegui guardar o token no serviço." }
      New-Item -ItemType Directory -Force -Path $PastaToken | Out-Null
      ConvertTo-SecureString $token -AsPlainText -Force | ConvertFrom-SecureString | Set-Content -Path $ArqToken -Encoding ASCII
      $token = $null
      Write-Host "Token criado e guardado (não é mostrado; só a sua conta do Windows lê). Para exportar os votos: scripts\windows\baixar_votos.ps1."
    }
  } finally { Pop-Location }
}

Passo "7. Chaves de assinatura do consenso"
$PastaChaves = if ($Prova) { Join-Path ([IO.Path]::GetTempPath()) "SIGTAP-prova-chaves-$PID" } else { Join-Path $env:USERPROFILE "SIGTAP-chaves-consenso" }
if (Test-Path (Join-Path $PastaChaves "atual.privada")) { Write-Host "As chaves já existem em $PastaChaves. Nada a fazer." }
else {
  if ($Prova -and -not $env:SA_SENHA_CHAVE) { $env:SA_SENHA_CHAVE = "senha-de-prova-descartavel" }
  Write-Host "Escolha uma senha (mínimo 12 caracteres), guarde no gerenciador de senhas e faça cópia da pasta $PastaChaves fora deste computador."
  $saida = Rodar "gerar as chaves" { & $Cli consenso-gerar-chaves --saida $PastaChaves }
  $publicas = ($saida -split "`r?`n") | Where-Object { $_ -match '^[0-9a-f]{64}\s+#\s+(atual|reserva)' }
  if ($publicas.Count -ne 2) { Falhar "Não consegui ler as chaves públicas da saída do comando." }
  if (-not $Prova) {
    $atual = if (Test-Path $ArqPublicas) { Get-Content $ArqPublicas -Raw } else { "" }
    if ($atual -match '(?m)^[0-9a-f]{64}') { Write-Host "$ArqPublicas já tem chaves; não mexi." }
    else { Add-Content -Path $ArqPublicas -Value ($publicas -join "`n") -Encoding UTF8; Write-Host "Chaves públicas gravadas em $ArqPublicas (só as públicas; a Claude as leva ao catálogo)." }
  } else { Write-Host "(prova) chaves públicas lidas: $($publicas.Count); $ArqPublicas não foi alterado." }
}

Passo "Pronto"
if ($Prova) {
  if (Test-Path $PastaChaves) { Remove-Item -Recurse -Force -LiteralPath $PastaChaves }
  Write-Host "Prova sem conta concluída."
}
else {
  Write-Host "Avise a Claude que terminou: ela coloca os endereços no programa e publica as chaves públicas."
  Write-Host "O certificado do endereço pode levar de minutos a algumas horas; se $Dominio ainda não abrir, é só esperar."
}
