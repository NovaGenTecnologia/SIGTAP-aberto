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
- **Provado com o XSD oficial (16/12/2026, Linux)**: pacote "Componente de Comunicação"
  (`PadroTISSComunicao_202511.zip`, 102.554 bytes, baixado de
  `gov.br/ans/.../padrao-para-troca-de-informacao-de-saude-suplementar-2013-tiss/`, padrão
  04.03.00; página "Padrão TISS – Novembro/2026"). `SA_TISS_XSD=<tissV4_03_00.xsd> cargo test
  -p sa-tiss xsd_oficial` passa e `xmllint --schema` também aceita o conjunto. **Achado**: os
  XSD oficiais são ISO-8859-1 e a biblioteca `xsd-schema` só lê UTF-8; a primeira tentativa falhou
  com "invalid utf-8 sequence". Correção: `Esquemas::carregar` converte uma cópia dos `.xsd`
  da pasta (numa subpasta temporária ao lado, apagada ao final) e compila a cópia. Teste novo
  `xsd_em_iso_8859_1_compila`. Plano B (libxml2) não é necessário.
- **Não provado**: Windows, XML TISS real (hash e validação do XSD contra mensagem de
  verdade), baixar os XSD automaticamente (URL do ZIP acima; precisa de navegador, o `curl` na
  nuvem recebe 403 do gov.br). O pacote 01.06.00 (monitoramento) vem no mesmo ZIP e não foi
  exercitado.
- Ainda não ligado à interface (só CLI) nem ao CI de Windows além do `cargo test` geral.
