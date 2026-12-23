import type { LigacoesTussDoTiss } from "../../api/tipos";
import { rotuloDoPar, textoDoGrau } from "../consultar/modelo/tuss";

const MAXIMO_POR_CODIGO = 10;

/** Procedimentos SIGTAP ligados a cada procedimento TUSS do arquivo. Informação: falta de par não é erro. */
export function LigacoesDoTiss({ ligacoes }: { ligacoes: LigacoesTussDoTiss }) {
  const { itens } = ligacoes;
  const semPar = itens.filter((i) => i.situacao === "sem_par").length;
  return (
    <section className="conf__ligacoes" aria-label="Ligações TUSS × SIGTAP">
      <h2 className="conf__subtitulo">Ligações TUSS × SIGTAP dos procedimentos do arquivo</h2>
      <p>
        Informação para apoiar a conferência, não é crítica do arquivo. Pares marcados como não confirmados vêm de semelhança de nome:
        confira antes de usar.
      </p>
      {ligacoes.erro && <p role="alert">{ligacoes.erro}</p>}
      {!ligacoes.erro && itens.length === 0 && <p>Nenhum procedimento da tabela TUSS 22 encontrado no arquivo.</p>}
      {itens.length > 0 && (
        <p role="status">{itens.length} código(s) TUSS no arquivo; {semPar} sem par no mapa.{ligacoes.sigtap_carregado === false ? " Carregue o SIGTAP (aba Dados) para ver os nomes dos procedimentos." : ""}</p>
      )}
      <ul className="conf__ligacoes-lista">
        {itens.map((i) => (
          <li key={i.tuss}>
            <strong>TUSS {i.tuss}</strong> ({i.citacoes}x)
            {i.situacao === "sem_par" && <span> · sem par no mapa (ainda não revisado)</span>}
            {i.situacao === "sem_equivalente" && <span> · sem procedimento SIGTAP equivalente (revisão registrada)</span>}
            {i.pares.slice(0, MAXIMO_POR_CODIGO).map((p) => (
              <div key={p.sigtap} className={`tuss-par__detalhe${p.nao_confirmado ? " tuss-par__detalhe--nao-confirmado" : ""}`}>
                SIGTAP {p.sigtap} {p.nome ?? "(nome indisponível)"} · {rotuloDoPar(p.origem)} · {textoDoGrau(p.grau)}
              </div>
            ))}
            {i.pares.length > MAXIMO_POR_CODIGO && <div>… e mais {i.pares.length - MAXIMO_POR_CODIGO} procedimento(s) SIGTAP.</div>}
          </li>
        ))}
      </ul>
    </section>
  );
}
