export interface CompetenciaInfo {
  competencia: string;          // AAAAMM
  rotulo: string;               // MM/AAAA
  arquivo: string;
  versao: string | null;
  publicado_em: string | null;  // DD/MM/AAAA hh:mm
  sha256: string;
}
export interface Situacao {
  primeira_execucao: boolean;
  bloqueio: unknown | null;     // preenchido quando os dados são de uma versão mais nova do programa
  competencias: CompetenciaInfo[];
  territorio: unknown | null;
  pasta_dados: string;
  ocupado: boolean;
  recuperacao: unknown | null;
  aviso_integridade?: string | null; // achado da verificação periódica em segundo plano
  zips?: ZipsGuardados;         // ZIPs que ficam guardados na pasta de dados
  tarefas?: TarefaNaSituacao[]; // tarefas em andamento ou na fila, por fonte
}
export interface EstadoDaAbertura { pronta: boolean; mensagem: string }
export interface UnidadeRef { uf: string; cnes: string; nome: string }
export interface SituacaoCnes {
  minha: UnidadeRef | null;
  unidades: UnidadeRef[];
  /** Terceiros contratados da unidade ativa, com o nome. */
  terceiros?: UnidadeRef[];
  ufs_disponiveis: string[];
}
export interface Progresso { resumo: string; mensagem: string; fracao: number; indeterminado: boolean }
export interface FimTarefa { ok: boolean; cancelada: boolean; mensagem: string }
export type Fonte = "sigtap" | "cnes" | "producao";
export type Fase = "baixando" | "carregando" | "verificando";
export interface ProgressoDeTarefa extends Progresso { fonte: Fonte; tarefa: number; rotulo: string; fase: Fase }
export interface FimDeTarefa extends FimTarefa { fonte: Fonte; tarefa: number }
export interface TarefaNaSituacao { fonte: Fonte; tarefa: number; rotulo: string; na_fila: boolean }
export type Quando = "agora" | "depois";
export interface ItemProcedimento {
  codigo: string; codigo_mascarado: string; nome: string;
  tp_complexidade: string; complexidade: string | null;
  /** SA e SH+SP em centavos, separados (nunca somados). */
  valor_ambulatorial_centavos: number; valor_hospitalar_centavos: number; instrumentos: string[];
  forma: string; forma_nome: string | null;
  /** Achado só pela descrição oficial (não pelo nome nem pelo código). */
  na_descricao: boolean;
}
export interface Busca {
  consulta: string; competencia: string; modo: "codigo" | "texto";
  total_procedimentos: number; procedimentos: ItemProcedimento[]; apoio: ItemDeApoio[];
}
/** Favorito e anotação de um item (formas conferidas contra `crates/packs/src/usuario.rs` e `unidade::marcados_com_nome`). */
export interface Marcado { tipo: string; codigo: string; favorito: boolean; favorito_desde: string | null; anotacao: string | null; anotacao_de: string | null }
export interface ItemMarcado extends Marcado { existe: boolean; nome: string }
export type CelulaDePlanilha = string | number | boolean | null;
export interface AbaDePlanilha { nome: string; colunas: string[]; linhas: CelulaDePlanilha[][] }
export interface Planilha { titulo: string; abas: AbaDePlanilha[] }
export interface InfoPrograma { versao?: string; repositorio?: string; site_sigtap?: string; [chave: string]: unknown }
/** Resposta de `aptidao`: a unidade escolhida diante de um procedimento; `terceiros` só vem quando a unidade não está apta. */
export interface AptidaoDoProcedimento {
  cnes: string; procedimento: string; apta: boolean; motivos: string[]; regra_confirmada: boolean; avisos: string[];
  habilitacao?: { exige: boolean; atende: boolean };
  servico?: { exige: boolean; atende: boolean; pares: { servico: { codigo: string; nome: string | null }; classificacao: { codigo: string; nome: string | null }; tem: boolean }[] };
  terceiros?: { uf: string; cnes: string; nome: string; apta: boolean; motivos: string[] }[];
}
export interface AtualizacaoDoPrograma { atual: string; nova: { versao: string; pagina: string; notas?: string; zip_tamanho?: number } | null; automatica: boolean }
/** Resposta de `verificar_dados`: competências do SIGTAP novas ou republicadas no servidor (não baixa nada). */
export interface NovidadesSigtap { novos: { competencia: string; motivo: "nova" | "republicada"; tamanho: number }[]; escopo: string | null; bytes: number }
/** Resposta de `producao_verificar`: UFs com produção (SIA e SIH) mais nova no servidor; `meses` = quantos baixar. */
export interface NovidadesProducao { novas?: { uf: string; nova: string; meses: number; bytes: number; tipos: string[] }[]; erro?: string | null }
/** Resposta de `cnes_verificar`: UFs carregadas que têm CNES mais novo no servidor. */
export interface NovidadesTuss { nova?: string; atual?: string | null; erro?: string | null }
export interface NovidadesCmed { nova?: string; atual?: string | null; erro?: string | null }
export interface EstadoCmed { instalada: boolean; apresentacoes?: number; obtido_em?: string; modificado_em?: string; erro?: string | null }
export interface NovidadesCnes { novas?: { uf: string; atual: string; nova: string; bytes: number }[]; erro?: string | null }

