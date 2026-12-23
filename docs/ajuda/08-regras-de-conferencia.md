# Regras da conferência

Lista de todas as regras que o programa aplica ao conferir um arquivo antes do envio. **Esta página é gerada do catálogo do programa** (`sigtap-aberto-cli regras`): não edite à mão.

Estado **não confirmada** quer dizer que a regra vem do leiaute ou do manual oficial, mas ainda não foi comparada com um arquivo realmente rejeitado e o retorno oficial. Use como alerta, não como sentença.

## Cabeçalho (CAB)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CAB-001 | erro | não confirmada | A primeira linha não é o cabeçalho do arquivo | Gere o arquivo de novo no sistema de origem: a primeira linha precisa ser o cabeçalho (#BPA#, #APAC ou #RAS#). | PDF do leiaute: cabeçalho é a linha 1 |
| CAB-002 | erro | não confirmada | Há mais de um cabeçalho no arquivo | Mantenha um único cabeçalho, na primeira linha. Remessas diferentes precisam de arquivos diferentes. | PDF do leiaute |
| CAB-003 | erro | não confirmada | A competência do cabeçalho é inválida | Informe a competência no formato AAAAMM, com mês de 01 a 12. | PDF do leiaute: formato AAAAMM |

## Leiaute (LEI)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| LEI-001 | erro | não confirmada | A linha não tem o tamanho do leiaute | Confira se o sistema de origem gera os campos com a largura oficial; uma linha mais curta ou mais longa desloca todos os campos seguintes. | PDF do leiaute: tamanho do registro |
| LEI-002 | erro | não confirmada | Tipo de linha desconhecido neste leiaute | Os dois primeiros caracteres da linha não são um tipo previsto no leiaute oficial. Verifique se o arquivo é mesmo desta remessa. | PDF do leiaute: indicadores de linha |
| LEI-003 | informação | não confirmada | Tipo de linha previsto no leiaute, mas ainda não conferido campo a campo | O programa reconhece este tipo de linha, porém ainda não confere os campos dela. Revise essas linhas no sistema de origem. | Cobertura desta versão do programa |
| LEI-004 | erro | não confirmada | Campo numérico com caracteres que não são dígitos | Campos numéricos aceitam só os algarismos de 0 a 9 (completar com zeros à esquerda; vazio só se o campo for opcional). | PDF do leiaute: formato NUM |
| LEI-005 | erro | não confirmada | Campo obrigatório em branco | Preencha o campo; o PDF do leiaute o marca como obrigatório. | PDF do leiaute: coluna obrigatório |
| LEI-006 | erro | não confirmada | Valor fora dos valores aceitos para o campo | Use apenas os valores previstos no leiaute para este campo. | PDF do leiaute: domínio do campo |
| LEI-007 | advertência | não confirmada | Campo preenchido antes da competência em que passou a valer | Este campo só existe a partir de uma competência posterior à do arquivo; deixe em branco ou confirme a competência. | PDF do leiaute: observação de vigência |
| LEI-008 | advertência | não confirmada | Linhas sem o fim de linha CR+LF do leiaute | O leiaute pede CR+LF ao fim de cada linha; gere o arquivo no padrão Windows (.TXT). | PDF do leiaute: campo de fim de linha |
| LEI-009 | erro | não confirmada | Data ou competência inválida no campo | Use datas reais no formato AAAAMMDD e competências no formato AAAAMM. | PDF do leiaute: formato de data |
| LEI-010 | advertência | não confirmada | Linha com tamanho diferente do leiaute, mas já visto em arquivo real ou de leiaute não confirmado | O tamanho difere do leiaute que o programa conhece (de um PDF vigente ou, na RAAS de atenção domiciliar, de uma planilha de 2013). As posições dos campos podem estar deslocadas; confirme com o retorno do DATASUS antes de enviar. | Arquivo real do hospital (CMPT 202608); RAAS.xls (2013) para as linhas 04 e 05 |
| LEI-011 | informação | não confirmada | Campo marcado como obrigatório no PDF, mas em branco como no arquivo real | O PDF marca o campo como obrigatório, porém sistemas em uso o enviam em branco. Verifique se o procedimento exige o dado. | PDF do leiaute x arquivo real do hospital |

