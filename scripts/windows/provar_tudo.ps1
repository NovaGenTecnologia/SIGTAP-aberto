<#
  SIGTAP Aberto: roteiro único de prova no Windows, com dados reais.

  Roda em ordem as provas que hoje estão espalhadas e fecha com um relatório
  (saida\prova_tudo\relatorio_AAAAMMDD_HHMM.md) que diz, por etapa: passou, falhou ou não rodou, o tempo e o porquê.
  O relatório só tem códigos de saída, contagens e tempos. Nunca grava valor de paciente.
  Cada etapa corresponde a itens do painel de tarefas (campo "Fecha" abaixo).

  Uso:
    provar_tudo.bat                       todas as etapas, UFs MS e SP
    provar_tudo.bat -Ufs MS               só uma UF
    provar_tudo.bat -Pular rede,janela    pula grupos: rede (FTP/HTTP real), janela (Playwright), tudo-lento
    provar_tudo.bat -Somente compilar,testes
    provar_tudo.bat -SemPausa             para uso por Remote Control

  Entradas esperadas (nada é baixado sem a etapa "rede"):
    ..\historico_zips             ZIPs do SIGTAP (225 competências), ao lado do repositório
    saida\prova_fase1\sigtap.db   banco completo da Fase 1 (a etapa "carga" o gera se faltar)

  Nunca apaga nada fora de saida\prova_tudo.
#>
[CmdletBinding()]
param(
  [string[]]$Ufs = @("MS", "SP"),
  [string[]]$Pular = @(),
  [string[]]$Somente = @(),
  [switch]$SemPausa,
  [switch]$ReconstruirProducao # liga manter-brutos e testa producao-reconstruir (guarda os .dbc: ~0,5 GB em MS, ~7,6 GB em SP)
)
$ErrorActionPreference = "Continue"
# Via .bat, "-Pular a,b" chega como um texto só: separa por vírgula.
$Ufs = @($Ufs | ForEach-Object { $_ -split "," } | Where-Object { $_ })
$Pular = @($Pular | ForEach-Object { $_ -split "," } | Where-Object { $_ })
$Somente = @($Somente | ForEach-Object { $_ -split "," } | Where-Object { $_ })
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch { }

$Raiz = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$Prova = Join-Path $Raiz "saida\prova_tudo"
$Zips = Join-Path (Split-Path $Raiz -Parent) "historico_zips"
$Carimbo = Get-Date -Format "yyyyMMdd_HHmm"
$Relatorio = Join-Path $Prova "relatorio_$Carimbo.md"
$Log = Join-Path $Prova "log_$Carimbo.txt"
New-Item -ItemType Directory -Force -Path $Prova | Out-Null
Set-Location $Raiz
$Cli = Join-Path $Raiz "target\release\sigtap-aberto-cli.exe"
$Resultados = New-Object System.Collections.Generic.List[object]

function Gravar([string]$t) { Add-Content -Path $Log -Value $t -Encoding UTF8 }
# Roda um comando, grava a saída só no log local e devolve o código de saída.
function Rodar([string]$linha) {
  Gravar "--- $linha"
  & cmd.exe /d /c "$linha 2>&1" | ForEach-Object { Gravar "$_" }
  Gravar "--- código: $LASTEXITCODE"
  return $LASTEXITCODE
}
function Medir([scriptblock]$bloco) {
  $sw = [Diagnostics.Stopwatch]::StartNew(); $r = & $bloco; $sw.Stop()
  return @{ Valor = $r; Seg = [math]::Round($sw.Elapsed.TotalSeconds, 1) }
}
# grupos: etapas com o grupo em -Pular não rodam; com -Somente, só as listadas rodam.
function Etapa([string]$id, [string]$titulo, [string]$fecha, [string[]]$grupos, [scriptblock]$corpo) {
  $motivo = $null
  if ($Somente.Count -gt 0 -and ($Somente -notcontains $id)) { $motivo = "fora de -Somente" }
  elseif ($grupos | Where-Object { $Pular -contains $_ }) { $motivo = "grupo pulado por -Pular" }
  if ($motivo) {
    $Resultados.Add([pscustomobject]@{ Id = $id; Titulo = $titulo; Fecha = $fecha; Estado = "não rodou"; Seg = 0; Nota = $motivo }); return
  }
  Write-Host "[$id] $titulo" -ForegroundColor Cyan
  Gravar "=== [$id] $titulo $(Get-Date -Format s)"
  $sw = [Diagnostics.Stopwatch]::StartNew()
  try { $r = & $corpo } catch { $r = @{ Ok = $false; Nota = "exceção: $($_.Exception.Message)" } }
  $sw.Stop()
  if ($null -eq $r) { $r = @{ Ok = $false; Nota = "etapa não devolveu resultado" } }
  $estado = if ($r.Pulou) { "não rodou" } elseif ($r.Ok) { "passou" } else { "FALHOU" }
  Write-Host "      $estado ($([math]::Round($sw.Elapsed.TotalSeconds,1)) s) $($r.Nota)" -ForegroundColor $(if ($estado -eq "FALHOU") { "Red" } elseif ($estado -eq "passou") { "Green" } else { "Yellow" })
  $Resultados.Add([pscustomobject]@{ Id = $id; Titulo = $titulo; Fecha = $fecha; Estado = $estado; Seg = [math]::Round($sw.Elapsed.TotalSeconds, 1); Nota = $r.Nota })
}
function Saida([bool]$ok, [string]$nota) { return @{ Ok = $ok; Nota = $nota } }
function PrecisaCompilado { if (-not (Test-Path $Cli)) { return Saida $false "sem target\release\sigtap-aberto-cli.exe: rode a etapa compilar" } return $null }

