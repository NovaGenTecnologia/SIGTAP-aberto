import { useMemo, useState } from "react";
import { abrirSite, atualizarPrograma, baixar, cnesBaixar, producaoBaixar } from "../api/comandos";
import type { EscopoSigtap, Quando } from "../api/tipos";
import { Botao } from "../componentes/base/Botao";
import { Dialogo } from "../componentes/base/Dialogo";
import { useAtualizacoes } from "../dados/atualizacoes";
import { useTarefaAtiva } from "../dados/tarefas";
import { rotuloCompetencia, tamanho } from "../util/formatos";
import { textoDoErro } from "../util/erros";

/** Ícone do topo: aparece quando o vigia achou algo novo. Avisa; só baixa ou instala com clique. */
export function BotaoAtualizacoes({ aoAbrir }: { aoAbrir: () => void }) {
  const { quantidade } = useAtualizacoes();
  if (!quantidade) return null;
  return (
    <Botao onPress={aoAbrir} aria-label={`Atualizações: ${quantidade} disponível(is)`}>
      Atualizações <span className="topo__contagem" aria-hidden="true">{quantidade}</span>
    </Botao>
  );
}

function Linha({ titulo, detalhe, children }: { titulo: string; detalhe: string; children?: React.ReactNode }) {
  return (
    <div className="atualizacoes__linha">
      <div><strong>{titulo}</strong><br /><span className="atualizacoes__detalhe">{detalhe}</span></div>
      {children}
    </div>
  );
}


type Chamada = (quando: Quando) => Promise<unknown>;

/** A primeira de cada fonte começa agora; as seguintes entram na fila do programa (uma por vez por fonte). */
async function enfileirar(tarefa: { iniciar: (f: () => Promise<unknown>) => Promise<void> }, chamadas: Chamada[]) {
  const [primeira, ...resto] = chamadas;
  if (!primeira) return;
  await tarefa.iniciar(() => primeira("agora"));
  for (const c of resto) await c("depois");
}

const MB = (b: number) => tamanho(b);

/**
 * Popup no canto inferior direito: avisa o que há de novo e só baixa com o clique em "Atualizar".
 * "Agora não" esconde o aviso até haver novidade diferente (ou na próxima abertura do programa).
 */
