# TabWin: formatos .CNV e .DEF (fonte oficial)

Registro de estudo (15/12/2026). Nada aqui foi presumido: cada afirmação cita a página oficial lida.
O programa só **lê** arquivos que o usuário já tem; nenhum arquivo do TabWin é redistribuído.
Termos de uso do TabWin e dos DEF/CNV: a página oficial de download não traz licença formal. Decisão do cliente pendente antes de empacotar qualquer arquivo.

## Fontes lidas
- `http://siab.datasus.gov.br/DATASUS/tabwin/defcnv.htm` (Tabelas de Conversão de Códigos): **lida inteira**, base da seção .CNV abaixo.
- `http://siab.datasus.gov.br/DATASUS/tabwin/DocTabWin.htm` (Novidades 3.0 a 3.6): lida; trata de R, SQL, importação e mapas, **não** descreve o .DEF.
- Manual do TabWin (PDF, 139 págs.), cópia em saude.pr.gov.br: só o texto até ~pág. 77 foi extraível; **as seções do .DEF (págs. 86–103), DBC/CRC (104–116) e "Algumas definições" (136) NÃO foram lidas**.
- Do manual (págs. 17–27): o TabWin trabalha com dados DBF/DBC, definição DEF, conversão CNV e mapa MAP (opcional); abre/grava TAB, PRN, CSV, DBF, XLS, HTM, SPR, SQL.

## Formato .CNV (confirmado na fonte oficial)
Arquivo texto. `;` inicia comentário até o fim da linha.
- **1ª linha útil**: `N T [L|F]` — N = nº de categorias; T = nº de caracteres do código comparado no dado; `L` = tratar como literal; `F`/"Faixas" = categorias por faixa de valor (limite superior, separador decimal ponto).
- **Demais linhas** (posições fixas, base 1): colunas 1–3 indicador de subtotal (nº da linha-pai; em branco se não há); colunas 4–7 sequencial da categoria (numérico, à direita); colunas 10–59 descrição (50 posições, à esquerda); coluna 61 em diante lista de códigos separados por vírgula, faixas com hífen (`001-139`), com zeros à esquerda até T caracteres.
- Linha até 255 caracteres; para continuar a lista, repete-se o mesmo sequencial em nova linha.
- Linhas podem vir fora de ordem; **a última ocorrência de um código prevalece** (ex.: "Ignorado" `00-99` antes dos meses).
- Código ≤ 4 caracteres e só o 1º alfabético: indexação direta (A–J mapeiam 0–9; letras ou números na 1ª posição, não ambos). Acima disso, ou com `L`, o código é literal. Se a conversão usa um .DBF, o código é sempre literal.
- Subtotal só vale quando o CNV é usado nas **linhas**; com variável literal, a linha de subtotal deve ter código que não apareça no detalhe ou vir após o detalhe.

Pendente de confirmar com arquivo real: acentuação/codificação dos CNV oficiais (CP850 x Windows-1252) e o caso `F` com a palavra "Faixas" na 1ª linha. Os leitores de CNV da Q05 (fase 4.5) já existem; reaproveitar e conferir contra esta especificação.

## Formato .DEF (NÃO confirmado)
Estrutura de registros (tipos S, L, C, D, T, X e CAMPO1..n, citados pelo defcnv.htm) **ainda não lida em fonte oficial**. Próximo passo: ler págs. 86–103 do manual (ou a página de ajuda do DEF) pelo navegador embutido ou a partir de PDF salvo pelo cliente em `leiautes\`.

## DBC (CRC)
O manual (págs. 106–108) tem "Expandir DBC" e "Testar CRC"; texto não lido. O leitor DBC existente já lê o CRC; conferir contra essas páginas.

## Implementação
`crates/sources/src/tabwin_cnv.rs` lê o .CNV pelo leiaute acima (categorias, subtotais, faixas, modo L/F, última ocorrência vence, limite contra faixas absurdas). Testes: 7, com os exemplos do defcnv.htm montados em colunas fixas (sintéticos). **Não provado ainda contra os .CNV reais** (CNES/SIA/SIH do cliente): a conferência (colunas, codificação) fica para a rodada no Windows. O leitor antigo `cnes::ler_cnv` segue em uso na ingestão; unificar só depois dessa prova.
