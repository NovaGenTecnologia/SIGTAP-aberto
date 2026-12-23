import type { AchadoDaConferencia, DiferencaDeRegra, Planilha, RelatorioDaConferencia, ResultadoDaComparacao, ResultadoDaConferencia, SeveridadeDaRegra, ValorDaRemessa } from "../../api/tipos";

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
export function planilhaDoRelatorio(r: RelatorioDaConferencia, valor?: ValorDaRemessa | null): Planilha {
  const c = contar(r);
  const abasDeValor = valor ? abasDoValor(valor) : [];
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
      ...abasDeValor,
    ],
  };
}

/** Abas "Valor pela tabela" (só SA, por financiamento) e "Fora do total" (código e motivo). Só código de procedimento e quantidade: sem paciente. */
function abasDoValor(v: ValorDaRemessa): Planilha["abas"] {
  const s = v.simulacao;
  const reais = (c: number) => c / 100;
  const fora = (s.itens ?? []).filter((i) => i.fora_do_total);
  return [
    { nome: "Valor pela tabela", colunas: ["Item", "Valor"], linhas: [
      ["Competência da tabela SIGTAP", rotuloDaCompetencia(s.competencia)],
      ["Total ambulatorial SA (R$)", reais(s.total_ambulatorial)],
      ...Object.entries(s.por_financiamento).map(([f, c]) => [`Financiamento ${f || "(sem código)"} (R$)`, reais(c)] as (string | number)[]),
      ["Procedimentos fora do total", fora.length],
      ["Procedimentos sem vigência na competência", s.nao_encontrados.length],
      ["Linhas ignoradas (sem procedimento ou quantidade válidos)", v.linhas_ignoradas],
      ["APAC sem procedimento principal (regra dos secundários não verificada)", v.apac_sem_principal ?? 0],
      ["APAC sem corpo 14 (regra dos secundários não verificada)", v.apac_sem_corpo ?? 0],
      ["Aviso", s.aviso],
    ] },
    { nome: "Fora do total", colunas: ["Procedimento", "Motivo"], linhas: [
      ...fora.map((i) => [i.codigo, i.fora_do_total ?? ""] as (string | number)[]),
      ...s.nao_encontrados.map((c) => [c, "Sem vigência na competência da tabela."] as (string | number)[]),
    ] },
  ];
}

export interface RegraDoLote { regra: string; titulo: string; severidade: SeveridadeDaRegra; estado: AchadoDaConferencia["estado"]; ocorrencias: number; arquivos: number }

/** Soma as ocorrências de cada regra em todos os arquivos conferidos e conta em quantos arquivos ela apareceu. Erro primeiro, depois a regra com mais ocorrências. */
export function resumoPorRegra(arquivos: ResultadoDaConferencia[]): RegraDoLote[] {
  const mapa = new Map<string, RegraDoLote>();
  for (const a of arquivos) {
    const vistas = new Set<string>();
    for (const x of a.relatorio.achados) {
      const r = mapa.get(x.regra) ?? { regra: x.regra, titulo: x.titulo, severidade: x.severidade, estado: x.estado, ocorrencias: 0, arquivos: 0 };
      r.ocorrencias += x.ocorrencias;
      if (!vistas.has(x.regra)) { r.arquivos += 1; vistas.add(x.regra); }
      mapa.set(x.regra, r);
    }
  }
  return [...mapa.values()].sort((a, b) => ORDEM.indexOf(a.severidade) - ORDEM.indexOf(b.severidade) || b.ocorrencias - a.ocorrencias || a.regra.localeCompare(b.regra));
}

/** Planilha do lote: um arquivo por linha (numerado, sem o nome original) e o resumo por regra. Só estrutura: nunca valor de campo. */
/** Valor SIGTAP (só SA, em reais) e quantos itens ficaram fora do total; vazio sem valor (RAAS, CIHA ou competência não carregada). Só estrutura: nunca dado de paciente. */
export function valorDoArquivo(a: ResultadoDaConferencia): [number | string, number | string] {
  const s = a.valor?.simulacao;
  if (!s) return ["", ""];
  return [s.total_ambulatorial / 100, (s.itens ?? []).filter((i) => i.fora_do_total).length];
}

/** APAC em que a regra dos secundários (0009) não pôde ser verificada (sem principal ou sem corpo); vazio sem valor. */
export function apacNaoVerificadas(a: ResultadoDaConferencia): number | string {
  return a.valor ? (a.valor.apac_sem_principal ?? 0) + (a.valor.apac_sem_corpo ?? 0) : "";
}

