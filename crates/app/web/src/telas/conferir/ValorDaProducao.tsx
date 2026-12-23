import type { ValorDaRemessa } from "../../api/tipos";
import { inteiro, reais } from "../../util/formatos";
import { rotuloDaCompetencia } from "./modelo";

/** "Quanto a tabela paga": produção do arquivo vezes o valor SIGTAP da competência. Só a conta da tabela. */
export function ValorDaProducao({ valor }: { valor: ValorDaRemessa }) {
  const s = valor.simulacao;
  const fora = (s.itens ?? []).filter((i) => i.fora_do_total);
  const parciais = (s.itens ?? []).filter((i) => !i.fora_do_total && (i.quantidade_sem_valor_regra_0009 ?? 0) > 0);
  const semPrincipal = valor.apac_sem_principal ?? 0;
  const semCorpo = valor.apac_sem_corpo ?? 0;
  const financiamentos = Object.entries(s.por_financiamento);
  return (
    <section className="conf__valor" aria-label="Quanto a tabela SIGTAP paga por este arquivo">
      <h3 className="conf__valor-titulo">{`Quanto a tabela SIGTAP paga por este arquivo (${rotuloDaCompetencia(s.competencia)})`}</h3>
      <dl className="conf__valor-lista">
        <div><dt>Total ambulatorial (SA)</dt><dd>{reais(s.total_ambulatorial)}</dd></div>
      </dl>
      <p className="conf__valor-nota">Remessa de BPA ou APAC é ambulatorial: só o SA dos procedimentos que o SIGTAP admite no instrumento entra. SH + SP (hospitalar) não é somado. Regra conferida na produção aprovada de MS (PAMS 202606 a 202610: 99,7% dos registros batem com o SA), sem norma oficial localizada. Complemento, incentivo e alguns procedimentos podem ter valor aprovado diferente.</p>
      {fora.length > 0 && (
        <div className="conf__valor-nota" role="status">
          <p>{`${inteiro(fora.length)} procedimento(s) ficaram fora do total:`}</p>
          <ul>{fora.map((i) => <li key={i.codigo}>{`${i.codigo}: ${i.fora_do_total}`}</li>)}</ul>
        </div>
      )}
      {parciais.length > 0 && (
        <div className="conf__valor-nota" role="status">
          <p>{`${inteiro(parciais.length)} procedimento(s) tiveram parte das unidades fora do total (secundárias de APAC cujo principal tem a regra condicionada 0009, com valor zero):`}</p>
          <ul>{parciais.map((i) => <li key={i.codigo}>{`${i.codigo}: ${inteiro(i.quantidade_sem_valor_regra_0009 ?? 0)} de ${inteiro(i.quantidade ?? 0)} unidade(s) sem valor.`}</li>)}</ul>
        </div>
      )}
      {semPrincipal + semCorpo > 0 && (
        <p className="conf__valor-nota" role="alert">{`Atenção: ${inteiro(semPrincipal)} APAC sem procedimento principal informado e ${inteiro(semCorpo)} APAC com linhas de procedimento mas sem o corpo (linha 14). Nelas a regra dos procedimentos secundários (0009) não pôde ser verificada, então este total pode estar acima do que a tabela paga. Confira o procedimento principal dessas APAC.`}</p>
      )}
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
