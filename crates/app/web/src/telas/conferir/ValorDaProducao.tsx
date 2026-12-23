import type { ValorDaRemessa } from "../../api/tipos";
import { inteiro, reais } from "../../util/formatos";
import { rotuloDaCompetencia } from "./modelo";

/** "Quanto a tabela paga": produção do arquivo vezes o valor SIGTAP da competência. Só a conta da tabela. */
export function ValorDaProducao({ valor }: { valor: ValorDaRemessa }) {
  const s = valor.simulacao;
  const financiamentos = Object.entries(s.por_financiamento);
  return (
    <section className="conf__valor" aria-label="Quanto a tabela SIGTAP paga por este arquivo">
      <h3 className="conf__valor-titulo">{`Quanto a tabela SIGTAP paga por este arquivo (${rotuloDaCompetencia(s.competencia)})`}</h3>
      <dl className="conf__valor-lista">
        <div><dt>Ambulatorial (SA)</dt><dd>{reais(s.total_ambulatorial)}</dd></div>
        <div><dt>Hospitalar (SH + SP)</dt><dd>{reais(s.total_hospitalar)}</dd></div>
        <div><dt>Total</dt><dd>{reais(s.total_ambulatorial + s.total_hospitalar)}</dd></div>
      </dl>
      {financiamentos.length > 0 && (
        <p className="conf__valor-nota">{`Por financiamento: ${financiamentos.map(([c, v]) => `${c} ${reais(v)}`).join(" · ")}.`}</p>
      )}
      {s.nao_encontrados.length > 0 && (
        <p className="conf__valor-nota">{`${inteiro(s.nao_encontrados.length)} procedimento(s) sem vigência nesta competência ficaram fora da soma.`}</p>
      )}
      {valor.linhas_ignoradas > 0 && (
        <p className="conf__valor-nota">{`${inteiro(valor.linhas_ignoradas)} linha(s) sem procedimento ou quantidade válidos ficaram fora da soma.`}</p>
      )}
      <p className="conf__valor-nota">{s.aviso}</p>
    </section>
  );
}
