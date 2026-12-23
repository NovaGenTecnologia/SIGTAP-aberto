import { useCallback, useEffect, useState } from "react";
import {
  escolherPlanilhaTuss, salvarRelatorio, tussAceitar, tussBaixar, tussBuscarSigtap, tussCandidatos, tussEstado, tussFila, tussImportar,
  tussRemoverPar, tussSemEquivalente, tussTexto,
} from "../../api/comandos";
import type { CandidatoTuss, EstadoTuss, FilaTuss, LinhaTuss, SituacaoTuss } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { CampoBusca } from "../../componentes/base/CampoBusca";
import { CampoTexto } from "../../componentes/base/CampoTexto";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import "../telas.css";
import "./conferir.css";
import { textoDoErro } from "../../util/erros";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível concluir esta operação.");

const SITUACOES: { id: SituacaoTuss; rotulo: string }[] = [
  { id: "pendente", rotulo: "Pendentes" },
  { id: "mapeado", rotulo: "Com par" },
  { id: "sem-equivalente", rotulo: "Sem equivalente" },
];

const ROTULO_GRAU: Record<string, string> = {
  "": "Sem grau",
  "1": "1 · pouco equivalente",
  "2": "2",
  "3": "3",
  "4": "4",
  "5": "5 · equivalente",
};

const nomeOrigem = (o: string) => (o === "ans-2017" ? "ANS 2017" : o === "revisao-manual" ? "revisão neste programa" : o);

/** Os candidatos, a busca manual e as ações de um código TUSS. */
function Revisao({ linha, temSigtap, aoMudar }: { linha: LinhaTuss; temSigtap: boolean; aoMudar: () => void }) {
  const { avisar } = useAvisos();
  const [candidatos, setCandidatos] = useState<CandidatoTuss[] | null>(null);
  const [busca, setBusca] = useState("");
  const [achados, setAchados] = useState<CandidatoTuss[] | null>(null);
  const [grau, setGrau] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const [erro, setErro] = useState<string | null>(null);

  useEffect(() => {
    if (!temSigtap) return;
    let vivo = true;
    tussCandidatos(linha.codigo).then((c) => vivo && setCandidatos(c)).catch((e) => vivo && setErro(texto(e)));
    return () => { vivo = false; };
  }, [linha.codigo, temSigtap]);

  useEffect(() => {
    if (!temSigtap || !busca.trim()) { setAchados(null); return; }
    let vivo = true;
    const t = setTimeout(() => { tussBuscarSigtap(busca).then((c) => vivo && setAchados(c)).catch((e) => vivo && setErro(texto(e))); }, 250);
    return () => { vivo = false; clearTimeout(t); };
  }, [busca, temSigtap]);

  async function agir(acao: () => Promise<unknown>, ok: string) {
    setErro(null);
    setOcupado(true);
    try {
      await acao();
      avisar(ok, "ok");
      aoMudar();
    } catch (e) {
      setErro(texto(e));
    } finally {
      setOcupado(false);
    }
  }
  const aceitar = (c: CandidatoTuss) => agir(() => tussAceitar(linha.codigo, c.sigtap, grau ? Number(grau) : null), `Par ${linha.codigo} ↔ ${c.sigtap} gravado.`);
  const lista = achados ?? candidatos;

  return (
    <div className="tuss__revisao">
      {linha.pares.length > 0 && (
        <section aria-label="Pares do mapa">
          <h3 className="conf__subtitulo">Pares no mapa</h3>
          <ul className="tuss__lista">
            {linha.pares.map((p) => (
              <li key={p.sigtap} className="tuss__par">
                <span><span className="conf__id num">{p.sigtap}</span> {p.nome ?? "(não vigente no SIGTAP carregado)"}</span>
                <span className="conf__detalhe">{p.grau ? `grau ${p.grau}` : "sem grau"} · {nomeOrigem(p.origem)} · {p.data}</span>
                <Botao variante="discreto" isDisabled={ocupado} onPress={() => void agir(() => tussRemoverPar(linha.codigo, p.sigtap), "Par removido.")}>
                  Remover par {p.sigtap}
                </Botao>
              </li>
            ))}
          </ul>
        </section>
      )}
      {linha.marca && <p role="status">Marcado como sem equivalente ({nomeOrigem(linha.marca[0])}, {linha.marca[1]}).</p>}

      {!temSigtap ? (
        <AvisoDeLimite>Carregue o SIGTAP na tela Dados para ver sugestões de procedimentos e conferir os códigos aceitos.</AvisoDeLimite>
      ) : (
        <section aria-label="Sugestões do SIGTAP">
          <h3 className="conf__subtitulo">Sugestões (ponto de partida, confirme cada uma)</h3>
          <div className="conf__acoes">
            <label className="campo">
              <span className="campo__rotulo">Grau de equivalência</span>
              <select className="campo__entrada" value={grau} onChange={(e) => setGrau(e.target.value)} aria-label="Grau de equivalência">
                {Object.entries(ROTULO_GRAU).map(([v, r]) => <option key={v} value={v}>{r}</option>)}
              </select>
            </label>
            <CampoBusca rotulo="Outro procedimento (código ou nome)" value={busca} onChange={setBusca} />
          </div>
          {lista === null && !erro && <Carregando rotulo="Buscando sugestões" />}
          {lista?.length === 0 && <p className="conf__vazio">Nenhum procedimento vigente encontrado. Tente outras palavras ou o código.</p>}
          <ul className="tuss__lista">
            {lista?.map((c) => (
              <li key={c.sigtap} className="tuss__par">
                <span><span className="conf__id num">{c.sigtap}</span> {c.nome}</span>
                {!achados && <span className="conf__detalhe">semelhança {Math.round(c.pontuacao * 100)}%</span>}
                <Botao variante="primario" isDisabled={ocupado} onPress={() => void aceitar(c)}>Aceitar {c.sigtap}</Botao>
              </li>
            ))}
          </ul>
        </section>
      )}

      <div className="conf__acoes">
        {linha.situacao === "sem-equivalente" ? (
          <Botao isDisabled={ocupado} onPress={() => void agir(() => tussSemEquivalente(linha.codigo, false), "Marca removida; o código voltou a pendente.")}>Voltar a pendente</Botao>
        ) : (
          <Botao isDisabled={ocupado || linha.pares.length > 0} onPress={() => void agir(() => tussSemEquivalente(linha.codigo, true), "Marcado como sem equivalente.")}>
            Marcar sem equivalente
          </Botao>
        )}
        {linha.pares.length > 0 && <span className="conf__nota">Remova os pares antes de marcar "sem equivalente".</span>}
      </div>
      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
    </div>
  );
}