## Controle (CTL)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CTL-001 | erro | não confirmada | O campo de controle do cabeçalho não confere com o cálculo | Gere o arquivo de novo no sistema de origem; o controle é a soma de procedimentos e quantidades (e número da APAC) módulo 1111, mais 1111. Não edite o arquivo à mão. | PDF do leiaute: observação do cálculo; reproduzido em arquivo real |
| CTL-002 | erro | não confirmada | O campo de controle está fora do intervalo 1111 a 2221 | O controle nunca pode ser menor que 1111 nem maior que 2221; regenere o arquivo. | PDF do leiaute: domínio [1111..2221] |

## Contagem (CNT)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CNT-001 | erro | não confirmada | A quantidade de linhas do cabeçalho não confere com o arquivo | O cabeçalho informa um total diferente do número de linhas gravadas; regenere o arquivo, sem apagar nem copiar linhas à mão. | PDF do leiaute; confirmado como contagem de linhas em arquivo real |

## Competência (CMP)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CMP-001 | advertência | não confirmada | Competência da linha diferente da competência do cabeçalho | Confira se a linha pertence a esta remessa; a competência do cabeçalho vale para o arquivo inteiro. | PDF do leiaute |

## Folhas (FOL)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| FOL-001 | erro | não confirmada | Número da folha fora do intervalo 001 a 999 | Folhas do BPA vão de 001 a 999. | PDF do leiaute: domínio da folha |
| FOL-002 | erro | não confirmada | Sequência da linha fora do intervalo permitido na folha | BPA-C aceita sequência de 01 a 20 por folha; BPA-I, de 01 a 99. | PDF do leiaute: domínio da sequência |

## Paciente (PAC)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| PAC-001 | erro | não confirmada | Paciente identificado por CPF e CNS ao mesmo tempo | Identifique o paciente por apenas um documento: ou o CPF ou o CNS. | PDF do leiaute: observação final do BPA |

## Dígito verificador (DVR)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| DVR-001 | advertência | não confirmada | CPF com dígito verificador inválido | Confira o CPF no cadastro do paciente; o programa recalcula os dois dígitos finais (módulo 11) e eles não batem. | Algoritmo do CPF (Receita Federal) |
| DVR-002 | advertência | não confirmada | CNS com dígito verificador inválido | Confira o Cartão Nacional de Saúde no cadastro; o número não passa na conferência do DATASUS (definitivo 1/2 por PIS, provisório 7/8/9 por soma módulo 11). | Algoritmo do CNS (DATASUS) |
| DVR-003 | advertência | não confirmada | CNPJ com dígito verificador inválido (ou caractere fora de 0-9 e A-Z) | Confira o CNPJ no cadastro da empresa. Desde 01/07/2026 o CNPJ pode ter letras maiúsculas nas 12 primeiras posições; os dois últimos caracteres são sempre números e são recalculados (módulo 11). | Manual de cálculo do DV do CNPJ alfanumérico (Receita Federal) |

## APAC (APA)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| APA-001 | erro | não confirmada | Linha de APAC sem o corpo (tipo 14) com o mesmo número | Toda linha 13 ou 06 precisa de um corpo 14 com o mesmo número de APAC; confira se o corpo foi gravado. | PDF do leiaute: parte variável e ações pelo número da APAC |
| APA-002 | advertência | não confirmada | APAC sem nenhuma linha de procedimento (tipo 13) | Uma APAC precisa de ao menos um procedimento para ser cobrada; confira se as linhas 13 foram gravadas. | PDF do leiaute: registro de procedimentos |

## RAAS (RAA)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| RAA-001 | advertência | não confirmada | O total de ações das folhas não bate com as linhas de ação (tipos 16 e 05) | Cada folha (linhas 15 e 04) informa quantas ações tem; a soma desses totais deve ser igual ao número de linhas de ação (16 e 05) do arquivo. Confira se alguma ação foi perdida ou duplicada na exportação. | PDF do leiaute RAAS: ras_total_acoes (não confirmada; sem arquivo real) |

