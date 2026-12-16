# Fase 7: vigilância, empacotamento e release (detalhamento, 16/12/2026)

Estado de partida: v0.3.5 publicada (16/12/2026), conferência BPA/APAC/RAAS/TISS e correlação TUSS feitas, todas as
regras de conferência **não confirmadas**. A Fase 7 não deve começar antes de fechar as provas no Windows
da Onda 1 (Q19, primeira execução).

## 7a. Validação do pacote portátil (obrigatória, antes de qualquer outro item)
- Windows 11 limpo (ou VM), pasta vazia, sem administrador: baixar o obrigatório, abrir, fechar no meio, reabrir
  (relatório `_prova_primeira_execucao_relatorio` já cobre parte). Falta: rede caída induzida, "Escolher pasta",
  reuso dos arquivos após fechar no meio, Windows em outra máquina e ARM64.
- Aviso do SmartScreen sem assinatura: documentar no lançamento; decidir assinatura de código (**decisão do
  cliente**, tem custo).
- Teste de "nada fora da pasta" automatizado no `provar_tudo.ps1` (registro, APPDATA, TEMP).

## 7b. Release público
- Já existe workflow de lançamento (Windows x64/arm64, Linux AppImage, macOS universal, SHA256SUMS).
- Falta: notas de lançamento padronizadas (`docs/lancamentos/vX.Y.Z.md`), checklist de "dado oficial ou de paciente
  não entrou no pacote" (guarda já existe), verificação de licenças (`cargo deny`) no release, macOS testado num Mac real.
- Publicar release **só com aval do cliente** (regra 15c).

## 7c. Contribuições de fora e CLA
- Ver revisão do CLA abaixo. Enquanto não houver revisão jurídica e o robô de aceite, contribuições de código de
  terceiros seguem não aceitas.

## 7d. Módulos de vigilância e extras (cada um só entra com leiaute/fonte oficial lidos)
| Módulo | Fonte | Situação do estudo |
|---|---|---|
| Equipes de atenção primária (EP, EQUIPE.dbf, MOTDESAT.cnv) | CNES | Estudada; fora do foco hospitalar |
| Banco de Preços em Saúde (BPS) | API economia da saúde | Exige CATMAT; sem tabela CATMAT × SIGTAP; só com ligação do usuário |
| CIHA | Leiaute LayoutCIHA01 v1.0.4.2 (2014) | Leiaute achado; sem amostra |
| RAAS AD (leiaute 2013) | RAAS3_SETUP | Prova com exportação do RAAS 3 pendente |
| Vigilância epidemiológica (SINAN/SIM/SINASC) | DATASUS | **Sem estudo**: nenhum leiaute lido. Primeiro passo é estudo, não código |

## 7e. Encerramento
- Documento-mestre e DIARIO_DO_PROJETO.md atualizados; painel sem itens "andamento"; licenças e avisos de dados conferidos.

## Revisão do CLA 1.0 (leitura de 16/12/2026; não substitui parecer jurídico)
1. **Conflito possível com o princípio do cliente.** A cláusula 5 permite licenciar contribuições também sob
   "licenças comerciais ou proprietárias"; o compromisso de abertura cobre só o "código-fonte público do Projeto".
   O princípio é "o que é público tem que permanecer público". **Decisão do cliente**: manter o dual-licensing
   (recomendação: manter, mas dizer no CLA que o código já publicado sob AGPL permanece disponível) ou retirar o
   trecho comercial/proprietário.
2. **Foro** (cláusula 13): "comarca da sede do Mantenedor" sem cidade; indicar a comarca.
3. **Robô de aceite** (cláusula 14): hoje inexistente e o CONTRIBUTING já avisa; opções: CLA Assistant ou Action no
   repositório que grava o aceite em arquivo. Sem robô, "enquanto o aceite não estiver registrado, o PR não é analisado" fica manual.
4. **LGPD** (cláusula 11): registro público do aceite com e-mail dos commits; avaliar se publicar o e-mail é necessário
   (basta usuário do GitHub e hash do commit).
5. **IA** (8.7): o projeto é desenvolvido com apoio de IA e commits trazem coautoria; alinhar texto com essa prática.
6. **Revisão jurídica** (CONTRIBUTING): segue pendente; nada aqui a substitui.