// ---- Dados e primeira execução (formas conferidas contra o backend em 07/10/2026) ----
export interface OfertaSigtap { competencia: string; tamanho: number; guardado: boolean; carregado: boolean; carregado_outra_versao?: boolean }
export interface Ofertas { servidor: string; competencias: OfertaSigtap[] }
export interface ZipsGuardados { arquivos: number; bytes: number; apagaveis: number; bytes_apagaveis: number; mantida: string | null }
export type EscopoSigtap = "nenhum" | "vigente" | "6" | "12" | "24" | "tudo";
export interface PedidoDownload { sigtap: EscopoSigtap; territorio: boolean }
export interface ArquivoCnes { tipo: string; uf: string; competencia: string; arquivo: string; bytes: number; registros_gravados: number; carregado_em: string }
export interface OpcoesDeEscopo { uf: string; atual: string; regioes: { codigo: string; nome: string; municipios: number }[]; macrorregioes?: { codigo: string; nome: string; municipios: number }[]; municipios: { codigo: string; nome: string }[] }
export interface UfCnes { uf: string; escopo?: string; bytes?: number; resumo?: { arquivos: ArquivoCnes[] }; erro?: string }
export interface SituacaoCnesCompleta extends SituacaoCnes { ufs: UfCnes[] }
export interface Estabelecimento { cnes: string; nome: string; municipio: string; municipio_nome: string; tipo: string; tipo_nome: string | null }
export interface ArquivoProducao { arquivo: string; tipo: string; uf: string; bytes: number; carregado_em: string; competencias: string[] }
export interface DefasagemProducao { sia_ate: string | null; sih_ate: string | null; sia_incompleto: string | null; sih_incompleto: string | null }
export interface UfProducao {
  uf: string; arquivos?: ArquivoProducao[]; guardados?: { arquivos: number; bytes: number };
  defasagem?: DefasagemProducao; bytes_banco?: number; erro?: string;
  /** Escopo com que o banco foi somado (`uf`, `regiao:<cód>`, `municipio:<cód>`, `misto`) e o escolhido hoje. */
  escopo?: string | null; escopo_configurado?: string;
}
export interface SituacaoProducao { ufs: UfProducao[]; manter_brutos: boolean }
export interface ItemPlano { arquivo: string; bytes: number; competencia: string; tipo: string }
export interface PlanoProducao { uf: string; itens: ItemPlano[]; total_bytes: number; precisa_confirmar: boolean }
export interface PedidoProducao { uf: string; meses: number; confirmado: boolean }

// ---- Consultar (formas conferidas contra crates/query/src/{busca,ficha,historico,arvore,cid}.rs em 07/10/2026) ----
/** Filtros da busca paginada; lista vazia = sem restrição. `tipo`: "procedimento" ou o nome da tabela de apoio. */
export interface FiltrosDaBusca { tipo: string[]; complexidade: string[]; instrumento: string[]; grupo: string[]; forma: string[]; codigos: string[] | null; ligados?: { tabela: string; codigo: string }[] }
export interface Faceta { valor: string; rotulo: string | null; n: number }
export interface Facetas { tipo: Faceta[]; complexidade: Faceta[]; instrumento: Faceta[]; grupo: Faceta[]; forma: Faceta[] }
export interface BuscaPaginada {
  consulta: string; competencia: string; modo: "codigo" | "texto";
  /** Achados sem filtro; `total_filtrado` passa nos filtros. `pagina` começa em 1. */
  total: number; total_filtrado: number; pagina: number; paginas: number;
  procedimentos: ItemProcedimento[]; apoio: ItemDeApoio[]; facetas: Facetas;
}
export interface ItemDeApoio { tabela: string; colunas: string[]; codigo: string[]; nome: string; procedimentos: number }
export interface CampoOficial {
  coluna: string; coluna_origem: string; valor: string | number | null;
  descricao?: string; situacao?: "oficial" | "sem_descricao" | "desconhecido";
  sentinela?: string; sentinela_inferida?: boolean;
  unidade?: "centavos" | "centesimos_de_percentual" | "meses";
}
export interface NomeDeCodigo { tabela: string; colunas: string[]; tabela_presente: boolean; encontrados: Record<string, string>[] }
export interface LinhaOficial { quantidade: number; campos: CampoOficial[]; nomes: NomeDeCodigo[] }
export interface RelacaoOficial { tabela: string; coluna: string; linhas: LinhaOficial[] }
export interface NivelEstrutura { nivel: "grupo" | "subgrupo" | "forma"; codigo: string; nome: string | null }
export interface Ficha {
  competencia: string; rotulo: string; codigo: string; codigo_mascarado: string;
  estrutura: NivelEstrutura[]; procedimento: LinhaOficial[]; relacoes: RelacaoOficial[];
}
export interface EventoDeHistorico {
  competencia: string; rotulo: string; tabela: string; coluna: string;
  tipo: "incluido" | "excluido" | "alterado"; chave: Record<string, string>;
  antes: LinhaOficial | null; depois: LinhaOficial | null; campos_alterados: string[];
  tabela_ausente?: boolean; tabela_voltou?: boolean;
}
export interface Historico {
  codigo: string; codigo_mascarado: string; primeira_carregada: string; ultima_carregada: string;
  competencias_carregadas: number; competencias_com_mudanca: string[]; eventos: EventoDeHistorico[];
}
export interface NoDeArvore { nivel: "grupo" | "subgrupo" | "forma" | "procedimento"; codigo: string; codigo_mascarado: string; nome: string | null; procedimentos: number }
export interface NoDeCid { nivel: "letra" | "categoria" | "subcategoria"; codigo: string; codigo_mascarado: string; nome: string | null; codigos: number; procedimentos: number }

