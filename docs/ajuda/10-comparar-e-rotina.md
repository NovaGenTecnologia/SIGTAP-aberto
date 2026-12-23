# Comparar remessas e conferir por rotina (linha de comando)

Estas funções ficam só na linha de comando (`sigtap-aberto-cli`, ao lado do programa). Nada é enviado para fora do computador, e os relatórios não trazem dado de paciente.

## Depois de corrigir uma remessa rejeitada

```
sigtap-aberto-cli comparar-remessas bpa ANTES.txt DEPOIS.txt
```

Mostra o que **foi resolvido**, o que é **novo** e o que **continua**, por código de regra e contagem, mais a diferença de valor na tabela SIGTAP (BPA e APAC). Sai com código 1 se apareceu erro novo. Se as competências dos cabeçalhos forem diferentes, o programa avisa que a conta usa tabelas distintas.

## Conferir várias remessas de uma vez

```
sigtap-aberto-cli conferir-lote bpa D:\remessas\bpa
sigtap-aberto-cli conferir-lote apac ARQ1.txt ARQ2.txt --formato json --saida lote.json
```

Aceita arquivos e pastas (os arquivos da pasta, sem subpastas). Mostra o resumo **por arquivo** e **por regra** (somando os arquivos, com quantos arquivos têm cada regra), com o que fazer em cada uma. O programa abre o SIGTAP e o CNES uma vez só para o lote. Sai com código 1 se algum arquivo tem erro ou não pôde ser lido. Só traz nome do arquivo, regra e contagens, nunca dado de paciente.

## Ver o que a mudança de tabela faz na remessa

```
sigtap-aberto-cli impacto-remessa bpa REMESSA.txt
sigtap-aberto-cli impacto-remessa apac REMESSA.txt --competencia 202611
```

Compara a tabela SIGTAP da competência do cabeçalho com a mais nova carregada (ou a de `--competencia`) e lista, **só dos procedimentos que o arquivo cita**, o que mudou de valor (SA, SH, SP e a diferença no total) e o que mudou de regra (linhas que entraram, saíram ou mudaram de campo em CBO, CID, habilitação, compatibilidade e outras relações). Procedimento que **deixou de vigorar** na competência nova aparece destacado. É só informação: não é regra de conferência e não diz que o arquivo será rejeitado. As duas competências precisam estar carregadas; só BPA e APAC.

## Conferir sozinho, toda semana

```
sigtap-aberto-cli rotina --remessas bpa:D:\remessas\bpa --remessas apac:D:\remessas\apac
```

Confere os arquivos das pastas e lê os alertas do painel da unidade; **só avisa o que é novo** desde a rodada anterior. Grava `dados\rotina\ultima.json` e `ALERTAS.txt`. Sai com 2 se há aviso novo, 0 se não, 1 se falhou.

Para agendar no Windows, sem administrador, use `scripts\windows\agendar_rotina.ps1` (o caminho pode ter espaços).

## Saída para outros programas

`--formato json` está disponível na conferência, na comparação, na rotina e no TISS, com esquema versionado: veja [`docs/cli-json.md`](../cli-json.md).

## O que já foi provado

`conferir-lote` rodou no Linux com arquivos sintéticos; `impacto-remessa` só com banco sintético (Linux). Rotina, comparação e agendador rodaram no Windows com arquivos **sintéticos**. Não foram testados com pasta de remessas reais, nem o disparo pelo horário.
