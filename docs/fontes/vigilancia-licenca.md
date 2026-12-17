# Licença dos dados de vigilância (SIM, SINASC, SINAN)

Levantamento de 17/12/2026. **Não é parecer jurídico.** Complementa `vigilancia-sim-sinasc-sinan.md` (estudo da estrutura) e `licenca-dos-dados.md` (CNES).

## Veredito

**A licença específica de SIM, SINASC e SINAN continua NÃO confirmada.** Nenhuma página lida declara licença para esses conjuntos. Há, porém, base legal suficiente para manter o modelo já adotado (baixar da fonte oficial na máquina do usuário e derivar localmente), com atribuição.

## O que foi lido (e o que não foi)

| Fonte | Resultado |
|---|---|
| Decreto 8.777/2016 (planalto.gov.br), art. 2º, III | Define dados abertos como "disponibilizados sob licença aberta que permita sua livre utilização, consumo ou cruzamento", "limitando-se a creditar a autoria ou a fonte". Art. 3º, IV: "permissão irrestrita de reuso das bases de dados publicadas em formato aberto". Art. 4º (redação do Decreto 9.903/2019): dados do Executivo federal são "de livre utilização pelos Poderes Públicos e pela sociedade". O decreto não nomeia licença. |
| Plano de Dados Abertos do MS 2024-2026 (PDF) | Cita a LAI (Lei 12.527/2011) e o Decreto 8.777/2016; SIM e SINASC/SINAN aparecem só como bases do inventário. Compromete-se a explicitar licenças no portal ("pode ser utilizada, reutilizada e redistribuída, desde que mantida a mesma licença e a necessidade de citação da fonte"): intenção, não licença. A licença do próprio PDF (documento, não dados) é Creative Commons Atribuição-NãoComercial-CompartilhaIgual 4.0. |
| Página de mortalidade do MS (gov.br/saude, transparência ativa) | Texto literal: rodapé "Todos os direitos reservados"; sem menção a licença de dados. Diz que os dados anonimizados saem "na plataforma de dados abertos do DataSUS" e que o menor nível público é o município. Uma leitura automática sugeriu rodapé CC BY-ND 3.0, em conflito com o texto literal: **não usar sem conferir no HTML**. |
| OpenDataSUS (opendatasus.saude.gov.br), páginas dos conjuntos | **Não carregaram** (a nuvem e a ferramenta de leitura são bloqueadas pelo robots/proxy). É aí que a licença por conjunto deve aparecer. |
| dados.gov.br, conjuntos SIM/SINASC/SINAN | Host bloqueado na nuvem; **não lido**. |
| FTP `dissemin/publicos` | Sem arquivo de licença (já registrado no estudo). |

## Compatibilidade com um programa AGPL-3.0

- **Dado e código são regimes diferentes.** A AGPL cobre o código do programa. Os dados não entram no repositório nem em instalador: cada máquina baixa da fonte e processa localmente. Não há redistribuição de dado pelo projeto, então nem "SemDerivações" (ND) nem "Atribuição" (BY) se aplicam ao repositório.
- **Atribuição** é a única condição comum a todas as variantes plausíveis (Decreto 8.777, CC BY, CC BY-ND): toda tela e relatório do módulo cita "Fonte: Ministério da Saúde/DATASUS (SIM/SINASC/SINAN)" e a data do dado.
- **Agregar localmente (cubos)** é uso do dado, não republicação, e o resultado fica na máquina do usuário. Se a licença de algum conjunto for ND, o risco só existiria se o projeto distribuísse o cubo ou permitisse exportá-lo como se fosse a base oficial; por isso a exportação de cubos deve trazer a atribuição e a nota "elaborado a partir de dados do DATASUS", sem apresentar o resultado como dado oficial.
- **Não mudar o modelo**: nenhum pacote pronto de vigilância distribuído pelo projeto (igual ao CNES, SIA, SIH e TUSS).

## Pendências para fechar de vez

1. Abrir no navegador do dispositivo as páginas OpenDataSUS/dados.gov.br de SIM, SINASC e SINAN e copiar o campo "Licença" literal de cada uma (a nuvem não alcança; usar Remote Control ou o navegador embutido).
2. Se algum conjunto vier com CC BY-ND, decidir (decisão do cliente) se a exportação de cubos fica ou sai.
3. Parecer jurídico geral já pendente no projeto (ver `licenca-dos-dados.md`).
4. Decreto 8.777/2006 citado numa leitura automática do PDA é provável erro de leitura (o decreto é de 2016); conferir no PDF se for citar.

Regra do módulo até lá: **o módulo de vigilância não entra em release enquanto o item 1 não estiver feito.**
