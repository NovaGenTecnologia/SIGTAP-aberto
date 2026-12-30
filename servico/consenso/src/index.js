// Serviço de votos TUSS x SIGTAP (Cloudflare Worker + D1).
// Só acumula votos. O consenso é calculado e assinado pelo mantenedor, fora daqui.
// Nada de paciente, unidade ou arquivo do programa chega aqui; o endereço de rede da conexão
// só é visto para limitar excesso e nunca é gravado.

const PADRAO = {
  POW_BITS: 20,
  MAX_LOTE: 50,
  MAX_VOTOS_CHAVE_DIA: 100,
  MAX_LINHAS_CHAVE: 3000,
  MAX_CHAVES_NOVAS_DIA: 2000,
  MAX_VOTOS_DIA: 20000,
  // Parte do teto diário reservada a chaves com menos de 2 dias: quem cria chaves em massa só
  // consome esta parte e não cala as instalações já conhecidas.
  MAX_VOTOS_NOVAS_DIA: 5000,
};
const MAX_CORPO = 8192;
const MAX_EXPORTAR = 50000;
const enc = new TextEncoder();

function cfg(env, nome) {
  const v = Number.parseInt(env[nome], 10);
  return Number.isInteger(v) && v >= 0 ? v : PADRAO[nome];
}

function resp(status, corpo, extra = {}) {
  const texto = typeof corpo === "string" ? corpo : JSON.stringify(corpo);
  return new Response(texto, {
    status,
    headers: {
      "content-type": typeof corpo === "string" ? "text/csv; charset=utf-8" : "application/json",
      "cache-control": "no-store",
      "x-content-type-options": "nosniff",
      ...extra,
    },
  });
}
const erro = (status, codigo, msg) => resp(status, { ok: false, erro: codigo, mensagem: msg });

const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");
async function sha256(texto) {
  return new Uint8Array(await crypto.subtle.digest("SHA-256", enc.encode(texto)));
}
function bitsZero(bytes, n) {
  let i = 0;
  for (; n >= 8; n -= 8, i++) if (bytes[i] !== 0) return false;
  return n === 0 || (bytes[i] >> (8 - n)) === 0;
}
const ehChave = (c) => typeof c === "string" && /^[0-9a-f]{32}$/.test(c);
const ehNonce = (n) => typeof n === "string" && /^[0-9a-z]{1,16}$/.test(n);

/** Prova de trabalho: sha256("<chave>:<dia>:<nonce>") com `bits` bits zero à esquerda; vale para
 * o dia (UTC) de hoje ou de ontem, o que impede juntar provas prontas de uma vez para outro dia. */
export async function provaValida(chave, nonce, bits, dia) {
  if (!ehNonce(nonce)) return false;
  const ontem = new Date(Date.parse(`${dia}T00:00:00Z`) - 86400000).toISOString().slice(0, 10);
  for (const d of [dia, ontem]) {
    if (bitsZero(await sha256(`${chave}:${d}:${nonce}`), bits)) return true;
  }
  return false;
}

/** Compara em tempo constante: compara os hashes, que têm sempre o mesmo tamanho. */
async function igual(a, b) {
  const x = await sha256(`token:${a}`);
  const y = await sha256(`token:${b}`);
  let d = 0;
  for (let i = 0; i < x.length; i++) d |= x[i] ^ y[i];
  return d === 0;
}

/** Lê o corpo sem passar do limite, mesmo sem content-length (envio em pedaços). */
async function lerCorpo(req, max) {
  if (!req.body) return "";
  const leitor = req.body.getReader();
  const partes = [];
  let total = 0;
  for (;;) {
    const { done, value } = await leitor.read();
    if (done) break;
    total += value.length;
    if (total > max) {
      await leitor.cancel();
      return null;
    }
    partes.push(value);
  }
  const todo = new Uint8Array(total);
  let o = 0;
  for (const p of partes) (todo.set(p, o), (o += p.length));
  return new TextDecoder().decode(todo);
}