Gravar "=== provar_tudo.ps1 $Carimbo ; commit $(git log --oneline -1 2>&1)"

Etapa "compilar" "Compilar interface nova e executáveis" "R: compilar no Windows" @("tudo-lento") {
  $c = Rodar "powershell -NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\compilar.ps1`" -SemTestes -SemPausa -UiNova"
  Saida ($c -eq 0) "código $c"
}

Etapa "testes" "Testes do workspace com dado real (225 competências, zip 9, rusqlite 0.43)" "R: testes com dado real; F1: reconstrução 8.442 de 8.442" @("tudo-lento") {
  if (-not (Test-Path $Zips)) { return @{ Ok = $false; Pulou = $true; Nota = "falta a pasta $Zips" } }
  $env:SA_ZIPS_HISTORICO = $Zips
  $banco = Join-Path $Raiz "saida\prova_fase1\sigtap.db"
  if (Test-Path $banco) { $env:SA_SIGTAP_BANCO_CONSULTA = $banco }
  $m = Medir { Rodar "cargo test --workspace --release --locked -- --nocapture" }
  # Os testes reais passam vazios sem as variáveis: confirmar que rodaram de fato.
  $viu = Select-String -Path $Log -Pattern "reconstru" -Quiet
  Saida (($m.Valor -eq 0) -and $viu) "código $($m.Valor); saída cita reconstrução: $viu; $($m.Seg) s"
}

Etapa "carga" "Carga isolada das 225 competências e tempo (F1)" "F1: medir tempo de carga isolado" @("tudo-lento") {
  $x = PrecisaCompilado; if ($x) { return $x }
  if (-not (Test-Path $Zips)) { return @{ Ok = $false; Pulou = $true; Nota = "falta a pasta $Zips" } }
  $db = Join-Path $Prova "carga.db"
  if (Test-Path $db) { Remove-Item $db -Force }
  $m = Medir { Rodar "`"$Cli`" carregar `"$Zips`" --banco `"$db`"" }
  Saida ($m.Valor -eq 0) "carga isolada em $($m.Seg) s (sem outras tarefas pesadas em paralelo, anote no painel)"
}

Etapa "cli-remover" "CLI remover e reconstruir uma competência (F1)" "F1: remover/reconstruir no Windows" @("tudo-lento") {
  $x = PrecisaCompilado; if ($x) { return $x }
  $db = Join-Path $Prova "carga.db"
  if (-not (Test-Path $db)) { return @{ Ok = $false; Pulou = $true; Nota = "depende da etapa carga" } }
  # Trabalha numa cópia: remover tira a 202609 do banco, e a etapa desempenho precisa do carga.db completo.
  $copia = Join-Path $Prova "remover.db"
  Copy-Item $db $copia -Force
  $db = $copia
  $saida = Join-Path $Prova "reconstruida"
  $c1 = Rodar "`"$Cli`" reconstruir --competencia 202609 --saida `"$saida`" --banco `"$db`""
  $c2 = Rodar "`"$Cli`" remover --competencia 202609 --banco `"$db`""
  $c3 = Rodar "`"$Cli`" competencias --banco `"$db`""
  Saida (($c1 -eq 0) -and ($c2 -eq 0) -and ($c3 -eq 0)) "reconstruir=$c1 remover=$c2 competencias=$c3"
}

