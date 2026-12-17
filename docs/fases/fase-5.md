# Fase 5 — Conferência pré-envio

Estado em 15/12/2026: **5a feita (BPA e APAC, leiaute e controle)**. 5b em diante pendentes.

O programa confere e orienta; não envia nada ao DATASUS. O arquivo do hospital é lido só na máquina local e
o relatório nunca traz o conteúdo de um campo: só linha, posição, campo e regra.

## 5a — Motor, manifestos e conferência estrutural de BPA e APAC

Onde: `crates/validate` (`sa-validate`) e o comando `conferir-remessa bpa|apac <arquivo> [--saida arquivo.txt]` da CLI.

- **Leiautes como dados**: `crates/validate/leiautes/bpa.toml` (cabeçalho 01, BPA-C 02 de 48 posições, BPA-I 03 de 351)
  e `apac.toml` (cabeçalho 01, corpo 14 de 537, ações 13 de 97, laudo geral 06 de 37). Posições vêm de
  `Layout_Exportacao_BPA.pdf` e `Layout_Exportacao_APAC.pdf` (08/07/2026). Datas de vigência de campo
  (situação de rua 12/2024, sem CPF 07/2026) são dado do manifesto. Um teste recusa manifesto com buraco ou sobreposição.
- **Regras em tabela** (`regras.rs`): id, severidade (erro, advertência, informação), orientação em português, origem.
  Todas nascem **não confirmadas**; o relatório avisa. MOTERRO só entra com retorno oficial.
- **O que confere**: cabeçalho na linha 1; tamanho de linha; tipo de linha; campos numéricos, datas, competências,
  domínios e obrigatórios; vigência de campo; controle (soma mod 1111 + 1111, domínio 1111..2221); contagem de linhas
  do cabeçalho; competência das linhas; folha 001..999 e sequência por tipo; CPF e CNS juntos; vínculo APAC
  (linha 13/06 sem corpo 14, corpo sem procedimento); CR+LF.
- **Prova**: 17 testes sintéticos (Linux, passando). Nos arquivos reais do hospital (Windows do cliente, executado
  em máquina virtual Linux do dispositivo; só estrutura e contagens foram lidas): BPA CMPT 202608 e APAC CMPT 202608
  passam com **0 erros**; controle 1917 (BPA) e 1714 (APAC) reproduzidos pelo código Rust. Mutação de 1 dígito na
  quantidade de uma linha 13 gera `CTL-001` (calculado 1718, informado 1714). Não testado: compilação e execução
  nativa no Windows; arquivo com rejeição conhecida + retorno oficial (por isso nenhuma regra é "confirmada").

### Achados nos arquivos reais (registrar no documento-mestre)

1. O campo de contagem de linhas da APAC (`cbc-lin`) vale o total de linhas depois do cabeçalho (14 + 13 + 06 = 108
   para 36 APAC), não "quantidade de APAC" como diz o PDF. O do BPA é o total de linhas 02 + 03 (13.901), como no PDF.
2. Tamanhos do arquivo real diferem do PDF: cabeçalho BPA 125 (PDF 130); cabeçalho APAC 138 (PDF 137); corpo APAC 533
   (PDF 537, faltam fonte orçamentária, emendas e sem CPF); linha 13 com 90 (PDF 97, falta CNES terceiro). Viram
   advertência `LEI-010`, não erro, até haver retorno oficial.
3. `prd_ine` do BPA-I é obrigatório no PDF, mas está em branco nas 13.892 linhas reais: `LEI-011`, informação (rebaixada de advertência em 16/12/2026 após a conferência real: 100% das linhas dispararam, ruído).
4. Telefone aceita brancos nas pontas (BPA: 10 dígitos + branco; APAC: 8 dígitos com branco à esquerda).
5. O PDF da APAC numera o fim do laudo 06 nas posições 30-31, que colidem com a data de identificação (30-37);
   o arquivo real tem 37 posições. O manifesto segue o arquivo real.
6. Folhas do BPA: o cabeçalho informa 119; o arquivo tem 32 números de folha distintos (33 por tipo de linha). A
   divergência segue **sem explicação**; por isso não há regra de contagem de folhas.

## 5b-1 — Dígitos verificadores de CPF e CNS (15/12/2026)

