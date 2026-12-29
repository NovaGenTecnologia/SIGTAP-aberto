import { useEffect, useRef } from "react";
import { cnesBaixar, cnesImportar } from "../../api/comandos";
import { Botao } from "../../componentes/base/Botao";
import { EstadoErro } from "../../componentes/dominio/Estados";
import { PainelDeTarefa } from "../../componentes/dominio/PainelDeTarefa";
import { useAcaoDeTarefa, type Tarefa } from "../../dados/acaoDeTarefa";

export function PassoCnes({ tarefa, uf, escopo, aoIniciarBusca, aoDepois }: { tarefa: Tarefa; uf: string; escopo?: string; aoIniciarBusca: () => void; aoDepois: () => void }) {
  const { erro, escolhendo, executar, daPasta, falhou } = useAcaoDeTarefa(tarefa);
  // Só o suficiente para escolher a unidade; o restante do CNES entra na fila depois (ver Assistente).
  const baixar = () => { aoIniciarBusca(); void executar(() => cnesBaixar(uf, { fase: "busca", escopo })); };
  const cancelar = () => void tarefa.cancelar();

  // Começa sozinho ao abrir o passo: o estado já foi escolhido. O ref impede um segundo disparo ao re-renderizar.
  const comecou = useRef(false);
  useEffect(() => {
    if (comecou.current) return;
    comecou.current = true;
    baixar();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const parado = !tarefa.ativa;
  const cancelada = parado && !!tarefa.fim?.cancelada;
  return (
    <div className="passo">
      {tarefa.ativa && <PainelDeTarefa tarefa={tarefa} aoCancelar={cancelar} />}
      {tarefa.ativa && (
        <div className="passo__acoes">
          <Botao onPress={aoDepois}>Escolher a unidade depois</Botao>
        </div>
      )}
      {parado && falhou && <PainelDeTarefa tarefa={tarefa} aoCancelar={cancelar} aoTentarDeNovo={baixar} />}
      {parado && erro && <EstadoErro mensagem={erro} aoTentar={baixar} />}
      {cancelada && !erro && (
        <>
          <p role="status">Download cancelado. O que já veio fica guardado.</p>
          <div className="passo__acoes">
            <Botao variante="primario" onPress={baixar}>Baixar de novo</Botao>
          </div>
        </>
      )}
      {parado && (falhou || erro || cancelada) && (
        <div className="passo__acoes">
          <Botao onPress={() => void daPasta((pasta) => cnesImportar(pasta, uf))} isDisabled={escolhendo}>Escolher pasta com os arquivos</Botao>
        </div>
      )}
    </div>
  );
}
