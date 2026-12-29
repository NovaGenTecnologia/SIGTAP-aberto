import { Abas } from "../../componentes/base/Abas";
import { useTarefaAtiva } from "../../dados/tarefas";
import { AbaCmed } from "./AbaCmed";
import { AbaCnes } from "./AbaCnes";
import { AbaProducao } from "./AbaProducao";
import { AbaSigtap } from "./AbaSigtap";
import { AbaTiss } from "./AbaTiss";
import { AbaTuss } from "./AbaTuss";
import { CabecalhoDados } from "./CabecalhoDados";
import { MaisDados } from "./MaisDados";
import { ManterArquivos } from "./ManterArquivos";
import "./dados.css";

export function Dados() {
  const sigtap = useTarefaAtiva("sigtap");
  const cnes = useTarefaAtiva("cnes");
  const producao = useTarefaAtiva("producao");
  return (
    <div className="dados">
      <CabecalhoDados ocupado={sigtap.ativa} acoes={<><ManterArquivos /><MaisDados tarefa={sigtap} /></>} />
      <Abas
        rotulo="Tipo de dado"
        abas={[
          { id: "sigtap", rotulo: "SIGTAP", conteudo: <AbaSigtap tarefa={sigtap} /> },
          { id: "cnes", rotulo: "CNES", conteudo: <AbaCnes tarefa={cnes} /> },
          { id: "producao", rotulo: "Produção", conteudo: <AbaProducao tarefa={producao} /> },
          { id: "tuss", rotulo: "TUSS", conteudo: <AbaTuss /> },
          { id: "cmed", rotulo: "Medicamentos", conteudo: <AbaCmed /> },
          { id: "tiss", rotulo: "TISS", conteudo: <AbaTiss /> },
        ]}
      />
    </div>
  );
}
