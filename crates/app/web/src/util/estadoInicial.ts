// Estado que já vem escolhido: vazio sem dados; o único carregado; com vários, o da unidade selecionada.
export function estadoInicial(carregados: string[], daUnidade?: string | null): string | null {
  if (carregados.length === 1) return carregados[0] ?? null;
  if (carregados.length > 1 && daUnidade && carregados.includes(daUnidade)) return daUnidade;
  return null;
}
