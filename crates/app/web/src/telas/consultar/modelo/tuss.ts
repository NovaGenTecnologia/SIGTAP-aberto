/** Como a tela distingue de onde veio um par TUSS × SIGTAP, pelo prefixo da origem gravada no mapa. */
export type TipoDePar = "ans" | "revisado" | "similaridade" | "outro";

export function tipoDoPar(origem: string): TipoDePar {
  if (origem.startsWith("ans-")) return "ans";
  if (origem === "revisao-manual") return "revisado";
  if (origem.startsWith("similaridade")) return "similaridade";
  return "outro";
}

export function rotuloDoPar(origem: string): string {
  switch (tipoDoPar(origem)) {
    case "ans": return `ANS ${origem.slice(4)}`.trim();
    case "revisado": return "revisado por pessoa";
    case "similaridade": return "por semelhança de nome (não confirmado)";
    default: return origem;
  }
}

export const textoDoGrau = (grau: number | null): string => (grau ? `grau ${grau}` : "sem grau");

export const AVISO_FORA_DA_VERSAO = "fora da versão da TUSS carregada (o par fica no mapa)";
