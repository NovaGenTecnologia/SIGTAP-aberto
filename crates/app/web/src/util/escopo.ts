/** Texto curto de um escopo (`uf`, `regiao:<cód>`, `macro:<cód>`, `municipio:<cód>` ou `misto`) para tabelas e avisos. */
export function rotuloDoEscopo(escopo: string | null | undefined): string {
  if (!escopo || escopo === "uf") return "Estado inteiro";
  if (escopo === "misto") return "Misto (refazer)";
  const [tipo, codigo] = escopo.split(":");
  if (tipo === "macro") return `Macrorregião ${codigo}`;
  return tipo === "regiao" ? `Região ${codigo}` : `Município ${codigo}`;
}
