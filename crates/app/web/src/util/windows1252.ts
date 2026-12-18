/**
 * Os arquivos oficiais do SIGTAP são lidos como ISO-8859-1 e o dado guardado fica byte a byte (a reconstrução precisa ser exata).
 * Mas o texto oficial traz bytes 0x80 a 0x9F do Windows-1252 (travessão, aspas): em ISO-8859-1 eles são caracteres de controle
 * (U+0080 a U+009F) que a tela e o papel mostram como quadrado. Aqui só se troca o que SE MOSTRA; nada guardado muda.
 */
const WINDOWS_1252: Record<number, string> = {
  0x80: "€",
  0x82: "‚",
  0x83: "ƒ",
  0x84: "„",
  0x85: "…",
  0x86: "†",
  0x87: "‡",
  0x88: "ˆ",
  0x89: "‰",
  0x8A: "Š",
  0x8B: "‹",
  0x8C: "Œ",
  0x8E: "Ž",
  0x91: "‘",
  0x92: "’",
  0x93: "“",
  0x94: "”",
  0x95: "•",
  0x96: "–",
  0x97: "—",
  0x98: "˜",
  0x99: "™",
  0x9A: "š",
  0x9B: "›",
  0x9C: "œ",
  0x9E: "ž",
  0x9F: "Ÿ",
};

const CONTROLE_C1 = /[\u0080-\u009F]/;
const CONTROLE_C1_TODOS = /[\u0080-\u009F]/g;

/** Troca os controles U+0080..U+009F pelo caractere do Windows-1252 (os 5 sem correspondência ficam como estão). */
export function comoWindows1252(texto: string): string {
  return CONTROLE_C1.test(texto) ? texto.replace(CONTROLE_C1_TODOS, (c) => WINDOWS_1252[c.charCodeAt(0)] ?? c) : texto;
}

/** Aplica `comoWindows1252` a todos os textos de uma resposta do programa (objetos e listas), sem alterar o original. */
export function textosComoWindows1252<T>(valor: T): T {
  if (typeof valor === "string") return comoWindows1252(valor) as T;
  if (Array.isArray(valor)) {
    let mudou = false;
    const novo = valor.map((v) => { const n = textosComoWindows1252(v); if (n !== v) mudou = true; return n; });
    return (mudou ? novo : valor) as T;
  }
  if (valor && typeof valor === "object") {
    let mudou = false;
    const novo: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(valor)) { const n = textosComoWindows1252(v); if (n !== v) mudou = true; novo[k] = n; }
    return (mudou ? novo : valor) as T;
  }
  return valor;
}
