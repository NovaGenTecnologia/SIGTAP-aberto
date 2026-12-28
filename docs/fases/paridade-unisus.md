# Paridade com a consulta oficial do SIGTAP/UniSUS (P32, 17/12/2026)

Estado: **primeiro corte, lido do código e da documentação do repositório**. A lista de funções do site oficial vem do
levantamento de 30/09/2026 (`docs/fases/fase-2.md`, 1.1: ficha, máscara do código, domínios, idade em anos, competência).
O menu do site foi lido em 23/12/2026 pelo navegador do dispositivo (P91; seção "Menu do site" abaixo). Só o menu foi lido:
as telas folha das listas "Tabelas" e as de compatibilidade não foram abertas. Nada aqui foi provado no Windows.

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
| Consulta por tipo de leito, regra condicionada, componente da rede como entrada própria | O site tem: Relatórios > Relacionamentos > Publicados > Procedimento x Leito, x Regras Condicionadas, x Componente de Rede (lido em 23/12/2026). Aqui só como seção da ficha | `TABELAS_LIGADAS` e `RELACOES_PROPRIAS` em `pagina.rs`; filtro "Ligado a" | P99 feito em código (leito, regra condicionada, componente da rede) em 23/12/2026; só teste sintético, não provado no banco real nem no Windows |
| Download da Tabela Unificada pelo programa | Tem (FTP com cortesia, modo manual) | `crates/download` | — |
| Cruzamento SIGTAP × CNES × SIA × SIH, conferência pré-envio, TUSS | Além do site | Fases 3 a 6 | — |

## Conclusão

A paridade da ficha está completa. A lacuna real, pelo que o código mostra, é a **consulta reversa na lista de
resultados** (filtrar por CBO, CID, habilitação e serviço, que o UniSUS oferece como consultas próprias). Vira o item P44
no painel. Antes de implementar: ler no navegador do dispositivo o menu de consultas do site oficial e registrar aqui as
telas que existem.

## Menu do site (lido em 23/12/2026, usuário "publico", só leitura)

Menu principal: Procedimento (consulta por grupo, subgrupo, forma, código, nome, origem, documento de publicação e
competência), Compatibilidades (por competência e procedimento), Tabelas e Relatórios. Fora do menu: Download, Wiki e Fale Conosco.

- **Relatórios > Procedimento > Publicados:** Com atributos; Com descrição; Por Competência; Variação de Valores por Período;
  Variação de Valores por Competência. Aqui: ficha e planilha (atributos e descrição), Mudanças (variação de valores por competência).
  Lido em 28/12/2026 (só os formulários, nenhum relatório gerado): "Por Competência" = todos os procedimentos de uma
  competência (tipo Completo ou Filtrar; saída em tela, PDF, xls, xlsx e rtf). "Variação de Valores por Período" = filtros
  de grupo, subgrupo, forma, código e nome, competência inicial e final, e escolha entre apenas aumentos no valor ambulatorial,
  apenas aumentos no hospitalar ou aumento no total; saída em tela, PDF, xls e rtf. "Variação de Valores por Competência" = os
  mesmos filtros de procedimento e uma competência. Equivalente aqui: a tela Mudanças (conferida no fonte em 28/12/2026): tem o intervalo De → Para e "Só o que me afeta",
  com aumentos e quedas por grupo e subgrupo; **não tem** o filtro "só aumentos" (ambulatorial, hospitalar, total) nem os
  filtros de grupo, forma, código e nome do relatório do site: proposta P160, sem código.
- **Relatórios > Relacionamentos > Publicados** (15 relatórios): Procedimento x CBO; x Categoria de CBO; x Regras Condicionadas;
  x Renases; x Tuss; x CID; x Habilitação; x Incremento; x Serv./Classif.; x Instrumento de Registro; x Procedimento SIA/SIH;
  Procedimento SIA/SIH x Procedimento; Origem Sigtap x Procedimento; x Componente de Rede; x Leito.
  Aqui, na busca ("Ligado a"): CBO, CID, habilitação, serviço/classificação. **Sem consulta reversa:** Categoria de CBO,
  Regras Condicionadas, Renases, Incremento, Instrumento de Registro, SIA/SIH (nos dois sentidos), Origem, Componente de Rede, Leito.
  TUSS: o mapa TUSS×SIGTAP é próprio do programa (Fase 6), não uma relação do SIGTAP.
- **Relatórios > Compatibilidades** (lido em 28/12/2026): tipo Vigentes ou Publicados na competência; filtro por tipo de
  compatibilidade (25 opções, entre elas AIH principal x principal/especial/secundário nas variantes compatível, obrigatória,
  excludente e compatível seq., APAC principal x principal/secundário, BPA individualizado x individualizado excludente e
  RAAS) e por grupo principal e secundário (subgrupo e forma). Aqui: a ficha mostra as compatíveis e exceções do procedimento;
  **não há** relatório da relação inteira por tipo de compatibilidade. AIH está fora da conferência (decisão de 16/12), então
  as opções AIH não entram; item P161 (não prioritário) para as de APAC, BPA e RAAS.
- **Relatórios > Tabelas** (lido em 28/12/2026): Estruturas (Grupo, Sub-Grupo, Forma de Organização); Auxiliares (Tipo de
  Financiamento, Subtipo de Financiamento, Atributos Complementares, Modalidade, Serviço, Serviço Classificação, Área
  Habilitação, Habilitação, Grupo Habilitação, Regras Condicionadas); SIA/SIH (sem subitens no menu). Aqui: listas de domínio
  nos manifestos e filtros; conferido no fonte: só Grupo, Subgrupo e Forma têm árvore (Explorar); as demais
  aparecem como "Apoio" na busca e como seções da ficha, sem tela de lista (proposta P162).
- **Relatórios > Relacionamentos > Procedimento x Categoria de CBO:** relatório com competência, grupo, subgrupo e forma.
  A tela não diz de onde o site tira a categoria; o banco do programa não tem a coluna (P99). Não presumir.
- **Tabelas** (menu principal): Administrativas (Operacionais, Técnicas); Associadas; Relacionadas ao Procedimento, ao Sistema,
  ao Usuário, ao Atendimento e ao Estabelecimento (cada uma com Procedimento, Compatibilidades e Tabelas). Listas folha dessas
  ramificações não abertas.

P99 (23/12/2026, só teste sintético no Linux): o filtro "Ligado a" ganhou tipo de leito, regra condicionada, componente da rede,
Renases, incremento (separado de "habilitação exigida"), origem nos dois sentidos e SIA/SIH (código com `A:` ou `H:`).
Instrumento de registro já era o filtro de Instrumento nas facetas. **Fica de fora:** Categoria de CBO (o banco não tem
categoria; o relatório do site existe, mas a tela não mostra a fonte; não presumir) e TUSS (mapa próprio, Fase 6).

Propostas ao cliente (sem código): P160 (filtro "só aumentos" na variação de valores), P161 (relatório de
compatibilidades por tipo, não prioritário), P162 (listas de domínio navegáveis). Ainda sem leitura: as listas folha do
menu principal Tabelas.