export function PopupDeAtualizacoes({ aoAbrirPainel }: { aoAbrirPainel: () => void }) {
  const a = useAtualizacoes();
  const sigtap = useTarefaAtiva("sigtap");
  const cnes = useTarefaAtiva("cnes");
  const producao = useTarefaAtiva("producao");
  const [dispensados, setDispensados] = useState<string[]>([]);
  const [erro, setErro] = useState<string | null>(null);

  const linhasDeDados = useMemo(() => {
    const l: string[] = [];
    if (a.novosDados) l.push(`SIGTAP: ${a.novosDados.novos.map((n) => `${rotuloCompetencia(n.competencia)} ${n.motivo === "nova" ? "nova" : "republicada"}`).join(", ")} (${MB(a.novosDados.bytes)})`);
    for (const n of a.novasCnes) l.push(`CNES de ${n.uf}: ${rotuloCompetencia(n.nova)} (${MB(n.bytes)})`);
    for (const n of a.novasProducao) l.push(`SIA e SIH de ${n.uf}: até ${rotuloCompetencia(n.nova)}, ${n.meses} ${n.meses === 1 ? "mês" : "meses"} (${MB(n.bytes)})`);
    return l;
  }, [a.novosDados, a.novasCnes, a.novasProducao]);
  const assinaturaDados = linhasDeDados.join("|");
  const assinaturaPrograma = a.novoPrograma?.nova ? `programa:${a.novoPrograma.nova.versao}` : "";
  const dados = linhasDeDados.length > 0 && !dispensados.includes(assinaturaDados);
  const programa = !!assinaturaPrograma && !dispensados.includes(assinaturaPrograma);
  if (!dados && !programa) return null;

  async function atualizarDados() {
    setErro(null);
    const sobra = (e: unknown) => setErro(textoDoErro(e, "Não foi possível começar esta atualização agora."));
    setDispensados((d) => [...d, assinaturaDados]);
    const escopo = a.novosDados?.escopo;
    const tarefas: Promise<unknown>[] = [];
    if (a.novosDados && escopo) tarefas.push(enfileirar(sigtap, [(q) => baixar({ sigtap: escopo as EscopoSigtap, territorio: false }, q === "agora" ? undefined : q)]));
    tarefas.push(enfileirar(cnes, a.novasCnes.map((n) => (q: Quando) => cnesBaixar(n.uf, { competencia: n.nova, quando: q === "agora" ? undefined : q }))));
    // O clique em "Atualizar" depois de ver o tamanho no aviso é a confirmação do download grande.
    tarefas.push(enfileirar(producao, a.novasProducao.map((n) => (q: Quando) => producaoBaixar({ uf: n.uf, meses: n.meses, confirmado: true }, q === "agora" ? undefined : q))));
    for (const t of await Promise.allSettled(tarefas)) if (t.status === "rejected") sobra(t.reason);
  }

  return (
    <div className="atualizacoes__popups">
      {dados && (
        <section className="atualizacoes__popup" role="status" aria-label="Atualizações de dados disponíveis">
          <strong>Há dados novos nos servidores oficiais</strong>
          <ul>{linhasDeDados.map((l) => <li key={l}>{l}</li>)}</ul>
          <p className="atualizacoes__detalhe">Nada é baixado sem o seu clique.</p>
          {erro && <p role="alert">{erro}</p>}
          <div className="atualizacoes__acoes">
            <Botao onPress={() => setDispensados((d) => [...d, assinaturaDados])}>Agora não</Botao>
            <Botao variante="primario" onPress={() => void atualizarDados()}>Atualizar</Botao>
          </div>
        </section>
      )}
      {programa && a.novoPrograma?.nova && (
        <section className="atualizacoes__popup" role="status" aria-label="Versão nova do programa">
          <strong>Versão {a.novoPrograma.nova.versao} do programa</strong>
          <p className="atualizacoes__detalhe">Você usa a {a.novoPrograma.atual}.</p>
          <div className="atualizacoes__acoes">
            <Botao onPress={() => setDispensados((d) => [...d, assinaturaPrograma])}>Agora não</Botao>
            <Botao variante="primario" onPress={() => { setDispensados((d) => [...d, assinaturaPrograma]); aoAbrirPainel(); }}>Atualizar</Botao>
          </div>
        </section>
      )}
    </div>
  );
}

