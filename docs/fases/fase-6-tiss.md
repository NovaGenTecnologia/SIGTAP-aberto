# Fase 6 · Conferência de XML TISS (hash + XSD)

Crate `sa-tiss`, comando `conferir-tiss <arquivo.xml> [--xsd tissV4_03_00.xsd]`.
O programa confere e orienta; não transmite à operadora. O XML só é lido localmente e
**nenhum valor dele entra no relatório**: só regra, linha, caminho de elementos e o código da
restrição do XSD (as mensagens livres do validador são descartadas, porque citam o valor).

## O que confere

| Regra | Gravidade | O que é |
|---|---|---|
| TIS-000 | erro | XML mal formado (com linha e coluna) |
| TIS-001 | erro | raiz não é `ans:mensagemTISS` no namespace do padrão |
| TIS-002 | erro | epílogo sem hash |
| TIS-003 | erro | hash do epílogo diferente do calculado |
| TIS-004 | advertência | codificação não é ISO-8859-1 (o hash é definido nela) |
| TIS-005 | erro | caractere que não existe em ISO-8859-1 |
| TIS-010 | informação | XSD não informado: estrutura não conferida |
| TIS-011 | erro | violação do XSD, agrupada por restrição e caminho, com linhas de exemplo |

Todas nascem **não confirmadas**: falta arquivo real recusado pela operadora/ANS com a causa.

## Hash

MD5 da concatenação, na ordem do documento, do texto das folhas da mensagem (sem tags, sem
atributos, sem o `epilogo`), convertido para ISO-8859-1, em hexadecimal; comparação sem
distinguir maiúsculas. Fonte: resumo do padrão no documento-mestre (seção 6). **Não provado
contra um arquivo TISS real**: a prova com XML sintético só garante que o código faz o que
está escrito (hash de referência calculado por `iconv | md5sum`). Pontos a confirmar com
arquivo real: espaços nas pontas de valores, tratamento de `ds:Signature` e de campos
vazios (`<tag/>`).

## XSD

`Esquemas::carregar` compila o XSD principal (`tissV4_03_00.xsd`) e os `include`/`import`
da mesma pasta, com a biblioteca `xsd-schema` 0.4 (Rust puro, XSD 1.0/1.1, MIT OR Apache-2.0;
conformidade W3C declarada de 99,96%). Os XSD da ANS **não ficam no repositório**: o usuário
informa a pasta onde baixou o pacote de esquemas do portal da ANS. Limites de profundidade e
de nós protegem contra arquivo hostil.

## Provado e não provado

- Provado (Linux, nuvem): 14 testes com XML e XSD **sintéticos** (nada de paciente, nada da ANS):
  hash certo/errado/ausente, UTF-8 × ISO-8859-1, caractere fora do Latin-1, XSD (padrão,
  enumeração, obrigatório ausente, linha do erro), valor inválido não vaza ao relatório,
  `include` faltando. O resultado do XSD sintético coincide com `xmllint --schema`.
- **Provado com o XSD oficial (16/12/2026, Linux)**: pacote "Componente de Comunicação"
  (`PadroTISSComunicao_202511.zip`, 102.554 bytes, baixado de
  `gov.br/ans/.../padrao-para-troca-de-informacao-de-saude-suplementar-2013-tiss/`, padrão
  04.03.00; página "Padrão TISS – Novembro/2026"). `SA_TISS_XSD=<tissV4_03_00.xsd> cargo test
  -p sa-tiss xsd_oficial` passa e `xmllint --schema` também aceita o conjunto. **Achado**: os
  XSD oficiais são ISO-8859-1 e a biblioteca `xsd-schema` só lê UTF-8; a primeira tentativa falhou
  com "invalid utf-8 sequence". Correção: `Esquemas::carregar` converte uma cópia dos `.xsd`
  da pasta (numa subpasta temporária ao lado, apagada ao final) e compila a cópia. Teste novo
  `xsd_em_iso_8859_1_compila`. Plano B (libxml2) não é necessário.
- **Não provado**: Windows, XML TISS real (hash e validação do XSD contra mensagem de
  verdade), baixar os XSD automaticamente (URL do ZIP acima; precisa de navegador, o `curl` na
  nuvem recebe 403 do gov.br). O pacote 01.06.00 (monitoramento) vem no mesmo ZIP e não foi
  exercitado.
- Ainda não ligado à interface (só CLI) nem ao CI de Windows além do `cargo test` geral.