// ---- Painel e Mudanças (sub-projeto D) ----
export interface PendenciaItem { codigo: string; nome: string | null; valor_centavos: number }
export interface Pendencia {
  id: string;
  tipo: string;
  gravidade: "atencao" | "info";
  titulo: string;
  texto: string;
  valor_envolvido_centavos: number | null;
  perda_estimada: { centavos: number; horizonte_meses: number; premissa: string } | null;
  origem: { fonte: string; competencias: string[]; conta: string; nao_prova: string };
  acao: { rotulo: string; destino: "itens" | "origem" };
  itens: PendenciaItem[];
}
export interface ResumoDeSistema {
  competencia: string; valor_centavos: number; quantidade: number;
  variacao_mes_anterior: number | null; variacao_media_3_meses: number | null;
}
export interface Oportunidade {
  codigo: string; nome: string; estado: string; uf: { valor_centavos: number };
}
export type Painel =
  | { disponivel: false; mensagem: string }
  | {
      disponivel: true; uf: string; cnes: string; aviso: string;
      sia: ResumoDeSistema | null; sih: ResumoDeSistema | null;
      rejeicoes: { por_100_aih: number | null; janela_rejeicoes: number; janela_aih: number };
      pares?: { taxa_da_unidade?: number | null; taxa_mediana_dos_pares?: number | null };
      oportunidades: { total: number; itens: Oportunidade[] | null } | null;
      pendencias: Pendencia[];
      fontes: { producao_sia_ate: string | null; producao_sih_ate: string | null; sigtap: string };
    };
export interface ValorDoProcedimento { sa: number; sh: number; sp: number; financiamento?: string | null }
export interface ValorAlterado {
  procedimento: string; nome: string | null;
  antes: ValorDoProcedimento; depois: ValorDoProcedimento;
  impacto_uf_anual_centavos: number; impacto_unidade_anual_centavos: number;
  /** O mesmo impacto separado: ambulatorial (SA × SIA) e hospitalar (SH + SP × SIH). Ausentes em respostas antigas. */
  impacto_uf_anual_ambulatorial_centavos?: number; impacto_uf_anual_hospitalar_centavos?: number;
  impacto_unidade_anual_ambulatorial_centavos?: number; impacto_unidade_anual_hospitalar_centavos?: number;
  unidade_produz: boolean; unidade_apta: boolean | null; afeta: boolean;
}
export type Impacto =
  | { disponivel: false; mensagem: string }
  | {
      disponivel: true; uf: string; cnes: string | null; de: string; para: string;
      mudancas_de_valor: number; mudancas_com_producao: number;
      impacto_uf_anual_centavos: number; impacto_unidade_anual_centavos: number;
      valores: ValorAlterado[]; aviso: string;
      excluidos_com_producao: { procedimento: string; nome: string | null; unidade_produz: boolean }[];
      exigencias_novas_com_producao: { procedimento: string; nome: string | null; unidade_produz: boolean; estado_da_unidade: string | null }[];
    };
export interface ItemDeMudanca {
  tipo: "incluido" | "excluido" | "alterado"; chave: Record<string, string>;
  antes: LinhaOficial | null; depois: LinhaOficial | null; campos_alterados: string[]; afeta?: boolean;
}
export interface TabelaDeMudanca {
  tabela: string; presente_antes: boolean; presente_depois: boolean;
  incluidos: number; excluidos: number; alterados: number;
  itens: ItemDeMudanca[]; desde: number; itens_omitidos: number; afetam?: number;
}
export interface Mudancas { de: string; para: string; tabelas: TabelaDeMudanca[]; unidade?: boolean; unidade_com_cadastro?: boolean }

