/** Texto curto de um escopo (`uf`, `regiao:<cód>`, `municipio:<cód>` ou `misto`) para tabelas e avisos. */
export function rotuloDoEscopo(escopo: string | null | undefined): string {
  if (!escopo || escopo === "uf") return "Estado inteiro";
  if (escopo === "misto") return "Misto (refazer)";
  const [tipo, codigo] = escopo.split(":");
  return tipo === "regiao" ? `Região ${codigo}` : `Município ${codigo}`;
}
