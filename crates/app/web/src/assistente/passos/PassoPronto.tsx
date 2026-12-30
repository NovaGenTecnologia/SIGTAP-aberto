import { useEffect, useState } from "react";
import { abrirSite, producaoBaixar, producaoPlano, tussBaixar, tussEstado } from "../../api/comandos";
import type { PlanoProducao } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { PainelDeTarefa } from "../../componentes/dominio/PainelDeTarefa";
import { Progresso } from "../../componentes/base/Progresso";
import { Selecao } from "../../componentes/base/Selecao";
import { ConfirmarAcao } from "../../componentes/dominio/ConfirmarAcao";
import { useProducao } from "../../dados/consultas";
import { useAcaoDeTarefa } from "../../dados/acaoDeTarefa";
import { useTarefaAtiva } from "../../dados/tarefas";
import type { Pendencia } from "../pendencias";

const SITE_OFICIAL = "http://sigtap.datasus.gov.br/tabela-unificada/app/download.jsp";
const LIMITE_SEM_AVISO = 200 * 1024 * 1024;

const PERIODOS = [1, 3, 6, 12].map((n) => ({ id: String(n), rotulo: n === 1 ? "1 mês" : `${n} meses` }));

export interface PassoProntoProps {
  unidade: string | null;
  uf: string | null;
  pendencias: Pendencia[];
  aoTentar: (p: Pendencia) => void;
  aoCancelar: (p: Pendencia) => void;
  aoAbrir: () => void;
}

function LinhaDePendencia({ p, aoTentar, aoCancelar }: { p: Pendencia; aoTentar: (p: Pendencia) => void; aoCancelar: (p: Pendencia) => void }) {
  const { progresso, fim, ativa, naFila } = p.tarefa;
  const cancelada = !ativa && !!fim && !fim.ok && fim.cancelada;
  const falhou = (!ativa && !!fim && !fim.ok && !fim.cancelada) || cancelada;
  const determinado = ativa && !!progresso && !progresso.indeterminado;
  const detalhe = cancelada ? "Cancelado." : falhou ? [fim.mensagem, p.nota].filter(Boolean).join(" ") : ativa ? progresso?.resumo || progresso?.mensagem || "Em andamento" : naFila > 0 ? "Na fila" : "Aguardando";
  return (
    <li className="pendencia">
      <div className="pendencia__texto">
        <strong>{p.rotulo}</strong>
        <span className="pendencia__detalhe">{detalhe}</span>
      </div>
      {falhou
        ? (
          <>
            <Botao onPress={() => aoTentar(p)}>Tentar de novo</Botao>
            {p.fonte === "sigtap" && <Botao onPress={() => void abrirSite(SITE_OFICIAL)}>Abrir o site oficial</Botao>}
          </>
        )
        : (
          <>
            <Progresso rotulo={p.rotulo} valor={determinado ? Math.round(progresso.fracao * 100) : undefined} />
            {ativa && <Botao onPress={() => aoCancelar(p)}>Cancelar</Botao>}
          </>
        )}
    </li>
  );
}

interface EstadoTussPasso { instalada: boolean; baixando: boolean }