- `verificador = "cpf"|"cns"` no manifesto marca os campos (BPA: `prd-cnspac`, `prd-cnsmed`, `prd-cpf-pcnte`; APAC: `apa-cnspct`, `apa-cnsres`, `apa-cnsdir`, `apa-cnsexec`, `apa-cpfpcnte`). Código em `verificadores.rs`.
- CNPJ alfanumérico (vigente desde 01/07/2026): fonte lida = manual de cálculo do DV da Receita Federal (manual-dv-cnpj.pdf; exemplo 12.ABC.345/01DE-35 reproduzido em teste). Campos `prd-cnpj` (BPA-I) e `pap-cgc` (APAC) passaram de `num` para `alfa` + `verificador = "cnpj"`, para não rejeitar letras como LEI-004. Regra `DVR-003` (advertência, não confirmada). **Não confirmado**: se os PDFs de leiaute BPA/APAC do DATASUS e o SIA aceitam letras nesses campos (os PDFs lidos ainda dizem numérico, 14 posições); só a Receita sustenta a regra. CNES: os leitores já tratam `CPF_CNPJ` como texto de 14 caracteres, sem conversão numérica; DV do CNPJ do CNES não é conferido. Não testado no Windows nem com arquivo real. A data de início (jul/2026) veio de resumo da página da Receita, não de texto literal.
- Regras `DVR-001` (CPF, módulo 11 da Receita) e `DVR-002` (CNS: 1/2 por PIS com sufixo 000/001; 7/8/9 por soma ponderada múltipla de 11). Advertência, não confirmadas; o relatório nunca traz o número.
- Prova: testes sintéticos (CPFs públicos de teste; CNS gerados pelo algoritmo, exercitando os dois ramos do definitivo). **Não** rodado ainda nos arquivos reais do hospital (esperado: contar quantos documentos falham, só contagem).
- **CNES**: o PDF fala em "dígito verificador", mas nenhuma fonte oficial lida traz o algoritmo; não conferido. Pendência: achar a fonte (Manual do CNES/dicionário) ou deduzir dos dados reais com registro.
- **Partes variáveis 07 a 12 e 17**: bloqueadas até ler o `Layout_Exportacao_APAC.pdf` (a nuvem não alcança o servidor do DATASUS; precisa do computador do cliente).

## 5b-2 — Partes variáveis da APAC (15/12/2026)

- `apac.toml` ganhou os registros 07 (quimioterapia, 142 posições), 08 (radioterapia, 161), 09 (nefrologia, 67), 10 (medicamentos, 33), 11 (pós-bariátrica, 111), 12 (prótese de mama, 33) e 17 (pré-bariátrica, 83), lidos de `Layout_Exportacao_APAC.pdf` (08/07/2026). O PDF também descreve 18 (diálise, 80), 19 (DRC, 72) e 20 (fístula, 46), que **não** estão na lista de indicadores da última página; entraram porque o PDF os define, e o fato fica registrado aqui.
- Todos os registros vinculam ao corpo 14 pelo número da APAC (`APA-001`).
- Inconsistências do PDF (o manifesto segue os campos, não a numeração do fim de linha): o fim de linha de 07, 11 e outros cai em posições que colidem com campos; `apa_numc2` aparece duas vezes na radioterapia (o 2º virou `apa-numc3`); `apa_filler` repete na pós-bariátrica (2º virou `apa-filler2`); a data de início do 19 não traz obrigatoriedade; o PDF 08 diz que nº de campos/inserções foi excluído na 02.37, mas mantém as posições.
- Campos marcados "apenas na 1ª diálise", "apenas nos seguimentos", "somente se transplantado" etc. ficam opcionais: a condição depende de outro campo e não há regra provada. Campos com ponto decimal (HB, fósforo etc.) são texto.
- Prova: posições conferidas contra o PDF (soma e posição de cada campo; só os totais de 07 e 08 foram conferidos por aritmética, o resto campo a campo) e 2 testes sintéticos novos (23 no total). **Nenhuma parte variável foi vista em arquivo real**: o arquivo APAC do hospital (CMPT 202608) só tem 14, 13 e 06. Tamanhos reais podem diferir do PDF, como já ocorreu no corpo e nas ações.

