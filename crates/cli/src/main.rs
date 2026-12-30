//! Linha de comando do SIGTAP Aberto.
//!
//! Portátil: por padrão tudo fica em `dados\` ao lado do executável (banco em
//! `dados\sigtap.db`, ZIPs em `dados\zips\`). Use `--banco` e `--zips` para outro lugar.

mod rotina;

use sa_core::Competencia;
use sa_download::cortesia::{Cortesia, Evento};
use sa_download::sigtap as dl;
use sa_packs::sigtap::BancoSigtap;
use sa_sources::sigtap::ZipSigtap;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const AJUDA: &str = "\
SIGTAP Aberto — linha de comando

Uso: sigtap-aberto-cli <comando> [opções]

Comandos:
  competencias                    lista as competências carregadas no banco
  carregar <zip ou pasta>...      carrega ZIPs oficiais (TabelaUnificada_*.zip)
  remover --competencia AAAAMM    tira uma competência do banco
  reconstruir --competencia AAAAMM --saida PASTA
                                  grava os .txt e _layout.txt da competência, como no ZIP oficial
  conferir <pasta de zips> [--formato texto|json]  reconstrói cada competência e compara com os ZIPs, byte a byte
  conferir-remessa bpa|apac|raas|ciha <arquivo> [--saida RELATORIO.txt] [--formato texto|json]
  regras [--formato texto|json]   lista todas as regras da conferência (gravidade, o que fazer, origem, se já foi confirmada); texto sai em Markdown
  comparar-remessas bpa|apac|raas|ciha <antes> <depois> [--saida ARQ] [--formato texto|json]
                                  compara a conferência da remessa antes e depois da correção: resolvidos, novos e que continuam
  conferir-lote bpa|apac|raas|ciha <arquivo|pasta>... [--saida ARQ] [--formato texto|json]
                                  confere vários arquivos (ou todos os arquivos de uma pasta) de uma vez; resumo por arquivo
                                  e por regra; saída 1 se algum arquivo tem erro ou não pôde ser lido
  impacto-remessa bpa|apac <arquivo> [--competencia AAAAMM] [--saida ARQ] [--formato texto|json]
                                  quais procedimentos do arquivo mudaram de valor ou de regra entre a competência do
                                  cabeçalho e a mais nova carregada (ou a de --competencia); só informa
  valorizar-remessa bpa|apac <arquivo> [--saida ARQ] [--formato texto|json]   quanto a tabela SIGTAP da competência do arquivo paga pela produção (JSON por padrão, sem dado de paciente)
                                  confere um arquivo BPA, APAC ou RAAS antes do envio (leiaute, controle,
                                  contagens e, com o SIGTAP da competência carregado, procedimento,
                                  instrumento, CBO, CID, sexo e idade; com o CNES das UFs importadas
                                  em --dados, o cadastro da unidade: CNE-000 a CNE-003); o relatório
                                  não traz dado de paciente
  vigilancia-resumir <arquivo.dbc|.dbf> --sistema sim|sinasc [--saida RESUMO.tsv]
                                  conta declarações de óbito (SIM) ou de nascido vivo (SINASC) por
                                  mês, município de residência e dimensões do manifesto; só lê esses
                                  campos e omite células com menos de 5 registros (dado agregado,
                                  sem pessoa); fonte e atribuição vão no cabeçalho do resultado
  vigilancia-importar <arquivo.dbc|.dbf> --sistema sim|sinasc [--dados PASTA]
                                  grava o mesmo cubo (só contagens) em vigilancia/vigilancia.db (pasta de dados);
                                  importar de novo o mesmo arquivo substitui o cubo dele
  vigilancia-cruzar-partos <UF> --procedimentos P1,P2,... --de AAAAMM --competencia AAAAMM [--dados PASTA]
                                  apoio exploratório: nascidos vivos do SINASC por estabelecimento × AIH de parto
                                  faturadas no SIH (banco de produção da UF); os procedimentos vêm de você (SIGTAP), não há lista fixa;
  vigilancia-cruzar-cid --de AAAAMM --competencia AAAAMM [--dados PASTA]
                                  apoio exploratório: óbitos do SIM por categoria da CID-10 (causa básica) × quantos
                                  procedimentos do SIGTAP vigente em --competencia citam a categoria (0 = nenhum);
  vigilancia-totais [--sistema sim|sinasc] [--dados PASTA]
                                  registros guardados por competência
  conferir-tiss <arquivo.xml> [--xsd tissV4_03_00.xsd] [--saida RELATORIO.txt] [--formato texto|json]
                                  [--mapa M] [--banco sigtap.db] [--saida-ligacoes L.csv]
                                  confere um XML TISS: bem formado, hash do epílogo (MD5, ISO-8859-1)
                                  e, com o XSD oficial da ANS informado, a estrutura; o relatório
                                  não traz valor do XML. No formato texto acrescenta, por procedimento TUSS
                                  do arquivo, os procedimentos SIGTAP ligados (mapa, origem; por semelhança =
                                  NÃO CONFIRMADO); é informação, não erro. --saida-ligacoes grava em CSV
  cmed [--origem ARQUIVO.csv]     baixa a lista de preços de medicamentos da CMED/Anvisa (ou lê um CSV já baixado)
                                  e grava cmed.db ao lado do banco; são preços máximos regulados, não o valor pago pelo SUS
  cmed-buscar <registro|EAN|GGREM|nome>
                                  mostra apresentações e preços (PF e PMVG) da lista guardada
  tuss-mapa [--mapa catalogo/tuss_sigtap.csv]
                                  confere o mapa de correlação TUSS x SIGTAP e mostra o resumo
  tuss-termos <TUSS 22 ... .xlsx> [--mapa M] [--saida termos.csv]
                                  lê a planilha oficial da TUSS 22 (baixada da ANS), conta os termos
                                  vigentes sem par no mapa e, com --saida, grava codigo;termo
  tuss-medicamentos <TUSS 20 ... .xlsx> [cmed.db ou CMED.csv] [--banco sigtap.db] [--saida ligacoes.csv]
                                  liga os medicamentos do SIGTAP (grupo 06) às apresentações da TUSS 20
                                  por substância, dose e forma (não confirmado) e mostra quantos ligaram;
                                  com a lista da CMED, a marca ganha a substância pelo registro ANVISA
  tuss-baixar-20 --saida tuss20.xlsx
                                  baixa só a planilha da TUSS 20 do ZIP mais novo da ANS (leitura por faixas)
  tuss-revisar <TUSS 22.xlsx ou termos.csv> [--mapa M] [--banco sigtap.db] [--quantos 5]
                                  revisão no terminal: mostra cada TUSS sem par com candidatos e
                                  grava no mapa o que você aceitar (origem revisao-manual)
  tuss-candidatos <termos.csv> [--mapa M] [--banco sigtap.db] [--quantos 5] [--saida candidatos.csv]
                                  para cada TUSS sem par no mapa (termos.csv: linhas codigo;termo, da TUSS
                                  baixada da ANS), sugere procedimentos do SIGTAP vigente para revisão
  tuss-aceitar <tuss> <sigtap> [--grau 1-5] [--mapa M]
                                  grava no mapa um par revisado por você (origem revisao-manual)
  tuss-votos-exportar [--mapa M] [--saida votos.csv]
                                  grava suas correções do mapa TUSS x SIGTAP em relação ao catálogo (votos.csv:
                                  códigos, voto, dia e um identificador anônimo sorteado aqui); nada é enviado
  tuss-votos-baixar <https://endereço-do-serviço> --saida votos.csv   (token na variável SA_TOKEN_EXPORTAR; no Windows use scripts/windows/baixar_votos.ps1)
  tuss-consenso <votos.csv>... [--saida consenso.csv]
                                  mantenedor: junta arquivos de votos, calcula o consenso e mostra o que muda
                                  e o que diverge da ANS
  consenso-gerar-chaves --saida PASTA
                                  mantenedor: gera as chaves privadas (atual e reserva) em PASTA, que deve ficar
                                  fora do repositório, e mostra as chaves públicas para catalogo/chaves_consenso.txt
  tuss-consenso-assinar <votos.csv>... --chave-privada ARQ --serie N [--indice-chave 0|1] [--aceitar-divergencia-ans] --saida consenso.csv
                                  mantenedor: calcula o consenso e grava o arquivo assinado; com divergência da
                                  ANS só assina com --aceitar-divergencia-ans, depois de revisar a lista
  rotina [--remessas bpa|apac|raas|ciha:PASTA]... [--formato texto|json] [--saida ARQ] [--dados PASTA]
                                  alertas por rotina, para o agendador: confere os arquivos das pastas e lê os
                                  alertas do painel da unidade; só avisa o que é novo desde a rodada anterior;
                                  grava dados\\rotina\\ultima.json e ALERTAS.txt. Sai com 2 se há aviso novo,
                                  0 se não, 1 se falhou. Nada é enviado para fora da máquina
  diagnostico [--saida ARQ.txt]   texto para o suporte: versão, sistema, competências, tamanhos dos bancos e fim dos
                                  logs, sem CPF, CNS, nº de AIH/APAC, e-mail nem caminho de usuário (varredura antes de gravar)
  listar-ftp                      lista os ZIPs disponíveis no FTP oficial do DATASUS
  baixar [--ultima | --competencia AAAAMM | --todas]
                                  baixa do FTP oficial para a pasta de ZIPs, com cortesia
  importar --origem PASTA         copia ZIPs válidos de uma pasta (rede sem FTP)
  territorio [--origem PASTA]     baixa (ou importa de PASTA) municípios do IBGE e regiões de
                                  saúde do Ministério da Saúde e grava dados\\territorio.db
  ficha <código> [--competencia AAAAMM]
                                  ficha completa do procedimento, em JSON
  simular <CÓDIGO:QTD>... [--competencia AAAAMM]
                                  quanto vale a produção na tabela SIGTAP da competência (SA, SH+SP
                                  e por financiamento), em JSON; só valor oficial, sem estimativa
  buscar <texto> [--competencia AAAAMM]
                                  busca por código, nome, CID, CBO, habilitação..., em JSON
  buscar-todos <texto> [--competencia AAAAMM]
  buscar-pagina <texto> [--pagina N] [--filtros JSON] [--competencia AAAAMM]
  buscar-exportar <texto> [--filtros JSON] [--competencia AAAAMM]
                                  a mesma busca, sem o limite de procedimentos
  arvore [nó] [--competencia AAAAMM]
  arvore-cid [letra|categoria] [--competencia AAAAMM]
  ligados <tabela> <código> [--competencia AAAAMM]   (ex.: ligados tb_cid T742)
                                  grupos, ou filhos do nó (2, 4 ou 6 dígitos), em JSON
  historico <código>              linha do tempo do procedimento, em JSON
  mudou [TABELA] [--de AAAAMM] [--competencia AAAAMM] [--desde N] [--unidade [--so-afeta]]
                                  o que mudou da competência anterior (ou de --de), em JSON;
                                  com TABELA, só ela, a partir do item N (padrão 0)
  cnes-competencias <UF>          competências do CNES no FTP oficial para a UF
  cnes-baixar <UF|BR> [--competencia AAAAMM] [--escopo-cnes uf|regiao:COD|macro:COD|municipio:COD]
                                  baixa o CNES da UF (estabelecimentos, habilitações, serviços,
                                  leitos, equipamentos; profissionais só da unidade escolhida)
  cnes-importar <UF> --origem PASTA
                                  carrega arquivos do CNES baixados por conta própria
  cnes-escopo <UF> [uf|regiao:COD|macro:COD|municipio:COD]
                                  mostra as opções de escopo da UF ou grava o escolhido
  cnes-situacao                   UFs carregadas e a unidade escolhida, em JSON
  cnes-buscar <UF> <texto>        procura estabelecimentos por nome ou número do CNES
  cnes-apagar <UF>                apaga o CNES da UF (banco e arquivos guardados)
  unidade-definir <UF> <CNES>     escolhe a sua unidade
  unidade-limpar                  esquece a unidade escolhida
  unidade [--competencia AAAAMM]  a sua unidade completa, em JSON
  aptidao <código>                a sua unidade está apta ao procedimento? (regra não confirmada)
  rede <código> [--escopo municipio|regiao|uf]
                                  quem faz o procedimento na rede
  producao-plano <UF> [--meses N] o que seria baixado de produção (SIA, SIH) e o tamanho, em JSON
  producao-baixar <UF|BR> [--meses N] [--confirmar]
                                  baixa a produção da UF (os N meses mais recentes; padrão 3),
                                  soma por estabelecimento e apaga os arquivos oficiais
  producao-importar <UF> --origem PASTA
                                  carrega arquivos PA, RD e ER baixados por conta própria
  producao-escopo <UF> [uf|regiao:COD|macro:COD|municipio:COD]
                                  mostra ou grava o escopo da produção (SIA e SIH) da UF; sem escolha
                                  própria vale o do CNES. Com arquivos guardados, refaz o banco
  producao-situacao               UFs com produção carregada, em JSON
  producao-apagar <UF>            apaga a produção da UF
  manter-brutos [sim|nao]         mostra ou muda a chave guardar os arquivos baixados (padrao: nao).
                                  Ligada, os .dbc de producao (com dado de paciente) ficam em
                                  dados/producao/arquivos/<UF> para refazer o banco sem baixar de novo
  producao-reconstruir <UF>       refaz a produção da UF dos arquivos guardados, sem rede
  producao-apagar-guardados <UF>  apaga os arquivos guardados da UF (o banco de totais fica)
  producao <código> [--uf UF]     quem produziu o procedimento (SIA e SIH) na UF, em JSON
  producao-unidade [UF CNES]      o que a unidade produziu e o que foi rejeitado, em JSON
  producao-campo-uf <UF> <código> <PA_CBOCOD|PA_CIDPRI|PA_FLIDADE|PA_FLER>
                                  total da UF do procedimento por CBO, CID ou crítica, com piso de
                                  privacidade (contagem abaixo de 5 não aparece), em JSON
  producao-procedimentos [UF CNES] --sistema sia|sih [--q TEXTO] [--classe A|B|C]
                [--ordem valor|quantidade] [--desde N]
                                  todos os procedimentos da unidade por valor, com a classe da curva ABC,
                                  de 50 em 50, em JSON
  faturamento-unidade [UF CNES]   rejeições por 100 AIH, tendência, curva ABC, apresentado x aprovado,
                                  financiamento, leitos e comparação com pares, em JSON
  faturamento-procedimentos [UF CNES]
                                  procedimentos da unidade: produz e pode, pode e não produz, produz sem
                                  aptidão pelo cadastro (com o motivo); habilitações e produção, em JSON
  aptidao-unidade [UF CNES] [--grupo risco|oportunidade|ordem] [--q TEXTO] [--hab CÓDIGO]
                [--desde N] [--so-produzidos-na-uf]
                                  Aptidão da unidade por prioridade (Risco, Oportunidade, Em ordem): resumo,
                                  uma página de 50 de um grupo e as habilitações, em JSON
  faturamento <código> [--uf UF]  série mensal, tendência, concentração, financiamento e mudanças de
                                  valor do procedimento na UF, em JSON
  faturamento-impacto [--de AAAAMM] [--competencia AAAAMM]
                                  impacto estimado das mudanças da tabela na produção da UF e da unidade
  faturamento-painel              painel do faturista da unidade ativa, em JSON
  favorito <código> sim|nao       marca ou desmarca um procedimento favorito
  anotar <código> [texto]         grava a anotação do procedimento (sem texto, apaga)
  marcados                        favoritos e anotações, em JSON
  exportar --saida ARQ.xlsx|.csv  grava a planilha recebida em JSON pela entrada padrão
  ajuda                           mostra esta ajuda

