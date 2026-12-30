<#
  Monta a pasta própria para publicar o serviço da base colaborativa: tudo de que o script precisa, sem parâmetros.

  Uso:  powershell -ExecutionPolicy Bypass -File scripts\windows\montar_pasta_publicar.ps1 -Cli CAMINHO\sigtap-aberto-cli.exe [-Destino C:\Projetos\SIGTAP-aberto\publicar_consenso]
  Copia o script, o CLI e os arquivos do serviço (sem node_modules, sem wrangler.local.toml, sem testes) e cria publicar.bat.
  Só escreve dentro do destino; não apaga nada fora dele.
#>
param(
  [Parameter(Mandatory = $true)][string]$Cli,
  [string]$Destino = "C:\Projetos\SIGTAP-aberto\publicar_consenso"
)
$ErrorActionPreference = "Stop"
$Repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
if (-not (Test-Path $Cli)) { Write-Host "PAROU: CLI não encontrado: $Cli" -ForegroundColor Red; exit 1 }
New-Item -ItemType Directory -Force -Path $Destino, (Join-Path $Destino "servico\src") | Out-Null
Copy-Item $Cli (Join-Path $Destino "sigtap-aberto-cli.exe") -Force
foreach ($f in "publicar_consenso.ps1", "baixar_votos.ps1") { Copy-Item (Join-Path $PSScriptRoot $f) (Join-Path $Destino $f) -Force }
$S = Join-Path $Repo "servico\consenso"
Copy-Item (Join-Path $S "schema.sql") (Join-Path $Destino "servico\schema.sql") -Force
Copy-Item (Join-Path $S "wrangler.toml") (Join-Path $Destino "servico\wrangler.toml") -Force
Copy-Item (Join-Path $S "src\*.js") (Join-Path $Destino "servico\src") -Force
$bat = "@echo off`r`ncd /d %~dp0`r`npowershell -NoProfile -ExecutionPolicy Bypass -File publicar_consenso.ps1`r`necho.`r`npause`r`n"
[IO.File]::WriteAllText((Join-Path $Destino "publicar.bat"), $bat, [Text.Encoding]::ASCII)
Write-Host "Pasta pronta em $Destino. Para publicar: dê dois cliques em publicar.bat."
