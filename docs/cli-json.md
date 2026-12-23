# Saída JSON da linha de comando (esquema versionado)

Para rotinas do hospital (agendador de tarefas) conferirem arquivos antes do envio sem abrir a tela.

## Conferência pré-envio: `--formato json`

```
sigtap-aberto-cli conferir-remessa bpa|apac|raas|ciha <arquivo> --formato json [--saida RELATORIO.json]
sigtap-aberto-cli conferir-tiss <arquivo.xml> [--xsd ...] --formato json [--saida RELATORIO.json]
```

Sem `--saida`, o JSON sai na saída padrão; avisos ficam na saída de erro. Código de saída: 0 sem erros, 1 com erro de conferência.
`--formato texto` é o padrão. Qualquer outro valor é recusado com orientação.

Esquema `sigtap-aberto/conferencia/1` (campo `esquema`). Campos novos podem aparecer dentro da mesma versão; remover, renomear ou mudar o tipo de um campo muda o número da versão.

| Campo | Tipo | Significado |
|---|---|---|
| `esquema` | texto | `sigtap-aberto/conferencia/1` |
| `leiaute` | texto | leiaute conferido (ex.: `BPA`, `TISS (XML)`) |
| `competencia` | texto ou null | AAAAMM, quando identificada |
| `linhas` | inteiro | linhas lidas |
| `erros`, `advertencias`, `informacoes` | inteiro | ocorrências por severidade |
| `sem_erros` | booleano | `erros == 0` |
| `achados[]` | lista | um item por regra e campo |

Cada achado: `regra`, `severidade` (`erro`, `advertencia`, `informacao`), `estado` (`confirmada`, `nao_confirmada`), `titulo`, `orientacao`, `moterro`, `criticas[]`, `registro`, `campo`, `ocorrencias`, `exemplos[]` (até 5 números de linha) e `detalhe`.

Privacidade: só números de linha, nome e posição de campo e regra; nunca valor de campo nem dado de paciente.

## Reconstrução dos ZIPs: `conferir --formato json`

`sigtap-aberto-cli conferir <pasta de zips> --formato json [--saida ARQ.json]` imprime o esquema `sigtap-aberto/reconstrucao/1`: `zips`, `identicos`, `bytes_identicos`, `diferentes`, `sem_diferencas`, `segundos` e `tabelas_diferentes[]` (`tabela`, `competencia`). Só contagens e nomes de tabela do SIGTAP. Código de saída 1 se alguma tabela difere.

## Outros comandos que já são JSON

`faturamento-painel`, `unidade`, `producao-unidade` e as consultas (`ficha`, `buscar`, `mudou`...) imprimem JSON por padrão.

## Diagnóstico para o suporte

`sigtap-aberto-cli diagnostico [--saida ARQ.txt]` (e o botão "Copiar diagnóstico para o suporte" em Sobre) gera texto com versão, sistema, competências, tamanhos dos bancos e o fim de arquivos `.log` da pasta de dados. Antes de entregar, remove CPF, CNS, números longos (AIH/APAC), e-mails e caminhos de usuário, e recusa gerar se a limpeza não for garantida.

## Alertas por rotina: `rotina`

```
sigtap-aberto-cli rotina [--remessas bpa|apac|raas|ciha:PASTA]... [--formato texto|json] [--saida ARQ] [--dados PASTA]
```

Feito para o Agendador de Tarefas (veja `scripts/windows/agendar_rotina.ps1`). Cada rodada confere todos os arquivos das pastas informadas e lê os alertas do painel da unidade ativa; compara com a rodada anterior (`dados\rotina\estado.json`) e separa **novos**, **continuam** e **resolvidos**. Grava `dados\rotina\ultima.json` (esquema `sigtap-aberto/rotina/1`) e `dados\rotina\ALERTAS.txt`. Nada é enviado para fora da máquina.

Para cada arquivo BPA ou APAC com a competência do cabeçalho carregada, o JSON traz também `valores_das_remessas` (P103): `arquivo`, `tipo`, `competencia`, `total_ambulatorial` e `total_hospitalar` em centavos e `linhas_ignoradas`. Na remessa só o SA soma (`total_hospitalar` é sempre 0) e procedimento que o SIGTAP não admite no instrumento ou sem SA fica fora do total, e o secundário de uma APAC cujo principal tem a regra condicionada 0009 (regra 0009, em geral OCI) vale zero (Manual das OCIs, p. 11; ver a ajuda) e também fica fora, com o motivo em `fora_do_total` (ou `quantidade_sem_valor_regra_0009` quando só parte das unidades é secundária) (regra conferida na produção aprovada de MS, sem norma oficial; ver a ajuda). É a conta da tabela SIGTAP, sem teto, glosa nem incentivo; é informativo e não entra em "novos" nem no código de saída. Campo acrescentado ao esquema `/1` (quem lê pode ignorá-lo). Em APAC, `apac_sem_principal` (corpo 14 sem procedimento principal válido) e `apac_sem_corpo` (APAC com linhas 13 sem corpo 14) contam as APAC em que a regra dos secundários (0009) não pôde ser verificada, e `valores_das_remessas` traz a soma em `apac_nao_verificadas`; nelas o total pode estar acima do que a tabela paga (o principal nunca é deduzido das linhas 13). Para um arquivo só, use `valorizar-remessa`.

