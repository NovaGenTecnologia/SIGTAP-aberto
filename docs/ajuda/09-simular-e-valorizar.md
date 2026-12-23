# Simular a produção e ver quanto a tabela paga

Duas telas respondem "quanto vale isso na tabela SIGTAP". As duas fazem **só a conta da tabela**: não aplicam teto financeiro, glosa nem incentivo, e não dizem o que o SIA ou o SIH vão pagar.

## Simulador (menu lateral)

1. Escolha a competência no topo da tela.
2. Digite uma linha por procedimento: o código de 10 dígitos (com ou sem pontos), um espaço e a quantidade. Exemplo: `03.01.01.007-2 10`.
3. Clique em **Simular**.

Você vê o total de **SA** (ambulatorial) e de **SH+SP** (hospitalar), o total geral e a divisão por tipo de financiamento. Código sem vigência na competência fica **fora dos totais** e vem listado: confira o código ou troque a competência.

Quantidade acima do máximo e procedimentos incompatíveis aparecem como avisos com o selo **Regras não confirmadas**: use como pista para conferir, não como erro (veja [ler o relatório](04-ler-o-relatorio.md)).

Dá para **Imprimir** e **Exportar** (planilha). Na linha de comando: `sigtap-aberto-cli simular 0301010072:10 0301040168:3 --competencia 202609`.

## "Quanto a tabela paga", em Conferir arquivo

Ao conferir um BPA ou uma APAC, o relatório ganha o bloco **Quanto a tabela paga**: soma código × quantidade do arquivo pelos valores da competência do cabeçalho. Só entram código e quantidade; nada de paciente.

- Precisa do SIGTAP da competência do arquivo carregado (em **Dados**).
- Itens sem vigência ficam fora da soma e são avisados.
- RAAS e CIHA não têm essa conta: o programa não sabe somar a produção delas com fonte oficial.
- Na linha de comando: `sigtap-aberto-cli valorizar-remessa bpa|apac ARQUIVO [--formato texto|json]`.

## O que já foi provado

Os totais do simulador e do bloco foram conferidos no Windows contra os ZIPs oficiais da 202609 com arquivos sintéticos. **Não** foram testados com remessa real do seu hospital nem com APAC real: compare com o seu sistema antes de confiar no número.
