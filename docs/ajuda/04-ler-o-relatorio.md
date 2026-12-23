# Ler o relatório de achados

O relatório lista cada achado com **arquivo, linha, campo e regra**, uma explicação em português e **o que fazer**. Ele nunca mostra o conteúdo de um campo nem dado de paciente.

## Gravidades

| Gravidade | O que significa | O que fazer |
|---|---|---|
| **Erro** | O arquivo está fora do leiaute ou inconsistente. | Corrija no sistema de gestão e gere o arquivo de novo antes de enviar. |
| **Advertência** | Algo suspeito: pode virar rejeição ou glosa. | Revise o caso; se estiver certo, pode seguir. |
| **Informação** | Observação sem risco previsto. | Só leia. |

Use **Mostrar** (Todas, Só erros, Só advertências, Só informações) para filtrar. Mensagem "Nenhum erro pelas regras desta versão" não significa arquivo aprovado: advertências ainda merecem revisão.

## "Regra não confirmada"

Quase todas as regras trazem esse selo. Quer dizer que ela foi escrita a partir do leiaute e do manual oficiais, mas ainda não foi comparada com um arquivo realmente rejeitado e o retorno oficial. Trate como alerta para olhar, não como verdade.

## Várias regras com o mesmo código

No lote, o **resumo por regra** soma as ocorrências em todos os arquivos. Comece pelos erros e pelas regras com mais ocorrências.

## Guardar ou levar o relatório

- **Salvar relatório (.txt)**
- **Exportar planilha** (resumo e achados) ou **Exportar lote por arquivo e regra**
- **Imprimir relatório** ou **Imprimir resumo do lote**

Nenhum desses leva valor de paciente.
