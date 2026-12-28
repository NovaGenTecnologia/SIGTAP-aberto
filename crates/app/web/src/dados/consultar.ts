import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { aptidaoDoProcedimento, arvore, arvoreCid, buscarPagina, ficha, historico, ligados, rede } from "../api/comandos";
import type { EscopoDaRede, FiltrosDaBusca, ItemDeApoio } from "../api/tipos";
import { useSessao } from "../shell/sessao";
import { normalizarEntrada } from "../util/campos";

// Todas leem a competência escolhida no topo e a incluem na chave: trocar a competência recarrega a mesma tela.

/** Uma página da busca com filtros; a página anterior fica à vista até a nova chegar. */
export function useBuscaPaginada(texto: string, filtros: FiltrosDaBusca, pagina: number) {
  const { competencia } = useSessao();
  const consulta = normalizarEntrada(texto);
  return useQuery({
    queryKey: ["buscar_pagina", competencia, consulta, filtros, pagina],
    queryFn: () => buscarPagina(consulta, filtros, pagina, competencia ?? undefined),
    enabled: consulta.length >= 2,
    placeholderData: keepPreviousData,
  });
}

export function useFicha(codigo: string) {
  const { competencia } = useSessao();
  return useQuery({ queryKey: ["ficha", competencia, codigo], queryFn: () => ficha(codigo, competencia ?? undefined), enabled: codigo !== "" });
}

/** O histórico não depende da competência escolhida: cobre todas as carregadas. */
export function useHistorico(codigo: string) {
  return useQuery({ queryKey: ["historico", codigo], queryFn: () => historico(codigo), enabled: codigo !== "" });
}

export function useArvore(pai: string | null, ativo = true) {
  const { competencia } = useSessao();
  return useQuery({ queryKey: ["arvore", competencia, pai], queryFn: () => arvore(pai, competencia ?? undefined), enabled: ativo });
}

export function useArvoreCid(pai: string | null, ativo = true) {
  const { competencia } = useSessao();
  return useQuery({ queryKey: ["arvore_cid", competencia, pai], queryFn: () => arvoreCid(pai, competencia ?? undefined), enabled: ativo });
}

/** Procedimentos ligados a um item de apoio; só consulta quando há item escolhido. */
export function useLigados(item: ItemDeApoio | null) {
  const { competencia } = useSessao();
  return useQuery({
    queryKey: ["ligados", competencia, item?.tabela, item?.codigo],
    queryFn: () => ligados(item!.tabela, item!.codigo, competencia ?? undefined),
    enabled: item !== null,
  });
}

/** Quem faz o procedimento na rede da unidade ativa; só roda com a aba aberta. */
export function useRede(codigo: string, escopo: EscopoDaRede, ligado: boolean) {
  const { competencia } = useSessao();
  return useQuery({ queryKey: ["rede", competencia, codigo, escopo], queryFn: () => rede(codigo, escopo, competencia ?? undefined), enabled: ligado && codigo !== "", retry: false });
}

/** A unidade escolhida (e os terceiros dela) diante do procedimento aberto. */
export function useAptidaoDoProcedimento(codigo: string) {
  const { competencia } = useSessao();
  return useQuery({ queryKey: ["aptidao-procedimento", competencia, codigo], queryFn: async () => (await aptidaoDoProcedimento(codigo, competencia ?? undefined)) ?? null, enabled: codigo !== "", retry: false });
}