## 5c — Cruzamento com o SIGTAP (15/12/2026)

- O manifesto diz o que cruza: `papel` do campo (`procedimento`, `cbo`, `cid`, `sexo`, `nascimento`, `idade_anos`) e `instrumentos` do registro (`tb_registro` do SIGTAP: BPA-C 01, BPA-I 02, APAC corpo 06, APAC ações 06 ou 07). Código em `crates/validate/src/cruzamento.rs`; leitura do SIGTAP em `crates/query/src/conferencia.rs` (só os procedimentos que o arquivo cita; vigência por sequência da competência).
- Regras (todas não confirmadas): `SIG-000` (informação: competência do arquivo não carregada, nada cruzado), `SIG-001` procedimento inexistente ou não vigente (erro), `SIG-002` instrumento de registro não admitido (erro), `SIG-003` CBO fora de `rl_procedimento_ocupacao`, `SIG-004` CID fora de `rl_procedimento_cid`, `SIG-005` sexo incompatível (`tp_sexo` M/F; I e N não restringem), `SIG-006` idade fora de `vl_idade_minima`/`maxima` (meses; 9999 = não se aplica) — advertências. CBO e CID só são cobrados quando o SIGTAP restringe o procedimento.
- Idade: BPA-I e APAC calculam meses completos entre o nascimento e o fim da competência com folga de um mês (o dia não entra); BPA-C usa a idade em anos informada.
- Só cruza com o SIGTAP **da mesma competência do cabeçalho**; senão `SIG-000`. A linha 13 da APAC cruza procedimento, instrumento e CBO; sexo e idade da APAC cruzam só na linha 14 (o procedimento principal). CID da APAC: ver 5c-3.
- Prova: testes sintéticos (leitura SQL em banco de memória; cruzamento no BPA). **Não** rodado ainda nos arquivos reais do hospital nem com o banco completo (precisa do Windows do cliente): fica como risco; falsos alertas reais só aparecem ali.

## 5d — Tela "Conferir arquivo" (15/12/2026)

- Interface nova (`crates/app/web`), aba "Conferir BPA e APAC" da tela Conferir (`telas/conferir/ConferirRemessa.tsx`). Fluxo: escolher o arquivo (janela do sistema), tipo reconhecido pelo cabeçalho (ou escolhido), relatório com resumo (erros, advertências, informações, linhas, competência), veredito, filtro por gravidade e tabela por regra: gravidade, id e título, onde (tipo de linha, campo e posição, ocorrências e até 5 linhas), o que fazer, MOTERRO quando houver e a marca "regra não confirmada". "Salvar relatório (.txt)" grava o texto do próprio motor.
- Comandos do app: `escolher_arquivo_remessa`, `conferir_arquivo(caminho, tipo)` (limite 256 MB; usa o SIGTAP carregado, senão só o leiaute e o relatório traz `SIG-000`), `salvar_relatorio`. A resposta não traz valor de campo; o nome sugerido do relatório não usa o nome do arquivo do hospital.
- Prova: vitest (modelo e tela com os comandos simulados, contrato dos comandos), tela conferida em 1366x768 sem rolagem horizontal da página (captura com `window.__TAURI__` simulado, nesta nuvem). **Não** feito: teste axe nesta tela, e2e contra a ponte e execução do app no Windows com arquivo real (precisa da máquina do cliente).
- AIH segue sem conferência (leiaute real do hospital desconhecido); a aba diz isso.

## 5c-2 — Cruzamento com o CNES (15/12/2026)

