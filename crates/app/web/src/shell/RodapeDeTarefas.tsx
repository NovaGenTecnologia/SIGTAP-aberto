import { useEffect, useRef, useState } from "react";
import { Button, Dialog, DialogTrigger, Popover } from "react-aria-components";
import type { FimDeTarefa, Fonte } from "../api/tipos";
import { useAvisos } from "../componentes/base/Avisos";
import { Botao } from "../componentes/base/Botao";
import { Progresso } from "../componentes/base/Progresso";
import { porcentagemDe } from "../componentes/dominio/PainelDeTarefa";
import { FONTES, nomeDaFonte, useTarefas } from "../dados/tarefas";
import "./rodape-tarefas.css";


/** O programa avisa "… nova tentativa (N) em S s …" quando o servidor oficial derruba ou não responde; aqui vira uma contagem visível. */
export const tentativaDe = (mensagem: string | undefined) => {
  const m = mensagem ? /nova tentativa \((\d+)\) em (\d+) s/.exec(mensagem) : null;
  return m ? { tentativa: Number(m[1]), espera: Number(m[2]) } : null;
};

function ContagemDeTentativa({ mensagem, curta = false }: { mensagem: string | undefined; curta?: boolean }) {
  const t = tentativaDe(mensagem);
  const [restante, setRestante] = useState(t?.espera ?? 0);
  useEffect(() => {
    if (!t) return;
    setRestante(t.espera);
    const id = setInterval(() => setRestante((r) => Math.max(0, r - 1)), 1000);
    return () => clearInterval(id);
    // Recomeça a contagem a cada mensagem nova.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mensagem]);
  if (!t) return null;
  const texto = restante > 0 ? `nova tentativa ${t.tentativa} em ${restante} s` : `tentando de novo (tentativa ${t.tentativa})`;
  return curta
    ? <span role="status" className="rodape-tarefas__repetindo">{texto}</span>
    : <p role="status" className="rodape-tarefas__repetindo">O servidor do DATASUS não respondeu: {texto}. Isso costuma passar sozinho; a barra pode ficar parada.</p>;
}

/** Fim de tarefa que ainda pede uma decisão do usuário (falhou; cancelar não é falha). */
const falhou = (fim: FimDeTarefa | null) => fim !== null && !fim.ok && !fim.cancelada;

export function RodapeDeTarefas() {
  const { tarefas, algumaCarregando, cancelar, repetir, limparFim } = useTarefas();
  const { avisar } = useAvisos();

  // Conclusão e cancelamento viram aviso uma vez só (o `fim` fica para quem espera por ele, como o assistente); a falha fica no rodapé até ser dispensada.
  const avisados = useRef(new Map<Fonte, FimDeTarefa>());
  useEffect(() => {
    for (const f of FONTES) {
      const fim = tarefas[f].fim;
      if (!fim || avisados.current.get(f) === fim) continue;
      avisados.current.set(f, fim);
      if (!falhou(fim)) { avisar(fim.mensagem, fim.ok ? "ok" : "info"); }
    }
  }, [tarefas, avisar]);

  const ativas = FONTES.filter((f) => tarefas[f].ativa);
  const falhas = FONTES.filter((f) => !tarefas[f].ativa && falhou(tarefas[f].fim));
  const naFila = FONTES.reduce((n, f) => n + tarefas[f].naFila, 0);
  if (ativas.length === 0 && falhas.length === 0) return null;
  const nome = [
    ativas.length > 0 ? `Downloads em andamento: ${ativas.map((f) => nomeDaFonte(f)).join(", ")}` : "",
    ...falhas.map((f) => `${nomeDaFonte(f)}: falhou`),
  ].filter(Boolean).join(". ");

  return (
    <span className="rodape-tarefas">
      {algumaCarregando && <span role="status" className="rodape-tarefas__lento">Carregando dados: a navegação pode ficar mais lenta.</span>}
      <DialogTrigger>
        <Button className="rodape-tarefas__abrir" aria-label={nome}>
          {ativas.map((f) => {
            const p = tarefas[f].progresso;
            const pct = porcentagemDe(p);
            return (
              <span key={f} className="rodape-tarefas__item">
                <span className="rodape-tarefas__nome">{nomeDaFonte(f)}</span>
                <span className="rodape-tarefas__barra">
                  <Progresso rotulo={nomeDaFonte(f)} valor={pct} />
                </span>
                {pct !== undefined && <span className="rodape-tarefas__pct">{pct}%</span>}
                <ContagemDeTentativa mensagem={p?.mensagem} curta />
              </span>
            );
          })}
          {falhas.map((f) => <span key={f} className="rodape-tarefas__item rodape-tarefas__item--falha">{nomeDaFonte(f)}: falhou</span>)}
          {naFila > 0 && <span className="rodape-tarefas__fila">+{naFila} na fila</span>}
        </Button>
        <Popover className="balao rodape-tarefas__balao" placement="top end" offset={8}>
          <Dialog aria-label="Downloads" className="rodape-tarefas__detalhe">
            {ativas.map((f) => {
              const t = tarefas[f];
              const p = t.progresso;
              return (
                <section key={f} className="rodape-tarefas__bloco">
                  <header>
                    <strong>{p?.rotulo || nomeDaFonte(f)}</strong>
                    <Botao variante="discreto" onPress={() => void cancelar(f)} aria-label={`Cancelar ${nomeDaFonte(f)}`}>Cancelar</Botao>
                  </header>
                  {p?.resumo && <p>{p.resumo}</p>}
                  <Progresso rotulo={`Detalhe de ${nomeDaFonte(f)}`} valor={porcentagemDe(p)} />
                  <ContagemDeTentativa mensagem={p?.mensagem} />
                  {p?.mensagem && <p className="rodape-tarefas__mensagem">{p.mensagem}</p>}
                  {t.naFila > 0 && <p className="rodape-tarefas__mensagem">+{t.naFila} na fila</p>}
                </section>
              );
            })}
            {falhas.map((f) => (
              <section key={f} className="rodape-tarefas__bloco rodape-tarefas__bloco--falha">
                <header><strong>{nomeDaFonte(f)}</strong></header>
                <p>{tarefas[f].fim?.mensagem}</p>
                <div className="rodape-tarefas__acoes">
                  <Botao variante="primario" onPress={() => void repetir(f).catch(() => {})}>Tentar de novo</Botao>
                  <Botao variante="discreto" onPress={() => limparFim(f)}>Dispensar</Botao>
                </div>
              </section>
            ))}
          </Dialog>
        </Popover>
      </DialogTrigger>
    </span>
  );
}
