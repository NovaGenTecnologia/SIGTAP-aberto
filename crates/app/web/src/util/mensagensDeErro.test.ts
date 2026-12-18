import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";

/** Guarda: toda mensagem de reserva de textoDoErro diz o que não deu certo (nunca "erro genérico"). */
function arquivos(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) return arquivos(p);
    return /\.(ts|tsx)$/.test(n) && !/\.test\./.test(n) ? [p] : [];
  });
}

test("as mensagens de reserva dizem o que falhou, com ao menos 4 palavras após 'Não foi possível'", () => {
  const achadas: { arq: string; msg: string }[] = [];
  for (const arq of arquivos(join(__dirname, ".."))) {
    const src = readFileSync(arq, "utf8");
    for (const m of src.matchAll(/textoDoErro\([^,()]+,\s*"([^"]*)"\)/g)) achadas.push({ arq, msg: m[1] ?? "" });
  }
  expect(achadas.length).toBeGreaterThan(5);
  for (const { arq, msg } of achadas) {
    expect(msg, arq).toMatch(/^Não foi possível .+\.$/);
    expect(msg.split(/\s+/).length, `${arq}: "${msg}" é genérica`).toBeGreaterThanOrEqual(6);
  }
});
