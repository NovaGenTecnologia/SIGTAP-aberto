import { Fragment, useState } from "react";
import { conferirArquivo, escolherArquivoRemessa, escolherArquivosRemessa, salvarRelatorio } from "../../api/comandos";
import type { ResultadoDaConferencia } from "../../api/tipos";
import { reais } from "../../util/formatos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { RelatorioDeAchados } from "./RelatorioDeAchados";
import { ValorDaProducao } from "./ValorDaProducao";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import { Exportar } from "../consultar/Exportar";
import { apacNaoVerificadas, contar, nomeDoRelatorio, planilhaAgregadaDoLote, planilhaDoLote, resumoPorRegra, rotuloDaCompetencia, ROTULO_DA_SEVERIDADE } from "./modelo";
import "../telas.css";
import "./conferir.css";
import { textoDoErro } from "../../util/erros";

const TIPOS = [{ id: "auto", rotulo: "Reconhecer pelo arquivo" }, { id: "bpa", rotulo: "BPA" }, { id: "apac", rotulo: "APAC" }, { id: "raas", rotulo: "RAAS" }, { id: "ciha", rotulo: "CIHA" }];
const texto = (e: unknown) => textoDoErro(e, "Não foi possível conferir o arquivo.");

/** Nome de arquivo com ponto de quebra depois de _ . - (a impressão não quebra no meio da palavra). */
function comPontosDeQuebra(nome: string) {
  return nome.split(/(?<=[_.-])/).map((parte, i) => <Fragment key={i}>{i > 0 && <wbr />}{parte}</Fragment>);
}