- Manifesto: `papel = "cnes"` em `prd-cnes` (BPA 02 e 03) e `apa-codcnes` (APAC 14). Código em `crates/validate/src/cnes.rs`; leitura em `crates/query/src/conferencia.rs` (`conferir_remessa_com_cnes`), `ConsultaCnes::{tem_estabelecimento, cbos_da_unidade, aptidao}`. O aplicativo abre os bancos de CNES por UF já importados; o CNES do arquivo é procurado em cada um.
- Regras (todas não confirmadas, advertência): `CNE-000` (informação: nenhum CNES importado, nada cruzado), `CNE-001` CNES que não consta no cadastro carregado, `CNE-002` unidade sem a habilitação ou o serviço/classificação que o procedimento exige (usa a regra de aptidão do `ConsultaCnes::aptidao`, também não confirmada; leito não entra), `CNE-003` CBO informado sem nenhum profissional da unidade com ele (só quando os profissionais da unidade foram carregados).
- Aptidão não avaliada (habilitações ou serviços do CNES não carregados) não gera `CNE-002`. O CNES só é cruzado com o SIGTAP da competência do arquivo carregado (a aptidão precisa dele). A competência do CNES importado pode diferir da do arquivo: o CNES é um retrato; confira a data do CNES em Módulos e dados.
- Serviço terceirizado não está no arquivo público do CNES (aviso já existente em `aptidao`): `CNE-002` pode ser falso alerta em unidade que terceiriza o serviço.
- Tela: aviso "cruzamento com o CNES não foi feito" quando `cruzou_cnes` é falso. A CLI `conferir-remessa` também cruza com o CNES (PR desta linha): abre os bancos por UF de `--dados` (padrão: a pasta do banco do SIGTAP) com `sa_unidade::bancos_cnes_abertos`, a mesma função da tela. Sem banco de CNES, avisa com CNE-000. Provado só com banco sintético (abertura dos bancos); cruzamento ponta a ponta na CLI não rodado com dado real.
- CID: o cruzamento com o CID por competência já está no SIGTAP (`SIG-004`); a APAC ainda não cruza CID.
- Prova: testes sintéticos (validate: cruzamento correto, CNE-000/001/002/003; query: helpers de CNES com banco em memória; vitest do aviso). **Não** rodado em arquivo real nem com banco CNES real (Windows do cliente): ficam como risco, sobretudo `CNE-002` e `CNE-003`.

## Próximos passos

- 5c: cruzamento com o SIGTAP (procedimento existe e está vigente, CBO, CID, serviço/classificação, idade e sexo, instrumento de registro) e dígitos verificadores (CNES, CNS, CPF, procedimento).
- 5d: tela na interface nova com o relatório; AIH (depende do leiaute real do hospital), RAAS, CIHA e TISS XML.
- Provar regras com arquivo rejeitado real + retorno oficial.

## 5c-3 — CID da APAC contra o SIGTAP (16/12/2026)

- `papel = "cid"` em `pap-cidp` e `pap-cids` (linha 13, CID principal e secundário do procedimento; o PDF diz "somente procedimentos de laudo de medicamentos"). O cruzamento passou a olhar todos os campos com papel `cid` da linha, não só o primeiro. Mesma regra `SIG-004` (advertência, não confirmada), só quando o SIGTAP restringe o procedimento (`rl_procedimento_cid`).
- **Não cruzados, de propósito**: `apa-cidca` (causas associadas, linha 14) e o CID principal/secundário do laudo 06, porque o SIGTAP restringe CID por procedimento, e causa associada é outro conceito (diagnóstico acessório) que daria falso alerta; o 06 não traz procedimento. Fica como decisão aberta se algum retorno oficial mostrar que o SIA cobra isso.
- Limite: a tabela `rl_procedimento_cid` não distingue principal de secundário no cruzamento (o `st_principal` não é usado); basta o CID constar entre os admitidos.
- Prova: 1 teste sintético novo (34 no total). Não rodado em arquivo real: a APAC real do hospital (CMPT 202608) pode nem preencher esses campos. Não testado no Windows.

## 5e — RAAS Psicossocial (16/12/2026)

