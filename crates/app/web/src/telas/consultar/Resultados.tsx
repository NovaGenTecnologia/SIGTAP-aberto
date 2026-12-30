import { useEffect, useMemo, useRef, useState } from "react";
import type { SortDescriptor } from "react-aria-components";
import { buscarExportar } from "../../api/comandos";
import type { BuscaPaginada, ItemDeApoio, ItemProcedimento, VolumeNaBusca } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { GrupoOpcoes } from "../../componentes/base/GrupoOpcoes";
import { TabelaDeDados, type Coluna } from "../../componentes/base/TabelaDeDados";
import { Carregando, EstadoErro } from "../../componentes/dominio/Estados";
import { useBuscaPaginada, useHistorico, useLigados } from "../../dados/consultar";
import { useMarcados } from "../../dados/marcados";
import { useVolumeNaBusca } from "../../dados/producao";
import { useSessao } from "../../shell/sessao";
import { FILTROS_NA_ROTA_VAZIOS, type FiltrosNaRota } from "../../shell/rotas";
import { inteiro, reais, rotuloCompetencia } from "../../util/formatos";
import { ApoioRecolhido } from "./ApoioRecolhido";
import { TussRecolhido, useConsultaTuss } from "./ConsultarTuss";
import { ChipsDeFiltro, FiltrosDaBusca } from "./FiltrosDaBusca";
import { Exportar } from "./Exportar";
import { ImprimirLista } from "./ListaParaImpressao";
import { MarcasDaLinha, useMapaDeMarcas, type MarcasDoItem } from "./MarcasDaLinha";
import { codigoDeApoio, idDeApoio, rotuloDaTabela } from "./modelo/apoio";
import { paraFiltrosDaBusca, textoDosLigados } from "./modelo/filtros";
import { planilhaDeProcedimentos } from "./modelo/planilha";
import { complexidadeCurta, instrumentosCurtos } from "./modelo/procedimento";
import { Paginacao } from "./Paginacao";
import { SeloDeProducao } from "./SeloDeProducao";
import { SeloDeAptidao } from "./SeloDeAptidao";
import { useMarcadoresDaUnidade } from "../../dados/unidade";
import type { MarcadorDeAptidao } from "../../api/comandos";

const ALTURA_LINHA = 36;

// O código aberto por último: ao voltar da ficha, o foco retorna à linha de onde se saiu.
let ultimoAberto: string | null = null;

/** Linhas da lista de procedimentos: o nome usa até duas linhas. */
const ALTURA_LINHA_DUPLA = 52;
/** Janela estreita: nome em até duas linhas e, abaixo, complexidade e instrumento. */
const ALTURA_LINHA_COM_SUB = 68;
const alturaDa = (linhas: number, linha = ALTURA_LINHA) => Math.min(Math.max(linhas, 1), 7) * linha + ALTURA_LINHA + 2;
const mascararForma = (f: string) => (f.length === 6 ? `${f.slice(0, 2)}.${f.slice(2, 4)}.${f.slice(4, 6)}` : f);
const plural = (n: number, um: string, varios: string) => `${inteiro(n)} ${n === 1 ? um : varios}`;

interface LinhaProcedimento extends ItemProcedimento { id: string }
const comId = (itens: ItemProcedimento[]): LinhaProcedimento[] => itens.map((i) => ({ ...i, id: i.codigo }));

const pesoDaComplexidade = (c: string) => (/b[áa]sica/i.test(c) ? 1 : /m[ée]dia/i.test(c) ? 2 : /alta/i.test(c) ? 3 : 0);

/** Janela larga (1600 px ou mais): as colunas de conteúdo previsível levam só a largura do conteúdo e toda a sobra vai para o Nome. */
const CONSULTA_LARGA = "(min-width: 1600px)";
const larga = () => typeof window.matchMedia === "function" && window.matchMedia(CONSULTA_LARGA).matches;
function useJanelaLarga(): boolean {
  const [v, setV] = useState(larga);
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const m = window.matchMedia(CONSULTA_LARGA);
    const f = () => setV(m.matches);
    m.addEventListener("change", f);
    return () => m.removeEventListener("change", f);
  }, []);
  return v;
}

