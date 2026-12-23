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

## Outros comandos que já são JSON

`faturamento-painel`, `unidade`, `producao-unidade` e as consultas (`ficha`, `buscar`, `mudou`...) imprimem JSON por padrão.

## Diagnóstico para o suporte

`sigtap-aberto-cli diagnostico [--saida ARQ.txt]` (e o botão "Copiar diagnóstico para o suporte" em Sobre) gera texto com versão, sistema, competências, tamanhos dos bancos e o fim de arquivos `.log` da pasta de dados. Antes de entregar, remove CPF, CNS, números longos (AIH/APAC), e-mails e caminhos de usuário, e recusa gerar se a limpeza não for garantida.
