import { useEffect, useState } from "react";

const casa = (consulta: string) => typeof window.matchMedia === "function" && window.matchMedia(consulta).matches;

/** Janela abaixo de 1500 px: as tabelas largas trocam folga por quebra de linha para caber sem rolagem lateral. */
export function useJanelaEstreita(consulta = "(max-width: 1499px)"): boolean {
  const [valor, setValor] = useState(() => casa(consulta));
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const m = window.matchMedia(consulta);
    const atualizar = () => setValor(m.matches);
    m.addEventListener("change", atualizar);
    atualizar();
    return () => m.removeEventListener("change", atualizar);
  }, [consulta]);
  return valor;
}
