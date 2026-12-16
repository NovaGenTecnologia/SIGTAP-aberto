import { Abas } from "../componentes/base/Abas";
import { ConferirRemessa } from "./conferir/ConferirRemessa";
import { ConferirTiss } from "./conferir/ConferirTiss";
import { RevisarTuss } from "./conferir/RevisarTuss";
import { VerArquivo } from "./ver/VerArquivo";
import "./telas.css";

export function Conferir() {
  return (
    <div className="tela">
      <h1>Conferir arquivo</h1>
      <Abas rotulo="Conferir arquivo" abas={[
        { id: "ver", rotulo: "Ver arquivo DBF/DBC", conteudo: <VerArquivo /> },
        { id: "conferir", rotulo: "Conferir BPA e APAC", conteudo: <ConferirRemessa /> },
        { id: "tiss", rotulo: "Conferir XML TISS", conteudo: <ConferirTiss /> },
        { id: "tuss", rotulo: "Revisar TUSS × SIGTAP", conteudo: <RevisarTuss /> },
      ]} />
    </div>
  );
}
