import { useState } from "react";
import type { ValorAlterado } from "../../api/tipos";
import { comSinal, percentual, reais } from "../../util/formatos";
import { ir } from "../../shell/rotas";
import { parteMudou, valoresDoProcedimento, variacoesDoValor, type ParteDoValor } from "./modelo";

const PRIMEIRAS = 10;

export function SelosDeAfeta({ produz, apta }: { produz: boolean; apta: boolean | null }) {
  if (!produz && !apta) return null;
  return (
    <span className="mud__selos">
      {produz && <span className="mud__selo mud__selo--produz">produz</span>}
      {apta && <span className="mud__selo mud__selo--apta">{produz ? "apta" : "apta, não produz"}</span>}
    </span>
  );
}

/** Antes → depois de uma parte (SA ou SH + SP); só mostra a seta se aquela parte mudou. */
function ValorDaParte({ v, parte }: { v: ValorAlterado; parte: ParteDoValor }) {
  const antes = valoresDoProcedimento(v.antes)[parte], depois = valoresDoProcedimento(v.depois)[parte];
  if (!parteMudou(v.antes, v.depois, parte)) return <span className="num">{reais(depois)}</span>;
  // Quebra só no "→": "antes →" e "depois" ficam inteiros, para a coluna caber em 1366 px sem rolagem horizontal.
  return <span><span className="num mud__nb">{reais(antes)} →</span> <strong className="num mud__nb mud__forte">{reais(depois)}</strong></span>;
}

function Variacao({ v, parte }: { v: ValorAlterado; parte: ParteDoValor }) {
  const p = parteMudou(v.antes, v.depois, parte) ? variacoesDoValor(v.antes, v.depois)[parte] : null;
  if (p === null) return <span>—</span>;
  const r = Math.round(p);
  return <span>{r > 0 ? "+" : ""}{percentual(p)}</span>;
}

function Impacto({ centavos }: { centavos: number }) {
  return <span className={`num mud__impacto${centavos < 0 ? " mud__impacto--queda" : ""}`}>{comSinal(centavos)}</span>;
}

/** Valores alterados da tabela, na ordem do Rust (maior impacto na UF primeiro); as dez primeiras e o resto sob demanda. */
export function TabelaDeValores({ valores, soAfeta, soAumento = false }: { valores: ValorAlterado[]; soAfeta: boolean; soAumento?: boolean }) {
  const [todas, setTodas] = useState(false);
  if (valores.length === 0) {
    return <p className="mud__vazio">{soAumento ? "Nenhum valor subiu entre as duas competências" : soAfeta ? "Nada nesta mudança afeta a sua unidade" : "Nenhum valor mudou entre as duas competências"}</p>;
  }
  const visiveis = todas ? valores : valores.slice(0, PRIMEIRAS);
  return (
    <div className="mud__cartao">
      <div className="mud__rolagem" role="region" aria-label="Valores alterados, tabela" tabIndex={0}>
        <table className="mud__tabela mud__tabela--valores">
          <thead>
            <tr>
              <th scope="col">Procedimento</th>
              <th scope="col" className="mud__direita">Ambulatorial (SA), antes → depois</th>
              <th scope="col" className="mud__direita mud__col-var">Variação SA</th>
              <th scope="col" className="mud__direita">Hospitalar (SH + SP), antes → depois</th>
              <th scope="col" className="mud__direita mud__col-var">Variação SH + SP</th>
              <th scope="col" className="mud__direita">Impacto na unidade</th>
              <th scope="col" className="mud__direita">Impacto na UF</th>
              <th scope="col">Afeta</th>
            </tr>
          </thead>
          <tbody>
            {visiveis.map((v) => (
              <tr key={v.procedimento}>
                <th scope="row" className="mud__proc">
                  <a className="mud__codigo" href={`#/consultar/${v.procedimento}`} onClick={(e) => { e.preventDefault(); ir("consultar", v.procedimento); }}>{v.procedimento}</a>
                  {v.nome && <span className="mud__nome">{v.nome}</span>}
                </th>
                <td className="mud__direita mud__par"><ValorDaParte v={v} parte="ambulatorial" /><span className="mud__var-linha"><Variacao v={v} parte="ambulatorial" /></span></td>
                <td className="num mud__direita mud__col-var"><Variacao v={v} parte="ambulatorial" /></td>
                <td className="mud__direita mud__par"><ValorDaParte v={v} parte="hospitalar" /><span className="mud__var-linha"><Variacao v={v} parte="hospitalar" /></span></td>
                <td className="num mud__direita mud__col-var"><Variacao v={v} parte="hospitalar" /></td>
                <td className="mud__direita"><Impacto centavos={v.impacto_unidade_anual_centavos} /></td>
                <td className="mud__direita"><Impacto centavos={v.impacto_uf_anual_centavos} /></td>
                <td><SelosDeAfeta produz={v.unidade_produz} apta={v.unidade_apta} /></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {!todas && valores.length > PRIMEIRAS && (
        <button type="button" className="mud__mais" onClick={() => setTodas(true)}>Ver mais {valores.length - PRIMEIRAS} {valores.length - PRIMEIRAS === 1 ? "valor" : "valores"}</button>
      )}
    </div>
  );
}
