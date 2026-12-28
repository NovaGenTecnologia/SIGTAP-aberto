import { useIsFetching } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { Abas } from "../../componentes/base/Abas";
import { Carregando, EstadoErro } from "../../componentes/dominio/Estados";
import { useFicha } from "../../dados/consultar";
import { guardarFicha } from "../../dados/fichasRecentes";
import { ir, lerConsultar, useRota, type AbaFicha } from "../../shell/rotas";
import { FaixaDaFicha } from "./FaixaDaFicha";
import { FichaInexistente } from "./FichaInexistente";
import { FichaExigencias } from "./FichaExigencias";
import { FichaExigenciasPapel } from "./FichaExigenciasPapel";
import { FichaHistorico } from "./FichaHistorico";
import { FichaRede } from "./FichaRede";
import { FichaUnidade } from "./FichaUnidade";
import { FichaTuss } from "./FichaTuss";
import { FichaResumo } from "./FichaResumo";
import { montarResumo } from "./modelo/resumo";
import "./ficha.css";

export function Ficha() {
  const { resto } = useRota();
  const rota = lerConsultar(resto);
  const codigo = rota.tela === "ficha" ? rota.codigo : "";
  const aba: AbaFicha = rota.tela === "ficha" ? rota.aba : "resumo";
  const secao = rota.tela === "ficha" ? rota.secao : undefined;
  const q = useFicha(codigo);
  const refTitulo = useRef<HTMLHeadingElement>(null);
  const focado = useRef("");

  // Ao abrir uma ficha, o foco vai para o título (a aba trocada depois não rouba o foco).
  const carregada = q.data !== undefined;
  useEffect(() => {
    if (!carregada || focado.current === codigo) return;
    focado.current = codigo;
    refTitulo.current?.focus();
  }, [carregada, codigo]);

  // Trocar de aba pelo clique, por Enter ou por um "ver" leva o foco ao painel; as setas entre as abas deixam o foco na aba.
  const raiz = useRef<HTMLDivElement>(null);
  const porSetas = useRef(false);
  const abaAnterior = useRef<{ codigo: string; aba: AbaFicha } | null>(null);
  useEffect(() => {
    const antes = abaAnterior.current;
    abaAnterior.current = carregada ? { codigo, aba } : null;
    if (!antes || antes.codigo !== codigo || antes.aba === aba || porSetas.current || secao) return;
    const painel = raiz.current?.querySelector<HTMLElement>('[role="tabpanel"]');
    if (!painel) return;
    painel.tabIndex = -1;
    painel.focus({ preventScroll: true });
  }, [carregada, codigo, aba, secao]);

  // Imprimir leva a ficha inteira (todas as partes), não só a aba aberta: o primeiro pedido monta as partes
  // para a folha e a impressão sai quando nenhuma consulta está em andamento.
  const [pedidos, setPedidos] = useState(0);
  const impresso = useRef(0);
  const buscando = useIsFetching();
  useEffect(() => {
    if (pedidos === 0 || impresso.current === pedidos || buscando > 0 || !carregada) return;
    const t = setTimeout(() => { impresso.current = pedidos; window.print(); }, 100);
    return () => clearTimeout(t);
  }, [pedidos, buscando, carregada]);

  // O papel leva o título da página no cabeçalho; sem isto sai "Consultar". Só durante a impressão.
  const nomeParaPapel = q.data ? `${q.data.codigo_mascarado} · ${montarResumo(q.data).nome}` : "";
  useEffect(() => {
    if (!nomeParaPapel) return;
    let antes = "";
    const trocar = () => { antes = document.title; document.title = nomeParaPapel; };
    const voltar = () => { document.title = antes || document.title; };
    window.addEventListener("beforeprint", trocar);
    window.addEventListener("afterprint", voltar);
    return () => { window.removeEventListener("beforeprint", trocar); window.removeEventListener("afterprint", voltar); };
  }, [nomeParaPapel]);

  // Guarda a ficha aberta nas recentes (só código e nome, neste computador).
  const nomeAberto = q.data ? montarResumo(q.data).nome : "";
  useEffect(() => {
    if (codigo && nomeAberto) guardarFicha(codigo, nomeAberto);
  }, [codigo, nomeAberto]);

  if (!codigo) return null;
  if (q.isError) return <EstadoErro mensagem={q.error instanceof Error ? q.error.message : String(q.error)} aoTentar={() => void q.refetch()} />;
  if (q.data === undefined) return <Carregando rotulo="Abrindo a ficha" />;
  if (q.data === null) return <FichaInexistente codigo={codigo} refTitulo={refTitulo} />;

  const ficha = q.data;
  const resumo = montarResumo(ficha);
  return (
    <div className="ficha" ref={raiz}
      onKeyDownCapture={(e) => { porSetas.current = ["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key) && (e.target as HTMLElement).getAttribute("role") === "tab"; }}
      onPointerDownCapture={() => { porSetas.current = false; }}>
      <FaixaDaFicha ficha={ficha} resumo={resumo} refTitulo={refTitulo} aoImprimir={() => setPedidos((n) => n + 1)} />
      <Abas
        rotulo="Partes da ficha"
        selectedKey={aba}
        onSelectionChange={(k) => ir("consultar", codigo, ...(k === "resumo" ? [] : [String(k)]))}
        abas={[
          { id: "resumo", rotulo: "Resumo", conteudo: <><FichaResumo ficha={ficha} /><FichaUnidade codigo={codigo} /><FichaTuss codigo={codigo} /></> },
          { id: "exigencias", rotulo: "Exigências", conteudo: aba === "exigencias" ? <FichaExigencias ficha={ficha} secao={secao} /> : null },
          { id: "historico", rotulo: "Histórico", conteudo: <FichaHistorico codigo={codigo} /> },
          { id: "rede", rotulo: "Quem faz na rede", conteudo: aba === "rede" ? <FichaRede codigo={codigo} /> : null },
        ]}
      />
      {pedidos > 0 && (
        <div className="ficha__impressao" data-testid="ficha-impressao">
          <h2>Resumo</h2><FichaResumo ficha={ficha} /><FichaTuss codigo={codigo} />
          <h2>Exigências</h2><FichaExigenciasPapel ficha={ficha} />
          <h2>Histórico</h2><FichaHistorico codigo={codigo} papel />
          <h2>Quem faz na rede</h2><FichaRede codigo={codigo} papel />
        </div>
      )}
    </div>
  );
}
