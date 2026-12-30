import test from "node:test";
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import worker from "../src/index.js";
import { bancoNovo } from "./d1_falso.js";

const BITS = 8; // barato nos testes
const novoEnv = (extra = {}) => ({
  DB: bancoNovo(),
  POW_BITS: String(BITS),
  AGORA: "2026-12-29T12:00:00Z",
  TOKEN_EXPORTAR: "t".repeat(40),
  ...extra,
});
const chaveNova = () => randomBytes(16).toString("hex");
const zero8 = (chave, dia, n) => createHash("sha256").update(`${chave}:${dia}:${n}`).digest()[0] === 0; // 8 bits
/** `fora`: dias em que a prova NÃO pode valer por acaso (com 8 bits, 1 nonce em 256 vale em outro dia). */
function minerar(chave, dia = "2026-12-29", fora = []) {
  for (let i = 0; ; i++) {
    const n = i.toString(36);
    if (zero8(chave, dia, n) && !fora.some((d) => zero8(chave, d, n))) return n;
  }
}
const voto = (t = "10101012", s = "0101010010", v = 1) => ({ t, s, v });
const pedido = (corpo, cab = {}) =>
  new Request("https://x/v1/votos", {
    method: "POST",
    headers: { "content-type": "application/json", ...cab },
    body: typeof corpo === "string" ? corpo : JSON.stringify(corpo),
  });
const enviar = (env, corpo, cab) => worker.fetch(pedido(corpo, cab), env);
const bom = (chave, votos = [voto()], dia, fora) => ({ v: 1, chave, pow: minerar(chave, dia, fora), votos });
const contar = (env, sql) => env.DB._db.prepare(sql).get().n;

test("voto válido é gravado; a chave em si não fica no banco", async () => {
  const env = novoEnv();
  const c = chaveNova();
  const r = await enviar(env, bom(c));
  assert.equal(r.status, 200);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM votos"), 1);
  assert.equal(contar(env, `SELECT COUNT(*) n FROM votos WHERE chave='${c}'`), 0);
  assert.equal(contar(env, `SELECT COUNT(*) n FROM chaves WHERE id='${c}'`), 0);
});

test("repetir o mesmo envio é inofensivo; voto novo da chave substitui", async () => {
  const env = novoEnv();
  const c = chaveNova();
  for (let i = 0; i < 3; i++) assert.equal((await enviar(env, bom(c))).status, 200);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM votos"), 1);
  await enviar(env, bom(c, [voto("10101012", "0101010010", -1)]));
  assert.equal(contar(env, "SELECT voto n FROM votos"), -1);
});

test("chave nova sem prova de trabalho é recusada; sem escrever nada", async () => {
  const env = novoEnv();
  const c = chaveNova();
  const r = await enviar(env, { v: 1, chave: c, votos: [voto()] });
  assert.equal(r.status, 403);
  const r2 = await enviar(env, { v: 1, chave: c, pow: "zzzz", votos: [voto()] });
  assert.equal(r2.status, 403);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM votos"), 0);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM chaves"), 0);
});

test("chave conhecida não precisa de nova prova", async () => {
  const env = novoEnv();
  const c = chaveNova();
  await enviar(env, bom(c));
  const r = await enviar(env, { v: 1, chave: c, votos: [voto("20202022", "0202020020")] });
  assert.equal(r.status, 200);
});

test("muitas chaves: limite diário de chaves novas", async () => {
  const env = novoEnv({ MAX_CHAVES_NOVAS_DIA: "5" });
  const st = [];
  for (let i = 0; i < 8; i++) st.push((await enviar(env, bom(chaveNova()))).status);
  assert.deepEqual(st, [200, 200, 200, 200, 200, 503, 503, 503]);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM chaves"), 5);
});

test("volume por chave por dia", async () => {
  const env = novoEnv({ MAX_VOTOS_CHAVE_DIA: "10" });
  const c = chaveNova();
  const lote = (a) =>
    Array.from({ length: 5 }, (_, i) => voto(String(10000000 + a * 5 + i), "0101010010"));
  assert.equal((await enviar(env, bom(c, lote(0)))).status, 200);
  assert.equal((await enviar(env, bom(c, lote(1)))).status, 200);
  assert.equal((await enviar(env, bom(c, lote(2)))).status, 429);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM votos"), 10);
});