export function RevisarTuss() {
  const { avisar } = useAvisos();
  const [estado, setEstado] = useState<EstadoTuss | null>(null);
  const [erroEstado, setErroEstado] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [endereco, setEndereco] = useState("");
  const [situacao, setSituacao] = useState<SituacaoTuss>("pendente");
  const [busca, setBusca] = useState("");
  const [buscaAplicada, setBuscaAplicada] = useState("");
  const [desloc, setDesloc] = useState(0);
  const [fila, setFila] = useState<FilaTuss | null>(null);
  const [erroFila, setErroFila] = useState<string | null>(null);
  const [aberto, setAberto] = useState<string | null>(null);
  const [versao, setVersao] = useState(0);

  const atualizarEstado = useCallback(async () => {
    try { setEstado(await tussEstado()); setErroEstado(null); } catch (e) { setErroEstado(texto(e)); }
  }, []);
  useEffect(() => { void atualizarEstado(); }, [atualizarEstado]);

  useEffect(() => {
    const t = setTimeout(() => { setBuscaAplicada(busca); setDesloc(0); }, 300);
    return () => clearTimeout(t);
  }, [busca]);

  const instalada = estado?.planilha_instalada === true && !estado.erro;
  useEffect(() => {
    if (!instalada) return;
    let vivo = true;
    tussFila(situacao, buscaAplicada, desloc)
      .then((f) => { if (vivo) { setFila(f); setErroFila(null); } })
      .catch((e) => { if (vivo) setErroFila(texto(e)); });
    return () => { vivo = false; };
  }, [instalada, situacao, buscaAplicada, desloc, versao]);

  async function instalar(acao: () => Promise<{ vigentes: number } | null>) {
    setErroEstado(null);
    setOcupado(true);
    try {
      const r = await acao();
      if (r) { avisar(`Tabela TUSS 22 instalada: ${r.vigentes} códigos vigentes.`, "ok"); await atualizarEstado(); setVersao((v) => v + 1); }
    } catch (e) {
      setErroEstado(texto(e));
    } finally {
      setOcupado(false);
    }
  }
  const baixar = () => instalar(() => tussBaixar(endereco.trim() || undefined));
  const importar = () => instalar(async () => { const c = await escolherPlanilhaTuss(); return c ? tussImportar(c) : null; });

  async function exportar(qual: "mapa" | "sem") {
    try {
      const t = await tussTexto(qual);
      const destino = await salvarRelatorio(qual === "mapa" ? "tuss_sigtap_revisado.csv" : "tuss_sem_equivalente.csv", t);
      if (destino) avisar(`Arquivo salvo em ${destino}`, "ok");
    } catch (e) {
      avisar(texto(e), "erro");
    }
  }

  const aposMudanca = () => { void atualizarEstado(); setVersao((v) => v + 1); };
  const r = estado?.resumo;
  const pagina = fila?.pagina ?? 25;

  return (
    <div className="tela conf">
      <div className="conf__cabeca">
        <SeloDeConfianca estado="nao-confirmada" />
        <span className="conf__nota">A correlação TUSS × SIGTAP é apoio, nunca verdade: cada par guarda origem, grau e data.</span>
      </div>
      <p className="conf__lead">
        Para cada código da TUSS 22 (procedimentos), escolha o procedimento do SIGTAP que corresponde, ou marque que não há equivalente.
        As sugestões vêm da semelhança do texto e do grupo; só a sua decisão grava o par.
      </p>

      <section className="conf__xsd" aria-label="Tabela TUSS">
        <h2 className="conf__subtitulo">Tabela TUSS 22 da ANS</h2>
        {instalada ? (
          <p role="status">
            Instalada ({estado?.fonte ? `${estado.fonte.origem}, ${estado.fonte.data}` : "origem não registrada"}).
            {r && ` ${r.vigentes} códigos vigentes: ${r.mapeados} com par, ${r.sem_equivalente} sem equivalente, ${r.pendentes} pendentes.`}
          </p>
        ) : (
          <p role="status">Não instalada. Baixe da ANS ou importe a planilha "TUSS 22 - Procedimentos e eventos em saúde".</p>
        )}
        <CampoTexto rotulo="Endereço na ANS (opcional)" descricao="Link do ZIP da ANS ou da página da TUSS; vazio procura o ZIP mais novo no portal da ANS." value={endereco} onChange={setEndereco} />
        <div className="conf__acoes">
          <Botao variante={instalada ? undefined : "primario"} onPress={() => void baixar()} carregando={ocupado}>
            {instalada ? "Baixar de novo da ANS" : "Baixar da ANS"}
          </Botao>
          <Botao onPress={() => void importar()} isDisabled={ocupado}>Importar planilha…</Botao>
        </div>
        <AvisoDeLimite>
          O programa lê só a planilha da TUSS 22 dentro do ZIP da ANS (alguns megabytes, não o pacote inteiro). Se o portal recusar o acesso automático,
          baixe no navegador e use "Importar planilha…". A tabela TUSS fica na pasta de dados ao lado do programa e não é redistribuída;
          as revisões ficam em arquivos próprios na mesma pasta.
        </AvisoDeLimite>
        {erroEstado && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erroEstado}</p></div>}
      </section>

      {instalada && (
        <>
          {!estado?.sigtap_carregado && (
            <AvisoDeLimite>O SIGTAP ainda não está carregado: dá para marcar "sem equivalente", mas as sugestões e a conferência dos códigos dependem dele (tela Dados).</AvisoDeLimite>
          )}
          <div className="conf__filtro">
            <div role="group" aria-label="Situação do código" className="conf__acoes">
              {SITUACOES.map((s) => (
                <Botao key={s.id} variante={situacao === s.id ? "primario" : "secundario"} aria-pressed={situacao === s.id}
                  onPress={() => { setSituacao(s.id); setDesloc(0); setAberto(null); }}>
                  {s.rotulo}{r ? ` (${s.id === "pendente" ? r.pendentes : s.id === "mapeado" ? r.mapeados : r.sem_equivalente})` : ""}
                </Botao>
              ))}
            </div>
            <CampoBusca rotulo="Buscar código ou termo TUSS" value={busca} onChange={setBusca} />
          </div>

          {erroFila && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erroFila}</p></div>}
          {!fila && !erroFila && <Carregando rotulo="Lendo a fila" />}
          {fila && fila.linhas.length === 0 && <EstadoVazio titulo="Nada por aqui" descricao="Nenhum código nessa situação com essa busca." />}
          {fila && fila.linhas.length > 0 && (
            <>
              <p className="conf__contagem" role="status">
                {fila.total} código(s) · mostrando {desloc + 1} a {desloc + fila.linhas.length}
              </p>
              <ul className="tuss__fila">
                {fila.linhas.map((l) => (
                  <li key={l.codigo} className="tuss__item">
                    <div className="tuss__cabeca">
                      <span><span className="conf__id num">{l.codigo}</span> {l.termo}</span>
                      <Botao variante="discreto" aria-expanded={aberto === l.codigo} aria-label={`${aberto === l.codigo ? "Fechar" : "Revisar"} ${l.codigo}`} onPress={() => setAberto(aberto === l.codigo ? null : l.codigo)}>
                        {aberto === l.codigo ? "Fechar" : "Revisar"}
                      </Botao>
                    </div>
                    {aberto === l.codigo && <Revisao linha={l} temSigtap={estado?.sigtap_carregado === true} aoMudar={aposMudanca} />}
                  </li>
                ))}
              </ul>
              <div className="conf__acoes">
                <Botao isDisabled={desloc === 0} onPress={() => { setDesloc(Math.max(0, desloc - pagina)); setAberto(null); }}>Anterior</Botao>
                <Botao isDisabled={desloc + pagina >= fila.total} onPress={() => { setDesloc(desloc + pagina); setAberto(null); }}>Próxima</Botao>
              </div>
            </>
          )}

          <div className="conf__acoes">
            <Botao onPress={() => void exportar("mapa")}>Salvar mapa revisado (.csv)</Botao>
            <Botao onPress={() => void exportar("sem")}>Salvar lista "sem equivalente" (.csv)</Botao>
          </div>
          <AvisoDeLimite>
            O mapa de trabalho fica ao lado do programa. Para contribuir com o projeto, salve o arquivo e envie ao repositório; o mapa não contém texto da TUSS, só códigos, grau, origem e data.
          </AvisoDeLimite>
        </>
      )}
    </div>
  );
}