/** Colunas da lista; as marcas (favorito e anotação) entram no fim da linha. Abaixo de 1600 px, Complexidade e Instrumento passam para uma linha menor sob o nome. */
function colunasDe(marcas: Map<string, MarcasDoItem>, aptidao: Record<string, MarcadorDeAptidao> | null, volume: Extract<VolumeNaBusca, { disponivel: true }> | null, folga: boolean): Coluna<LinhaProcedimento>[] {
  /** Largura do conteúdo: fixa em janela larga; na estreita, o mínimo que cabe (o Nome fica com a sobra). */
  const col = (_fr: number, minimaEstreita: number, fixaLarga: number) => {
    const w = folga ? fixaLarga : minimaEstreita;
    return { largura: `${w}fr` as const, larguraMinima: w, larguraMaxima: w };
  };
  const todas: Coluna<LinhaProcedimento>[] = [
    { id: "codigo", rotulo: "Código", ordenavel: true, ...col(148, 134, 148), celula: (l) => <span className="num consultar__codigo">{l.codigo_mascarado}</span> },
    {
      id: "nome", rotulo: "Nome", ordenavel: true, largura: "100fr", larguraMinima: 150,
      celula: (l) => {
        const nome = (
          <span className="consultar__nome" title={l.nome}>
            {l.na_descricao && <span className="consultar__chip consultar__chip--descricao" title="Achado no texto da descrição oficial, não no nome">na descrição</span>}
            {l.nome}
          </span>
        );
        if (folga) return nome;
        return (
          <span className="consultar__duas">
            {nome}
            <span className="consultar__sub">{[complexidadeCurta(l.complexidade ?? l.tp_complexidade), instrumentosCurtos(l.instrumentos)].filter(Boolean).join(" · ")}</span>
          </span>
        );
      },
    },
    { id: "complexidade", rotulo: "Complexidade", ordenavel: true, ...col(140, 96, 132), celula: (l) => complexidadeCurta(l.complexidade ?? l.tp_complexidade) },
    { id: "valor_sa", numerica: true, rotulo: "Ambulatorial (SA)", ordenavel: true, ...col(128, 116, 128), celula: (l) => <span className="num consultar__valor">{reais(l.valor_ambulatorial_centavos)}</span> },
    { id: "valor_sh", numerica: true, rotulo: "Hospitalar (SH + SP)", ordenavel: true, ...col(150, 140, 150), celula: (l) => <span className="num consultar__valor">{reais(l.valor_hospitalar_centavos)}</span> },
    { id: "instrumento", rotulo: "Instrumento", ordenavel: true, ...col(160, 100, 160), celula: (l) => <span title={l.instrumentos.join(", ")}>{instrumentosCurtos(l.instrumentos)}</span> },
    { id: "marcas", rotulo: "Marcas", ...col(72, 56, 72), celula: (l) => <MarcasDaLinha marcas={marcas.get(l.codigo)} /> },
  ];
  const colunas = todas.filter((c) => folga || (c.id !== "complexidade" && c.id !== "instrumento"));
  if (volume) {
    // O selo entra antes das marcas; só aparece com a produção da UF carregada.
    colunas.splice(colunas.length - 1, 0, {
      id: "producao", rotulo: `Produzido em ${volume.uf}`, ...col(144, 112, 144),
      celula: (l) => <SeloDeProducao uf={volume.uf} volume={volume.itens[l.codigo]} meses={{ sia: volume.janelas.sia.meses, sih: volume.janelas.sih.meses }} />,
    });
  }
  if (aptidao && Object.keys(aptidao).length > 0) {
    colunas.splice(colunas.length - 1, 0, {
      id: "aptidao", rotulo: "Sua unidade", ...col(124, 100, 124),
      celula: (l) => <SeloDeAptidao marcador={aptidao[l.codigo]} />,
    });
  }
  return colunas;
}

const chaveDe = (l: LinhaProcedimento, coluna: string): string | number => {
  switch (coluna) {
    case "codigo": return l.codigo;
    case "nome": return l.nome;
    case "complexidade": return pesoDaComplexidade(complexidadeCurta(l.complexidade ?? l.tp_complexidade));
    case "valor_sa": return l.valor_ambulatorial_centavos;
    case "valor_sh": return l.valor_hospitalar_centavos;
    default: return instrumentosCurtos(l.instrumentos);
  }
};

function ordenar(linhas: LinhaProcedimento[], o: SortDescriptor | undefined): LinhaProcedimento[] {
  if (!o?.column) return linhas;
  const sinal = o.direction === "descending" ? -1 : 1;
  const coluna = String(o.column);
  return [...linhas].sort((x, y) => {
    const a = chaveDe(x, coluna), b = chaveDe(y, coluna);
    const c = typeof a === "number" && typeof b === "number" ? a - b : String(a).localeCompare(String(b), "pt-BR", { numeric: true });
    return sinal * c || x.codigo.localeCompare(y.codigo);
  });
}