/** Valida o corpo; devolve {chave, nonce, votos} ou texto de erro. */
function validar(corpo, maxLote) {
  let j;
  try {
    j = JSON.parse(corpo);
  } catch {
    return "JSON inválido.";
  }
  if (j === null || typeof j !== "object" || Array.isArray(j)) return "Corpo inválido.";
  const chavesOk = Object.keys(j).every((k) => ["v", "chave", "pow", "votos"].includes(k));
  if (!chavesOk || j.v !== 1) return "Versão ou campos inválidos.";
  if (!ehChave(j.chave)) return "Chave anônima inválida.";
  if (j.pow !== undefined && !ehNonce(j.pow)) return "Prova inválida.";
  if (!Array.isArray(j.votos) || j.votos.length < 1 || j.votos.length > maxLote) {
    return "Quantidade de votos inválida.";
  }
  const vistos = new Set();
  const votos = [];
  for (const x of j.votos) {
    if (x === null || typeof x !== "object" || Array.isArray(x)) return "Voto inválido.";
    if (!Object.keys(x).every((k) => ["t", "s", "v"].includes(k))) return "Voto inválido.";
    if (typeof x.t !== "string" || !/^[0-9]{8}$/.test(x.t)) return "Código TUSS inválido.";
    if (typeof x.s !== "string" || !/^[0-9]{10}$/.test(x.s)) return "Código SIGTAP inválido.";
    if (x.v !== 1 && x.v !== -1) return "Voto deve ser 1 ou -1.";
    const k = `${x.t}|${x.s}`;
    if (vistos.has(k)) return "Voto repetido no lote.";
    vistos.add(k);
    votos.push([x.t, x.s, x.v]);
  }
  return { chave: j.chave, nonce: j.pow, votos };
}

/** Soma `n` ao contador do dia só se não passar do limite. */
async function gastar(db, dia, nome, n, limite) {
  const r = await db
    .prepare(
      "INSERT INTO contadores (dia, nome, n) SELECT ?1, ?2, ?3 WHERE ?3 <= ?4 " +
        "ON CONFLICT (dia, nome) DO UPDATE SET n = n + ?3 WHERE n + ?3 <= ?4",
    )
    .bind(dia, nome, n, limite)
    .run();
  return (r.meta?.changes ?? 0) > 0;
}