function TussOpcional({ estado, aoMudar }: { estado: EstadoTussPasso; aoMudar: (e: EstadoTussPasso) => void }) {
  const { avisar } = useAvisos();
  const [erro, setErro] = useState<string | null>(null);
  useEffect(() => {
    void (async () => { try { if ((await tussEstado())?.planilha_instalada) aoMudar({ instalada: true, baixando: false }); } catch { /* sem estado: oferece o download */ } })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function baixar() {
    aoMudar({ instalada: false, baixando: true }); setErro(null);
    try {
      const r = await tussBaixar();
      aoMudar({ instalada: true, baixando: false });
      avisar(`Tabela TUSS 22 instalada: ${r.vigentes} códigos vigentes.`, "ok");
    } catch (e) { aoMudar({ instalada: false, baixando: false }); setErro(e instanceof Error ? e.message : String(e)); }
  }

  return (
    <section className="producao-opcional" aria-labelledby="tuss-opcional-titulo">
      <h2 id="tuss-opcional-titulo" className="producao-opcional__titulo">Tabela TUSS (opcional)</h2>
      {estado.instalada ? <p className="passo__resumo">TUSS 22 instalada.</p> : (
        <div className="passo__acoes passo__acoes--base">
          <Botao variante="primario" carregando={estado.baixando} isDisabled={estado.baixando} onPress={() => void baixar()}>Download da TUSS</Botao>
        </div>
      )}
      {erro && <p role="alert" className="passo__erro">{erro}</p>}
    </section>
  );
}

export function PassoPronto({ unidade, uf, pendencias, aoTentar, aoCancelar, aoAbrir }: PassoProntoProps) {
  const { avisar } = useAvisos();
  const producao = useTarefaAtiva("producao");
  const { executar, erro } = useAcaoDeTarefa(producao);
  const [meses, setMeses] = useState(3);
  const [plano, setPlano] = useState<PlanoProducao | null>(null);
  const [calculando, setCalculando] = useState(false);
  const pendente = pendencias.length > 0;
  const [tuss, setTuss] = useState<EstadoTussPasso>({ instalada: false, baixando: false });
  const [iniciouProducao, setIniciouProducao] = useState(false);
  const jaTemProducao = (useProducao().data?.ufs.length ?? 0) > 0;
  // Azul quando tudo o que foi oferecido já começou (ou já está pronto); o que falta pode terminar depois, em segundo plano.
  const todosIniciados = pendencias.every((p) => p.tarefa.ativa || p.tarefa.naFila > 0)
    && (!uf || producao.ativa || iniciouProducao || jaTemProducao)
    && (tuss.instalada || tuss.baixando);

  async function verPlano() {
    if (!uf) return;
    setCalculando(true);
    try {
      const p = await producaoPlano(uf, meses);
      if (p.total_bytes > LIMITE_SEM_AVISO) setPlano(p);
      else { setIniciouProducao(true); void executar(() => producaoBaixar({ uf: p.uf, meses, confirmado: true }, "agora")); }
    }
    catch (e) { avisar(e instanceof Error ? e.message : String(e), "erro"); }
    finally { setCalculando(false); }
  }

  return (
    <div className="passo">
      <p className="passo__resumo">{unidade ? <>Unidade: <strong>{unidade}</strong></> : "Sem unidade escolhida. Você pode escolher depois."}</p>
      <p role="status" className={pendente ? "passo__falta" : "sr-only"}>
        {pendente ? `Falta terminar: ${pendencias.map((p) => p.rotulo).join(", ")}` : "Tudo pronto"}
      </p>
      {pendente && <ul className="pendencias">{pendencias.map((p) => <LinhaDePendencia key={p.id} p={p} aoTentar={aoTentar} aoCancelar={aoCancelar} />)}</ul>}

      {uf && (
        <section className="producao-opcional" aria-labelledby="producao-opcional-titulo">
          <h2 id="producao-opcional-titulo" className="producao-opcional__titulo">Produção (opcional)</h2>
          {producao.ativa ? (
            <PainelDeTarefa tarefa={producao} aoCancelar={() => void producao.cancelar()} />
          ) : (
            <div className="passo__acoes passo__acoes--base">
              <Selecao rotulo="Período" itens={PERIODOS} selectedKey={String(meses)} onSelectionChange={(k) => setMeses(Number(k))} />
              <Botao variante="primario" carregando={calculando} onPress={() => void verPlano()}>Download</Botao>
            </div>
          )}
          {erro && <p role="alert" className="passo__erro">{erro}</p>}
        </section>
      )}

      <TussOpcional estado={tuss} aoMudar={setTuss} />

      <div className="passo__acoes"><Botao variante={todosIniciados ? "primario" : "secundario"} onPress={aoAbrir}>Finalizar</Botao></div>

      {plano && (
        <ConfirmarAcao
          aberto titulo={`Baixar a produção de ${plano.uf}?`}
          detalhe={`${plano.itens.length} ${plano.itens.length === 1 ? "arquivo" : "arquivos"} · últimos ${meses} ${meses === 1 ? "mês" : "meses"}`}
          tamanhoBytes={plano.total_bytes} aviso="O download pode demorar." rotuloConfirmar="Baixar"
          aoCancelar={() => setPlano(null)}
          aoConfirmar={() => { const p = plano; setPlano(null); setIniciouProducao(true); void executar(() => producaoBaixar({ uf: p.uf, meses, confirmado: true }, "agora")); }}
        />
      )}
    </div>
  );
}