Opções:
  --banco ARQUIVO   banco SQLite (padrão: dados\\sigtap.db ao lado do programa)
  --zips PASTA      pasta dos ZIPs (padrão: dados\\zips ao lado do programa)
  --dados PASTA     pasta de dados para CNES, unidade e favoritos (padrão: a pasta do banco)
";

struct Opcoes {
    banco: PathBuf,
    /// `--banco` foi dado na linha de comando (então nunca se troca por outro banco em silêncio).
    banco_informado: bool,
    zips: PathBuf,
    competencia: Option<Competencia>,
    saida: Option<PathBuf>,
    origem: Option<PathBuf>,
    xsd: Option<PathBuf>,
    ultima: bool,
    todas: bool,
    de: Option<Competencia>,
    desde: Option<usize>,
    livres: Vec<PathBuf>,
    dados: Option<PathBuf>,
    escopo: String,
    escopo_cnes: Option<String>,
    meses: usize,
    confirmar: bool,
    uf: Option<String>,
    unidade: bool,
    so_afeta: bool,
    grupo: Option<String>,
    busca: Option<String>,
    hab: Option<String>,
    so_produzidos: bool,
    sistema: Option<String>,
    procedimentos: Option<String>,
    classe: Option<String>,
    ordem: Option<String>,
    pagina: usize,
    filtros: Option<String>,
    mapa: PathBuf,
    mapa_dado: bool,
    saida_ligacoes: Option<PathBuf>,
    grau: Option<u8>,
    chave_privada: Option<PathBuf>,
    indice_chave: u8,
    serie: Option<u64>,
    aceitar_ans: bool,
    quantos: usize,
    json: bool,
    /// `--formato texto` dado de propósito (os comandos que antes só saíam em JSON seguem em JSON sem ele).
    texto_pedido: bool,
    remessas: Vec<String>,
}

fn pasta_do_programa() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn ler_opcoes(args: &[String]) -> Result<Opcoes, String> {
    let base = pasta_do_programa().join("dados");
    let mut o = Opcoes {
        banco: base.join("sigtap.db"),
        banco_informado: false,
        zips: base.join("zips"),
        competencia: None,
        saida: None,
        origem: None,
        xsd: None,
        ultima: false,
        todas: false,
        de: None,
        desde: None,
        livres: Vec::new(),
        dados: None,
        escopo: "municipio".into(),
        escopo_cnes: None,
        meses: 0,
        confirmar: false,
        uf: None,
        unidade: false,
        so_afeta: false,
        grupo: None,
        busca: None,
        hab: None,
        so_produzidos: false,
        sistema: None,
        procedimentos: None,
        classe: None,
        ordem: None,
        pagina: 1,
        filtros: None,
        mapa: PathBuf::from("catalogo/tuss_sigtap.csv"),
        mapa_dado: false,
        saida_ligacoes: None,
        grau: None,
        chave_privada: None,
        indice_chave: 0,
        serie: None,
        aceitar_ans: false,
        quantos: 5,
        json: false,
        texto_pedido: false,
        remessas: Vec::new(),
    };
    let mut i = 0;
    let valor = |i: usize, nome: &str| -> Result<String, String> {
        args.get(i + 1)
            .cloned()
            .ok_or_else(|| format!("a opção {nome} precisa de um valor"))
    };
    while i < args.len() {
        match args[i].as_str() {
            "--banco" => {
                o.banco = PathBuf::from(valor(i, "--banco")?);
                o.banco_informado = true;
                i += 1;
            }
            "--zips" => {
                o.zips = PathBuf::from(valor(i, "--zips")?);
                i += 1;
            }
            "--saida" => {
                o.saida = Some(PathBuf::from(valor(i, "--saida")?));
                i += 1;
            }
            "--formato" => {
                o.json = match valor(i, "--formato")?.to_lowercase().as_str() {
                    "json" => true,
                    "texto" => {
                        o.texto_pedido = true;
                        false
                    }
                    outro => {
                        return Err(format!(
                            "--formato \"{outro}\" não existe: use texto ou json."
                        ));
                    }
                };
                i += 1;
            }
            "--remessas" => {
                o.remessas.push(valor(i, "--remessas")?);
                i += 1;
            }
            "--xsd" => {
                o.xsd = Some(PathBuf::from(valor(i, "--xsd")?));
                i += 1;
            }
            "--origem" => {
                o.origem = Some(PathBuf::from(valor(i, "--origem")?));
                i += 1;
            }
            "--competencia" => {
                o.competencia = Some(
                    Competencia::de_texto(&valor(i, "--competencia")?)
                        .map_err(|e| e.to_string())?,
                );
                i += 1;
            }
            "--desde" => {
                o.desde = Some(
                    valor(i, "--desde")?
                        .parse()
                        .map_err(|_| "--desde espera um número".to_string())?,
                );
                i += 1;
            }
            "--de" => {
                o.de = Some(Competencia::de_texto(&valor(i, "--de")?).map_err(|e| e.to_string())?);
                i += 1;
            }
            "--dados" => {
                o.dados = Some(PathBuf::from(valor(i, "--dados")?));
                i += 1;
            }
            "--escopo" => {
                o.escopo = valor(i, "--escopo")?;
                i += 1;
            }
            "--escopo-cnes" => {
                o.escopo_cnes = Some(valor(i, "--escopo-cnes")?);
                i += 1;
            }
            "--meses" => {
                o.meses = valor(i, "--meses")?
                    .parse()
                    .map_err(|_| "--meses espera um número".to_string())?;
                i += 1;
            }
            "--uf" => {
                o.uf = Some(valor(i, "--uf")?);
                i += 1;
            }
            "--grupo" => {
                o.grupo = Some(valor(i, "--grupo")?);
                i += 1;
            }
            "--q" => {
                o.busca = Some(valor(i, "--q")?);
                i += 1;
            }
            "--sistema" => {
                o.sistema = Some(valor(i, "--sistema")?);
                i += 1;
            }
            "--procedimentos" => {
                o.procedimentos = Some(valor(i, "--procedimentos")?);
                i += 1;
            }
            "--classe" => {
                o.classe = Some(valor(i, "--classe")?);
                i += 1;
            }
            "--ordem" => {
                o.ordem = Some(valor(i, "--ordem")?);
                i += 1;
            }
            "--pagina" => {
                o.pagina = valor(i, "--pagina")?
                    .parse()
                    .map_err(|_| "--pagina espera um número".to_string())?;
                i += 1;
            }
            "--filtros" => {
                o.filtros = Some(valor(i, "--filtros")?);
                i += 1;
            }
            "--mapa" => {
                o.mapa = PathBuf::from(valor(i, "--mapa")?);
                o.mapa_dado = true;
                i += 1;
            }
            "--saida-ligacoes" => {
                o.saida_ligacoes = Some(PathBuf::from(valor(i, "--saida-ligacoes")?));
                i += 1;
            }
            "--chave-privada" => {
                o.chave_privada = Some(PathBuf::from(valor(i, "--chave-privada")?));
                i += 1;
            }
            "--indice-chave" => {
                o.indice_chave = valor(i, "--indice-chave")?
                    .parse()
                    .map_err(|_| "--indice-chave espera 0 (atual) ou 1 (reserva)".to_string())?;
                i += 1;
            }
            "--serie" => {
                o.serie = Some(
                    valor(i, "--serie")?
                        .parse()
                        .map_err(|_| "--serie espera um número inteiro".to_string())?,
                );
                i += 1;
            }
            "--aceitar-divergencia-ans" => o.aceitar_ans = true,
            "--grau" => {
                o.grau = Some(
                    valor(i, "--grau")?
                        .parse()
                        .map_err(|_| "--grau espera um número de 1 a 5".to_string())?,
                );
                i += 1;
            }
            "--quantos" => {
                o.quantos = valor(i, "--quantos")?
                    .parse()
                    .map_err(|_| "--quantos espera um número".to_string())?;
                i += 1;
            }
            "--hab" => {
                o.hab = Some(valor(i, "--hab")?);
                i += 1;
            }
            "--so-produzidos-na-uf" => o.so_produzidos = true,
            "--confirmar" => o.confirmar = true,
            "--ultima" => o.ultima = true,
            "--todas" => o.todas = true,
            "--unidade" => o.unidade = true,
            "--so-afeta" => o.so_afeta = true,
            x if x.starts_with("--") => {
                return Err(format!(
                    "opção desconhecida {x}. Veja: sigtap-aberto-cli ajuda"
                ));
            }
            x => o.livres.push(PathBuf::from(x)),
        }
        i += 1;
    }
    Ok(o)
}

fn abrir_banco(o: &Opcoes) -> Result<BancoSigtap, String> {
    if let Some(p) = o.banco.parent() {
        std::fs::create_dir_all(p)
            .map_err(|e| format!("não foi possível criar {} ({e})", p.display()))?;
    }
    BancoSigtap::abrir(&o.banco).map_err(|e| e.to_string())
}

fn zips_em(caminhos: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut v = Vec::new();
    for c in caminhos {
        if c.is_dir() {
            let rd = std::fs::read_dir(c)
                .map_err(|e| format!("não foi possível ler {} ({e})", c.display()))?;
            for e in rd.flatten() {
                let p = e.path();
                if p.file_name().is_some_and(|n| {
                    sa_sources::sigtap::interpretar_nome(&n.to_string_lossy()).is_some()
                }) {
                    v.push(p);
                }
            }
        } else {
            v.push(c.clone());
        }
    }
    v.sort();
    if v.is_empty() {
        return Err(
            "nenhum ZIP TabelaUnificada_*.zip encontrado. Indique arquivos ou uma pasta".into(),
        );
    }
    Ok(v)
}

/// Lista de preços da CMED: baixa (ou lê o CSV de `--origem`), confere e grava `cmed.db`.
fn cmd_cmed(o: &Opcoes) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let base = o.banco.parent().map(Path::to_path_buf).unwrap_or_default();
    let (bytes, sha, url, modificado_em) = match &o.origem {
        None => {
            println!("Baixando a lista de preços da CMED (Anvisa)...");
            let http = sa_download::http::Http::novo(Cortesia::default());
            let b = sa_download::cmed::baixar(
                &http,
                sa_cmed::URL_GOV,
                &AtomicBool::new(false),
                &mut |_| {},
            )
            .map_err(|e| e.to_string())?;
            (
                b.bytes,
                b.sha256,
                sa_cmed::URL_GOV.to_string(),
                b.modificado_em,
            )
        }
        Some(p) => {
            let b = std::fs::read(p)
                .map_err(|e| format!("não foi possível ler {} ({e})", p.display()))?;
            let h = Sha256::digest(&b)
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect();
            (b, h, format!("arquivo {}", p.display()), String::new())
        }
    };
    let itens = sa_cmed::ler(&bytes)?;
    std::fs::create_dir_all(&base)
        .map_err(|e| format!("não foi possível criar {} ({e})", base.display()))?;
    let mut b = sa_cmed::Banco::abrir(&base.join("cmed.db"))?;
    b.gravar(
        &itens,
        &sa_cmed::Origem {
            url,
            obtido_em: sa_core::tempo::agora_iso_utc(),
            sha256: sha,
            modificado_em,
        },
    )?;
    println!(
        "Lista da CMED gravada: {} apresentações. São preços máximos regulados, não o valor pago pelo SUS.",
        itens.len()
    );
    Ok(())
}

fn cmd_cmed_buscar(o: &Opcoes) -> Result<(), String> {
    let base = o.banco.parent().map(Path::to_path_buf).unwrap_or_default();
    let arq = base.join("cmed.db");
    if !arq.exists() {
        return Err("lista da CMED não encontrada. Rode: sigtap-aberto-cli cmed".into());
    }
    let termo = o
        .livres
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    if termo.trim().is_empty() {
        return Err("use: cmed-buscar <registro, EAN, GGREM ou nome>".into());
    }
    let b = sa_cmed::Banco::abrir(&arq)?;
    let achados = b.buscar(&termo, 20)?;
    if achados.is_empty() {
        println!("Nada encontrado na lista da CMED.");
    }
    for x in &achados {
        println!(
            "{} | {} | {} | registro {} | EAN {}",
            x.produto, x.apresentacao, x.laboratorio, x.registro, x.ean[0]
        );
        for g in ["PF", "PMVG", "PMC"] {
            if let Some(p) = x
                .precos
                .iter()
                .find(|p| p.grandeza == g && p.aliquota == "sem impostos")
            {
                println!("  {g} sem impostos: R$ {}", sa_cmed::reais(p.centavos));
            }
        }
    }
    let og = b.origem()?;
    println!(
        "Preço máximo regulado, não o valor pago pelo SUS. Lista obtida em {}.",
        og.obtido_em
    );
    Ok(())
}

