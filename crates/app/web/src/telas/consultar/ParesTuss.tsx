import { tipoDoPar, rotuloDoPar, textoDoGrau } from "./modelo/tuss";

/** Origem, grau e data de um par; o par por semelhança leva o aviso de que ainda não foi confirmado. */
export function DetalheDoPar({ origem, grau, data }: { origem: string; grau: number | null; data: string }) {
  const nao = ["similaridade", "parecido"].includes(tipoDoPar(origem));
  return (
    <span className={`tuss-par__detalhe${nao ? " tuss-par__detalhe--nao-confirmado" : ""}`}>
      {textoDoGrau(grau, origem)} · {rotuloDoPar(origem)} · {data}
    </span>
  );
}
