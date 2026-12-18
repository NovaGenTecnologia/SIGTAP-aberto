import type { FiltrosDaBusca } from "../../../api/tipos";
import type { FiltrosNaRota } from "../../../shell/rotas";

/** Tipos da consulta reversa: o nome na rota, o texto na tela e a tabela de apoio no banco. */
export const TIPOS_LIGADOS = [
  { id: "cbo", rotulo: "CBO", tabela: "tb_ocupacao", exemplo: "225125" },
  { id: "cid", rotulo: "CID", tabela: "tb_cid", exemplo: "I420" },
  { id: "hab", rotulo: "Habilitação", tabela: "tb_habilitacao", exemplo: "0802", nota: "Traz os que exigem a habilitação e também os que só ganham incremento com ela." },
  { id: "serv", rotulo: "Serviço/classificação", tabela: "tb_servico_classificacao", exemplo: "145001" },
] as const;

/** Separa `cbo:225125` em tipo e código; `null` se o tipo não existe. */
export function lerLigado(item: string): { tipo: (typeof TIPOS_LIGADOS)[number]; codigo: string } | null {
  const i = item.indexOf(":");
  const tipo = TIPOS_LIGADOS.find((t) => t.id === item.slice(0, i));
  return tipo && i > 0 ? { tipo, codigo: item.slice(i + 1) } : null;
}

/** Confere o código antes de virar filtro: o servidor recusa o serviço/classificação que não tem 6 dígitos e a busca inteira falha. `null` = pode adicionar. */
export function validarLigado(tipoId: string, codigo: string): string | null {
  if (tipoId === "serv" && codigo.replace(/\D/g, "").length !== 6) {
    return "Serviço/classificação: informe 6 dígitos (3 do serviço e 3 da classificação), por exemplo 145001.";
  }
  return null;
}

/** Filtros da rota no formato do comando de busca; `Só favoritos` vira a lista de códigos dos favoritos. */
export function paraFiltrosDaBusca(f: FiltrosNaRota, favoritos: string[]): FiltrosDaBusca {
  return {
    tipo: f.tipo, complexidade: f.complexidade, instrumento: f.instrumento, grupo: f.grupo, forma: f.forma,
    codigos: f.fav ? favoritos : null,
    ligados: f.ligado.flatMap((l) => { const x = lerLigado(l); return x ? [{ tabela: x.tipo.tabela, codigo: x.codigo }] : []; }),
  };
}
