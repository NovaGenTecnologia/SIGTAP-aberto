import { useEffect, useState } from "react";
import { buscarExportar } from "../../api/comandos";
import type { FiltrosDaBusca, ItemProcedimento } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { inteiro, reais, rotuloCompetencia } from "../../util/formatos";

/** A lista da tela é virtualizada (o papel só levaria as linhas visíveis): o botão busca todos os que passam nos filtros e imprime uma tabela simples. */
export const LIMITE_DA_IMPRESSAO = 3000;

export function ImprimirLista({ consulta, filtros, competencia, itensDaTela, paginas, total }: {
  consulta: string; filtros: FiltrosDaBusca; competencia: string; itensDaTela: ItemProcedimento[]; paginas: number; total: number;
}) {
  const { avisar } = useAvisos();
  const [ocupado, setOcupado] = useState(false);
  const [itens, setItens] = useState<ItemProcedimento[] | null>(null);

  // A tabela de impressão precisa estar no documento antes de abrir a impressão.
  useEffect(() => {
    if (!itens) return;
    const quadro = requestAnimationFrame(() => { window.print(); setItens(null); });
    return () => cancelAnimationFrame(quadro);
  }, [itens]);

  const imprimir = async () => {
    if (ocupado) return;
    setOcupado(true);
    try {
      const todos = paginas > 1 ? (await buscarExportar(consulta, filtros, competencia)).procedimentos : itensDaTela;
      setItens(todos.slice(0, LIMITE_DA_IMPRESSAO));
    } catch (e) {
      avisar(`Não foi possível preparar a impressão. ${e instanceof Error ? e.message : String(e)}`, "erro");
    } finally {
      setOcupado(false);
    }
  };

  const cortou = total > LIMITE_DA_IMPRESSAO;
  return (
    <>
      <span className="resultados__imprimir"><Botao onPress={() => void imprimir()}>{ocupado ? "Preparando…" : "Imprimir lista"}</Botao></span>
      {itens && (
        <section className="resultados__impressao" aria-label="Lista para impressão">
          <p className="resultados__fonte-impressa">
            {`Busca “${consulta}” na competência ${rotuloCompetencia(competencia)}: ${inteiro(itens.length)} procedimentos${cortou ? ` dos ${inteiro(total)} encontrados (a impressão leva no máximo ${inteiro(LIMITE_DA_IMPRESSAO)}; refine a busca ou use Exportar)` : ""}. Impressa pelo SIGTAP Aberto (programa não oficial, gerado neste computador).`}
          </p>
          <table>
            <thead><tr><th>Código</th><th>Nome</th><th>Complexidade</th><th>Instrumentos</th><th>Valor total</th></tr></thead>
            <tbody>
              {itens.map((i) => (
                <tr key={i.codigo}>
                  <td>{i.codigo_mascarado}</td><td>{i.nome}</td><td>{i.complexidade ?? i.tp_complexidade}</td><td>{i.instrumentos.join(", ")}</td><td>{reais(i.valor_total_centavos)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </>
  );
}
