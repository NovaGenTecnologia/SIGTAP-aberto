-- Banco D1 do serviço de votos TUSS x SIGTAP. Só o necessário: sem IP, sem texto livre.
CREATE TABLE IF NOT EXISTS chaves (
  id TEXT PRIMARY KEY,          -- 32 hex: hash da chave anônima (a chave em si não é guardada)
  dia TEXT NOT NULL             -- dia do primeiro voto (UTC)
);
CREATE TABLE IF NOT EXISTS votos (
  chave TEXT NOT NULL,
  tuss TEXT NOT NULL,           -- 8 dígitos
  sigtap TEXT NOT NULL,         -- 10 dígitos
  voto INTEGER NOT NULL CHECK (voto IN (1, -1)),
  dia TEXT NOT NULL,            -- dia do voto (UTC), carimbado pelo servidor
  UNIQUE (chave, tuss, sigtap)
);
CREATE TABLE IF NOT EXISTS contadores (
  dia TEXT NOT NULL,
  nome TEXT NOT NULL,
  n INTEGER NOT NULL,
  PRIMARY KEY (dia, nome)
);
