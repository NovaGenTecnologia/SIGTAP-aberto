import { chamar } from "./tauri";
import type {
  EscopoDaRede, RedeDoProcedimento,
  ConferenciaVer,
  AptidaoDoProcedimento, AtualizacaoDoPrograma, NovidadesCmed, EstadoCmed, NovidadesCnes, NovidadesProducao, NovidadesTuss, NovidadesSigtap, Busca, BuscaPaginada, FiltrosDaBusca, ItemMarcado, Marcado, Planilha, Ficha, Historico, ItemProcedimento, NoDeArvore, NoDeCid, Estabelecimento, Fonte, InfoPrograma, Ofertas, Quando, PedidoDownload, PedidoProducao, PlanoProducao,
  EstadoDaAbertura, Situacao, SituacaoCnesCompleta, SituacaoProducao, OpcoesDeEscopo, Painel, Impacto, Mudancas,
  ResumoVer, PaginaVer, VolumeNaBusca,
  ResultadoDaComparacao, ResultadoDaConferencia,
  ResultadoDaConferenciaTiss,
  EstadoDosXsd,
  EstadoTuss, EstadoParticipacao, FilaParticipacao, ResultadoEnvio, FilaTuss, LigacoesDoSigtap, MedicamentosDoSigtap, ConsultaMedicamentosTuss, Tuss20Estado, ConsultaTuss, CandidatoTuss, ResumoTuss, SituacaoTuss,
  Simulacao, EntradaDeSimulacao, UnidadeCompleta, AptidaoUnidade, GrupoDeAptidao, UnidadeComNome, FaturamentoUnidade, FaturamentoIndisponivel, ProcedimentosDaUnidade,
} from "./tipos";

export const situacao = () => chamar<Situacao>("situacao");
/** O que a abertura dos bancos está fazendo; não espera a abertura terminar. */
export const estadoDaAbertura = () => chamar<EstadoDaAbertura>("estado_da_abertura");
export const cnesSituacao = () => chamar<SituacaoCnesCompleta>("cnes_situacao");
export const unidadeRemover = (uf: string, cnes: string) => chamar<void>("unidade_remover", { uf, cnes });
export const unidadeDefinir = (uf: string, cnes: string) => chamar<unknown>("unidade_definir", { uf, cnes });
export const buscar = (texto: string, competencia?: string) =>
  chamar<Busca>("buscar", { competencia: competencia ?? null, texto });
/** A mesma busca, com todos os procedimentos encontrados (a lista da tela pára em 200). */
export const buscarTodos = (texto: string, competencia?: string) =>
  chamar<Busca>("buscar_todos", { competencia: competencia ?? null, texto });
/** Uma página (100 procedimentos) da busca, com filtros e a contagem das opções de filtro. */
export const buscarPagina = (texto: string, filtros: FiltrosDaBusca, pagina: number, competencia?: string) =>
  chamar<BuscaPaginada>("buscar_pagina", { competencia: competencia ?? null, texto, filtros, pagina });
/** Todos os procedimentos que passam nos filtros, para exportar. */
export const buscarExportar = (texto: string, filtros: FiltrosDaBusca, competencia?: string) =>
  chamar<Busca>("buscar_exportar", { competencia: competencia ?? null, texto, filtros });
export const ficha = (codigo: string, competencia?: string) =>
  chamar<Ficha | null>("ficha", { competencia: competencia ?? null, codigo });
/** Simulador de produção: valores da tabela da competência vezes as quantidades. */
export const simular = (entradas: EntradaDeSimulacao[], competencia?: string) =>
  chamar<Simulacao>("simular", { competencia: competencia ?? null, entradas });
export const historico = (codigo: string) => chamar<Historico>("historico", { codigo });
export const arvore = (pai: string | null, competencia?: string) =>
  chamar<NoDeArvore[]>("arvore", { competencia: competencia ?? null, pai });
export const arvoreCid = (pai: string | null, competencia?: string) =>
  chamar<NoDeCid[]>("arvore_cid", { competencia: competencia ?? null, pai });
export const ligados = (tabela: string, codigo: string[], competencia?: string) =>
  chamar<ItemProcedimento[]>("ligados", { competencia: competencia ?? null, tabela, codigo });