Etapa "licencas" "cargo deny check licenses no computador do cliente" "F2: cargo deny no cliente" @() {
  $c = Rodar "cargo deny check licenses"
  Saida ($c -eq 0) "código $c (exige cargo-deny instalado)"
}

Etapa "portatil" "Prova de portabilidade e E12" "F2: testar_portatil.bat estendido" @("janela") {
  $exe = Join-Path $Raiz "saida\SIGTAP-Aberto\sigtap-aberto.exe"
  if (-not (Test-Path $exe)) { return @{ Ok = $false; Pulou = $true; Nota = "rode a etapa compilar" } }
  $c = Rodar "`"$PSScriptRoot\testar_portatil.bat`" < nul"
  $falha = Select-String -Path (Join-Path $PSScriptRoot "testar_portatil.log") -Pattern "FALHA" -CaseSensitive -Quiet -ErrorAction SilentlyContinue
  Saida (($c -eq 0) -and (-not $falha)) "código $c; linha FALHA no log: $falha"
}

Etapa "fase3" "provar_fase3.bat com FTP real do CNES" "F3: prova completa no Windows" @("rede", "tudo-lento") {
  $c = Rodar "`"$PSScriptRoot\provar_fase3.bat`" $($Ufs[0]) < nul"
  $falha = Select-String -Path (Join-Path $PSScriptRoot "provar_fase3.log") -Pattern "FALHA|CODIGO_[A-Z]*=[1-9]" -CaseSensitive -Quiet -ErrorAction SilentlyContinue
  Saida (($c -eq 0) -and (-not $falha)) "código $c; linha de falha no log: $falha. Itens manuais do .bat continuam com o cliente."
}

