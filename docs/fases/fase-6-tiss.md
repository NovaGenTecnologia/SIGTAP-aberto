# Fase 6 · Conferência de XML TISS (hash + XSD)

Crate `sa-tiss`, comando `conferir-tiss <arquivo.xml> [--xsd tissV4_03_00.xsd]`.
O programa confere e orienta; não transmite à operadora. O XML só é lido localmente e
**nenhum valor dele entra no relatório**: só regra, linha, caminho de elementos e o código da
restrição do XSD (as mensagens livres do validador são descartadas, porque citam o valor).

## O que confere

| Regra | Gravidade | O que é |
|---|---|---|
| TIS-000 | erro | XML mal formado (com linha e coluna) |
| TIS-001 | erro | raiz não é `ans:mensagemTISS` no namespace do padrão |
| TIS-002 | erro | epílogo sem hash |
| TIS-003 | erro | hash do epílogo diferente do calculado |
| TIS-004 | advertência | codificação não é ISO-8859-1 (o hash é definido nela) |
| TIS-005 | erro | caractere que não existe em ISO-8859-1 |
| TIS-010 | informação | XSD não informado: estrutura não conferida |
| TIS-011 | erro | violação do XSD, agrupada por restrição e caminho, com linhas de exemplo |

Todas nascem **não confirmadas**: falta arquivo real recusado pela operadora/ANS com a causa.

## Hash

MD5 da concatenação, na ordem do documento, do texto das folhas da mensagem (sem tags, sem
atributos, sem o `epilogo`), convertido para ISO-8859-1, em hexadecimal; comparação sem
distinguir maiúsculas. Fonte: resumo do padrão no documento-mestre (seção 6). **Não provado
contra um arquivo TISS real**: a prova com XML sintético só garante que o código faz o que
está escrito (hash de referência calculado por `iconv | md5sum`). Pontos a confirmar com
arquivo real: espaços nas pontas de valores, tratamento de `ds:Signature` e de campos
vazios (`<tag/>`).

## XSD

`Esquemas::carregar` compila o XSD principal (`tissV4_03_00.xsd`) e os `include`/`import`
da mesma pasta, com a biblioteca `xsd-schema` 0.4 (Rust puro, XSD 1.0/1.1, MIT OR Apache-2.0;
conformidade W3C declarada de 99,96%). Os XSD da ANS **não ficam no repositório**: o usuário
informa a pasta onde baixou o pacote de esquemas do portal da ANS. Limites de profundidade e
de nós protegem contra arquivo hostil.

## Provado e não provado

- Provado (Linux, nuvem): 14 testes com XML e XSD **sintéticos** (nada de paciente, nada da ANS):
  hash certo/errado/ausente, UTF-8 × ISO-8859-1, caractere fora do Latin-1, XSD (padrão,
  enumeração, obrigatório ausente, linha do erro), valor inválido não vaza ao relatório,
  `include` faltando. O resultado do XSD sintético coincide com `xmllint --schema`.
- **Não provado**: compilação do XSD oficial `tissV4_03_00` (o `gov.br` não é alcançável da
  nuvem). O teste `xsd_oficial_compila_se_informado` roda com `SA_TISS_XSD=<caminho>` e deve
  ser executado no Windows do cliente com o pacote baixado; se a biblioteca recusar o XSD
  oficial, o plano B é `libxml2` (MIT) via FFI. Também não testado: Windows, XML TISS real,
  baixar os XSD automaticamente (a URL oficial ainda precisa ser confirmada em arquivo).
- Ainda não ligado à interface (só CLI) nem ao CI de Windows além do `cargo test` geral.