export type TipoMarcado = "procedimento" | "cid";
export const marcado = (tipo: TipoMarcado, codigo: string) => chamar<Marcado>("marcado", { tipo, codigo });
export const marcarFavorito = (tipo: TipoMarcado, codigo: string, favorito: boolean) => chamar<Marcado>("marcar_favorito", { tipo, codigo, favorito });
export const anotar = (tipo: TipoMarcado, codigo: string, texto: string) => chamar<Marcado>("anotar", { tipo, codigo, texto });
export const marcados = (tipo: TipoMarcado, competencia?: string) => chamar<ItemMarcado[]>("marcados", { tipo, competencia: competencia ?? null });
/** Abre o "Salvar como"; devolve o caminho salvo, ou null se a pessoa desistiu. */
export const exportar = (planilha: Planilha, nome: string, aba?: number) =>
  chamar<string | null>("exportar", { planilha, nome, aba: aba ?? null });
export const infoPrograma = () => chamar<InfoPrograma>("info_programa");
/** Texto para o suporte, sem dado de paciente nem caminho de usuário. */
export const diagnosticoSuporte = () => chamar<string>("diagnostico_suporte");
export const abrirSite = (url: string) => chamar<void>("abrir_site", { url });
export const consultarAtualizacao = () => chamar<AtualizacaoDoPrograma>("consultar_atualizacao");
/** Baixa a versão nova, troca o executável e reabre o programa. Só com clique do usuário. */
export const atualizarPrograma = () => chamar<void>("atualizar_programa");
export const verificarDados = () => chamar<NovidadesSigtap>("verificar_dados");

/** A unidade escolhida está apta a este procedimento? `null` sem unidade ou sem o CNES da UF carregado. */
export const aptidaoDoProcedimento = (codigo: string, competencia?: string) =>
  chamar<AptidaoDoProcedimento | null>("aptidao", { competencia: competencia ?? null, codigo });
export const ofertas = (deNovo = false) => chamar<Ofertas>("ofertas", { deNovo });
export const baixar = (pedido: PedidoDownload, quando?: Quando) => chamar<void>("baixar", { pedido, quando });
export const importar = (pasta: string, quando?: Quando) => chamar<void>("importar", { pasta, quando });
export const fecharPrograma = () => chamar<void>("fechar_programa");
export const cancelar = (fonte?: Fonte) => (fonte ? chamar<void>("cancelar", { fonte }) : chamar<void>("cancelar"));
export const apagarZips = () => chamar<string>("apagar_zips");
export const escolherPasta = () => chamar<string | null>("escolher_pasta");

export type FaseCnes = "tudo" | "busca" | "restante" | "pessoas";
/** Competências do CNES que o servidor oficial tem para a UF (as mais novas primeiro). */
export const cnesCompetencias = (uf: string) => chamar<{ competencia: string; bytes: number | null }[]>("cnes_competencias", { uf });
export const cnesBaixar = (uf: string, opcoes: { competencia?: string; fase?: FaseCnes; escopo?: string; quando?: Quando } = {}) =>
  chamar<void>("cnes_baixar", { pedido: { uf, competencia: opcoes.competencia ?? "", fase: opcoes.fase ?? "tudo", escopo: opcoes.escopo ?? "" }, quando: opcoes.quando });
export const cnesEscopoOpcoes = (uf: string) => chamar<OpcoesDeEscopo>("cnes_escopo_opcoes", { uf });
export const cnesEscopoDefinir = (uf: string, escopo: string) => chamar<unknown>("cnes_escopo_definir", { uf, escopo });
export const cnesImportar = (pasta: string, uf: string, quando?: Quando) => chamar<void>("cnes_importar", { pasta, uf, quando });
export const cnesApagar = (uf: string) => chamar<string>("cnes_apagar", { uf });
export const cnesVerificar = () => chamar<NovidadesCnes>("cnes_verificar");
export const cnesBuscar = (uf: string, texto: string) => chamar<Estabelecimento[]>("cnes_buscar", { uf, texto });