// ---- Cadastro e Aptidão da unidade (sub-projeto E1; formas conferidas contra a CLI `unidade` e `aptidao-unidade`) ----
export interface CodigoENome { codigo: string; nome: string | null }
export interface HabilitacaoCadastrada {
  codigo: string; nome: string | null; inicio: string; fim: string; vigente: boolean;
  portaria: string; data_portaria: string; leitos: number | null;
}
export interface ServicoCadastrado {
  servico: CodigoENome; classificacao: CodigoENome; ambulatorial_sus: boolean; hospitalar_sus: boolean; terceiro: string;
}
export interface LeitoCadastrado { tipo: CodigoENome; especialidade: CodigoENome; existentes: number; sus: number; nao_sus: number }
export interface EquipamentoCadastrado { equipamento: CodigoENome; existentes: number; em_uso: number; disponivel_sus: boolean }
export interface OcupacaoCadastrada { cbo: CodigoENome; profissionais: number; atendem_sus: number }
export interface ProfissionalCadastrado {
  nome: string; cbo: CodigoENome; vinculo: CodigoENome; atende_sus: boolean;
  horas_ambulatorio: number; horas_hospital: number; horas_outros: number;
}
export interface UnidadeCompleta {
  uf: string; cnes: string; nome: string; razao_social: string; municipio: string; municipio_nome: string | null;
  pessoa_fisica: boolean; competencia_cnes: string; competencia_sigtap: string;
  ativa: boolean; guardada: boolean;
  gerais: [string, CodigoENome][];
  habilitacoes: HabilitacaoCadastrada[]; servicos: ServicoCadastrado[]; leitos: LeitoCadastrado[]; equipamentos: EquipamentoCadastrado[];
  ocupacoes: OcupacaoCadastrada[] | null; profissionais: ProfissionalCadastrado[] | null;
  tem_arquivo_de_profissionais: boolean;
}
export interface UnidadeComNome { uf: string; cnes: string; nome: string }

// ---- Quem faz na rede (comando `rede`; forma conferida contra unidade::rede) ----
export type EscopoDaRede = "municipio" | "regiao" | "uf";
export interface ContagemDaRede { aptos: number; estabelecimentos: number }
export interface EstabelecimentoDaRede { cnes: string; nome: string; municipio: string; municipio_nome: string | null; tipo: string; tipo_nome: string | null; minha: boolean }
export interface RedeDoProcedimento {
  procedimento: string; exige: unknown; exige_servico: unknown;
  competencia_cnes: string | null; competencia_sigtap: string | null;
  /** Sempre falso: a regra de aptidão ainda não foi provada com arquivo rejeitado e retorno oficial. */
  regra_confirmada: boolean;
  escopo: EscopoDaRede;
  municipio: ContagemDaRede & { nome: string | null; codigo: string };
  regiao: (ContagemDaRede & { nome: string | null }) | null;
  uf: ContagemDaRede & { nome: string };
  lista: EstabelecimentoDaRede[]; lista_total: number;
  /** Presente quando o CNES guardado é só uma região ou um município. */
  aviso_escopo?: string | null;
}

export type GrupoDeAptidao = "risco" | "oportunidade" | "ordem";
export type SituacaoDoItem = "nao_apta" | "servico_a_confirmar" | "fora_da_tabela" | "apta_ressalva_servico" | "apta" | "sem_exigencia";
export interface Falta { tipo: "habilitacao" | "servico" | "leito"; codigo: string; nome: string | null }
export interface ItemDeAptidao {
  codigo: string; nome: string | null; classe: string; motivo: string | null; estado: string | null;
  situacao: SituacaoDoItem; falta: Falta[];
  sia: { quantidade: number; valor_centavos: number };
  sih: { aih: number; valor_centavos: number };
  uf: { produtores_sia: number; produtores_sih: number; valor_centavos: number };
}
export interface PaginaDeAptidao {
  id: GrupoDeAptidao; itens: ItemDeAptidao[]; desde: number; itens_omitidos: number; total: number;
  /** Só na Oportunidade com "só os que a UF produz": quantos ficaram de fora porque ninguém produziu. */
  ninguem_produziu: number | null;
}
export interface ResumoDeAptidao {
  risco: { procedimentos: number; valor_da_unidade_centavos: number } | null;
  oportunidade: { procedimentos: number; com_producao_na_uf: number; valor_da_uf_centavos: number };
  ordem: { procedimentos: number; valor_da_unidade_centavos: number } | null;
}
export interface HabilitacaoComProducao {
  codigo: string; nome: string | null; vigente: boolean; inicio: string; fim: string; portaria: string; data_portaria: string;
  programa_38: boolean; procedimentos_que_citam: number; procedimentos_produzidos: number; valor_centavos: number;
}
export interface AptidaoUnidade {
  disponivel: true; uf: string; cnes: string; sem_producao: boolean;
  resumo: ResumoDeAptidao; grupo: PaginaDeAptidao | null; habilitacoes: HabilitacaoComProducao[] | null;
  avisos: { producao: string; terceirizados: string; programa_38: string; oportunidade: string; habilitacoes: string };
  /** Janela da produção usada (ausente sem produção). */
  janela?: unknown;
}

