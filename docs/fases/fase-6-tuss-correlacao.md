# Correlação TUSS × SIGTAP: método e medições (16/12/2026)

## Decisão do cliente
- A tabela TUSS é **baixada da internet** (ANS), nunca empacotada. No repositório fica só o **mapa de correlação** (pares de códigos TUSS ↔ SIGTAP, com origem, grau de equivalência e data). Nenhum termo ou texto da TUSS vai ao repositório.
- Os pares sem mapa na planilha da ANS são relacionados por **candidatos automáticos + revisão humana**. Só o que a pessoa aprova vira par do mapa.
- Pendência aberta: ler os termos de uso da ANS antes de publicar o mapa (um par de códigos é fato, mas a pendência continua registrada).

## Fonte e números (planilha ANS "Mapeamento TUSS x SIGTAP 2017 04", aba "Mapeamento ativos")
- 6.919 linhas; 5.783 códigos TUSS 22 distintos.
- 3.167 códigos TUSS com mapa (4.299 linhas, graus 1–4); 5 com mapa parcial.
- 2.459 códigos TUSS sem nenhum par (campo Status vazio); 152 marcados "Não existe na Sigtap".
- Atenção ao ler: o código SIGTAP vem como número em parte das células e perde o zero à esquerda; normalizar para 10 dígitos.
- Dos 3.167 TUSS mapeados, 3.105 apontam para procedimento ainda vigente no SIGTAP 202609 (medido no banco de teste, 5.023 vigentes).

## Prova do gerador de candidatos (retroteste sobre o próprio mapa da ANS)
Amostra de 400 TUSS mapeados, vigentes; candidatos por similaridade de texto (TF-IDF por palavra, sem acento) sobre os nomes do SIGTAP vigente:

| Variante | Acerta em 1º | Acerta nos 3 primeiros |
|---|---|---|
| Só texto | 52,8% | 62,8% |
| Texto + filtro por grupo (3 primeiros dígitos do TUSS → subgrupos SIGTAP aprendidos do mapa, fora da amostra) | 55,8% | 66,3% |

Conclusão: o candidato automático acelera, mas **nunca** decide; 1 em cada 3 casos não tem o par certo nos 3 primeiros. Por isso a revisão humana é obrigatória e cada par guarda `origem` (ANS 2017 / revisão manual / sugestão aceita), `grau` e `data`.

## Feito neste PR
- Crate `sa-tuss` (mapa, conferência, candidatos) e `catalogo/tuss_sigtap.csv`: 4.270 pares de 3.172 códigos TUSS, `origem=ans-2017`, graus da ANS (544 pares sem grau, como na fonte). Gerado só com os pares com status "Mapeado"; nenhum texto da TUSS no arquivo.
- CLI: `tuss-mapa` (confere e resume), `tuss-candidatos <termos.csv>` (sugere até N procedimentos do SIGTAP vigente para cada TUSS sem par) e `tuss-aceitar` (grava par revisado, origem `revisao-manual`, data do dia).
- Provado no Linux: 6 testes unitários e execução ponta a ponta com o banco de teste (202609) e termos sintéticos. NÃO provado: Windows; leitura do arquivo real da TUSS baixada (o formato do download ainda não foi estudado; `termos.csv` é `codigo;termo` UTF-8 que a tela/etapa de download vai gerar); tela de revisão.

## Desenho (o que falta)
1. Mapa versionado em `catalogo/tuss_sigtap.csv`: `co_tuss, co_sigtap, grau, origem, revisado_em`.
2. Baixa a TUSS vigente (ANS) no pacote local e gera o `termos.csv`; lista os TUSS vigentes sem par.
3. Tela/CLI de revisão: mostra até 5 candidatos (texto + grupo), a pessoa aceita, troca ou marca "sem equivalente". Saída vai para o mapa.
4. A conferência exibe o grau e a data da fonte; correlação é apoio, não verdade.
