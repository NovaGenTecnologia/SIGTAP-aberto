import { useEffect, useState, type ReactNode } from "react";
import { Botao } from "../componentes/base/Botao";
import { Marca } from "../componentes/dominio/Marca";
import { EstadoErro } from "../componentes/dominio/Estados";
import { useEstadoDaAbertura, useSituacao } from "../dados/consultas";
import { ir } from "./rotas";
import { ConfirmarSaida } from "./ConfirmarSaida";
import { Rodape } from "./Rodape";
import { Topo } from "./Topo";
import { Trilho } from "./Trilho";
import "./shell.css";

// O programa abre em 2 s: a animação de inicialização toca inteira (1,84 s) e a abertura sai em 0,16 s.
// Com redução de movimento não há o que esperar: a interface entra assim que os dados chegam.
const MOVIMENTO_DA_ABERTURA_MS = 1840;
const SAIDA_DA_ABERTURA_MS = 160;

function movimentoReduzido(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

// Frases que acompanham a animação, na ordem do que o programa faz ao abrir.
const FRASES_DA_ABERTURA = ["Preparando o programa", "Conferindo os dados guardados", "Abrindo a tabela de procedimentos", "Organizando as competências", "Quase pronto"];
const TROCA_DE_FRASE_MS = 900;

function Abertura({ saindo, esperando, andamento }: { saindo: boolean; esperando: boolean; andamento?: string }) {
  const [indice, setIndice] = useState(0);
  useEffect(() => {
    const t = setInterval(() => setIndice((i) => Math.min(i + 1, FRASES_DA_ABERTURA.length - 1)), TROCA_DE_FRASE_MS);
    return () => clearInterval(t);
  }, []);
  const texto = andamento && andamento !== "Abrindo o programa" ? andamento : FRASES_DA_ABERTURA[indice];
  return (
    <div className={saindo ? "abertura abertura--saindo" : "abertura"}>
      <Marca variante="vertical" animacao={esperando ? "sutil" : "inicial"} altura={168} />
      <p className="abertura__texto" role="status" aria-live="polite" key={texto}>{texto}</p>
    </div>
  );
}

export function Shell({ children, assistente }: { children: ReactNode; assistente?: (aoConcluir: () => void) => ReactNode }) {
  const situacao = useSituacao();
  const [reduzido] = useState(movimentoReduzido);
  const [movimentoCumprido, setMovimentoCumprido] = useState(reduzido);
  const [abertura, setAbertura] = useState(true);
  useEffect(() => {
    if (reduzido) return;
    const t = setTimeout(() => setMovimentoCumprido(true), MOVIMENTO_DA_ABERTURA_MS);
    return () => clearTimeout(t);
  }, [reduzido]);

  const pronto = !situacao.isPending;
  const andamentoDaAbertura = useEstadoDaAbertura(!pronto);
  // Erro aparece na hora; os dados esperam a animação terminar.
  const liberado = situacao.isError || (pronto && movimentoCumprido);
  useEffect(() => {
    if (!liberado) return;
    const t = setTimeout(() => setAbertura(false), reduzido ? 0 : SAIDA_DA_ABERTURA_MS);
    return () => clearTimeout(t);
  }, [liberado, reduzido]);

  return (
    <>
      {liberado && <Moldura situacao={situacao} entrando={!reduzido} assistente={assistente}>{children}</Moldura>}
      {abertura && <Abertura saindo={liberado} esperando={movimentoCumprido && !pronto} andamento={andamentoDaAbertura.data?.mensagem} />}
    </>
  );
}

function Moldura({ situacao, entrando, assistente, children }: { situacao: ReturnType<typeof useSituacao>; entrando: boolean; assistente?: (aoConcluir: () => void) => ReactNode; children: ReactNode }) {
  const s = situacao.data;
  // Na primeira execução o assistente fica até o fim, mesmo depois que o SIGTAP carregado já tira a situação de "primeira execução".
  const [emAssistente, setEmAssistente] = useState(() => !!s && s.primeira_execucao && s.bloqueio === null && !s.recuperacao);
  if (situacao.isError) return <div className="shell shell--simples"><EstadoErro mensagem={(situacao.error as Error).message} aoTentar={() => void situacao.refetch()} /></div>;
  if (!s) return null;
  const bloqueado = s.bloqueio !== null;
  if (emAssistente && assistente && !bloqueado) return <>{assistente(() => setEmAssistente(false))}</>;
  return (
    <div className={entrando ? "shell shell--entra" : "shell"}>
      <Topo competencias={s.competencias} bloqueado={bloqueado} />
      <Trilho />
      <main className="shell__conteudo" id="conteudo" tabIndex={-1}>
        {bloqueado
          ? <EstadoErro mensagem="Os dados desta pasta são de uma versão mais nova do programa. Atualize o programa para usá-los." aoTentar={() => void situacao.refetch()} />
          : <>
              {s.recuperacao !== null && (
                <div className="shell__aviso" role="alert">
                  <p>Há bancos de dados danificados ou de versão anterior. Abra Dados para recriá-los.</p>
                  <Botao onPress={() => ir("dados")}>Abrir Dados</Botao>
                </div>
              )}
              {s.aviso_integridade && (
                <div className="shell__aviso" role="alert">
                  <p>{s.aviso_integridade}</p>
                  <Botao onPress={() => ir("dados")}>Abrir Dados</Botao>
                </div>
              )}
              {children}
            </>}
      </main>
      <Rodape competencias={s.competencias} />
      <ConfirmarSaida />
    </div>
  );
}