/// Território: download com cortesia (ou importação manual) e gravação do módulo.
fn cmd_territorio(o: &Opcoes) -> Result<(), String> {
    use sa_download::territorio as ter;
    let base = o.banco.parent().map(Path::to_path_buf).unwrap_or_default();
    let pasta = base.join("territorio");
    match &o.origem {
        None => {
            println!(
                "Baixando municípios (IBGE) e regiões de saúde (Ministério da Saúde), uma página por vez..."
            );
            let http = sa_download::http::Http::novo(Cortesia::default());
            let cancelar = AtomicBool::new(false);
            ter::baixar(&http, &pasta, &cancelar, &mut |e| match e {
                Evento::NovaTentativa {
                    arquivo,
                    tentativa,
                    espera_s,
                    motivo,
                } => println!(
                    "  falha em {arquivo} ({motivo}); tentativa {tentativa} em {espera_s} s"
                ),
                Evento::Progresso { arquivo, feito, .. } => println!("  {arquivo}: {feito} itens"),
                _ => {}
            })
            .map_err(|e| e.to_string())?;
        }
        Some(origem) => {
            std::fs::create_dir_all(&pasta)
                .map_err(|e| format!("não foi possível criar {} ({e})", pasta.display()))?;
            ter::ler_pasta(origem).map_err(|e| e.to_string())?;
            for nome in [ter::ARQ_IBGE, ter::ARQ_DEMAS, ter::ARQ_ORIGEM] {
                let de = origem.join(nome);
                if de.exists() {
                    std::fs::copy(&de, pasta.join(nome))
                        .map_err(|e| format!("não foi possível copiar {} ({e})", de.display()))?;
                } else if nome == ter::ARQ_ORIGEM {
                    let _ = std::fs::remove_file(pasta.join(nome));
                }
            }
        }
    }
    let t = ter::ler_pasta(&pasta).map_err(|e| e.to_string())?;
    let conv = |x: &ter::OrigemArquivo| sa_packs::territorio::Origem {
        url: x.url.clone(),
        obtido_em: x.obtido_em.clone(),
        sha256: x.sha256.clone(),
    };
    let mut b = sa_packs::territorio::BancoTerritorio::abrir(&base.join("territorio.db"))
        .map_err(|e| e.to_string())?;
    let r = b
        .gravar(
            &t.ibge,
            &t.demas,
            &conv(&t.origem_ibge),
            &conv(&t.origem_demas),
        )
        .map_err(|e| e.to_string())?;
    println!(
        "Território gravado: {} municípios (IBGE), {} com região de saúde (Ministério da Saúde), {} UFs, {} regiões de saúde, {} macrorregiões.",
        r.municipios_ibge, r.municipios_saude, r.ufs, r.regioes_saude, r.macrorregioes_saude
    );
    if !r.sem_regiao_saude.is_empty() {
        println!("Sem região de saúde na fonte: {:?}", r.sem_regiao_saude);
    }
    if !r.sem_ibge.is_empty() {
        println!("No Ministério da Saúde e não no IBGE: {:?}", r.sem_ibge);
    }
    if !r.uf_divergente.is_empty() {
        println!("UF diferente entre as fontes: {:?}", r.uf_divergente);
    }
    println!(
        "Origem: IBGE {} ({}); Ministério da Saúde {} ({})",
        t.origem_ibge.url, t.origem_ibge.obtido_em, t.origem_demas.url, t.origem_demas.obtido_em
    );
    Ok(())
}

/// Consultas em JSON (mesmas funções usadas pela interface).
fn cmd_consulta(cmd: &str, o: &Opcoes) -> Result<(), String> {
    if !o.banco.exists() {
        return Err(format!(
            "banco não encontrado em {}. Carregue ZIPs com: sigtap-aberto-cli carregar <pasta>",
            o.banco.display()
        ));
    }
    let t_abrir = std::time::Instant::now();
    let q = sa_query::Consulta::abrir(&o.banco).map_err(|e| e.to_string())?;
    if std::env::var_os("SA_PERFIL").is_some() {
        eprintln!(
            "PERFIL abrir banco: {:.1} ms",
            t_abrir.elapsed().as_secs_f64() * 1000.0
        );
    }
    let comp = match o.competencia {
        Some(c) => c,
        None => q.mais_recente().map_err(|e| e.to_string())?,
    };
    let livre = o
        .livres
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    let exigir = |oque: &str| -> Result<(), String> {
        if livre.is_empty() {
            Err(format!("informe {oque}. Veja: sigtap-aberto-cli ajuda"))
        } else {
            Ok(())
        }
    };
    let json = match cmd {
        "ficha" => {
            exigir("o código do procedimento")?;
            match q.ficha(comp, &livre).map_err(|e| e.to_string())? {
                Some(f) => serde_json::to_string_pretty(&f),
                None => {
                    return Err(format!(
                        "o procedimento {livre} não existe na competência {comp}. Veja o histórico com: sigtap-aberto-cli historico {livre}"
                    ));
                }
            }
        }
        "simular" => {
            exigir("os procedimentos no formato CÓDIGO:QUANTIDADE (ex.: 0301010072:10)")?;
            let entradas = o
                .livres
                .iter()
                .map(|p| sa_query::simulador::ler_entrada(&p.to_string_lossy()))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(
                &q.simular_producao(comp, &entradas)
                    .map_err(|e| e.to_string())?,
            )
        }
        "buscar" => {
            exigir("o texto da busca")?;
            serde_json::to_string_pretty(&q.buscar(comp, &livre).map_err(|e| e.to_string())?)
        }
        "buscar-todos" => {
            exigir("o texto da busca")?;
            serde_json::to_string_pretty(&q.buscar_todos(comp, &livre).map_err(|e| e.to_string())?)
        }
        "buscar-pagina" | "buscar-exportar" => {
            exigir("o texto da busca")?;
            let filtros: sa_query::busca::Filtros = match &o.filtros {
                Some(j) => serde_json::from_str(j)
                    .map_err(|e| format!("--filtros não é um JSON válido: {e}"))?,
                None => sa_query::busca::Filtros::default(),
            };
            if cmd == "buscar-pagina" {
                serde_json::to_string_pretty(
                    &q.buscar_pagina(comp, &livre, &filtros, o.pagina)
                        .map_err(|e| e.to_string())?,
                )
            } else {
                serde_json::to_string_pretty(
                    &q.buscar_filtrado_todos(comp, &livre, &filtros)
                        .map_err(|e| e.to_string())?,
                )
            }
        }
        "arvore" => {
            let pai = if livre.is_empty() { None } else { Some(livre.as_str()) };
            serde_json::to_string_pretty(&q.arvore(comp, pai).map_err(|e| e.to_string())?)
        }
        "ligados" => {
            // ligados <tabela> <código> (ex.: ligados tb_cid T742)
            let partes: Vec<&str> = livre.split_whitespace().collect();
            if partes.len() < 2 {
                return Err("informe a tabela e o código. Ex.: ligados tb_cid T742".into());
            }
            serde_json::to_string_pretty(
                &q.procedimentos_ligados(comp, partes[0], &partes[1..])
                    .map_err(|e| e.to_string())?,
            )
        }
        "arvore-cid" => {
            let pai = if livre.is_empty() { None } else { Some(livre.as_str()) };
            serde_json::to_string_pretty(&q.arvore_cid(comp, pai).map_err(|e| e.to_string())?)
        }
        "historico" => {
            exigir("o código do procedimento")?;
            serde_json::to_string_pretty(&q.historico(&livre).map_err(|e| e.to_string())?)
        }
        _ => {
            let de = match o.de {
                Some(d) => d,
                None => {
                    let cs = q.competencias().map_err(|e| e.to_string())?;
                    let pos = cs
                        .iter()
                        .position(|c| c.competencia == comp.to_string())
                        .ok_or_else(|| format!("competência {comp} não carregada"))?;
                    if pos == 0 {
                        return Err(format!("não há competência carregada antes de {comp}; use --de"));
                    }
                    Competencia::de_texto(&cs[pos - 1].competencia).map_err(|e| e.to_string())?
                }
            };
            if livre.is_empty() {
                serde_json::to_string_pretty(
                    &q.o_que_mudou(de, comp, sa_query::mudancas::LIMITE_ITENS)
                        .map_err(|e| e.to_string())?,
                )
            } else {
                serde_json::to_string_pretty(
                    &q.o_que_mudou_tabela(
                        de,
                        comp,
                        &livre,
                        o.desde.unwrap_or(0),
                        sa_query::mudancas::LIMITE_ITENS,
                    )
                    .map_err(|e| e.to_string())?,
                )
            }
        }
    }
    .map_err(|e| format!("falha ao gerar JSON ({e})"))?;
    if std::env::var_os("SA_PERFIL").is_some() {
        eprintln!(
            "PERFIL {cmd} total desde abrir: {:.1} ms; saída {} bytes",
            t_abrir.elapsed().as_secs_f64() * 1000.0,
            json.len()
        );
    }
    println!("{json}");
    Ok(())
}

fn cmd_competencias(o: &Opcoes) -> Result<(), String> {
    let b = abrir_banco(o)?;
    let cs = b.competencias().map_err(|e| e.to_string())?;
    if cs.is_empty() {
        println!("Nenhuma competência carregada em {}.", o.banco.display());
    }
    for c in &cs {
        println!(
            "{}  {}  sha256 {}",
            c.competencia,
            c.arquivo,
            &c.sha256[..16]
        );
    }
    let (conteudos, intervalos) = b.contagens().map_err(|e| e.to_string())?;
    println!(
        "{} competências; {conteudos} conteúdos distintos; {intervalos} intervalos de vigência",
        cs.len()
    );
    Ok(())
}

fn cmd_carregar(o: &Opcoes) -> Result<(), String> {
    let zips = zips_em(&o.livres)?;
    let mut b = abrir_banco(o)?;
    let t0 = Instant::now();
    for (i, z) in zips.iter().enumerate() {
        let t = Instant::now();
        let r = b.carregar_zip(z).map_err(|e| e.to_string())?;
        println!(
            "[{}/{}] {} carregada: {} tabelas, {} registros{} ({:.1} s)",
            i + 1,
            zips.len(),
            r.competencia,
            r.tabelas,
            r.registros,
            if r.substituiu {
                ", substituiu a anterior"
            } else {
                ""
            },
            t.elapsed().as_secs_f64()
        );
    }
    println!(
        "Carga concluída em {:.1} s. Banco: {}",
        t0.elapsed().as_secs_f64(),
        o.banco.display()
    );
    Ok(())
}

fn cmd_remover(o: &Opcoes) -> Result<(), String> {
    let c = o.competencia.ok_or("informe --competencia AAAAMM")?;
    abrir_banco(o)?.remover(c).map_err(|e| e.to_string())?;
    println!("Competência {c} removida.");
    Ok(())
}

fn cmd_reconstruir(o: &Opcoes) -> Result<(), String> {
    let c = o.competencia.ok_or("informe --competencia AAAAMM")?;
    let saida = o.saida.clone().ok_or("informe --saida PASTA")?;
    std::fs::create_dir_all(&saida)
        .map_err(|e| format!("não foi possível criar {} ({e})", saida.display()))?;
    let b = abrir_banco(o)?;
    let tabelas = b.tabelas(c).map_err(|e| e.to_string())?;
    for t in &tabelas {
        let dados = b
            .exportar_tabela(c, t)
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let leiaute = b
            .exportar_leiaute(c, t)
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        std::fs::write(saida.join(format!("{t}.txt")), dados).map_err(|e| e.to_string())?;
        std::fs::write(saida.join(format!("{t}_layout.txt")), leiaute)
            .map_err(|e| e.to_string())?;
    }
    println!(
        "{} tabelas da competência {c} gravadas em {}",
        tabelas.len(),
        saida.display()
    );
    Ok(())
}

/// Conferência pré-envio de BPA, APAC, RAAS ou CIHA. Lê o arquivo só na máquina local.
/// SIGTAP, bancos de CNES e bancos de produção que a conferência cruza.
type ContextoDaConferencia = (
    Option<sa_query::Consulta>,
    Vec<sa_query::cnes::ConsultaCnes>,
    Vec<sa_query::producao::ConsultaProducao>,
);

fn contexto_da_conferencia(o: &Opcoes) -> Result<ContextoDaConferencia, String> {
    // Com o SIGTAP da competência do arquivo carregado, cruza com ele; sem, só confere o leiaute.
    // Se o banco padrão não existe mas --dados foi dado, procura dados\sigtap.db nessa pasta.
    let banco = banco_do_sigtap(o)?;
    let q = if banco.exists() {
        sa_query::Consulta::abrir(&banco).ok()
    } else {
        eprintln!(
            "Aviso: banco do SIGTAP não encontrado em {}. Informe --banco <sigtap.db> ou --dados <pasta com sigtap.db>; \
             sem ele o relatório só confere o leiaute (SIG-000).",
            o.banco.display()
        );
        None
    };
    // Bancos de CNES por UF (os mesmos da tela); sem nenhum, o relatório avisa com CNE-000.
    let pastas = sa_unidade::Pastas {
        dados: pasta_de_dados(o),
    };
    let cnes = sa_unidade::bancos_cnes_abertos(&pastas);
    let producao = sa_unidade::producao::bancos_producao_abertos(&pastas);
    Ok((q, cnes, producao))
}

fn cmd_conferir_remessa(o: &Opcoes) -> Result<(), String> {
    let (tipo, arquivo) = match o.livres.as_slice() {
        [t, a] => (t.to_string_lossy().to_lowercase(), a.clone()),
        _ => return Err("use: conferir-remessa bpa|apac|raas|ciha <arquivo>".into()),
    };
    let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo)
        .ok_or_else(|| format!("tipo \"{tipo}\" não reconhecido: use bpa, apac, raas ou ciha"))?;
    let dados = std::fs::read(&arquivo).map_err(|e| {
        format!(
            "não consegui ler {}: {e}. Confira o caminho do arquivo.",
            arquivo.display()
        )
    })?;
    let (q, cnes, producao) = contexto_da_conferencia(o)?;
    let rel = sa_query::conferencia::conferir_remessa_completa(
        q.as_ref(),
        &cnes,
        &producao,
        tipo,
        &dados,
    );
    let texto = if o.json { rel.json() } else { rel.texto() };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    if rel.sem_erros() {
        Ok(())
    } else {
        Err(format!(
            "{} erro(s) encontrado(s); veja o relatório.",
            rel.contar(sa_validate::Severidade::Erro)
        ))
    }
}

/// Arquivos de um pedido do lote: o próprio arquivo, ou os arquivos de uma pasta (sem descer
/// em subpastas), em ordem alfabética.
fn arquivos_do_lote(pedidos: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut v = Vec::new();
    for p in pedidos {
        if p.is_dir() {
            let mut da_pasta: Vec<PathBuf> = std::fs::read_dir(p)
                .map_err(|e| {
                    format!(
                        "não consegui ler a pasta {}: {e}. Confira o caminho.",
                        p.display()
                    )
                })?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|x| x.is_file())
                .collect();
            da_pasta.sort();
            v.extend(da_pasta);
        } else {
            v.push(p.clone());
        }
    }
    if v.is_empty() {
        return Err(
            "nenhum arquivo para conferir. Informe arquivos ou uma pasta com as remessas.".into(),
        );
    }
    Ok(v)
}

