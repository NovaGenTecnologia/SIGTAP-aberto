import { estadoInicial } from "./estadoInicial";

describe("estadoInicial", () => {
  test("sem dados carregados, vazio", () => expect(estadoInicial([], "SP")).toBeNull());
  test("com um estado carregado, esse estado", () => expect(estadoInicial(["MS"], "SP")).toBe("MS"));
  test("com vários, o da unidade selecionada", () => expect(estadoInicial(["MS", "SP"], "MS")).toBe("MS"));
  test("com vários e sem unidade, vazio", () => expect(estadoInicial(["MS", "SP"], undefined)).toBeNull());
  test("com vários e unidade de estado não carregado, vazio", () => expect(estadoInicial(["MS", "SP"], "RJ")).toBeNull());
});
