import type { AchadoDaConferencia, Planilha, RelatorioDaConferencia, SeveridadeDaRegra } from "../../api/tipos";

export const ROTULO_DA_SEVERIDADE: Record<SeveridadeDaRegra, string> = { erro: "Erro", advertencia: "Advertência", informacao: "Informação" };
const ORDEM: SeveridadeDaRegra[] = ["erro", "advertencia", "informacao"];

export type FiltroDeSeveridade = "todas" | SeveridadeDaRegra;

export interface Contagens { erro: number; advertencia: number; informacao: number }

/** Total de ocorrências por severidade (cada achado agrupa várias linhas). */
export function contar(r: RelatorioDaConferencia): Contagens {
  const c: Contagens = { erro: 0, advertencia: 0, informacao: 0 };
  for (const a of r.achados) c[a.severidade] += a.ocorrencias;
  return c;
}

/** Achados na ordem erro, advertência, informação; dentro da severidade, por regra. */
export function filtrar(achados: AchadoDaConferencia[], filtro: FiltroDeSeveridade): AchadoDaConferencia[] {
  return achados
    .filter((a) => filtro === "todas" || a.severidade === filtro)
    .sort((a, b) => ORDEM.indexOf(a.severidade) - ORDEM.indexOf(b.severidade) || a.regra.localeCompare(b.regra));
}

/** "linha tipo 03 · campo prd-pa (27-36)" para o faturista achar o ponto no arquivo. */
export function onde(a: AchadoDaConferencia): string {
  const partes: string[] = [];
  if (a.registro) partes.push(`linha tipo ${a.registro}`);
  if (a.campo) partes.push(`campo ${a.campo}`);
  return partes.join(" · ");
}

export function linhasDeExemplo(a: AchadoDaConferencia): string {
  if (a.exemplos.length === 0) return "";
  const lista = a.exemplos.join(", ");
  return a.ocorrencias > a.exemplos.length ? `linhas ${lista} e outras` : `${a.exemplos.length === 1 ? "linha" : "linhas"} ${lista}`;
}

export function rotuloDaCompetencia(c: string | null): string {
  return c && /^\d{6}$/.test(c) ? `${c.slice(4)}/${c.slice(0, 4)}` : "não identificada";
}

/** Nome do arquivo do relatório salvo, sem o nome original (que pode ter dado do hospital). */
export function nomeDoRelatorio(tipo: "bpa" | "apac" | "raas" | "ciha" | "tiss", competencia: string | null): string {
  return `conferencia-${tipo}${competencia ? `-${competencia}` : ""}`;
}

/** Planilha do relatório: resumo e uma linha por regra (como na tela, na ordem erro, advertência, informação). Só estrutura: nunca valor de campo. */
export function planilhaDoRelatorio(r: RelatorioDaConferencia): Planilha {
  const c = contar(r);
  return {
    titulo: `Conferência ${r.leiaute}`,
    abas: [
      { nome: "Resumo", colunas: ["Item", "Valor"], linhas: [
        ["Arquivo (leiaute)", r.leiaute], ["Competência", rotuloDaCompetencia(r.competencia)], ["Linhas", r.linhas],
        ["Erros (ocorrências)", c.erro], ["Advertências (ocorrências)", c.advertencia], ["Informações (ocorrências)", c.informacao],
        ["Aviso", "Regras marcadas como não confirmadas ainda não foram provadas com arquivo rejeitado e retorno oficial."],
      ] },
      { nome: "Achados", colunas: ["Gravidade", "Regra", "Título", "Estado da regra", "MOTERRO", "Onde", "Ocorrências", "Linhas de exemplo", "Detalhe", "O que fazer"],
        linhas: filtrar(r.achados, "todas").map((a) => [
          ROTULO_DA_SEVERIDADE[a.severidade], a.regra, a.titulo, a.estado === "nao_confirmada" ? "não confirmada" : "confirmada", a.moterro ?? "",
          onde(a), a.ocorrencias, a.exemplos.join(", "), a.detalhe ?? "", a.orientacao,
        ]) },
    ],
  };
}