interface LinhaApoio extends ItemDeApoio { id: string }
const COLUNAS_APOIO: Coluna<LinhaApoio>[] = [
  { id: "tabela", rotulo: "Tabela", largura: "16%", larguraMinima: 130, celula: (l) => <span className="consultar__chip">{rotuloDaTabela(l.tabela)}</span> },
  { id: "codigo", rotulo: "Código", largura: "16%", larguraMinima: 100, celula: (l) => <span className="num consultar__codigo">{codigoDeApoio(l)}</span> },
  { id: "nome", rotulo: "Nome", largura: "46%", larguraMinima: 220, celula: (l) => l.nome },
  { id: "procedimentos", rotulo: "Procedimentos", largura: "22%", larguraMinima: 130, celula: (l) => plural(l.procedimentos, "procedimento", "procedimentos") },
];

interface TabelaProps { rotulo: string; itens: ItemProcedimento[]; aoAbrir: (codigo: string) => void; altura?: number | string }

function TabelaDeProcedimentos({ rotulo, itens, aoAbrir, altura }: TabelaProps) {
  const marcas = useMapaDeMarcas("procedimento");
  const codigos = useMemo(() => itens.map((i) => i.codigo), [itens]);
  const produzido = useVolumeNaBusca(codigos).data;
  const volume = produzido?.disponivel ? produzido : null;
  const aptidao = useMarcadoresDaUnidade(codigos).data ?? null;
  const folga = useJanelaLarga();
  const colunas = useMemo(() => colunasDe(marcas, aptidao, volume, folga), [marcas, aptidao, volume, folga]);
  const alturaLinha = folga ? ALTURA_LINHA_DUPLA : ALTURA_LINHA_COM_SUB;
  const [ordem, setOrdem] = useState<SortDescriptor | undefined>(undefined);
  const linhas = useMemo(() => ordenar(comId(itens), ordem), [itens, ordem]);
  const alturaTotal = altura ?? alturaDa(itens.length, alturaLinha);
  const tabela = (h: number | string) => (
    <TabelaDeDados rotulo={rotulo} colunas={colunas} linhas={linhas} altura={h} ordenacao={ordem} aoOrdenar={setOrdem} alturaVariavel={alturaLinha}
      aoAbrir={(l) => { ultimoAberto = l.codigo; aoAbrir(l.codigo); }} />
  );
  if (folga) return tabela(alturaTotal);
  // Janela estreita: Complexidade e Instrumento não têm coluna; a ordem por eles vem deste seletor.
  const col = String(ordem?.column ?? "");
  const desc = ordem?.direction === "descending";
  return (
    <div className="consultar__ordenavel" style={{ height: typeof alturaTotal === "number" ? alturaTotal + 32 : alturaTotal }}>
      <div className="consultar__ordem">
        <label>Ordenar por{" "}
          <select value={col} onChange={(e) => setOrdem(e.target.value ? { column: e.target.value, direction: desc ? "descending" : "ascending" } : undefined)}>
            <option value="">Ordem da busca</option>
            <option value="codigo">Código</option>
            <option value="nome">Nome</option>
            <option value="complexidade">Complexidade</option>
            <option value="valor_sa">Valor ambulatorial (SA)</option>
            <option value="valor_sh">Valor hospitalar (SH + SP)</option>
            <option value="instrumento">Instrumento</option>
          </select>
        </label>
        {col !== "" && (
          <button type="button" className="consultar__ordem-sentido" aria-label={desc ? "Ordem decrescente; passar para crescente" : "Ordem crescente; passar para decrescente"}
            onClick={() => setOrdem({ column: col, direction: desc ? "ascending" : "descending" })}>{desc ? "▼" : "▲"}</button>
        )}
      </div>
      {tabela("100%")}
    </div>
  );
}