export const tussVerificar = () => chamar<NovidadesTuss>("tuss_verificar");
export const cmedVerificar = () => chamar<NovidadesCmed>("cmed_verificar");
export const cmedEstado = () => chamar<EstadoCmed>("cmed_estado");
export const cmedBaixar = () => chamar<EstadoCmed>("cmed_baixar");
export const tissXsdVerificar = () => chamar<NovidadesTuss>("tiss_xsd_verificar");
export const producaoVerificar = () => chamar<NovidadesProducao>("producao_verificar");
export const producaoSituacao = () => chamar<SituacaoProducao>("producao_situacao");
export const producaoPlano = (uf: string, meses: number) => chamar<PlanoProducao>("producao_plano", { uf, meses });
export const producaoBaixar = (pedido: PedidoProducao, quando?: Quando) => chamar<void>("producao_baixar", { pedido, quando });
export const producaoImportar = (pasta: string, uf: string, quando?: Quando) => chamar<void>("producao_importar", { pasta, uf, quando });
export const producaoApagar = (uf: string) => chamar<string>("producao_apagar", { uf });
export const producaoEscopoOpcoes = (uf: string) => chamar<OpcoesDeEscopo & { banco: string | null }>("producao_escopo_opcoes", { uf });
export const producaoEscopoDefinir = (uf: string, escopo: string) => chamar<void>("producao_escopo_definir", { uf, escopo });
export const producaoReconstruir = (uf: string) => chamar<void>("producao_reconstruir", { uf });
export const producaoApagarGuardados = (uf: string) => chamar<string>("producao_apagar_guardados", { uf });
export const manterBrutosDefinir = (ligada: boolean) => chamar<boolean>("manter_brutos_definir", { ligada });

export const verificarBancos = (completo: boolean) => chamar<unknown>("verificar_bancos", { completo });
export const recriarBanco = (forcar = true) => chamar<void>("recriar_banco", { forcar });

export const faturamentoPainel = (competencia?: string) =>
  chamar<Painel>("faturamento_painel", { competencia: competencia ?? null });
export const faturamentoImpacto = (de?: string, para?: string) =>
  chamar<Impacto>("faturamento_impacto", { de: de ?? null, para: para ?? null });
/** O que mudou entre duas competências, com a marca `afeta` da unidade ativa; `tabela`/`desde` pedem mais itens de uma tabela. */
export const mudou = (de: string | undefined, para: string | undefined, opcoes: { tabela?: string; desde?: number; soAfeta?: boolean } = {}) =>
  chamar<Mudancas>("mudou", { de: de ?? null, para: para ?? null, tabela: opcoes.tabela ?? null, desde: opcoes.desde ?? null, soAfeta: opcoes.soAfeta ?? false });

/** A unidade ativa, ou a indicada, com cadastro completo (sem CPF). */
export const unidadeVer = (competencia?: string, alvo?: { uf: string; cnes: string }) =>
  chamar<UnidadeCompleta>("unidade_ver", { competencia: competencia ?? null, uf: alvo?.uf ?? null, cnes: alvo?.cnes ?? null });
/** "Quem faz na rede": estabelecimentos aptos a um procedimento no município, na região de saúde e na UF da unidade ativa. */
export const rede = (codigo: string, escopo: EscopoDaRede, competencia?: string) =>
  chamar<RedeDoProcedimento>("rede", { competencia: competencia ?? null, codigo, escopo });
export interface OpcoesDeAptidao { grupo?: GrupoDeAptidao; q?: string; hab?: string; desde?: number; soProduzidosNaUf?: boolean; competencia?: string }
/** Resumo por prioridade; com `grupo`, a página (50 itens) desse grupo. */
export const aptidaoUnidade = (o: OpcoesDeAptidao = {}) =>
  chamar<AptidaoUnidade>("aptidao_unidade", {
    competencia: o.competencia ?? null, grupo: o.grupo ?? null, q: o.q ?? null, hab: o.hab ?? null,
    desde: o.desde ?? null, soProduzidosNaUf: o.soProduzidosNaUf ?? false,
  });
/** Rejeições, tendência, curva ABC, apresentado × aprovado, financiamento, leitos e pares da unidade (a ativa, ou a indicada). */
export const faturamentoUnidade = (competencia?: string, alvo?: { uf: string; cnes: string }) =>
  chamar<FaturamentoUnidade | FaturamentoIndisponivel>("faturamento_unidade", { competencia: competencia ?? null, uf: alvo?.uf ?? null, cnes: alvo?.cnes ?? null });
