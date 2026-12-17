# Vigilância: SIM, SINASC e SINAN (estudo, 17/12/2026)

Estudo sem código do produto. Fontes oficiais do DATASUS, estrutura dos arquivos, chaves de cruzamento medidas, termos de uso e proposta de pacote. Tudo lido na máquina de desenvolvimento; **só estrutura e contagens**: nenhum registro individual foi gravado, mostrado ou versionado. Os arquivos baixados ficam em `dados_dev\estudo_fontes\vigilancia\` (fora do repositório).

## 1. Fontes (FTP anônimo `ftp.datasus.gov.br/dissemin/publicos/`)

| Sistema | O que é | Caminho atual | Arquivos | Tamanho | Último dado |
|---|---|---|---|---|---|
| **SIM** (Mortalidade) | Declaração de óbito, CID-10 | `SIM/CID10/DORES/` (por UF de **residência**), `SIM/CID10/DOFET/` (fetal, infantil, materno, externas) | 840 + 133 | 4,7 GB + 0,45 GB | 2025 (postado 14/12/2026); preliminar 2026 em `SIM/PRELIM/` |
| **SINASC** (Nascidos vivos) | Declaração de nascido vivo | `SINASC/1996_/Dados/DNRES/` (por UF de residência) | 852 | 6,4 GB | 2025 (postado 14/12/2026); preliminar 2026 em `SINASC/PRELIM/DNRES/` |
| **SINAN** (Agravos de notificação) | Ficha de notificação e investigação | `SINAN/DADOS/FINAIS/` e `SINAN/DADOS/PRELIM/` | 754 + 360 | 2,4 GB + 0,6 GB | finais até 2025; preliminar 2026 |

Pontos que contradizem a primeira impressão:

- O caminho `SINASC/NOV/` é antigo: termina em 2022. O dado atual está em `SINASC/1996_/Dados/` (o `Doc` e as `TABELAS` também).
- **SINAN só tem arquivo do Brasil inteiro** (`<AGRAVO>BR<AA>.dbc`, 45 agravos nos finais, 55 nos preliminares); não há recorte por UF no FTP. Dengue sozinha é 1 GB (2001-2025; 66 MB só em 2025). Violência interpessoal (`VIOL`, 274 MB) e acidente de trabalho (`ANTR`, 452 MB) são os agravos mais sensíveis.
- SIM e SINASC são **por UF de residência** (`DO<UF><AAAA>`, `DN<UF><AAAA>`): o arquivo de MS traz também quem morreu ou nasceu em outra UF (205 municípios de ocorrência distintos no SIM de MS 2025; 97,8% das ocorrências dentro de MS).
- Formato: `.dbc` (DBF comprimido, PKWare DCL), o mesmo que o programa já lê no CNES/SIA/SIH. O cabeçalho do DBF vem sem compressão: nomes, tipos e número de registros saem de um download parcial de 20 KB (HTTP Range/`REST` no FTP).

## 2. Estrutura (lida do cabeçalho dos arquivos reais)

| Arquivo (exemplo) | Registros | Campos | Observação |
|---|---|---|---|
| `DOMS2025` (SIM, residentes de MS) | 20.061 | 87 | cadeia de causas `LINHAA..D`, `CAUSABAS`, `CODESTAB`, `CODMUNOCOR`, `CODMUNRES`, `OCUP` |
| `DOFET25` (SIM fetal/infantil/materno) | 25.130 (Brasil) | 98 | + dados do cartório de registro |
| `DNMS2025` e `DNMS2026` (SINASC) | 39.430 e 22.622 | 61 | `CODESTAB`, `CODMUNNASC`, `CODMUNRES`, `CODOCUPMAE`, `CODANOMAL` |
| `ZIKABR25` (SINAN) | 25.764 | 38 | campos comuns de notificação + os do agravo |
| `DENGBR25` (SINAN) | 1.643.215 | 121 | cada agravo tem o seu conjunto de campos |

O PDF `Estrutura_do_SIM_2025.pdf` (atualizado em 07/2025) e `Estrutura_SINASC_para_CD.pdf` trazem a descrição e os domínios de cada campo. O dicionário de dados do SINAN fica em `SINAN/DOCS/Docs_TAB_SINAN.zip` (66 MB, **não baixado**: só será lido quando o módulo entrar na fase) e em `SINAN/AUXILIAR/TAB_SINANNET.zip` (44 MB, não baixado).

## 3. Chaves de cruzamento (medidas em arquivo real)

Contra o SIGTAP 202609, o CNES de MS importado (`cnes_st`) e os municípios do IBGE (6 dígitos):

| Campo | Cruza com | Resultado |
|---|---|---|
| SIM `CODMUNOCOR`, `CODMUNRES` | município IBGE (6 dígitos) | 100% dos registros |
| SIM `CAUSABAS` | `tb_cid` do SIGTAP | 98,4% exatos (códigos de 3 e 4 caracteres); 100% pelos 3 primeiros caracteres |
| SIM `OCUP` | `tb_ocupacao` (CBO) | 62,0% dos registros, mas **só porque 9999xx são "ignorado"** (999992, 999993, 999991, 999994 e 998999 somam 6.816 registros); sem eles, 99,9% |
| SIM `CODESTAB` | CNES de MS | 96,1% dos registros informados (14.343 de 14.920); 25,6% estão em branco (5.141 de 20.061: óbitos fora de estabelecimento) |
| SINASC `CODESTAB` | CNES de MS | 98,8% dos informados (22.158 de 22.432); 190 em branco |
| SINASC `CODMUNNASC` | município IBGE | 100% |
| SINASC `CODOCUPMAE` | CBO | 99,9% sem os placeholders; 50,6% bruto |
| SINASC `CODANOMAL` | CID-10 | 72,2% (127 de 176): o campo tem códigos do capítulo Q com formato próprio; revisar antes de usar |
| SINAN `ID_MUNICIP` | município IBGE | 100% |
| SINAN `ID_UNIDADE` | CNES | só 14,4% contra o CNES de MS, **porque o arquivo é do Brasil inteiro** (3.078 CNES distintos; 245 em MS). Precisa do CNES nacional para medir de verdade |

Conclusão: a chave **CNES do estabelecimento** existe em SIM (`CODESTAB`), SINASC (`CODESTAB`) e SINAN (`ID_UNIDADE`), e **o município, o CID e o CBO batem com o que o programa já carrega**. Então o cruzamento unidade × vigilância é viável.

Medida exploratória (não é conclusão): em ago-dez/2025, MS teve 3.187, 3.112, 3.032, 2.880 e 3.108 nascidos vivos por mês (SINASC, residentes) e o SIH registrou 2.401, 2.181, 2.172, 2.253 e 2.049 partos nos cinco procedimentos de parto do manual da CIHA. A diferença mistura parto privado, procedimentos de parto de alto risco fora da lista, residência × ocorrência e recorte do SIH; **não prova subfaturamento** e não deve virar alerta sem estudo.

## 4. Termos de uso e licença

- O FTP `dissemin/publicos` **não traz texto de licença**. O portal OpenDataSUS (opendatasus.saude.gov.br) declara no rodapé: "Todo o conteúdo deste site está publicado sob a licença Creative Commons Atribuição-SemDerivações 3.0" (CC BY-ND 3.0), a mesma que o projeto já identificou na ANS (TUSS e TISS). As páginas de cada conjunto de dados não carregaram por HTTP simples, então **a licença específica de SIM, SINASC e SINAN não foi confirmada**.
- A Portaria 938/GM de 2002 e a legislação anexa (`Legislacao_PDF.pdf`, 945 KB) tratam de registro civil e do incentivo da AIH, não de licença de uso dos microdados.
- Decisão coerente com o resto do projeto: **o programa não redistribui nada**; baixa na máquina do usuário e deriva localmente. Com ND (sem derivações), um pacote pronto distribuído por nós seria o risco; baixar e processar na máquina do usuário segue o modelo já adotado para CNES, SIA, SIH e TUSS. Atribuição à fonte (DATASUS/MS) deve aparecer na tela e na documentação.
- Pendência: confirmar a licença por conjunto (Lei de Acesso à Informação, Política de Dados Abertos) antes de lançar o módulo.

## 5. Privacidade (decisão proposta)

Os microdados são públicos e sem nome, mas são registros individuais (data de nascimento/óbito, município, causa, ocupação, escolaridade). Violência, aborto, HIV e hanseníase são identificáveis em municípios pequenos. Proposta:

1. **Agregar na ingestão**: o programa nunca grava a linha individual no banco do módulo; só cubos (mês × município × CID de 3 caracteres × sexo × faixa etária × CNES), com **supressão de células pequenas** (por exemplo menos de 5 casos viram "<5").
2. Agravos sensíveis (`VIOL`, `ANTR` com violência, `HIVA`, `HIVC`, `HIVE`, `HIVG`, `AIDA`, `AIDC`, `SIFA`, `SIFC`, `SIFG`, `HANS`) ficam fora da primeira versão ou entram só em nível de UF.
3. Nada de linha, nem de município com poucos casos, em log ou relatório.

## 6. Proposta de pacote

Módulos opcionais, por escopo (UF de residência), como o CNES:

| Módulo | Fonte | Conteúdo guardado | Tamanho estimado por UF |
|---|---|---|---|
| `vigilancia-obitos` | `DO<UF><AAAA>` + `DOFET` | cubo de óbitos por ano/mês, município de ocorrência e residência, CID-3, sexo, faixa etária, local de ocorrência e **CNES de ocorrência** | pequeno (cubo, não linhas) |
| `vigilancia-nascidos` | `DN<UF><AAAA>` | cubo de nascidos por mês, município, CNES, tipo de parto, gestação, consultas, peso (faixas) | pequeno |
| `vigilancia-agravos` | `<AGRAVO>BR<AA>` | cubo por agravo, semana epidemiológica, município de notificação e **CNES notificador** | grande no download (Brasil inteiro: dengue 66 MB/ano), pequeno depois de agregar |

Download com a cortesia do projeto (uma conexão, um arquivo por vez, retomada), leitura parcial por Range quando só o cabeçalho interessa, e reaproveitamento do leitor `.dbc` que já existe. Os 5 GB do SIM e os 6,4 GB do SINASC não precisam ser baixados inteiros: o escopo por UF e uma janela de anos (por exemplo 5) deixam o módulo em dezenas de MB por UF.

Usos para o faturista (hipóteses para a fila de features, nenhuma provada):
- nascidos vivos e óbitos **por CNES** × partos e saídas por óbito faturados no SIH (conciliação, com as ressalvas da seção 3);
- notificação compulsória por unidade × internações do mesmo CID (por exemplo dengue, tuberculose) para ver notificação sem AIH ou AIH sem notificação;
- perfil de causas por município para o cadastro de serviços do CNES (oferta × necessidade).

## 7. Riscos e o que ficou sem verificar

- Licença por conjunto não confirmada (seção 4).
- CNES nacional não carregado: a taxa de ligação de `ID_UNIDADE` do SINAN só é conclusiva com o CNES do Brasil.
- Dicionário de dados do SINAN (66 MB) e `TAB_SINANNET` (44 MB) não baixados.
- `CODANOMAL` com 72,2% de ligação com o CID precisa de leitura da estrutura antes de uso.
- O `.dbc` de SIM/SINASC/SINAN foi lido só nos campos-chave, com um programa descartável (`_prova_vig`, fora do repositório, que devolve apenas contagens por valor); nenhum arquivo individual foi mostrado.
- Não testado no app: nenhum módulo foi implementado.
