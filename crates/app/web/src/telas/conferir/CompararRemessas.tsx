import { useState } from "react";
import { compararRemessas, escolherArquivoRemessa, salvarRelatorio } from "../../api/comandos";
import type { DiferencaDeRegra, ResultadoDaComparacao } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import { textoDoErro } from "../../util/erros";
import { reais } from "../../util/formatos";
import { Exportar } from "../consultar/Exportar";
import { contar, mudanca, planilhaDaComparacao, ROTULO_DA_SEVERIDADE, rotuloDaCompetencia } from "./modelo";
import "../telas.css";
import "./conferir.css";

const TIPOS = [{ id: "auto", rotulo: "Reconhecer pelos arquivos" }, { id: "bpa", rotulo: "BPA" }, { id: "apac", rotulo: "APAC" }, { id: "raas", rotulo: "RAAS" }, { id: "ciha", rotulo: "CIHA" }];
const texto = (e: unknown) => textoDoErro(e, "Não foi possível comparar as remessas.");
type Tipo = "auto" | "bpa" | "apac" | "raas" | "ciha";

function Grupo({ titulo, vazio, itens }: { titulo: string; vazio: string; itens: DiferencaDeRegra[] }) {
  return (
    <section aria-label={titulo} className="conf__rolagem">
      <h3 className="conf__valor-titulo">{`${titulo} (${itens.length})`}</h3>
      {itens.length === 0 ? <p className="conf__vazio">{vazio}</p> : (
        <table className="conf__tabela">
          <thead><tr><th>Gravidade</th><th>Regra</th><th>Onde</th><th>Ocorrências (antes → depois)</th></tr></thead>
          <tbody>
            {itens.map((d) => (
              <tr key={`${d.regra}|${d.registro ?? ""}|${d.campo ?? ""}`}>
                <td><span className={`conf__selo conf__selo--${d.severidade}`}>{ROTULO_DA_SEVERIDADE[d.severidade]}</span></td>
                <td className="conf__regra"><span className="conf__id">{d.regra}</span><span>{d.titulo}</span></td>
                <td className="conf__onde">{[d.registro ? `linha tipo ${d.registro}` : "", d.campo ? `campo ${d.campo}` : ""].filter(Boolean).join(" · ") || "—"}</td>
                <td>{mudanca(d)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

/** Compara duas remessas do mesmo tipo (antes e depois da correção). Mesma conta do comando comparar-remessas. */
export function CompararRemessas() {
  const { avisar } = useAvisos();
  const [tipo, setTipo] = useState<Tipo>("auto");
  const [antes, setAntes] = useState<string | null>(null);
  const [depois, setDepois] = useState<string | null>(null);
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaComparacao | null>(null);
  const nome = (c: string | null) => (c ? (c.split(/[\\/]/).pop() ?? c) : "nenhum arquivo escolhido");

  async function escolher(qual: "antes" | "depois") {
    setErro(null);
    try {
      const c = await escolherArquivoRemessa();
      if (!c) return;
      setRes(null);
      (qual === "antes" ? setAntes : setDepois)(c);
    } catch (e) {
      setErro(texto(e));
    }
  }

  async function comparar() {
    if (!antes || !depois) return;
    setErro(null);
    setLendo(true);
    try {
      setRes(await compararRemessas(antes, depois, tipo));
    } catch (e) {
      setRes(null);
      setErro(texto(e));
    } finally {
      setLendo(false);
    }
  }

  async function salvar() {
    if (!res) return;
    try {
      const destino = await salvarRelatorio(`comparacao-${res.tipo}`, res.texto);
      if (destino) avisar(`Comparação salva em ${destino}`, "ok");
    } catch (e) {
      avisar(texto(e), "erro");
    }
  }

  const ca = res ? contar(res.antes) : null;
  const cd = res ? contar(res.depois) : null;
  const v = res?.valor ?? null;
  return (
    <div className="tela conf">
      <div className="conf__cabeca">
        <SeloDeConfianca estado="nao-confirmada" />
        <span className="conf__nota">Cada regra só passa a confirmada depois de provada com arquivo rejeitado e retorno oficial.</span>
      </div>
      <p className="conf__lead">
        Compara a remessa antes e depois da correção: o que a conferência resolveu, o que apareceu de novo, o que continua (com a contagem antes e depois) e,
        para BPA e APAC com a tabela SIGTAP carregada, quanto muda o valor. O programa só compara; não envia nada.
      </p>
      <div className="conf__acoes">
        <Selecao rotulo="Tipo dos arquivos" itens={TIPOS} selectedKey={tipo} onSelectionChange={(k) => { setTipo(k as Tipo); setRes(null); }} isDisabled={lendo} />
        <Botao onPress={() => void escolher("antes")} isDisabled={lendo}>{antes ? "Trocar o arquivo antes da correção…" : "Escolher o arquivo antes da correção…"}</Botao>
        <Botao onPress={() => void escolher("depois")} isDisabled={lendo}>{depois ? "Trocar o arquivo depois da correção…" : "Escolher o arquivo depois da correção…"}</Botao>
        <Botao variante="primario" onPress={() => void comparar()} isDisabled={!antes || !depois} carregando={lendo}>Comparar</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar comparação (.txt)</Botao>}
      </div>
      <p className="conf__nota">{`Antes: ${nome(antes)} · Depois: ${nome(depois)}`}</p>
      <AvisoDeLimite>Os arquivos são lidos só neste computador. A comparação mostra regra, campo e contagem, nunca o conteúdo de um campo nem dado de paciente.</AvisoDeLimite>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo="Comparando as remessas" />}
      {!lendo && !res && !erro && (
        <EstadoVazio titulo="Nenhuma comparação feita ainda" descricao="Escolha o arquivo antes da correção e o arquivo depois da correção (os dois do mesmo tipo) e toque em Comparar." />
      )}

      {res && ca && cd && !lendo && (
        <>
          <p className="conf__fonte-impressa">{`Comparação de remessas ${res.tipo.toUpperCase()}. Relatório do SIGTAP Aberto (programa não oficial, gerado neste computador). As regras marcadas como não confirmadas ainda não foram provadas com arquivo rejeitado e retorno oficial. Não traz dado de paciente.`}</p>
          {res.conteudo_igual && (
            <AvisoDeLimite>Os dois arquivos têm exatamente o mesmo conteúdo, por isso nada mudou. Escolha, em "depois da correção", o arquivo já corrigido (o gerado depois de ajustar o sistema de origem) e compare de novo.</AvisoDeLimite>
          )}
          <section className="conf__resumo" aria-label="Resumo da comparação">
            <div className="conf__coluna"><span className="conf__rotulo">Arquivos</span><span className="conf__valor conf__valor--texto">{res.tipo.toUpperCase()}</span>
              <span className="conf__nota">{`${rotuloDaCompetencia(res.antes.competencia)} → ${rotuloDaCompetencia(res.depois.competencia)} · ${res.antes.linhas.toLocaleString("pt-BR")} → ${res.depois.linhas.toLocaleString("pt-BR")} linhas`}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Erros</span><span className="conf__valor conf__valor--erro">{mudanca({ antes: ca.erro, depois: cd.erro })}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Advertências</span><span className="conf__valor conf__valor--adv">{mudanca({ antes: ca.advertencia, depois: cd.advertencia })}</span></div>
            <div className="conf__coluna"><span className="conf__rotulo">Informações</span><span className="conf__valor">{mudanca({ antes: ca.informacao, depois: cd.informacao })}</span></div>
          </section>
          <p className={`conf__veredito${res.comparacao.novos.every((d) => d.severidade !== "erro") ? " conf__veredito--ok" : ""}`} role="status">
            {res.comparacao.novos.some((d) => d.severidade === "erro")
              ? "A correção criou erro novo: veja a lista de regras novas abaixo."
              : "A correção não criou erro novo pelas regras desta versão."}
          </p>
          {v ? (
            <section className="conf__valor" aria-label="Diferença de valor SIGTAP entre os arquivos">
              <h3 className="conf__valor-titulo">Valor pela tabela SIGTAP</h3>
              <dl className="conf__valor-lista">
                <div><dt>Antes</dt><dd>{reais(v.total_antes)}</dd></div>
                <div><dt>Depois</dt><dd>{reais(v.total_depois)}</dd></div>
                <div><dt>Diferença</dt><dd>{`${v.diferenca > 0 ? "+" : v.diferenca < 0 ? "−" : ""}${reais(Math.abs(v.diferenca))}`}</dd></div>
              </dl>
              {v.competencias_diferentes && <p className="conf__valor-nota">{`As competências dos cabeçalhos diferem (${rotuloDaCompetencia(v.competencia_antes)} e ${rotuloDaCompetencia(v.competencia_depois)}): a conta usa tabelas SIGTAP distintas.`}</p>}
              {v.linhas_ignoradas_antes !== v.linhas_ignoradas_depois && <p className="conf__valor-nota">{`Linhas sem procedimento ou quantidade válidos (fora da soma): ${v.linhas_ignoradas_antes} → ${v.linhas_ignoradas_depois}.`}</p>}
              <p className="conf__valor-nota">Conta só com valores da tabela SIGTAP, sem teto, glosa nem incentivo.</p>
            </section>
          ) : (
            <AvisoDeLimite>{res.tipo === "bpa" || res.tipo === "apac"
              ? "A diferença de valor não foi calculada: a competência de um dos arquivos não está carregada. Baixe-a em Módulos e dados e compare de novo."
              : "O valor SIGTAP só é calculado para BPA e APAC."}</AvisoDeLimite>
          )}
          <div className="conf__filtro">
            <span className="conf__imprimir"><Botao onPress={() => window.print()}>Imprimir comparação</Botao></span>
            <Exportar nome={`comparacao-${res.tipo}`} rotulo="Exportar planilha" montar={() => planilhaDaComparacao(res)} mensagemOk={(pl) => `${pl.abas[1]!.linhas.length} regras exportadas.`} />
          </div>
          <Grupo titulo="Regras novas" vazio="Nenhuma regra nova no arquivo depois da correção." itens={res.comparacao.novos} />
          <Grupo titulo="Regras que continuam" vazio="Nenhuma regra continua nos dois arquivos." itens={res.comparacao.persistem} />
          <Grupo titulo="Regras resolvidas" vazio="Nenhuma regra foi resolvida." itens={res.comparacao.resolvidos} />
        </>
      )}
    </div>
  );
}
