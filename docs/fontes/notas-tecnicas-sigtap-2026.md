# Notas técnicas e portarias do SIGTAP em 2026 (estudo P6, 16/12/2026)

## O que foi lido

| Fonte | Origem | Resultado |
|---|---|---|
| Nota Técnica nº 06/2026 - CGSI (25/05/2026, publicada 01/06/2026), competência **06/2026**, 9 páginas | Cópia hospedada em `info.saude.df.gov.br/wp-content/uploads/2026/08/nota_tecnica_cgsi_sigtap_2026_06.pdf` (52 KB; texto extraído do PDF, fontes padrão WinAnsi) | Lida inteira |
| Notas de outras competências de 2026 | Busca na internet (16/12/2026) | **Não achadas**: só a de 06/2026 apareceu. As competências 04, 05, 07, 08 e 09 seguem sem nota lida. O ZIP do SIGTAP continua a fonte da verdade; a nota é só o resumo oficial do que mudou |
| Portarias citadas pela nota | GM 11.397 (25/05/2026), SAES 4.104 (08/05/2026), SAES 4.056 (22/04/2026), SAES 4.146 (25/05/2026) | **Não lidas** (só os números e datas que a nota traz) |

## Conferência da nota contra o SIGTAP (ZIPs 202605 × 202606 locais)

Tudo que a nota diz sobre atributos, instrumentos, regras condicionadas, CID, habilitação e
compatibilidade **bate com o ZIP de 202606**. Exemplos medidos (só estrutura, sem paciente):

- Exames de laboratório (0202010279, 0202010473, 0202020380, 0301010315 etc.): em 202605 tinham o
  atributo **009** (Exige CPF/CNS); em 202606 trocam por **058** (Obrigatório CPF) e ganham a regra
  condicionada **0014** (financiamento MAC).
- 0202020134 (TTP) e 0202020142 (TAP), 0301010048 e 0301010315 ganham o instrumento **07** (APAC
  procedimento secundário) e o atributo **060** (Componente Complementar, Modalidade 3).
- **OCI** nova **09.02.01.007-7** (0902010077, "Gestão do pré-operatório"): instrumento 06, qtd
  máxima 1, atributos 043 e 058, regras 0009, 0011, 0013, 0014, 0015, CID principal Z018/Z488/Z489,
  habilitações 38.01 a 38.06 (38.06 = "Agora Tem Especialistas - Componente Ressarcimento ao SUS"),
  **21 compatíveis** (todos `tp_compatibilidade` 1), cada um com `qt_permitida` (1; a consulta
  médica 0301010072 tem **2**).
- Em todo o SIGTAP 202606, 2.002 de 12.167 pares de compatibilidade têm `qt_permitida` > 1.
- 8 procedimentos odontológicos de fluxo digital novos (03.07.04.018-6, 03.07.04.019-4 e 07.01.07.018-8
  a 025-0), FAEC, atributo 009, CBO 2232 / 318005 / 322410; vários com serviço/classificação 157-001.
- Revogado: 06.03.08.006-5 (daclizumabe). Novos CBO no teste rápido de dengue NS1 (0214010147).

## O que isso muda para as regras de conferência

1. **SIG-009 / SIG-010 (CPF/CNS).** A mudança de 009 para 058 nos exames e nas consultas
   especializadas explica o achado real de 16/12 (3 de 931 linhas do BPA-I com 0301010048 e 0401010058,
   com CNS e sem CPF): o achado é **coerente com a nota**, não falso alerta. Nada a mudar, mas a mensagem
   de SIG-010 pode citar "a partir de 06/2026" para exames e consultas da lista. Como o atributo vem da
   competência do arquivo, o motor já acompanha a vigência.
2. **Quantidade na compatibilidade (nova, SIG-015).** A nota lista "Qtd" por par principal × secundário
   (1, e 2 para a consulta médica). O SIGTAP traz o mesmo dado em `rl_procedimento_compativel.qt_permitida`.
   O SIG-008 só olha o tipo 2 (excludente); **ninguém confere ainda a quantidade da linha 13 contra
   `qt_permitida`**. Fonte oficial clara (nota + layout), regra nasce não confirmada. Vira item P8 do painel.
3. **Regras condicionadas de financiamento (0012, 0014, 0015, 0013).** Decidem o tipo de financiamento
   (MAC/FAEC) e compensação, não a aceitação do arquivo. O leiaute BPA/APAC não carrega tipo de
   financiamento, então **não viram regra de conferência**. Servem de **informação na ficha** (já exibida
   no painel de detalhes) e para explicar "apresentado × aprovado".
4. **Regra 0011 (secundários obrigatórios na APAC) e OCI.** A OCI condiciona o registro de procedimentos
   secundários na APAC conforme as compatibilidades; a nota não diz que algum é obrigatório. Sem critério
   oficial de obrigatoriedade, **não vira regra**.
5. **Habilitação 38.xx.** Já é o item "decisão: habilitações 38.xx como informativas" da Fase 4; a OCI
   reforça: a habilitação 38.06 é de ressarcimento, e o SIGTAP exige as seis. Segue decisão do cliente.
6. **Novo CBO / novos procedimentos.** Já cobertos por SIG-000..006 lendo o ZIP da competência; sem
   mudança de código. Vale um teste de regressão com o par 202605 → 202606 no "O que mudou" (o doc de
   comparação deve mostrar 009 → 058 nos laboratórios).
7. **Instrumento 07 em 0202020134 e semelhantes.** Passam a aceitar APAC secundário; SIG-003 (instrumento)
   acompanha o ZIP.

## Limites do estudo

- Uma única nota; as portarias não foram abertas; a cópia do DF não é a fonte primária (o Ministério
  publica a nota no site do DATASUS; o endereço não foi localizado hoje).
- O servidor da nuvem não alcança `info.saude.df.gov.br`; a leitura foi feita pelo navegador do
  computador do cliente e o PDF não foi guardado no repositório.
