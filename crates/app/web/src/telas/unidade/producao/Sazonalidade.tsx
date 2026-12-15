import type { IndiceSazonal } from "../../../api/tipos";

const MESES = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const decimal1 = new Intl.NumberFormat("pt-BR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/** Sazonalidade do valor aprovado: cada mês do calendário contra a média mensal do ano (100 = média). Só existe com 2 anos completos. */
export function Sazonalidade({ rotulo, indices }: { rotulo: string; indices: IndiceSazonal[] | null | undefined }) {
  if (!indices || indices.length === 0) {
    return (
      <section className="pr__serie un__cartao" aria-label={rotulo}>
        <h3 className="pr__rotulo">{rotulo}</h3>
        <p className="un__sub">Precisa de 2 anos completos (24 meses) baixados para mostrar a sazonalidade. Baixe mais meses em Módulos e dados.</p>
      </section>
    );
  }
  const maximo = Math.max(...indices.map((i) => i.indice), 100);
  const anos = indices[0]?.anos ?? 0;
  return (
    <section className="pr__serie un__cartao" aria-label={rotulo}>
      <h3 className="pr__rotulo">{rotulo}</h3>
      <p className="un__sub">Média de {anos} anos completos. 100 = média mensal do ano; acima de 100, mês mais forte que a média.</p>
      <table className="pr__sazonal">
        <thead><tr><th scope="col">Mês</th><th scope="col">Índice</th><th scope="col" aria-label="Barra"></th></tr></thead>
        <tbody>
          {indices.map((i) => (
            <tr key={i.mes}>
              <th scope="row">{MESES[i.mes - 1]}</th>
              <td>{decimal1.format(i.indice)}</td>
              <td aria-hidden="true"><span className={`pr__sazonal-barra${i.indice >= 100 ? " pr__sazonal-barra--acima" : ""}`} style={{ width: `${(i.indice / maximo) * 100}%` }} /></td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