- Manifesto `crates/validate/leiautes/raas.toml` a partir de `Layout_Exportacao_RAAS.pdf` (atualizado em abril/2025): cabeçalho `01` (`#RAS#`, 144 posições), folha do paciente `15` (406) e ação `16` (110). Posições conferidas campo a campo com o PDF (contíguas até o tamanho). `CLI conferir-remessa raas` e a tela reconhecem `#RAS#`.
- Controle (PDF): Σ(procedimento + quantidade) das linhas 16 + Σ(CNES + CNS) das linhas 15, mod 1111, mais 1111. Contagem: `cbc-lin` = folhas (linhas 15), conforme o PDF; no BPA e na APAC o PDF dizia "folhas/APAC" e o arquivo real contava linhas, então esta pode precisar de ajuste.
- Novidades no motor: campo `zeros_sem_valor` (CNS e CPF zerados = ausente, sem DV e sem conflito; o PDF manda zerar o que falta) e `[total_acoes]` com a regra `RAA-001` (soma de `ras_total_acoes` das folhas = nº de linhas 16; advertência). Cruzamento com o SIGTAP e o CNES pelas linhas 15/16 com o instrumento `09` (RAAS PSI).
- Divergências do PDF registradas no manifesto: fim do cabeçalho numerado 145–159 (15 posições) para um CR+LF; `ras_dtobitoalta` descrito como AAMMDD em 8 posições (tratado como AAAAMMDD); domínio de `cbc-dst-in` cita só "M" (aceitos E e M); `ras_usu_tipo_droga` (até 3 letras A/C/O) sem domínio por caractere.
- **Sem amostra real de RAAS**: nada foi provado em arquivo real; todas as regras seguem não confirmadas, inclusive o tamanho das linhas e o controle. Provado só com linhas sintéticas (4 testes em validate, 1 em query). Não testado no Windows nem no app (compilação do app fica para o CI). A aba ainda se chama "Conferir BPA, APAC e AIH" (renomear fica com o item da AIH).
- Falta: arquivo RAAS real do hospital/CAPS para provar tamanho, controle e contagem; RAAS AD (instrumento 08, leiaute não encontrado na pasta); domínios de motivo de saída (Portaria 719) e nacionalidade.

## 5f — RAAS Atenção Domiciliar (16/12/2026)