// ---- Selo "produzido na UF" da busca (producao_volume) ----
export interface VolumeNoSistema { quantidade: number; valor_centavos: number }
export interface JanelaDoVolume { de: string | null; ate: string | null; meses: number }
export type VolumeNaBusca =
  | { disponivel: false; motivo: "sem_unidade" | "sem_producao"; uf?: string }
  | { disponivel: true; uf: string; janelas: { sia: JanelaDoVolume; sih: JanelaDoVolume }; itens: Record<string, { sia?: VolumeNoSistema; sih?: VolumeNoSistema }>; aviso: string; aviso_escopo: string | null };

// ---- Produção da unidade (faturamento_unidade e producao_procedimentos) ----
/** Bloco opcional que não pôde ser lido: `sem_campo` (a coluna não veio nos meses carregados), `sem_dado` ou `sem_cadastro`. */
export interface Ausente { ausente: true; motivo: "sem_campo" | "sem_dado" | "sem_cadastro"; campo?: string; meses?: string[] }
export const ehAusente = (x: unknown): x is Ausente => typeof x === "object" && x !== null && (x as { ausente?: unknown }).ausente === true;
export interface MesDeCobertura { competencia: string; completo: boolean; estabelecimentos: number; sem_base: boolean }
export interface MesDaUnidade {
  competencia: string; rejeicoes: number; sia_apresentado_centavos: number | null; sia_quantidade: number; sia_valor_centavos: number;
  sih_aih: number; sih_dias: number | null; sih_valor_centavos: number;
}
export interface TendenciaDoValor { media_anterior: number; media_recente: number; sentido: "sobe" | "cai" | "estavel"; variacao_percentual: number | null }
export interface MotivoDeRejeicao {
  motivo: string; descricao: string | null; total: number; bloqueio: boolean; encerrado: boolean;
  vigencia: [string, string] | null; por_mes: [string, number][];
}
export interface MesDeRejeicao { competencia: string; rejeicoes: number; aih: number; por_100_aih: number | null; completo: boolean }
export interface ClasseDaCurva { procedimentos: number; valor_centavos: number }
export type ResumoDaCurva = Record<"A" | "B" | "C", ClasseDaCurva>;
export interface ItemDaCurva { procedimento: string; nome: string | null; classe: "A" | "B" | "C"; quantidade: number; valor_centavos: number; percentual: number; acumulado: number }
export interface CurvaDoSistema { unidade_quantidade: string; total_procedimentos: number; resumo: ResumoDaCurva; itens: ItemDaCurva[]; omitidos: number }
export interface DiferencaDeApresentado {
  procedimento: string; nome: string | null; quantidade_apresentada: number; quantidade_aprovada: number;
  valor_apresentado_centavos: number; valor_aprovado_centavos: number;
}
export interface MotivoDaDiferenca {
  codigo: string; descricao: string | null; quantidade_apresentada: number; quantidade_aprovada: number;
  valor_apresentado_centavos: number; valor_aprovado_centavos: number;
}
export interface QuantidadeAtipica {
  procedimento: string; nome: string | null; competencia: string; quantidade_apresentada: number;
  valor_apresentado_centavos: number; mediana_propria: number; mediana_uf: number | null; meses_base: number;
}
export interface Apresentado {
  competencias: string[]; valor_apresentado_centavos: number; valor_aprovado_centavos: number;
  maiores: DiferencaDeApresentado[]; motivos: MotivoDaDiferenca[] | Ausente; atipicas: QuantidadeAtipica[];
  limiares_atipica: { razao: number; meses_base: number; excesso_minimo: number }; aviso: string;
}
export interface ValorPorFinanciamento { codigo: string; nome: string | null; quantidade: number; valor_centavos: number }
export interface Instrumentos {
  aviso: string;
  da_unidade: { codigo: string; descricao: string | null; quantidade: number; valor_centavos: number }[];
  divergencias_da_uf: {
    procedimentos: number; valor_centavos: number;
    itens: { instrumento: string; nome: string | null; procedimento: string; quantidade: number; registros_do_sigtap: string[]; valor_centavos: number }[];
  };
}
export interface ComposicaoDaAih {
  aviso: string; total_centavos: number; total_uf_centavos: number; faec_centavos: number; faec_uf_centavos: number;
  opm_centavos: number; opm_uf_centavos: number; uti_centavos: number;
  tipos: { fin: string; nome: string | null; valor_centavos: number; valor_uf_centavos: number }[];
}
export interface Reapresentacao {
  aviso: string; total_centavos: number; anteriores_centavos: number; uf_total_centavos: number; uf_anteriores_centavos: number;
  meses: { competencia: string; do_mes_centavos: number; anteriores_centavos: number; uf_do_mes_centavos: number; uf_anteriores_centavos: number }[];
  origem_dos_atrasos: { competencia: string; valor_centavos: number }[];
}
export interface PerfilFinanceiro {
  aviso: string;
  marcas: { tipo: string; codigo: string; descricao: string | null }[];
  regras: { codigo: string; descricao: string | null; origem: string; quantidade: number; valor_centavos: number }[];
  complementos: { campo: string; origem: string; valor_centavos: number }[];
}
export interface ItemDeServico { codigo: string; nome: string | null; quantidade: number; situacao: string; valor_centavos: number }
export interface Servicos { aviso: string; fora_do_cadastro_centavos: number; sem_marca_sus_centavos: number; sem_servico_centavos: number; itens: ItemDeServico[] }
export interface Permanencia {
  aviso: string; analisados: number; fora_do_previsto: number; limiares: { min_aih: number; razao: number; razao_uf: number };
  itens: { procedimento: string; nome: string | null; aih: number; dias: number; media_real: number; media_uf: number; previsto: number; razao: number }[];
}
export interface LeitosEOcupacao {
  aviso: string; leitos_sus: number; leitos_existentes: number;
  por_mes: { competencia: string; aih: number; dias_de_permanencia: number | null; aih_por_leito_sus: number | null; ocupacao_percentual: number | null }[];
}
export interface ComparacaoComPares {
  pares_com_producao: number; pares_com_taxa: number; minimo_aih_para_taxa: number;
  taxa_da_unidade: number | null; taxa_mediana_dos_pares: number | null;
  valor_sia_da_unidade_centavos: number; valor_sia_percentil: number | null;
  valor_sih_da_unidade_centavos: number; valor_sih_percentil: number | null;
}
export interface GrupoDePares extends ComparacaoComPares { criterio: string; rotulo: string }
export interface Pares extends ComparacaoComPares { aviso: string; tipo: string; nome_tipo: string | null; grupos: GrupoDePares[] }
/** Índice de um mês do calendário: 100 = igual à média mensal do ano; `anos` = anos completos na média. */
export interface IndiceSazonal { mes: number; indice: number; anos: number }
export interface FaturamentoUnidade {
  disponivel: true; uf: string; cnes: string; aviso: string;
  /** Presente quando a produção da UF é só uma região ou um município (ou não bate com o escopo escolhido). */
  aviso_escopo?: string | null;
  cobertura: { sia: MesDeCobertura[]; sih: MesDeCobertura[] };
  janela: { sia: string[]; sih: string[] }; janela_longa: { sia: string[]; sih: string[] };
  meses_completos: { sia: string[]; sih: string[] };
  meses: MesDaUnidade[];
  sem_campos_novos: string[]; tem_rejeicoes: boolean;
  ano_anterior: { sia: unknown; sih: unknown };
  mes_incompleto_da_unidade?: { sia: unknown; sih: unknown };
  sazonalidade?: { sia: IndiceSazonal[] | null; sih: IndiceSazonal[] | null };
  tendencia: { sia_valor: TendenciaDoValor | null; sih_valor: TendenciaDoValor | null; criterio: string };
  rejeicoes: {
    janela_rejeicoes: number; janela_aih: number; por_100_aih: number | null; por_mes: MesDeRejeicao[];
    motivos: MotivoDeRejeicao[]; motivos_total: number; aviso: string;
  };
  abc: { sia: CurvaDoSistema; sih: CurvaDoSistema };
  apresentado: Apresentado | null;
  financiamento: { sia: ValorPorFinanciamento[]; sih: ValorPorFinanciamento[] };
  permanencia: Permanencia | Ausente | null;
  leitos: LeitosEOcupacao | null;
  pares: Pares | null;
  instrumentos: Instrumentos | Ausente | null;
  composicao_aih: ComposicaoDaAih | Ausente | null;
  reapresentacao: Reapresentacao | Ausente | null;
  perfil: PerfilFinanceiro | Ausente | null;
  servicos: Servicos | Ausente | null;
}
export interface FaturamentoIndisponivel { disponivel: false; uf: string; mensagem: string }
export interface ItemDeProducao {
  procedimento: string; nome: string | null; classe: "A" | "B" | "C"; quantidade: number; valor_centavos: number; percentual: number; acumulado: number;
}
export interface ProcedimentosDaUnidade {
  disponivel: true; uf: string; cnes: string; origem: "sia" | "sih"; unidade_quantidade: string; janela: string[];
  total_geral: number; total: number; resumo: ResumoDaCurva; valor_total_centavos: number;
  itens: ItemDeProducao[]; desde: number; itens_omitidos: number;
}

