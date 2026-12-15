import { EstadoVazio } from "../componentes/dominio/Estados";
import { Abas } from "../componentes/base/Abas";
import { SeloDeConfianca } from "../componentes/dominio/SeloDeConfianca";
import { VerArquivo } from "./ver/VerArquivo";
import "./telas.css";

export function Conferir() {
  return (
    <div className="tela">
      <h1>Conferir arquivo</h1>
      <Abas rotulo="Conferir arquivo" abas={[
        { id: "ver", rotulo: "Ver arquivo DBF/DBC", conteudo: <VerArquivo /> },
        {
          id: "conferir", rotulo: "Conferir BPA, APAC e AIH",
          conteudo: (
            <>
              <SeloDeConfianca estado="nao-confirmada" />
              <EstadoVazio titulo="Conferência de BPA, APAC e AIH" descricao="Em desenvolvimento. Cada regra só passa a confirmada depois de provada com arquivo rejeitado e retorno oficial." />
            </>
          ),
        },
      ]} />
    </div>
  );
}
