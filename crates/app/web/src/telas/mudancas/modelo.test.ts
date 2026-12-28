import { descreverItem, nomeDoProcedimento, SECOES, secaoDaTabela, parteMudou, valoresDoProcedimento, variacoesDoValor } from "./modelo";
import { caminhoMudancas, lerMudancas } from "../../shell/rotas";
import type { ItemDeMudanca, LinhaOficial } from "../../api/tipos";

const linha = (nomes: LinhaOficial["nomes"]): LinhaOficial => ({ quantidade: 1, campos: [], nomes });
const item = (chave: Record<string, string>, depois: LinhaOficial | null, tipo: ItemDeMudanca["tipo"] = "incluido"): ItemDeMudanca =>
  ({ tipo, chave, antes: null, depois, campos_alterados: [] });

test("valoresDoProcedimento mantém o SA separado de SH + SP (nunca soma os dois)", () => {
  expect(valoresDoProcedimento({ sa: 100, sh: 20, sp: 3 })).toEqual({ ambulatorial: 100, hospitalar: 23 });
});

test("variacoesDoValor é percentual por parte; sem valor antes não há variação", () => {
  const z = { sa: 0, sh: 0, sp: 0 };
  expect(variacoesDoValor({ sa: 1000, sh: 0, sp: 0 }, { sa: 1100, sh: 0, sp: 0 }).ambulatorial).toBeCloseTo(10);
  expect(variacoesDoValor({ sa: 1000, sh: 0, sp: 0 }, { sa: 900, sh: 0, sp: 0 }).ambulatorial).toBeCloseTo(-10);
  expect(variacoesDoValor(z, { sa: 900, sh: 0, sp: 0 }).ambulatorial).toBeNull();
});

test("quem só mudou no hospitalar não muda no ambulatorial, e vice-versa", () => {
  const antes = { sa: 1000, sh: 500, sp: 100 };
  const soHosp = { sa: 1000, sh: 600, sp: 100 };
  expect(parteMudou(antes, soHosp, "ambulatorial")).toBe(false);
  expect(parteMudou(antes, soHosp, "hospitalar")).toBe(true);
  expect(variacoesDoValor(antes, soHosp).hospitalar).toBeCloseTo((100 * 100) / 600);
  expect(parteMudou(antes, { ...antes, sa: 900 }, "hospitalar")).toBe(false);
});

test("nomeDoProcedimento e descreverItem leem os nomes que o Rust já trouxe", () => {
  const depois = linha([
    { tabela: "tb_procedimento", colunas: ["co_procedimento"], tabela_presente: true, encontrados: [{ no_procedimento: "CONSULTA MEDICA" }] },
    { tabela: "tb_habilitacao", colunas: ["co_habilitacao"], tabela_presente: true, encontrados: [{ no_habilitacao: "Cardiologia" }] },
  ]);
  const i = item({ co_procedimento: "0301010072", co_habilitacao: "1802" }, depois);
  expect(nomeDoProcedimento(i)).toBe("CONSULTA MEDICA");
  expect(descreverItem(i)).toBe("1802 Cardiologia");
});

test("descreverItem de item excluído usa a linha de antes e, sem nome, só o código", () => {
  const antes = linha([{ tabela: "tb_habilitacao", colunas: ["co_habilitacao"], tabela_presente: true, encontrados: [{ no_habilitacao: "Oftalmologia" }] }]);
  const i: ItemDeMudanca = { tipo: "excluido", chave: { co_procedimento: "0301010072", co_habilitacao: "1801" }, antes, depois: null, campos_alterados: [] };
  expect(descreverItem(i)).toBe("1801 Oftalmologia");
  expect(descreverItem(item({ co_procedimento: "1", co_forma: "010101" }, null))).toBe("010101");
  expect(nomeDoProcedimento(item({ co_procedimento: "1" }, null))).toBeNull();
});

test("as tabelas técnicas caem nas quatro seções, com cadastro e auxiliares como resto", () => {
  expect(secaoDaTabela("rl_procedimento_habilitacao")).toBe("habilitacoes");
  expect(secaoDaTabela("rl_procedimento_regra_cond")).toBe("regras");
  expect(secaoDaTabela("rl_procedimento_incremento")).toBe("incrementos");
  expect(secaoDaTabela("tb_cid")).toBe("cadastro");
  expect(SECOES.map((s) => s.id)).toEqual(["habilitacoes", "regras", "incrementos", "cadastro"]);
});