## Cruzamento com o SIGTAP (SIG)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| SIG-000 | informação | não confirmada | Cruzamento com o SIGTAP não feito | Carregue a competência do arquivo em Módulos e dados (SIGTAP) e confira de novo; sem ela, o programa só confere o leiaute. | Cobertura desta versão do programa |
| SIG-001 | erro | não confirmada | Procedimento inexistente ou não vigente no SIGTAP da competência | Confira o código do procedimento e a competência do arquivo; o procedimento não consta como vigente na Tabela de Procedimentos desse mês. | SIGTAP: tb_procedimento vigente na competência |
| SIG-002 | erro | não confirmada | Procedimento não admitido neste instrumento de registro | O SIGTAP não lista este instrumento de registro (BPA-C, BPA-I, APAC) para o procedimento; registre-o pelo instrumento correto. | SIGTAP: rl_procedimento_registro |
| SIG-003 | advertência | não confirmada | CBO do profissional não habilitado para o procedimento | O SIGTAP restringe o procedimento a algumas ocupações e o CBO informado não está entre elas; confira o profissional executante. | SIGTAP: rl_procedimento_ocupacao |
| SIG-004 | advertência | não confirmada | CID não previsto para o procedimento | O SIGTAP restringe o procedimento a alguns CID e o informado não está entre eles; confira o diagnóstico lançado. | SIGTAP: rl_procedimento_cid |
| SIG-005 | advertência | não confirmada | Sexo do paciente incompatível com o procedimento | O SIGTAP prevê o procedimento só para o outro sexo; confira o cadastro do paciente e o procedimento. | SIGTAP: tb_procedimento.tp_sexo |
| SIG-006 | advertência | não confirmada | Idade do paciente fora da faixa do procedimento | A idade (calculada pela data de nascimento no fim da competência, ou a informada) está fora do mínimo e do máximo do SIGTAP; confira o cadastro e o procedimento. | SIGTAP: tb_procedimento.vl_idade_minima e vl_idade_maxima (em meses) |
| SIG-007 | advertência | não confirmada | Quantidade acima do máximo de execução do procedimento | O SIGTAP limita a quantidade máxima por execução deste procedimento e a linha informa mais que isso; confira a quantidade lançada ou divida a produção conforme a regra do procedimento. | SIGTAP: tb_procedimento.qt_maxima_execucao (9999 = sem limite). Não confirmada: sem rejeição real; não vale para BPA-C |
| SIG-008 | advertência | não confirmada | Procedimentos incompatíveis na mesma APAC | O SIGTAP marca este par de procedimentos da mesma APAC como incompatível (excludente); confira se os dois precisam mesmo ser cobrados juntos nesta APAC. | SIGTAP: rl_procedimento_compativel.tp_compatibilidade = 2, salvo par com exceção em rl_excecao_compatibilidade. Não confirmada: sem rejeição real; tipos 4 e 5 não têm descrição oficial e não são cobrados |
| SIG-015 | advertência | não confirmada | Quantidade acima da permitida para o procedimento compatível | O SIGTAP limita a quantidade deste procedimento quando ele é lançado junto com o procedimento principal da APAC e a linha informa mais que isso; confira a quantidade lançada. | SIGTAP: rl_procedimento_compativel.qt_permitida (quantidade máxima possível de realização; 0 = sem limite próprio), só tipos 1 e 3, no sentido principal → compatível, por linha. Não confirmada: sem rejeição real; não vale para BPA |
| SIG-009 | advertência | não confirmada | Procedimento exige CPF ou CNS do paciente e nenhum foi informado | O SIGTAP marca o procedimento com o atributo 009 (Exige CPF/CNS); informe o CPF ou o CNS do paciente (um dos dois, nunca os dois). | SIGTAP: atributo complementar 009 (rl_procedimento_detalhe); Manual Operacional do BPA e do SIA. Não confirmada: sem rejeição real |
| SIG-010 | advertência | não confirmada | Procedimento exige CPF do paciente e ele não foi informado | O SIGTAP marca o procedimento com o atributo 058 (Obrigatório CPF); informe o CPF do paciente. | SIGTAP: atributo complementar 058 (rl_procedimento_detalhe). Não confirmada: sem rejeição real |
| SIG-011 | advertência | não confirmada | Procedimento exige CID e nenhum foi informado | O SIGTAP marca o procedimento com o atributo 048 (Exige CID); informe o diagnóstico. | SIGTAP: atributo complementar 048 (rl_procedimento_detalhe). Não confirmada: sem rejeição real |
| SIG-012 | advertência | não confirmada | Procedimento exige a idade no BPA consolidado e ela não foi informada | O SIGTAP marca o procedimento com o atributo 012 (Exige idade no BPA Consolidado); informe a idade da linha de consolidado. | SIGTAP: atributo 012 (rl_procedimento_detalhe); Manual Operacional do BPA, item BPA-C. Não confirmada: sem rejeição real |
| SIG-013 | advertência | não confirmada | Procedimento exige o CNPJ do fornecedor e ele não foi informado | O SIGTAP marca o procedimento com o atributo 037 (Exige CNPJ do Fornecedor); informe o CNPJ do fornecedor do material. | SIGTAP: atributo 037 (rl_procedimento_detalhe); Manual Operacional da APAC. Não confirmada: sem rejeição real |
| SIG-014 | advertência | não confirmada | Procedimento exige serviço/classificação e eles não foram informados | O SIGTAP marca o procedimento com o atributo 038 (Exige Serviço/Classificação); informe o serviço e a classificação do estabelecimento. | SIGTAP: atributo 038 (rl_procedimento_detalhe). Não confirmada: sem rejeição real |