export function ConferirRemessa() {
  const { avisar } = useAvisos();
  const [tipo, setTipo] = useState<"auto" | "bpa" | "apac" | "raas" | "ciha">("auto");
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaConferencia | null>(null);
  // Conferência em lote: um item por arquivo, na ordem escolhida; um arquivo com problema não derruba os outros.
  const [lote, setLote] = useState<{ nome: string; res?: ResultadoDaConferencia; erro?: string }[]>([]);
  const [andamento, setAndamento] = useState<string | null>(null);

  async function escolherVarios() {
    setErro(null);
    try {
      const caminhos = await escolherArquivosRemessa();
      if (caminhos.length === 0) return;
      setLendo(true);
      setRes(null);
      const itens: typeof lote = [];
      setLote(itens);
      for (const [i, caminho] of caminhos.entries()) {
        const nome = caminho.split(/[\\/]/).pop() ?? caminho;
        setAndamento(`Conferindo ${i + 1} de ${caminhos.length}: ${nome}`);
        try {
          itens.push({ nome, res: await conferirArquivo(caminho, tipo) });
        } catch (e) {
          itens.push({ nome, erro: texto(e) });
        }
        setLote([...itens]);
      }
      if (itens.length === 1 && itens[0]!.res) setRes(itens[0]!.res);
    } catch (e) {
      setErro(texto(e));
    } finally {
      setLendo(false);
      setAndamento(null);
    }
  }

  async function escolher() {
    setErro(null);
    setLote([]);
    try {
      const caminho = await escolherArquivoRemessa();
      if (!caminho) return;
      setLendo(true);
      const r = await conferirArquivo(caminho, tipo);
      setRes(r);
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

  return (
    <div className="tela conf">
      <div className="conf__cabeca">
        <SeloDeConfianca estado="nao-confirmada" />
        <span className="conf__nota">Cada regra só passa a confirmada depois de provada com arquivo rejeitado e retorno oficial.</span>
      </div>
      <p className="conf__lead">
        Confere o arquivo de faturamento (BPA, APAC, RAAS ou CIHA) antes do envio: leiaute, controle, contagens e, com o SIGTAP da competência carregado,
        procedimento, instrumento de registro, CBO, CID, sexo e idade. O programa só confere e orienta; não envia nada.
      </p>
      <div className="conf__acoes">
        <Selecao rotulo="Tipo do arquivo" itens={TIPOS} selectedKey={tipo} onSelectionChange={(k) => setTipo(k as "auto" | "bpa" | "apac" | "raas" | "ciha")} isDisabled={lendo} />
        <Botao variante="primario" onPress={() => void escolher()} carregando={lendo}>{res ? "Conferir outro arquivo" : "Escolher arquivo…"}</Botao>
        <Botao onPress={() => void escolherVarios()} isDisabled={lendo}>Conferir vários arquivos…</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar relatório (.txt)</Botao>}
      </div>
      <AvisoDeLimite>O arquivo é lido só neste computador. O relatório mostra linha, campo e regra, nunca o conteúdo de um campo nem dado de paciente.</AvisoDeLimite>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo={andamento ?? "Conferindo o arquivo"} />}
      {lote.length > 1 && (
        <section aria-label="Resumo dos arquivos conferidos" className="conf__rolagem">
          <table className="conf__tabela conf__tabela--lote">
            <thead><tr><th className="conf__col-arquivo">Arquivo</th><th>Tipo</th><th>Competência</th><th>Erros</th><th>Advertências</th><th className="conf__col-valor">Valor SIGTAP (SA)</th><th></th></tr></thead>
            <tbody>
              {lote.map((it, i) => {
                const c = it.res ? contar(it.res.relatorio) : null;
                return (
                  <tr key={`${it.nome}|${i}`}>
                    <td className="conf__col-arquivo">{comPontosDeQuebra(it.nome)}</td>
                    {it.res && c
                      ? <><td>{it.res.tipo.toUpperCase()}</td><td>{rotuloDaCompetencia(it.res.relatorio.competencia)}</td><td>{c.erro.toLocaleString("pt-BR")}</td><td>{c.advertencia.toLocaleString("pt-BR")}</td><td className="conf__col-valor">{it.res.valor ? reais(it.res.valor.simulacao.total_ambulatorial) : "—"}{Number(apacNaoVerificadas(it.res)) > 0 && <span role="alert" className="conf__aviso-apac">{` · atenção: ${apacNaoVerificadas(it.res)} APAC sem principal ou sem corpo (regra dos secundários não verificada)`}</span>}</td>
                          <td><Botao onPress={() => setRes(it.res!)}>{`Ver relatório de ${it.nome}`}</Botao></td></>
                      : <td colSpan={6}>{it.erro}</td>}
                  </tr>
                );
              })}
            </tbody>
          </table>
        </section>
      )}
      {lote.length > 1 && !lendo && (() => {
        const feitos = lote.flatMap((it) => (it.res ? [it.res] : []));
        const regras = resumoPorRegra(feitos);
        if (feitos.length === 0) return null;
        return (
          <section aria-label="Resumo por regra de todos os arquivos" className="conf__rolagem">
            <p className="conf__fonte-impressa">{`Conferência de ${feitos.length} arquivos. Relatório do SIGTAP Aberto (programa não oficial, gerado neste computador). As regras marcadas como não confirmadas ainda não foram provadas com arquivo rejeitado e retorno oficial. Não traz dado de paciente.`}</p>
            <div className="conf__filtro">
              <span className="conf__contagem">{regras.length} {regras.length === 1 ? "regra" : "regras"} em {feitos.length} arquivos</span>
              <span className="conf__imprimir"><Botao onPress={() => window.print()}>Imprimir resumo do lote</Botao></span>
              <Exportar nome="conferencia-lote-por-regra" rotulo="Exportar lote por arquivo e regra" montar={() => planilhaAgregadaDoLote(feitos)} mensagemOk={(pl) => `${pl.abas[0]!.linhas.length} linhas exportadas.`} />
              <Exportar nome="conferencia-varios-arquivos" rotulo="Exportar resumo do lote" montar={() => planilhaDoLote(feitos)} mensagemOk={(pl) => `${pl.abas[1]!.linhas.length} regras exportadas.`} />
            </div>
            {regras.length === 0 ? <p className="conf__vazio">Nenhuma regra disparou em nenhum arquivo.</p> : (
              <table className="conf__tabela">
                <thead><tr><th>Gravidade</th><th>Regra</th><th>Título</th><th>Ocorrências</th><th>Arquivos</th></tr></thead>
                <tbody>
                  {regras.map((r) => (
                    <tr key={r.regra}>
                      <td><span className={`conf__selo conf__selo--${r.severidade}`}>{ROTULO_DA_SEVERIDADE[r.severidade]}</span></td>
                      <td className="conf__regra">{r.regra}</td><td>{r.titulo}</td>
                      <td>{r.ocorrencias.toLocaleString("pt-BR")}</td><td>{`${r.arquivos} de ${feitos.length}`}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </section>
        );
      })()}
      {!lendo && !res && !erro && lote.length === 0 && (
        <EstadoVazio titulo="Nenhum arquivo conferido ainda" descricao="Escolha o arquivo BPA, APAC, RAAS ou CIHA gerado pelo seu sistema. A conferência de AIH entra quando o leiaute real do arquivo do hospital for conhecido." />
      )}

      {res && !lendo && (
        <RelatorioDeAchados relatorio={res.relatorio} valor={res.valor} avisos={<>
          {res.valor && <ValorDaProducao valor={res.valor} />}
          {res.tipo === "ciha" && (
            <AvisoDeLimite>A CIHA é conferida só pela estrutura do arquivo (leiaute, datas, obrigatórios e coerência entre campos). O cruzamento com o SIGTAP e com o CNES ainda não existe para este tipo.</AvisoDeLimite>
          )}
          {res.tipo !== "ciha" && !res.cruzou_sigtap && (
            <AvisoDeLimite>O cruzamento com o SIGTAP não foi feito: a competência do arquivo não está carregada. Baixe-a em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
          {res.tipo !== "ciha" && res.cruzou_sigtap && res.cruzou_cnes === false && (
            <AvisoDeLimite>O cruzamento com o CNES não foi feito: importe o CNES da UF do estabelecimento em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
        </>} />
      )}
    </div>
  );
}