test("total de votos por chave tem teto", async () => {
  const env = novoEnv({ MAX_LINHAS_CHAVE: "4", MAX_VOTOS_CHAVE_DIA: "100" });
  const c = chaveNova();
  const lote = (a) => [0, 1, 2].map((i) => voto(String(10000000 + a * 3 + i), "0101010010"));
  assert.equal((await enviar(env, bom(c, lote(0)))).status, 200);
  assert.equal((await enviar(env, bom(c, lote(1)))).status, 429);
});

test("teto global de votos por dia protege a cota", async () => {
  const env = novoEnv({ MAX_VOTOS_DIA: "3" });
  assert.equal((await enviar(env, bom(chaveNova()))).status, 200);
  assert.equal((await enviar(env, bom(chaveNova(), [voto(), voto("20202022")]))).status, 200);
  assert.equal((await enviar(env, bom(chaveNova()))).status, 503);
});

test("os contadores do dia seguinte começam do zero", async () => {
  const env = novoEnv({ MAX_VOTOS_DIA: "1" });
  assert.equal((await enviar(env, bom(chaveNova()))).status, 200);
  assert.equal((await enviar(env, bom(chaveNova()))).status, 503);
  env.AGORA = "2026-12-30T00:00:01Z";
  assert.equal((await enviar(env, bom(chaveNova()))).status, 200);
});

test("limite por conexão (robôs): usa o IP só para decidir, sem gravar", async () => {
  const vistos = [];
  const env = novoEnv({
    LIMITE_IP: { limit: async ({ key }) => (vistos.push(key), { success: vistos.length <= 2 }) },
  });
  const st = [];
  for (let i = 0; i < 4; i++) {
    st.push((await enviar(env, bom(chaveNova()), { "cf-connecting-ip": "203.0.113.9" })).status);
  }
  assert.deepEqual(st, [200, 200, 429, 429]);
  const tudo = JSON.stringify([
    env.DB._db.prepare("SELECT * FROM votos").all(),
    env.DB._db.prepare("SELECT * FROM chaves").all(),
    env.DB._db.prepare("SELECT * FROM contadores").all(),
  ]);
  assert.ok(!tudo.includes("203.0.113.9"));
});

test("entrada malformada é recusada com 4xx e nada é gravado", async () => {
  const env = novoEnv();
  const c = chaveNova();
  const p = minerar(c);
  const base = { v: 1, chave: c, pow: p };
  const ruins = [
    "não é json",
    "[]",
    "null",
    "123",
    { ...base, votos: [] },
    { ...base, votos: "x" },
    { ...base, v: 2, votos: [voto()] },
    { ...base, extra: 1, votos: [voto()] },
    { ...base, chave: "ABC", votos: [voto()] },
    { ...base, chave: "g".repeat(32), votos: [voto()] },
    { ...base, votos: [voto("1234567", "0101010010")] },
    { ...base, votos: [voto("123456789", "0101010010")] },
    { ...base, votos: [voto("1234567a", "0101010010")] },
    { ...base, votos: [voto("10101012", "010101001")] },
    { ...base, votos: [voto("10101012", "0101010010", 0)] },
    { ...base, votos: [voto("10101012", "0101010010", "1")] },
    { ...base, votos: [{ t: "10101012", s: "0101010010", v: 1, nota: "oi" }] },
    { ...base, votos: [voto(), voto()] },
    { ...base, votos: [null] },
    { ...base, pow: "../etc" },
    { ...base, votos: [{ t: ["10101012"], s: "0101010010", v: 1 }] },
    { ...base, votos: [voto("10101012'; DROP TABLE votos;--", "0101010010")] },
  ];
  for (const x of ruins) {
    const r = await enviar(env, x);
    assert.ok(r.status >= 400 && r.status < 500, `esperava 4xx para ${JSON.stringify(x)}`);
  }
  assert.equal(contar(env, "SELECT COUNT(*) n FROM votos"), 0);
  assert.equal(contar(env, "SELECT COUNT(*) n FROM chaves"), 0);
});

test("lote acima do máximo e corpo grande demais são recusados", async () => {
  const env = novoEnv();
  const c = chaveNova();
  const muitos = Array.from({ length: 51 }, (_, i) => voto(String(10000000 + i)));
  assert.equal((await enviar(env, bom(c, muitos))).status, 400);
  const grande = { ...bom(c), votos: [voto()], lixo: "x".repeat(9000) };
  assert.equal((await enviar(env, grande)).status, 413);
  const r = await enviar(env, bom(c), { "content-length": "99999" });
  assert.equal(r.status, 413);
});

