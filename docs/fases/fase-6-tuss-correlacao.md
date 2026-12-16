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

## Formato da TUSS baixada e licença (16/12/2026)
- Pacote vigente: `Padrao_TISS_Representacao_de_Conceitos_em_Saude_202611.zip` (420.762.884 bytes, servido com HTTP Range em www.ans.gov.br/arquivos/extras/tiss/). O ZIP traz um .xlsx e um .pdf por terminologia; a TUSS 22 é `TUSS 22 - PROCEDIMENTOS E EVENTOS EM SAÚDE - VERSÃO 202611.xlsx` (891.091 bytes comprimidos, 1.149.399 descomprimidos), extraído sem baixar o resto.
- Planilha: abas `CAPA` e `Tab 22  VERSÃO 202611`; cabeçalho na linha 8 (`Código do Termo`, `Termo`, `Descrição Detalhada`, `Data de início de vigência`, `Data de fim de vigência`, `Data de fim de implantação`); dados da linha 9 em diante, datas como número serial do Excel. 5.998 códigos de 8 dígitos distintos, 5.993 sem data de fim (vigentes); a coluna de descrição detalhada vem vazia.
- Leitor: `sa_tuss::ler_tuss22_xlsx` (zip + roxmltree, limite por parte). CLI: `tuss-termos` (conta e grava `codigo;termo`), `tuss-candidatos` e `tuss-revisar` aceitam o .xlsx direto.
- Licença: o rodapé de todas as páginas do portal da ANS (gov.br/ans) declara Creative Commons Atribuição-SemDerivações 3.0 (CC BY-ND 3.0). Os arquivos de terminologia não trazem texto próprio de licença (CAPA vazia). Leitura prática: o programa baixa e lê a TUSS sem alterá-la, e o mapa guarda só códigos (fatos), com a ANS como fonte. Não redistribuir nem adaptar o texto da TUSS. Falta parecer jurídico formal; a pendência segue aberta no painel.
- Provado no Linux com o arquivo real (salvo pelo Gustavo em Downloads e copiado para a nuvem): `tuss-termos` leu 5.998 códigos, 5.993 vigentes, 2.861 vigentes sem par no mapa (os 2.459 sem par de 2017 mais as TUSS criadas desde então menos as que já têm par). `tuss-candidatos` gerou 7.847 linhas de sugestão em 8 s (build de depuração). Não provado: Windows nativo; qualidade das sugestões para os 2.861 (só o retroteste sobre o mapa de 2017).