test("a rota de Mudanças guarda De, Para e o filtro, e ignora o que não é competência", () => {
  expect(lerMudancas([])).toEqual({ de: null, para: null, soAfeta: false });
  expect(lerMudancas(["202608", "202609", "afeta"])).toEqual({ de: "202608", para: "202609", soAfeta: true });
  expect(lerMudancas(["x", "202609"])).toEqual({ de: null, para: "202609", soAfeta: false });
  expect(caminhoMudancas({ de: "202608", para: "202609", soAfeta: true })).toEqual(["202608", "202609", "afeta"]);
  expect(caminhoMudancas({ de: null, para: null, soAfeta: false })).toEqual([]);
  expect(caminhoMudancas({ de: null, para: "202609", soAfeta: false })).toEqual(["-", "202609"]);
  expect(lerMudancas(["-", "202609"])).toEqual({ de: null, para: "202609", soAfeta: false });
});

test("agruparPorGrupo separa ambulatorial de hospitalar e ordena pelo maior impacto absoluto da parte na UF", async () => {
  const { agruparPorGrupo } = await import("./modelo");
  const val = (sa: number, sh = 0) => ({ sa, sh, sp: 0 }) as never;
  const v = (proc: string, antes: [number, number], depois: [number, number], ufA: number, ufH = 0, unA = 0) => ({
    procedimento: proc, nome: null, antes: val(...antes), depois: val(...depois),
    impacto_uf_anual_centavos: ufA + ufH, impacto_unidade_anual_centavos: unA,
    impacto_uf_anual_ambulatorial_centavos: ufA, impacto_uf_anual_hospitalar_centavos: ufH,
    impacto_unidade_anual_ambulatorial_centavos: unA, impacto_unidade_anual_hospitalar_centavos: 0,
    unidade_produz: false, unidade_apta: null, afeta: false,
  });
  const valores = [
    v("0301010072", [1000, 0], [1200, 0], 5000), v("0301010080", [500, 0], [400, 0], -2000),
    v("0401010010", [100, 0], [110, 0], -9000, 0, -10), v("0305010034", [0, 800], [0, 900], 0, 7000),
  ];
  const a = agruparPorGrupo(valores, "grupo", "ambulatorial");
  expect(a.map((x) => x.codigo)).toEqual(["04", "03"]);
  expect(a[1]!.ambulatorial).toMatchObject({ mudancas: 2, aumentos: 1, quedas: 1, diferenca_centavos: 100, impacto_uf_anual_centavos: 3000 });
  const h = agruparPorGrupo(valores, "grupo", "hospitalar");
  expect(h.map((x) => x.codigo)).toEqual(["03"]);
  expect(h[0]!.hospitalar).toMatchObject({ mudancas: 1, aumentos: 1, impacto_uf_anual_centavos: 7000 });
  expect(h[0]!.ambulatorial.mudancas).toBe(2); // o 0305010034 só mudou no hospitalar: não entra no ambulatorial
  expect(agruparPorGrupo(valores, "subgrupo", "ambulatorial").map((x) => x.codigo)).toEqual(["0401", "0301"]);
});

import { aumentou } from "./modelo";
describe("aumentou", () => {
  const v = (a: [number, number, number], d: [number, number, number]) => ({
    antes: { sa: a[0], sh: a[1], sp: a[2] }, depois: { sa: d[0], sh: d[1], sp: d[2] },
  }) as never;
  it("separa aumento ambulatorial, hospitalar e total", () => {
    const x = v([10, 5, 5], [12, 4, 4]);
    expect(aumentou(x, "ambulatorial")).toBe(true);
    expect(aumentou(x, "hospitalar")).toBe(false);
    expect(aumentou(x, "total")).toBe(false);
    expect(aumentou(v([10, 5, 5], [10, 6, 5]), "hospitalar")).toBe(true);
    expect(aumentou(x, "todos")).toBe(true);
  });
});