- **Achado que contradisse o registro anterior:** o leiaute da AD existe e não estava no PDF. O `Layout_Exportacao_RAAS.pdf` (abril/2025 e a versão de agosto/2026) descreve só cabeçalho, linha 15 e linha 16 (psicossocial). As linhas **04 (folha do paciente AD) e 05 (ações AD)** estão na planilha `RAAS.xls`, aba "Layout INTERNO" (DATASUS, 22/05/2013), em `ftp://arpoador.datasus.gov.br/siasus/Documentos/RAAS.xls`. O HTTP da arpoador não responde; usou-se o FTP anônimo, linkado em sia.datasus.gov.br/documentos. Arquivos, tamanhos e SHA-256 em `leiautes\raas_ad\LEIAME.txt` (na pasta do projeto, fora do repositório).
- O arquivo da AD usa o **mesmo cabeçalho `#RAS#` e o mesmo campo de controle** do psicossocial: a planilha manda somar procedimento + quantidade das linhas "16 e 5" e CNES + CNS das linhas "15 e 4". Um arquivo pode ter as duas atenções. O manifesto `raas.toml` ganhou os registros 04 (377 posições sem CR+LF) e 05 (114), instrumento SIGTAP `08` (RAAS AD), e o controle, a contagem de folhas (`cbc-lin`) e o total de ações (`RAA-001`) passaram a somar 15+04 e 16+05.
- Campos específicos da AD (conferidos com a planilha e com o Manual Operacional RAS v1.5): origem 01–05, destino 00–06 (alta clínica, encaminhamento AD1, internação...), CBO e CNS do executante obrigatórios, serviço 113, equipe (sequência e área) e CID principal da ação (opcional, cruza com o SIGTAP como `cid`). A data da ação precisa cair no mês do atendimento (manual); ainda não é regra do programa.
- **Risco declarado:** as linhas 04/05 vêm de uma planilha de 2013. O psicossocial ganhou campos depois (CPF, "sem CPF") e a AD pode ter ganhado também; o PDF atual não diz. Por isso os registros 04/05 têm `tamanho_nao_confirmado = true`: tamanho diferente vira advertência `LEI-010` (posições podem estar deslocadas), não erro. Nenhuma regra da AD foi provada: sem arquivo AD real e sem retorno do SIA. Para confirmar, a saída é um arquivo exportado pelo aplicativo RAAS 3 (instalador `RAAS3_SETUP_0300.exe`, 33 MB, em ftp://arpoador.datasus.gov.br/siasus/RAAS/; não baixado) com atendimentos de teste.
- **Psicossocial atualizado:** o PDF de agosto/2026 (publicado em 05/11/2026) acrescentou na linha 15 o campo `ras_pct_sem_cpf_rgc` (S/N) na posição 403; o reservado foi para 404–407 e a linha passou de 406 para 407. O manifesto adota 407 e aceita 406 como advertência (`tamanhos_observados`, versão anterior do PDF).
- Prova: 4 testes novos em `validate` (RAAS AD sintética correta sem achados, controle/total/domínio, tamanho diferente = advertência, cruzamento com o instrumento 08); 48 no crate. Linux apenas; não rodado em arquivo real nem no Windows.
- Falta: arquivo AD real; confirmar se a AD ganhou CPF/novos campos; regra da data da ação no mês do atendimento; classificação do serviço 113 contra o CNES.

## Conferência com SIGTAP + CNES nos arquivos reais (16/12/2026, Windows, só contagens)
BPA 202608 (13.902 linhas, 6,8 s): 0 erros, 17.670 advertências. CNE-002: 3.769 (tipo 03) + 7 (tipo 02); LEI-011 (prd-ine): 13.892; LEI-010: 1; SIG-006: 1.
APAC 202608 (109 linhas, 0,25 s): 0 erros; CNE-002 36 (100% das linhas 14), LEI-010 em 14, 13 e cabeçalho.
SIG-000..005, DVR-* e CNE-001 não dispararam. CNE-003 não rodou (CNES sem profissionais).
CNE-002: 69 de 146 procedimentos exigem serviço/habilitação que o CNES público da unidade não mostra, quase tudo o serviço 145 (laboratório clínico), típico de terceirizado. Segue NÃO confirmada: falta retorno oficial. LEI-011 virou informação. Divergência de folhas 119 × 32 segue sem explicação.
CLI: `conferir-remessa --dados <pasta>` agora acha `sigtap.db` na pasta e avisa quando não há banco SIGTAP.

## 5g — SIG-008, procedimentos incompatíveis na mesma APAC (16/12/2026)

- Fonte: `rl_procedimento_compativel` com `tp_compatibilidade = 2` ("Incompatível / Excludente", domínio oficial do SIGTAP; 1.477 pares em 202609, sempre entre instrumentos iguais: 06×06, 07×07, 03×03, 04×04). Os tipos 4 e 5 **não têm descrição oficial** e não são cobrados. Pares com linha em `rl_excecao_compatibilidade` (5 em 202609) **não são cobrados**: o SIGTAP não descreve a condição da exceção, então o programa não presume.
- Motor: as linhas com procedimento são agrupadas pelo número da APAC (os mesmos campos do `[vinculo]` do manifesto: corpo 14 e filhos 13). Para cada par de procedimentos diferentes na mesma APAC, o par é apontado se existir tipo 2 entre algum instrumento de um e algum do outro (instrumentos vêm do manifesto: 14 = 06; 13 = 06 e 07). A ocorrência fica na linha do segundo item. Só roda com o SIGTAP da mesma competência (`ReferenciaSigtap.incompativeis` e `excecoes`, lidos só para os procedimentos do arquivo).
- Advertência, **não confirmada**: sem rejeição real nem retorno oficial. Não vale para BPA (sem conceito de "documento").
- Prova: 1 teste sintético (mesma APAC aponta; APAC diferentes, mesmo código repetido e par com exceção não apontam). Windows, APAC real 202608 com `--dados`: 0 ocorrências, **mas a medição não informa nada**: o arquivo tem 36 APAC com 1 procedimento distinto cada (nenhuma com 2 ou mais), então o risco de falso alerta com APAC de vários procedimentos (ex.: medicamentos) segue sem medir.
- Falta: arquivo real com APAC de vários procedimentos; rejeição real para confirmar; entender a condição de `rl_excecao_compatibilidade`.

## 5h — SIG-015, quantidade acima da permitida no par principal → compatível (16/12/2026)

- Fonte: `rl_procedimento_compativel.qt_permitida`, descrita no leiaute oficial do SIGTAP ("Lay-out.xls") como "quantidade máxima possível de realização de um procedimento". Em 202609, `tp_compatibilidade` 1 tem limites de 1 a 1.080; 0 é a maioria (5.958 pares) e foi lido como "sem limite próprio" (inferência: o leiaute não diz). Só os tipos 1 e 3 (com descrição oficial) e só `qt_permitida > 0`, no sentido principal → compatível.
- Motor: dentro da APAC (mesmo número), o item sem campo de quantidade (corpo 14, procedimento principal) é o principal; cada linha 13 de outro procedimento é comparada, por linha, com o limite do par (instrumentos do manifesto). Várias linhas do mesmo código não são somadas (conservador).
- Advertência, **não confirmada**: sem rejeição real nem retorno oficial. Não vale para BPA nem AIH.
- Prova: teste sintético (sem limite, acima, no limite, sentido contrário). Windows, APAC real 202608 com `--dados`: 0 ocorrências; a medição **não informa nada**, pois cada APAC tem 1 procedimento distinto (a linha 13 repete o principal). Falso alerta com APAC de vários procedimentos segue sem medir.
- Falta: arquivo real com APAC de vários procedimentos; rejeição real; saber se o limite é por linha, por APAC ou por competência.


## Regras por atributo complementar (P3, 16/12/2026)
SIG-009 a SIG-014 e a dispensa de CBO pelo atributo 021 (não confirmadas). Estudo e atributos deixados de fora: [regras-por-atributo-sigtap.md](../fontes/regras-por-atributo-sigtap.md).

## 5g — CIHA, conferência estrutural (17/12/2026)

- Manifesto `crates/validate/leiautes/ciha.toml` a partir de `LayoutCIHA01.docx` v1.0.4.2 (DATASUS; a v1.0.4.0 tem os mesmos 36 campos e posições). Cabeçalho tipo `1` (15 posições: tipo, CNES, versão) e registro de dados de **390 posições** para os tipos 2 (internação), 3 (sem movimento), 4 (ambulatorial individualizado) e 5 (ambulatorial consolidado). Posições contíguas conferidas por teste contra o documento. A obrigatoriedade por tipo de linha é dado (`[[exigencia]]`), assim como os procedimentos de parto e as fontes de remuneração com regra de operadora.
- **O ZIP `SIA_SIH_CIHA_CIH_CADERNO_LAYOUT_ARQUIVO_TXT.ZIP` da pasta `leiautes\` não é da CIHA:** o `.doc` dentro é o caderno do SCNES (CFCES000, LFCES004...). O leiaute certo está em `dados_dev\estudo_fontes\web\ciha\`.
- Motor próprio (`crates/validate/src/ciha.rs`): o tipo de linha tem 1 caractere, o cabeçalho não tem competência, controle nem contagem, e a competência (`DT_CMPT`, MMAAAA) vem em cada linha. Reusa o manifesto TOML, o catálogo de regras e o relatório. Datas em DDMMAAAA e competência em MMAAAA (campo `formato` do manifesto).
- Regras novas `CIH-001` a `CIH-021` (todas **não confirmadas**), com origem no leiaute, no ManualCIHA01 (mensagens de erro do aplicativo, 04/2011) e nas Orientações Técnicas v4 (21/07/2011): remessa sem movimento, competência única por remessa, alta antes do atendimento, dias de UTI, competência × mês da alta, fonte de remuneração × operadora/beneficiário, nascidos × declarações, parto sem nascidos, CNS zerado, versão do aplicativo. Reaproveita `LEI-001/004/005/006/011`, `CAB-002`, `DVR-002` e `DVR-003`.
- `CLI conferir-remessa ciha` e a tela reconhecem a CIHA (tipo 1 e 7 dígitos; BPA, APAC e RAAS começam por `01`). A tela avisa que a CIHA só é conferida pela estrutura.
- **Sem amostra real de CIHA e sem retorno oficial:** provado só com linhas sintéticas (11 testes em validate, 1 em query, 1 na tela). Não testado no Windows pelo programa real.
- **Fora desta entrega:** cruzamento com SIGTAP (`PROC_REA` existe e é instrumento 02, 03 ou 06; CID e sexo) e com o CNES; domínio de `TP_FREMU` e `TP_ALTA` (o anexo I não veio no documento lido); regra de `DS_PROC` (código genérico) por não haver critério seguro; CNPJ alfanumérico em `CNPJ_OPER` já passa pelo DV, mas o leiaute diz "numérico". Para provar as regras: arquivo exportado pelo CIHA01 com atendimentos de teste e o retorno do aplicativo/DATASUS.
