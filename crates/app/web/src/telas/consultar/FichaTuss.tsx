import { useQuery } from "@tanstack/react-query";
import { tussDoSigtap } from "../../api/comandos";
import { Botao } from "../../componentes/base/Botao";
import { Carregando } from "../../componentes/dominio/Estados";
import { ir } from "../../shell/rotas";
import { MedicamentosTuss } from "./MedicamentosTuss";
import { DetalheDoPar } from "./ParesTuss";
import { AVISO_FORA_DA_VERSAO, ordenarPorProximidade } from "./modelo/tuss";

/** Sem termo: com a TUSS baixada o código não está na versão carregada; sem ela, falta baixar. */
export const textoSemTermo = (planilhaInstalada: boolean): string =>
  planilhaInstalada
    ? "termo indisponível: o código não está na versão da TUSS carregada"
    : "termo indisponível: baixe a TUSS em Dados › TUSS";

/** Ficha do procedimento: códigos TUSS ligados a ele (sentido SIGTAP → TUSS), com origem, grau e data. */
export function FichaTuss({ codigo }: { codigo: string }) {
  const q = useQuery({ queryKey: ["tuss_do_sigtap", codigo], queryFn: () => tussDoSigtap(codigo) });
  return (
    <>
    <section aria-labelledby="ficha-tuss" className="ficha-bloco ficha-tuss">
      <h2 id="ficha-tuss">Ligações com a TUSS</h2>
      {q.isError && <p role="alert">Não foi possível ler o mapa TUSS × SIGTAP. Feche e abra o programa de novo; se continuar, avise o projeto.</p>}
      {q.isPending && <Carregando rotulo="Lendo o mapa TUSS" />}
      {q.data && (
        q.data.pares.length === 0 ? (
          <p>Nenhum código TUSS ligado a este procedimento no mapa, que ainda está incompleto.</p>
        ) : (
          <ul aria-label="Códigos TUSS ligados">
            {ordenarPorProximidade(q.data.pares).map((p) => (
              <li key={p.tuss} className="tuss-par">
                <span className="num">{p.tuss}</span>
                <span>{p.termo ?? <span className="ficha-itens__sem">{textoSemTermo(q.data.planilha_instalada)}</span>}</span>
                <DetalheDoPar origem={p.origem} grau={p.grau} data={p.data} />
                {p.fora_da_versao && <span className="tuss-par__aviso">{AVISO_FORA_DA_VERSAO}</span>}
                <Botao variante="discreto" aria-label={`Abrir o item TUSS ${p.tuss}`} onPress={() => ir("consultar", "tuss", p.tuss)}>abrir</Botao>
              </li>
            ))}
          </ul>
        )
      )}
    </section>
    {codigo.startsWith("06") && <MedicamentosTuss codigo={codigo} />}
    </>
  );
}
