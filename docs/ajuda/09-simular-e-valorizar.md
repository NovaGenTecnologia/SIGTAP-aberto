# Simular a produção e ver quanto a tabela paga

Duas telas respondem "quanto vale isso na tabela SIGTAP". Fazem **só a conta da tabela**: sem teto financeiro, glosa nem incentivo.

## Simulador (menu lateral)

1. Escolha a competência no topo da tela.
2. Digite uma linha por procedimento: código e quantidade. Exemplo: `03.01.01.007-2 10`.
3. Clique em **Simular**.

Você vê o total de **SA** (ambulatorial) e o de **SH+SP** (hospitalar) **separados**, sem soma única, e a divisão por tipo de financiamento. Código sem vigência na competência fica **fora dos totais** e vem listado.

Quantidade acima do máximo e procedimentos incompatíveis aparecem com o selo **Regras não confirmadas**: use como pista, não como erro.

Dá para **Imprimir** e **Exportar** (planilha). Na linha de comando: `sigtap-aberto-cli simular 0301010072:10 0301040168:3 --competencia 202609`.

## "Quanto a tabela paga", em Conferir arquivo

Ao conferir um BPA ou uma APAC, o relatório ganha o bloco **Quanto a tabela paga**: soma código × quantidade do arquivo pelos valores da competência do cabeçalho. Só entram código e quantidade; nada de paciente.

- Precisa do SIGTAP da competência do arquivo carregado (em **Dados**).
- BPA e APAC são ambulatoriais: entra **só o SA**, e só de procedimento que o SIGTAP admite no instrumento (BPA-C/BPA-I: registros 01 e 02; APAC: 06 e 07). O SH+SP não é somado.
- Procedimento que o SIGTAP não admite no instrumento (SIG-002), ou sem valor ambulatorial (SA = 0), fica **fora do total** e a tela diz o motivo, item a item.
- **APAC com procedimento principal de regra 0009** (em geral OCI): os secundários da mesma APAC valem zero e não somam; a tela diz o motivo. A regra vem do SIGTAP da competência. Fonte para OCI: Manual das OCIs (PMAE), p. 5 e 11. Para as demais APAC, a base é a produção aprovada de MS.
- APAC com **procedimento principal em branco**: a regra 0009 não pode ser verificada. O programa não deduz o principal, mostra quantas APAC são e avisa que o total pode estar acima do que a tabela paga (LEI-005).
- Somar só o SA foi conferido na produção aprovada de MS (99,7% dos registros batem) e de SP (97,55%). **Não há norma oficial localizada.** Complemento e incentivo podem dar valor diferente; o programa não os prevê. Números e método em `docs/fontes`.
- RAAS e CIHA não têm essa conta: o programa não sabe somar a produção delas com fonte oficial.
- Na linha de comando: `sigtap-aberto-cli valorizar-remessa bpa|apac ARQUIVO [--formato texto|json]`.

## O que já foi provado

Os totais do simulador e do bloco foram conferidos no Windows contra os ZIPs oficiais da 202609 com arquivos sintéticos. **Não** foram testados com remessa real do seu hospital nem com APAC real: compare com o seu sistema antes de confiar no número.
