import { CabecalhoDePagina } from "../componentes/dominio/CabecalhoDePagina";
import { useState } from "react";
import { mudou } from "../api/comandos";
import type { AbaDePlanilha, ItemDeMudanca, Planilha, TabelaDeMudanca, ValorAlterado } from "../api/tipos";
import { Carregando, EstadoErro, EstadoVazio } from "../componentes/dominio/Estados";
import { useSituacao, useUnidades } from "../dados/consultas";
import { useImpacto, useMudancas } from "../dados/painel";
import { caminhoMudancas, ir, lerMudancas, substituir, useRota } from "../shell/rotas";
import { useSessao } from "../shell/sessao";
import { inteiro, ordenarCompetencias, rotuloCompetencia } from "../util/formatos";
import { Exportar } from "./consultar/Exportar";
import { Filtros } from "./mudancas/Filtros";
import { aumentou, descreverItem, type FiltroDeAumento, nomeDaTabela, nomeDoProcedimento, parteMudou, ROTULO_DA_MUDANCA, valoresDoProcedimento, variacoesDoValor } from "./mudancas/modelo";
import { ResumoMudancas } from "./mudancas/ResumoMudancas";
import { SecoesTecnicas } from "./mudancas/SecoesTecnicas";
import { TabelaDeValores } from "./mudancas/TabelaDeValores";
import { agruparPorGrupo } from "./mudancas/modelo";
import { ImpactoPorGrupo } from "./mudancas/ImpactoPorGrupo";
import "./mudancas/mudancas.css";
import { textoDoErro } from "../util/erros";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível ler as mudanças.");
const reaisNumero = (centavos: number) => centavos / 100;

/** Todas as páginas de uma tabela de mudanças (o Rust devolve em blocos). */
async function todosOsItens(de: string, para: string, t: TabelaDeMudanca, soAfeta: boolean): Promise<ItemDeMudanca[]> {
  const itens = [...t.itens];
  let atual = t;
  while (atual.itens_omitidos > 0) {
    const desde = atual.desde + (atual.incluidos + atual.excluidos + atual.alterados - atual.desde - atual.itens_omitidos);
    const proxima = (await mudou(de, para, { tabela: t.tabela, desde, soAfeta })).tabelas[0];
    if (!proxima || proxima.itens.length + proxima.itens_omitidos === 0) break;
    itens.push(...proxima.itens);
    atual = proxima;
  }
  return itens;
}

function abaDeValores(valores: ValorAlterado[]): AbaDePlanilha {
  return {
    nome: "Valores alterados",
    colunas: ["Procedimento", "Nome", "SA antes (R$)", "SA depois (R$)", "SA variação (%)", "SH+SP antes (R$)", "SH+SP depois (R$)", "SH+SP variação (%)",
      "Impacto na unidade (R$/ano)", "Impacto na UF (R$/ano)", "Produz", "Apta"],
    linhas: valores.map((v) => {
      const a = valoresDoProcedimento(v.antes), d = valoresDoProcedimento(v.depois), p = variacoesDoValor(v.antes, v.depois);
      const pct = (parte: "ambulatorial" | "hospitalar") => (parteMudou(v.antes, v.depois, parte) && p[parte] !== null ? Math.round(p[parte]! * 10) / 10 : null);
      return [v.procedimento, v.nome, reaisNumero(a.ambulatorial), reaisNumero(d.ambulatorial), pct("ambulatorial"), reaisNumero(a.hospitalar), reaisNumero(d.hospitalar), pct("hospitalar"),
        reaisNumero(v.impacto_unidade_anual_centavos), reaisNumero(v.impacto_uf_anual_centavos), v.unidade_produz ? "sim" : "não", v.unidade_apta === null ? null : v.unidade_apta ? "sim" : "não"];
    }),
  };
}