/** A página dividida em seções (forma ou grupo), cada uma com a sua tabela. */
function Agrupada({ itens, chave, titulo, aoAbrir }: {
  itens: ItemProcedimento[]; chave: (i: ItemProcedimento) => string;
  titulo: (chave: string, lista: ItemProcedimento[]) => { codigo: string; nome: string }; aoAbrir: (codigo: string) => void;
}) {
  const grupos = new Map<string, ItemProcedimento[]>();
  for (const i of itens) grupos.set(chave(i), [...(grupos.get(chave(i)) ?? []), i]);
  return (
    <>
      {[...grupos.entries()].map(([k, lista]) => {
        const { codigo, nome } = titulo(k, lista);
        return (
          <section key={k} className="consultar__forma" aria-label={nome}>
            <h3>{codigo} <span className="consultar__forma-nome">{nome}</span> <span className="consultar__contagem">{lista.length}</span></h3>
            <TabelaDeProcedimentos rotulo={`Procedimentos: ${nome}`} itens={lista} aoAbrir={aoAbrir} />
          </section>
        );
      })}
    </>
  );
}

function Ligados({ item, aoVoltar, aoAbrir }: { item: ItemDeApoio; aoVoltar: () => void; aoAbrir: (codigo: string) => void }) {
  const q = useLigados(item);
  const { competencia } = useSessao();
  return (
    <section className="consultar__secao">
      <div className="consultar__cabeca">
        <h2>Procedimentos com {rotuloDaTabela(item.tabela)} {codigoDeApoio(item)}</h2>
        <Botao onPress={aoVoltar}>Voltar à busca</Botao>
        {q.data && q.data.length > 0 && (
          <>
            <ImprimirLista descricao={`Procedimentos com ${rotuloDaTabela(item.tabela)} ${codigoDeApoio(item)}`} competencia={competencia ?? ""} total={q.data.length} carregar={() => q.data!} />
            <Exportar nome={`Procedimentos ${rotuloDaTabela(item.tabela)} ${codigoDeApoio(item)}`} mensagemOk={(p) => `Planilha salva com ${plural(p.abas[0]?.linhas.length ?? 0, "procedimento", "procedimentos")}.`}
              montar={() => planilhaDeProcedimentos(q.data!, `Procedimentos com ${rotuloDaTabela(item.tabela)} ${codigoDeApoio(item)}`)} />
          </>
        )}
      </div>
      {q.isError ? <EstadoErro mensagem={q.error instanceof Error ? q.error.message : String(q.error)} aoTentar={() => void q.refetch()} />
        : q.data ? <TabelaDeProcedimentos rotulo="Procedimentos ligados" itens={q.data} aoAbrir={aoAbrir} /> : <Carregando rotulo="Carregando os procedimentos" />}
    </section>
  );
}

const mensagemDe = (e: unknown) => (e instanceof Error ? e.message : String(e));

export interface ResultadosProps {
  texto: string;
  filtros: FiltrosNaRota;
  /** Página atual, a partir de 1. */
  pagina: number;
  aoMudarFiltros: (f: FiltrosNaRota) => void;
  aoIrParaPagina: (pagina: number) => void;
  /** Abre a ficha de um procedimento (quem chama guarda a pesquisa nas recentes). */
  aoAbrir: (codigo: string) => void;
}

/** O resultado da busca: filtros à esquerda, chips, lista paginada (100 por página), apoio recolhido e paginação. */
/** Código de procedimento que não está nesta competência: diz quando entrou e saiu da tabela, pelo histórico carregado. */
function OutrasCompetencias({ consulta }: { consulta: string }) {
  const codigo = consulta.replace(/\D/g, "");
  const h = useHistorico(codigo.length === 10 && /^[\d.\-\s]+$/.test(consulta) ? codigo : "");
  const marcos = (h.data?.eventos ?? [])
    .filter((e) => e.tabela === "tb_procedimento" && e.tipo !== "alterado")
    .sort((a, b) => a.competencia.localeCompare(b.competencia))
    .map((e) => `${e.tipo === "incluido" ? "incluído" : "excluído"} em ${rotuloCompetencia(e.competencia)}`);
  if (marcos.length === 0) return null;
  return <p>Este código existe em outras competências: {marcos.join("; ")}. Troque a competência no topo.</p>;
}

