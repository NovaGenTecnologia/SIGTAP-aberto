//! Catálogo de regras: id, severidade, mensagem em português, orientação e estado de prova.
//!
//! Toda regra nasce **não confirmada**. Só passa a `Confirmada` com prova forte: arquivo
//! real rejeitado + retorno oficial (MOTERRO/ER) que a explique. Sem isso, a interface e o
//! relatório avisam que a regra vem do PDF (ou de leitura do arquivo real), não de uma
//! rejeição provada.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severidade {
    Informacao,
    Advertencia,
    Erro,
}

impl Severidade {
    pub fn rotulo(self) -> &'static str {
        match self {
            Severidade::Informacao => "informação",
            Severidade::Advertencia => "advertência",
            Severidade::Erro => "erro",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    /// Veio do PDF oficial ou de arquivo real, sem rejeição provada.
    NaoConfirmada,
    /// Provada com arquivo rejeitado e retorno oficial.
    Confirmada,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Regra {
    pub id: &'static str,
    pub severidade: Severidade,
    pub estado: Estado,
    pub titulo: &'static str,
    /// O que o faturista deve fazer.
    pub orientacao: &'static str,
    /// Código oficial de crítica (MOTERRO), quando mapeado.
    pub moterro: Option<&'static str>,
    /// De onde a regra vem.
    pub origem: &'static str,
}

const fn r(
    id: &'static str,
    severidade: Severidade,
    titulo: &'static str,
    orientacao: &'static str,
    origem: &'static str,
) -> Regra {
    Regra {
        id,
        severidade,
        estado: Estado::NaoConfirmada,
        titulo,
        orientacao,
        moterro: None,
        origem,
    }
}

use Severidade::{Advertencia as Adv, Erro, Informacao as Info};

pub const CATALOGO: &[Regra] = &[
    r(
        "CAB-001",
        Erro,
        "A primeira linha não é o cabeçalho do arquivo",
        "Gere o arquivo de novo no sistema de origem: a primeira linha precisa ser o cabeçalho (#BPA#, #APAC ou #RAS#).",
        "PDF do leiaute: cabeçalho é a linha 1",
    ),
    r(
        "CAB-002",
        Erro,
        "Há mais de um cabeçalho no arquivo",
        "Mantenha um único cabeçalho, na primeira linha. Remessas diferentes precisam de arquivos diferentes.",
        "PDF do leiaute",
    ),
    r(
        "CAB-003",
        Erro,
        "A competência do cabeçalho é inválida",
        "Informe a competência no formato AAAAMM, com mês de 01 a 12.",
        "PDF do leiaute: formato AAAAMM",
    ),
    r(
        "LEI-001",
        Erro,
        "A linha não tem o tamanho do leiaute",
        "Confira se o sistema de origem gera os campos com a largura oficial; uma linha mais curta ou mais longa desloca todos os campos seguintes.",
        "PDF do leiaute: tamanho do registro",
    ),
    r(
        "LEI-002",
        Erro,
        "Tipo de linha desconhecido neste leiaute",
        "Os dois primeiros caracteres da linha não são um tipo previsto no leiaute oficial. Verifique se o arquivo é mesmo desta remessa.",
        "PDF do leiaute: indicadores de linha",
    ),
    r(
        "LEI-003",
        Info,
        "Tipo de linha previsto no leiaute, mas ainda não conferido campo a campo",
        "O programa reconhece este tipo de linha, porém ainda não confere os campos dela. Revise essas linhas no sistema de origem.",
        "Cobertura desta versão do programa",
    ),
    r(
        "LEI-004",
        Erro,
        "Campo numérico com caracteres que não são dígitos",
        "Campos numéricos aceitam só os algarismos de 0 a 9 (completar com zeros à esquerda; vazio só se o campo for opcional).",
        "PDF do leiaute: formato NUM",
    ),
    r(
        "LEI-005",
        Erro,
        "Campo obrigatório em branco",
        "Preencha o campo; o PDF do leiaute o marca como obrigatório.",
        "PDF do leiaute: coluna obrigatório",
    ),
    r(
        "LEI-006",
        Erro,
        "Valor fora dos valores aceitos para o campo",
        "Use apenas os valores previstos no leiaute para este campo.",
        "PDF do leiaute: domínio do campo",
    ),
    r(
        "LEI-007",
        Adv,
        "Campo preenchido antes da competência em que passou a valer",
        "Este campo só existe a partir de uma competência posterior à do arquivo; deixe em branco ou confirme a competência.",
        "PDF do leiaute: observação de vigência",
    ),
    r(
        "LEI-008",
        Adv,
        "Linhas sem o fim de linha CR+LF do leiaute",
        "O leiaute pede CR+LF ao fim de cada linha; gere o arquivo no padrão Windows (.TXT).",
        "PDF do leiaute: campo de fim de linha",
    ),
    r(
        "LEI-009",
        Erro,
        "Data ou competência inválida no campo",
        "Use datas reais no formato AAAAMMDD e competências no formato AAAAMM.",
        "PDF do leiaute: formato de data",
    ),
    r(
        "LEI-010",
        Adv,
        "Linha com tamanho diferente do leiaute, mas já visto em arquivo real ou de leiaute não confirmado",
        "O tamanho difere do leiaute que o programa conhece (de um PDF vigente ou, na RAAS de atenção domiciliar, de uma planilha de 2013). As posições dos campos podem estar deslocadas; confirme com o retorno do DATASUS antes de enviar.",
        "Arquivo real do hospital (CMPT 202608); RAAS.xls (2013) para as linhas 04 e 05",
    ),
    r(
        "LEI-011",
        Info,
        "Campo marcado como obrigatório no PDF, mas em branco como no arquivo real",
        "O PDF marca o campo como obrigatório, porém sistemas em uso o enviam em branco. Verifique se o procedimento exige o dado.",
        "PDF do leiaute x arquivo real do hospital",
    ),
    r(
        "CTL-001",
        Erro,
        "O campo de controle do cabeçalho não confere com o cálculo",
        "Gere o arquivo de novo no sistema de origem; o controle é a soma de procedimentos e quantidades (e número da APAC) módulo 1111, mais 1111. Não edite o arquivo à mão.",
        "PDF do leiaute: observação do cálculo; reproduzido em arquivo real",
    ),
    r(
        "CTL-002",
        Erro,
        "O campo de controle está fora do intervalo 1111 a 2221",
        "O controle nunca pode ser menor que 1111 nem maior que 2221; regenere o arquivo.",
        "PDF do leiaute: domínio [1111..2221]",
    ),
    r(
        "CNT-001",
        Erro,
        "A quantidade de linhas do cabeçalho não confere com o arquivo",
        "O cabeçalho informa um total diferente do número de linhas gravadas; regenere o arquivo, sem apagar nem copiar linhas à mão.",
        "PDF do leiaute; confirmado como contagem de linhas em arquivo real",
    ),
    r(
        "CMP-001",
        Adv,
        "Competência da linha diferente da competência do cabeçalho",
        "Confira se a linha pertence a esta remessa; a competência do cabeçalho vale para o arquivo inteiro.",
        "PDF do leiaute",
    ),
    r(
        "FOL-001",
        Erro,
        "Número da folha fora do intervalo 001 a 999",
        "Folhas do BPA vão de 001 a 999.",
        "PDF do leiaute: domínio da folha",
    ),
    r(
        "FOL-002",
        Erro,
        "Sequência da linha fora do intervalo permitido na folha",
        "BPA-C aceita sequência de 01 a 20 por folha; BPA-I, de 01 a 99.",
        "PDF do leiaute: domínio da sequência",
    ),
    r(
        "PAC-001",
        Erro,
        "Paciente identificado por CPF e CNS ao mesmo tempo",
        "Identifique o paciente por apenas um documento: ou o CPF ou o CNS.",
        "PDF do leiaute: observação final do BPA",
    ),
    r(
        "DVR-001",
        Adv,
        "CPF com dígito verificador inválido",
        "Confira o CPF no cadastro do paciente; o programa recalcula os dois dígitos finais (módulo 11) e eles não batem.",
        "Algoritmo do CPF (Receita Federal)",
    ),
    r(
        "DVR-002",
        Adv,
        "CNS com dígito verificador inválido",
        "Confira o Cartão Nacional de Saúde no cadastro; o número não passa na conferência do DATASUS (definitivo 1/2 por PIS, provisório 7/8/9 por soma módulo 11).",
        "Algoritmo do CNS (DATASUS)",
    ),
    r(
        "DVR-003",
        Adv,
        "CNPJ com dígito verificador inválido (ou caractere fora de 0-9 e A-Z)",
        "Confira o CNPJ no cadastro da empresa. Desde 01/07/2026 o CNPJ pode ter letras maiúsculas nas 12 primeiras posições; os dois últimos caracteres são sempre números e são recalculados (módulo 11).",
        "Manual de cálculo do DV do CNPJ alfanumérico (Receita Federal)",
    ),
    r(
        "APA-001",
        Erro,
        "Linha de APAC sem o corpo (tipo 14) com o mesmo número",
        "Toda linha 13 ou 06 precisa de um corpo 14 com o mesmo número de APAC; confira se o corpo foi gravado.",
        "PDF do leiaute: parte variável e ações pelo número da APAC",
    ),
    r(
        "APA-002",
        Adv,
        "APAC sem nenhuma linha de procedimento (tipo 13)",
        "Uma APAC precisa de ao menos um procedimento para ser cobrada; confira se as linhas 13 foram gravadas.",
        "PDF do leiaute: registro de procedimentos",
    ),
    r(
        "RAA-001",
        Adv,
        "O total de ações das folhas não bate com as linhas de ação (tipos 16 e 05)",
        "Cada folha (linhas 15 e 04) informa quantas ações tem; a soma desses totais deve ser igual ao número de linhas de ação (16 e 05) do arquivo. Confira se alguma ação foi perdida ou duplicada na exportação.",
        "PDF do leiaute RAAS: ras_total_acoes (não confirmada; sem arquivo real)",
    ),
    r(
        "PRO-000",
        Info,
        "Histórico de produção da unidade ausente ou insuficiente: procedimento novo não checado",
        "O programa só avisa quando a unidade tem produção do SIA nos meses carregados. Carregue em Módulos e dados a produção (SIA) da UF dos 12 meses anteriores à competência do arquivo; para unidade nova, nada a corrigir.",
        "Produção SIA carregada (prod_amb). Informação, não confirmada; não conta como erro nem advertência",
    ),
    r(
        "PRO-001",
        Info,
        "Procedimento sem produção da unidade nos meses consultados",
        "A unidade não aparece produzindo este procedimento no SIA carregado, nos meses indicados antes da competência do arquivo. Pode ser procedimento novo para a unidade (nada a corrigir) ou código digitado errado que existe no SIGTAP; confira. O texto diz quantos meses foram consultados.",
        "Produção SIA carregada (prod_amb, só o que o SIA aprovou). Informação, não confirmada; não conta como erro nem advertência; não muda o código de saída",
    ),
    r(
        "SIG-000",
        Info,
        "Cruzamento com o SIGTAP não feito",
        "Carregue a competência do arquivo em Módulos e dados (SIGTAP) e confira de novo; sem ela, o programa só confere o leiaute.",
        "Cobertura desta versão do programa",
    ),
    r(
        "SIG-001",
        Erro,
        "Procedimento inexistente ou não vigente no SIGTAP da competência",
        "Confira o código do procedimento e a competência do arquivo; o procedimento não consta como vigente na Tabela de Procedimentos desse mês.",
        "SIGTAP: tb_procedimento vigente na competência",
    ),
    r(
        "SIG-002",
        Erro,
        "Procedimento não admitido neste instrumento de registro",
        "O SIGTAP não lista este instrumento de registro (BPA-C, BPA-I, APAC) para o procedimento; registre-o pelo instrumento correto.",
        "SIGTAP: rl_procedimento_registro",
    ),
    r(
        "SIG-003",
        Adv,
        "CBO do profissional não habilitado para o procedimento",
        "O SIGTAP restringe o procedimento a algumas ocupações e o CBO informado não está entre elas; confira o profissional executante.",
        "SIGTAP: rl_procedimento_ocupacao",
    ),
    r(
        "SIG-004",
        Adv,
        "CID não previsto para o procedimento",
        "O SIGTAP restringe o procedimento a alguns CID e o informado não está entre eles; confira o diagnóstico lançado.",
        "SIGTAP: rl_procedimento_cid",
    ),
    r(
        "SIG-005",
        Adv,
        "Sexo do paciente incompatível com o procedimento",
        "O SIGTAP prevê o procedimento só para o outro sexo; confira o cadastro do paciente e o procedimento.",
        "SIGTAP: tb_procedimento.tp_sexo",
    ),
    r(
        "SIG-006",
        Adv,
        "Idade do paciente fora da faixa do procedimento",
        "A idade (calculada pela data de nascimento no fim da competência, ou a informada) está fora do mínimo e do máximo do SIGTAP; confira o cadastro e o procedimento.",
        "SIGTAP: tb_procedimento.vl_idade_minima e vl_idade_maxima (em meses)",
    ),
    r(
        "SIG-007",
        Adv,
        "Quantidade acima do máximo de execução do procedimento",
        "O SIGTAP limita a quantidade máxima por execução deste procedimento e a linha informa mais que isso; confira a quantidade lançada ou divida a produção conforme a regra do procedimento.",
        "SIGTAP: tb_procedimento.qt_maxima_execucao (9999 = sem limite). Não confirmada: sem rejeição real; não vale para BPA-C",
    ),
    r(
        "SIG-008",
        Adv,
        "Procedimentos incompatíveis na mesma APAC",
        "O SIGTAP marca este par de procedimentos da mesma APAC como incompatível (excludente); confira se os dois precisam mesmo ser cobrados juntos nesta APAC.",
        "SIGTAP: rl_procedimento_compativel.tp_compatibilidade = 2, salvo par com exceção em rl_excecao_compatibilidade. Não confirmada: sem rejeição real; tipos 4 e 5 não têm descrição oficial e não são cobrados",
    ),
    r(
        "SIG-015",
        Adv,
        "Quantidade acima da permitida para o procedimento compatível",
        "O SIGTAP limita a quantidade deste procedimento quando ele é lançado junto com o procedimento principal da APAC e a linha informa mais que isso; confira a quantidade lançada.",
        "SIGTAP: rl_procedimento_compativel.qt_permitida (quantidade máxima possível de realização; 0 = sem limite próprio), só tipos 1 e 3, no sentido principal → compatível, por linha. Não confirmada: sem rejeição real; não vale para BPA",
    ),
    r(
        "SIG-009",
        Adv,
        "Procedimento exige CPF ou CNS do paciente e nenhum foi informado",
        "O SIGTAP marca o procedimento com o atributo 009 (Exige CPF/CNS); informe o CPF ou o CNS do paciente (um dos dois, nunca os dois).",
        "SIGTAP: atributo complementar 009 (rl_procedimento_detalhe); Manual Operacional do BPA e do SIA. Não confirmada: sem rejeição real",
    ),
    r(
        "SIG-010",
        Adv,
        "Procedimento exige CPF do paciente e ele não foi informado",
        "O SIGTAP marca o procedimento com o atributo 058 (Obrigatório CPF); informe o CPF do paciente.",
        "SIGTAP: atributo complementar 058 (rl_procedimento_detalhe). Não confirmada: sem rejeição real",
    ),
    r(
        "SIG-011",
        Adv,
        "Procedimento exige CID e nenhum foi informado",
        "O SIGTAP marca o procedimento com o atributo 048 (Exige CID); informe o diagnóstico.",
        "SIGTAP: atributo complementar 048 (rl_procedimento_detalhe). Não confirmada: sem rejeição real",
    ),
    r(
        "SIG-012",
        Adv,
        "Procedimento exige a idade no BPA consolidado e ela não foi informada",
        "O SIGTAP marca o procedimento com o atributo 012 (Exige idade no BPA Consolidado); informe a idade da linha de consolidado.",
        "SIGTAP: atributo 012 (rl_procedimento_detalhe); Manual Operacional do BPA, item BPA-C. Não confirmada: sem rejeição real",
    ),
    r(
        "SIG-013",
        Adv,
        "Procedimento exige o CNPJ do fornecedor e ele não foi informado",
        "O SIGTAP marca o procedimento com o atributo 037 (Exige CNPJ do Fornecedor); informe o CNPJ do fornecedor do material.",
        "SIGTAP: atributo 037 (rl_procedimento_detalhe); Manual Operacional da APAC. Não confirmada: sem rejeição real",
    ),
    r(
        "SIG-014",
        Adv,
        "Procedimento exige serviço/classificação e eles não foram informados",
        "O SIGTAP marca o procedimento com o atributo 038 (Exige Serviço/Classificação); informe o serviço e a classificação do estabelecimento.",
        "SIGTAP: atributo 038 (rl_procedimento_detalhe). Não confirmada: sem rejeição real",
    ),
    r(
        "CNE-000",
        Info,
        "Cruzamento com o CNES não feito",
        "Importe o CNES da UF do estabelecimento em Módulos e dados (CNES) e confira de novo; sem ele, o programa não cruza unidade, habilitação e CBO.",
        "Cobertura desta versão do programa",
    ),
    r(
        "CNE-001",
        Adv,
        "CNES do arquivo não consta no CNES carregado",
        "O estabelecimento não aparece no cadastro do CNES importado; confira o código do CNES e se o CNES da UF certa foi importado.",
        "CNES: cnes_st (estabelecimentos)",
    ),
    r(
        "CNE-002",
        Adv,
        "Unidade sem a habilitação ou o serviço que o procedimento exige",
        "O SIGTAP exige habilitação ou serviço/classificação que o CNES não mostra para a unidade na competência; confira o cadastro no CNES antes de enviar.",
        "SIGTAP × CNES: habilitação e serviço/classificação (regra de aptidão não confirmada)",
    ),
    r(
        "CNE-003",
        Adv,
        "CBO sem profissional cadastrado na unidade",
        "Nenhum profissional da unidade consta no CNES com o CBO informado; confira o CBO lançado e o cadastro dos profissionais no CNES.",
        "CNES: cnes_pf (profissionais por unidade)",
    ),
    r(
        "CIH-001",
        Erro,
        "A primeira linha não é o cabeçalho da CIHA",
        "A primeira linha do arquivo CIHA precisa ser o cabeçalho (tipo 1: CNES do hospital e versão do aplicativo). Gere o arquivo de novo pela opção de exportação do CIHA01 ou pelo sistema do hospital.",
        "LayoutCIHA01 v1.0.4.2: linha de header",
    ),
    r(
        "CIH-002",
        Erro,
        "Tipo de linha desconhecido na CIHA",
        "O primeiro caractere da linha precisa ser 2 (internação), 3 (sem movimento), 4 (ambulatorial individualizado) ou 5 (ambulatorial consolidado). Verifique se o arquivo é mesmo uma remessa CIHA.",
        "LayoutCIHA01 v1.0.4.2: campo TIPO_REG",
    ),
    r(
        "CIH-003",
        Erro,
        "Remessa marcada como sem movimento (tipo 3) traz também atendimentos",
        "Remessa sem movimento leva só o cabeçalho e uma linha tipo 3. Se houve atendimentos, remova a linha tipo 3; se não houve, remova os atendimentos.",
        "LayoutCIHA01 v1.0.4.2: TIPO_REG = 3",
    ),
    r(
        "CIH-004",
        Adv,
        "Linha tipo 3 (sem movimento) com outros campos preenchidos",
        "Na remessa sem movimento a linha de dados leva somente o tipo 3; deixe o restante em branco.",
        "LayoutCIHA01 v1.0.4.2: TIPO_REG = 3",
    ),
    r(
        "CIH-005",
        Adv,
        "Remessa CIHA sem nenhuma linha de dados",
        "Só o cabeçalho foi encontrado. Para uma competência sem atendimentos, a remessa leva o cabeçalho e uma linha tipo 3 (sem movimento).",
        "LayoutCIHA01 v1.0.4.2: remessa sem movimento",
    ),
    r(
        "CIH-006",
        Erro,
        "Linhas de competências diferentes na mesma remessa",
        "Cada remessa da CIHA contém somente atendimentos de uma competência (mês e ano da alta). Gere uma remessa para cada competência.",
        "Orientações Técnicas CIHA v4, item 3",
    ),
    r(
        "CIH-007",
        Erro,
        "Data da alta anterior à data do atendimento",
        "Corrija as datas da internação: a alta não pode ser anterior à entrada.",
        "ManualCIHA01: mensagem \"Data de Saída não pode ser menor que Data da Internação\"",
    ),
    r(
        "CIH-008",
        Adv,
        "Competência diferente do mês da alta (internação) ou do atendimento (ambulatorial)",
        "A competência é o mês e ano da alta. Confira a data da alta ou do atendimento e a competência da linha.",
        "LayoutCIHA01 v1.0.4.2: DT_CMPT",
    ),
    r(
        "CIH-009",
        Erro,
        "Dias de UTI maiores que os dias da internação",
        "Corrija os dias de UTI ou as datas da internação.",
        "ManualCIHA01: mensagem \"Total de dias de UTI está maior que o total de dias de internação\"",
    ),
    r(
        "CIH-010",
        Erro,
        "Fonte de remuneração convênio sem registro ANS nem CNPJ da operadora",
        "Para fonte de remuneração 1 (convênio), informe o registro ANS ou o CNPJ da operadora.",
        "ManualCIHA01: \"Registro ANS ou CNPJ Obrigatórios para Fonte de Remuneração igual a 1\"",
    ),
    r(
        "CIH-011",
        Erro,
        "Fonte de remuneração convênio sem código do beneficiário",
        "Para fonte de remuneração 1 (convênio), informe o código do beneficiário na operadora.",
        "ManualCIHA01: \"Cód. Beneficiário Obrigatório para Fonte Remuneração igual a 1\"",
    ),
    r(
        "CIH-012",
        Erro,
        "Fonte de remuneração 6 ou 9 sem CNPJ da operadora",
        "Informe o CNPJ da operadora ou do responsável pela internação.",
        "ManualCIHA01: \"CNPJ Obrigatório para Fonte Remuneração igual a 6 ou 9\"",
    ),
    r(
        "CIH-013",
        Adv,
        "Dados de operadora ou beneficiário em fonte de remuneração que não os usa",
        "Registro ANS, CNPJ da operadora e código do beneficiário só valem para as fontes que os exigem (1, 6 e 9). Confira a fonte de remuneração ou apague o campo.",
        "ManualCIHA01: \"Fonte de Remuneração incompatível com dados da operadora preenchidos\"",
    ),
    r(
        "CIH-014",
        Erro,
        "Número de nascidos não confere com as declarações de nascido",
        "Informe uma declaração de nascido para cada nascido (até 5; natimorto leva 99999999999) e deixe as declarações em branco quando o número de nascidos for zero.",
        "ManualCIHA01: mensagens de Número de Nascidos / Doc. Nasc.",
    ),
    r(
        "CIH-015",
        Erro,
        "Procedimento de parto sem número de nascidos",
        "Para procedimento de parto (0310010039, 0310010047, 0411010026, 0411010034, 0411010042) informe o número de nascidos.",
        "ManualCIHA01: mensagem de erro de parto",
    ),
    r(
        "CIH-016",
        Erro,
        "CNS preenchido só com zeros",
        "O CNS é opcional, mas, se informado, precisa ser um número diferente de zero. Deixe em branco quando não houver.",
        "ManualCIHA01: \"CNS deve estar em branco ou ser um número diferente de zero\"",
    ),
    r(
        "CIH-017",
        Adv,
        "Quantidade de atendimentos igual a zero",
        "Informe a quantidade realizada (internação leva 1).",
        "LayoutCIHA01 v1.0.4.2: QTD_ATENDIMENTO",
    ),
    r(
        "CIH-018",
        Info,
        "Modalidade do atendimento diferente da esperada para o tipo de linha",
        "Linha tipo 2 (internação) costuma levar modalidade 02 e tipo 4 (ambulatorial) modalidade 01. Confira se a modalidade está certa.",
        "Orientações Técnicas CIHA v4, item 4",
    ),
    r(
        "CIH-020",
        Info,
        "Versão do aplicativo do cabeçalho desconhecida para o programa",
        "O programa conhece o leiaute das versões 1.0.4.0 e 1.0.4.2 do CIHA01. Em outra versão as posições podem ter mudado; confirme no leiaute que acompanha a sua versão.",
        "LayoutCIHA01 v1.0.4.0 e v1.0.4.2",
    ),
    r(
        "CIH-021",
        Erro,
        "Data ou competência inválida na CIHA",
        "Use datas reais no formato DDMMAAAA e a competência no formato MMAAAA.",
        "LayoutCIHA01 v1.0.4.2: formatos de data",
    ),
];

pub fn regra(id: &str) -> &'static Regra {
    CATALOGO
        .iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("regra desconhecida: {id}"))
}

