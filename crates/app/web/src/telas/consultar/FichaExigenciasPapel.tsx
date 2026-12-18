import { useMemo } from "react";
import type { Ficha } from "../../api/tipos";
import { agruparRelacoes, chaveDaRelacao, nomeDaRelacao } from "./modelo/relacoes";
import { montarTabela, type CelulaDaRelacao } from "./modelo/tabelaRelacao";

const texto = (c: CelulaDaRelacao | undefined) => (c ? [c.codigo, c.nome].filter(Boolean).join(" ") : "");

/**
 * As exigências da ficha em tabelas simples e completas, só para a folha impressa. A tela usa tabelas
 * rolantes (só as primeiras linhas aparecem) e seções recolhidas, que não saem no papel.
 */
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
