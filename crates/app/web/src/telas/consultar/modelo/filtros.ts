import type { FiltrosDaBusca } from "../../../api/tipos";
import type { FiltrosNaRota } from "../../../shell/rotas";

/** Tipos da consulta reversa: o nome na rota, o texto na tela e a tabela de apoio no banco. */
export const TIPOS_LIGADOS = [
  { id: "cbo", rotulo: "CBO", tabela: "tb_ocupacao", exemplo: "225125" },
  { id: "cid", rotulo: "CID", tabela: "tb_cid", exemplo: "I420" },
  { id: "hab", rotulo: "Habilitação", tabela: "tb_habilitacao", exemplo: "0802" },
  { id: "serv", rotulo: "Serviço/classificação", tabela: "tb_servico_classificacao", exemplo: "145001" },
] as const;

/** Separa `cbo:225125` em tipo e código; `null` se o tipo não existe. */
export function lerLigado(item: string): { tipo: (typeof TIPOS_LIGADOS)[number]; codigo: string } | null {
  const i = item.indexOf(":");
  const tipo = TIPOS_LIGADOS.find((t) => t.id === item.slice(0, i));
  return tipo && i > 0 ? { tipo, codigo: item.slice(i + 1) } : null;
}

/** Filtros da rota no formato do comando de busca; `Só favoritos` vira a lista de códigos dos favoritos. */
export function paraFiltrosDaBusca(f: FiltrosNaRota, favoritos: string[]): FiltrosDaBusca {
  return {
    tipo: f.tipo, complexidade: f.complexidade, instrumento: f.instrumento, grupo: f.grupo, forma: f.forma,
    codigos: f.fav ? favoritos : null,
    ligados: f.ligado.flatMap((l) => { const x = lerLigado(l); return x ? [{ tabela: x.tipo.tabela, codigo: x.codigo }] : []; }),
  };
}