fn cmd_conferir_lote(o: &Opcoes) -> Result<(), String> {
    let (tipo, pedidos) = match o.livres.split_first() {
        Some((t, resto)) if !resto.is_empty() => (t.to_string_lossy().to_lowercase(), resto),
        _ => return Err("use: conferir-lote bpa|apac|raas|ciha <arquivo|pasta>...".into()),
    };
    let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo)
        .ok_or_else(|| format!("tipo \"{tipo}\" não reconhecido: use bpa, apac, raas ou ciha"))?;
    let arquivos = arquivos_do_lote(pedidos)?;
    // Banco do SIGTAP e CNES abertos uma vez só para o lote inteiro.
    let (q, cnes, producao) = contexto_da_conferencia(o)?;
    let mut lote = sa_validate::Lote::novo();
    for arq in &arquivos {
        let nome = arq
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match std::fs::read(arq) {
            Ok(dados) => {
                let rel = sa_query::conferencia::conferir_remessa_completa(
                    q.as_ref(),
                    &cnes,
                    &producao,
                    tipo,
                    &dados,
                );
                lote.juntar(&nome, Ok(&rel));
            }
            Err(e) => lote.juntar(
                &nome,
                Err(format!(
                    "não consegui ler o arquivo: {e}. Confira o caminho e a permissão."
                )),
            ),
        }
    }
    let texto = if o.json { lote.json() } else { lote.texto() };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    if lote.sem_erros() {
        Ok(())
    } else {
        let t = lote.totais();
        Err(format!(
            "{} arquivo(s) com erro e {} não lido(s); veja o resumo.",
            t.arquivos_com_erros, t.arquivos_nao_lidos
        ))
    }
}

fn cmd_impacto_remessa(o: &Opcoes) -> Result<(), String> {
    let (tipo, arquivo) = match o.livres.as_slice() {
        [t, a] => (t.to_string_lossy().to_lowercase(), a.clone()),
        _ => return Err("use: impacto-remessa bpa|apac <arquivo> [--competencia AAAAMM]".into()),
    };
    let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo)
        .ok_or_else(|| format!("tipo \"{tipo}\" não reconhecido: use bpa ou apac"))?;
    let dados = std::fs::read(&arquivo).map_err(|e| {
        format!(
            "não consegui ler {}: {e}. Confira o caminho do arquivo.",
            arquivo.display()
        )
    })?;
    let banco = banco_do_sigtap(o)?;
    if !banco.exists() {
        return Err(format!(
            "banco do SIGTAP não encontrado em {}. Informe --banco <sigtap.db> ou --dados <pasta com sigtap.db> e carregue a competência do arquivo e a de destino.",
            o.banco.display()
        ));
    }
    let q = sa_query::Consulta::abrir(&banco).map_err(|e| e.to_string())?;
    let r = q
        .impacto_da_remessa(tipo, &dados, o.competencia)
        .map_err(|e| e.to_string())?;
    let texto = if o.json { r.json() } else { r.texto() };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    Ok(())
}

fn cmd_comparar_remessas(o: &Opcoes) -> Result<(), String> {
    let (tipo, antes, depois) = match o.livres.as_slice() {
        [t, a, d] => (t.to_string_lossy().to_lowercase(), a.clone(), d.clone()),
        _ => return Err("use: comparar-remessas bpa|apac|raas|ciha <antes> <depois>".into()),
    };
    let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo)
        .ok_or_else(|| format!("tipo \"{tipo}\" não reconhecido: use bpa, apac, raas ou ciha"))?;
    let ler = |p: &Path| {
        std::fs::read(p).map_err(|e| {
            format!(
                "não consegui ler {}: {e}. Confira o caminho do arquivo.",
                p.display()
            )
        })
    };
    let (da, dd) = (ler(&antes)?, ler(&depois)?);
    let (q, cnes, producao) = contexto_da_conferencia(o)?;
    let cr = sa_query::conferencia::comparar_remessas(q.as_ref(), &cnes, &producao, tipo, &da, &dd);
    let (c, valor) = (cr.comparacao, cr.valor);
    let texto = if o.json {
        let mut v: serde_json::Value =
            serde_json::from_str(&c.json()).map_err(|e| e.to_string())?;
        if let (Some(d), Some(m)) = (&valor, v.as_object_mut()) {
            m.insert(
                "valor".into(),
                serde_json::to_value(d).map_err(|e| e.to_string())?,
            );
        }
        serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
    } else {
        match &valor {
            Some(d) => format!("{}\n{}", c.texto(), d.texto()),
            None => c.texto(),
        }
    };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    // Saída 0: sem erro novo e nenhum erro a mais; senão, aviso para a rotina.
    if c.novos
        .iter()
        .any(|d| d.severidade == sa_validate::Severidade::Erro)
    {
        Err("a correção criou erro novo; veja a comparação.".into())
    } else {
        Ok(())
    }
}

fn cmd_valorizar_remessa(o: &Opcoes) -> Result<(), String> {
    let (tipo, arquivo) = match o.livres.as_slice() {
        [t, a] => (t.to_string_lossy().to_lowercase(), a.clone()),
        _ => return Err("use: valorizar-remessa bpa|apac <arquivo>".into()),
    };
    let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo)
        .ok_or_else(|| format!("tipo \"{tipo}\" não reconhecido: use bpa ou apac"))?;
    let dados = std::fs::read(&arquivo).map_err(|e| {
        format!(
            "não consegui ler {}: {e}. Confira o caminho do arquivo.",
            arquivo.display()
        )
    })?;
    let banco = banco_do_sigtap(o)?;
    if !banco.exists() {
        return Err(format!(
            "banco do SIGTAP não encontrado em {}. Informe --banco <sigtap.db> ou --dados <pasta com sigtap.db> e carregue a competência do arquivo.",
            o.banco.display()
        ));
    }
    let q = sa_query::Consulta::abrir(&banco).map_err(|e| e.to_string())?;
    let v = q
        .valorizar_remessa(tipo, &dados)
        .map_err(|e| e.to_string())?;
    let texto = if o.texto_pedido {
        v.texto()
    } else {
        serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
    };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => println!("{}", texto.trim_end()),
    }
    Ok(())
}

fn ler_texto(p: &Path, o_que: &str) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| {
        format!(
            "não consegui ler {o_que} em {}: {e}. Confira o caminho.",
            p.display()
        )
    })
}

/// Aceita o xlsx oficial da TUSS 22 (só os termos vigentes) ou um CSV `codigo;termo`.
fn carregar_termos(p: &Path) -> Result<Vec<(String, String)>, String> {
    if p.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("xlsx"))
    {
        let t = sa_tuss::ler_tuss22_xlsx(p)?;
        return sa_tuss::ler_termos(&sa_tuss::termos_vigentes_csv(&t));
    }
    sa_tuss::ler_termos(&ler_texto(p, "os termos")?)
}

fn cmd_tuss_termos(o: &Opcoes) -> Result<(), String> {
    let [xlsx] = o.livres.as_slice() else {
        return Err(
            "use: tuss-termos <TUSS 22 ... .xlsx baixado da ANS> [--saida termos.csv]".into(),
        );
    };
    let t = sa_tuss::ler_tuss22_xlsx(xlsx)?;
    let mapa = sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?;
    let vig = t.iter().filter(|x| x.fim_vigencia.is_none()).count();
    println!(
        "TUSS 22: {} códigos, {vig} vigentes, {} vigentes sem par no mapa.",
        t.len(),
        sa_tuss::sem_par(&t, &mapa).len()
    );
    if let Some(p) = &o.saida {
        std::fs::write(p, sa_tuss::termos_vigentes_csv(&t))
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?;
        println!("Termos vigentes gravados em {}.", p.display());
    }
    Ok(())
}

/// Baixa a planilha da TUSS 20 do ZIP mais novo da ANS.
fn cmd_tuss_baixar_20(o: &Opcoes) -> Result<(), String> {
    let Some(saida) = &o.saida else {
        return Err("use: tuss-baixar-20 --saida tuss20.xlsx".into());
    };
    let parar = std::sync::atomic::AtomicBool::new(false);
    let b = sa_download::tuss::baixar_tuss20_mais_nova(&sa_tuss::hoje(), &parar)?;
    std::fs::write(saida, &b.bytes)
        .map_err(|e| format!("não consegui gravar {}: {e}", saida.display()))?;
    println!(
        "TUSS 20 gravada em {} ({} bytes), de {}.",
        saida.display(),
        b.bytes.len(),
        b.origem
    );
    Ok(())
}

/// Mede a ligação dos medicamentos do SIGTAP às apresentações da TUSS 20.
fn cmd_tuss_medicamentos(o: &Opcoes) -> Result<(), String> {
    let (xlsx, cmed) = match o.livres.as_slice() {
        [x] => (x, None),
        [x, c] => (x, Some(c)),
        _ => {
            return Err(
                "use: tuss-medicamentos <TUSS 20 ... .xlsx> [cmed.db ou CMED.csv] [--banco sigtap.db] [--saida ligacoes.csv]"
                    .into(),
            );
        }
    };
    let base = sa_tuss::medicamentos::ler_tuss20_xlsx(xlsx)?;
    let subst = match cmed {
        Some(c) if c.extension().is_some_and(|e| e == "db") => {
            sa_cmed::Banco::abrir(c)?.substancias_por_registro()?
        }
        Some(c) => {
            let itens = sa_cmed::ler(
                &std::fs::read(c)
                    .map_err(|e| format!("não foi possível ler {} ({e})", c.display()))?,
            )?;
            itens
                .into_iter()
                .filter(|i| i.registro.len() >= 9 && i.registro.bytes().all(|b| b.is_ascii_digit()))
                .fold(std::collections::HashMap::new(), |mut m, i| {
                    m.entry(i.registro).or_insert(i.substancia);
                    m
                })
        }
        None => Default::default(),
    };
    let procs = sa_tuss::procedimentos_vigentes(&o.banco)?;
    let prep = sa_tuss::medicamentos::preparar(&base, &subst);
    let r = sa_tuss::medicamentos::ligar_grupo06(&procs, &prep);
    let com = r.iter().filter(|x| !x.2.is_empty()).count();
    let codigos: usize = r.iter().map(|x| x.2.len()).sum();
    println!(
        "TUSS 20: {} apresentações ({} com a substância pela CMED). SIGTAP grupo 06: {} itens, {com} ligados ({codigos} apresentações), {} sem ligação.",
        base.len(),
        base.iter()
            .filter(|a| subst.contains_key(a.registro.trim()))
            .count(),
        r.len(),
        r.len() - com
    );
    if let Some(p) = &o.saida {
        let mut s = String::from("co_sigtap;nome;co_tuss;termo;apresentacao\n");
        for (c, n, l) in &r {
            if l.is_empty() {
                s.push_str(&format!("{c};{};;;\n", n.replace(';', ",")));
            }
            for &i in l {
                let a = &base[i];
                s.push_str(&format!(
                    "{c};{};{};{};{}\n",
                    n.replace(';', ","),
                    a.codigo,
                    a.termo.replace(';', ","),
                    a.apresentacao.replace(';', ",")
                ));
            }
        }
        std::fs::write(p, s).map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?;
        println!(
            "Ligações gravadas em {} (arquivo de trabalho; não vai ao repositório).",
            p.display()
        );
    }
    Ok(())
}

/// Revisão no terminal: mostra cada TUSS sem par com candidatos; número aceita, p pula, s sai.
fn cmd_tuss_revisar(o: &Opcoes) -> Result<(), String> {
    use std::io::{BufRead, Write};
    let [termos] = o.livres.as_slice() else {
        return Err(
            "use: tuss-revisar <TUSS 22.xlsx ou termos.csv> [--mapa M] [--banco sigtap.db]".into(),
        );
    };
    let termos = carregar_termos(termos)?;
    let mut mapa = sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?;
    let ix = sa_tuss::Indice::novo(&sa_tuss::procedimentos_vigentes(&o.banco)?);
    let pendentes: Vec<_> = {
        let ja: std::collections::HashSet<String> = mapa.iter().map(|p| p.tuss.clone()).collect();
        termos
            .into_iter()
            .filter(|(c, _)| !ja.contains(c))
            .collect()
    };
    println!(
        "{} código(s) TUSS sem par. Digite o número do candidato (ex.: 2, ou 2/3 para já informar o grau), p para pular, s para sair.",
        pendentes.len()
    );
    let stdin = std::io::stdin();
    let mut aceitos = 0usize;
    'cada: for (cod, termo) in &pendentes {
        let sub = sa_tuss::subgrupos_do_grupo(&mapa, cod, 6);
        let cands = ix.candidatos(termo, sub.as_ref(), o.quantos);
        println!("\nTUSS {cod}: {termo}");
        for (i, c) in cands.iter().enumerate() {
            println!("  {}) {} {} ({:.2})", i + 1, c.sigtap, c.nome, c.pontuacao);
        }
        loop {
            print!("> ");
            let _ = std::io::stdout().flush();
            let mut l = String::new();
            if stdin.lock().read_line(&mut l).map_err(|e| e.to_string())? == 0 {
                break 'cada;
            }
            let l = l.trim();
            match l {
                "" | "p" => break,
                "s" => break 'cada,
                _ => {
                    let (n, g) = match l.split_once('/') {
                        Some((a, b)) => (a, b.parse::<u8>().ok()),
                        None => (l, o.grau),
                    };
                    let Some(c) = n
                        .parse::<usize>()
                        .ok()
                        .and_then(|n| n.checked_sub(1))
                        .and_then(|i| cands.get(i))
                    else {
                        println!("Não entendi. Digite o número de um candidato, p ou s.");
                        continue;
                    };
                    if g.is_some_and(|g| !(1..=5).contains(&g)) {
                        println!("O grau vai de 1 a 5.");
                        continue;
                    }
                    let par = sa_tuss::Par {
                        tuss: cod.clone(),
                        sigtap: c.sigtap.clone(),
                        grau: g,
                        origem: "revisao-manual".into(),
                        data: sa_tuss::hoje(),
                    };
                    mapa.push(par.clone());
                    gravar_mapa(&o.mapa, &mapa)?;
                    println!("Gravado: {}", par.linha());
                    aceitos += 1;
                    break;
                }
            }
        }
    }
    println!("\n{aceitos} par(es) gravado(s) em {}.", o.mapa.display());
    Ok(())
}

fn gravar_mapa(caminho: &Path, m: &[sa_tuss::Par]) -> Result<(), String> {
    let mut t = String::from(sa_tuss::CABECALHO);
    t.push('\n');
    for p in m {
        t.push_str(&p.linha());
        t.push('\n');
    }
    sa_tuss::ler_mapa(&t)?; // não grava mapa inválido
    std::fs::write(caminho, t)
        .map_err(|e| format!("não consegui gravar {}: {e}", caminho.display()))
}

