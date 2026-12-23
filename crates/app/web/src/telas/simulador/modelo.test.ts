import { lerEntradas, planilhaDaSimulacao } from "./modelo";
import type { Simulacao } from "../../api/tipos";

test("lê código e quantidade com vários separadores e máscara", () => {
  const r = lerEntradas("0301010072 10\n03.01.01.007-2:5\n\n0301010072;2\n0301010072,\t3");
  expect(r.erros).toEqual([]);
  expect(r.entradas.map((e) => [e.codigo, e.quantidade])).toEqual([["0301010072", 10], ["0301010072", 5], ["0301010072", 2], ["0301010072", 3]]);
});

test("recusa linha sem quantidade, quantidade zero, código curto ou sobra", () => {
  const r = lerEntradas("0301010072\n0301010072 0\n123 4\n0301010072 1 2\n0301010072 1,5");
  expect(r.entradas).toEqual([]);
  expect(r.erros).toHaveLength(5);
  expect(r.erros[0]).toMatch(/^Linha 1:/);
});

test("a planilha leva reais, financiamento e os avisos como não confirmados", () => {
  const s: Simulacao = {
    competencia: "202609", nao_encontrados: ["9999999999"], incompativeis: [{ a: "0301010072", b: "0301010080" }],
    total_ambulatorial: 1000, total_hospitalar: 250, por_financiamento: { "04": 1000 }, por_financiamento_hospitalar: { "04": 250 }, aviso: "x",
    itens: [{ codigo: "0301010072", nome: "Consulta", quantidade: 10, sa_unitario: 100, sh_unitario: 0, sp_unitario: 0, sa: 1000, sh: 0, sp: 0, hospitalar: 0, financiamento: "04", avisos: ["Regra não confirmada."] }],
  };
  const p = planilhaDaSimulacao(s);
  expect(p.abas[0]!.linhas[0]!.slice(2, 7)).toEqual([10, 1, 0, 0, 10]);
  expect(p.abas[1]!.linhas).toEqual([["04", 10, 2.5]]); // SA e SH+SP em colunas separadas, sem soma
  expect(p.abas[2]!.linhas[3]).toEqual(["Não encontrados na competência", "9999999999"]);
});
