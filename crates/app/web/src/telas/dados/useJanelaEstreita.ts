import { useEffect, useState } from "react";

const CONSULTA = "(max-width: 1499px)";
const estreita = () => typeof window.matchMedia === "function" && window.matchMedia(CONSULTA).matches;

/** Janela abaixo de 1500 px: as tabelas largas trocam folga por quebra de linha para caber sem rolagem lateral. */
export function useJanelaEstreita(): boolean {
  const [valor, setValor] = useState(estreita);
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const m = window.matchMedia(CONSULTA);
    const atualizar = () => setValor(m.matches);
    m.addEventListener("change", atualizar);
    atualizar();
    return () => m.removeEventListener("change", atualizar);
  }, []);
  return valor;
}
