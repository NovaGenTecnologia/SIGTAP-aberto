import type { AchadoDaConferencia, RelatorioDaConferencia, ResultadoDaConferencia } from "../../api/tipos";
import { contar, filtrar, linhasDeExemplo, nomeDoRelatorio, onde, planilhaAgregadaDoLote, planilhaDoLote, planilhaDoRelatorio, resumoPorRegra, rotuloDaCompetencia } from "./modelo";

const achado = (o: Partial<AchadoDaConferencia>): AchadoDaConferencia => ({
  regra: "LEI-001", severidade: "erro", estado: "nao_confirmada", titulo: "t", orientacao: "o", moterro: null,
  registro: null, campo: null, ocorrencias: 1, exemplos: [], detalhe: null, ...o,
});

test("conta ocorrências por gravidade, não achados", () => {
  const r: RelatorioDaConferencia = { leiaute: "BPA", competencia: "202608", linhas: 10, achados: [
    achado({ ocorrencias: 3 }), achado({ regra: "SIG-003", severidade: "advertencia", ocorrencias: 7 }), achado({ regra: "SIG-000", severidade: "informacao" }),
  ] };
  expect(contar(r)).toEqual({ erro: 3, advertencia: 7, informacao: 1 });
});

test("filtra e ordena: erro, advertência, informação", () => {
  const todos = [achado({ regra: "SIG-000", severidade: "informacao" }), achado({ regra: "SIG-003", severidade: "advertencia" }), achado({ regra: "LEI-004" }), achado({ regra: "CAB-001" })];
  expect(filtrar(todos, "todas").map((a) => a.regra)).toEqual(["CAB-001", "LEI-004", "SIG-003", "SIG-000"]);
  expect(filtrar(todos, "advertencia").map((a) => a.regra)).toEqual(["SIG-003"]);
});

test("onde e linhas de exemplo", () => {
  expect(onde(achado({ registro: "03", campo: "prd-pa (27-36)" }))).toBe("linha tipo 03 · campo prd-pa (27-36)");
  expect(onde(achado({}))).toBe("");
  expect(linhasDeExemplo(achado({ ocorrencias: 1, exemplos: [5] }))).toBe("linha 5");
  expect(linhasDeExemplo(achado({ ocorrencias: 9, exemplos: [5, 6] }))).toBe("linhas 5, 6 e outras");
  expect(linhasDeExemplo(achado({ ocorrencias: 0 }))).toBe("");
});

test("competência e nome do relatório sem o nome do arquivo do hospital", () => {
  expect(rotuloDaCompetencia("202608")).toBe("08/2026");
  expect(rotuloDaCompetencia(null)).toBe("não identificada");
  expect(nomeDoRelatorio("bpa", "202608")).toBe("conferencia-bpa-202608");
  expect(nomeDoRelatorio("apac", null)).toBe("conferencia-apac");
});