export interface OpcoesDeProcedimentos {
  origem: "sia" | "sih"; q?: string; classe?: "A" | "B" | "C"; ordem?: "valor" | "quantidade"; desde?: number;
  competencia?: string; alvo?: { uf: string; cnes: string };
}
/** Os procedimentos da unidade por valor (50 por página), com a classe da curva ABC. */
export const producaoProcedimentos = (o: OpcoesDeProcedimentos) =>
  chamar<ProcedimentosDaUnidade | FaturamentoIndisponivel>("producao_procedimentos", {
    competencia: o.competencia ?? null, uf: o.alvo?.uf ?? null, cnes: o.alvo?.cnes ?? null, origem: o.origem,
    q: o.q ?? null, classe: o.classe ?? null, ordem: o.ordem ?? null, desde: o.desde ?? null,
  });
/** Selo "produzido na UF" e volume dos últimos 12 meses, dos códigos de uma página da busca (UF da unidade escolhida). */
/** Marcador de aptidão da unidade ativa por código (`apta`, `ressalva`, `nao`, `terceiro`); sem unidade, mapa vazio. */
export type MarcadorDeAptidao = "apta" | "ressalva" | "nao" | "terceiro";
export const marcadoresDaUnidade = (codigos: string[], competencia?: string) =>
  chamar<Record<string, MarcadorDeAptidao>>("marcadores", { competencia: competencia ?? null, codigos });
export const producaoVolume = (codigos: string[], uf?: string) =>
  chamar<VolumeNaBusca>("producao_volume", { codigos, uf: uf ?? null });
export const terceiroAdicionar = (uf: string, cnes: string, terceiroUf: string, terceiroCnes: string) =>
  chamar<unknown>("terceiro_adicionar", { uf, cnes, terceiroUf, terceiroCnes });
export const terceiroRemover = (uf: string, cnes: string, terceiroUf: string, terceiroCnes: string) =>
  chamar<void>("terceiro_remover", { uf, cnes, terceiroUf, terceiroCnes });
export const unidadesBuscar = (texto: string) => chamar<(UnidadeComNome & { municipio_nome: string; tipo_nome: string | null })[]>("unidades_buscar", { texto });

/** "Ver arquivo": janela de escolha (dados .dbf/.dbc, ou a definição .def); devolve o caminho ou null. */
export const verEscolher = (definicao: boolean) => chamar<string | null>("ver_escolher", { definicao });
export const verAbrir = (caminho: string, definicao?: string) =>
  chamar<ResumoVer>("ver_abrir", { caminho, definicao: definicao ?? null });
export const verPagina = (deslocamento: number) => chamar<PaginaVer>("ver_pagina", { deslocamento });
export const verConferir = (competencia?: string) =>
  chamar<ConferenciaVer>("ver_conferir", { competencia: competencia ?? null });
export const verFechar = () => chamar<void>("ver_fechar");

/** Janela para escolher o arquivo BPA/APAC; `null` se a pessoa desistir. */
export const escolherArquivoRemessa = () => chamar<string | null>("escolher_arquivo_remessa");
export const escolherArquivosRemessa = () => chamar<string[]>("escolher_arquivos_remessa");
/** Confere o arquivo na máquina (tipo `auto` pelo cabeçalho). Cruza com o SIGTAP da competência, se carregado. */
export const conferirArquivo = (caminho: string, tipo: "auto" | "bpa" | "apac" | "raas" | "ciha" = "auto") =>
  chamar<ResultadoDaConferencia>("conferir_arquivo", { caminho, tipo });
/** Compara duas remessas do mesmo tipo (antes e depois da correção) na máquina: regras resolvidas, novas e que continuam, e a diferença de valor SIGTAP. */
export const compararRemessas = (antes: string, depois: string, tipo: "auto" | "bpa" | "apac" | "raas" | "ciha" = "auto") =>
  chamar<ResultadoDaComparacao>("comparar_remessas", { antes, depois, tipo });
