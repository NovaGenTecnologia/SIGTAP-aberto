# Referência do projeto (fatos técnicos, fontes, arquitetura e roteiro)

Leia só a seção do assunto. As instruções do projeto trazem apenas as regras de comportamento.
Se algo observado contradisser este arquivo, pare, diga o que viu e corrija este arquivo junto com o código.

## 1. Fontes e ordem de leitura
- Documento-mestre (Claude Docs): escopo, princípios, pacotes, funcionalidades, arquitetura e riscos. Seções: 1 Visão · 2 Quem usa + paridade UniSUS · 3 Dados validados · 4 Pacotes · 5 Funcionalidades · 6 Arquitetura (+ motor de validação) · 7 Roteiro · 8 Riscos (+ licença) · 9 Conferência pré-envio · 10 Apêndice.
- Evidência local em `D:\Projetos\Tabela SIGTAP`: `leiautes\` (documentos oficiais), `modelos\` (arquivos reais do hospital: AIH 202609, APAC 202608, BPA 202608; dados de paciente, só local), `TabelaUnificada_2026xx.zip` (202604–202609), `historico_zips\`, `amostras_antigas\`, `dados_dev\`. `sigtap\` e `release\` são código antigo, referência.
- Registrar etapa relevante no documento-mestre ou em `DIARIO_DO_PROJETO.md`.

## 2. SIGTAP
- Intervalos `vig_ini/vig_fim` sobre sequência de competências (225 = 202609). Idades em meses; 9999 = não se aplica.
- `tb_registro`: 01 BPA-C, 02 BPA-I, 03 AIH principal, 04 AIH especial, 05 AIH secundário, 06 APAC principal, 07 APAC secundário, 08 RAAS AD, 09 RAAS PSI, 10 e-SUS APS.
- `rl_procedimento_{ocupacao,cid,registro,servico,habilitacao,...}`; `tb_tuss` tem 5.766 vigentes em 202609, mas `rl_procedimento_tuss` vem vazia no ZIP de 202609.
- Chaves SIGTAP ↔ CNES ↔ SIA ↔ SIH batem em 99,9–100% nas amostras.

## 3. Fontes DATASUS
- `ftp.datasus.gov.br/dissemin/publicos/{CNES,SIASUS,SIHSUS}` (DBC = PKWare DCL); SIGTAP em `ftp2.datasus.gov.br/pub/sistemas/tup/downloads`; manuais SIHD em `ftp2.datasus.gov.br/public/sistemas/dsweb/SIHD/Manuais`; documentação SIA em `arpoador.datasus.gov.br/siasus/Documentos/{APAC,BPA,raas,sia}`; portal SIA só em `http://sia.datasus.gov.br`; SIHD em `http://www2.datasus.gov.br/SIHD/`; CNES em `https://cnes.datasus.gov.br/EstatisticasServlet?path=<ARQ>.ZIP`.
- O shell do dispositivo do cliente alcança o FTP do SIA e do DATASUS pelo Windows nativo; o contêiner em nuvem e a VM do dispositivo não. Portais bloqueados: navegador embutido.

## 4. Faturamento (leiautes oficiais conferidos com arquivos reais)
- BPA: cabeçalho 01 `#BPA#` de 130 posições; BPA-C tipo 02 (48); BPA-I tipo 03 (351; situação de rua desde 12/2024, "sem CPF" desde 07/2026). Controle = ((Σ procedimento + quantidade) mod 1111) + 1111. Reproduzido no arquivo real (1917).
- APAC: cabeçalho 01 `#APAC` de 138; tipos 14 (corpo, 533+), 13 (ações, 90–97), 06 (laudo), 07/08 etc. Controle = ((Σ proc + Σ qtd das linhas 13 + Σ nº das APAC) mod 1111) + 1111. Reproduzido (1714).
- AIH/SISAIH01: leiaute publicado (CMPT 09/2015) tem 1.800 bytes; o arquivo real do hospital tem 1.925 e não segue esse leiaute. AIH fora do escopo de conferência (decisão de 16/12/2026).
- RAAS, CIHA, CNES (Glossário de Críticas e Dicionário de Dados): estado no painel e em `docs/fases/`.

## 5. TUSS/TISS (ANS)
- Padrão de setembro/2026: Organizacional 202609, Conteúdo 202511, TUSS 202609, Segurança 202511, Comunicação 04.03.00 (monitoramento 01.06.00). XSD `tissV4_03_00`. Hash do epílogo = MD5 da concatenação do conteúdo das tags, ISO-8859-1, hexadecimal. CNPJ alfanumérico desde 01/07/2026.
- TUSS 22: 5.967 vigentes; 18: 3.595; 20: 45.355; 19: 1.518.454.
- Planilha ANS "Compatibilização TUSS × SIGTAP" é de 2017 (6.919 linhas); só 22,4% dos códigos SIGTAP ainda vigentes. Correlação é apoio, nunca verdade; mostrar grau de equivalência e data da fonte.

## 6. Arquitetura-alvo
- Crates: core, sources, packs, validate, download, query, unidade, guarda, cli, app (Tauri 2).
- Módulos obrigatórios: SIGTAP vigente + território. Opcionais por escopo: CNES, SIA, SIH, TUSS/TISS, regionalizações, vigilância.
- Motor de validação: manifesto de leiaute (campos, posições, tipos, obrigatoriedade por versão/competência) + regras (id, severidade, mensagem PT-BR, MOTERRO quando houver, condição). Regra nasce não confirmada; só muda com arquivo rejeitado real + retorno oficial. Datas de vigência de leiaute são dados do manifesto.

## 7. Roteiro
Fundação → download com cortesia e pacotes por escopo → cruzamentos de faturamento → conferência pré-envio (BPA/APAC, RAAS, CIHA, TISS XML) → TUSS/TISS → vigilância e empacotamento. O estado atual está no painel de tarefas.

## 8. Pendências conhecidas
Leiaute real da AIH; arquivos com rejeição real + retorno oficial; divergência de folhas no BPA (119 × 32); termos de uso da TUSS antes de empacotar; `rl_procedimento_tuss` vazia em 202609 (correlação só pela planilha de 2017, com avisos). Detalhe e estado no painel.
