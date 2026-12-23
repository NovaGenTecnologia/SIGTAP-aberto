# Agenda o comando "rotina" (alertas por rotina) no Agendador de Tarefas do Windows, só para o seu usuário.
# Não precisa de administrador. Nada é enviado para fora da máquina: o resultado fica em dados\rotina\ALERTAS.txt.
# Uso:  .\agendar_rotina.ps1 -Cli C:\SIGTAP\sigtap-aberto-cli.exe -Dados C:\SIGTAP\dados `
#         -Remessas "bpa:C:\remessas\bpa","apac:C:\remessas\apac" [-Dia MON] [-Hora 08:00]
# Para remover:  Unregister-ScheduledTask -TaskName "SIGTAP Aberto - alertas" -Confirm:$false
# NÃO provado no Windows ainda (P95): rode uma vez à mão e confira dados\rotina\ALERTAS.txt antes de confiar.
param(
  [Parameter(Mandatory)][string]$Cli,
  [Parameter(Mandatory)][string]$Dados,
  [string[]]$Remessas = @(),
  [string]$Dia = "MON",
  [string]$Hora = "08:00"
)
if (-not (Test-Path -LiteralPath $Cli)) { throw "Não achei $Cli. Informe o caminho do sigtap-aberto-cli.exe em -Cli." }
# Caminhos absolutos e entre aspas: funciona com espaço no caminho (C:\Users\Maria Silva\...).
$Cli = (Resolve-Path -LiteralPath $Cli).Path
$partes = @("rotina", "--dados", "`"$Dados`"")
foreach ($r in $Remessas) { $partes += @("--remessas", "`"$r`"") }
$argumento = $partes -join " "
# Sem schtasks /TR (limite de 261 caracteres): o cmdlet aceita argumento longo.
$dias = @{ MON = "Monday"; TUE = "Tuesday"; WED = "Wednesday"; THU = "Thursday"; FRI = "Friday"; SAT = "Saturday"; SUN = "Sunday" }
if (-not $dias.ContainsKey($Dia.ToUpper())) { throw "Dia inválido: $Dia. Use MON, TUE, WED, THU, FRI, SAT ou SUN." }
$acao = New-ScheduledTaskAction -Execute $Cli -Argument $argumento
$gatilho = New-ScheduledTaskTrigger -Weekly -DaysOfWeek $dias[$Dia.ToUpper()] -At $Hora
$usuario = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name
$principal = New-ScheduledTaskPrincipal -UserId $usuario -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName "SIGTAP Aberto - alertas" -Action $acao -Trigger $gatilho -Principal $principal -Force | Out-Null
Write-Host "Agendado: toda semana ($Dia, $Hora). Resultado em $Dados\rotina\ALERTAS.txt (código de saída 2 = há aviso novo)."
