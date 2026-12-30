import { useMemo, useState } from "react";
import { abrirSite, atualizarPrograma, baixar, cmedBaixar, cnesBaixar, producaoBaixar, tissXsdBaixar, tussBaixar, tussConsensoBaixar } from "../api/comandos";
import type { EscopoSigtap, Quando } from "../api/tipos";
import { useAvisos } from "../componentes/base/Avisos";
import { Botao } from "../componentes/base/Botao";
import { Dialogo } from "../componentes/base/Dialogo";
import { useAtualizacoes } from "../dados/atualizacoes";
import { useTarefaAtiva } from "../dados/tarefas";
import { dataDoServidor, rotuloCompetencia, tamanho } from "../util/formatos";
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
  const { avisar } = useAvisos();
  const [dispensados, setDispensados] = useState<string[]>([]);

  // Cada novidade tem a sua chave (fonte + o que há de novo): "Agora não" e "Atualizar" valem por item, então um
  // download que termina não faz o aviso voltar com os itens que sobraram, e um mês novo pergunta de novo.
  const itens = useMemo(() => {
    const l: { chave: string; texto: string; fonte: "sigtap" | "cnes" | "producao" | "tuss" | "consenso" | "cmed" | "tiss" }[] = [];
    if (a.novosDados) l.push({ chave: `sigtap:${a.novosDados.novos.map((n) => `${n.competencia}${n.motivo}`).join(",")}`, fonte: "sigtap",
      texto: `SIGTAP: ${a.novosDados.novos.map((n) => `${rotuloCompetencia(n.competencia)} ${n.motivo === "nova" ? "nova" : "republicada"}`).join(", ")} (${MB(a.novosDados.bytes)})` });
    for (const n of a.novasCnes) l.push({ chave: `cnes:${n.uf}:${n.nova}`, fonte: "cnes", texto: `CNES de ${n.uf}: ${rotuloCompetencia(n.nova)} (${MB(n.bytes)})` });
    for (const n of a.novasProducao) l.push({ chave: `producao:${n.uf}:${n.nova}`, fonte: "producao", texto: `SIA e SIH de ${n.uf}: até ${rotuloCompetencia(n.nova)}, ${n.meses} ${n.meses === 1 ? "mês" : "meses"} (${MB(n.bytes)})` });
    if (a.novaTuss) l.push({ chave: `tuss:${a.novaTuss.nova}`, fonte: "tuss", texto: `TUSS 22: versão ${rotuloCompetencia(a.novaTuss.nova)}` });
    if (a.novoConsenso) l.push({ chave: `consenso:${a.novoConsenso.nova}`, fonte: "consenso", texto: `Consenso da comunidade TUSS × SIGTAP: série ${a.novoConsenso.nova}` });
    if (a.novaCmed) l.push({ chave: `cmed:${a.novaCmed.nova}`, fonte: "cmed", texto: `Preços de medicamentos (CMED): lista de ${dataDoServidor(a.novaCmed.nova)}` });
    if (a.novoTiss) l.push({ chave: `tiss:${a.novoTiss.nova}`, fonte: "tiss", texto: `XSD do TISS: versão ${rotuloCompetencia(a.novoTiss.nova)}` });
    return l;
  }, [a.novosDados, a.novasCnes, a.novasProducao, a.novaTuss, a.novoConsenso, a.novaCmed, a.novoTiss]);
  const emAndamento = { sigtap: sigtap.ativa, cnes: cnes.ativa, producao: producao.ativa, tuss: false, consenso: false, cmed: false, tiss: false };
  const visiveis = itens.filter((i) => !dispensados.includes(i.chave) && !emAndamento[i.fonte]);
  const assinaturaPrograma = a.novoPrograma?.nova ? `programa:${a.novoPrograma.nova.versao}` : "";
  const programa = !!assinaturaPrograma && !dispensados.includes(assinaturaPrograma);
  if (!visiveis.length && !programa) return null;

  const dispensar = (...chaves: string[]) => setDispensados((d) => [...d, ...chaves]);

  async function atualizarDados() {
    const chaves = visiveis.map((i) => i.chave);
    dispensar(...chaves);
    const tem = (c: string) => chaves.some((k) => k.startsWith(c));
    const tarefas: Promise<unknown>[] = [];
    const escopo = a.novosDados?.escopo;
    if (tem("sigtap:") && escopo) tarefas.push(enfileirar(sigtap, [(q) => baixar({ sigtap: escopo as EscopoSigtap, territorio: false }, q === "agora" ? undefined : q)]));
    tarefas.push(enfileirar(cnes, a.novasCnes.filter((n) => tem(`cnes:${n.uf}:`)).map((n) => (q: Quando) => cnesBaixar(n.uf, { competencia: n.nova, quando: q === "agora" ? undefined : q }))));
    // O clique em "Atualizar" depois de ver o tamanho no aviso é a confirmação do download grande.
    tarefas.push(enfileirar(producao, a.novasProducao.filter((n) => tem(`producao:${n.uf}:`)).map((n) => (q: Quando) => producaoBaixar({ uf: n.uf, meses: n.meses, confirmado: true }, q === "agora" ? undefined : q))));
    // A TUSS é um arquivo pequeno e não tem fila: baixa direto.
    if (tem("tuss:")) tarefas.push(tussBaixar().then(() => a.tuss.refetch()));
    if (tem("consenso:")) tarefas.push(tussConsensoBaixar().then(() => a.consenso.refetch()));
    if (tem("cmed:")) tarefas.push(cmedBaixar().then(() => a.cmed.refetch()));
    if (tem("tiss:")) tarefas.push(tissXsdBaixar().then(() => a.tiss.refetch()));
    for (const t of await Promise.allSettled(tarefas)) {
      if (t.status === "rejected") avisar(textoDoErro(t.reason, "Não foi possível começar esta atualização agora."), "erro");
    }
  }

  return (
    <div className="atualizacoes__popups">
      {visiveis.length > 0 && (
        <section className="atualizacoes__popup" role="status" aria-label="Atualizações de dados disponíveis">
          <strong>Há dados novos nos servidores oficiais</strong>
          <ul>{visiveis.map((i) => <li key={i.chave}>{i.texto}</li>)}</ul>
          <p className="atualizacoes__detalhe">Nada é baixado sem o seu clique.</p>
          <div className="atualizacoes__acoes">
            <Botao onPress={() => dispensar(...visiveis.map((i) => i.chave))}>Agora não</Botao>
            <Botao variante="primario" onPress={() => void atualizarDados()}>Atualizar</Botao>
          </div>
        </section>
      )}
      {programa && a.novoPrograma?.nova && (
        <section className="atualizacoes__popup" role="status" aria-label="Versão nova do programa">
          <strong>Versão {a.novoPrograma.nova.versao} do programa</strong>
          <p className="atualizacoes__detalhe">Você usa a {a.novoPrograma.atual}.</p>
          <div className="atualizacoes__acoes">
            <Botao onPress={() => dispensar(assinaturaPrograma)}>Agora não</Botao>
            <Botao variante="primario" onPress={() => { dispensar(assinaturaPrograma); aoAbrirPainel(); }}>Atualizar</Botao>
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

  async function baixarTuss() {
    setErro(null);
    try { await tussBaixar(); await a.tuss.refetch(); } catch (e) { setErro(textoDoErro(e, "Não foi possível baixar a TUSS agora.")); }
  }

  async function baixarConsenso() {
    setErro(null);
    try { await tussConsensoBaixar(); await a.consenso.refetch(); } catch (e) { setErro(textoDoErro(e, "Não foi possível baixar o consenso agora.")); }
  }

  async function baixarCmed() {
    setErro(null);
    try { await cmedBaixar(); await a.cmed.refetch(); } catch (e) { setErro(textoDoErro(e, "Não foi possível baixar a lista da CMED agora.")); }
  }

  async function baixarTiss() {
    setErro(null);
    try { await tissXsdBaixar(); await a.tiss.refetch(); } catch (e) { setErro(textoDoErro(e, "Não foi possível baixar os XSD do TISS agora.")); }
  }

  const nova = a.novoPrograma?.nova;
  const consultando = a.dados.isFetching || a.tuss.isFetching || a.consenso.isFetching || a.cmed.isFetching || a.tiss.isFetching || a.cnes.isFetching || a.producao.isFetching || a.programa.isFetching;
  const falhas = [a.dados.error && "tabela de procedimentos (SIGTAP)", a.cnes.data?.erro || a.cnes.error ? "CNES" : null, a.producao.data?.erro || a.producao.error ? "produção (SIA e SIH)" : null, a.programa.error && "versão do programa", a.tuss.data?.erro || a.tuss.error ? "TUSS" : null, a.consenso.data?.erro || a.consenso.error ? "consenso da comunidade" : null, a.cmed.data?.erro || a.cmed.error ? "preços da CMED" : null, a.tiss.data?.erro || a.tiss.error ? "XSD do TISS" : null].filter(Boolean);

  return (
    <Dialogo titulo="Atualizações" aberto={aberto} aoFechar={() => { setConfirmando(false); aoFechar(); }}>
      <div className="atualizacoes">
        {a.novosDados && (
          <Linha titulo="Tabela de procedimentos (SIGTAP)"
            detalhe={`${a.novosDados.novos.map((n) => `${rotuloCompetencia(n.competencia)} ${n.motivo === "nova" ? "nova" : "republicada"}`).join(", ")}; cerca de ${tamanho(a.novosDados.bytes)}`}>
            <Botao isDisabled={sigtap.ativa} onPress={() => void iniciar(() => baixar({ sigtap: a.novosDados!.escopo as EscopoSigtap, territorio: false }), sigtap)}>Download</Botao>
          </Linha>
        )}
        {a.novasCnes.map((n) => (
          <Linha key={n.uf} titulo={`CNES de ${n.uf}`} detalhe={`${rotuloCompetencia(n.atual)} para ${rotuloCompetencia(n.nova)}; ${tamanho(n.bytes)}`}>
            <Botao isDisabled={cnes.ativa} aria-label={`Baixar o CNES de ${n.uf}`} onPress={() => void iniciar(() => cnesBaixar(n.uf, { competencia: n.nova }), cnes)}>Download</Botao>
          </Linha>
        ))}
        {a.novasProducao.map((n) => (
          <Linha key={n.uf} titulo={`SIA e SIH de ${n.uf}`} detalhe={`até ${rotuloCompetencia(n.nova)}, ${n.meses} ${n.meses === 1 ? "mês" : "meses"}; ${tamanho(n.bytes)}`}>
            <Botao isDisabled={producao.ativa} aria-label={`Baixar o SIA e o SIH de ${n.uf}`} onPress={() => void iniciar(() => producaoBaixar({ uf: n.uf, meses: n.meses, confirmado: true }), producao)}>Download</Botao>
          </Linha>
        ))}
        {a.novaTuss && (
          <Linha titulo="TUSS 22 (ANS)" detalhe={`${a.novaTuss.atual ? `${rotuloCompetencia(a.novaTuss.atual)} para ` : ""}${rotuloCompetencia(a.novaTuss.nova)}`}>
            <Botao aria-label="Baixar a TUSS 22" onPress={() => void baixarTuss()}>Download</Botao>
          </Linha>
        )}
        {a.novaCmed && (
          <Linha titulo="Preços de medicamentos (CMED)" detalhe={`${a.novaCmed.atual ? `${dataDoServidor(a.novaCmed.atual)} para ` : ""}${dataDoServidor(a.novaCmed.nova)}`}>
            <Botao aria-label="Baixar a lista da CMED" onPress={() => void baixarCmed()}>Download</Botao>
          </Linha>
        )}
        {a.novoConsenso && (
          <Linha titulo="Consenso da comunidade TUSS × SIGTAP" detalhe={`${a.novoConsenso.atual ? `série ${a.novoConsenso.atual} para ` : ""}série ${a.novoConsenso.nova}`}>
            <Botao aria-label="Baixar o consenso da comunidade" onPress={() => void baixarConsenso()}>Download</Botao>
          </Linha>
        )}
        {a.novoTiss && (
          <Linha titulo="XSD do TISS (ANS)" detalhe={`${a.novoTiss.atual ? `${rotuloCompetencia(a.novoTiss.atual)} para ` : ""}${rotuloCompetencia(a.novoTiss.nova)}`}>
            <Botao aria-label="Baixar os XSD do TISS" onPress={() => void baixarTiss()}>Download</Botao>
          </Linha>
        )}
        {nova && a.novoPrograma && (
          <Linha titulo={`Programa, versão ${nova.versao}`} detalhe={`você usa a ${a.novoPrograma.atual}`}>
            {a.novoPrograma.automatica
              ? <Botao isDisabled={a.ocupado} onPress={() => setConfirmando(true)}>Atualizar</Botao>
              : <Botao onPress={() => void abrirSite(nova.pagina)}>Ver a versão</Botao>}
          </Linha>
        )}
        {confirmando && nova && (
          <div className="atualizacoes__confirma" role="group" aria-label={`Atualizar para a versão ${nova.versao}`}>
            <p>O programa vai baixar a versão {nova.versao}{nova.zip_tamanho ? ` (${tamanho(nova.zip_tamanho)})` : ""}, conferir o arquivo (SHA-256), trocar o executável e abrir de novo.</p>
            <p className="atualizacoes__detalhe">A pasta dados não é tocada. A versão atual não fica guardada. Sem assinatura digital: o SHA-256 confirma que o arquivo chegou inteiro, não quem o publicou.</p>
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
        {a.ocupado && <p className="atualizacoes__detalhe">Há um download em andamento.</p>}
        {erro && <p role="alert">{erro}</p>}
        <Botao onPress={() => void a.verificarAgora()} isDisabled={a.ocupado || consultando}>Verificar agora</Botao>
      </div>
    </Dialogo>
  );
}
