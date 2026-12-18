# Paridade com a consulta oficial do SIGTAP/UniSUS (P32, 17/12/2026)

Estado: **primeiro corte, lido do código e da documentação do repositório**. A lista de funções do site oficial vem do
levantamento de 30/09/2026 (`docs/fases/fase-2.md`, 1.1: ficha, máscara do código, domínios, idade em anos, competência).
O site **não foi relido hoje** (a nuvem não alcança o host); cada linha marcada "conferir no site" precisa de leitura pelo
navegador do dispositivo antes de virar item de código. Nada aqui foi provado no Windows.

| Função da consulta oficial | Situação no programa | Evidência no repositório | Próximo passo |
|---|---|---|---|
| Consultar procedimento por código (com/sem máscara) e por nome (sem acento) | Tem | `crates/query/src/busca.rs`, tela Consultar | — |
| Navegar Grupo → Subgrupo → Forma de organização | Tem | árvore `procedimentos` em `rotas.ts` | — |
| Árvore por CID | Tem | árvore `cid`, `crates/query/src/cid.rs` | — |
| Escolher competência (qualquer mês carregado) | Tem, além do site (225 competências) | seletor global | — |
| Ficha completa (atributos, valores SA/SH/SP, idade, sexo, permanência, pontos) | Tem | `Ficha*.tsx`; teste que cobre toda `rl_*` | — |
| Relações do procedimento: CID, CBO, habilitação, serviço/classificação, modalidade, leito, instrumento de registro, regra condicionada, compatíveis, exceções, detalhes, origem, renases, OPM | Tem (aba Exigências, uma seção por relação) | `FichaExigencias.tsx`, `relacoes.ts` | Conferir no site se há relação que a ficha oficial lista e que ficou de fora |
| Consulta reversa: dado um CBO, CID, habilitação ou serviço, listar procedimentos | Tem (P44): o site oficial oferece isso nos relatórios Relatórios > Relacionamentos > Publicados (Procedimento x CBO, CID, Habilitação, Serviço/Classif., lido em 18/12/2026) combinando grupo, forma, código e nome; aqui o grupo "Ligado a" dos filtros da busca combina o texto com CBO, CID, habilitação ou serviço/classificação (vários valem em conjunto) | `FiltrosDaBusca.tsx`, `Filtros.ligados` em `pagina.rs` | Não provado com o banco real no Windows |
| Histórico do procedimento e comparação entre competências | Tem, além do site | `FichaHistorico.tsx`, tela Mudanças | — |
| "O que mudou" na competência e impacto por grupo | Tem, além do site | Mudanças, PR #91 | — |
| Imprimir a ficha | Tem (não provado no Windows) | PR #88 | P41 |
| Imprimir a árvore, a lista da busca e os procedimentos ligados | Tem (não provado no Windows) | PR #125 (árvore), #126 (lista da busca), P65 (ligados) | P60 |
| Exportar a ficha para planilha | Tem (não provado no Excel) | PR #89 | P41 |
| Consulta por tipo de leito, regra condicionada, componente da rede como entrada própria | Conferir no site | só como seção da ficha | Ler o menu do site; se existir, tratar junto do P44 |
| Download da Tabela Unificada pelo programa | Tem (FTP com cortesia, modo manual) | `crates/download` | — |
| Cruzamento SIGTAP × CNES × SIA × SIH, conferência pré-envio, TUSS | Além do site | Fases 3 a 6 | — |

## Conclusão

A paridade da ficha está completa. A lacuna real, pelo que o código mostra, é a **consulta reversa na lista de
resultados** (filtrar por CBO, CID, habilitação e serviço, que o UniSUS oferece como consultas próprias). Vira o item P44
no painel. Antes de implementar: ler no navegador do dispositivo o menu de consultas do site oficial e registrar aqui as
telas que existem.
