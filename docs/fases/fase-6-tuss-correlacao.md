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

## Tela de revisão e download da TUSS dentro do programa (16/12/2026)

- Aba **Conferir arquivo › Revisar TUSS × SIGTAP**: fila por situação (pendentes, com par, sem equivalente), busca por código ou termo, e para cada código os pares atuais (com origem, grau, data e botão de remover), sugestões automáticas (semelhança de texto + grupo, só ponto de partida), busca manual de outro procedimento, grau de equivalência (1 a 5 ou sem grau) e a marca **sem equivalente**.
- Lógica em `sa_tuss::revisao` (estado do código, listar, candidatos, aceitar, remover, marcar); comandos Tauri `tuss_*` em `crates/app/src/tuss.rs`.
- Arquivos em `dados\tuss\` ao lado do programa: `tuss22.xlsx` (baixada; nunca vai ao repositório), `origem.txt`, `mapa.csv` (mapa de trabalho; nasce da cópia embutida de `catalogo/tuss_sigtap.csv`) e `sem_equivalente.csv` (`co_tuss;origem;data`). Cada mudança grava os dois arquivos de forma atômica e só depois de conferir o formato. Reinstalar a planilha não perde a revisão. A tela salva os dois arquivos (Salvar como) para a pessoa enviar ao projeto.
- Regras: aceitar exige código TUSS vigente na planilha e, com o SIGTAP carregado, procedimento vigente; par repetido e grau fora de 1–5 são recusados; aceitar um par tira a marca "sem equivalente"; marcar "sem equivalente" exige remover os pares antes.
- Download (`sa_download::tuss`): o ZIP da terminologia tem centenas de MB, então o programa lê o ZIP **por faixas HTTP (Range)** — índice no fim do arquivo e só a planilha "TUSS 22 – Procedimentos e eventos em saúde" (~1 MB), com a cortesia de sempre. Aceita o link do ZIP ou a página da ANS (escolhe o ZIP mais novo com "tuss" no nome). Servidor sem Range ou portal bloqueado: erro com orientação e "Importar planilha…".
- **Provado (Linux, testes automatizados):** leitura por faixas contra servidor HTTP local com Range (e recusa de servidor sem Range), revisão de ponta a ponta com gravação em disco e reabertura, 8 testes de tela (baixar, bloqueio do portal, aceitar com grau, sem equivalente, remover par, sem SIGTAP, troca de fila).
- **Não provado:** o endereço padrão da página da TUSS na ANS e o nome real da planilha dentro do ZIP não puderam ser conferidos na nuvem (o portal da ANS não é alcançável de lá); a conferência do download real e da tela no Windows continua pendente. Dois pontos de risco: a página padrão pode ter mudado e o filtro do nome da planilha (contém "22" e "procedimentos") foi escrito a partir do nome visto em 202611.
- Pendente: revisar os 2.861 códigos sem par (trabalho humano), parecer sobre a licença da TUSS antes de qualquer cache além da pasta do usuário.

## Busca de pares por semelhança (23/12/2026)
- Pedido do cliente: o Claude busca os pares que faltam por semelhança de nome e de descrição, em vez de deixar a revisão toda para a pessoa.
- Fonte dos termos: aba "TUSS 22 201606" da planilha da ANS (2017), que o cliente já tem em `leiautes\tuss_sigtap_ans`; procedimentos e descrições do SIGTAP 202609. A TUSS atual (5.998 códigos) **não** estava na pasta do cliente nem alcançável da nuvem; os códigos criados depois de 2017 (cerca de 240) ficam para a tela "Revisar TUSS × SIGTAP" com a planilha baixada.
- Método v1: TF-IDF por palavra e bigrama do nome (peso 1) + descrição oficial (peso 0,35), radical de 6 letras, sem acento, restrito aos subgrupos que o mapa da ANS usa para o mesmo prefixo de código TUSS. Cada um dos 2.431 códigos sem par (fora os 152 que a própria ANS marcou como inexistentes no SIGTAP) recebeu 3 candidatos; **eu li nome e candidatos** dos 485 de pontuação ≥ 0,30 e, com método melhorado (sinônimos, radicais, palavras genéricas fora), dos 183 primeiros dos 1.612 restantes que têm âncora de palavra com o SIGTAP. **Ainda não analisados: 1.429 códigos** (não são "sem par"). Rendimento da segunda faixa: 12 em 183.
- Retroteste (1.000 TUSS já mapeados pela ANS, candidato por pontuação): 1º lugar 50,4%; 3 primeiros 67,1%. Precisão do 1º por faixa: ≥0,6 cerca de 90%; 0,3–0,4 cerca de 54%; abaixo de 0,2, menos de 30%. Por isso nenhum par entrou sem leitura.
- Teste cego do julgamento (40 códigos já mapeados, faixa ≥0,30; escolhi sem ver a resposta da ANS): aceitei 31, 29 batem com a ANS (93,5%); dos 9 em que recusei, 4 tinham o alvo da ANS entre os 3 candidatos (fui conservador). Amostra pequena: o número é indicativo, não prova.
- Resultado: **105 pares** (105 códigos TUSS) gravados em `catalogo/tuss_sigtap.csv` com `origem=similaridade-v1`, `grau` vazio (não se inventa grau) e `data=2026-12-23`. São **hipóteses não confirmadas**: a tela os mostra como "não confirmado" até a pessoa aceitar (vira `revisao-manual`) ou remover.
- O que não foi feito: leitura dos 1.429 restantes (trabalho e scripts guardados para continuar), teste cego maior que 40 códigos, nem dos 152 "não existe no SIGTAP" (decisão da ANS mantida); não há lista por código dos "sem par encontrado" porque a guarda aceita só o mapa de pares no repositório. Nada disto foi provado no Windows.

## Leitura do restante, partes 1 e 2 (23/12/2026)
- Conta fechada: 2.431 sem par = 485 lidos + 183 lidos + 1.763 não lidos. A diferença para os "1.429" anteriores eram 334 códigos sem palavra-âncora, que o filtro tinha deixado fora. Todos os 1.763 foram lidos, divididos por código: parte 1 (882, 10104011 a 40321100) e parte 2 (881, de 40321118 em diante).
- Resultado: parte 1 = 126 pares (124 códigos); parte 2 = 125 pares, dos quais 9 foram retirados na junção (8 de fisioterapia neurológica, porque a divisão do SIGTAP em "sem" e "com complicações sistêmicas" não corresponde a dependência do paciente; e o perfil biofísico fetal, que não é Doppler de fluxo). Total novo: **242 pares**; o mapa passa a ter **347 pares por semelhança** (`similaridade-v1`, grau vazio, não confirmados).
- Limite do método: cada código só foi julgado entre os 5 melhores candidatos do método (3 restritos ao subgrupo da ANS e até 3 sem restrição). Procedimento do SIGTAP fora desses 5 não foi visto; a ausência de par **não** prova que não exista equivalente.
- Teste cego ampliado (200 TUSS já mapeados pela ANS, sorteio fixo, 150 do geral e 50 da faixa de código da parte 2; escolhi sem ver a resposta): aceitei 130, 116 batem com a ANS (**89,2%**); cobertura 65% (130 de 200). Na faixa da parte 2: 28 de 35 (80%). O alvo da ANS estava entre os candidatos em 147 de 200 (73,5%). Os erros são quase sempre equivalentes próximos (variantes IgG/IgM, tipos de prova pré-transfusional). Os pares gravados são mais frouxos que o teste porque os códigos sem par são os de pior correspondência.
- Mais frouxos mantidos: fisioterapia respiratória, cardiovascular e uroginecológica; ultrassom obstétrico (todos para "ULTRASSONOGRAFIA OBSTETRICA"). Revisão humana continua obrigatória.
- Não provado no Windows. Dados de trabalho (termos TUSS da planilha da ANS) ficam fora do repositório, em `/mnt/project-files/tuss-similaridade/`.

## Códigos novos da TUSS 202611 (23/12/2026)
- Base: TUSS 22 versão 202611 (5.998 códigos, 5.993 vigentes) lida da cópia local do cliente (não vai ao repositório). Código "nunca lido" = vigente na 202611 e ausente da planilha da ANS de 2017 (aba TUSS 22 201606): **298 códigos**. Todos foram lidos, sem corte por pontuação; para cada um olhei os 5 melhores candidatos do SIGTAP 202609 (restritos ao subgrupo da ANS e, se fraco, sem restrição) por nome e descrição.
- Resultado: **47 pares** (47 códigos), `origem=similaridade-v1`, grau vazio, data 2026-12-23, não confirmados; **251 códigos sem equivalente** no SIGTAP (cirurgias e exames sem procedimento correspondente, medicamentos e terapias, revisões e laudos evolutivos). Ambíguo ou de técnica diferente ficou sem par (ex.: ecocardiograma 3D, ablações complexas, cerclagem, retirada de prótese de mama).
- Não houve teste cego neste lote (não há gabarito da ANS para códigos pós-2017). Mais frouxos: biópsia de pele, mamoplastia masculina e feminina pós-bariátrica para o mesmo procedimento, baterias de teste de contato (seis TUSS para "TESTES ALERGICOS DE CONTATO").
- Conferência de vigência: 39 códigos TUSS do mapa (43 pares; ans-2017 e similaridade) não existem mais na TUSS 202611 e 3 têm fim de vigência em 2027-02-28 (40801136, 40801179, 40803139). Nada foi apagado; fica para decisão. Nenhum par aponta para procedimento do SIGTAP fora da competência 202609 (todos novos conferidos).

## Correções da prova no Windows (23/12/2026, PR #163)
- Vigentes do SIGTAP: a consulta antiga usava `tb_procedimento.vig_fim IS NULL`, coluna que não existe; a vigência fica em `tb_procedimento__vig` (esquema criado em `crates/packs/src/sigtap/mod.rs`). Agora vigente = maior `vig_fim`. O erro deixou de ser engolido na tela de revisão. A prova no Windows (106 de 111 pares "sem nome vigente") é a evidência do defeito.
- Download padrão: o endereço da página dava 404. Sem endereço, o programa procura o ZIP `Padrao_TISS_Representacao_de_Conceitos_em_Saude_AAAAMM.zip` em www.ans.gov.br/arquivos/extras/tiss/, do mês atual para trás (18 meses), e usa o primeiro que existe; sem achar, orienta a baixar à mão. Conferido pelo cliente: 202611 funciona; os outros meses são HIPÓTESE.

## Busca nos dois sentidos e tipo de proximidade (29/12/2026)
- **O grau da ANS já é o tipo de proximidade** (aba `Tabela_Equivalência` da planilha de 2017): 1 equivalente (léxico e conceito); 2 equivalente com sinonímia; 3 TUSS menos específica que o SIGTAP; 4 TUSS mais específica que o SIGTAP; 5 sem mapeamento possível. Confirmado nos dados: grau 3 aparece quando uma TUSS liga a vários SIGTAP, grau 4 quando várias TUSS ligam a um SIGTAP. O mapa passa a usar essa escala também nos pares por semelhança novos (`similaridade-v2`, data 2026-12-29, grau sugerido, continuam não confirmados).
- **Medida na base da ANS (teste cego, 5 grupos por código TUSS, 4.178 pares):** modelo de texto (palavras, bigramas, caracteres) + vizinhança de código acerta o par no 1º lugar em 64% (TUSS→SIGTAP) e 58% (SIGTAP→TUSS); nos 3 primeiros 79% e 74%; nos 5 primeiros 83% e 78%. O tipo (equivalente, 3 ou 4) é previsto com 63% só pelo texto e 73% quando se usa a cardinalidade (quantos ligam a quantos): é pouco para gravar sozinho.
- **Não vale para o resto:** nos códigos que a ANS não mapeou, o modelo não separa os que têm par dos que não têm (com pontuação ≥0,7, 54 acertos contra 40 códigos sem equivalente). Por isso a leitura humana continua obrigatória e o modelo só ordena candidatos.
- **SIGTAP → TUSS (leitura de 2.227 sem ligação):** só procedimento SIGTAP com 1º candidato de texto ≥0,5 tem par em 26 de 62 casos (25 com o 1º candidato certo); entre 0,4 e 0,5, 23 de 134; entre 0,33 e 0,4, 9 de 206; amostra cega de 45 abaixo de 0,4: 4 pares. A maioria dos SIGTAP sem ligação (medicamento por comprimido, órtese, prótese, material, vigilância, tratamento por doença) não tem procedimento na TUSS 22. Lidos 392 + 190; os demais ficam sem leitura (rendimento estimado de 3 a 5%).
- **Resultado:** +83 pares (`similaridade-v2`; grau 1: 9, 2: 17, 3: 25, 4: 32), 43 sobre códigos TUSS já mapeados pela ANS (o SIGTAP ainda não ligado a eles). Pares como ecocardiograma 3D, cerclagem por via e MAPA de 5 dias, deixados sem par antes, entram como "TUSS mais específica" (grau 4). Outros 8 pares "só parecidos" (material ou órtese com o procedimento que o usa) NÃO foram gravados: a escala da ANS não tem esse tipo.
- Prova: Linux (testes do crate). Windows não provado. Pares são hipóteses até revisão humana.
- **Leitura dos SIGTAP restantes (29/12, `similaridade-v3` e `similaridade-parecido-v1`):** dos 2.168 SIGTAP sem ligação, foram lidos os de grupos que não são medicamento nem órtese/prótese/material com candidato de texto ≥0,20 (cerca de 560); 66 pares novos: 51 `similaridade-v3` (tipo 1 a 4 da escala da ANS) e 15 `similaridade-parecido-v1` (material ou órtese com o procedimento que o usa; sem tipo, fora da escala da ANS). Todos não confirmados. Quando um SIGTAP tem mais de um TUSS próximo, as linhas seguem a ordem de proximidade (a mais próxima primeiro).
- **Não lidos:** 730 SIGTAP com semelhança de texto abaixo de 0,20 (rende pouco). Medicamento (408) e órtese/prótese/material (514) foram classificados só pelo grupo, sem leitura por item. Lista com motivo por código: `/mnt/project-files/tuss-similaridade/v3/sigtap_sem_equivalente.csv` (fora do repositório).
- **TUSS posterior a 2017:** esta leitura usou os termos da TUSS 22 de 2016 (planilha ANS); os códigos novos da TUSS atual dependem da planilha baixada no computador do usuário e ficam para outra rodada.
