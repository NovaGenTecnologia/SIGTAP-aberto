# Achar um procedimento e conferir o que ele exige

## Passo a passo

1. Abra **Consultar**.
2. Escolha a **competência** (mês) no seletor do topo. O programa mostra o que valia naquele mês.
3. Digite no campo de busca: o código (com ou sem máscara), parte do nome (sem acento), um CID ou um CBO. Clique no resultado.
4. Pela árvore, navegue por grupo → subgrupo → forma, ou pela árvore de CIDs (letra → categoria → subcategoria).

## A ficha do procedimento

A ficha tem partes, que você escolhe no alto:

- **Resumo**: valores (ambulatorial SA e hospitalar SH + SP em linhas separadas, sem soma única: o mesmo procedimento pode ter os dois como alternativas), complexidade, instrumentos de registro e as regras condicionadas.
- **Exigências**: CBO, CID, habilitação, serviço/classificação, leitos, compatibilidades e o que mais o SIGTAP liga ao procedimento.
- **Histórico**: como cada campo e cada relação mudaram desde 2008.
- **Quem faz na rede**: quem faz o procedimento no seu município, região de saúde e UF (precisa do CNES baixado).

Para guardar, use **Favorito** (e a anotação). Para levar, use **Imprimir** (a ficha inteira sai no papel) ou **Exportar planilha** (uma aba por relação).

## Filtros da busca

Depois de buscar, filtre por tipo, complexidade, instrumento, grupo e forma. O grupo **Ligado a** filtra por CBO, CID, habilitação ou serviço/classificação (vários juntos). Código de serviço/classificação precisa ter 6 dígitos. O filtro por habilitação traz também os procedimentos que só ganham incremento, não só os que a exigem.

## "Minha unidade pode cobrar?"

Em **Exigências** e em **Quem faz na rede**, o programa compara o que o SIGTAP exige com o cadastro do CNES da unidade escolhida no **Painel**. Se aparecer o botão **Escolher a unidade**, escolha a unidade antes.

**Limites que você precisa saber**

- A regra de aptidão está marcada como **não confirmada**: falta rejeição real com retorno oficial para confirmar.
- O CNES público não mostra serviço terceirizado. A unidade pode estar apta e o programa não ver. É apoio, não veredito.

## E se o resultado parecer errado?

Confirme no SIGTAP oficial. Se divergir, abra uma *issue* com código e competência.
