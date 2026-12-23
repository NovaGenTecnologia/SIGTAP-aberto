import type { FiltrosDaBusca } from "../../../api/tipos";
import type { FiltrosNaRota } from "../../../shell/rotas";

/** Tipos da consulta reversa: o nome na rota, o texto na tela e a tabela de apoio no banco. */
export const TIPOS_LIGADOS = [
  { id: "cbo", rotulo: "CBO", tabela: "tb_ocupacao", exemplo: "225125" },
  { id: "cid", rotulo: "CID", tabela: "tb_cid", exemplo: "I420" },
  { id: "hab", rotulo: "Habilitação", tabela: "tb_habilitacao", exemplo: "0802", nota: "Traz os que exigem a habilitação e também os que só ganham incremento com ela." },
  { id: "serv", rotulo: "Serviço/classificação", tabela: "tb_servico_classificacao", exemplo: "145001" },
  { id: "incr", rotulo: "Incremento (habilitação)", tabela: "incremento", exemplo: "0802", nota: "Só os que ganham incremento com a habilitação; os que a exigem ficam em Habilitação exigida." },
  { id: "exige", rotulo: "Habilitação exigida", tabela: "exige_habilitacao", exemplo: "0802", nota: "Só os que exigem a habilitação, sem os que apenas ganham incremento." },
  { id: "leito", rotulo: "Tipo de leito", tabela: "tb_tipo_leito", nota: "Informe o código do tipo de leito da tabela do SIGTAP." },
  { id: "regra", rotulo: "Regra condicionada", tabela: "tb_regra_condicionada", exemplo: "0012" },
  { id: "rede", rotulo: "Componente da rede", tabela: "tb_componente_rede", nota: "Informe o código do componente da rede de atenção." },
  { id: "renases", rotulo: "Renases", tabela: "tb_renases", nota: "Informe o código da Renases." },
  { id: "orig", rotulo: "Origem (procedimento de origem)", tabela: "origem", exemplo: "0301010072", nota: "Traz os procedimentos que têm este como origem." },
  { id: "origde", rotulo: "É origem de (procedimento)", tabela: "origem_de", exemplo: "0301010072", nota: "Traz os procedimentos que são a origem deste." },
  { id: "siasih", rotulo: "Procedimento SIA/SIH", tabela: "sia_sih", nota: "Código do SIA ou do SIH; use A:código (ambulatorial) ou H:código (hospitalar) para escolher o sistema." },
] as const;

/** Separa `cbo:225125` em tipo e código; `null` se o tipo não existe. */
export function lerLigado(item: string): { tipo: (typeof TIPOS_LIGADOS)[number]; codigo: string } | null {
  const i = item.indexOf(":");
  const tipo = TIPOS_LIGADOS.find((t) => t.id === item.slice(0, i));
  return tipo && i > 0 ? { tipo, codigo: item.slice(i + 1) } : null;
}

/** Texto do filtro "Ligado a" para o cabeçalho impresso (vazio sem filtro): ` · ligados a CBO 225125, CID A00`. */
export function textoDosLigados(ligados: string[]): string {
  const partes = ligados.map((i) => { const l = lerLigado(i); return l ? `${l.tipo.rotulo} ${l.codigo}` : i; });
  return partes.length ? ` (ligados a ${partes.join(", ")})` : "";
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