/// Página de ajuda com todas as regras, gerada do catálogo (`docs/ajuda/08-regras-de-conferencia.md`).
/// Um teste compara a página com esta saída; para refazer: `sigtap-aberto-cli regras > docs/ajuda/08-regras-de-conferencia.md`.
pub fn catalogo_em_markdown() -> String {
    let mut t = String::from(
        "# Regras da conferência\n\n\
         Lista de todas as regras que o programa aplica ao conferir um arquivo antes do envio. \
         **Esta página é gerada do catálogo do programa** (`sigtap-aberto-cli regras`): não edite à mão.\n\n\
         Estado **não confirmada** quer dizer que a regra vem do leiaute ou do manual oficial, mas ainda não foi \
         comparada com um arquivo realmente rejeitado e o retorno oficial. Use como alerta, não como sentença.\n\n",
    );
    for (prefixo, nome) in [
        ("CAB", "Cabeçalho"),
        ("LEI", "Leiaute"),
        ("CTL", "Controle"),
        ("CNT", "Contagem"),
        ("CMP", "Competência"),
        ("FOL", "Folhas"),
        ("PAC", "Paciente"),
        ("DVR", "Dígito verificador"),
        ("APA", "APAC"),
        ("RAA", "RAAS"),
        ("SIG", "Cruzamento com o SIGTAP"),
        ("CNE", "Cruzamento com o CNES"),
        ("PRO", "Histórico de produção da unidade"),
        ("CIH", "CIHA"),
    ] {
        let regras: Vec<&Regra> = CATALOGO
            .iter()
            .filter(|r| r.id.starts_with(prefixo))
            .collect();
        if regras.is_empty() {
            continue;
        }
        t += &format!(
            "## {nome} ({prefixo})\n\n| Regra | Gravidade | Estado | O que significa | O que fazer | Origem |\n|---|---|---|---|---|---|\n"
        );
        for r in regras {
            let estado = match r.estado {
                Estado::NaoConfirmada => "não confirmada",
                Estado::Confirmada => "confirmada",
            };
            let c = |x: &str| x.replace('|', "\\|");
            t += &format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                r.id,
                r.severidade.rotulo(),
                estado,
                c(r.titulo),
                c(r.orientacao),
                c(r.origem)
            );
        }
        t += "\n";
    }
    t
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ids_unicos_e_toda_regra_nasce_nao_confirmada() {
        let mut ids: Vec<_> = CATALOGO.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len(), "id repetido");
        for r in CATALOGO {
            assert_eq!(
                r.estado,
                Estado::NaoConfirmada,
                "{} sem prova de rejeição",
                r.id
            );
            assert!(
                r.moterro.is_none(),
                "{}: MOTERRO só com retorno oficial",
                r.id
            );
        }
    }

    #[test]
    fn pagina_de_ajuda_das_regras_esta_em_dia_e_cobre_todas() {
        let md = catalogo_em_markdown();
        for r in CATALOGO {
            assert!(
                md.contains(&format!("| {} |", r.id)),
                "{} fora da página",
                r.id
            );
        }
        let caminho = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/ajuda/08-regras-de-conferencia.md");
        let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
        assert_eq!(
            atual.replace("\r\n", "\n"),
            md,
            "docs/ajuda/08-regras-de-conferencia.md velha: rode `cargo run -p sa-cli -- regras > docs/ajuda/08-regras-de-conferencia.md`"
        );
    }
}