fn cmd_tuss_mapa(o: &Opcoes) -> Result<(), String> {
    let m = sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?;
    let (pares, tuss, sigtap, sem_grau) = sa_tuss::resumo(&m);
    println!(
        "Mapa conferido: {pares} pares, {tuss} códigos TUSS, {sigtap} códigos SIGTAP, {sem_grau} sem grau de equivalência."
    );
    Ok(())
}

fn cmd_tuss_candidatos(o: &Opcoes) -> Result<(), String> {
    let [termos] = o.livres.as_slice() else {
        return Err(
            "use: tuss-candidatos <termos.csv> (linhas \"codigo;termo\", da TUSS baixada)".into(),
        );
    };
    let termos = carregar_termos(termos)?;
    let mapa = sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?;
    let procs = sa_tuss::procedimentos_vigentes(&o.banco)?;
    let ix = sa_tuss::Indice::novo(&procs);
    let ja: std::collections::HashSet<&str> = mapa.iter().map(|p| p.tuss.as_str()).collect();
    let mut saida = String::from("co_tuss;termo_tuss;co_sigtap;nome_sigtap;pontuacao\n");
    let mut sem_par = 0usize;
    for (cod, termo) in termos.iter().filter(|(c, _)| !ja.contains(c.as_str())) {
        sem_par += 1;
        let sub = sa_tuss::subgrupos_do_grupo(&mapa, cod, 6);
        for c in ix.candidatos(termo, sub.as_ref(), o.quantos) {
            saida.push_str(&format!(
                "{cod};{termo};{};{};{:.3}\n",
                c.sigtap, c.nome, c.pontuacao
            ));
        }
    }
    match &o.saida {
        Some(p) => std::fs::write(p, &saida)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{saida}"),
    }
    eprintln!(
        "{sem_par} código(s) TUSS sem par no mapa; as sugestões são só ponto de partida, confirme cada uma com tuss-aceitar."
    );
    Ok(())
}

fn cmd_tuss_aceitar(o: &Opcoes) -> Result<(), String> {
    let [t, s] = o.livres.as_slice() else {
        return Err("use: tuss-aceitar <código TUSS de 8 dígitos> <código SIGTAP de 10 dígitos> [--grau 1-5]".into());
    };
    let texto = ler_texto(&o.mapa, "o mapa")?;
    let mut m = sa_tuss::ler_mapa(&texto)?;
    let novo = sa_tuss::Par {
        tuss: t.to_string_lossy().into_owned(),
        sigtap: s.to_string_lossy().into_owned(),
        grau: o.grau,
        origem: "revisao-manual".into(),
        data: sa_tuss::hoje(),
    };
    m.push(novo.clone());
    // revalida o mapa inteiro com o par novo antes de gravar
    let mut completo = String::from(sa_tuss::CABECALHO);
    completo.push('\n');
    for p in &m {
        completo.push_str(&p.linha());
        completo.push('\n');
    }
    sa_tuss::ler_mapa(&completo)?;
    std::fs::write(&o.mapa, completo)
        .map_err(|e| format!("não consegui gravar {}: {e}", o.mapa.display()))?;
    println!("Par gravado: {}", novo.linha());
    Ok(())
}

