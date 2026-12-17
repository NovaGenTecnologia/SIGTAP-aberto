import type { ItemDeMudanca, LinhaOficial, ValorAlterado, ValorDoProcedimento } from "../../api/tipos";

/** Valor total do procedimento na competência (centavos): ambulatorial + hospitalar + profissional. */
export const totalDoValor = (v: ValorDoProcedimento): number => v.sa + v.sh + v.sp;

/** Variação percentual do total; sem valor antes não há base de comparação. */
export function variacaoDoValor(antes: ValorDoProcedimento, depois: ValorDoProcedimento): number | null {
  const a = totalDoValor(antes);
  return a > 0 ? ((totalDoValor(depois) - a) * 100) / a : null;
}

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

export function secaoDaTabela(tabela: string): IdDeSecao {
  return SECOES.find((s) => s.tabelas?.includes(tabela))?.id ?? "cadastro";
}

export const ROTULO_DA_MUDANCA: Record<ItemDeMudanca["tipo"], string> = { incluido: "Incluída", excluido: "Excluída", alterado: "Alterada" };

export interface ResumoDoGrupo {
  codigo: string; mudancas: number; aumentos: number; quedas: number;
  /** Soma da diferença de valor total (depois − antes), em centavos, de um atendimento de cada procedimento. */
  diferenca_centavos: number; impacto_uf_anual_centavos: number; impacto_unidade_anual_centavos: number;
}

/** Valores alterados somados por grupo (2 dígitos) ou subgrupo (4); ordenado pelo maior impacto absoluto na UF. */
export function agruparPorGrupo(valores: ValorAlterado[], nivel: "grupo" | "subgrupo"): ResumoDoGrupo[] {
  const n = nivel === "grupo" ? 2 : 4;
  const mapa = new Map<string, ResumoDoGrupo>();
  for (const v of valores) {
    const codigo = v.procedimento.slice(0, n);
    const g = mapa.get(codigo) ?? { codigo, mudancas: 0, aumentos: 0, quedas: 0, diferenca_centavos: 0, impacto_uf_anual_centavos: 0, impacto_unidade_anual_centavos: 0 };
    const d = totalDoValor(v.depois) - totalDoValor(v.antes);
    g.mudancas += 1;
    if (d > 0) g.aumentos += 1; else if (d < 0) g.quedas += 1;
    g.diferenca_centavos += d;
    g.impacto_uf_anual_centavos += v.impacto_uf_anual_centavos;
    g.impacto_unidade_anual_centavos += v.impacto_unidade_anual_centavos;
    mapa.set(codigo, g);
  }
  return [...mapa.values()].sort((a, b) => Math.abs(b.impacto_uf_anual_centavos) - Math.abs(a.impacto_uf_anual_centavos) || a.codigo.localeCompare(b.codigo));
}
