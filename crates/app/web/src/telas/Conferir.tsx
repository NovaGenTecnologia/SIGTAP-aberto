import { Abas } from "../componentes/base/Abas";
import { ConferirRemessa } from "./conferir/ConferirRemessa";
import { VerArquivo } from "./ver/VerArquivo";
import "./telas.css";

export function Conferir() {
  return (
    <div className="tela">
      <h1>Conferir arquivo</h1>
      <Abas rotulo="Conferir arquivo" abas={[
        { id: "ver", rotulo: "Ver arquivo DBF/DBC", conteudo: <VerArquivo /> },
        { id: "conferir", rotulo: "Conferir BPA, APAC e AIH", conteudo: <ConferirRemessa /> },
      ]} />
    </div>
  );
}
