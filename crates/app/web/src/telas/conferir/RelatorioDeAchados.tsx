import { useState } from "react";
import { regrasExportadas } from "../../util/formatos";
import type { ReactNode } from "react";
import type { RelatorioDaConferencia, ValorDaRemessa } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { Exportar } from "../consultar/Exportar";
import { contar, filtrar, linhasDeExemplo, onde, planilhaDoRelatorio, ROTULO_DA_SEVERIDADE, rotuloDaCompetencia, type FiltroDeSeveridade } from "./modelo";
import "../telas.css";
import "./conferir.css";

const FILTROS = [
  { id: "todas", rotulo: "Todas" }, { id: "erro", rotulo: "Só erros" },
  { id: "advertencia", rotulo: "Só advertências" }, { id: "informacao", rotulo: "Só informações" },
];

/** Resumo, veredito, filtro e tabela de achados de um relatório do motor de conferência. */
export function RelatorioDeAchados({ relatorio, avisos, valor, arquivo }: { relatorio: RelatorioDaConferencia; avisos?: ReactNode; valor?: ValorDaRemessa | null; arquivo?: string }) {
  const [filtro, setFiltro] = useState<FiltroDeSeveridade>("todas");
  const c = contar(relatorio);
  const achados = filtrar(relatorio.achados, filtro);
  const nconf = achados.filter((a) => a.estado === "nao_confirmada").length;
  const todasNconf = achados.length > 1 && nconf === achados.length;
  return (
    <>
          <p className="conf__fonte-impressa">
            {`Conferência ${relatorio.leiaute}${relatorio.competencia !== null ? `, competência ${rotuloDaCompetencia(relatorio.competencia)}` : ""}. Relatório do SIGTAP Aberto (programa não oficial). Regras não confirmadas ainda não foram provadas com arquivo rejeitado e retorno oficial. Sem dado de paciente.`}
          </p>
          <section className="conf__resumo" aria-label="Resumo da conferência">
            <div className="conf__coluna"><span className="conf__rotulo">Arquivo</span><span className="conf__valor conf__valor--texto">{relatorio.leiaute}</span>{arquivo && <span className="conf__nota conf__nome-arquivo">{arquivo}</span>}<span className="conf__nota">{relatorio.competencia !== null ? `competência ${rotuloDaCompetencia(relatorio.competencia)} · ` : ""}{relatorio.linhas.toLocaleString("pt-BR")} linhas</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Erros</span><span className="conf__valor conf__valor--erro">{c.erro.toLocaleString("pt-BR")}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Advertências</span><span className="conf__valor conf__valor--adv">{c.advertencia.toLocaleString("pt-BR")}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Informações</span><span className="conf__valor">{c.informacao.toLocaleString("pt-BR")}</span></div>
          </section>
          <p className={`conf__veredito${c.erro === 0 && relatorio.linhas > 0 ? " conf__veredito--ok" : ""}`} role="status">
            {relatorio.linhas === 0
              ? "O arquivo não tem linhas: nada foi conferido. Confira se o arquivo certo foi escolhido."
              : c.erro === 0
              ? "Nenhum erro pelas regras desta versão. Advertências ainda merecem revisão antes do envio."
              : `${c.erro.toLocaleString("pt-BR")} erro(s) para corrigir no sistema de origem antes do envio.`}
          </p>
          {avisos}
          <div className="conf__filtro">
            <Selecao rotulo="Mostrar" itens={FILTROS} selectedKey={filtro} onSelectionChange={(k) => setFiltro(k as FiltroDeSeveridade)} />
            <span className="conf__contagem">{achados.length} {achados.length === 1 ? "regra" : "regras"}</span>
            <span className="conf__imprimir"><Botao onPress={() => window.print()}>Imprimir relatório</Botao></span>
            <Exportar nome={`conferencia-${relatorio.leiaute}${relatorio.competencia ? `-${relatorio.competencia}` : ""}`} rotulo="Exportar planilha"
              montar={() => planilhaDoRelatorio(relatorio, valor)} mensagemOk={(pl) => regrasExportadas(pl.abas[1]!.linhas.length)} />
          </div>
          {achados.length === 0 ? (
            <p className="conf__vazio">Nada a mostrar neste filtro.</p>
          ) : (
            <>
            {todasNconf && <p className="conf__nconf conf__nconf--todas">Todas as regras abaixo estão não confirmadas: ainda sem prova com arquivo rejeitado e retorno oficial.</p>}
            <div className="conf__rolagem" tabIndex={0} role="region" aria-label="Achados da conferência">
              <table className="conf__tabela">
                <thead><tr><th>Gravidade</th><th>Regra</th><th>Onde</th><th>O que fazer</th></tr></thead>
                <tbody>
                  {achados.map((a) => (
                    <tr key={`${a.regra}|${a.registro ?? ""}|${a.campo ?? ""}`}>
                      <td><span className={`conf__selo conf__selo--${a.severidade}`}>{ROTULO_DA_SEVERIDADE[a.severidade]}</span></td>
                      <td className="conf__regra">
                        <span className="conf__id">{a.regra}</span>
                        <span>{a.titulo}</span>
                        {a.estado === "nao_confirmada" && !todasNconf && <span className="conf__nconf">regra não confirmada</span>}
                        {a.moterro && <span className="conf__id">MOTERRO {a.moterro}</span>}
                        {a.criticas?.map((c) => (
                          <span key={`${c.fonte}|${c.codigo}`} className="conf__detalhe" title={`${c.nota} ${c.aviso}`}>
                            Crítica {c.fonte_nome} {c.codigo} ({c.grau}): {c.descricao}
                          </span>
                        ))}
                      </td>
                      <td className="conf__onde">
                        {onde(a) && <span>{onde(a)}</span>}
                        <span>{a.ocorrencias.toLocaleString("pt-BR")} ocorrência{a.ocorrencias === 1 ? "" : "s"}{linhasDeExemplo(a) ? ` · ${linhasDeExemplo(a)}` : ""}</span>
                        {a.detalhe && <span className="conf__detalhe">{a.detalhe}</span>}
                      </td>
                      <td>{a.orientacao}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            </>
          )}
    </>
  );
}
