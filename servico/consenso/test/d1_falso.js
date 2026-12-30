// D1 de mentira sobre node:sqlite, só para os testes locais (mesma forma de uso do D1).
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";

export function bancoNovo() {
  const db = new DatabaseSync(":memory:");
  db.exec(readFileSync(new URL("../schema.sql", import.meta.url), "utf8"));
  const prep = (sql) => {
    let args = [];
    const o = {
      bind: (...a) => ((args = a), o),
      run: async () => {
        const r = db.prepare(sql).run(...args);
        return { meta: { changes: Number(r.changes) } };
      },
      first: async () => db.prepare(sql).get(...args) ?? null,
      all: async () => ({ results: db.prepare(sql).all(...args) }),
      _exec: () => db.prepare(sql).run(...args),
    };
    return o;
  };
  return {
    prepare: prep,
    batch: async (cmds) => {
      db.exec("BEGIN");
      try {
        cmds.forEach((c) => c._exec());
        db.exec("COMMIT");
      } catch (e) {
        db.exec("ROLLBACK");
        throw e;
      }
      return [];
    },
    _db: db,
  };
}