export function planilhaDoLote(arquivos: ResultadoDaConferencia[]): Planilha {
  return {
    titulo: "Conferência de vários arquivos",
    abas: [
      { nome: "Arquivos", colunas: ["Arquivo", "Tipo", "Competência", "Linhas", "Erros", "Advertências", "Informações", "Valor SIGTAP, só SA (R$)", "Itens fora do total", "APAC sem verificação dos secundários"],
        linhas: arquivos.map((a, i) => { const c = contar(a.relatorio); return [`Arquivo ${i + 1}`, a.tipo.toUpperCase(), rotuloDaCompetencia(a.relatorio.competencia), a.relatorio.linhas, c.erro, c.advertencia, c.informacao, ...valorDoArquivo(a), apacNaoVerificadas(a)]; }) },
      { nome: "Por regra", colunas: ["Gravidade", "Regra", "Título", "Estado da regra", "Ocorrências", "Arquivos com a regra"],
        linhas: resumoPorRegra(arquivos).map((r) => [ROTULO_DA_SEVERIDADE[r.severidade], r.regra, r.titulo, r.estado === "nao_confirmada" ? "não confirmada" : "confirmada", r.ocorrencias, r.arquivos]) },
    ],
  };
}

/** CSV/planilha agregada do lote: uma linha por arquivo e regra (arquivo sem achado vira uma linha sem regra). Só estrutura: nunca valor de campo. */
export function planilhaAgregadaDoLote(arquivos: ResultadoDaConferencia[]): Planilha {
  const linhas: (string | number)[][] = [];
  arquivos.forEach((a, i) => {
    const base = [`Arquivo ${i + 1}`, a.tipo.toUpperCase(), rotuloDaCompetencia(a.relatorio.competencia)];
    const porRegra = new Map<string, { a: AchadoDaConferencia; n: number }>();
    for (const x of a.relatorio.achados) {
      const atual = porRegra.get(x.regra);
      if (atual) atual.n += x.ocorrencias; else porRegra.set(x.regra, { a: x, n: x.ocorrencias });
    }
    if (porRegra.size === 0) linhas.push([...base, "", "", "", "", 0]);
    for (const { a: x, n } of [...porRegra.values()].sort((p, q) => ORDEM.indexOf(p.a.severidade) - ORDEM.indexOf(q.a.severidade) || p.a.regra.localeCompare(q.a.regra))) {
      linhas.push([...base, ROTULO_DA_SEVERIDADE[x.severidade], x.regra, x.titulo, x.estado === "nao_confirmada" ? "não confirmada" : "confirmada", n]);
    }
  });
  return {
    titulo: "Conferência de vários arquivos (uma linha por arquivo e regra)",
    abas: [{ nome: "Arquivo e regra", colunas: ["Arquivo", "Tipo", "Competência", "Gravidade", "Regra", "Título", "Estado da regra", "Ocorrências"], linhas }],
  };
}

/** Texto da mudança de uma regra: "12 → 0". */
export const mudanca = (d: { antes: number; depois: number }): string => `${d.antes.toLocaleString("pt-BR")} → ${d.depois.toLocaleString("pt-BR")}`;

/** Planilha da comparação: resumo (com valor) e uma linha por regra. Só estrutura: nunca valor de campo nem nome de arquivo. */
export function planilhaDaComparacao(r: ResultadoDaComparacao): Planilha {
  const ca = contar(r.antes), cd = contar(r.depois);
  const v = r.valor;
  const reais = (c: number) => c / 100;
  const resumo: (string | number)[][] = [
    ["Tipo", r.tipo.toUpperCase()],
    ["Competência antes", rotuloDaCompetencia(r.antes.competencia)], ["Competência depois", rotuloDaCompetencia(r.depois.competencia)],
    ["Linhas antes", r.antes.linhas], ["Linhas depois", r.depois.linhas],
    ["Erros antes (ocorrências)", ca.erro], ["Erros depois (ocorrências)", cd.erro],
    ["Advertências antes (ocorrências)", ca.advertencia], ["Advertências depois (ocorrências)", cd.advertencia],
  ];
  if (v) resumo.push(["Valor SIGTAP antes (R$)", reais(v.total_antes)], ["Valor SIGTAP depois (R$)", reais(v.total_depois)], ["Diferença (R$)", reais(v.diferenca)]);
  resumo.push(["Aviso", "Regras marcadas como não confirmadas ainda não foram provadas com arquivo rejeitado e retorno oficial. O valor usa só a tabela SIGTAP, sem teto, glosa nem incentivo."]);
  const grupos: [string, DiferencaDeRegra[]][] = [["Resolvida", r.comparacao.resolvidos], ["Nova", r.comparacao.novos], ["Continua", r.comparacao.persistem]];
  return {
    titulo: `Comparação de remessas ${r.tipo.toUpperCase()}`,
    abas: [
      { nome: "Resumo", colunas: ["Item", "Valor"], linhas: resumo },
      { nome: "Regras", colunas: ["Situação", "Gravidade", "Regra", "Título", "Onde", "Ocorrências antes", "Ocorrências depois"],
        linhas: grupos.flatMap(([s, v2]) => v2.map((d) => [s, ROTULO_DA_SEVERIDADE[d.severidade], d.regra, d.titulo,
          [d.registro ? `linha tipo ${d.registro}` : "", d.campo ? `campo ${d.campo}` : ""].filter(Boolean).join(" · "), d.antes, d.depois])) },
    ],
  };
}
