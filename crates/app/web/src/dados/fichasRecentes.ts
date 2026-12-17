import { useSyncExternalStore } from "react";

/** Fichas abertas em Consultar (código e nome), da mais recente para a mais antiga; ficam só neste computador. */
export interface FichaRecente { codigo: string; nome: string }
const CHAVE = "sa.fichas.v1";
const MAXIMO = 8;

function ler(): FichaRecente[] {
  try {
    const bruto = window.localStorage.getItem(CHAVE);
    if (!bruto) return [];
    const valor: unknown = JSON.parse(bruto);
    if (!Array.isArray(valor)) return [];
    return valor
      .filter((f): f is FichaRecente => !!f && typeof f.codigo === "string" && /^\d{10}$/.test(f.codigo) && typeof f.nome === "string" && f.nome.trim() !== "")
      .slice(0, MAXIMO);
  } catch {
    return [];
  }
}

// Mesma estratégia de pesquisasRecentes: a lista lida é guardada para o useSyncExternalStore receber a mesma referência.
let atual: FichaRecente[] | null = null;
let gravado: string | null = null;
const ouvintes = new Set<() => void>();
const avisar = () => ouvintes.forEach((o) => o());

function instantaneo(): FichaRecente[] {
  let bruto: string | null;
  try {
    bruto = window.localStorage.getItem(CHAVE);
  } catch {
    return atual ?? [];
  }
  if (atual === null || bruto !== gravado) {
    gravado = bruto;
    atual = ler();
  }
  return atual;
}

/** Põe a ficha na frente da lista, sem repetir o código. */
export function guardarFicha(codigo: string, nome: string): FichaRecente[] {
  const n = nome.trim();
  if (!/^\d{10}$/.test(codigo) || n === "") return ler();
  const itens = [{ codigo, nome: n }, ...ler().filter((f) => f.codigo !== codigo)].slice(0, MAXIMO);
  try {
    window.localStorage.setItem(CHAVE, JSON.stringify(itens));
  } catch {
    /* sem armazenamento: a lista só some */
  }
  atual = itens;
  avisar();
  return itens;
}

export function limparFichas(): void {
  try {
    window.localStorage.removeItem(CHAVE);
  } catch {
    /* ver acima */
  }
  atual = [];
  avisar();
}

function assinar(ouvinte: () => void): () => void {
  ouvintes.add(ouvinte);
  return () => { ouvintes.delete(ouvinte); };
}

export function useFichasRecentes(): { itens: FichaRecente[] } {
  return { itens: useSyncExternalStore(assinar, instantaneo, instantaneo) };
}
