import { useEffect, useState } from "react";
import type { FimTarefa, Progresso as ProgressoDaTarefa } from "../../api/tipos";
import { Botao } from "../base/Botao";
import { Progresso } from "../base/Progresso";
import { EstadoErro } from "./Estados";
import "./dominio.css";

/** A mesma conta para a barra da tela e para o rodapé: os dois mostram sempre o mesmo número. */
export const porcentagemDe = (p: ProgressoDaTarefa | null) => (p && !p.indeterminado ? Math.round(p.fracao * 100) : undefined);

export interface PainelDeTarefaProps {
  tarefa: { ativa: boolean; progresso: (ProgressoDaTarefa & { fase?: string }) | null; fim: FimTarefa | null };
  aoCancelar: () => void;
  aoTentarDeNovo?: () => void;
}

export function PainelDeTarefa({ tarefa, aoCancelar, aoTentarDeNovo }: PainelDeTarefaProps) {
  const { ativa, progresso, fim } = tarefa;
  const [cancelando, setCancelando] = useState(false);
  useEffect(() => { if (!ativa) setCancelando(false); }, [ativa]);
  if (ativa) {
    const rotulo = progresso?.resumo || "Em andamento";
    const pct = porcentagemDe(progresso);
    // Gravar no banco não é interrompido no meio: o pedido vale quando a gravação termina.
    const gravando = progresso?.fase === "carregando";
    return (
      <div className="tarefa">
        <div className="tarefa__texto">
          <strong>{rotulo}{pct !== undefined && <span className="tarefa__pct"> · {pct}%</span>}</strong>
          {progresso?.mensagem && <span className="tarefa__mensagem">{progresso.mensagem}</span>}
          {cancelando && <span className="tarefa__mensagem" role="status">{gravando ? "Cancelando: termina de gravar no banco e para." : "Cancelando…"}</span>}
        </div>
        <Progresso rotulo={rotulo} valor={pct} />
        <Botao isDisabled={cancelando} onPress={() => { setCancelando(true); aoCancelar(); }}>Cancelar</Botao>
      </div>
    );
  }
  if (fim && !fim.ok && !fim.cancelada) {
    return <EstadoErro mensagem={fim.mensagem} aoTentar={aoTentarDeNovo ?? (() => {})} />;
  }
  return null;
}