Código de saída: 0 sem aviso novo, 2 com aviso novo, 1 se a rodada falhou. A primeira rodada trata tudo como novo. Só erros e advertências de remessa entram; informação não avisa. O painel entra só com SIGTAP, unidade e produção carregados; sem eles a rodada diz em `notas` o que não leu. Privacidade: só nome do arquivo, regra, campo e contagens, como no relatório de conferência. Regras não confirmadas seguem marcadas como tal no texto do painel/relatório.

## conferir-lote (P114)

`conferir-lote bpa|apac|raas|ciha <arquivo|pasta>... [--formato json] [--saida ARQ]` confere vários arquivos de uma vez. Esquema `sigtap-aberto/lote/1`: `totais` (`arquivos`, `arquivos_sem_erros`, `arquivos_com_erros`, `arquivos_nao_lidos`, `erros`, `advertencias`, `informacoes`), `sem_erros`, `arquivos[]` (`arquivo` só com o nome, `erro_de_leitura`, `leiaute`, `competencia`, `linhas`, contagens por gravidade, `regras[]` com `regra`, `severidade`, `titulo`, `ocorrencias`) e `por_regra[]` (somando os arquivos: `regra`, `severidade`, `estado`, `titulo`, `orientacao`, `arquivos`, `ocorrencias`). Nunca traz valor do arquivo. Saída 1 se algum arquivo tem erro ou não pôde ser lido.

## impacto-remessa (P115)

`impacto-remessa bpa|apac <arquivo> [--competencia AAAAMM] [--formato json]`: esquema `sigtap-aberto/impacto/1` com `competencia_arquivo`, `competencia_nova`, `procedimentos`, `sem_mudanca`, `fora_da_tabela_do_arquivo[]`, `diferenca_total` (centavos, só SA, mesma regra do `valorizar-remessa`) e `impactados[]` (`codigo`, `nome`, `quantidade`, `situacao` = `mudou` ou `saiu_da_tabela`, `valor` com SA/SH/SP antes e depois e `diferenca_total`, `regras[]` com `tabela`, `tipo`, `chave` e `campos_alterados`, `regras_omitidas`). Informativo, sem regra nova e sem dado de paciente (códigos de procedimento e quantidades somadas).

## comparar-remessas (P108)

`comparar-remessas bpa|apac|raas|ciha <antes> <depois> [--formato json]` confere os dois arquivos e compara os achados por regra, registro e campo. Esquema `sigtap-aberto/comparacao/1`: `resolvidos`, `novos` e `persistem`, cada item com `regra`, `severidade`, `titulo`, `registro`, `campo`, `antes` e `depois` (contagem de ocorrências). Nunca traz valor do arquivo. Em BPA e APAC, com o SIGTAP das duas competências carregado, traz também `valor` (`competencia_antes`, `competencia_depois`, `total_antes`, `total_depois`, `diferenca` em centavos, linhas ignoradas e `competencias_diferentes`): a conta da tabela SIGTAP, sem teto, glosa nem incentivo; campo acrescentado ao esquema `/1`. Saída 1 se a correção criou erro novo; senão 0.

## valorizar-remessa em texto (P107)

`valorizar-remessa bpa|apac <arquivo> --formato texto` mostra os totais SA, SH+SP e por financiamento em reais. Sem `--formato texto` a saída segue JSON, como antes.

## Simulação e valor da remessa (`simular`, `valorizar-remessa`)

`Simulacao`: `modo` (`livre` no `simular`, com `total_ambulatorial` = SA e `total_hospitalar` = SH+SP em totais separados e sem soma única; `ambulatorial` no `valorizar-remessa`, só SA). `por_financiamento` é só o SA e `por_financiamento_hospitalar` é o SH+SP (financiamento sem valor não aparece; mudou: antes somava os três). Cada item traz `no_total_ambulatorial` (centavos que ele soma) e `fora_do_total` (motivo em texto, ou `null` se soma). Campos acrescentados; quem lê pode ignorá-los. Regra da remessa conferida na produção aprovada de MS, sem norma oficial localizada.

## Valores do SIGTAP separados (`ficha`, `buscar`, `mudou`, impacto de mudança de valor)

Nenhuma saída soma SA com SH + SP. `buscar` (itens): `valor_ambulatorial_centavos` (SA) e `valor_hospitalar_centavos` (SH + SP) substituem `valor_total_centavos`. No impacto de mudança de valor, cada item de `valores` e o total ganham `impacto_uf_anual_ambulatorial_centavos`, `impacto_uf_anual_hospitalar_centavos`, `impacto_unidade_anual_ambulatorial_centavos` e `impacto_unidade_anual_hospitalar_centavos`; `impacto_uf_anual_centavos` e `impacto_unidade_anual_centavos` continuam como soma das duas produções (SIA e SIH) só para ordenar.
