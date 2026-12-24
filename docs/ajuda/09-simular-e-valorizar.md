# Simular a produção e ver quanto a tabela paga

Duas telas respondem "quanto vale isso na tabela SIGTAP". As duas fazem **só a conta da tabela**: não aplicam teto financeiro, glosa nem incentivo, e não dizem o que o SIA ou o SIH vão pagar.

## Simulador (menu lateral)

1. Escolha a competência no topo da tela.
2. Digite uma linha por procedimento: o código de 10 dígitos (com ou sem pontos), um espaço e a quantidade. Exemplo: `03.01.01.007-2 10`.
3. Clique em **Simular**.

Você vê o total de **SA** (ambulatorial) e o de **SH+SP** (hospitalar) **separados**: o programa não mostra uma soma única, porque o mesmo procedimento pode ter valor ambulatorial e hospitalar como alternativas (conferido na produção aprovada de MS, sem norma oficial localizada) e somar os dois infla o número. Há também a divisão por tipo de financiamento, também separada (SA de um lado, SH+SP do outro; financiamento sem valor não aparece). A planilha exportada da conferência de BPA/APAC traz o valor pela tabela e a lista dos procedimentos fora do total, com o motivo. Código sem vigência na competência fica **fora dos totais** e vem listado: confira o código ou troque a competência.

Quantidade acima do máximo e procedimentos incompatíveis aparecem como avisos com o selo **Regras não confirmadas**: use como pista para conferir, não como erro (veja [ler o relatório](04-ler-o-relatorio.md)).

Dá para **Imprimir** e **Exportar** (planilha). Na linha de comando: `sigtap-aberto-cli simular 0301010072:10 0301040168:3 --competencia 202609`.

## "Quanto a tabela paga", em Conferir arquivo

Ao conferir um BPA ou uma APAC, o relatório ganha o bloco **Quanto a tabela paga**: soma código × quantidade do arquivo pelos valores da competência do cabeçalho. Só entram código e quantidade; nada de paciente.

- Precisa do SIGTAP da competência do arquivo carregado (em **Dados**).
- BPA e APAC são ambulatoriais: entra **só o SA**, e só de procedimento que o SIGTAP admite no instrumento (BPA-C/BPA-I: registros 01 e 02; APAC: 06 e 07). O SH+SP não é somado.
- Procedimento que o SIGTAP não admite no instrumento (SIG-002), ou sem valor ambulatorial (SA = 0), fica **fora do total** e a tela diz o motivo, item a item.
- Itens sem vigência ficam fora da soma e são avisados.
- **Principal com a regra 0009, em APAC (em geral OCI, Oferta de Cuidados Integrados):** se o procedimento principal da APAC tem a regra condicionada **0009** na competência, os procedimentos secundários da **mesma APAC** valem zero e não somam; a tela mostra o motivo (ou, se só parte das unidades é secundária, um aviso com a quantidade). A regra vem do SIGTAP da competência, por APAC (um arquivo pode misturar APAC de OCI e comum) e só vale a partir da competência em que a regra existe. Conferida só na produção aprovada de MS (PAMS 202606 a 202610) e só com principais do grupo 09: dos 6.623 secundários de APAC com principal com a regra 0009, todos foram aprovados com valor zero. Dois principais do grupo 03 (acompanhamento multiprofissional em DRC pré-diálise) também têm a regra 0009 e a conta os trata igual, porque a regra vem da própria tabela; não apareceram com secundários nessa produção. Fonte para OCI: Manual das OCIs (PMAE), cópia em <https://www.cosemssc.org.br/wp-content/uploads/2024/08/4_Manual-PMAE-OCIs.pdf>, p. 11 (seção 4): "os procedimentos principais de OCI possuem a regra condicionada \"0009 - CONDICIONA AOS SECUNDÁRIOS A TEREM VALOR ZERADO\". Dessa forma, os procedimentos secundários de uma OCI terão valor zerado na APAC, sendo que o valor da APAC será conforme o valor do procedimento principal da OCI na Tabela de Procedimentos do SUS"; e p. 5: "há valor apenas no Serviço Ambulatorial, sendo este o valor total da OCI". A citação cobre só OCI: para as demais APACs a soma só pelo SA se apoia na produção de MS, e para os dois principais do grupo 03 a base é a própria tabela.
- Se uma APAC vem com o **procedimento principal em branco** (ou com linhas de procedimento sem o corpo da APAC), a regra 0009 não pode ser verificada nela: o programa **não deduz** o principal pelas linhas, mostra quantas APAC são e avisa que o total pode estar acima do que a tabela paga. A conferência já aponta o principal em branco como campo obrigatório vazio (LEI-005).
- Regra **conferida na produção aprovada de MS e de SP** (PAMS 202606 a 202610, só procedimentos com SA e SH+SP maiores que zero, sem complemento, incentivo nem incremento). MS: 99,7% dos 388.554 registros batem com o SA e nenhum bate com SA+SH+SP. SP (8.676.244 registros): 97,55% batem com o SA, mas 87,9% desses coincidem também com o SH ou com SA+SP, então o SP sozinho confirma menos que o MS; os 2,38% (206.751 registros) que batem com o SP e não com o SA **não são exceção**: neles o SP da tabela é R$ 0,00 e o aprovado também é zero (no arquivo aberto um a um, PASP2608b, 8.730 registros, todos são secundários de APAC com principal do grupo 09 e regra 0009; só 1 dos 23 arquivos de SP foi aberto assim, o resto se apoia na checagem geral). Os 79.001 secundários de SP com valor diferente do SA têm todos complemento ou incentivo na linha; a soma exata por componente foi feita só em MS. A regra dos secundários (aprovado zero quando o principal tem a 0009 ou o SA é zero) não teve erro em 4.851.487 de 4.851.487 casos. **Não há norma oficial localizada para somar só o SA.** Complementos e incentivos podem dar valor diferente: em MS, nos 15.243 secundários de APAC aprovados por outro valor, o aprovado foi exatamente a quantidade × SA mais os valores extras da linha de produção (incentivo em 14.967 e crédito em 276); esses extras vêm da produção, não da tabela, e o programa não os prevê. Não medido: outras UFs, SIH e quantidade aprovada zero.
- RAAS e CIHA não têm essa conta: o programa não sabe somar a produção delas com fonte oficial.
- Na linha de comando: `sigtap-aberto-cli valorizar-remessa bpa|apac ARQUIVO [--formato texto|json]`.

## O que já foi provado

Os totais do simulador e do bloco foram conferidos no Windows contra os ZIPs oficiais da 202609 com arquivos sintéticos. **Não** foram testados com remessa real do seu hospital nem com APAC real: compare com o seu sistema antes de confiar no número.
