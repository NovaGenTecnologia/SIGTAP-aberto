import type { ItemDeMudanca, LinhaOficial, ValorAlterado, ValorDoProcedimento } from "../../api/tipos";

export type ParteDoValor = "ambulatorial" | "hospitalar";

/** Ambulatorial (SA) e hospitalar (SH + SP) do procedimento, em centavos, sempre separados. */
export const valoresDoProcedimento = (v: ValorDoProcedimento): Record<ParteDoValor, number> => ({ ambulatorial: v.sa, hospitalar: v.sh + v.sp });

/** Variação percentual de uma parte; sem valor antes não há base de comparação. */
export function variacaoPercentual(antes: number, depois: number): number | null {
  return antes > 0 ? ((depois - antes) * 100) / antes : null;
}

/** Variação própria de cada parte: o que só mudou no hospitalar não é mudança ambulatorial. */
export function variacoesDoValor(antes: ValorDoProcedimento, depois: ValorDoProcedimento): Record<ParteDoValor, number | null> {
  const a = valoresDoProcedimento(antes), d = valoresDoProcedimento(depois);
  return { ambulatorial: variacaoPercentual(a.ambulatorial, d.ambulatorial), hospitalar: variacaoPercentual(a.hospitalar, d.hospitalar) };
}

/** Verdadeiro quando a parte tem valor diferente antes e depois. */
export const parteMudou = (antes: ValorDoProcedimento, depois: ValorDoProcedimento, parte: ParteDoValor): boolean =>
  valoresDoProcedimento(antes)[parte] !== valoresDoProcedimento(depois)[parte];

const linhaDe = (i: ItemDeMudanca): LinhaOficial | null => i.depois ?? i.antes;

/** Primeiro nome encontrado para uma coluna de código, nos nomes que o Rust já trouxe junto da linha. */
function nomeDaColuna(linha: LinhaOficial | null, coluna: string): string | null {
  const achado = linha?.nomes.find((n) => n.colunas.includes(coluna))?.encontrados[0];
  return achado ? (Object.values(achado)[0] ?? null) : null;
}

export const nomeDoProcedimento = (i: ItemDeMudanca): string | null => nomeDaColuna(linhaDe(i), "co_procedimento");

/** Os outros códigos da chave, cada um com o seu nome quando há ("1802 Cardiologia"). */
export function descreverItem(i: ItemDeMudanca): string {
  const linha = linhaDe(i);
  return Object.entries(i.chave)
    .filter(([coluna]) => coluna !== "co_procedimento")
    .map(([coluna, codigo]) => [codigo, nomeDaColuna(linha, coluna)].filter(Boolean).join(" "))
    .join(" · ");
}

export type IdDeSecao = "habilitacoes" | "regras" | "incrementos" | "cadastro";
export const SECOES: { id: IdDeSecao; titulo: string; tabelas: string[] | null }[] = [
  { id: "habilitacoes", titulo: "Habilitações exigidas", tabelas: ["rl_procedimento_habilitacao"] },
  { id: "regras", titulo: "Regras condicionadas", tabelas: ["rl_procedimento_regra_cond"] },
  { id: "incrementos", titulo: "Incrementos", tabelas: ["rl_procedimento_incremento"] },
  { id: "cadastro", titulo: "Cadastro e tabelas auxiliares", tabelas: null },
];

/** Nome da tabela para a tela e as abas da planilha (apresentação, não dado); nomes diferentes entre si, até 31 caracteres. */
const NOME_DA_TABELA: Record<string, string> = {
  tb_procedimento: "Procedimentos", tb_grupo: "Grupos", tb_sub_grupo: "Subgrupos", tb_forma_organizacao: "Formas de organização",
  tb_cid: "CID", tb_ocupacao: "CBO", tb_habilitacao: "Habilitações", tb_grupo_habilitacao: "Grupos de habilitação",
  tb_servico: "Serviços", tb_servico_classificacao: "Classificações de serviço", tb_regra_condicionada: "Regras condicionadas (cadastro)",
  tb_regra_condicionada_layout: "Leiaute das regras condicionadas", tb_modalidade: "Modalidades", tb_registro: "Instrumentos de registro",
  tb_tipo_leito: "Tipos de leito", tb_renases: "RENASES", tb_tuss: "TUSS", tb_componente_rede: "Componentes de rede",
  tb_rede_atencao: "Redes de atenção", tb_detalhe: "Detalhes (atributos)", tb_financiamento: "Financiamentos", tb_rubrica: "Rubricas",
  tb_sia_sih: "Códigos SIA/SIH", tb_descricao: "Descrições oficiais", tb_descricao_detalhe: "Descrições dos detalhes",
  rl_procedimento_cid: "Procedimento × CID", rl_procedimento_comp_rede: "Procedimento × rede", rl_procedimento_compativel: "Procedimentos compatíveis",
  rl_procedimento_detalhe: "Procedimento × detalhe", rl_procedimento_habilitacao: "Procedimento × habilitação",
  rl_procedimento_incremento: "Procedimento × incremento", rl_procedimento_leito: "Procedimento × leito",
  rl_procedimento_modalidade: "Procedimento × modalidade", rl_procedimento_ocupacao: "Procedimento × CBO",
  rl_procedimento_origem: "Procedimento × origem", rl_procedimento_registro: "Procedimento × instrumento",
  rl_procedimento_regra_cond: "Procedimento × regra condicionada", rl_procedimento_renases: "Procedimento × RENASES",
  rl_procedimento_servico: "Procedimento × serviço", rl_procedimento_sia_sih: "Procedimento × SIA/SIH", rl_procedimento_tuss: "Procedimento × TUSS",
  rl_excecao_compatibilidade: "Exceções de compatibilidade",
};
export const nomeDaTabela = (tabela: string): string => NOME_DA_TABELA[tabela] ?? tabela;

