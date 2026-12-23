// Confere a licença das dependências de produção sem ferramenta de terceiros.
// Fonte: package-lock.json (quem é de produção) + package.json de cada pacote instalado.
// Uso: node scripts/licencas.mjs [pasta-do-projeto]
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export const PERMITIDAS = new Set([
  "MIT", "ISC", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "0BSD", "CC0-1.0", "BlueOak-1.0.0",
  "OFL-1.1", "Python-2.0", "CC-BY-4.0", "Unlicense",
]);

function textoDaLicenca(pj) {
  if (typeof pj.license === "string") return pj.license;
  if (pj.license && typeof pj.license.type === "string") return pj.license.type;
  if (Array.isArray(pj.licenses)) return pj.licenses.map((l) => (typeof l === "string" ? l : l?.type)).filter(Boolean).join(" OR ");
  return "";
}

export function conferir(raiz, permitidas = PERMITIDAS) {
  const lock = JSON.parse(readFileSync(join(raiz, "package-lock.json"), "utf8"));
  const total = [];
  const fora = [];
  for (const [caminho, info] of Object.entries(lock.packages ?? {})) {
    if (caminho === "" || info.dev || info.link) continue; // raiz, só-desenvolvimento, links
    const arq = join(raiz, caminho, "package.json");
    if (!existsSync(arq)) { fora.push(`${caminho}: não instalado (rode npm ci)`); continue; }
    const pj = JSON.parse(readFileSync(arq, "utf8"));
    const texto = textoDaLicenca(pj);
    total.push(caminho);
    // "(MIT OR Apache-2.0)" vale se ao menos uma alternativa é permitida; "AND" exige todas.
    const ok = texto.replace(/[()]/g, "").split(/\s+OR\s+/).some((alt) =>
      alt.split(/\s+AND\s+/).every((l) => permitidas.has(l.trim())));
    if (!ok) fora.push(`${caminho}: ${texto || "sem licença declarada"}`);
  }
  return { total: total.length, fora };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const { total, fora } = conferir(resolve(process.argv[2] ?? process.cwd()));
  if (fora.length) { console.error("Licenças fora da lista permitida:\n" + fora.join("\n")); process.exit(1); }
  console.log(`${total} pacotes de produção conferidos; todos com licença compatível com a AGPL-3.0.`);
}