// ---- Ver arquivo (DBF/DBC com tradução pelo CNV do TabWin) ----
export interface ColunaVer { nome: string; tipo: string; tamanho: number; decimais: number; traduzida: boolean; descricao?: string | null; fonte?: string | null }
export interface CelulaVer { valor: string; traducao: string | null }
export interface PaginaVer { deslocamento: number; linhas: CelulaVer[][] }
export interface CoberturaVer {
  campo: string; variavel: string; tabela: string;
  traduzidos: number; sem_traducao: number; vazios: number;
  exemplos_sem_traducao: [string, number][];
}
export type ConfCrcVer =
  | { estado: "confere" }
  | { estado: "diverge"; gravado: number; calculado: number }
  | { estado: "nao_gravado" };
export interface ResumoVer {
  nome: string; formato: "dbf" | "dbc"; total: number; colunas: ColunaVer[];
  cobertura: CoberturaVer[]; crc: ConfCrcVer | null; avisos: string[]; definicao: string | null; primeira: PaginaVer;
}

export interface ConferenciaCampoVer {
  campo: string; dominio: "procedimento" | "cnes" | "municipio"; conferidos: number; existentes: number;
  inexistentes: number; vazios: number; exemplos_inexistentes: [string, number][];
}
export interface ConferenciaVer {
  competencia: string | null; origem_competencia: "escolhida" | "do arquivo" | "mais recente";
  sigtap_carregado: boolean; ufs_cnes: string[]; campos: ConferenciaCampoVer[];
}