async function receber(req, env) {
  if (req.method !== "POST") return erro(405, "metodo", "Use POST.");
  if (!(req.headers.get("content-type") || "").startsWith("application/json")) {
    return erro(415, "tipo", "Envie JSON.");
  }
  const decl = Number.parseInt(req.headers.get("content-length") || "", 10);
  if (Number.isFinite(decl) && decl > MAX_CORPO) return erro(413, "grande", "Corpo grande demais.");

  if (env.LIMITE_IP) {
    const ip = req.headers.get("cf-connecting-ip") || "desconhecido";
    const { success } = await env.LIMITE_IP.limit({ key: ip });
    if (!success) return erro(429, "ritmo", "Muitos envios em pouco tempo. Tente depois.");
  }

  const corpo = await lerCorpo(req, MAX_CORPO);
  if (corpo === null) return erro(413, "grande", "Corpo grande demais.");
  const v = validar(corpo, cfg(env, "MAX_LOTE"));
  if (typeof v === "string") return erro(400, "invalido", v);

  const db = env.DB;
  const dia = (env.AGORA ? new Date(env.AGORA) : new Date()).toISOString().slice(0, 10);
  const id = hex(await sha256(`chave:${v.chave}`)).slice(0, 32);

  const conhecida = await db.prepare("SELECT dia FROM chaves WHERE id = ?1").bind(id).first();
  if (!conhecida) {
    if (!(await provaValida(v.chave, v.nonce, cfg(env, "POW_BITS"), dia))) {
      return erro(403, "prova", "Prova de trabalho ausente ou inválida.");
    }
    if (!(await gastar(db, dia, "chaves-novas", 1, cfg(env, "MAX_CHAVES_NOVAS_DIA")))) {
      return erro(503, "cheio", "Limite diário atingido. Tente amanhã.");
    }
  }
  const n = v.votos.length;
  if (!(await gastar(db, dia, `k:${id}`, n, cfg(env, "MAX_VOTOS_CHAVE_DIA")))) {
    return erro(429, "chave-dia", "Limite diário desta instalação atingido. Tente amanhã.");
  }
  const total = await db.prepare("SELECT COUNT(*) AS n FROM votos WHERE chave = ?1").bind(id).first();
  if ((total?.n ?? 0) + n > cfg(env, "MAX_LINHAS_CHAVE")) {
    return erro(429, "chave-total", "Limite de votos desta instalação atingido.");
  }
  const ontem = new Date(Date.parse(`${dia}T00:00:00Z`) - 86400000).toISOString().slice(0, 10);
  const nova = !conhecida || conhecida.dia >= ontem;
  if (nova && !(await gastar(db, dia, "votos-novas", n, cfg(env, "MAX_VOTOS_NOVAS_DIA")))) {
    return erro(503, "cheio", "Limite diário atingido. Tente amanhã.");
  }
  if (!(await gastar(db, dia, "votos", n, cfg(env, "MAX_VOTOS_DIA")))) {
    return erro(503, "cheio", "Limite diário atingido. Tente amanhã.");
  }

  const cmds = [];
  if (!conhecida) {
    cmds.push(db.prepare("INSERT OR IGNORE INTO chaves (id, dia) VALUES (?1, ?2)").bind(id, dia));
  }
  for (const [t, s, voto] of v.votos) {
    cmds.push(
      db
        .prepare(
          "INSERT INTO votos (chave, tuss, sigtap, voto, dia) VALUES (?1, ?2, ?3, ?4, ?5) " +
            "ON CONFLICT (chave, tuss, sigtap) DO UPDATE SET voto = excluded.voto, dia = excluded.dia",
        )
        .bind(id, t, s, voto, dia),
    );
  }
  cmds.push(db.prepare("DELETE FROM contadores WHERE dia < ?1").bind(dia));
  await db.batch(cmds);
  return resp(200, { ok: true, aceitos: n });
}

async function exportar(req, env, url) {
  const token = env.TOKEN_EXPORTAR;
  if (!token || token.length < 32) return erro(404, "nao-existe", "Não encontrado.");
  const dado = (req.headers.get("authorization") || "").replace(/^Bearer /, "");
  if (!(await igual(dado, token))) return erro(401, "autorizacao", "Não autorizado.");
  const de = Number.parseInt(url.searchParams.get("depois") || "0", 10);
  const r = await env.DB
    .prepare(
      "SELECT rowid AS r, tuss, sigtap, voto, dia, chave FROM votos WHERE rowid > ?1 ORDER BY rowid LIMIT ?2",
    )
    .bind(Number.isInteger(de) && de > 0 ? de : 0, MAX_EXPORTAR)
    .all();
  const linhas = r.results ?? [];
  let csv = "co_tuss;co_sigtap;voto;dia;chave\n";
  for (const l of linhas) csv += `${l.tuss};${l.sigtap};${l.voto === 1 ? "+1" : "-1"};${l.dia};${l.chave}\n`;
  const ultimo = linhas.length === MAX_EXPORTAR ? String(linhas[linhas.length - 1].r) : "";
  return resp(200, csv, { "x-proximo": ultimo });
}

export default {
  async fetch(req, env) {
    try {
      const url = new URL(req.url);
      if (url.pathname === "/v1/votos") return await receber(req, env);
      if (url.pathname === "/v1/exportar" && req.method === "GET") return await exportar(req, env, url);
      return erro(404, "nao-existe", "Não encontrado.");
    } catch {
      return erro(500, "interno", "Falha no serviço. Tente depois.");
    }
  },
};
