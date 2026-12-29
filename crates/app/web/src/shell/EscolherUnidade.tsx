import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { unidadeDefinir, unidadesBuscar } from "../api/comandos";
import { useAvisos } from "../componentes/base/Avisos";
import { Botao } from "../componentes/base/Botao";
import { CampoBusca } from "../componentes/base/CampoBusca";
import { Dialogo } from "../componentes/base/Dialogo";
import { useTarefaAtiva } from "../dados/tarefas";
import { textoDoErro } from "../util/erros";
import { useDebounce } from "./useDebounce";

/** Pedido para abrir a escolha de unidade de qualquer tela (o Topo escuta). */
export const EVENTO_ESCOLHER_UNIDADE = "sa:escolher-unidade";
export const pedirEscolhaDeUnidade = () => window.dispatchEvent(new Event(EVENTO_ESCOLHER_UNIDADE));

/** Escolhe a unidade do usuário pelo nome ou CNES, a qualquer momento (não só no assistente da primeira execução). */
export function EscolherUnidade({ aberto, aoFechar }: { aberto: boolean; aoFechar: () => void }) {
  const cliente = useQueryClient();
  const { avisar } = useAvisos();
  const cnesBaixando = useTarefaAtiva("cnes").ativa;
  const [texto, setTexto] = useState("");
  const busca = useDebounce(texto.trim(), 250);
  const achados = useQuery({ queryKey: ["unidades-buscar", busca], queryFn: () => unidadesBuscar(busca), enabled: aberto && busca.length >= 2 });

  async function usar(uf: string, cnes: string) {
    try {
      await unidadeDefinir(uf, cnes);
      await cliente.invalidateQueries();
      setTexto("");
      aoFechar();
    } catch (e) { avisar(textoDoErro(e, "Não foi possível definir esta unidade."), "erro"); }
  }

  return (
    <Dialogo titulo="Qual é a sua unidade?" aberto={aberto} aoFechar={aoFechar}>
      <div className="atualizacoes">
        <p>Busque pelo nome ou pelo número do CNES. Sem resultado? Baixe o CNES da sua UF em Dados.</p>
        {cnesBaixando && <p role="status">O CNES ainda está baixando. A busca acha as unidades quando terminar.</p>}
        <CampoBusca rotulo="Buscar estabelecimento por nome ou CNES" value={texto} onChange={setTexto} />
        {busca.length >= 2 && achados.data && (achados.data.length === 0
          ? <p>Nenhum estabelecimento encontrado para «{busca}»</p>
          : (
            <ul aria-label="Resultados da busca" className="atualizacoes">
              {achados.data.map((e) => (
                <li key={`${e.uf}:${e.cnes}`} className="atualizacoes__linha">
                  <div>
                    <strong>{e.nome.trim() ? e.nome : `CNES ${e.cnes}`}</strong><br />
                    <span className="atualizacoes__detalhe">{[`${e.municipio_nome ? `${e.municipio_nome} ` : ""}(${e.uf})`, `CNES ${e.cnes}`, e.tipo_nome].filter(Boolean).join(" · ")}</span>
                  </div>
                  <Botao onPress={() => void usar(e.uf, e.cnes)} aria-label={`Utilizar ${e.nome.trim() ? e.nome : `CNES ${e.cnes}`}`}>Utilizar</Botao>
                </li>
              ))}
            </ul>
          ))}
      </div>
    </Dialogo>
  );
}
