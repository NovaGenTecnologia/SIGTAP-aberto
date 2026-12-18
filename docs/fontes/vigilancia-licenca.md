# Licença dos dados de vigilância (SIM, SINASC, SINAN)

Levantamento de 17/12/2026. **Não é parecer jurídico.** Complementa `vigilancia-sim-sinasc-sinan.md` (estudo da estrutura) e `licenca-dos-dados.md` (CNES).

## Veredito

**Atualização de 17/12/2026 (leitura no navegador do dispositivo):** o Portal de Dados Abertos do SUS (dadosabertos.saude.gov.br, CKAN) declara nos metadados **CC BY ("Creative Commons Atribuição", opendefinition.org/licenses/cc-by) para o SIM e para o SINASC**. Para o SINAN, **depende do agravo**: dengue, Zika e chikungunya declaram CC BY; hanseníase, peste, leptospirose, febre maculosa, hantavirose e mpox **não declaram licença** (campo vazio, `isopen: false`). O cuidado persiste: a página visível não mostra o campo de licença (traz só o texto-modelo "Texto destinado a exibição de informações relacionadas à licença de uso"); a licença só aparece no JSON embutido da página. Continua não sendo parecer jurídico.

Conclusão: SIM e SINASC estão cobertos por CC BY, que exige apenas atribuição e é compatível com o modelo adotado (baixar na máquina do usuário e agregar localmente). O módulo de vigilância pode seguir com SIM e SINASC. O SINAN fica **por agravo**: só entra o que declarar CC BY; o que não declara licença segue sob a base legal do Decreto 8.777/2016 abaixo, mas fica fora da v1 até confirmação. O "CC BY-ND 3.0" visto antes no rodapé do OpenDataSUS **não** apareceu nos metadados do portal de dados abertos do SUS: são sites diferentes; não usar.

| Conjunto | Página lida | Licença declarada |
|---|---|---|
| SIM | /dataset/sim | CC BY |
| SINASC | /dataset/sistema-de-informacao-sobre-nascidos-vivos-sinasc | CC BY |
| SINAN dengue, Zika, chikungunya | /dataset/arboviroses-* | CC BY |
| SINAN hanseníase, peste, leptospirose, febre maculosa, hantavirose, mpox | /dataset/sinan_*, /dataset/mpox | nenhuma (campo vazio) |
| Febre amarela (humanos e primatas), SRAG 2009-2012, 2013-2018 e 2019-2026 | /dataset/febre-amarela-*, /dataset/srag-* | CC BY |
| Painéis HIV/PrEP/PEP e módulos do Siasi (indígena) | vários | nenhuma (campo vazio); fora do escopo do módulo |
| Demais agravos do SINAN (o FTP tem 45) | o portal não os publica como conjunto, ou publica sem licença | sem licença declarada: ficam fora até haver fonte com licença |

Texto original do veredito de 17/12 pela manhã (antes da leitura no portal), mantido para histórico: a licença específica de SIM, SINASC e SINAN estava NÃO confirmada, sem página que a declarasse; havia base legal para manter o modelo, com atribuição.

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

1. FEITO em 17/12/2026 para SIM, SINASC e 10 conjuntos do SINAN (ver tabela acima). Varredura de 17/12/2026 por busca no portal achou os conjuntos da tabela acima; agravos que o portal não publica não têm licença lida.
2. Nenhum conjunto lido veio com CC BY-ND. Se algum vier, decidir (decisão do cliente) se a exportação de cubos fica ou sai.
3. Parecer jurídico geral já pendente no projeto (ver `licenca-dos-dados.md`).
4. Decreto 8.777/2006 citado numa leitura automática do PDA é provável erro de leitura (o decreto é de 2016); conferir no PDF se for citar.

Regra do módulo: SIM e SINASC podem entrar (CC BY, com atribuição); cada agravo do SINAN só entra depois de ter a licença lida e registrada aqui.

## SINAN: leitura por agravo (P38, 18/12/2026)
Lidos os metadados de 157 páginas do portal pelo navegador do dispositivo (a API CKAN devolve hoje a página do site, não JSON). Dos 45 agravos do FTP (`SINAN/DADOS/FINAIS`), **só dengue, chikungunya e zika têm conjunto no portal, os três com CC BY**. Para os outros 42 o portal não tem conjunto com licença declarada. Regra mantida: o módulo de vigilância só inclui agravo com licença lida; **a v1 do SINAN, se houver, cobre apenas dengue, chikungunya e zika**, com atribuição. Registro bruto (slug, licença e data da leitura de cada conjunto) em `_prova_p37\sinan_licencas.md` no PC do cliente, fora do repositório. Continua não sendo parecer jurídico.