/** XSD do padrão TISS (ANS) instalados neste programa. */
export const tissXsdEstado = () => chamar<EstadoDosXsd>("tiss_xsd_estado");
export const escolherZipXsd = () => chamar<string | null>("escolher_zip_xsd");
export const escolherPastaXsd = () => chamar<string | null>("escolher_pasta_xsd");
/** Instala os XSD a partir de um ZIP baixado do portal da ANS ou de uma pasta já extraída. */
export const tissXsdImportar = (caminho: string) => chamar<EstadoDosXsd>("tiss_xsd_importar", { caminho });
/** Baixa do portal da ANS (página do padrão ou link do ZIP); sem endereço usa a página padrão. */
export const tissXsdBaixar = (endereco?: string) => chamar<EstadoDosXsd>("tiss_xsd_baixar", { endereco: endereco ?? null });
export const escolherArquivoTiss = () => chamar<string | null>("escolher_arquivo_tiss");
export const conferirTiss = (caminho: string) => chamar<ResultadoDaConferenciaTiss>("conferir_tiss", { caminho });
/** Revisão do mapa TUSS × SIGTAP (a tabela TUSS é baixada na máquina e nunca vai ao repositório). */
export const tussEstado = () => chamar<EstadoTuss>("tuss_estado");
export const tussFila = (situacao: SituacaoTuss, busca: string, deslocamento: number) =>
  chamar<FilaTuss>("tuss_fila", { situacao, busca, deslocamento });
/** Ligações nos dois sentidos: TUSS de um procedimento SIGTAP e procedimentos SIGTAP de um item TUSS. */
export const tussDoSigtap = (codigo: string) => chamar<LigacoesDoSigtap>("tuss_do_sigtap", { codigo });
export const tussConsultar = (busca: string) => chamar<ConsultaTuss>("tuss_consultar", { busca });
export const tussCandidatos = (codigo: string) => chamar<CandidatoTuss[]>("tuss_candidatos", { codigo });
export const tussBuscarSigtap = (busca: string) => chamar<CandidatoTuss[]>("tuss_buscar_sigtap", { busca });
export const tussAceitar = (tussCodigo: string, sigtap: string, grau: number | null) =>
  chamar<ResumoTuss>("tuss_aceitar", { tussCodigo, sigtap, grau });
export const tussRemoverPar = (tussCodigo: string, sigtap: string) => chamar<ResumoTuss>("tuss_remover_par", { tussCodigo, sigtap });
export const tussSemEquivalente = (tussCodigo: string, marcar: boolean) => chamar<ResumoTuss>("tuss_sem_equivalente", { tussCodigo, marcar });
/** Texto do mapa de trabalho ("mapa") ou dos códigos sem equivalente ("sem"), para salvar e enviar ao projeto. */
export const tussTexto = (qual: "mapa" | "sem" | "votos") => chamar<string>("tuss_texto", { qual });
export const tussBaixar = (endereco?: string) => chamar<{ codigos: number; vigentes: number }>("tuss_baixar", { endereco: endereco ?? null });
/** TUSS 20 (medicamentos): baixada do mesmo ZIP da ANS; liga os medicamentos do SIGTAP por substância, dose e forma. */
export const tuss20Estado = () => chamar<Tuss20Estado>("tuss20_estado");
export const tuss20Baixar = () => chamar<{ apresentacoes: number }>("tuss20_baixar");
export const tuss20Consultar = (busca: string) => chamar<ConsultaMedicamentosTuss>("tuss20_consultar", { busca });
export const tuss20DoSigtap = (codigo: string) => chamar<MedicamentosDoSigtap>("tuss20_do_sigtap", { codigo });
export const tussImportar = (caminho: string) => chamar<{ codigos: number; vigentes: number }>("tuss_importar", { caminho });
export const tussConsensoImportar = (caminho: string) => chamar<{ codigos: number }>("tuss_consenso_importar", { caminho });
export const tussParticiparEstado = () => chamar<EstadoParticipacao>("tuss_participar_estado");
export const tussParticiparLigar = (ligar: boolean) => chamar<{ ligado: boolean }>("tuss_participar_ligar", { ligar });
export const tussParticiparFila = () => chamar<FilaParticipacao>("tuss_participar_fila");
export const tussConsensoVerificar = () => chamar<NovidadesTuss>("tuss_consenso_verificar");
export const tussConsensoBaixar = () => chamar<{ codigos: number }>("tuss_consenso_baixar");
export const tussParticiparEnviar = () => chamar<ResultadoEnvio>("tuss_participar_enviar");
export const escolherConsensoTuss = () => chamar<string | null>("escolher_consenso_tuss");
export const escolherPlanilhaTuss = () => chamar<string | null>("escolher_planilha_tuss");
/** "Salvar como" do relatório em texto; devolve o caminho salvo ou `null`. */
export const salvarRelatorio = (nome: string, texto: string) => chamar<string | null>("salvar_relatorio", { nome, texto });
