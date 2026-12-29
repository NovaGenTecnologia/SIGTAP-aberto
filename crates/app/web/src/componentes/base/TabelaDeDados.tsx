import { useEffect, useState, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { Cell, Column, Row, Table, TableBody, TableHeader, TableLayout, Virtualizer, type SortDescriptor } from "react-aria-components";
import "./dados.css";

export interface Coluna<L> {
  id: string;
  rotulo: string;
  ordenavel?: boolean;
  numerica?: boolean;
  /** Largura: porcentagem da tabela ("20%") ou fração do que sobra ("3fr"). Prefira "fr": com porcentagens que não somam 100 a tabela ganha rolagem lateral. Sem isso, as colunas dividem a largura por igual. */
  largura?: `${number}%` | `${number}fr`;
  /** Maior largura em px (com "fr": a coluna não cresce além do conteúdo e a sobra vai para as outras). */
  larguraMaxima?: number;
  /** Menor largura em px: abaixo dela a tabela rola por dentro em vez de cortar a coluna. */
  larguraMinima?: number;
  celula: (linha: L) => ReactNode;
}

export interface TabelaDeDadosProps<L extends { id: string }> {
  rotulo: string;
  colunas: Coluna<L>[];
  linhas: L[];
  /** Altura da tabela: px, ou texto CSS (ex.: "100%", "calc(100vh - 400px)"). */
  altura?: number | string;
  ordenacao?: SortDescriptor;
  aoOrdenar?: (o: SortDescriptor) => void;
  aoAbrir?: (linha: L) => void;
  /** Altura de cada linha em px (padrão 36); 52 dá duas linhas de texto. */
  alturaDaLinha?: number;
  /** Linhas de altura conforme o conteúdo (texto que quebra): estimativa em px, a altura real é medida. */
  alturaVariavel?: number;
  /** Papel: a tabela virtualizada só desenha as linhas à vista; com isto, ao imprimir ela é trocada por uma tabela simples com todas as linhas (sem as colunas listadas). */
  impressaoCompleta?: { omitir?: string[] };
}

/** Verdadeiro entre o início e o fim da impressão (o navegador avisa antes de montar a página). */
function useImprimindo(ativo: boolean): boolean {
  const [imprimindo, setImprimindo] = useState(false);
  useEffect(() => {
    if (!ativo) return;
    const antes = () => flushSync(() => setImprimindo(true));
    const depois = () => setImprimindo(false);
    window.addEventListener("beforeprint", antes);
    window.addEventListener("afterprint", depois);
    return () => { window.removeEventListener("beforeprint", antes); window.removeEventListener("afterprint", depois); };
  }, [ativo]);
  return imprimindo;
}

export function TabelaDeDados<L extends { id: string }>({ rotulo, colunas, linhas, altura = 420, ordenacao, aoOrdenar, aoAbrir, alturaDaLinha = 36, alturaVariavel, impressaoCompleta }: TabelaDeDadosProps<L>) {
  const imprimindo = useImprimindo(!!impressaoCompleta);
  if (impressaoCompleta && imprimindo) {
    const cols = colunas.filter((c) => !impressaoCompleta.omitir?.includes(c.id));
    return (
      <table className="tabela-impressa" aria-label={rotulo}>
        <thead><tr>{cols.map((c) => <th key={c.id} className={c.numerica ? "num" : undefined}>{c.rotulo}</th>)}</tr></thead>
        <tbody>{linhas.map((l) => <tr key={l.id}>{cols.map((c) => <td key={c.id} className={c.numerica ? "num" : undefined}>{c.celula(l)}</td>)}</tr>)}</tbody>
      </table>
    );
  }
  return (
    <div className="tabela" style={{ height: altura }}>
      <Virtualizer layout={TableLayout} layoutOptions={alturaVariavel ? { estimatedRowHeight: alturaVariavel, headingHeight: 36 } : { rowHeight: alturaDaLinha, headingHeight: 36 }}>
        <Table aria-label={rotulo} sortDescriptor={ordenacao} onSortChange={aoOrdenar}
          onRowAction={aoAbrir ? (k) => { const l = linhas.find((x) => x.id === String(k)); if (l) aoAbrir(l); } : undefined}
          className="tabela__grade">
          <TableHeader columns={colunas} className="tabela__cabeca">
            {(c) => (
              <Column id={c.id} width={c.largura} minWidth={c.larguraMinima} maxWidth={c.larguraMaxima} isRowHeader={c.id === colunas[0]?.id} allowsSorting={c.ordenavel} className={`tabela__coluna${c.numerica ? " tabela__coluna--num" : ""}`}>
                {({ sortDirection }) => (<>{c.rotulo}{sortDirection && <span aria-hidden="true">{sortDirection === "ascending" ? " ▲" : " ▼"}</span>}</>)}
              </Column>
            )}
          </TableHeader>
          <TableBody items={linhas} dependencies={[colunas]} renderEmptyState={() => <p className="tabela__vazia">Nenhum resultado.</p>}>
            {(l) => (
              <Row id={l.id} columns={colunas} dependencies={[colunas]} className="tabela__linha">
                {(c) => <Cell className={`tabela__celula${c.numerica ? " tabela__celula--num num" : ""}`}>{c.celula(l)}</Cell>}
              </Row>
            )}
          </TableBody>
        </Table>
      </Virtualizer>
    </div>
  );
}