/** Conferência pré-envio de BPA/APAC (`sa-validate`). O relatório nunca traz o conteúdo de um campo. */
export type SeveridadeDaRegra = "erro" | "advertencia" | "informacao";
export interface CriticaOficial {
  fonte: string;
  fonte_nome: string;
  codigo: string;
  descricao: string;
  grau: "equivalente" | "parecida";
  nota: string;
  aviso: string;
}
export interface AchadoDaConferencia {
  regra: string;
  severidade: SeveridadeDaRegra;
  estado: "nao_confirmada" | "confirmada";
  titulo: string;
  orientacao: string;
  moterro: string | null;
  /** Críticas oficiais (ex.: ANS) que costumam corresponder à regra. Apoio, não prova. */
  criticas?: CriticaOficial[];
  registro: string | null;
  campo: string | null;
  ocorrencias: number;
  exemplos: number[];
  detalhe: string | null;
}
export interface RelatorioDaConferencia {
  leiaute: string;
  competencia: string | null;
  linhas: number;
  achados: AchadoDaConferencia[];
}
export interface EstadoDosXsd {
  instalado: boolean;
  versao: string | null;
  principal: string | null;
  pasta: string;
  /** Só logo depois de importar/baixar: quantos .xsd foram gravados. */
  arquivos?: number;
}
export interface ResultadoDaConferenciaTiss {
  arquivo: string;
  tamanho_bytes: number;
  usou_xsd: boolean;
  /** Preenchido quando os XSD instalados não puderam ser usados. */
  aviso_xsd: string | null;
  texto: string;
  relatorio: RelatorioDaConferencia;
  /** Ligações TUSS × SIGTAP dos procedimentos do arquivo (informação, não crítica). */
  ligacoes_tuss?: LigacoesTussDoTiss;
}
export interface LigacoesTussDoTiss {
  erro: string | null;
  sigtap_carregado?: boolean;
  itens: { tuss: string; citacoes: number; situacao: "ligado" | "sem_equivalente" | "sem_par";
    pares: { sigtap: string; nome: string | null; grau: number | null; origem: string; nao_confirmado: boolean }[] }[];
  /** Mesmo conteúdo em texto, para o relatório salvo. */
  texto: string;
}
/** Valor da produção do arquivo na tabela SIGTAP da competência (centavos). Sem dado de paciente. */
export interface ValorDaRemessa {
  tipo: "bpa" | "apac";
  linhas_ignoradas: number;
  /** APAC sem procedimento principal informado / sem corpo 14: a regra dos secundários (0009) não foi verificada nelas. */
  apac_sem_principal?: number;
  apac_sem_corpo?: number;
  simulacao: {
    competencia: string;
    total_ambulatorial: number;
    total_hospitalar: number;
    por_financiamento: Record<string, number>;
    nao_encontrados: string[];
    aviso: string;
    itens?: { codigo: string; quantidade?: number; quantidade_sem_valor_regra_0009?: number; fora_do_total?: string | null }[];
  };
}
export interface ResultadoDaConferencia {
  /** Só BPA e APAC com a competência do arquivo carregada. */
  valor?: ValorDaRemessa | null;
  arquivo: string;
  tipo: "bpa" | "apac" | "raas" | "ciha";
  tamanho_bytes: number;
  cruzou_sigtap: boolean;
  /** Falso quando nenhum CNES de UF foi importado (ou o SIGTAP da competência falta). */
  cruzou_cnes?: boolean;
  texto: string;
  relatorio: RelatorioDaConferencia;
}

/** Uma regra com a contagem de ocorrências antes e depois (só estrutura, nunca valor de campo). */
export interface DiferencaDeRegra {
  regra: string;
  severidade: SeveridadeDaRegra;
  titulo: string;
  registro: string | null;
  campo: string | null;
  antes: number;
  depois: number;
}
/** Diferença de valor SIGTAP entre as duas remessas (centavos). */
export interface DiferencaDeValor {
  competencia_antes: string;
  competencia_depois: string;
  total_antes: number;
  total_depois: number;
  diferenca: number;
  linhas_ignoradas_antes: number;
  linhas_ignoradas_depois: number;
  competencias_diferentes: boolean;
}
export interface ResultadoDaComparacao {
  tipo: "bpa" | "apac" | "raas" | "ciha";
  antes: RelatorioDaConferencia;
  depois: RelatorioDaConferencia;
  comparacao: { resolvidos: DiferencaDeRegra[]; novos: DiferencaDeRegra[]; persistem: DiferencaDeRegra[] };
  /** Só BPA e APAC com as competências dos dois arquivos carregadas. */
  valor: DiferencaDeValor | null;
  /** Os dois arquivos têm exatamente o mesmo conteúdo. */
  conteudo_igual?: boolean;
  texto: string;
}