fn cmd_tuss_votos_exportar(o: &Opcoes) -> Result<(), String> {
    let mapa = sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?;
    let catalogo = sa_tuss::ler_mapa(sa_tuss::ligacoes::MAPA_EMBUTIDO)?;
    let arq_chave = o
        .mapa
        .parent()
        .unwrap_or(Path::new("."))
        .join("chave-anonima.txt");
    let chave = match std::fs::read_to_string(&arq_chave) {
        Ok(c) if sa_tuss::votos::chave_valida(c.trim()) => c.trim().to_string(),
        _ => {
            let c = sa_tuss::votos::nova_chave()?;
            std::fs::write(&arq_chave, &c)
                .map_err(|e| format!("não consegui gravar {}: {e}", arq_chave.display()))?;
            c
        }
    };
    let texto = sa_tuss::votos::exportar(&mapa, &[], &catalogo, &chave, &sa_tuss::hoje())?;
    let n = texto.lines().count() - 1;
    match &o.saida {
        Some(p) => std::fs::write(p, texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    eprintln!("{n} voto(s). Códigos marcados \"sem equivalente\" ainda não entram no arquivo.");
    Ok(())
}

fn consenso_dos_votos(o: &Opcoes) -> Result<Vec<sa_tuss::consenso::Resultado>, String> {
    if o.livres.is_empty() {
        return Err("use: tuss-consenso <votos.csv>... [--saida consenso.csv]".into());
    }
    let mut arquivos = Vec::new();
    for p in &o.livres {
        arquivos.push(
            sa_tuss::votos::ler_votos(&ler_texto(p, "os votos")?)
                .map_err(|e| format!("{}: {e}", p.display()))?,
        );
    }
    let catalogo = sa_tuss::ler_mapa(sa_tuss::ligacoes::MAPA_EMBUTIDO)?;
    let atual = sa_tuss::votos::catalogo_atual(&catalogo);
    Ok(sa_tuss::consenso::calcular(
        &sa_tuss::votos::para_consenso(&arquivos),
        &atual,
    ))
}

/// Baixa os votos acumulados no serviço (só o mantenedor, com o token) e confere o arquivo antes de gravar.
fn cmd_tuss_votos_baixar(o: &Opcoes) -> Result<(), String> {
    let base = o
        .livres
        .first()
        .and_then(|p| p.to_str())
        .ok_or("use: tuss-votos-baixar <https://endereço-do-serviço> --saida votos.csv")?;
    let saida = o.saida.as_ref().ok_or("informe --saida votos.csv")?;
    let token = std::env::var("SA_TOKEN_EXPORTAR")
        .map_err(|_| "defina a variável SA_TOKEN_EXPORTAR com o token de exportação".to_string())?;
    let base = base.trim_end_matches('/');
    if !base.starts_with("https://") && !base.starts_with("http://127.0.0.1") {
        return Err("o endereço do serviço deve começar com https://".into());
    }
    let http = sa_download::http::Http::novo(sa_download::cortesia::Cortesia::default());
    let mut texto = String::from("co_tuss;co_sigtap;voto;dia;chave\n");
    let mut depois = String::new();
    loop {
        let url = if depois.is_empty() {
            format!("{base}/v1/exportar")
        } else {
            format!("{base}/v1/exportar?depois={depois}")
        };
        let (corpo, proximo) = http.obter_com_token(&url, &token)?;
        let pagina = String::from_utf8(corpo).map_err(|_| "resposta fora do padrão".to_string())?;
        texto.extend(pagina.lines().skip(1).map(|l| format!("{l}\n")));
        if proximo.is_empty() {
            break;
        }
        depois = proximo;
    }
    let votos = sa_tuss::votos::ler_votos(&texto)?;
    std::fs::write(saida, &texto)
        .map_err(|e| format!("não consegui gravar {}: {e}", saida.display()))?;
    println!("{} voto(s) gravado(s) em {}.", votos.len(), saida.display());
    Ok(())
}

fn cmd_tuss_consenso(o: &Opcoes) -> Result<(), String> {
    let r = consenso_dos_votos(o)?;
    use sa_tuss::consenso::Estado;
    let conta = |e: Estado| r.iter().filter(|x| x.estado == e).count();
    println!(
        "{} confirmado(s), {} mudança(s) da comunidade, {} divergente(s) da ANS, {} com poucos votos, {} em conflito.",
        conta(Estado::Confirmado),
        conta(Estado::Comunidade),
        conta(Estado::DivergenteAns),
        conta(Estado::PoucosVotos),
        conta(Estado::Conflito),
    );
    for x in r.iter().filter(|x| x.estado == Estado::DivergenteAns) {
        println!(
            "Divergente da ANS: TUSS {} -> {} ({} usuários, limite {:.2}). Revise antes de publicar.",
            x.tuss,
            x.sigtap.as_deref().unwrap_or("-"),
            x.usuarios,
            x.limite_inferior
        );
    }
    let texto = sa_tuss::votos::texto_consenso(&r);
    match &o.saida {
        Some(p) => std::fs::write(p, texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    Ok(())
}

/// Confere que o caminho não está dentro de um repositório git (chave privada nunca vai ao repositório).
fn fora_de_repositorio(p: &Path) -> Result<(), String> {
    let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if abs.ancestors().any(|a| a.join(".git").exists()) {
        return Err(format!(
            "{} está dentro de um repositório git. Guarde a chave privada fora dele.",
            p.display()
        ));
    }
    Ok(())
}

/// Senha da chave privada: variável SA_SENHA_CHAVE (automação) ou digitada sem aparecer na tela.
fn senha_atual() -> Result<String, String> {
    if let Ok(s) = std::env::var("SA_SENHA_CHAVE") {
        return Ok(s);
    }
    rpassword::prompt_password("Senha da chave: ")
        .map_err(|e| format!("não consegui ler a senha: {e}"))
}

fn senha_nova() -> Result<String, String> {
    if let Ok(s) = std::env::var("SA_SENHA_CHAVE") {
        return Ok(s);
    }
    let a = rpassword::prompt_password(format!(
        "Escolha a senha das chaves (mínimo {} caracteres): ",
        sa_tuss::assinatura::SENHA_MINIMA
    ))
    .map_err(|e| format!("não consegui ler a senha: {e}"))?;
    let b = rpassword::prompt_password("Repita a senha: ")
        .map_err(|e| format!("não consegui ler a senha: {e}"))?;
    if a != b {
        return Err("As senhas não são iguais. Rode o comando de novo.".into());
    }
    Ok(a)
}

fn cmd_consenso_gerar_chaves(o: &Opcoes) -> Result<(), String> {
    let pasta = o
        .saida
        .clone()
        .ok_or("informe --saida PASTA (fora do repositório)")?;
    std::fs::create_dir_all(&pasta)
        .map_err(|e| format!("não consegui criar {}: {e}", pasta.display()))?;
    fora_de_repositorio(&pasta)?;
    let senha = senha_nova()?;
    let mut publicas = String::new();
    for nome in ["atual", "reserva"] {
        let arq = pasta.join(format!("{nome}.privada"));
        if arq.exists() {
            return Err(format!(
                "{} já existe; não sobrescrevo uma chave.",
                arq.display()
            ));
        }
        let (privada, publica) = sa_tuss::assinatura::gerar_par()?;
        let protegida = sa_tuss::assinatura::proteger(&privada, &senha)?;
        std::fs::write(&arq, protegida)
            .map_err(|e| format!("não consegui gravar {}: {e}", arq.display()))?;
        publicas.push_str(&format!("{publica}  # {nome}\n"));
    }
    println!(
        "Chaves privadas gravadas em {}. Faça cópia fora deste computador e nunca as envie a ninguém.",
        pasta.display()
    );
    println!("Cole em catalogo/chaves_consenso.txt (atual primeiro, reserva depois):\n{publicas}");
    Ok(())
}

fn cmd_tuss_consenso_assinar(o: &Opcoes) -> Result<(), String> {
    let (Some(chave), Some(serie), Some(saida)) = (&o.chave_privada, o.serie, &o.saida) else {
        return Err("informe --chave-privada ARQ, --serie N e --saida consenso.csv".into());
    };
    let r = consenso_dos_votos(o)?;
    let diverge: Vec<_> = r
        .iter()
        .filter(|x| x.estado == sa_tuss::consenso::Estado::DivergenteAns)
        .collect();
    if !diverge.is_empty() && !o.aceitar_ans {
        for x in &diverge {
            println!(
                "Divergente da ANS: TUSS {} -> {}",
                x.tuss,
                x.sigtap.as_deref().unwrap_or("-")
            );
        }
        return Err(format!(
            "{} divergência(s) da ANS. Revise com tuss-consenso e assine com --aceitar-divergencia-ans.",
            diverge.len()
        ));
    }
    let privada =
        sa_tuss::assinatura::abrir(&ler_texto(chave, "a chave privada")?, &senha_atual()?)?;
    let assinado = sa_tuss::assinatura::assinar(
        &privada,
        o.indice_chave,
        serie,
        &sa_tuss::votos::texto_consenso(&r),
    )?;
    std::fs::write(saida, assinado)
        .map_err(|e| format!("não consegui gravar {}: {e}", saida.display()))?;
    println!("Consenso assinado (série {serie}) em {}.", saida.display());
    Ok(())
}

/// Ligações TUSS × SIGTAP dos procedimentos citados no XML. Mapa: o de `--mapa` ou o embutido;
/// nomes do SIGTAP: do banco, se já carregado (sem ele, só os códigos).
fn ligacoes_tuss(o: &Opcoes, dados: &[u8]) -> Result<Vec<sa_tuss::ligacoes::Ligacao>, String> {
    let mapa = if o.mapa_dado {
        sa_tuss::ler_mapa(&ler_texto(&o.mapa, "o mapa")?)?
    } else {
        sa_tuss::ler_mapa(sa_tuss::ligacoes::MAPA_EMBUTIDO)?
    };
    let codigos: Vec<(String, usize)> = sa_tiss::codigos_tuss(dados)
        .into_iter()
        .map(|c| (c.codigo, c.citacoes))
        .collect();
    let nomes: std::collections::HashMap<String, String> = if o.banco.exists()
        && sa_tuss::tem_procedimentos(&o.banco).unwrap_or(false)
    {
        sa_tuss::procedimentos_vigentes(&o.banco)?
            .into_iter()
            .collect()
    } else {
        eprintln!(
            "Aviso: SIGTAP não carregado em {}; as ligações saem só com os códigos. Carregue o SIGTAP (comando carregar) para ver os nomes.",
            o.banco.display()
        );
        Default::default()
    };
    Ok(sa_tuss::ligacoes::ligar(&codigos, &mapa, &[], &nomes))
}

fn cmd_conferir_tiss(o: &Opcoes) -> Result<(), String> {
    let arquivo = match o.livres.as_slice() {
        [a] => a.clone(),
        _ => return Err("use: conferir-tiss <arquivo.xml> [--xsd tissV4_03_00.xsd]".into()),
    };
    let dados = std::fs::read(&arquivo).map_err(|e| {
        format!(
            "não consegui ler {}: {e}. Confira o caminho do arquivo.",
            arquivo.display()
        )
    })?;
    let esquemas = match &o.xsd {
        Some(p) => Some(sa_tiss::Esquemas::carregar(p).map_err(|e| e.to_string())?),
        None => None,
    };
    let rel = sa_tiss::conferir_xml(&dados, esquemas.as_ref());
    let mut texto = if o.json { rel.json() } else { rel.texto() };
    if !o.json || o.saida_ligacoes.is_some() {
        let ligacoes = ligacoes_tuss(o, &dados)?;
        if !o.json {
            texto.push('\n');
            texto.push_str(&sa_tuss::ligacoes::texto(&ligacoes));
        }
        if let Some(p) = &o.saida_ligacoes {
            std::fs::write(p, sa_tuss::ligacoes::csv(&ligacoes))
                .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?;
        }
    }
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    if rel.sem_erros() {
        Ok(())
    } else {
        Err(format!(
            "{} erro(s) encontrado(s); veja o relatório.",
            rel.contar(sa_validate::Severidade::Erro)
        ))
    }
}

/// Lê o arquivo de vigilância (.dbc ou .dbf) e devolve o tipo do manifesto, o cubo e o SHA-256 do arquivo.
fn agregar_vigilancia(
    o: &Opcoes,
    uso: &str,
) -> Result<
    (
        sa_sources::vigilancia::Tipo,
        sa_sources::vigilancia::Cubo,
        String,
        String,
    ),
    String,
> {
    let arquivo = match o.livres.as_slice() {
        [a] => a.clone(),
        _ => return Err(format!("use: {uso}")),
    };
    let sistema = o
        .sistema
        .clone()
        .ok_or("informe --sistema sim ou --sistema sinasc")?;
    let manifesto = sa_sources::vigilancia::Manifesto::embutido()?;
    let tipo = manifesto
        .tipo(&sistema)
        .ok_or_else(|| format!("sistema \"{sistema}\" desconhecido: use sim ou sinasc"))?
        .clone();
    let bytes = std::fs::read(&arquivo).map_err(|e| {
        format!(
            "não consegui ler {}: {e}. Confira o caminho do arquivo.",
            arquivo.display()
        )
    })?;
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let dbf = if arquivo
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dbf"))
    {
        bytes
    } else {
        sa_sources::dbc::para_dbf(&bytes, 2 << 30).map_err(|e| e.to_string())?
    };
    let cubo = sa_sources::vigilancia::agregar(&dbf, &tipo)?;
    let nome = arquivo
        .file_name()
        .map_or_else(|| "arquivo".into(), |n| n.to_string_lossy().into_owned());
    Ok((tipo, cubo, sha, nome))
}

fn cmd_vigilancia_resumir(o: &Opcoes) -> Result<(), String> {
    let (tipo, cubo, _, _) = agregar_vigilancia(
        o,
        "vigilancia-resumir <arquivo.dbc|.dbf> --sistema sim|sinasc [--saida RESUMO.tsv]",
    )?;
    let texto = cubo.texto(&tipo);
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
        None => print!("{texto}"),
    }
    Ok(())
}

fn banco_de_vigilancia(o: &Opcoes) -> Result<sa_packs::vigilancia::BancoVigilancia, String> {
    let pasta = pasta_de_dados(o).join("vigilancia");
    std::fs::create_dir_all(&pasta)
        .map_err(|e| format!("não consegui criar {}: {e}", pasta.display()))?;
    sa_packs::vigilancia::BancoVigilancia::abrir(&pasta.join("vigilancia.db"))
        .map_err(|e| e.to_string())
}

fn cmd_vigilancia_importar(o: &Opcoes) -> Result<(), String> {
    let (tipo, cubo, sha, nome) = agregar_vigilancia(
        o,
        "vigilancia-importar <arquivo.dbc|.dbf> --sistema sim|sinasc [--dados PASTA]",
    )?;
    let mut banco = banco_de_vigilancia(o)?;
    let r = banco
        .importar(&tipo.codigo, &nome, &sha, &cubo)
        .map_err(|e| e.to_string())?;
    println!(
        "{} {}: {} registros lidos; {} guardados em {} células (mês, município, dimensões); {} omitidos por células com menos de {} registros; {} sem data ou município válidos. Só contagens são gravadas.",
        r.sistema.to_uppercase(),
        r.origem,
        r.registros,
        r.guardados,
        r.celulas,
        r.registros_omitidos,
        sa_sources::vigilancia::PISO,
        r.sem_data_ou_municipio
    );
    Ok(())
}

fn cmd_vigilancia_cruzar_partos(o: &Opcoes) -> Result<(), String> {
    let uso = "vigilancia-cruzar-partos <UF> --procedimentos P1,P2,... --de AAAAMM --competencia AAAAMM [--dados PASTA]";
    let uf = match o.livres.as_slice() {
        [u] => u.to_string_lossy().to_uppercase(),
        _ => return Err(format!("use: {uso}")),
    };
    let (Some(de), Some(ate), Some(procs)) = (o.de, o.competencia, o.procedimentos.as_deref())
    else {
        return Err(format!("use: {uso}"));
    };
    let procs: Vec<String> = procs
        .split(',')
        .map(|p| p.trim().replace(['.', '-'], ""))
        .filter(|p| !p.is_empty())
        .collect();
    if procs
        .iter()
        .any(|p| p.len() != 10 || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(
            "--procedimentos espera códigos SIGTAP de 10 dígitos, separados por vírgula".into(),
        );
    }
    let pastas = sa_unidade::Pastas {
        dados: pasta_de_dados(o),
    };
    let producao = sa_unidade::producao::banco_producao(&pastas, &uf);
    let banco = banco_de_vigilancia(o)?;
    let (de, ate) = (de.to_string(), ate.to_string());
    let linhas = banco
        .cruzar_partos(&producao, &procs, &de, &ate)
        .map_err(|e| e.to_string())?;
    println!(
        "# Fonte: Ministério da Saúde/DATASUS (SINASC e SIH). Apoio exploratório, não conclusivo: SINASC conta por data do nascimento, SIH por competência de processamento; AIH não é nascido; células com menos de {} nascidos não entram no SINASC.",
        sa_sources::vigilancia::PISO
    );
    println!("cnes\tnascidos_sinasc\taih_parto_sih\tdiferenca");
    let (mut tn, mut ta) = (0u64, 0u64);
    for l in &linhas {
        tn += l.nascidos;
        ta += l.aih_parto;
        println!(
            "{}\t{}\t{}\t{}",
            l.cnes,
            l.nascidos,
            l.aih_parto,
            l.aih_parto as i64 - l.nascidos as i64
        );
    }
    println!("# total\t{tn}\t{ta}\t{}", ta as i64 - tn as i64);
    Ok(())
}

fn cmd_vigilancia_cruzar_cid(o: &Opcoes) -> Result<(), String> {
    let (Some(de), Some(ate)) = (o.de, o.competencia) else {
        return Err(
            "use: vigilancia-cruzar-cid --de AAAAMM --competencia AAAAMM [--dados PASTA]".into(),
        );
    };
    let banco = banco_de_vigilancia(o)?;
    let obitos = banco
        .obitos_por_categoria(&de.to_string(), &ate.to_string())
        .map_err(|e| e.to_string())?;
    let q = sa_query::Consulta::abrir(&o.banco).map_err(|e| e.to_string())?;
    let mut procs: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    for letra in q.arvore_cid(ate, None).map_err(|e| e.to_string())? {
        for cat in q
            .arvore_cid(ate, Some(&letra.codigo))
            .map_err(|e| e.to_string())?
        {
            procs.insert(cat.codigo, cat.procedimentos);
        }
    }
    println!(
        "# Fonte: Ministério da Saúde/DATASUS (SIM e SIGTAP). Apoio exploratório, não conclusivo: causa básica do óbito não é o CID do procedimento; categorias com menos de {} óbitos por município e sexo não entram.",
        sa_sources::vigilancia::PISO
    );
    println!("cid\tobitos\tprocedimentos_sigtap");
    for (cid, n) in obitos {
        println!("{cid}\t{n}\t{}", procs.get(&cid).copied().unwrap_or(0));
    }
    Ok(())
}

fn cmd_vigilancia_totais(o: &Opcoes) -> Result<(), String> {
    let banco = banco_de_vigilancia(o)?;
    let sistemas: Vec<String> = match &o.sistema {
        Some(s) => vec![s.to_lowercase()],
        None => vec!["sim".into(), "sinasc".into()],
    };
    println!(
        "# Fonte: Ministério da Saúde/DATASUS. Elaborado a partir de dados do DATASUS; não é dado oficial. Células com menos de {} registros não entram.",
        sa_sources::vigilancia::PISO
    );
    for s in sistemas {
        for (comp, n) in banco
            .totais_por_competencia(&s)
            .map_err(|e| e.to_string())?
        {
            println!("{s}\t{comp}\t{n}");
        }
    }
    Ok(())
}

/// JSON do comando `conferir` (esquema `sigtap-aberto/reconstrucao/1`): só contagens e nomes de
/// tabela do SIGTAP com a competência; nenhum dado de paciente.
fn json_reconstrucao(
    identicos: usize,
    bytes: usize,
    zips: usize,
    segundos: f64,
    diferentes: &[(String, String)],
) -> String {
    let v = serde_json::json!({
        "esquema": "sigtap-aberto/reconstrucao/1",
        "zips": zips,
        "identicos": identicos,
        "bytes_identicos": bytes,
        "diferentes": diferentes.len(),
        "sem_diferencas": diferentes.is_empty(),
        "segundos": (segundos * 10.0).round() / 10.0,
        "tabelas_diferentes": diferentes
            .iter()
            .map(|(t, c)| serde_json::json!({"tabela": t, "competencia": c}))
            .collect::<Vec<_>>(),
    });
    let mut t = serde_json::to_string_pretty(&v).unwrap_or_default();
    t.push('\n');
    t
}

fn cmd_conferir(o: &Opcoes) -> Result<(), String> {
    let zips = zips_em(&o.livres)?;
    let b = abrir_banco(o)?;
    let (mut ok, mut dif, mut bytes) = (0usize, 0usize, 0usize);
    let mut diferentes: Vec<(String, String)> = Vec::new();
    let t0 = Instant::now();
    for z in &zips {
        let mut zip = ZipSigtap::abrir(z).map_err(|e| e.to_string())?;
        let c = zip.nome.competencia;
        for t in zip.tabelas() {
            let original = zip.ler_tabela(&t).map_err(|e| e.to_string())?;
            let rec = b
                .exportar_tabela(c, &t.to_ascii_lowercase())
                .map_err(|e| e.to_string())?;
            let igual = rec
                .as_ref()
                .is_some_and(|r| Sha256::digest(r) == Sha256::digest(&original.dados));
            if igual {
                ok += 1;
                bytes += original.dados.len();
            } else {
                dif += 1;
                if !o.json {
                    println!("DIFERENTE: {t} em {c}");
                }
                diferentes.push((t.to_string(), c.to_string()));
            }
        }
    }
    if o.json {
        let texto = json_reconstrucao(
            ok,
            bytes,
            zips.len(),
            t0.elapsed().as_secs_f64(),
            &diferentes,
        );
        match &o.saida {
            Some(p) => std::fs::write(p, &texto)
                .map_err(|e| format!("não consegui gravar {}: {e}", p.display()))?,
            None => print!("{texto}"),
        }
    } else {
        println!(
            "Conferência: {ok} arquivos idênticos byte a byte ({:.1} MB), {dif} diferentes, {} ZIPs, {:.1} s",
            bytes as f64 / 1e6,
            zips.len(),
            t0.elapsed().as_secs_f64()
        );
    }
    if dif > 0 {
        Err(format!("{dif} arquivos diferentes"))
    } else {
        Ok(())
    }
}

/// Alertas por rotina (P95): confere as pastas de remessas e o painel e avisa só o que é novo.
fn cmd_rotina(o: &Opcoes) -> Result<(), String> {
    use sa_unidade as un;
    let dados = pasta_de_dados(o);
    let pasta_rotina = dados.join("rotina");
    std::fs::create_dir_all(&pasta_rotina).map_err(|e| {
        format!(
            "não consegui criar {}: {e}. Confira a pasta de dados e a permissão de escrita.",
            pasta_rotina.display()
        )
    })?;
    let estado_arq = pasta_rotina.join("estado.json");
    let anterior = rotina::Estado::ler(std::fs::read_to_string(&estado_arq).ok().as_deref());
    let mut avisos = Vec::new();
    let mut valores: Vec<rotina::ValorArquivo> = Vec::new();
    let mut notas = Vec::new();

    // Banco do SIGTAP e CNES, uma vez só; sem eles a conferência só olha o leiaute.
    let banco = banco_do_sigtap(o)?;
    let q = if banco.exists() {
        sa_query::Consulta::abrir(&banco).ok()
    } else {
        None
    };
    if q.is_none() {
        notas.push(format!("SIGTAP não encontrado em {}: as remessas só conferem o leiaute e o painel não foi lido. Informe --banco ou --dados.", banco.display()));
    }
    let pastas = un::Pastas {
        dados: dados.clone(),
    };

    // 1) Painel da unidade ativa.
    if let Some(q) = &q {
        match q.mais_recente().map_err(|e| e.to_string()).and_then(|c| {
            un::faturamento::painel_do_faturista(&pastas, q, o.competencia.unwrap_or(c))
        }) {
            Ok(v) if v["disponivel"] == serde_json::json!(false) => notas.push(format!(
                "Painel não lido: {}",
                v["mensagem"]
                    .as_str()
                    .unwrap_or("sem unidade ou sem produção carregada.")
            )),
            Ok(v) => avisos.extend(rotina::avisos_do_painel(&v)),
            Err(e) => notas.push(format!("Painel não lido: {e}")),
        }
    }

    // 2) Pastas de remessas.
    let cnes = un::bancos_cnes_abertos(&pastas);
    let producao = un::producao::bancos_producao_abertos(&pastas);
    for pedido in &o.remessas {
        let (tipo_txt, pasta) = rotina::separar_pedido(pedido)?;
        let tipo = sa_query::conferencia::TipoRemessa::de_texto(&tipo_txt.to_lowercase())
            .ok_or_else(|| {
                format!("tipo \"{tipo_txt}\" não reconhecido: use bpa, apac, raas ou ciha")
            })?;
        let mut arquivos: Vec<PathBuf> = std::fs::read_dir(pasta)
            .map_err(|e| format!("não consegui ler a pasta {pasta}: {e}. Confira o caminho."))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file())
            .collect();
        arquivos.sort();
        if arquivos.is_empty() {
            notas.push(format!("Pasta {pasta} sem arquivos."));
        }
        for arq in arquivos {
            let nome = arq
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            match std::fs::read(&arq) {
                Ok(dados_arq) => {
                    let rel = sa_query::conferencia::conferir_remessa_completa(
                        q.as_ref(),
                        &cnes,
                        &producao,
                        tipo,
                        &dados_arq,
                    );
                    avisos.extend(rotina::avisos_da_remessa(&nome, &rel));
                    // P103: valor SIGTAP da produção (só BPA e APAC, com a competência carregada).
                    if let Some(q) = q.as_ref()
                        && matches!(
                            tipo,
                            sa_query::conferencia::TipoRemessa::Bpa
                                | sa_query::conferencia::TipoRemessa::Apac
                        )
                        && let Ok(v) = q.valorizar_remessa(tipo, &dados_arq)
                    {
                        let nao_verificadas = v.apac_nao_verificadas();
                        valores.push(rotina::ValorArquivo {
                            arquivo: nome.clone(),
                            tipo: v.tipo,
                            competencia: v.simulacao.competencia,
                            total_ambulatorial: v.simulacao.total_ambulatorial,
                            total_hospitalar: v.simulacao.total_hospitalar,
                            linhas_ignoradas: v.linhas_ignoradas,
                            apac_nao_verificadas: nao_verificadas,
                        });
                    }
                }
                Err(e) => notas.push(format!("Não li {nome}: {e}.")),
            }
        }
    }

    let mut r = rotina::comparar(&anterior, avisos, notas);
    r.valores = valores;
    let escrever = |arq: PathBuf, txt: &str| {
        std::fs::write(&arq, txt).map_err(|e| format!("não consegui gravar {}: {e}", arq.display()))
    };
    escrever(pasta_rotina.join("ultima.json"), &r.json())?;
    escrever(pasta_rotina.join("ALERTAS.txt"), &r.texto())?;
    escrever(estado_arq, &rotina::Estado::json(&r.chaves()))?;
    let saida = if o.json { r.json() } else { r.texto() };
    match &o.saida {
        Some(p) => escrever(p.clone(), &saida)?,
        None => print!("{saida}"),
    }
    if !r.novos.is_empty() {
        std::process::exit(2);
    }
    Ok(())
}

fn cmd_regras(o: &Opcoes) -> Result<(), String> {
    let texto = if o.json {
        serde_json::to_string_pretty(sa_validate::regras::CATALOGO)
            .map_err(|e| format!("não consegui montar o JSON das regras: {e}"))?
            + "\n"
    } else {
        sa_validate::regras::catalogo_em_markdown()
    };
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}. Confira a pasta.", p.display())),
        None => {
            print!("{texto}");
            Ok(())
        }
    }
}