## Cruzamento com o CNES (CNE)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CNE-000 | informação | não confirmada | Cruzamento com o CNES não feito | Importe o CNES da UF do estabelecimento em Módulos e dados (CNES) e confira de novo; sem ele, o programa não cruza unidade, habilitação e CBO. | Cobertura desta versão do programa |
| CNE-001 | advertência | não confirmada | CNES do arquivo não consta no CNES carregado | O estabelecimento não aparece no cadastro do CNES importado; confira o código do CNES e se o CNES da UF certa foi importado. | CNES: cnes_st (estabelecimentos) |
| CNE-002 | advertência | não confirmada | Unidade sem a habilitação ou o serviço que o procedimento exige | O SIGTAP exige habilitação ou serviço/classificação que o CNES não mostra para a unidade na competência; confira o cadastro no CNES antes de enviar. | SIGTAP × CNES: habilitação e serviço/classificação (regra de aptidão não confirmada) |
| CNE-003 | advertência | não confirmada | CBO sem profissional cadastrado na unidade | Nenhum profissional da unidade consta no CNES com o CBO informado; confira o CBO lançado e o cadastro dos profissionais no CNES. | CNES: cnes_pf (profissionais por unidade) |

## Histórico de produção da unidade (PRO)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| PRO-000 | informação | não confirmada | Histórico de produção da unidade ausente ou insuficiente: procedimento novo não checado | O programa só avisa quando a unidade tem produção do SIA nos meses carregados. Carregue em Módulos e dados a produção (SIA) da UF dos 12 meses anteriores à competência do arquivo; para unidade nova, nada a corrigir. | Produção SIA carregada (prod_amb). Informação, não confirmada; não conta como erro nem advertência |
| PRO-001 | informação | não confirmada | Procedimento sem produção da unidade nos meses consultados | A unidade não aparece produzindo este procedimento no SIA carregado, nos meses indicados antes da competência do arquivo. Pode ser procedimento novo para a unidade (nada a corrigir) ou código digitado errado que existe no SIGTAP; confira. O texto diz quantos meses foram consultados. | Produção SIA carregada (prod_amb, só o que o SIA aprovou). Informação, não confirmada; não conta como erro nem advertência; não muda o código de saída |

## CIHA (CIH)

| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |
|---|---|---|---|---|---|
| CIH-001 | erro | não confirmada | A primeira linha não é o cabeçalho da CIHA | A primeira linha do arquivo CIHA precisa ser o cabeçalho (tipo 1: CNES do hospital e versão do aplicativo). Gere o arquivo de novo pela opção de exportação do CIHA01 ou pelo sistema do hospital. | LayoutCIHA01 v1.0.4.2: linha de header |
| CIH-002 | erro | não confirmada | Tipo de linha desconhecido na CIHA | O primeiro caractere da linha precisa ser 2 (internação), 3 (sem movimento), 4 (ambulatorial individualizado) ou 5 (ambulatorial consolidado). Verifique se o arquivo é mesmo uma remessa CIHA. | LayoutCIHA01 v1.0.4.2: campo TIPO_REG |
| CIH-003 | erro | não confirmada | Remessa marcada como sem movimento (tipo 3) traz também atendimentos | Remessa sem movimento leva só o cabeçalho e uma linha tipo 3. Se houve atendimentos, remova a linha tipo 3; se não houve, remova os atendimentos. | LayoutCIHA01 v1.0.4.2: TIPO_REG = 3 |
| CIH-004 | advertência | não confirmada | Linha tipo 3 (sem movimento) com outros campos preenchidos | Na remessa sem movimento a linha de dados leva somente o tipo 3; deixe o restante em branco. | LayoutCIHA01 v1.0.4.2: TIPO_REG = 3 |
| CIH-005 | advertência | não confirmada | Remessa CIHA sem nenhuma linha de dados | Só o cabeçalho foi encontrado. Para uma competência sem atendimentos, a remessa leva o cabeçalho e uma linha tipo 3 (sem movimento). | LayoutCIHA01 v1.0.4.2: remessa sem movimento |
| CIH-006 | erro | não confirmada | Linhas de competências diferentes na mesma remessa | Cada remessa da CIHA contém somente atendimentos de uma competência (mês e ano da alta). Gere uma remessa para cada competência. | Orientações Técnicas CIHA v4, item 3 |
| CIH-007 | erro | não confirmada | Data da alta anterior à data do atendimento | Corrija as datas da internação: a alta não pode ser anterior à entrada. | ManualCIHA01: mensagem "Data de Saída não pode ser menor que Data da Internação" |
| CIH-008 | advertência | não confirmada | Competência diferente do mês da alta (internação) ou do atendimento (ambulatorial) | A competência é o mês e ano da alta. Confira a data da alta ou do atendimento e a competência da linha. | LayoutCIHA01 v1.0.4.2: DT_CMPT |
| CIH-009 | erro | não confirmada | Dias de UTI maiores que os dias da internação | Corrija os dias de UTI ou as datas da internação. | ManualCIHA01: mensagem "Total de dias de UTI está maior que o total de dias de internação" |
| CIH-010 | erro | não confirmada | Fonte de remuneração convênio sem registro ANS nem CNPJ da operadora | Para fonte de remuneração 1 (convênio), informe o registro ANS ou o CNPJ da operadora. | ManualCIHA01: "Registro ANS ou CNPJ Obrigatórios para Fonte de Remuneração igual a 1" |
| CIH-011 | erro | não confirmada | Fonte de remuneração convênio sem código do beneficiário | Para fonte de remuneração 1 (convênio), informe o código do beneficiário na operadora. | ManualCIHA01: "Cód. Beneficiário Obrigatório para Fonte Remuneração igual a 1" |
| CIH-012 | erro | não confirmada | Fonte de remuneração 6 ou 9 sem CNPJ da operadora | Informe o CNPJ da operadora ou do responsável pela internação. | ManualCIHA01: "CNPJ Obrigatório para Fonte Remuneração igual a 6 ou 9" |
| CIH-013 | advertência | não confirmada | Dados de operadora ou beneficiário em fonte de remuneração que não os usa | Registro ANS, CNPJ da operadora e código do beneficiário só valem para as fontes que os exigem (1, 6 e 9). Confira a fonte de remuneração ou apague o campo. | ManualCIHA01: "Fonte de Remuneração incompatível com dados da operadora preenchidos" |
| CIH-014 | erro | não confirmada | Número de nascidos não confere com as declarações de nascido | Informe uma declaração de nascido para cada nascido (até 5; natimorto leva 99999999999) e deixe as declarações em branco quando o número de nascidos for zero. | ManualCIHA01: mensagens de Número de Nascidos / Doc. Nasc. |
| CIH-015 | erro | não confirmada | Procedimento de parto sem número de nascidos | Para procedimento de parto (0310010039, 0310010047, 0411010026, 0411010034, 0411010042) informe o número de nascidos. | ManualCIHA01: mensagem de erro de parto |
| CIH-016 | erro | não confirmada | CNS preenchido só com zeros | O CNS é opcional, mas, se informado, precisa ser um número diferente de zero. Deixe em branco quando não houver. | ManualCIHA01: "CNS deve estar em branco ou ser um número diferente de zero" |
| CIH-017 | advertência | não confirmada | Quantidade de atendimentos igual a zero | Informe a quantidade realizada (internação leva 1). | LayoutCIHA01 v1.0.4.2: QTD_ATENDIMENTO |
| CIH-018 | informação | não confirmada | Modalidade do atendimento diferente da esperada para o tipo de linha | Linha tipo 2 (internação) costuma levar modalidade 02 e tipo 4 (ambulatorial) modalidade 01. Confira se a modalidade está certa. | Orientações Técnicas CIHA v4, item 4 |
| CIH-020 | informação | não confirmada | Versão do aplicativo do cabeçalho desconhecida para o programa | O programa conhece o leiaute das versões 1.0.4.0 e 1.0.4.2 do CIHA01. Em outra versão as posições podem ter mudado; confirme no leiaute que acompanha a sua versão. | LayoutCIHA01 v1.0.4.0 e v1.0.4.2 |
| CIH-021 | erro | não confirmada | Data ou competência inválida na CIHA | Use datas reais no formato DDMMAAAA e a competência no formato MMAAAA. | LayoutCIHA01 v1.0.4.2: formatos de data |

