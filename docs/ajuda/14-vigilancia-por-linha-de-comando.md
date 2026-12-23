# Vigilância (SIM e SINASC) pela linha de comando

Ainda **não há tela**. Os comandos ficam em `sigtap-aberto-cli`, ao lado do programa. Eles só guardam e mostram **contagens**: células com menos de 5 registros são omitidas, e nada de pessoa é gravado.

```
sigtap-aberto-cli vigilancia-resumir ARQUIVO.dbc --sistema sim --saida RESUMO.tsv
sigtap-aberto-cli vigilancia-importar ARQUIVO.dbc --sistema sinasc
sigtap-aberto-cli vigilancia-totais
```

- **vigilancia-resumir**: conta óbitos (SIM) ou nascidos vivos (SINASC) por mês e município de residência. A fonte e a atribuição vão no cabeçalho.
- **vigilancia-importar**: grava o mesmo cubo em `vigilancia\vigilancia.db`, na pasta de dados. Importar o mesmo arquivo de novo substitui o cubo dele.
- **vigilancia-totais**: quantos registros há por competência.

## Cruzamentos exploratórios

```
sigtap-aberto-cli vigilancia-cruzar-partos SP --procedimentos P1,P2 --de 202401 --competencia 202401
sigtap-aberto-cli vigilancia-cruzar-cid --de 202401 --competencia 202401
```

São **apoio exploratório, não conclusivos**: nascidos vivos × partos faturados no SIH (você informa os procedimentos) e óbitos por categoria de CID × procedimentos do SIGTAP que citam a categoria. Não são regra de conferência.

## Licença e provas

SIM e SINASC são CC BY (lido no portal oficial); o SINAN só vale para alguns agravos. As contagens foram provadas apenas para o Acre e SP em 2024 (tempo e memória), sem comparar com o TabWin.