foreach ($uf in $Ufs) {
  Etapa "producao-$uf" "Produção real de ${uf}: plano, download com cortesia, painel e tempos" "F4: download real, UF grande; F4.5: painel SP < 2 s" @("rede", "tudo-lento") {
    $x = PrecisaCompilado; if ($x) { return $x }
    $db = Join-Path $Prova "carga.db"
    if (-not (Test-Path $db)) { $db = Join-Path $Raiz "saida\prova_fase1\sigtap.db" }
    if (-not (Test-Path $db)) { return @{ Ok = $false; Pulou = $true; Nota = "sem banco do SIGTAP" } }
    $c1 = Rodar "`"$Cli`" producao-plano $uf --meses 12 --banco `"$db`""
    if ($ReconstruirProducao) { Rodar "`"$Cli`" manter-brutos sim --banco `"$db`"" | Out-Null }
    $m = Medir { Rodar "`"$Cli`" producao-baixar $uf --meses 12 --confirmar --banco `"$db`"" }
    $c3 = Rodar "`"$Cli`" producao-situacao --banco `"$db`""
    # producao-reconstruir exige "guardar os arquivos baixados" (manter-brutos, padrão: nao, por privacidade e espaço).
    $c4 = 0
    if ($ReconstruirProducao) { $c4 = Rodar "`"$Cli`" producao-reconstruir $uf --banco `"$db`"" }
    Saida (($c1 -eq 0) -and ($m.Valor -eq 0) -and ($c3 -eq 0) -and ($c4 -eq 0)) "plano=$c1 baixar=$($m.Valor) ($($m.Seg) s) situacao=$c3 reconstruir=$c4. Anote o pico de memória em $uf."
  }
}

Etapa "desempenho" "Medir 'o que mudou' (par fixo 202608 para 202609, meta 300 ms)" "F2: o que mudou; F4.5: painel SP" @("tudo-lento") {
  $x = PrecisaCompilado; if ($x) { return $x }
  # O custo é proporcional ao volume de mudança: o par é fixo e o banco precisa ser o completo (com 202609). Sem isso a medida não é comparável.
  $db = Join-Path $Prova "carga.db"
  if (-not (Test-Path $db)) { $db = Join-Path $Raiz "saida\prova_fase1\sigtap.db" }
  if (-not (Test-Path $db)) { return @{ Ok = $false; Pulou = $true; Nota = "sem banco completo do SIGTAP (225 competências, com 202609)" } }
  $tempos = @()
  $arq = Join-Path $Prova "mudou_saida.tmp"
  # Saída para arquivo temporário (só para medir o tamanho; apagado depois): gravar ~113 mil linhas no log inflaria a medida.
  1..5 | ForEach-Object {
    $sw = [Diagnostics.Stopwatch]::StartNew()
    & cmd.exe /d /c "`"$Cli`" mudou --de 202608 --competencia 202609 --banco `"$db`" > `"$arq`" 2>&1"
    $sw.Stop(); $tempos += [math]::Round($sw.Elapsed.TotalMilliseconds)
  }
  $bytes = if (Test-Path $arq) { (Get-Item $arq).Length } else { 0 }
  Remove-Item $arq -Force -ErrorAction SilentlyContinue
  $med = ($tempos | Sort-Object)[2]
  Saida (($med -le 300) -and ($bytes -gt 0)) "mediana de 5 de 'mudou --de 202608 --competencia 202609': $med ms (todas: $($tempos -join ', ')); saída $bytes bytes; meta 300 ms. A 1ª execução pode ser fria. O painel de SP é medido pela etapa janela."
}

Etapa "janela" "Interface nova: build, testes e Playwright sobre dados reais (parte da Q19)" "F4.5: Q19" @("janela", "tudo-lento") {
  Push-Location (Join-Path $Raiz "crates\app\web")
  try {
    $c0 = Rodar "npm ci"
    # A rota /#/galeria só existe com VITE_GALERIA=1 (Telas.tsx); sem a flag os 4 testes da galeria caem no Painel.
    $env:VITE_GALERIA = "1"
    $c1 = Rodar "npm run build"
    $c2 = Rodar "npm test"
    # O e2e fala com a ponte de desenvolvimento (scripts\dev\ponte_ui.py) sobre dados reais locais; sem as variáveis, não roda.
    if (-not $env:SA_PONTE_CLI) { $env:SA_PONTE_CLI = $Cli }
    $dev = Join-Path (Split-Path $Raiz -Parent) "dados_dev"
    if (-not $env:SA_PONTE_DADOS -and (Test-Path $dev)) { $env:SA_PONTE_DADOS = $dev }
    if (-not $env:SA_PONTE_BANCO -and (Test-Path (Join-Path $dev "sigtap.db"))) { $env:SA_PONTE_BANCO = Join-Path $dev "sigtap.db" }
    if (-not ($env:SA_PONTE_BANCO -and $env:SA_PONTE_DADOS)) {
      return Saida $false "build=$c1 testes=$c2; e2e não rodou: defina SA_PONTE_BANCO e SA_PONTE_DADOS (ver playwright.config.ts). A pasta de dados precisa ter o CNES de MS importado (cnes-importar MS) e uma unidade escolhida (unidade-definir MS <CNES>), senão ~39 testes falham por ambiente"
    }
    $c3 = Rodar "npx playwright test --trace off"
    Saida (($c0 -eq 0) -and ($c1 -eq 0) -and ($c2 -eq 0) -and ($c3 -eq 0)) "npm ci=$c0 build=$c1 testes=$c2 e2e=$c3. Prova na ponte de desenvolvimento com dados reais; a prova na janela Tauri com produção de MS e SP (Q19) segue pendente."
  } finally { Pop-Location }
}

# Itens que não têm como ser automáticos aqui: ficam explícitos no relatório, não somem.
$Manuais = @(
  "Diálogos nativos 'Procurar pasta' e 'Salvar como' e abrir a planilha no Excel/LibreOffice (por computer use, não por este script)",
  "Primeira execução em pasta vazia na janela real e atualizador de ponta a ponta",
  "Passos manuais de provar_fase3.bat (conferir habilitações com o site do CNES)"
)

$linhas = New-Object System.Collections.Generic.List[string]
$linhas.Add("# Relatório de prova do SIGTAP Aberto ($Carimbo)")
$linhas.Add("")
$linhas.Add("Commit: $(git log --oneline -1 2>&1). UFs: $($Ufs -join ', '). Sem valor de paciente neste arquivo.")
$linhas.Add("")
$linhas.Add("| Etapa | O que prova | Fecha no painel | Estado | Tempo (s) | Nota |")
$linhas.Add("|---|---|---|---|---|---|")
foreach ($r in $Resultados) { $linhas.Add("| $($r.Id) | $($r.Titulo) | $($r.Fecha) | $($r.Estado) | $($r.Seg) | $($r.Nota) |") }
$linhas.Add("")
$linhas.Add("## Não automatizados (seguem pendentes)")
foreach ($m in $Manuais) { $linhas.Add("- $m") }
Set-Content -Path $Relatorio -Value $linhas -Encoding UTF8
Write-Host ""
Write-Host "Relatório: $Relatorio" -ForegroundColor Green
$falhou = @($Resultados | Where-Object { $_.Estado -eq "FALHOU" }).Count
if (-not $SemPausa) { Read-Host "Aperte Enter para fechar" | Out-Null }
exit $(if ($falhou -gt 0) { 1 } else { 0 })
