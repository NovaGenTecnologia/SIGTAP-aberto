import { useQuery } from "@tanstack/react-query";
import { tuss20DoSigtap } from "../../api/comandos";
import type { PrecoCmed } from "../../api/tipos";
import { Carregando } from "../../componentes/dominio/Estados";
import { reais } from "../../util/formatos";

const SEM_LIGACAO: Record<string, string> = {
  associacao: "Associação de substâncias: sem ligação automática.",
  sem_dose: "Sem dose no nome do item: sem ligação automática.",
  nenhuma: "Nenhuma apresentação da TUSS 20 com esta substância, dose e forma.",
  fora_do_sigtap: "Item fora da competência carregada do SIGTAP.",
};

const valor = (p?: PrecoCmed | null) => (p ? `R$ ${reais(p.centavos).replace(/^R\$\s?/, "")}${p.marcado ? "*" : ""}` : "sem preço");

/** Ficha de item do grupo 06: apresentações da TUSS 20 por substância, dose e forma (não confirmado). */
export function MedicamentosTuss({ codigo }: { codigo: string }) {
  const q = useQuery({ queryKey: ["tuss20_do_sigtap", codigo], queryFn: () => tuss20DoSigtap(codigo) });
  const d = q.data;
  return (
    <section aria-labelledby="ficha-tuss20" className="ficha-bloco ficha-tuss">
      <h2 id="ficha-tuss20">Medicamentos da TUSS 20</h2>
      {q.isError && <p role="alert">Não foi possível ler a TUSS 20. Feche e abra o programa de novo; se continuar, avise o projeto.</p>}
      {q.isPending && <Carregando rotulo="Lendo a TUSS 20" />}
      {d && !d.planilha_instalada && <p>Baixe a TUSS 20 em Dados › TUSS para ver as apresentações.</p>}
      {d?.planilha_instalada && d.situacao && d.situacao !== "ligado" && <p>{SEM_LIGACAO[d.situacao] ?? ""}</p>}
      {d?.situacao === "ligado" && (
        <>
          <p>
            NÃO CONFIRMADO: {d.total} apresentações com a mesma substância, dose e forma.
            {d.total && d.linhas && d.total > d.linhas.length ? ` Mostrando ${d.linhas.length}.` : ""}
          </p>
          <ul aria-label="Apresentações da TUSS 20">
            {d.linhas?.map((l) => (
              <li key={l.codigo} className="tuss-par">
                <span className="num">{l.codigo}</span>
                <span>{l.termo}</span>
                <span>{l.apresentacao}</span>
                <span>{l.laboratorio}</span>
                {d.preco_da_cmed && <span>Fábrica {valor(l.pf)} · Governo {valor(l.pmvg)}</span>}
              </li>
            ))}
          </ul>
          {d.preco_da_cmed && (
            <p className="ficha-nota">
              Preço máximo regulado da CMED, sem impostos; não é o valor pago pelo SUS. * Valor marcado com asterisco na lista da CMED.
            </p>
          )}
        </>
      )}
    </section>
  );
}
