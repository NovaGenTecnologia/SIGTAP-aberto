import type { ReactNode, Ref } from "react";

/** Cabeçalho único das telas: título, uma linha de contexto (só o que muda por tela) e as ações da página à direita. */
export function CabecalhoDePagina({ titulo, contexto, acoes, refTitulo }: { titulo: ReactNode; contexto?: ReactNode; acoes?: ReactNode; refTitulo?: Ref<HTMLHeadingElement> }) {
  return (
    <header className="pagina-cab">
      <div className="pagina-cab__texto">
        <h1 ref={refTitulo} tabIndex={refTitulo ? -1 : undefined}>{titulo}</h1>
        {contexto && <p className="pagina-cab__contexto">{contexto}</p>}
      </div>
      {acoes && <div className="pagina-cab__acoes">{acoes}</div>}
    </header>
  );
}