test("método, caminho e tipo errados", async () => {
  const env = novoEnv();
  const g = await worker.fetch(new Request("https://x/v1/votos"), env);
  assert.equal(g.status, 405);
  const o = await worker.fetch(new Request("https://x/outra"), env);
  assert.equal(o.status, 404);
  const t = await worker.fetch(
    new Request("https://x/v1/votos", { method: "POST", body: "{}", headers: { "content-type": "text/plain" } }),
    env,
  );
  assert.equal(t.status, 415);
});

test("falha interna não vaza detalhe", async () => {
  const env = novoEnv();
  env.DB = { prepare: () => { throw new Error("segredo interno"); } };
  const r = await enviar(env, bom(chaveNova()));
  assert.equal(r.status, 500);
  assert.ok(!(await r.text()).includes("segredo"));
});

test("exportar: exige token; sem token configurado a rota nem existe", async () => {
  const env = novoEnv();
  await enviar(env, bom(chaveNova()));
  const sem = new Request("https://x/v1/exportar");
  assert.equal((await worker.fetch(sem, env)).status, 401);
  const errado = new Request("https://x/v1/exportar", { headers: { authorization: "Bearer " + "x".repeat(40) } });
  assert.equal((await worker.fetch(errado, env)).status, 401);
  const ok = new Request("https://x/v1/exportar", { headers: { authorization: "Bearer " + "t".repeat(40) } });
  const r = await worker.fetch(ok, env);
  assert.equal(r.status, 200);
  const linhas = (await r.text()).trim().split("\n");
  assert.equal(linhas[0], "co_tuss;co_sigtap;voto;dia;chave");
  assert.match(linhas[1], /^10101012;0101010010;\+1;2026-12-29;[0-9a-f]{32}$/);
  const curto = novoEnv({ TOKEN_EXPORTAR: "curto" });
  assert.equal((await worker.fetch(ok, curto)).status, 404);
  const nenhum = novoEnv({ TOKEN_EXPORTAR: undefined });
  assert.equal((await worker.fetch(ok, nenhum)).status, 404);
});

test("prova de outro dia (juntada antes) é recusada; a de ontem ainda vale", async () => {
  const env = novoEnv();
  assert.equal((await enviar(env, bom(chaveNova(), [voto()], "2026-12-20", ["2026-12-28", "2026-12-29"]))).status, 403);
  assert.equal((await enviar(env, bom(chaveNova(), [voto()], "2026-12-28"))).status, 200);
});

test("chaves em massa só gastam a parte reservada: instalação antiga continua votando", async () => {
  const env = novoEnv({ MAX_VOTOS_NOVAS_DIA: "3", MAX_VOTOS_DIA: "100" });
  const velha = chaveNova();
  const idVelha = createHash("sha256").update(`chave:${velha}`).digest("hex").slice(0, 32);
  env.DB._db.prepare("INSERT INTO chaves (id, dia) VALUES (?, '2026-12-01')").run(idVelha);
  for (let i = 0; i < 3; i++) await enviar(env, bom(chaveNova()));
  assert.equal((await enviar(env, bom(chaveNova()))).status, 503);
  assert.equal((await enviar(env, { v: 1, chave: velha, votos: [voto()] })).status, 200);
});

test("corpo em pedaços, sem content-length, também é cortado no limite", async () => {
  const env = novoEnv();
  const pedaco = new TextEncoder().encode("x".repeat(1000));
  const corpo = new ReadableStream({
    pull(c) {
      c.enqueue(pedaco);
    },
  });
  const req = new Request("https://x/v1/votos", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: corpo,
    duplex: "half",
  });
  assert.equal((await worker.fetch(req, env)).status, 413);
});

test("__proto__ e campos estranhos no corpo são recusados", async () => {
  const env = novoEnv();
  const c = chaveNova();
  const txt = `{"v":1,"chave":"${c}","pow":"a","votos":[{"t":"10101012","s":"0101010010","v":1}],"__proto__":{"x":1}}`;
  assert.equal((await enviar(env, txt)).status, 400);
});
