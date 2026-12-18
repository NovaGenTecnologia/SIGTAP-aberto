import { useMemo } from "react";
import type { Ficha } from "../../api/tipos";
import { agruparRelacoes, chaveDaRelacao, nomeDaRelacao } from "./modelo/relacoes";
import { montarTabela, type CelulaDaRelacao } from "./modelo/tabelaRelacao";

const texto = (c: CelulaDaRelacao | undefined) => (c ? [c.codigo, c.nome].filter(Boolean).join(" ") : "");

/**
 * As exigências da ficha em tabelas simples e completas, só para a folha impressa. A tela usa tabelas
 * rolantes (só as primeiras linhas aparecem) e seções recolhidas, que não saem no papel.
 */
/** Largura de cada coluna proporcional ao texto mais longo (com piso e teto), para que nomes não fiquem espremidos. */
function larguras(t: ReturnType<typeof montarTabela>): number[] {
  const pesos = t.colunas.map((c) => Math.min(40, Math.max(6, c.rotulo.length, ...t.linhas.map((l) => texto(l.celulas[c.id]).length))));
  if (t.temRepeticoes) pesos.push(8);
  const soma = pesos.reduce((a, b) => a + b, 0);
  return pesos.map((p) => (p / soma) * 100);
}

export function FichaExigenciasPapel({ ficha }: { ficha: Ficha }) {
  const grupos = useMemo(() => agruparRelacoes(ficha).filter((g) => g.relacoes.length > 0), [ficha]);
  return (
    <div className="papel-exigencias">
      {grupos.map((g) => (
        <section key={g.id}>
          <h3>{g.rotulo}</h3>
          {g.relacoes.map((r) => {
            const t = montarTabela(r);
            return (
              <div key={chaveDaRelacao(r)} className="papel-exigencias__relacao">
                <h4>{nomeDaRelacao(r)} ({t.linhas.length})</h4>
                <table>
                  <colgroup>{larguras(t).map((w, i) => <col key={i} style={{ width: `${w.toFixed(1)}%` }} />)}</colgroup>
                  <thead><tr>{t.colunas.map((c) => <th key={c.id}>{c.rotulo}</th>)}{t.temRepeticoes && <th>Repetições</th>}</tr></thead>
                  <tbody>
                    {t.linhas.map((l) => (
                      <tr key={l.id}>
                        {t.colunas.map((c) => <td key={c.id}>{texto(l.celulas[c.id])}</td>)}
                        {t.temRepeticoes && <td>{l.repeticoes}</td>}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            );
          })}
        </section>
      ))}
    </div>
  );
}
