import { comoWindows1252, textosComoWindows1252 } from "./windows1252";

test("troca o controle U+0096 pelo travessão e mantém o resto", () => {
  expect(comoWindows1252("03.01.04.016\u0096 Consulta")).toBe("03.01.04.016– Consulta");
  expect(comoWindows1252("\u0093aspas\u0094 e \u0085")).toBe("“aspas” e …");
  expect(comoWindows1252("Ação normal")).toBe("Ação normal");
  expect(comoWindows1252("\u0081")).toBe("\u0081");
});

test("percorre objetos e listas sem alterar o original e devolve o mesmo objeto se nada muda", () => {
  const entrada = { a: ["x\u0096y", { b: "ok" }], n: 3 };
  const saida = textosComoWindows1252(entrada);
  expect(saida).toEqual({ a: ["x–y", { b: "ok" }], n: 3 });
  expect(entrada.a[0]).toBe("x\u0096y");
  const limpo = { a: ["ok"] };
  expect(textosComoWindows1252(limpo)).toBe(limpo);
});
