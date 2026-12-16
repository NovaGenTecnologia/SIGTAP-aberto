import { useState } from "react";
import { conferirArquivo, escolherArquivoRemessa, salvarRelatorio } from "../../api/comandos";
import type { ResultadoDaConferencia } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import { contar, filtrar, linhasDeExemplo, nomeDoRelatorio, onde, ROTULO_DA_SEVERIDADE, rotuloDaCompetencia, type FiltroDeSeveridade } from "./modelo";
import "../telas.css";
import "./conferir.css";

const TIPOS = [{ id: "auto", rotulo: "Reconhecer pelo arquivo" }, { id: "bpa", rotulo: "BPA" }, { id: "apac", rotulo: "APAC" }];
const FILTROS = [
  { id: "todas", rotulo: "Todas" }, { id: "erro", rotulo: "Só erros" },
  { id: "advertencia", rotulo: "Só advertências" }, { id: "informacao", rotulo: "Só informações" },
];
const texto = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : "Não foi possível conferir o arquivo.");

export function ConferirRemessa() {
  const { avisar } = useAvisos();
  const [tipo, setTipo] = useState<"auto" | "bpa" | "apac">("auto");
  const [filtro, setFiltro] = useState<FiltroDeSeveridade>("todas");
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaConferencia | null>(null);

  async function escolher() {
    setErro(null);
    try {
      const caminho = await escolherArquivoRemessa();
      if (!caminho) return;
      setLendo(true);
      const r = await conferirArquivo(caminho, tipo);
      setRes(r);
      setFiltro("todas");
    } catch (e) {
      setErro(texto(e));
    } finally {
      setLendo(false);
    }
  }

  async function salvar() {
    if (!res) return;
    try {
      const destino = await salvarRelatorio(nomeDoRelatorio(res.tipo, res.relatorio.competencia), res.texto);
      if (destino) avisar(`Relatório salvo em ${destino}`, "ok");
    } catch (e) {
      avisar(texto(e), "erro");
    }
  }

  const c = res ? contar(res.relatorio) : null;
  const achados = res ? filtrar(res.relatorio.achados, filtro) : [];

  return (
    <div className="tela conf">
      <div className="conf__cabeca">
        <SeloDeConfianca estado="nao-confirmada" />
        <span className="conf__nota">Cada regra só passa a confirmada depois de provada com arquivo rejeitado e retorno oficial.</span>
      </div>
      <p className="conf__lead">
        Confere o arquivo de faturamento (BPA ou APAC) antes do envio: leiaute, controle, contagens e, com o SIGTAP da competência carregado,
        procedimento, instrumento de registro, CBO, CID, sexo e idade. O programa só confere e orienta; não envia nada.
      </p>
      <div className="conf__acoes">
        <Selecao rotulo="Tipo do arquivo" itens={TIPOS} selectedKey={tipo} onSelectionChange={(k) => setTipo(k as "auto" | "bpa" | "apac")} isDisabled={lendo} />
        <Botao variante="primario" onPress={() => void escolher()} carregando={lendo}>{res ? "Conferir outro arquivo" : "Escolher arquivo…"}</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar relatório (.txt)</Botao>}
      </div>
      <AvisoDeLimite>O arquivo é lido só neste computador. O relatório mostra linha, campo e regra, nunca o conteúdo de um campo nem dado de paciente.</AvisoDeLimite>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo="Conferindo o arquivo" />}
      {!lendo && !res && !erro && (
        <EstadoVazio titulo="Nenhum arquivo conferido ainda" descricao="Escolha o arquivo BPA ou APAC gerado pelo seu sistema. A conferência de AIH entra quando o leiaute real do arquivo do hospital for conhecido." />
      )}

      {res && c && !lendo && (
        <>
          <section className="conf__resumo" aria-label="Resumo da conferência">
            <div className="conf__coluna"><span className="conf__rotulo">Arquivo</span><span className="conf__valor conf__valor--texto">{res.relatorio.leiaute}</span><span className="conf__nota">competência {rotuloDaCompetencia(res.relatorio.competencia)} · {res.relatorio.linhas.toLocaleString("pt-BR")} linhas</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Erros</span><span className="conf__valor conf__valor--erro">{c.erro.toLocaleString("pt-BR")}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Advertências</span><span className="conf__valor conf__valor--adv">{c.advertencia.toLocaleString("pt-BR")}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Informações</span><span className="conf__valor">{c.informacao.toLocaleString("pt-BR")}</span></div>
          </section>
          <p className={`conf__veredito${c.erro === 0 ? " conf__veredito--ok" : ""}`} role="status">
            {c.erro === 0
              ? "Nenhum erro pelas regras desta versão. Advertências ainda merecem revisão antes do envio."
              : `${c.erro.toLocaleString("pt-BR")} erro(s) para corrigir no sistema de origem antes do envio.`}
          </p>
          {!res.cruzou_sigtap && (
            <AvisoDeLimite>O cruzamento com o SIGTAP não foi feito: a competência do arquivo não está carregada. Baixe-a em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
          {res.cruzou_sigtap && res.cruzou_cnes === false && (
            <AvisoDeLimite>O cruzamento com o CNES não foi feito: importe o CNES da UF do estabelecimento em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
          <div className="conf__filtro">
            <Selecao rotulo="Mostrar" itens={FILTROS} selectedKey={filtro} onSelectionChange={(k) => setFiltro(k as FiltroDeSeveridade)} />
            <span className="conf__contagem">{achados.length} {achados.length === 1 ? "regra" : "regras"}</span>
          </div>
          {achados.length === 0 ? (
            <p className="conf__vazio">Nada a mostrar neste filtro.</p>
          ) : (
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
                        {a.estado === "nao_confirmada" && <span className="conf__nconf">regra não confirmada</span>}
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
          )}
        </>
      )}
    </div>
  );
}
