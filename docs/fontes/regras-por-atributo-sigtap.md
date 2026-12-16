# Regras de conferência por atributo complementar do SIGTAP (estudo de 16/12/2026)

Fontes lidas: Manual Operacional do BPA, da APAC e do SIA v2 (listas de atributos
complementares), Manual do SIH (jan/2015) e `tb_detalhe` do ZIP do SIGTAP 202609
(`rl_procedimento_detalhe`, contagem de procedimentos vigentes por atributo).
Regra de ouro: só viram regra os atributos cuja aplicação está escrita num manual oficial ou
no próprio nome do atributo no `tb_detalhe`. Todas nascem **não confirmadas** (sem rejeição real).

| Atributo | Procs. 202609 | Fonte da aplicação | Decisão |
|---|---|---|---|
| 009 Exige CPF/CNS (no manual antigo, "Exige CNS") | 1.197 | Manual BPA (BPA-I) e `tb_detalhe` 202609 | **SIG-009**: nem CPF nem CNS informados |
| 058 Obrigatório CPF | 381 | `tb_detalhe` 202609 (nome) | **SIG-010**: CPF em branco/zerado |
| 048 Exige CID | 2 | `tb_detalhe` 202609 (nome) | **SIG-011**: nenhum campo CID preenchido |
| 012 Exige idade no BPA (Consolidado) | 11 | Manual BPA, BPA-C | **SIG-012**: idade em branco na linha BPA-C |
| 037 Exige CNPJ do Fornecedor | 7 | Manual APAC (CNPJ/Fornecedor) | **SIG-013**: `pap-cgc` em branco |
| 038 Exige Serviço/Classificação | 1 | nome do atributo; Manual BPA (Serv/Class) | **SIG-014**: serviço ou classificação em branco (BPA-I) |
| 021 Não Exige CBO | 56 | Manual BPA ("CBO torna-se opcional") | **Dispensa** o LEI-005 de CBO em branco naquela linha |
| 034 Não exige CPF/CNS | 6 | nome | Nenhuma regra (só dispensaria exigência que o leiaute já trata como opcional) |
| 026 Registro de Proc. Secundário Compatível | 1 | Manual SIH: "A não informação..." na AIH | Fora: AIH não é conferida; na APAC o manual não diz como aplicar |
| 022 Dados complementares da APAC, 017 OPM, 043 CID causas associadas (APAC linha 14) | 543 / 36 / 10 | Manual APAC descreve a tela, não o critério de rejeição | Fora: precisa de leiaute das linhas de dados complementares/OPM |
| 033 / 054 / 041 validade fixa de 3 / 2 / 12 competências | 2 / 10 / 0 | Manual APAC só diz "máximo de três meses"; calendário exato não descrito | Fora: falta regra exata de contagem |
| 006, 008, 013, 014, 029, 036, 042 e demais | — | Manuais citam o atributo, sem critério de conferência de arquivo | Fora |

Pendências: 009 "Exige CNS" virou "Exige CPF/CNS" no SIGTAP; o manual BPA ainda diz só CNS,
então a regra aceita CPF **ou** CNS. Prova forte exige arquivo com rejeição conhecida + retorno oficial.
