/** Mensagem de uma falha para mostrar à pessoa: o texto que o programa já devolveu; se não veio nenhum, o que não deu certo e o que fazer. */
export function textoDoErro(e: unknown, aoFalhar: string): string {
  if (typeof e === "string" && e.trim()) return e;
  if (e instanceof Error && e.message.trim()) return e.message;
  return `${aoFalhar} Tente de novo; se continuar, feche e abra o programa.`;
}