## Fontes da ANS baixadas em 16/12/2026 (pelo navegador; ficam em `leiautes\`, fora do repositório)

Página "Padrão TISS – Tabelas relacionadas" (gov.br/ans), baixadas pelo cliente:

- `padraotiss_mapeamento_tuss_sigtap.zip` (1.128.658 B) → `MAPEAMENTO TUSS x SIGTAP  2017 04.xlsx`.
  É a mesma planilha de 2017 já analisada (nada novo publicado). Abas: Mapeamento ativos
  (6.919 linhas), Situação das tabelas, TUSS 22 (201606), Tabela_Equivalência, Metodologia.
  Contagens: status "Mapeado" 4.299, vazio 2.468, "Não existe na Sigtap" 152; grau de
  equivalência 1 = 458, 2 = 598, 3 = 1.174, 4 = 1.496, 5 = 152, "dúvida" = 59, vazio = 2.982;
  "Validado pelo MS" em 1.082. Graus: 1 equivalência léxica e conceitual, 2 sinonímia,
  3 TUSS menos específico que o SIGTAP, 4 TUSS mais específico, 5 sem mapeamento.
  Uso: apoio com grau e data da fonte; quase metade das linhas sem grau.
- `Tabelaerrosenvioparaanspadraotiss__1_.xlsx` (30.062 B): "Tabela de erros no envio para a ANS",
  227 linhas, 78 códigos de erro distintos (código, descrição, identificador e descrição do
  campo, descrição da crítica). Candidata a mapa de rejeição oficial para as regras TIS-*.
  Não analisada além da estrutura.
- Termos de uso da TUSS: nas páginas "Códigos da TUSS" e na API OCL não há texto de licença;
  segue pendente. Nada da TUSS é empacotado nem cacheado.

### Tabela de erros de envio à ANS × regras TIS-* (16/12/2026)

Correspondência feita **só pela descrição** do erro (nenhuma rejeição real vista), por isso
marcada "não confirmada" no campo de origem de cada regra:

| Erro ANS | Descrição | Regra |
|---|---|---|
| 5001 | Mensagem eletrônica fora do padrão TISS | TIS-001 |
| 5002 | Não foi possível validar o arquivo XML | TIS-000 |
| 5014 | Código hash inválido; mensagem pode estar corrompida | TIS-003 |

Sem regra ainda (candidatas, exigem cruzamento com SIGTAP/CNES/TUSS ou leitura dos campos):
5028 versão do padrão, 5040 valor > 0, 1806 quantidade > 0, 5042 valor da guia ≠ soma dos itens,
5063 par CNPJ×CNES inexistente no CNES, 1202 CNES inválido, 1509 CID inválido, 1801 procedimento
inválido, 1002 CNS inválido, 1206 CPF/CNPJ inválido, 5076/5077/5078/5086 divergência com a
Receita (não conferível offline). Os demais códigos tratam de regras da operadora e da ANS
(competência, registro ANS, duplicidade entre envios) que o programa não tem como conferir.
O campo `moterro` das regras NÃO é usado: é código do SIH, não da ANS. Os códigos da ANS entram em `criticas` (ver a seção abaixo).

## Códigos oficiais de crítica ligados às regras (16/12/2026)