test("planilha do relatório com valor: traz o total SA e os itens fora do total com o motivo, sem paciente", () => {
  const r: RelatorioDaConferencia = { leiaute: "APAC", competencia: "202608", linhas: 3, achados: [] };
  const valor = { tipo: "apac" as const, linhas_ignoradas: 2, simulacao: { competencia: "202608", total_ambulatorial: 25000, total_hospitalar: 0, por_financiamento: { "04": 25000 }, nao_encontrados: ["0000000000"], aviso: "Conta da tabela.",
    itens: [{ codigo: "0901010014" }, { codigo: "0305010034", fora_do_total: "O SIGTAP não admite este procedimento em BPA/APAC (SIG-002): não entra no total." }] } };
  const p = planilhaDoRelatorio(r, valor);
  expect(p.abas.map((a) => a.nome)).toEqual(["Resumo", "Achados", "Valor pela tabela", "Fora do total"]);
  expect(p.abas[2]!.linhas).toContainEqual(["Total ambulatorial SA (R$)", 250]);
  expect(p.abas[2]!.linhas).toContainEqual(["Financiamento 04 (R$)", 250]);
  expect(p.abas[2]!.linhas).toContainEqual(["Procedimentos fora do total", 1]);
  expect(p.abas[3]!.linhas.map((l) => l[0])).toEqual(["0305010034", "0000000000"]);
  expect(JSON.stringify(p)).not.toMatch(/hospitalar \(SH/i);
  expect(planilhaDoRelatorio(r).abas).toHaveLength(2);
});

test("planilha do relatório: resumo e achados ordenados, sem conteúdo de campo", () => {
  const r: RelatorioDaConferencia = { leiaute: "BPA", competencia: "202608", linhas: 100, achados: [
    achado({ regra: "SIG-003", severidade: "advertencia", ocorrencias: 7, exemplos: [3, 9], registro: "03", campo: "prd-pa (27-36)" }),
    achado({ regra: "CTL-001", ocorrencias: 1, moterro: "12" }),
  ] };
  const p = planilhaDoRelatorio(r);
  expect(p.abas.map((a) => a.nome)).toEqual(["Resumo", "Achados"]);
  expect(p.abas[0]!.linhas).toContainEqual(["Competência", "08/2026"]);
  expect(p.abas[0]!.linhas).toContainEqual(["Erros (ocorrências)", 1]);
  const l = p.abas[1]!.linhas;
  expect(l).toHaveLength(2);
  expect(l[0]![1]).toBe("CTL-001");
  expect(l[0]![4]).toBe("12");
  expect(l[1]).toEqual(["Advertência", "SIG-003", "t", "não confirmada", "", "linha tipo 03 · campo prd-pa (27-36)", 7, "3, 9", "", "o"]);
});

const arq = (achados: AchadoDaConferencia[], competencia = "202608"): ResultadoDaConferencia =>
  ({ arquivo: "x", tipo: "bpa", tamanho_bytes: 1, cruzou_sigtap: true, texto: "", relatorio: { leiaute: "BPA", competencia, linhas: 10, achados } });

test("resumo por regra soma as ocorrências entre arquivos, conta os arquivos e ordena por gravidade e volume", () => {
  const lote = [
    arq([achado({ regra: "SIG-002", ocorrencias: 4 }), achado({ regra: "SIG-002", registro: "03", ocorrencias: 1 }), achado({ regra: "SIG-003", severidade: "advertencia", ocorrencias: 9 })]),
    arq([achado({ regra: "SIG-002", ocorrencias: 2 }), achado({ regra: "LEI-004", ocorrencias: 20 })]),
    arq([]),
  ];
  expect(resumoPorRegra(lote).map((r) => [r.regra, r.ocorrencias, r.arquivos])).toEqual([["LEI-004", 20, 1], ["SIG-002", 7, 2], ["SIG-003", 9, 1]]);
});

test("planilha do lote numera os arquivos e não leva o nome original", () => {
  const pl = planilhaDoLote([arq([achado({ ocorrencias: 3 })]), arq([], "202609")]);
  expect(pl.abas.map((a) => a.nome)).toEqual(["Arquivos", "Por regra"]);
  expect(pl.abas[0]!.linhas).toEqual([["Arquivo 1", "BPA", "08/2026", 10, 3, 0, 0, "", "", ""], ["Arquivo 2", "BPA", "09/2026", 10, 0, 0, 0, "", "", ""]]);
  expect(pl.abas[1]!.linhas).toEqual([["Erro", "LEI-001", "t", "não confirmada", 3, 1]]);
});

test("planilha agregada do lote: uma linha por arquivo e regra, soma a regra repetida e mantém arquivo sem achado", () => {
  const pl = planilhaAgregadaDoLote([
    arq([achado({ regra: "SIG-002", severidade: "advertencia", ocorrencias: 4 }), achado({ regra: "SIG-002", severidade: "advertencia", registro: "03", ocorrencias: 1 }), achado({ regra: "LEI-004", ocorrencias: 2 })]),
    arq([], "202609"),
  ]);
  expect(pl.abas).toHaveLength(1);
  expect(pl.abas[0]!.linhas).toEqual([
    ["Arquivo 1", "BPA", "08/2026", "Erro", "LEI-004", "t", "não confirmada", 2],
    ["Arquivo 1", "BPA", "08/2026", "Advertência", "SIG-002", "t", "não confirmada", 5],
    ["Arquivo 2", "BPA", "09/2026", "", "", "", "", 0],
  ]);
  expect(pl.abas[0]!.linhas.every((l) => l.length === pl.abas[0]!.colunas.length)).toBe(true);
});

test("planilha do lote leva o valor SIGTAP (só SA) e os itens fora do total de cada arquivo", () => {
  const comValor: ResultadoDaConferencia = { ...arq([]), valor: { tipo: "bpa", linhas_ignoradas: 0, simulacao: { competencia: "202608", total_ambulatorial: 20500, total_hospitalar: 99900, por_financiamento: {}, nao_encontrados: [], aviso: "", itens: [{ codigo: "0301010072", fora_do_total: null }, { codigo: "0305010034", fora_do_total: "não admitido no instrumento" }] } } };
  const pl = planilhaDoLote([comValor, arq([])]);
  expect(pl.abas[0]!.colunas.slice(-3)).toEqual(["Valor SIGTAP, só SA (R$)", "Itens fora do total", "APAC sem verificação dos secundários"]);
  expect(pl.abas[0]!.linhas.map((l) => l.slice(-3))).toEqual([[205, 1, 0], ["", "", ""]]);
  const semPrincipal: ResultadoDaConferencia = { ...comValor, valor: { ...comValor.valor!, apac_sem_principal: 2, apac_sem_corpo: 1 } };
  expect(planilhaDoLote([semPrincipal]).abas[0]!.linhas[0]!.slice(-1)).toEqual([3]);
});
