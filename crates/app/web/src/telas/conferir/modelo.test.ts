import type { AchadoDaConferencia, RelatorioDaConferencia } from "../../api/tipos";
import { contar, filtrar, linhasDeExemplo, nomeDoRelatorio, onde, rotuloDaCompetencia } from "./modelo";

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