export function Mudancas() {
  const { resto } = useRota();
  const rota = lerMudancas(resto);
  const { competencia } = useSessao();
  const situacao = useSituacao();
  const unidades = useUnidades();
  const temUnidade = !!unidades.data?.minha;

  const competencias = ordenarCompetencias(situacao.data?.competencias ?? []);
  const carregadas = competencias.map((c) => c.competencia);
  const maisRecente = carregadas.at(-1) ?? null;
  const para = rota.para && carregadas.includes(rota.para) ? rota.para : competencia && carregadas.includes(competencia) ? competencia : maisRecente;
  const anterior = para ? carregadas.filter((c) => c < para).at(-1) ?? null : null;
  const de = rota.de && para && rota.de < para && carregadas.includes(rota.de) ? rota.de : anterior;
  const soAfeta = rota.soAfeta && temUnidade;
  const [aumento, setAumento] = useState<FiltroDeAumento>("todos");
  const pronto = de !== null && para !== null;

  const impacto = useImpacto(de ?? undefined, para ?? undefined, pronto);
  const mud = useMudancas(de ?? undefined, para ?? undefined, soAfeta, pronto);

  const cabeca = <CabecalhoDePagina titulo="Mudanças" />;
  if (situacao.isPending) return <div className="mud">{cabeca}<Carregando rotulo="Lendo as competências carregadas" /></div>;
  if (situacao.isError) return <div className="mud">{cabeca}<EstadoErro mensagem={texto(situacao.error)} aoTentar={() => void situacao.refetch()} /></div>;
  if (!pronto) {
    const so1 = carregadas.length <= 1;
    return (
      <div className="mud">
        {cabeca}
        <div className="mud__cartao">
          <EstadoVazio titulo={so1 ? "Só há uma competência carregada" : "Não há competência anterior"}
            descricao={so1 ? para ? `Para comparar, baixe pelo menos uma competência anterior a ${rotuloCompetencia(para)}.` : "Baixe pelo menos duas competências para comparar." : `Escolha uma competência mais recente que ${rotuloCompetencia(carregadas[0] ?? "")}.`}
            acao={{ rotulo: "Baixar competências em Dados", aoAcionar: () => ir("dados") }} />
        </div>
      </div>
    );
  }

  const valores = impacto.data?.disponivel ? impacto.data.valores : [];
  const mostrados = valores.filter((v) => (!soAfeta || v.afeta) && aumentou(v, aumento));
  const afetam = valores.filter((v) => v.afeta).length;
  const resumo = impacto.data?.disponivel
    ? `${inteiro(impacto.data.mudancas_de_valor)} mudanças de valor${temUnidade ? ` · ${afetam === 1 ? "1 afeta" : `${inteiro(afetam)} afetam`} a unidade` : ""}`
    : undefined;
  const mudarFiltros = (v: { de: string; para: string; soAfeta: boolean }) => substituir("mudancas", ...caminhoMudancas(v));

  const montarPlanilha = async (): Promise<Planilha> => {
    const abas: AbaDePlanilha[] = [abaDeValores(mostrados)];
    if (mostrados.length > 0) abas.push({
      nome: "Impacto por subgrupo", colunas: ["Subgrupo", "Parte", "Procedimentos com valor alterado", "Aumentos", "Quedas", "Impacto na unidade (R$/ano)", "Impacto na UF (R$/ano)"],
      linhas: (["ambulatorial", "hospitalar"] as const).flatMap((parte) => agruparPorGrupo(mostrados, "subgrupo", parte).map((g) => [g.codigo, parte === "ambulatorial" ? "Ambulatorial (SA)" : "Hospitalar (SH + SP)", g[parte].mudancas, g[parte].aumentos, g[parte].quedas, g[parte].impacto_unidade_anual_centavos / 100, g[parte].impacto_uf_anual_centavos / 100])),
    });
    for (const t of mud.data?.tabelas ?? []) {
      if (t.incluidos + t.excluidos + t.alterados === 0) continue;
      const itens = await todosOsItens(de, para, t, soAfeta);
      abas.push({
        nome: nomeDaTabela(t.tabela).slice(0, 31), colunas: ["Procedimento", "Nome", "Detalhe", "Mudança", "Afeta"],
        linhas: itens.map((i) => [i.chave.co_procedimento ?? null, nomeDoProcedimento(i), descreverItem(i) || Object.values(i.chave).join(" · "), ROTULO_DA_MUDANCA[i.tipo], i.afeta === undefined ? null : i.afeta ? "sim" : "não"]),
      });
    }
    return { titulo: `Mudanças ${rotuloCompetencia(de)} para ${rotuloCompetencia(para)}`, abas };
  };

  return (
    <div className="mud">
      <CabecalhoDePagina titulo="Mudanças" acoes={<Exportar montar={montarPlanilha} nome="mudancas" mensagemOk={(p) => `${inteiro(p.abas.reduce((s, a) => s + a.linhas.length, 0))} linhas exportadas.`} />} />
      <Filtros competencias={competencias} de={de} para={para} soAfeta={soAfeta} temUnidade={temUnidade} resumo={resumo} aumento={aumento} aoMudarAumento={setAumento} aoMudar={mudarFiltros} />

      {temUnidade && mud.data?.unidade_com_cadastro === false && <p className="mud__aviso">Sem o cadastro do CNES desta unidade, o filtro considera só o que ela produz.</p>}
      {impacto.isPending && <Carregando rotulo="Calculando o impacto das mudanças" />}
      {impacto.isError && <EstadoErro mensagem={texto(impacto.error)} aoTentar={() => void impacto.refetch()} />}
      {impacto.data && !impacto.data.disponivel && (
        <div className="mud__cartao">
          <EstadoVazio titulo="Sem impacto calculado" descricao={impacto.data.mensagem} acao={{ rotulo: "Abrir em Dados", aoAcionar: () => ir("dados") }} />
        </div>
      )}
      {impacto.data?.disponivel && (
        <>
          <ResumoMudancas impacto={impacto.data} mudancas={mud.data} />
          <p className="mud__aviso">{impacto.data.aviso}</p>
          <section aria-labelledby="mud-valores" className="mud__bloco">
            <h2 id="mud-valores" className="mud__secao-grupo">Valores alterados <span className="mud__dica">ordenados pelo impacto na UF</span></h2>
            <TabelaDeValores valores={mostrados} soAfeta={soAfeta} soAumento={aumento !== "todos"} />
          </section>
          <ImpactoPorGrupo valores={mostrados} temUnidade={temUnidade} />
        </>
      )}
      {mud.isError && <EstadoErro mensagem={texto(mud.error)} aoTentar={() => void mud.refetch()} />}
      {mud.data && <SecoesTecnicas key={`${de}-${para}-${soAfeta}`} mudancas={mud.data} de={de} para={para} soAfeta={soAfeta} />}
    </div>
  );
}