export function Resultados({ texto, filtros, pagina, aoMudarFiltros, aoIrParaPagina, aoAbrir }: ResultadosProps) {
  const [visao, setVisao] = useState("lista");
  const [apoio, setApoio] = useState<ItemDeApoio | null>(null);
  const corpo = useRef<HTMLDivElement>(null);
  const marcados = useMarcados("procedimento").data;
  const favoritos = useMemo(() => (marcados ?? []).filter((i) => i.favorito).map((i) => i.codigo), [marcados]);
  const doBackend = useMemo(() => paraFiltrosDaBusca(filtros, favoritos), [filtros, favoritos]);
  const busca = useBuscaPaginada(texto, doBackend, pagina);
  const dados = busca.data;
  const tuss = useConsultaTuss(texto);

  // Voltando da ficha: o foco volta à linha aberta (a lista virtualizada leva alguns quadros para montar as linhas).
  const pronto = !!dados && !busca.isPlaceholderData;
  useEffect(() => {
    const alvo = ultimoAberto;
    if (!pronto || !alvo) return;
    let quadro = 0, tentativas = 0;
    const procurar = () => {
      const linha = [...(corpo.current?.querySelectorAll<HTMLElement>('[role="row"]') ?? [])].find((r) => r.getAttribute("data-key") === alvo);
      if (linha) { ultimoAberto = null; linha.focus(); return; }
      if (++tentativas < 30) quadro = requestAnimationFrame(procurar);
      else ultimoAberto = null;
    };
    quadro = requestAnimationFrame(procurar);
    return () => cancelAnimationFrame(quadro);
  }, [pronto]);

  // Outra busca: sai da lista dos procedimentos ligados a um item de apoio.
  useEffect(() => { setApoio(null); }, [texto]);

  // Página nova: a lista volta ao topo.
  useEffect(() => { corpo.current?.scrollTo?.({ top: 0 }); }, [pagina]);

  const buscando = busca.isFetching;
  if (busca.isError && !dados) {
    // Com filtros na rota, o erro não esconde os chips: dá para tirar o filtro que a busca recusou sem perder os outros.
    const semContagens = { tipo: [], complexidade: [], instrumento: [], grupo: [], forma: [] };
    return (
      <div className="tela">
        <ChipsDeFiltro facetas={semContagens} filtros={filtros} aoRemover={(g, v) => aoMudarFiltros(g === "fav" ? { ...filtros, fav: false } : { ...filtros, [g]: filtros[g].filter((x) => x !== v) })} aoLimparTudo={() => aoMudarFiltros(FILTROS_NA_ROTA_VAZIOS)} />
        <EstadoErro mensagem={mensagemDe(busca.error)} aoTentar={() => void busca.refetch()} />
      </div>
    );
  }
  if (!dados) return <Carregando rotulo="Buscando" />;

  // A TUSS tem a sua barra; o Apoio não repete os itens dela.
  const apoioDaBusca = dados.apoio.filter((a) => a.tabela !== "tb_tuss");
  const limparTudo = () => aoMudarFiltros(FILTROS_NA_ROTA_VAZIOS);
  const removerChip = (grupo: "tipo" | "complexidade" | "instrumento" | "grupo" | "forma" | "fav" | "ligado", valor: string) =>
    aoMudarFiltros(grupo === "fav" ? { ...filtros, fav: false } : { ...filtros, [grupo]: filtros[grupo].filter((v) => v !== valor) });
  const comFiltro = filtros.tipo.length + filtros.complexidade.length + filtros.instrumento.length + filtros.grupo.length + filtros.forma.length + filtros.ligado.length > 0 || filtros.fav;
  const incluiProcedimentos = filtros.tipo.length === 0 || filtros.tipo.includes("procedimento");

  const cabecalho = (
    <div className="consultar__cabeca">
      <h2>Procedimentos</h2>
      <span className="consultar__contagem">
        {dados.total_filtrado === dados.total ? plural(dados.total, "procedimento", "procedimentos") : `${inteiro(dados.total_filtrado)} de ${plural(dados.total, "procedimento", "procedimentos")}`}
      </span>
      {buscando && <span role="status" className="consultar__buscando">Buscando…</span>}
      <div className="consultar__visao">
        <GrupoOpcoes rotulo="Visão" orientation="horizontal" value={visao} onChange={setVisao}
          opcoes={[{ valor: "lista", rotulo: "Lista" }, { valor: "forma", rotulo: "Por forma" }, { valor: "grupo", rotulo: "Por grupo" }]} />
      </div>
      <ImprimirLista descricao={`Busca “${dados.consulta}”${textoDosLigados(filtros.ligado)}`} competencia={dados.competencia} total={dados.total_filtrado}
        carregar={async () => (dados.paginas > 1 ? (await buscarExportar(dados.consulta, doBackend, dados.competencia)).procedimentos : dados.procedimentos)} />
      <Exportar nome={`Procedimentos ${dados.consulta}`}
        montar={async () => {
          // A tela mostra uma página; a planilha leva todos os que passam nos filtros.
          const todos = dados.paginas > 1 ? (await buscarExportar(dados.consulta, doBackend, dados.competencia)).procedimentos : dados.procedimentos;
          return planilhaDeProcedimentos(todos, `Busca: ${dados.consulta}`);
        }}
        mensagemOk={(p) => `Planilha salva com ${plural(p.abas[0]?.linhas.length ?? 0, "procedimento", "procedimentos")}.`} />
    </div>
  );

  let lista;
  if (dados.procedimentos.length === 0) lista = null;
  else if (visao === "forma") {
    lista = <Agrupada itens={dados.procedimentos} chave={(i) => i.forma} aoAbrir={aoAbrir}
      titulo={(k, l) => ({ codigo: mascararForma(k), nome: l[0]?.forma_nome ?? "Forma sem nome nesta competência" })} />;
  } else if (visao === "grupo") {
    const nomes = new Map(dados.facetas.grupo.map((g) => [g.valor, g.rotulo]));
    lista = <Agrupada itens={dados.procedimentos} chave={(i) => i.codigo.slice(0, 2)} aoAbrir={aoAbrir}
      titulo={(k) => ({ codigo: k, nome: nomes.get(k) ?? "Grupo sem nome nesta competência" })} />;
  } else {
    lista = <TabelaDeProcedimentos rotulo="Procedimentos" itens={dados.procedimentos} aoAbrir={aoAbrir} altura="100%" />;
  }

  let centro;
  if (apoio) {
    centro = <Ligados item={apoio} aoVoltar={() => setApoio(null)} aoAbrir={aoAbrir} />;
  } else if (dados.total === 0 && apoioDaBusca.length === 0 && tuss.carregando) {
    centro = <Carregando rotulo="Buscando" />;
  } else if (dados.total === 0 && apoioDaBusca.length === 0 && tuss.total === 0) {
    centro = (
      <section className="consultar__vazio">
        <h2>Nada encontrado para “{dados.consulta}” em {rotuloCompetencia(dados.competencia)}.</h2>
        <p>Tente o código, parte do nome ou um CID.</p>
        <OutrasCompetencias consulta={dados.consulta} />
      </section>
    );
  } else {
    centro = (
      <>
        <ApoioRecolhido itens={[...apoioDaBusca].sort((x, y) => y.procedimentos - x.procedimentos)} inicialmenteAberto={dados.procedimentos.length === 0}>
          <TabelaDeDados rotulo="Apoio" colunas={COLUNAS_APOIO} linhas={[...apoioDaBusca].sort((x, y) => y.procedimentos - x.procedimentos).map((a) => ({ ...a, id: idDeApoio(a) }))}
            altura={alturaDa(apoioDaBusca.length)} aoAbrir={(l) => setApoio(l)} />
        </ApoioRecolhido>
        <TussRecolhido busca={texto} inicialmenteAberto={dados.procedimentos.length === 0 && apoioDaBusca.length === 0} />
        {incluiProcedimentos && dados.total > 0 && (
          <section className="consultar__secao resultados__lista">
            {cabecalho}
            {dados.total_filtrado === 0 ? (
              <div className="consultar__vazio">
                <p>Nenhum procedimento com estes filtros.</p>
                {comFiltro && <Botao onPress={limparTudo}>Limpar filtros</Botao>}
              </div>
            ) : (
              <>
                <div className="resultados__tabela" ref={corpo} data-principal>{lista}</div>
                <Paginacao pagina={dados.pagina} paginas={dados.paginas} total={dados.total_filtrado} aoIr={aoIrParaPagina} />
              </>
            )}
          </section>
        )}
      </>
    );
  }

  // Nada achado (nem apoio) e sem filtro aplicado: não há o que filtrar.
  if (dados.total === 0 && apoioDaBusca.length === 0 && tuss.total === 0 && !comFiltro) return <div className="resultados__principal">{centro}</div>;

  return (
    <div className="resultados">
      <FiltrosDaBusca facetas={dados.facetas} filtros={filtros} aoMudar={aoMudarFiltros} favoritosDisponiveis={favoritos.length > 0 || filtros.fav}
        total={dados.total_filtrado} aoLimpar={limparTudo} />
      <div className={`resultados__principal${busca.isPlaceholderData ? " consultar__resultados--esmaecido" : ""}`} aria-busy={buscando}>
        <ChipsDeFiltro facetas={dados.facetas} filtros={filtros} aoRemover={removerChip} aoLimparTudo={limparTudo} />
        {centro}
      </div>
    </div>
  );
}
