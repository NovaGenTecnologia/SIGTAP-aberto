import { CabecalhoDePagina } from "../componentes/dominio/CabecalhoDePagina";
import { Abas } from "../componentes/base/Abas";
import { ConferirRemessa } from "./conferir/ConferirRemessa";
import { CompararRemessas } from "./conferir/CompararRemessas";
import { ConferirTiss } from "./conferir/ConferirTiss";
import { RevisarTuss } from "./conferir/RevisarTuss";
import { VerArquivo } from "./ver/VerArquivo";
import "./telas.css";

export function Conferir() {
  return (
    <div className="tela">
      <CabecalhoDePagina titulo="Conferir arquivo" />
      <Abas rotulo="Conferir arquivo" abas={[
        { id: "ver", rotulo: "Ver arquivo DBF/DBC", conteudo: <VerArquivo /> },
        { id: "conferir", rotulo: "Conferir BPA e APAC", conteudo: <ConferirRemessa /> },
        { id: "comparar", rotulo: "Comparar remessas", conteudo: <CompararRemessas /> },
        { id: "tiss", rotulo: "Conferir XML TISS", conteudo: <ConferirTiss /> },
        { id: "tuss", rotulo: "Revisar TUSS × SIGTAP", conteudo: <RevisarTuss /> },
      ]} />
    </div>
  );
}