export function secaoDaTabela(tabela: string): IdDeSecao {
  return SECOES.find((s) => s.tabelas?.includes(tabela))?.id ?? "cadastro";
}

export const ROTULO_DA_MUDANCA: Record<ItemDeMudanca["tipo"], string> = { incluido: "Incluída", excluido: "Excluída", alterado: "Alterada" };

export interface ParcelaDoGrupo {
  mudancas: number; aumentos: number; quedas: number;
  /** Soma da diferença de valor (depois − antes), em centavos, de um atendimento de cada procedimento. */
  diferenca_centavos: number; impacto_uf_anual_centavos: number; impacto_unidade_anual_centavos: number;
}
export interface ResumoDoGrupo { codigo: string; mudancas: number; ambulatorial: ParcelaDoGrupo; hospitalar: ParcelaDoGrupo }

const parcelaVazia = (): ParcelaDoGrupo => ({ mudancas: 0, aumentos: 0, quedas: 0, diferenca_centavos: 0, impacto_uf_anual_centavos: 0, impacto_unidade_anual_centavos: 0 });

/**
 * Valores alterados somados por grupo (2 dígitos) ou subgrupo (4), com o ambulatorial (SA) e o hospitalar (SH + SP) em
 * partes separadas: um procedimento só conta numa parte se o valor dela mudou. Ordenado pelo maior impacto absoluto
 * da parte pedida na UF.
 */
export function agruparPorGrupo(valores: ValorAlterado[], nivel: "grupo" | "subgrupo", parte: ParteDoValor): ResumoDoGrupo[] {
  const n = nivel === "grupo" ? 2 : 4;
  const mapa = new Map<string, ResumoDoGrupo>();
  for (const v of valores) {
    const codigo = v.procedimento.slice(0, n);
    const g = mapa.get(codigo) ?? { codigo, mudancas: 0, ambulatorial: parcelaVazia(), hospitalar: parcelaVazia() };
    g.mudancas += 1;
    const antes = valoresDoProcedimento(v.antes), depois = valoresDoProcedimento(v.depois);
    const impactos: Record<ParteDoValor, [number, number]> = {
      ambulatorial: [v.impacto_uf_anual_ambulatorial_centavos ?? 0, v.impacto_unidade_anual_ambulatorial_centavos ?? 0],
      hospitalar: [v.impacto_uf_anual_hospitalar_centavos ?? 0, v.impacto_unidade_anual_hospitalar_centavos ?? 0],
    };
    for (const p of ["ambulatorial", "hospitalar"] as const) {
      const d = depois[p] - antes[p];
      if (d === 0) continue;
      const c = g[p];
      c.mudancas += 1;
      if (d > 0) c.aumentos += 1; else c.quedas += 1;
      c.diferenca_centavos += d;
      c.impacto_uf_anual_centavos += impactos[p][0];
      c.impacto_unidade_anual_centavos += impactos[p][1];
    }
    mapa.set(codigo, g);
  }
  return [...mapa.values()].filter((g) => g[parte].mudancas > 0)
    .sort((a, b) => Math.abs(b[parte].impacto_uf_anual_centavos) - Math.abs(a[parte].impacto_uf_anual_centavos) || a.codigo.localeCompare(b.codigo));
}

export type FiltroDeAumento = "todos" | "ambulatorial" | "hospitalar" | "total";
export const OPCOES_DE_AUMENTO: { id: FiltroDeAumento; rotulo: string }[] = [
  { id: "todos", rotulo: "Todas as mudanças" },
  { id: "ambulatorial", rotulo: "Só aumento ambulatorial" },
  { id: "hospitalar", rotulo: "Só aumento hospitalar" },
  { id: "total", rotulo: "Só aumento total" },
];

/** Verdadeiro quando o valor subiu na parte pedida (total = ambulatorial + hospitalar). */
export function aumentou(v: ValorAlterado, filtro: FiltroDeAumento): boolean {
  if (filtro === "todos") return true;
  const a = valoresDoProcedimento(v.antes), d = valoresDoProcedimento(v.depois);
  if (filtro === "total") return d.ambulatorial + d.hospitalar > a.ambulatorial + a.hospitalar;
  return d[filtro] > a[filtro];
}
