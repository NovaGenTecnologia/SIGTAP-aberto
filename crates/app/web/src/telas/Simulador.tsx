import { CabecalhoDePagina } from "../componentes/dominio/CabecalhoDePagina";
import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { simular } from "../api/comandos";
import type { Simulacao } from "../api/tipos";
import { Botao } from "../componentes/base/Botao";
import { EstadoErro } from "../componentes/dominio/Estados";
import { SeloDeConfianca } from "../componentes/dominio/SeloDeConfianca";
import { ir } from "../shell/rotas";
import { useSessao } from "../shell/sessao";
import { textoDoErro } from "../util/erros";
import { inteiro, reais, rotuloCompetencia } from "../util/formatos";
import { Exportar } from "./consultar/Exportar";
import { lerEntradas, planilhaDaSimulacao } from "./simulador/modelo";
import "./simulador/simulador.css";

const EXEMPLO = "0301010072 10\n0202010643 25";

function CodigoLink({ codigo }: { codigo: string }) {
  return <a className="sim__codigo" href={`#/consultar/${codigo}`} onClick={(e) => { e.preventDefault(); ir("consultar", codigo); }}>{codigo}</a>;
}

export function Simulador() {
  const { competencia } = useSessao();
  const [texto, setTexto] = useState("");
  const [erros, setErros] = useState<string[]>([]);
  const roda = useMutation({ mutationFn: (e: ReturnType<typeof lerEntradas>["entradas"]) => simular(e, competencia ?? undefined) });

  const calcular = () => {
    const leitura = lerEntradas(texto);
    setErros(leitura.erros);
    if (leitura.erros.length > 0) return;
    if (leitura.entradas.length === 0) { setErros(["Informe ao menos um procedimento com a quantidade, uma linha para cada, como em 0301010072 10."]); return; }
    roda.mutate(leitura.entradas);
  };
  // Linha com erro ou cálculo que falhou: o resultado anterior sai da tela (não vale para as linhas de agora).
  const s: Simulacao | undefined = roda.isError || erros.length > 0 ? undefined : roda.data;

  return (
    <div className="sim">
      <CabecalhoDePagina titulo="Simulador de produção" acoes={s && (<>
        <Botao onPress={() => window.print()}>Imprimir</Botao>
        <Exportar montar={() => planilhaDaSimulacao(s)} nome="simulacao" mensagemOk={(p) => `${inteiro(p.abas[0]?.linhas.length ?? 0)} procedimentos exportados.`} />
      </>)} />
      <section className="sim__entrada" aria-label="Procedimentos a simular">
        <label className="campo__rotulo" htmlFor="sim-texto">Procedimentos e quantidades</label>
        <textarea id="sim-texto" className="campo__entrada sim__texto" rows={8} value={texto} placeholder={EXEMPLO} aria-describedby="sim-ajuda"
          onChange={(e) => setTexto(e.target.value)} />
        <p id="sim-ajuda" className="sim__ajuda">Uma linha por procedimento: código e quantidade. O valor vem do SIGTAP da competência escolhida no topo{competencia ? ` (${rotuloCompetencia(competencia)})` : ""}.</p>
        {erros.length > 0 && <ul className="sim__erros" role="alert">{erros.map((e) => <li key={e}>{e}</li>)}</ul>}
        <div><Botao variante="primario" carregando={roda.isPending} onPress={calcular}>{roda.isPending ? "Calculando…" : "Simular"}</Botao></div>
      </section>
      {roda.isError && <EstadoErro mensagem={textoDoErro(roda.error, "Não foi possível calcular a simulação.")} aoTentar={calcular} />}
      {s && <Resultado s={s} />}
    </div>
  );
}

function Resultado({ s }: { s: Simulacao }) {
  const comAviso = s.itens.filter((i) => i.avisos.length > 0);
  return (
    <section className="sim__resultado" aria-label="Resultado da simulação">
      <p className="sim__fonte">{`Competência ${rotuloCompetencia(s.competencia)}. ${s.aviso} Gerado pelo SIGTAP Aberto (programa não oficial).`}</p>
      <div className="sim__totais">
        <div><span className="sim__rotulo">Ambulatorial (SA)</span><span className="sim__numero">{reais(s.total_ambulatorial)}</span></div>
        <div><span className="sim__rotulo">Hospitalar (SH + SP)</span><span className="sim__numero">{reais(s.total_hospitalar)}</span></div>
      </div>
      {s.nao_encontrados.length > 0 && (
        <p className="sim__atencao" role="status">{`Fora dos totais, sem vigência nesta competência: ${s.nao_encontrados.join(", ")}. Confira o código ou escolha outra competência.`}</p>
      )}
      <div className="sim__rolagem" tabIndex={0} role="region" aria-label="Itens simulados">
        <table className="sim__tabela">
          <thead><tr><th>Procedimento</th><th className="sim__dir">Qtd.</th><th className="sim__dir">SA unit.</th><th className="sim__dir">SH unit.</th><th className="sim__dir">SP unit.</th><th className="sim__dir">Ambulatorial (SA)</th><th className="sim__dir">Hospitalar (SH + SP)</th></tr></thead>
          <tbody>
            {s.itens.map((i) => (
              <tr key={i.codigo}>
                <td><CodigoLink codigo={i.codigo} /> <span>{i.nome}</span>{i.financiamento && <span className="sim__fin">{`Financiamento ${i.financiamento}`}</span>}</td>
                <td className="sim__dir">{inteiro(i.quantidade)}</td>
                <td className="sim__dir">{reais(i.sa_unitario)}</td><td className="sim__dir">{reais(i.sh_unitario)}</td><td className="sim__dir">{reais(i.sp_unitario)}</td>
                <td className="sim__dir sim__forte">{reais(i.sa)}</td><td className="sim__dir sim__forte">{reais(i.hospitalar)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {([["Por financiamento: ambulatorial (SA)", s.por_financiamento], ["Por financiamento: hospitalar (SH + SP)", s.por_financiamento_hospitalar ?? {}]] as const).map(([titulo, mapa]) => Object.keys(mapa).length > 0 && (
        <div className="sim__bloco" key={titulo}>
          <h2>{titulo}</h2>
          <ul className="sim__lista">{Object.entries(mapa).map(([f, v]) => <li key={f}><span>{f ? `Financiamento ${f}` : "Sem financiamento informado"}</span><span>{reais(v)}</span></li>)}</ul>
        </div>
      ))}
      {(comAviso.length > 0 || s.incompativeis.length > 0) && (
        <div className="sim__bloco">
          <h2>Avisos <SeloDeConfianca estado="nao-confirmada" texto="Regras não confirmadas" /></h2>
          <p className="sim__ajuda">Quantidade máxima e incompatibilidades vêm do SIGTAP e não foram provadas com rejeição real: trate como pista.</p>
          <ul className="sim__avisos">
            {comAviso.flatMap((i) => i.avisos.map((a) => <li key={`${i.codigo}-${a}`}><CodigoLink codigo={i.codigo} /> {a}</li>))}
            {s.incompativeis.map((p) => <li key={`${p.a}-${p.b}`}><CodigoLink codigo={p.a} /> e <CodigoLink codigo={p.b} /> são marcados como incompatíveis no SIGTAP. Regra não confirmada.</li>)}
          </ul>
        </div>
      )}
    </section>
  );
}
