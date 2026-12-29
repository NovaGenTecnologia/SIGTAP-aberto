/** Como a tela distingue de onde veio um par TUSS × SIGTAP, pelo prefixo da origem gravada no mapa. */
export type TipoDePar = "ans" | "revisado" | "similaridade" | "parecido" | "outro";

export function tipoDoPar(origem: string): TipoDePar {
  if (origem.startsWith("ans-")) return "ans";
  if (origem === "revisao-manual") return "revisado";
  if (origem.includes("parecido")) return "parecido";
  if (origem.startsWith("similaridade")) return "similaridade";
  return "outro";
}

export function rotuloDoPar(origem: string): string {
  switch (tipoDoPar(origem)) {
    case "ans": return `ANS ${origem.slice(4)}`.trim();
    case "revisado": return "revisado por pessoa";
    case "similaridade": return "por semelhança de nome (não confirmado)";
    case "parecido": return "não confirmado";
    default: return origem;
  }
}

/** Escala da ANS (aba Tabela_Equivalência): o grau é o tipo de proximidade do par. */
const TIPOS_DA_ANS: Record<number, string> = {
  1: "equivalente",
  2: "equivalente, com sinonímia",
  3: "TUSS menos específica",
  4: "TUSS mais específica",
  5: "sem mapeamento",
};

export function textoDoGrau(grau: number | null, origem = ""): string {
  if (grau && TIPOS_DA_ANS[grau]) return TIPOS_DA_ANS[grau];
  return tipoDoPar(origem) === "parecido" ? "relacionado, de outro tipo" : "tipo não definido";
}

/** Confirmados primeiro (o tipo dos não confirmados é só estimado); em cada grupo, do mais próximo ao mais distante, sem tipo por último. */
export function ordenarPorProximidade<T extends { grau: number | null; origem: string }>(pares: T[]): T[] {
  const peso = (p: T) => (p.grau && p.grau < 5 ? p.grau : p.grau === 5 ? 6 : tipoDoPar(p.origem) === "parecido" ? 5 : 7);
  const nao = (p: T) => (["similaridade", "parecido"].includes(tipoDoPar(p.origem)) ? 1 : 0);
  return [...pares].sort((a, b) => nao(a) - nao(b) || peso(a) - peso(b));
}

export const AVISO_FORA_DA_VERSAO = "fora da versão da TUSS carregada (o par fica no mapa)";
