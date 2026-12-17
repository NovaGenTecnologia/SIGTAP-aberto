import { expect, test } from "vitest";
import { textoDoErro } from "./erros";

test("usa o texto que o programa devolveu", () => {
  expect(textoDoErro("Arquivo não encontrado. Escolha outro.", "Não foi possível ler.")).toBe("Arquivo não encontrado. Escolha outro.");
  expect(textoDoErro(new Error("Banco bloqueado. Feche o outro programa."), "Não foi possível ler.")).toBe("Banco bloqueado. Feche o outro programa.");
});

test("sem texto, diz o que falhou e o que fazer (nunca erro genérico)", () => {
  for (const vazio of [undefined, null, "", new Error(""), 42]) {
    const t = textoDoErro(vazio, "Não foi possível ler a produção.");
    expect(t).toContain("Não foi possível ler a produção.");
    expect(t).toMatch(/Tente de novo/);
  }
});
