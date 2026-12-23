# Painel da unidade: produção, rejeições e cadastro

1. Em **Painel**, use **Escolher unidade** e informe o CNES. Isso exige o CNES baixado ([preparar os dados](05-preparar-os-dados.md)).
2. A produção (SIA e SIH) precisa estar baixada: se faltar, o painel oferece **Baixar produção** e lista o que falta carregar.
3. A **primeira abertura de uma unidade grande demora** (dezenas de segundos em SP, medido no Windows em 23/12); as seguintes, no mesmo uso do programa, saem do cache.

## O que o painel mostra

- **Produção**: aprovado e apresentado por competência, a visão geral, as **Rejeições** e os **Procedimentos**, e o que está **fora do padrão** (quantidade ou permanência atípica).
- **Aptidão**: procedimentos que a unidade produz sem o que o SIGTAP exige (habilitação, serviço, CBO). A regra é **não confirmada**: é apoio, não veredito; o CNES público não vê serviço terceirizado.
- **Cadastro**: o que o CNES diz da unidade.

Cada alerta tem um botão **Ver em…** que leva à aba onde está o detalhe.

## Alertas sozinhos

Os alertas do painel também saem pela rotina de linha de comando ([página 10](10-comparar-e-rotina.md)), avisando só o que é novo.

## Privacidade

Contagem abaixo de 5 em CBO, CID e outras dimensões de paciente fica escondida na tela e na exportação.

## O que não foi provado

Limiares dos alertas (10 vezes a média) foram medidos em MS e SP com script, não conferidos com retorno oficial. Nomes e rótulos de abas conferidos no fonte em 23/12/2026; o texto não foi revisado por faturista.