fn cmd_diagnostico(o: &Opcoes) -> Result<(), String> {
    let competencias: Vec<String> = if o.banco.exists() {
        sa_query::Consulta::abrir(&o.banco)
            .and_then(|q| q.competencias())
            .map(|v| v.into_iter().map(|c| c.competencia).collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let pasta = pasta_de_dados(o);
    let texto = sa_unidade::diagnostico::gerar(&sa_unidade::diagnostico::Entrada {
        versao: sa_core::VERSAO,
        so: std::env::consts::OS,
        arquitetura: std::env::consts::ARCH,
        competencias: &competencias,
        pasta_dados: &pasta,
    })?;
    match &o.saida {
        Some(p) => std::fs::write(p, &texto)
            .map_err(|e| format!("não consegui gravar {}: {e}. Confira a pasta.", p.display())),
        None => {
            print!("{texto}");
            Ok(())
        }
    }
}

fn cmd_listar_ftp() -> Result<(), String> {
    let d = dl::listar_servidor(&Cortesia::default()).map_err(|e| e.to_string())?;
    for x in &d {
        println!("{}  {}  {} bytes", x.competencia, x.nome, x.tamanho);
    }
    println!(
        "{} competências no FTP oficial ({}{})",
        d.len(),
        dl::SERVIDOR,
        dl::PASTA
    );
    Ok(())
}

fn cmd_baixar(o: &Opcoes) -> Result<(), String> {
    let cortesia = Cortesia::default();
    let disp = dl::listar_servidor(&cortesia).map_err(|e| e.to_string())?;
    let ultima = disp.last().map(|d| d.competencia);
    let alvo = o.competencia;
    let plano = dl::planejar(&disp, &o.zips, |c| {
        if o.todas {
            true
        } else if let Some(a) = alvo {
            c == a
        } else {
            Some(c) == ultima
        }
    });
    if plano.is_empty() {
        println!(
            "Nada a baixar: a pasta {} já tem a versão mais nova do que foi pedido.",
            o.zips.display()
        );
        return Ok(());
    }
    let total: u64 = plano.iter().map(|d| d.tamanho).sum();
    if total > 500 * 1024 * 1024 {
        return Err(format!(
            "o pedido soma {:.0} MB, acima do limite de aviso (500 MB). Baixe por partes com --competencia",
            total as f64 / 1e6
        ));
    }
    println!(
        "Baixando {} arquivo(s), {:.1} MB, de {}{} (um por vez, pausa de 2 s)",
        plano.len(),
        total as f64 / 1e6,
        dl::SERVIDOR,
        dl::PASTA
    );
    let feitos = dl::baixar(
        &plano,
        &o.zips,
        &cortesia,
        &AtomicBool::new(false),
        |e| match e {
            Evento::Iniciando {
                arquivo,
                total,
                retomando_de,
            } if retomando_de > 0 => {
                println!("  {arquivo}: retomando em {retomando_de} de {total} bytes")
            }
            Evento::Iniciando { arquivo, total, .. } => println!("  {arquivo}: {total} bytes"),
            Evento::NovaTentativa {
                arquivo,
                tentativa,
                espera_s,
                motivo,
            } => {
                println!("  {arquivo}: falhou ({motivo}); tentativa {tentativa} em {espera_s} s")
            }
            Evento::Concluido { arquivo } => println!("  {arquivo}: concluído e verificado"),
            Evento::Progresso { .. } => {}
        },
    )
    .map_err(|e| e.to_string())?;
    println!("{} arquivo(s) em {}", feitos.len(), o.zips.display());
    Ok(())
}

fn cmd_importar(o: &Opcoes) -> Result<(), String> {
    let origem = o.origem.clone().ok_or("informe --origem PASTA")?;
    let (ok, recusados) = dl::importar_pasta(&origem, &o.zips).map_err(|e| e.to_string())?;
    for (n, e) in &recusados {
        println!("RECUSADO: {n}: {e}");
    }
    println!(
        "{} ZIP(s) importado(s) para {}; {} recusado(s)",
        ok.len(),
        o.zips.display(),
        recusados.len()
    );
    Ok(())
}

/// Onde procurar o banco do SIGTAP. Um `--banco` informado e inexistente é erro com orientação:
/// nunca se usa outro banco (como `dados\\sigtap.db`) em silêncio.
fn banco_do_sigtap(o: &Opcoes) -> Result<PathBuf, String> {
    if o.banco.exists() {
        return Ok(o.banco.clone());
    }
    if o.banco_informado {
        return Err(format!(
            "o banco informado em --banco não existe: {}. Confira o caminho, ou tire --banco para usar o banco padrão (dados\\sigtap.db ao lado do programa).",
            o.banco.display()
        ));
    }
    Ok(pasta_de_dados(o).join("sigtap.db"))
}

/// Pasta de dados do CNES, da unidade e dos favoritos: `--dados` ou a pasta do banco do SIGTAP.
fn pasta_de_dados(o: &Opcoes) -> PathBuf {
    match &o.dados {
        Some(d) => d.clone(),
        None => o.banco.parent().map(Path::to_path_buf).unwrap_or_default(),
    }
}

/// CNES, minha unidade, favoritos e exportação (as mesmas funções usadas pela interface).
fn cmd_unidade(cmd: &str, o: &Opcoes) -> Result<(), String> {
    use sa_unidade as un;
    let p = un::Pastas {
        dados: pasta_de_dados(o),
    };
    let livres: Vec<String> = o
        .livres
        .iter()
        .map(|x| x.to_string_lossy().into_owned())
        .collect();
    let arg = |i: usize, oque: &str| -> Result<&str, String> {
        livres
            .get(i)
            .map(String::as_str)
            .ok_or_else(|| format!("informe {oque}. Veja: sigtap-aberto-cli ajuda"))
    };
    let progresso = |x: un::Progresso| eprintln!("[{:>3.0}%] {}", x.fracao * 100.0, x.mensagem);
    let mostrar = |v: serde_json::Value| -> Result<(), String> {
        println!(
            "{}",
            serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
        );
        Ok(())
    };
    let sigtap = || -> Result<(sa_query::Consulta, Competencia), String> {
        let q = sa_query::Consulta::abrir(&o.banco).map_err(|e| e.to_string())?;
        let c = match o.competencia {
            Some(c) => c,
            None => q.mais_recente().map_err(|e| e.to_string())?,
        };
        Ok((q, c))
    };
    match cmd {
        "cnes-competencias" => mostrar(un::competencias_no_servidor(arg(0, "a UF")?)?),
        "cnes-baixar" => {
            let ufs = ufs_do_pedido(arg(0, "a UF")?)?;
            if ufs.len() > 1 && o.escopo_cnes.as_deref().is_some_and(|e| e != "uf") {
                return Err("Brasil (BR) baixa cada UF inteira: tire --escopo-cnes, ou baixe a UF desejada com o escopo escolhido".into());
            }
            let mut falhas = Vec::new();
            for uf in &ufs {
                let pedido = un::PedidoCnes {
                    uf: uf.to_string(),
                    competencia: o.competencia.map(|c| c.to_string()).unwrap_or_default(),
                    fase: Default::default(),
                    escopo: o.escopo_cnes.clone().unwrap_or_default(),
                };
                match un::baixar_cnes(&p, &pedido, &AtomicBool::new(false), &progresso) {
                    Ok(r) => println!("{r}"),
                    Err(e) if ufs.len() > 1 => falhas.push(format!("{uf}: {e}")),
                    Err(e) => return Err(e),
                }
            }
            resumo_das_falhas(&falhas)
        }
        "cnes-importar" => {
            let origem = o.origem.as_ref().ok_or("informe --origem PASTA")?;
            println!(
                "{}",
                un::importar_cnes(&p, origem, arg(0, "a UF")?, &progresso)?
            );
            Ok(())
        }
        "cnes-escopo" => match livres.get(1) {
            Some(e) => mostrar(un::definir_escopo(&p, arg(0, "a UF")?, e)?),
            None => mostrar(un::opcoes_de_escopo(&p, arg(0, "a UF")?)?),
        },
        "cnes-situacao" => mostrar(un::situacao(&p)),
        "cnes-verificar" => mostrar(un::verificar_cnes(&p)),
        "cnes-buscar" => mostrar(un::buscar_estabelecimentos(
            &p,
            arg(0, "a UF")?,
            &livres[1..].join(" "),
        )?),
        "producao-plano" => mostrar(un::producao::plano_producao(arg(0, "a UF")?, o.meses)?),
        "producao-baixar" => {
            let ufs = ufs_do_pedido(arg(0, "a UF")?)?;
            let mut falhas = Vec::new();
            for uf in &ufs {
                let pedido = un::producao::PedidoProducao {
                    uf: uf.to_string(),
                    meses: o.meses,
                    confirmado: o.confirmar,
                };
                match un::producao::baixar_producao(
                    &p,
                    &pedido,
                    &AtomicBool::new(false),
                    &progresso,
                ) {
                    Ok(r) => println!("{r}"),
                    Err(e) if ufs.len() > 1 => falhas.push(format!("{uf}: {e}")),
                    Err(e) => return Err(e),
                }
            }
            resumo_das_falhas(&falhas)
        }
        "producao-importar" => {
            let origem = o.origem.as_ref().ok_or("informe --origem PASTA")?;
            println!(
                "{}",
                un::producao::importar_producao(&p, origem, arg(0, "a UF")?, &progresso)?
            );
            Ok(())
        }
        "producao-escopo" => match livres.get(1) {
            Some(e) => mostrar(un::producao::definir_escopo_producao(
                &p,
                arg(0, "a UF")?,
                e,
                &progresso,
            )?),
            None => {
                let mut v = un::opcoes_de_escopo(&p, arg(0, "a UF")?)?;
                v["atual"] = un::producao::escopo_da_producao(&p, arg(0, "a UF")?)
                    .texto()
                    .into();
                v["banco"] = un::producao::escopo_do_banco(&p, arg(0, "a UF")?).into();
                mostrar(v)
            }
        },
        "producao-situacao" => mostrar(un::producao::situacao_producao(&p)),
        "producao-apagar" => {
            println!("{}", un::producao::apagar_producao(&p, arg(0, "a UF")?)?);
            Ok(())
        }
        "manter-brutos" => {
            if let Some(v) = livres.first() {
                let ligar = match v.as_str() {
                    "sim" | "1" | "on" => true,
                    "nao" | "não" | "0" | "off" => false,
                    outro => return Err(format!("use sim ou nao (recebi \"{outro}\")")),
                };
                un::producao::definir_manter_brutos(&p, ligar)?;
            }
            println!(
                "Guardar os arquivos baixados: {}",
                if un::producao::manter_brutos(&p) {
                    "ligado"
                } else {
                    "desligado"
                }
            );
            Ok(())
        }
        "producao-reconstruir" => {
            println!(
                "{}",
                un::producao::reconstruir_producao(&p, arg(0, "a UF")?, &progresso)?
            );
            Ok(())
        }
        "producao-apagar-guardados" => {
            println!("{}", un::producao::apagar_guardados(&p, arg(0, "a UF")?)?);
            Ok(())
        }
        "producao" => {
            let (q, c) = sigtap()?;
            mostrar(un::producao::producao_do_procedimento(
                &p,
                &q,
                c,
                arg(0, "o código do procedimento")?,
                o.uf.as_deref(),
            )?)
        }
        "producao-campo-uf" => mostrar(un::producao::campo_da_uf(
            &p,
            arg(0, "a UF")?,
            arg(1, "o código do procedimento")?,
            arg(2, "o campo")?,
        )?),
        "producao-unidade" => {
            let (q, c) = sigtap()?;
            let alvo = livres
                .first()
                .zip(livres.get(1))
                .map(|(u, n)| (u.as_str(), n.as_str()));
            mostrar(un::producao::producao_da_unidade(&p, &q, c, alvo)?)
        }
        "producao-procedimentos" => {
            let (q, c) = sigtap()?;
            let alvo = livres
                .first()
                .zip(livres.get(1))
                .map(|(u, n)| (u.as_str(), n.as_str()));
            mostrar(un::faturamento::procedimentos_da_unidade(
                &p,
                &q,
                c,
                alvo,
                o.sistema.as_deref().unwrap_or(""),
                o.busca.as_deref(),
                o.classe.as_deref(),
                o.ordem.as_deref(),
                o.desde.unwrap_or(0),
            )?)
        }
        "faturamento-unidade" | "faturamento-procedimentos" => {
            let (q, c) = sigtap()?;
            let alvo = livres
                .first()
                .zip(livres.get(1))
                .map(|(u, n)| (u.as_str(), n.as_str()));
            mostrar(if cmd == "faturamento-unidade" {
                un::faturamento::faturamento_da_unidade(&p, &q, c, alvo)?
            } else {
                un::faturamento::procedimentos_com_producao(&p, &q, c, alvo)?
            })
        }
        "aptidao-unidade" => {
            let (q, c) = sigtap()?;
            let alvo = livres
                .first()
                .zip(livres.get(1))
                .map(|(u, n)| (u.as_str(), n.as_str()));
            mostrar(un::faturamento::aptidao_da_unidade(
                &p,
                &q,
                c,
                alvo,
                o.grupo.as_deref(),
                o.busca.as_deref(),
                o.hab.as_deref(),
                o.desde.unwrap_or(0),
                o.so_produzidos,
            )?)
        }
        "faturamento" => {
            let (q, c) = sigtap()?;
            mostrar(un::faturamento::faturamento_do_procedimento(
                &p,
                &q,
                c,
                arg(0, "o código do procedimento")?,
                o.uf.as_deref(),
            )?)
        }
        "faturamento-impacto" => {
            let (q, c) = sigtap()?;
            mostrar(un::faturamento::impacto_das_mudancas(
                &p, &q, o.de, c, None,
            )?)
        }
        "mudou" => {
            let (q, para) = sigtap()?;
            let de = match o.de {
                Some(d) => d,
                None => {
                    let cs = q.competencias().map_err(|e| e.to_string())?;
                    let pos = cs
                        .iter()
                        .position(|c| c.competencia == para.to_string())
                        .ok_or_else(|| format!("competência {para} não carregada"))?;
                    if pos == 0 {
                        return Err(format!(
                            "não há competência carregada antes de {para}; use --de"
                        ));
                    }
                    Competencia::de_texto(&cs[pos - 1].competencia).map_err(|e| e.to_string())?
                }
            };
            mostrar(un::faturamento::mudancas_da_unidade(
                &p,
                &q,
                de,
                para,
                livres.first().map(String::as_str),
                o.desde.unwrap_or(0),
                o.so_afeta,
            )?)
        }
        "faturamento-painel" => {
            let (q, c) = sigtap()?;
            mostrar(un::faturamento::painel_do_faturista(&p, &q, c)?)
        }
        "cnes-apagar" => {
            println!("{}", un::apagar_uf(&p, arg(0, "a UF")?)?);
            Ok(())
        }
        "unidade-definir" => mostrar(un::definir_minha(
            &p,
            arg(0, "a UF")?,
            arg(1, "o número do CNES")?,
        )?),
        "terceiro-adicionar" => mostrar(un::adicionar_terceiro(
            &p,
            arg(0, "a UF da unidade")?,
            arg(1, "o CNES da unidade")?,
            arg(2, "a UF do terceiro")?,
            arg(3, "o CNES do terceiro")?,
        )?),
        "terceiro-remover" => un::remover_terceiro(
            &p,
            arg(0, "a UF da unidade")?,
            arg(1, "o CNES da unidade")?,
            arg(2, "a UF do terceiro")?,
            arg(3, "o CNES do terceiro")?,
        ),
        "unidade-limpar" => un::limpar_minha(&p),
        "unidade-remover" => un::remover_unidade(&p, arg(0, "a UF")?, arg(1, "o número do CNES")?),
        "unidade" => {
            let (q, c) = sigtap()?;
            // Sem argumentos: a unidade ativa. Com UF e CNES: aquela unidade.
            let alvo = livres
                .first()
                .zip(livres.get(1))
                .map(|(u, n)| (u.as_str(), n.as_str()));
            mostrar(un::unidade(&p, &q, c, alvo)?)
        }
        "marcadores" => {
            let (q, c) = sigtap()?;
            let codigos: Vec<String> = livres.clone();
            mostrar(un::marcadores(&p, &q, c, &codigos)?)
        }
        "unidade-procedimentos" => {
            let (q, c) = sigtap()?;
            mostrar(un::procedimentos_da_unidade(
                &p,
                &q,
                c,
                arg(0, "a UF")?,
                arg(1, "o número do CNES")?,
            )?)
        }
        "unidades-buscar" => mostrar(un::buscar_unidades(&p, &livres.join(" "), 8)),
        "aptidao" => {
            let (q, c) = sigtap()?;
            mostrar(un::aptidao(&p, &q, c, arg(0, "o código do procedimento")?)?)
        }
        "rede" => {
            let (q, c) = sigtap()?;
            mostrar(un::rede(
                &p,
                &q,
                c,
                arg(0, "o código do procedimento")?,
                &o.escopo,
            )?)
        }
        "favorito" => {
            let codigo = arg(0, "o código do procedimento")?;
            let u = un::usuario(&p)?;
            u.favoritar("procedimento", codigo, arg(1, "sim ou nao")? == "sim")
                .map_err(|e| e.to_string())?;
            mostrar(
                serde_json::to_value(
                    u.marcado("procedimento", codigo)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?,
            )
        }
        "anotar" => {
            let codigo = arg(0, "o código do procedimento")?;
            let u = un::usuario(&p)?;
            u.anotar("procedimento", codigo, &livres[1..].join(" "))
                .map_err(|e| e.to_string())?;
            mostrar(
                serde_json::to_value(
                    u.marcado("procedimento", codigo)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?,
            )
        }
        "marcado" => {
            let u = un::usuario(&p)?;
            mostrar(
                serde_json::to_value(
                    u.marcado("procedimento", arg(0, "o código do procedimento")?)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?,
            )
        }
        "marcados" => {
            let itens = un::usuario(&p)?
                .marcados("procedimento")
                .map_err(|e| e.to_string())?;
            let (q, c) = sigtap()?;
            mostrar(un::marcados_com_nome(&q, c, &itens)?)
        }
        _ => {
            let saida = o
                .saida
                .as_ref()
                .ok_or("informe --saida ARQUIVO.xlsx ou .csv")?;
            let planilha: sa_query::exportar::Planilha =
                serde_json::from_reader(std::io::stdin().lock())
                    .map_err(|e| format!("a planilha recebida não é válida ({e})"))?;
            planilha.validar()?;
            println!("{}", un::exportar(saida, &planilha, 0)?);
            Ok(())
        }
    }
}

/// `BR` (Brasil) vira as 27 UFs, uma de cada vez (cortesia com o servidor); outro valor é uma UF.
fn ufs_do_pedido(arg: &str) -> Result<Vec<String>, String> {
    if arg.eq_ignore_ascii_case("BR") {
        return Ok(sa_download::cnes::UFS
            .iter()
            .map(|u| u.to_string())
            .collect());
    }
    Ok(vec![arg.to_string()])
}

/// Fecha um pedido de várias UFs: as que falharam ficam listadas, com a orientação de repetir.
fn resumo_das_falhas(falhas: &[String]) -> Result<(), String> {
    if falhas.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{} UF(s) não concluíram: {}. As demais ficaram guardadas; rode o mesmo comando de novo ou baixe só essas UFs.",
        falhas.len(),
        falhas.join(" | ")
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().cloned() else {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    };
    let r = ler_opcoes(&args[1..]).and_then(|o| match cmd.as_str() {
        "competencias" => cmd_competencias(&o),
        "carregar" => cmd_carregar(&o),
        "remover" => cmd_remover(&o),
        "reconstruir" => cmd_reconstruir(&o),
        "conferir" => cmd_conferir(&o),
        "conferir-remessa" => cmd_conferir_remessa(&o),
        "valorizar-remessa" => cmd_valorizar_remessa(&o),
        "comparar-remessas" => cmd_comparar_remessas(&o),
        "conferir-lote" => cmd_conferir_lote(&o),
        "impacto-remessa" => cmd_impacto_remessa(&o),
        "conferir-tiss" => cmd_conferir_tiss(&o),
        "vigilancia-resumir" => cmd_vigilancia_resumir(&o),
        "vigilancia-importar" => cmd_vigilancia_importar(&o),
        "vigilancia-totais" => cmd_vigilancia_totais(&o),
        "vigilancia-cruzar-cid" => cmd_vigilancia_cruzar_cid(&o),
        "vigilancia-cruzar-partos" => cmd_vigilancia_cruzar_partos(&o),
        "tuss-mapa" => cmd_tuss_mapa(&o),
        "tuss-termos" => cmd_tuss_termos(&o),
        "tuss-medicamentos" => cmd_tuss_medicamentos(&o),
        "tuss-baixar-20" => cmd_tuss_baixar_20(&o),
        "tuss-revisar" => cmd_tuss_revisar(&o),
        "tuss-candidatos" => cmd_tuss_candidatos(&o),
        "tuss-aceitar" => cmd_tuss_aceitar(&o),
        "tuss-votos-exportar" => cmd_tuss_votos_exportar(&o),
        "tuss-votos-baixar" => cmd_tuss_votos_baixar(&o),
        "tuss-consenso" => cmd_tuss_consenso(&o),
        "tuss-consenso-assinar" => cmd_tuss_consenso_assinar(&o),
        "consenso-gerar-chaves" => cmd_consenso_gerar_chaves(&o),
        "diagnostico" => cmd_diagnostico(&o),
        "regras" => cmd_regras(&o),
        "rotina" => cmd_rotina(&o),
        "listar-ftp" => cmd_listar_ftp(),
        "baixar" => cmd_baixar(&o),
        "importar" => cmd_importar(&o),
        "territorio" => cmd_territorio(&o),
        "cmed" => cmd_cmed(&o),
        "cmed-buscar" => cmd_cmed_buscar(&o),
        "mudou" if o.unidade => cmd_unidade("mudou", &o),
        "simular" | "ficha" | "buscar" | "buscar-todos" | "buscar-pagina" | "buscar-exportar"
        | "arvore" | "arvore-cid" | "ligados" | "historico" | "mudou" => {
            cmd_consulta(cmd.as_str(), &o)
        }
        "cnes-competencias"
        | "cnes-baixar"
        | "cnes-importar"
        | "cnes-situacao"
        | "cnes-buscar"
        | "cnes-apagar"
        | "producao-plano"
        | "producao-baixar"
        | "producao-importar"
        | "producao-situacao"
        | "producao-escopo"
        | "producao-apagar"
        | "manter-brutos"
        | "producao-reconstruir"
        | "producao-apagar-guardados"
        | "producao"
        | "producao-unidade"
        | "producao-campo-uf"
        | "producao-procedimentos"
        | "faturamento-unidade"
        | "faturamento-procedimentos"
        | "aptidao-unidade"
        | "faturamento"
        | "faturamento-impacto"
        | "faturamento-painel"
        | "unidade-definir"
        | "unidade-limpar"
        | "terceiro-adicionar"
        | "terceiro-remover"
        | "unidade-remover"
        | "unidade"
        | "marcadores"
        | "unidade-procedimentos"
        | "unidades-buscar"
        | "aptidao"
        | "rede"
        | "favorito"
        | "anotar"
        | "marcado"
        | "marcados"
        | "exportar" => cmd_unidade(cmd.as_str(), &o),
        "ajuda" | "--help" | "-h" => {
            print!("{AJUDA}");
            Ok(())
        }
        outro => Err(format!(
            "comando desconhecido \"{outro}\". Veja: sigtap-aberto-cli ajuda"
        )),
    });
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ERRO: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn lote_expande_pasta_em_ordem_e_recusa_pedido_vazio() {
        let dir = std::env::temp_dir().join(format!("sa_lote_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("b.txt"), b"x").unwrap();
        std::fs::write(dir.join("a.txt"), b"x").unwrap();
        let solto = dir.join("sub").join("c.txt");
        std::fs::write(&solto, b"x").unwrap();
        let v = super::arquivos_do_lote(&[dir.clone(), solto.clone()]).unwrap();
        let nomes: Vec<String> = v
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            nomes,
            ["a.txt", "b.txt", "c.txt"],
            "pasta sem subpastas + arquivo solto"
        );
        assert!(super::arquivos_do_lote(&[dir.join("sub").join("vazia")]).is_ok());
        assert!(
            super::arquivos_do_lote(&[])
                .unwrap_err()
                .contains("nenhum arquivo")
        );
        let _ = std::fs::remove_file(dir.join("a.txt"));
        let _ = std::fs::remove_file(dir.join("b.txt"));
        let _ = std::fs::remove_file(&solto);
        let _ = std::fs::remove_dir(dir.join("sub"));
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn json_da_reconstrucao_tem_esquema_e_contagens() {
        let v: serde_json::Value = serde_json::from_str(&super::json_reconstrucao(
            8,
            1000,
            2,
            1.234,
            &[("TB_X.TXT".into(), "202609".into())],
        ))
        .unwrap();
        assert_eq!(v["esquema"], "sigtap-aberto/reconstrucao/1");
        assert_eq!(v["identicos"], 8);
        assert_eq!(v["diferentes"], 1);
        assert_eq!(v["sem_diferencas"], false);
        assert_eq!(v["tabelas_diferentes"][0]["competencia"], "202609");
        let limpo: serde_json::Value =
            serde_json::from_str(&super::json_reconstrucao(1, 1, 1, 0.0, &[])).unwrap();
        assert_eq!(limpo["sem_diferencas"], true);
    }

    use super::*;

    #[test]
    fn br_vira_as_27_ufs_e_uf_fica_como_esta() {
        assert_eq!(ufs_do_pedido("br").unwrap().len(), 27);
        assert_eq!(ufs_do_pedido("MS").unwrap(), ["MS"]);
    }

    #[test]
    fn falhas_listam_as_ufs_e_orientam() {
        assert!(resumo_das_falhas(&[]).is_ok());
        let e = resumo_das_falhas(&["SP: rede".into()]).unwrap_err();
        assert!(e.contains("SP: rede") && e.contains("rode o mesmo comando"));
    }

    #[test]
    fn banco_informado_inexistente_e_erro_e_nao_cai_em_outro_banco() {
        let args = ["--banco".to_string(), "/nao/existe/x.db".to_string()];
        let o = ler_opcoes(&args).unwrap();
        let e = banco_do_sigtap(&o).unwrap_err();
        assert!(e.contains("--banco") && e.contains("/nao/existe/x.db"));
        // sem --banco, mantém o banco padrão (mesmo que ainda não exista)
        let o = ler_opcoes(&[]).unwrap();
        assert!(banco_do_sigtap(&o).unwrap().ends_with("sigtap.db"));
    }
}