/** Revisão do mapa TUSS × SIGTAP. */
export type SituacaoTuss = "pendente" | "mapeado" | "sem-equivalente";
export interface ResumoTuss { vigentes: number; mapeados: number; sem_equivalente: number; pendentes: number; pares: number }
export interface EstadoTuss {
  planilha_instalada: boolean;
  fonte: { origem: string; data: string } | null;
  pasta: string;
  sigtap_carregado: boolean;
  consenso?: boolean;
  consenso_aceito?: boolean;
  resumo: ResumoTuss | null;
  erro: string | null;
}
export interface ParTuss { sigtap: string; nome: string | null; grau: number | null; origem: string; data: string }
export interface LinhaTuss {
  codigo: string;
  termo: string;
  situacao: SituacaoTuss;
  pares: ParTuss[];
  marca: [string, string] | null;
  fora_da_versao?: boolean;
  comunidade?: { sigtap: string; nome: string | null; estado: "comunidade" | "divergente-ans"; usuarios: number } | null;
}
export interface FilaTuss { total: number; pagina: number; linhas: LinhaTuss[] }
export interface ParDoSigtap { tuss: string; termo: string | null; grau: number | null; origem: string; data: string; fora_da_versao: boolean }
export interface LigacoesDoSigtap { planilha_instalada: boolean; pares: ParDoSigtap[] }
export interface ConsultaTuss { planilha_instalada: boolean; sigtap_carregado: boolean; total: number; linhas: LinhaTuss[] }
export interface Tuss20Estado { planilha_instalada: boolean; fonte: { origem: string; data: string } | null }
/** Preço máximo regulado (CMED), sem impostos, em centavos; `marcado` = o arquivo põe asterisco no valor. */
export interface PrecoCmed { centavos: number; marcado: boolean }
export interface ApresentacaoTuss20 {
  pf?: PrecoCmed | null;
  pmvg?: PrecoCmed | null; codigo: string; termo: string; apresentacao: string; laboratorio: string }
/** Medicamentos da TUSS 20 que correspondem a um item do grupo 06 (sempre sugestão, nunca confirmada). */
export interface MedicamentosDoSigtap {
  planilha_instalada: boolean;
  situacao?: "ligado" | "nenhuma" | "associacao" | "sem_dose" | "fora_do_sigtap";
  total?: number;
  linhas?: ApresentacaoTuss20[];
  substancia_pela_cmed?: boolean;
  preco_da_cmed?: boolean;
}
/** Sentido TUSS 20 → SIGTAP: apresentações achadas e os itens do grupo 06 ligados a cada uma. */
export interface ConsultaMedicamentosTuss {
  planilha_instalada: boolean;
  sigtap_carregado?: boolean;
  total?: number;
  linhas?: (Omit<ApresentacaoTuss20, "pf" | "pmvg"> & { sigtap: { sigtap: string; nome: string }[] })[];
}
export interface CandidatoTuss { sigtap: string; nome: string; pontuacao: number }

// ---- Simulador de produção (forma conferida contra crates/query/src/simulador.rs) ----
export interface EntradaDeSimulacao { codigo: string; quantidade: number }
export interface ItemSimulado {
  codigo: string; nome: string; quantidade: number;
  sa_unitario: number; sh_unitario: number; sp_unitario: number;
  sa: number; sh: number; sp: number; hospitalar: number;
  financiamento: string; avisos: string[];
  no_total_ambulatorial?: number; fora_do_total?: string | null; quantidade_sem_valor_regra_0009?: number;
}
export interface Simulacao {
  competencia: string; itens: ItemSimulado[]; nao_encontrados: string[];
  incompativeis: { a: string; b: string }[];
  /** "livre" (SA e SH+SP separados) ou "ambulatorial" (remessa BPA/APAC: só SA). */
  modo?: "livre" | "ambulatorial";
  total_ambulatorial: number; total_hospitalar: number;
  por_financiamento: Record<string, number>; aviso: string;
  /** Totais SH + SP por financiamento (vazio na remessa ambulatorial). `por_financiamento` é só o SA. */
  por_financiamento_hospitalar?: Record<string, number>;
}

/** Participação na base colaborativa TUSS × SIGTAP (só existe quando o programa traz o endereço do serviço). */
export interface EstadoParticipacao { consenso_publicado: boolean; disponivel: boolean; ligado: boolean; pendentes: number }
export interface FilaParticipacao { chave: string; votos: { tuss: string; sigtap: string; certo: boolean }[] }
export interface ResultadoEnvio { enviados: number; restantes: number; aviso: string | null }
