# Agenda o comando "rotina" (alertas por rotina) no Agendador de Tarefas do Windows, só para o seu usuário.
# Não precisa de administrador. Nada é enviado para fora da máquina: o resultado fica em dados\rotina\ALERTAS.txt.
# Uso:  .\agendar_rotina.ps1 -Cli C:\SIGTAP\sigtap-aberto-cli.exe -Dados C:\SIGTAP\dados `
#         -Remessas "bpa:C:\remessas\bpa","apac:C:\remessas\apac" [-Dia MON] [-Hora 08:00]
# Para remover:  schtasks /Delete /TN "SIGTAP Aberto - alertas" /F
# NÃO provado no Windows ainda (P95): rode uma vez à mão e confira dados\rotina\ALERTAS.txt antes de confiar.
param(
  [Parameter(Mandatory)][string]$Cli,
  [Parameter(Mandatory)][string]$Dados,
  [string[]]$Remessas = @(),
  [string]$Dia = "MON",
  [string]$Hora = "08:00"
)
if (-not (Test-Path $Cli)) { throw "Não achei $Cli. Informe o caminho do sigtap-aberto-cli.exe em -Cli." }
$args = @("rotina", "--dados", "`"$Dados`"")
foreach ($r in $Remessas) { $args += @("--remessas", "`"$r`"") }
$comando = "`"$Cli`" " + ($args -join " ")
schtasks /Create /TN "SIGTAP Aberto - alertas" /TR $comando /SC WEEKLY /D $Dia /ST $Hora /F
if ($LASTEXITCODE -ne 0) { throw "O agendador recusou a tarefa. Veja a mensagem acima." }
Write-Host "Agendado: toda semana ($Dia, $Hora). Resultado em $Dados\rotina\ALERTAS.txt (código de saída 2 = há aviso novo)."
