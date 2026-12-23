import { useState } from "react";
import type { ValorAlterado } from "../../api/tipos";
import { Selecao } from "../../componentes/base/Selecao";
import { comSinal, inteiro } from "../../util/formatos";
import { agruparPorGrupo, type ParteDoValor } from "./modelo";

const PARTES: [ParteDoValor, string][] = [["ambulatorial", "Ambulatorial (SA × produção do SIA)"], ["hospitalar", "Hospitalar (SH + SP × AIH do SIH)"]];

const NIVEIS = [{ id: "grupo", rotulo: "Por grupo" }, { id: "subgrupo", rotulo: "Por subgrupo" }];

/** O mesmo impacto da tabela de valores, somado por grupo ou subgrupo do SIGTAP (o código é o dos 2 ou 4 primeiros dígitos). */
export function ImpactoPorGrupo({ valores, temUnidade }: { valores: ValorAlterado[]; temUnidade: boolean }) {
  const [nivel, setNivel] = useState<"grupo" | "subgrupo">("grupo");
  if (valores.length === 0) return null;
  return (
    <section aria-labelledby="mud-grupos" className="mud__bloco">
      <h2 id="mud-grupos" className="mud__secao-grupo">Impacto por {nivel} <span className="mud__dica">somado dos valores alterados; ambulatorial e hospitalar separados</span></h2>
      <Selecao rotulo="Agrupar" itens={NIVEIS} selectedKey={nivel} onSelectionChange={(k) => setNivel(k as "grupo" | "subgrupo")} />
      {PARTES.map(([parte, titulo]) => {
        const linhas = agruparPorGrupo(valores, nivel, parte);
        return (
          <div className="mud__cartao" key={parte}>
            <h3 className="mud__dica">{titulo}</h3>
            {linhas.length === 0 ? <p className="mud__vazio">{`Nenhum valor ${parte === "ambulatorial" ? "ambulatorial" : "hospitalar"} mudou.`}</p> : (
              <div className="mud__rolagem" role="region" aria-label={`Impacto por grupo, ${titulo}`} tabIndex={0}>
                <table className="mud__tabela">
                  <thead>
                    <tr>
                      <th scope="col">{nivel === "grupo" ? "Grupo" : "Subgrupo"}</th>
                      <th scope="col" className="mud__direita">Procedimentos com valor alterado</th>
                      <th scope="col" className="mud__direita">Aumentos</th>
                      <th scope="col" className="mud__direita">Quedas</th>
                      {temUnidade && <th scope="col" className="mud__direita">Impacto na unidade</th>}
                      <th scope="col" className="mud__direita">Impacto na UF</th>
                    </tr>
                  </thead>
                  <tbody>
                    {linhas.map((g) => (
                      <tr key={g.codigo}>
                        <th scope="row">{g.codigo}</th>
                        <td className="num mud__direita">{inteiro(g[parte].mudancas)}</td>
                        <td className="num mud__direita">{inteiro(g[parte].aumentos)}</td>
                        <td className="num mud__direita">{inteiro(g[parte].quedas)}</td>
                        {temUnidade && <td className="num mud__direita">{comSinal(g[parte].impacto_unidade_anual_centavos)}</td>}
                        <td className="num mud__direita">{comSinal(g[parte].impacto_uf_anual_centavos)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        );
      })}
    </section>
  );
}
