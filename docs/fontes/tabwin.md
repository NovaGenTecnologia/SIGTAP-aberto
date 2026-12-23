# TabWin: formatos .CNV e .DEF (fonte oficial)

Registro de estudo (15/12/2026). Nada aqui foi presumido: cada afirmação cita a página oficial lida.
O programa só **lê** arquivos que o usuário já tem; nenhum arquivo do TabWin é redistribuído.
Termos de uso do TabWin e dos DEF/CNV: a página oficial de download não traz licença formal. Decisão do cliente pendente antes de empacotar qualquer arquivo.

## Fontes lidas
- `http://siab.datasus.gov.br/DATASUS/tabwin/defcnv.htm` (Tabelas de Conversão de Códigos): **lida inteira**, base da seção .CNV abaixo.
- `http://siab.datasus.gov.br/DATASUS/tabwin/DocTabWin.htm` (Novidades 3.0 a 3.6): lida; trata de R, SQL, importação e mapas, **não** descreve o .DEF.
- Manual do TabWin (`ManualTabWin.pdf`, 139 págs.): págs. 86–116 e 136 lidas (texto extraído com pdftotext).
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

## Formato .DEF (confirmado no manual oficial, págs. 86–89)
Fonte: `ManualTabWin.pdf` (Docs-TABWIN.zip, ftp.datasus.gov.br/dissemin/publicos/TABWIN/Doc/, 1.496.586 bytes, de 27/08/2020), baixado em 15/12/2026 para `leiautes\tabwin\` (fora do git).
Arquivo texto ASCII. A 1ª linha é a descrição e começa com `;`. As demais linhas efetivas começam com **uma letra na posição 1** (a função) e trazem campos **separados por vírgula**; linha com branco na posição 1 ou letra sem função definida é comentário.
- `A`: padrão dos arquivos de dados (drive/pasta + máscara, ex.: `Ac:\tabwin\RD*.DBF`; sem extensão = `.DBF`).
- `S` seleção, `L` linha, `C` coluna, `Q` quadro (só TABDOS), `D` dupla (linha+quadro; no TabWin vale só para linhas), `T` tripla (linha+coluna+quadro; no TabWin linhas e colunas): `Funcao Descrição(≤18), CampoDBF, PosiçãoInicial, Arquivo.CNV`. Variante: se o último campo termina em `.DBF`, o 3º campo é o campo de descrição nesse DBF e o 2º é a chave (se o DBF relacionado não tiver campo de mesmo nome, indexa pelo 1º campo).
- `I` incremento: `I Descrição, CampoDBF` (soma de variável não categórica; valores decimais tratados como inteiros, em centavos).
- `G` dados grupados: `G<campo>`; o campo traz a quantidade de ocorrências de cada registro; no máximo uma vez.
- `R` relatório de saída (só TABDOS).
Divergência entre fontes oficiais: o manual diz que a descrição de **coluna** no CNV tem até 10 posições; o defcnv.htm diz até 50. O leitor aceita as duas (não trunca).
Códigos longos (> 4 caracteres) no CNV: só vírgulas, sem faixas, e **vale a primeira referência**; códigos curtos: última ocorrência vence (manual págs. 90–91). Implementado.

## Variações medidas nos arquivos reais (TAB_CNES/TAB_SIA/TAB_SIH, 15/12/2026)
Primeira prova com 1.991 CNV e 32 DEF reais falhou em 388 arquivos; os leitores passaram a tolerar o que segue (cada item foi visto em arquivo real; o manual não os descreve, salvo o N, que está no `HISTORIA.TXT` do TabWin 3.7a):
- **CNV, `0x1A`** (Ctrl-Z do DOS) no fim: encerra o arquivo.
- **CNV formato `N`** (primeira linha `N <categorias> <código> [L]`): subtotal e sequencial nas colunas 1–11, descrição nas 12–111, códigos da 112 em diante; lista pode terminar em vírgula e ter códigos curinga (`-zzzz`).
- **CNV com cabeçalho antigo e rótulo** no 3º campo (ex.: `64  6 ... 35X091`): 3º campo que não é L/F é ignorado.
- **CNV com linha só de códigos** (começa com TAB ou espaços, sem sequencial): continuação da categoria anterior.
- **DEF com linha de título de seção** (`L* RAZAO SOCIAL *, TITULO, comentário`): guardada como título, não variável.
- **DEF com 3º campo nome de campo e arquivo .CNV** (RD2008, RJ2008): combinação não documentada, guardada à parte.
- **DEF com erro de digitação** (campos a menos ou a mais, arquivo `…DBFRA`): a linha vira aviso e o resto do arquivo continua sendo lido.
- Codificação dos arquivos: ISO-8859-1 com CRLF.

### Resultado da prova com arquivos reais (commit e3d6f64, Windows, 15/12/2026)
2.361 CNV e 31 DEF (TAB_CNES, TAB_SIA, TAB_SIH extraídos) lidos, **0 falhas**; teste `crates/sources/tests/tabwin_reais.rs` com `SA_TABWIN_DIR` (só nomes e contagens na saída). Pendências medidas:
- **32 avisos em 8 DEF**: 27 linhas com mais de 4 campos (os 3 últimos repetidos, ex.: `…, CD_DESCR, DBF/S_CID.DBF, CD_DESCR, DBF/S_CID.DBF`), 4 linhas **sem a vírgula** entre descrição e campo (`SMicro IBGE Atendimento   AP_UFMUN , 1, CNV/BR_MICIBGE.CNV`; ignoradas, ou seja, variáveis perdidas: confirmar no TabWin real se ele as aceita) e 1 erro de digitação (`DBFRA`).
- **CNV com categorias declaradas ≠ distintas** (7 arquivos únicos): BR/DF_micibgemun (+1), SUBGRUPOG (+7), SUBGRUPOC (−1), CBO2002 (−1), CID10GRUPO (−15, linhas de continuação), SAIDAPERMc (−2). O leitor não rejeita; a conferência deve tratar como advertência.
- Não provado: a **semântica** (tradução de códigos) contra uma tabulação do TabWin; só a leitura estrutural.

## DBC e CRC
Manual (págs. 104–116, 136): DBC = DBF compactado pelo programa "CompDBF" do DATASUS; o CRC é criado na compactação e "Testar CRC" verifica a integridade. O manual **não descreve o algoritmo**.
**Algoritmo medido (15/12/2026, Windows, sonda descartável, commit 6b889b8; hoje a prova é `dbc_reais.rs` com `SA_CNES_DBC`)**: nos 37 `.dbc` oficiais disponíveis (CNES 26, estudo de fontes 7, produção real 4), os 4 bytes após o cabeçalho são o CRC-32 IEEE (polinômio refletido 0xEDB88320, inicial/final 0xFFFFFFFF) do **DBF descomprimido inteiro** (cabeçalho + registros, como o leitor o entrega), em little endian. Hipóteses testadas e descartadas: só o fluxo comprimido, só os registros, só o cabeçalho, cabeçalho + fluxo comprimido, big endian. Os 24 DBC sintéticos de `producao_sintetica` têm os 4 bytes zerados (não são oficiais).
Implementação: `dbc::para_dbf_com_crc` devolve `ConfCrc` (`Confere`, `Diverge{gravado,calculado}`, `NaoGravado`); a aba Ver arquivo mostra o resultado e orienta baixar de novo em caso de divergência. `dbc_reais.rs` exige `Confere`.
Limites: não testado com DBC de RD/SP/PA/LT (não havia na máquina); a ferramenta oficial (dbf2dbc -t / "Testar CRC" do TabWin) não foi comparada, só a regra medida; não houve DBC corrompido real (divergência provada só com teste sintético).

## Implementação
`crates/sources/src/tabwin_def.rs` lê o .DEF (2 testes; exemplo do manual). `crates/sources/src/tabwin_cnv.rs` lê o .CNV pelo leiaute acima (categorias, subtotais, faixas, modo L/F, última ocorrência vence, limite contra faixas absurdas). Testes: 8, com os exemplos do defcnv.htm montados em colunas fixas (sintéticos). **Não provado ainda contra os .CNV reais** (CNES/SIA/SIH do cliente): a conferência (colunas, codificação) fica para a rodada no Windows. O leitor antigo `cnes::ler_cnv` segue em uso na ingestão; unificar só depois dessa prova.

## Ver arquivo (15/12/2026)
Tela "Conferir arquivo → Ver arquivo DBF/DBC" (`crates/app/web/src/telas/ver`, comandos `ver_*` em `crates/app/src/ver.rs`, núcleo em `crates/sources/src/tabwin_ver.rs`). A pessoa escolhe o .dbc/.dbf e, opcionalmente, o .def; as tabelas .cnv são achadas ao lado do DEF (ou em `CNV/`), sem diferenciar maiúsculas.
- Tradução: variável `L/C/S/D/T desc, CAMPO, POS, ARQ.CNV` → `T` caracteres do campo a partir da posição `POS` (base 1) procurados no mapa do CNV (regras de última/primeira ocorrência já no leitor); modo Faixas: primeiro limite ≥ valor. Campo com várias tabelas: vale a da primeira variável (aviso). Tradução por outro DBF e a combinação não documentada (RD2008/RJ2008) **não** são aplicadas (aviso).
- Cobertura por campo (traduzidos / sem tradução / vazios, com até 5 códigos sem tradução e contagem) sobre o arquivo inteiro; a tela marca a tradução como "não confirmada" até haver comparação com uma tabulação do TabWin real.
- Limite: arquivo descomprimido até 1 GiB, guardado em memória; páginas de 100 registros.
- Provado: 5 testes unitários (tradução, posição, DBC sintético, avisos, busca de arquivo) e testes da tela. **Não provado ainda**: arquivo DBC/DEF real no Windows (fica para a rodada de prova), conferência contra SIGTAP/CNES (próximo PR).

### Prova do "Ver arquivo" com arquivos reais (Windows, 15/12/2026)
5 pares DBC+DEF reais (SIH RD e SP, SIA PA, CNES ST e LT), commit 31ef059, `crates/sources/tests/tabwin_ver_real.rs` (`SA_VER_DADOS`, `SA_VER_DEF`): todos abriram; 233.305 registros (SP) e 1.217.200 (PA) incluídos. Tradução 100% nos campos de município, UF, datas, natureza jurídica, caráter, complexidade, etc.
Limitações achadas (nada presumido; cada uma vem de valores de campos de código, nunca de paciente):
- **Faixa alfanumérica (CID `A00-B99`)**: o leitor só expandia faixas numéricas. Corrigido no PR seguinte (`faixa_alfa`), com teste; efeito nos campos DIAG_*, CID_ASSO, CID_MORTE, SP_CIDPRI/SP_CIDSEC a confirmar na próxima rodada no Windows.
- **Ano × ANOMES.CNV (RD ANO_CMPT, SP SP_AA)**: o dado tem 4 dígitos e a tabela usa AAAAMM; fica sem tradução (o TabWin combina ou usa outra tabela: não confirmado).
- **PA_CODOCO**: dado de 1 caractere, chaves de 2 (`1K`, `1R`…); causa não confirmada (largura/posição).
- **ST AP01CV01…AP07CV03**: dado de 1 caractere; ATPRES0x.cnv usam chaves de 4 dígitos; provável combinação dos 4 campos pelo DEF; hipótese não verificada.
- **CNES em RD/SP**: HOSFEDRJ.cnv cobre só hospitais federais do RJ; sem tradução é o esperado.
- **Tradução por outro DBF** (TB_SIGTAW, TB_GRUPO, TCNESxx etc.): ainda não aplicada (aviso por campo); é o que falta para PA_PROC_ID e SP_PROCREA, e o ponto de ligação com a conferência contra SIGTAP/CNES.
Ainda **não comparado** com uma tabulação do TabWin.

## Ver arquivo: tradução por DBF e conferência com SIGTAP/CNES (15/12/2026)
**Tradução por outro DBF** (`Tradutor::de_def_com_dbf`): variável `L/C/S/D/T Desc, CHAVE, CAMPO_DESCRIÇÃO, ARQ.DBF`. O DBF relacionado é achado ao lado do DEF (`DBF/`), a chave é o campo de mesmo nome no DBF relacionado (ou o 1º campo, manual pág. 87) e o valor comparado é o campo inteiro sem espaços nas pontas; 1ª ocorrência vence. Medido nos 5 DEF reais (RD2008, SP2008, Producao_Ambulatorial, Estabelecimento, Leitos_Especialidade): 85 a 191 linhas por DEF apontam para DBF, todas resolvem nos ZIPs TAB_SIH/TAB_SIA/TAB_CNES (subpasta `DBF/`), exceto 5 linhas do Estabelecimento.def que citam `C:\TEMP\selec_*.dbf` (temporários do usuário). Estruturas vistas: TB_SIGTAW (IP_COD C10, IP_DSCR C150), TB_GRUPO/TB_SUBGR/TB_FORMA, CADGER{UF} (CNES C7, FANTASIA C60), TCNES{UF} (CNES C7, NOMEFANT C150), **TCH{UF} (CNES C14)**, CBO, cid10 e S_CID (CD_COD C4), entre outras. Os ZIPs do TabWin não vêm extraídos: o usuário precisa extrair a pasta `DBF/` ao lado do DEF (o programa não lê dentro do ZIP). Sem comparação com tabulação do TabWin real.

**Conferência dos códigos** (botão "Conferir códigos com SIGTAP e CNES"; `sa_sources::tabwin_conferir`, `sa_query::ver_referencia`): campos conferidos, por nome visto nos DBC reais do MS: procedimento = `PROC_REA`, `PROC_SOLIC` (RD), `SP_PROCREA` (SP), `PA_PROC_ID` (PA), todos C10; estabelecimento = `CNES` (RD, ST, LT), `SP_CNES` (SP), `PA_CODUNI` (PA), todos C7. ST e LT não têm campo de procedimento. Procedimento "existe" = vigente na competência no SIGTAP carregado; CNES "existe" = presente em `cnes_st` de algum banco de UF carregado (código de outra UF aparece como não encontrado; a tela diz quais UFs foram consultadas). Competência: lida do 1º registro por `ANO_CMPT`+`MES_CMPT` (RD), `SP_AA`+`SP_MM` (SP), `PA_CMP` (PA) ou `COMPETEN` (ST/LT); sem isso, a mais recente carregada. Não há conversão de zeros nem de largura: o código vale como está no arquivo.
Achados do levantamento (sem valores de paciente): o DBC do ST (STMS2608) termina os descritores com 0x00 em vez de 0x0D (RD, SP, PA, LT usam 0x0D); o leitor usa o tamanho do cabeçalho, e o Ver arquivo abriu o ST nesta prova.
Riscos abertos (não presumidos): largura Ano×ANOMES, PA_CODOCO e AP01CV01–AP07CV03 seguem sem tradução; a conferência de procedimento ignora procedimento existente mas não vigente (aparece como não encontrado); a equivalência com o TabWin não foi comparada.

### Prova da conferência com arquivos reais (Windows, 15/12/2026, commit bdb96ef)
Teste `crates/query/tests/ver_conferir_real.rs` (`SA_VER_DADOS`, `SA_SIGTAP_BANCO_CONSULTA`), 34,6 s, passou. SIGTAP 202607 e 202608 carregados pelo CLI da branch; CNES = ST do MS. Resultado (encontrados / não encontrados / vazios), competência lida do próprio arquivo:
- RD MS 17.323 reg (202607): PROC_REA, PROC_SOLIC e CNES 100% encontrados.
- SP MS 233.305 (202607): SP_PROCREA e SP_CNES 100%. PA MS 1.217.200 (202607): PA_PROC_ID e PA_CODUNI 100%.
- ST MS 7.108 e LT MS 1.036 (202608): CNES 100%.
Zero códigos sem correspondência: coerente com arquivos do próprio MS e com chaves que batem em 99,9–100% (seção 6 do documento-mestre), mas **não exercita o caminho "não encontrado" com dado real**; ele só foi provado com teste sintético. Não valida regra de faturamento.
Achado: o banco `_teste_download\app\sigtap.db` grava seq 1..6, mas o código usa seq = ano*12+mês−1; nele `tem_competencia(202607)` dá falso e nenhum procedimento é conferido. Foi gerado por versão antiga; regerar antes de usá-lo em provas.

## Município do estabelecimento na conferência do "Ver arquivo" (P36, 17/12/2026)

Medido no Windows, só leitura, nos DBC reais (relatório local `_prova_p36\RELATORIO.md`, fora do repositório): `PA_UFMUN` (PA, MS 2607), `MUNIC_MOV` (RD, MS e SP 2607), `SP_M_HOSP` (SP, MS 2607), `MUN_MOV` (ER, MS e SP 2607) e `CODUFMUN` (CNES ST, MS 2608) são todos `C(6)`, só dígitos, código IBGE de 6 dígitos sem dígito verificador, sem vazios; os 733 códigos distintos medidos existem em `ibge_municipio.codigo6`. Por isso entram em `CAMPOS` com o domínio `Municipio`. Os campos de município do **paciente** (`MUNIC_RES`, `PA_MUNPCN`) não são lidos.
Não provado: UFs com código de 1 dígito (RO, AC, AM, RR, PA, AP, TO), zeros à esquerda, PA/SP de SP (arquivos de 110 a 190 MB), CNES de SP.
Achado: o cabeçalho DBF dos DBC do CNES (STMS2608) não tem o byte terminador 0x0D; o leitor deve usar o tamanho do cabeçalho (deslocamento 8), não procurar o 0x0D.

## Tradução CNV: código mais largo que o campo (P37, 18/12/2026)
Medido no Windows (`_prova_p37\RELATORIO.md`, só leiaute e contagens): o CNV do TabWin lê `T` caracteres **a partir da posição do campo no registro**; quando `T` passa da largura do campo, a leitura continua nos campos seguintes.
- **Ano × ANOMES**: `ANO_CMPT` (RD) e `SP_AA` (SP) são `C4` e o DEF aponta `ANOMES.CNV` (6 caracteres): lê ano + `MES_CMPT`/`SP_MM`. Tradução de 100% dos registros (RD 17.323, SP 233.305).
- **PA_CODOCO**: `C1`, `CODOCO.CNV` lê 2 caracteres = `PA_CODOCO` + `PA_FLQT`; em 1.217.200 registros todos os pares são chaves válidas (1K, 1R, 5O, 4N, 1S, 3M).
- **ST, AP01CV01 a AP07CV07**: a ordem dos campos mudou entre 2001 e 2401 (antes CV01, 02, 05, 06, 03, 04; agora 01 a 07 em sequência), mas `AtPres0x.cnv` segue a ordem antiga; lendo como o TabWin (caracteres seguidos do registro) o resultado com arquivo novo difere do sentido original (no AP02 de 2608, 327 marcas de plano público e 2.632 de privado ficariam de fora). Dedução do leiaute e das contagens, **não** comparada com o TabWin (não está instalado na máquina; só `leiautes\tabwin\TAB415\TabWin415.exe`). O CV07 não aparece nos DEF.
Implementação: `ArquivoVer` passa o registro inteiro ao tradutor (`traduzir_no_registro`); modo Faixas e tradução por DBF seguem pelo valor do campo. Teste sintético com ANO+MES e CODOCO+FLQT no Linux. Exceção ST (decisão do cliente, 23/12/2026): os campos `APnnCVkk` são lidos **pelo nome** (`AtPres0n`: CV01+CV02+CV05+CV06 = SUS, particular, plano público, plano privado; `AtPresnX`: CV03+CV04 = seguro próprio, terceiro), e a tela avisa que o resultado difere do TabWin. Provado só com teste sintético no Linux; não rodado em ST real. Segue **não comparado com tabulação do TabWin real**; a tela mantém a tradução como "não confirmada".