export function PainelDeAtualizacoes({ aberto, aoFechar }: { aberto: boolean; aoFechar: () => void }) {
  const a = useAtualizacoes();
  const sigtap = useTarefaAtiva("sigtap");
  const cnes = useTarefaAtiva("cnes");
  const producao = useTarefaAtiva("producao");
  const [confirmando, setConfirmando] = useState(false);
  const [erro, setErro] = useState<string | null>(null);

  async function iniciar(fazer: () => Promise<unknown>, tarefa: { iniciar: (f: () => Promise<unknown>) => Promise<void> }) {
    setErro(null);
    try { await tarefa.iniciar(fazer); aoFechar(); } catch (e) { setErro(textoDoErro(e, "Não foi possível começar esta atualização agora.")); }
  }

  const nova = a.novoPrograma?.nova;
  const consultando = a.dados.isFetching || a.cnes.isFetching || a.producao.isFetching || a.programa.isFetching;
  const falhas = [a.dados.error && "tabela de procedimentos (SIGTAP)", a.cnes.data?.erro || a.cnes.error ? "CNES" : null, a.producao.data?.erro || a.producao.error ? "produção (SIA e SIH)" : null, a.programa.error && "versão do programa"].filter(Boolean);

  return (
    <Dialogo titulo="Atualizações" aberto={aberto} aoFechar={() => { setConfirmando(false); aoFechar(); }}>
      <div className="atualizacoes">
        {a.novosDados && (
          <Linha titulo="Tabela de procedimentos (SIGTAP)"
            detalhe={`${a.novosDados.novos.map((n) => `${rotuloCompetencia(n.competencia)} ${n.motivo === "nova" ? "nova" : "republicada"}`).join(", ")}; cerca de ${tamanho(a.novosDados.bytes)}`}>
            <Botao isDisabled={sigtap.ativa} onPress={() => void iniciar(() => baixar({ sigtap: a.novosDados!.escopo as EscopoSigtap, territorio: false }), sigtap)}>Baixar</Botao>
          </Linha>
        )}
        {a.novasCnes.map((n) => (
          <Linha key={n.uf} titulo={`CNES de ${n.uf}`} detalhe={`${rotuloCompetencia(n.atual)} para ${rotuloCompetencia(n.nova)}; ${tamanho(n.bytes)}`}>
            <Botao isDisabled={cnes.ativa} aria-label={`Baixar o CNES de ${n.uf}`} onPress={() => void iniciar(() => cnesBaixar(n.uf, { competencia: n.nova }), cnes)}>Baixar</Botao>
          </Linha>
        ))}
        {a.novasProducao.map((n) => (
          <Linha key={n.uf} titulo={`SIA e SIH de ${n.uf}`} detalhe={`até ${rotuloCompetencia(n.nova)}, ${n.meses} ${n.meses === 1 ? "mês" : "meses"}; ${tamanho(n.bytes)}`}>
            <Botao isDisabled={producao.ativa} aria-label={`Baixar o SIA e o SIH de ${n.uf}`} onPress={() => void iniciar(() => producaoBaixar({ uf: n.uf, meses: n.meses, confirmado: true }), producao)}>Baixar</Botao>
          </Linha>
        ))}
        {nova && a.novoPrograma && (
          <Linha titulo={`Programa, versão ${nova.versao}`} detalhe={`você usa a ${a.novoPrograma.atual}`}>
            {a.novoPrograma.automatica
              ? <Botao isDisabled={a.ocupado} onPress={() => setConfirmando(true)}>Atualizar</Botao>
              : <Botao onPress={() => void abrirSite(nova.pagina)}>Ver a versão</Botao>}
          </Linha>
        )}
        {confirmando && nova && (
          <div className="atualizacoes__confirma" role="group" aria-label={`Atualizar para a versão ${nova.versao}`}>
            <p>O programa vai baixar a versão {nova.versao}{nova.zip_tamanho ? ` (${tamanho(nova.zip_tamanho)})` : ""} do GitHub, conferir se o arquivo chegou inteiro (SHA-256), trocar o executável e abrir de novo sozinho.</p>
            <p className="atualizacoes__detalhe">A pasta dados, com seus bancos e ZIPs, não é tocada. A versão atual fica guardada como sigtap-aberto.antigo.exe até a próxima abertura. O executável não tem assinatura digital: o SHA-256 prova que o arquivo chegou inteiro, não quem o publicou.</p>
            {nova.notas && <details><summary>Novidades desta versão</summary><pre className="atualizacoes__notas">{nova.notas}</pre></details>}
            <div className="atualizacoes__acoes">
              <Botao onPress={() => setConfirmando(false)}>Agora não</Botao>
              <Botao variante="primario" onPress={() => { setConfirmando(false); void iniciar(() => atualizarPrograma(), sigtap); }}>Atualizar e reabrir</Botao>
            </div>
          </div>
        )}
        {!a.quantidade && !consultando && <p>Tudo em dia.</p>}
        {consultando && <p role="status">Consultando os servidores…</p>}
        {falhas.length > 0 && !consultando && <p className="atualizacoes__detalhe">Não foi possível consultar: {falhas.join(", ")}. Verifique a internet e tente de novo; nada foi alterado.</p>}
        {a.ocupado && <p className="atualizacoes__detalhe">Há um download em andamento: a conferência automática espera ele terminar.</p>}
        {erro && <p role="alert">{erro}</p>}
        <Botao onPress={() => void a.verificarAgora()} isDisabled={a.ocupado || consultando}>Verificar agora</Botao>
      </div>
    </Dialogo>
  );
}