- Dados em `crates/validate/criticas/`: `ans_monitoramento.toml` (tabela de erros de envio da ANS: 78 códigos, 227 linhas código × campo, lida da planilha oficial) e `ligacoes.toml` (regra → código, com grau `equivalente` ou `parecida` e nota). Código em `sa-validate::criticas`; o `Achado` ganhou `criticas`, mostrado no relatório e na tela. `moterro` continua vazio: só preenche com prova forte.
- Ligações feitas: TIS-003 → 5014 (equivalente), TIS-011 → 5001 (equivalente), TIS-000/001 → 5001 e TIS-002 → 5014 (parecidas). Todas continuam **não confirmadas**.
- Achado: a tabela da ANS é do **monitoramento operadora → ANS**, não da troca prestador → operadora; 5002 trata de compactação ZIP, não de XSD, por isso não foi ligado a TIS-011. Não há crítica da ANS para BPA/APAC (CNE-*, SIG-*, DVR-*), então nada foi ligado a elas.
- **CNES (resolvido em 16/12/2026):** Glossário de Críticas e Dicionário de Dados baixados do site oficial (cnes.datasus.gov.br, Downloads > Documentação) para `leiautes\` (`SCNES_GLOSSARIO_GERAL.ZIP`, 32 KB, atualizado em 24/11/2026; `SCNES_DICIONARIO_DE_DADOS.ZIP`, 607 KB, de 26/06/2026). O glossário (`GLOSSARIO_SCNES_Geral.xls`, sistema versão 2.4.60) tem 742 críticas em 4 planilhas (advertência 243, estabelecimento 369, equipes 87, profissionais 43), guardadas em `criticas/cnes_glossario.toml` com chave `planilha:número` (o mesmo número se repete entre planilhas).
- **Achado:** são críticas do **cadastro** no SCNES, não do arquivo de faturamento; nenhuma descreve "CNES inexistente na base" nem "unidade sem habilitação para o procedimento". Só uma ligação foi feita: CNE-003 → `estabelecimento:80` "Falta Profissional para a Classificação" (parecida; vale para serviço/classificação, a regra do programa cruza procedimento × CBO). CNE-001 e CNE-002 ficaram sem ligação de propósito.
- O Dicionário de Dados (docx) descreve as tabelas do SCNES, inclusive `TB_CRITICAS_SERV_CBO` (CBO × serviço/classificação, consistência), que é a origem provável das críticas de profissional por classificação; **analisado em 16/12/2026:** no `SCNES_DICIONARIO_DE_DADOS.ZIP` (docx) a tabela é só estrutura (NFCES041; chave `CD_SERV`, `CD_CLASS`, `SEQUENCIAL`, `CD_ATIV`=CBO, sem domínios nem linhas). Os dados **não** estão na Base de Dados CNES pública (`BASE_DE_DADOS_CNES_202610.ZIP`: 110 tabelas CSV, nenhuma com CRITIC, SERV_CBO ou CBO; só `tbClassificacaoServico`, 462 pares serviço×classificação, sem CBO) nem nos DBC/TAB_CNES que o programa já usa. O servidor do CNES ignora HTTP Range, então a lista de tabelas só sai lendo o ZIP em fluxo (~3 GB). Páginas de download de aplicação e de outros sistemas não foram baixadas. **Decisão:** CNE-002 e CNE-003 não mudam e seguem *não confirmadas*; não inferir a tabela a partir de profissional×serviço (seria dedução, não regra oficial). Caminhos que restam: wiki do CNES, FTP `ftp.datasus.gov.br/cnes` (pelo shell do dispositivo) e `tbAtividadeProfissional` (domínio de CBO, não aberta).

## Tela "Conferir XML TISS" e instalação dos XSD (16/12/2026)

- Interface nova: tela Conferir, aba "Conferir XML TISS" (`telas/conferir/ConferirTiss.tsx`). Escolhe o XML
  (janela do sistema), confere e mostra o mesmo relatório da aba BPA/APAC (componente
  `RelatorioDeAchados`, compartilhado), com "Salvar relatório (.txt)" e a marca "regra não confirmada".
- XSD da ANS não vão no programa nem no repositório. Ficam em `tiss_xsd\` na pasta de dados (ao lado do
  executável). Três caminhos: "Baixar da ANS", "Importar ZIP…" e "Importar pasta…". A instalação grava numa
  pasta vizinha (`tiss_xsd_novo`) e só troca a antiga se o XSD principal (`tissV<a>_<b>_<c>.xsd`) estiver lá.
  Só entram arquivos `.xsd`; caminhos que escapam da pasta, ZIP com mais de 2.000 entradas, XSD > 32 MB ou
  total > 256 MB são recusados.
- O download (`sa-download::tiss`) lê a página do padrão no gov.br, acha o ZIP cujo nome fala de
  "comunicação" e baixa (cortesia padrão, limite de 64 MB). **Não provado contra o portal**: a nuvem toma
  403 do gov.br; no Windows do cliente falta provar. Se o portal recusar, a mensagem manda baixar no
  navegador e importar o ZIP (alternativa manual, já provada com o ZIP da ANS de 202511 em `leiautes\`).
- Sem XSD instalados a conferência segue com bem-formado, raiz e hash, e a regra TIS-010 avisa.
- A aba antiga passou a se chamar "Conferir BPA e APAC" (AIH saiu do escopo de conferência em 16/12).
- Testes: Rust (extração, zip-slip, versão do nome, troca atômica da pasta, localizador de ZIP) e vitest
  (contrato dos comandos e a tela). Não testado: janela do Tauri no Windows, download real do gov.br.
