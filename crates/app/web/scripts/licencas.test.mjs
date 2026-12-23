import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { conferir } from "./licencas.mjs";

function projeto(pacotes) {
  const raiz = mkdtempSync(join(tmpdir(), "licencas-"));
  const lock = { packages: { "": {} } };
  for (const [nome, { pj, dev }] of Object.entries(pacotes)) {
    lock.packages[`node_modules/${nome}`] = dev ? { dev: true } : {};
    mkdirSync(join(raiz, "node_modules", nome), { recursive: true });
    writeFileSync(join(raiz, "node_modules", nome, "package.json"), JSON.stringify(pj));
  }
  writeFileSync(join(raiz, "package-lock.json"), JSON.stringify(lock));
  return raiz;
}

test("aceita licenças permitidas, inclusive alternativas com OR", () => {
  const r = projeto({ a: { pj: { license: "MIT" } }, b: { pj: { license: "(MIT OR GPL-3.0)" } } });
  try { assert.deepEqual(conferir(r), { total: 2, fora: [] }); } finally { rmSync(r, { recursive: true }); }
});

test("falha com licença fora da lista, com AND parcial e sem licença", () => {
  const r = projeto({
    a: { pj: { license: "GPL-3.0" } },
    b: { pj: { license: "MIT AND GPL-3.0" } },
    c: { pj: {} },
    d: { pj: { license: "GPL-3.0" }, dev: true }, // só desenvolvimento: ignorado
  });
  try {
    const { total, fora } = conferir(r);
    assert.equal(total, 3);
    assert.equal(fora.length, 3);
    assert.ok(fora.every((l) => !l.includes("node_modules/d")));
  } finally { rmSync(r, { recursive: true }); }
});

test("falha quando o pacote não está instalado", () => {
  const r = projeto({});
  writeFileSync(join(r, "package-lock.json"), JSON.stringify({ packages: { "": {}, "node_modules/x": {} } }));
  try { assert.equal(conferir(r).fora.length, 1); } finally { rmSync(r, { recursive: true }); }
});
