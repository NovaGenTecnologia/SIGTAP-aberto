import axe from "axe-core";

/** Apoio só dos testes: roda o axe-core (WCAG 2.x A/AA) e devolve as violações como texto. Contraste fica de fora (jsdom não calcula estilos). */
const ETIQUETAS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];
export async function violacoesAxe(raiz: HTMLElement): Promise<string[]> {
  const r = await axe.run(raiz, { runOnly: { type: "tag", values: ETIQUETAS }, rules: { "color-contrast": { enabled: false } } });
  return r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(" | ")}`);
}
