# Comparar remessas e conferir por rotina (linha de comando)

Estas funções ficam só na linha de comando (`sigtap-aberto-cli`, ao lado do programa). Nada é enviado para fora do computador, e os relatórios não trazem dado de paciente.

## Depois de corrigir uma remessa rejeitada

```
sigtap-aberto-cli comparar-remessas bpa ANTES.txt DEPOIS.txt
```

Mostra o que **foi resolvido**, o que é **novo** e o que **continua**, por código de regra e contagem, mais a diferença de valor na tabela SIGTAP (BPA e APAC). Sai com código 1 se apareceu erro novo. Se as competências dos cabeçalhos forem diferentes, o programa avisa que a conta usa tabelas distintas.

## Conferir sozinho, toda semana

```
sigtap-aberto-cli rotina --remessas bpa:D:\remessas\bpa --remessas apac:D:\remessas\apac
```

Confere os arquivos das pastas e lê os alertas do painel da unidade; **só avisa o que é novo** desde a rodada anterior. Grava `dados\rotina\ultima.json` e `ALERTAS.txt`. Sai com 2 se há aviso novo, 0 se não, 1 se falhou.

Para agendar no Windows, sem administrador, use `scripts\windows\agendar_rotina.ps1` (o caminho pode ter espaços).

## Saída para outros programas

`--formato json` está disponível na conferência, na comparação, na rotina e no TISS, com esquema versionado: veja [`docs/cli-json.md`](../cli-json.md).

## O que já foi provado

Rotina, comparação e agendador rodaram no Windows com arquivos **sintéticos**. Não foram testados com pasta de remessas reais, nem o disparo pelo horário.
