# Conferir BPA, APAC, RAAS ou CIHA antes de enviar

O programa confere o arquivo **sem enviar nada a ninguém**.

## Passo a passo

1. Gere o arquivo no seu sistema de gestão.
2. Abra **Conferir arquivo** e escolha a aba **Conferir BPA e APAC** (reconhece também RAAS e CIHA) e escolha o arquivo, ou vários com **Conferir vários arquivos…**.
3. Se o programa reconhecer o tipo errado, use **Tipo do arquivo** (BPA, APAC, RAAS, CIHA) ou **Reconhecer pelo arquivo**.
4. Leia o relatório: [como ler](04-ler-o-relatorio.md).

## Para a conferência completa, baixe antes

- O **SIGTAP da competência do arquivo** (em **Dados**). Sem ele, o cruzamento com o SIGTAP não é feito.
- O **CNES da UF** do estabelecimento. Sem ele, o cruzamento com o CNES não é feito.

Sem esses dados, só a estrutura do arquivo é conferida.

## Outras abas da mesma tela

- **Conferir XML TISS**: confere o XML contra o esquema oficial e o hash. O esquema (XSD) é instalado pelo programa; se não conseguir baixar, escolha o ZIP ou a pasta.
- **Revisar TUSS × SIGTAP**: revisão humana dos pares de correspondência TUSS e SIGTAP (apoio, não tabela oficial).
- **Ver arquivo DBF/DBC**: abre os arquivos do DATASUS (produção, CNES) para consulta: campos, tipos, registros, integridade do DBC e conferência de procedimento, CNES e município contra o que você baixou.

## O que a conferência não é

- AIH não é conferida (o leiaute real do arquivo do hospital ainda não é conhecido).
- A CIHA é conferida só pela estrutura; o cruzamento com SIGTAP e CNES não existe para ela.
- Nenhuma regra está **confirmada** ainda: veja em [ler o relatório](04-ler-o-relatorio.md).
