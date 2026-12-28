import { useEffect, useState } from "react";
import type { ItemProcedimento } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { inteiro, reais, rotuloCompetencia } from "../../util/formatos";

/** A lista da tela é virtualizada (o papel só levaria as linhas visíveis): o botão busca todos os que passam nos filtros e imprime uma tabela simples. */
export const LIMITE_DA_IMPRESSAO = 3000;

export function ImprimirLista({ descricao, competencia, carregar, total }: {
  /** O que a lista é, para a linha de fonte: `Busca “x”` ou `Procedimentos com CBO 225125`. */
  descricao: string; competencia: string; carregar: () => Promise<ItemProcedimento[]> | ItemProcedimento[]; total: number;
}) {
  const { avisar } = useAvisos();
  const [ocupado, setOcupado] = useState(false);
  const [itens, setItens] = useState<ItemProcedimento[] | null>(null);

  // O papel leva o título da página no cabeçalho; sem isto sai "Consultar". Só durante a impressão.
  useEffect(() => {
    let antes = "";
    const trocar = () => { antes = document.title; document.title = descricao; };
    const voltar = () => { document.title = antes || document.title; };
    window.addEventListener("beforeprint", trocar);
    window.addEventListener("afterprint", voltar);
    return () => { window.removeEventListener("beforeprint", trocar); window.removeEventListener("afterprint", voltar); };
  }, [descricao]);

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
      setItens((await carregar()).slice(0, LIMITE_DA_IMPRESSAO));
    } catch (e) {
      avisar(`Não foi possível preparar a impressão. ${e instanceof Error ? e.message : String(e)}`, "erro");
    } finally {
      setOcupado(false);
    }
  };

  const cortou = total > LIMITE_DA_IMPRESSAO;
  const soNaDescricao = itens?.filter((i) => i.na_descricao).length ?? 0;
  return (
    <>
      <span className="resultados__imprimir"><Botao onPress={() => void imprimir()}>{ocupado ? "Preparando…" : "Imprimir lista"}</Botao></span>
      {itens && (
        <section className="resultados__impressao" aria-label="Lista para impressão">
          <p className="resultados__fonte-impressa">
            {`${descricao} na competência ${rotuloCompetencia(competencia)}: ${inteiro(itens.length)} procedimentos${cortou ? ` dos ${inteiro(total)} encontrados (máximo na impressão: ${inteiro(LIMITE_DA_IMPRESSAO)}; use Exportar para a lista inteira)` : ""}. ${soNaDescricao ? ` ${inteiro(soNaDescricao)} ${soNaDescricao === 1 ? "foi achado" : "foram achados"} só na descrição oficial e ${soNaDescricao === 1 ? "vem marcado" : "vêm marcados"} com (descrição).` : ""} Impressa pelo SIGTAP Aberto (programa não oficial).`}
          </p>
          <table>
            <thead><tr><th>Código</th><th>Nome</th><th>Complexidade</th><th>Instrumentos</th><th>Ambulatorial (SA)</th><th>Hospitalar (SH + SP)</th></tr></thead>
            <tbody>
              {itens.map((i) => (
                <tr key={i.codigo}>
                  <td>{i.codigo_mascarado}</td><td>{i.nome}{i.na_descricao ? " (descrição)" : ""}</td><td>{i.complexidade ?? i.tp_complexidade}</td><td>{i.instrumentos.join(", ")}</td><td>{reais(i.valor_ambulatorial_centavos)}</td><td>{reais(i.valor_hospitalar_centavos)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </>
  );
}
