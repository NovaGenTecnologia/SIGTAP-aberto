<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="marca/svg/horizontal-negativo.svg">
  <img src="marca/svg/horizontal.svg" alt="SIGTAP Aberto" width="420">
</picture>

### A colinha do faturista do SUS

Consulte a Tabela de Procedimentos (SIGTAP) com o histórico de cada competência, cruze com CNES, SIA e SIH e confira os arquivos de faturamento antes de enviar. Gratuito, de código aberto, roda no seu computador.

[![Última versão](https://img.shields.io/github/v/release/novagentecnologia/sigtap-aberto?label=vers%C3%A3o&color=2ea44f)](../../releases/latest)
[![Downloads](https://img.shields.io/github/downloads/novagentecnologia/sigtap-aberto/total?label=downloads)](../../releases)
[![CI](https://img.shields.io/github/actions/workflow/status/novagentecnologia/sigtap-aberto/ci.yml?branch=main&label=testes)](../../actions/workflows/ci.yml)
[![Licença: AGPL-3.0](https://img.shields.io/badge/licen%C3%A7a-AGPL--3.0-blue)](LICENSE)
![Plataformas](https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-port%C3%A1til-informational)
![Feito com Rust e Tauri](https://img.shields.io/badge/Rust%20%2B%20Tauri%202-dea584?logo=rust&logoColor=white)
[![Estrelas](https://img.shields.io/github/stars/novagentecnologia/sigtap-aberto?style=flat&label=estrelas)](../../stargazers)

**[Baixar](../../releases/latest)** &nbsp;•&nbsp; **[Manual do faturista](docs/ajuda/README.md)** &nbsp;•&nbsp; **[Perguntas frequentes](#perguntas-frequentes)** &nbsp;•&nbsp; **[Contribuir](CONTRIBUTING.md)** &nbsp;•&nbsp; **[Relatar problema](../../issues/new/choose)**

</div>

<div align="center">
  <img src="docs/imagens/tela-busca.png" alt="Consultar: busca por &quot;consulta medica&quot; com filtros e valores SA e SH+SP separados" width="880">
</div>

<details>
<summary><b>Mais telas: ficha do procedimento e conferência de arquivo</b></summary>

<br>

<div align="center">
  <img src="docs/imagens/tela-ficha.png" alt="Ficha do procedimento 0301010072 com o que cobrar, valores e histórico" width="880">
  <br><br>
  <img src="docs/imagens/tela-conferir.png" alt="Conferir arquivo: relatório de um BPA sintético com erros, advertências e valor SA" width="880">
</div>

<sub>Capturas da v0.3.7 com a Tabela SIGTAP oficial e um arquivo de BPA **sintético** (nenhum dado de paciente).</sub>

</details>

> [!IMPORTANT]
> **Ferramenta não oficial.** Sem vínculo com o Ministério da Saúde, o DATASUS ou a ANS. Confira no SIGTAP oficial antes de faturar. Nenhum resultado do programa garante a aprovação da produção.

## Sumário

[Para quem é](#para-quem-é) · [O que ele faz](#o-que-ele-faz) · [O que ele não faz](#o-que-ele-não-faz) · [Instalar](#instalar) · [Primeiros passos](#primeiros-passos) · [Princípios](#princípios) · [Linha de comando](#linha-de-comando) · [Compilar](#compilar-e-testar) · [Organização](#organização) · [Perguntas frequentes](#perguntas-frequentes) · [Contribuir](#contribuir) · [Licença](#licença)

## Para quem é

Faturistas, auditores e equipes de TI de hospitais, clínicas e secretarias de saúde que precisam responder rápido a perguntas como:

- O que este procedimento exige (CID, CBO, habilitação, serviço, leito) e quanto valia na competência da realização?
- O que mudou na tabela desde o mês passado e quanto isso pesa para a minha unidade?
- A minha unidade tem cadastro no CNES para cobrar este procedimento?
- O arquivo de BPA ou APAC que vou enviar tem problema que o SIA vai rejeitar?

## O que ele faz

| | |
|---|---|
| 🔎 **Consultar** | Código com ou sem máscara, nome sem acento, CID, CBO, habilitação, serviço. Ficha completa do procedimento, árvores de procedimentos e de CIDs, sem perder nenhum atributo que o SIGTAP publica. |
| 🕰️ **Histórico por competência** | Navegue por qualquer mês carregado (a base de teste vai de 01/2010 a 09/2026), com linha do tempo de cada campo e de cada relação. |
| 🔄 **O que mudou** | Compara duas competências e mostra o impacto das mudanças por grupo. |
| 🏥 **Minha unidade** | Baixe o CNES da sua UF e veja habilitações (com portaria e vigência), serviços, leitos, equipamentos e profissionais por CBO. |
| ✅ **Minha unidade pode cobrar?** | Compara o cadastro do CNES com o que o SIGTAP exige e diz o que falta. Regra **não confirmada**: é apoio, não veredito. |
| 📊 **Produção e rejeições** | Totais por estabelecimento do SIA e do SIH: rejeições por 100 AIH com os motivos oficiais, curva ABC, apresentado × aprovado, valor por financiamento. |
| 🧾 **Conferir arquivo** | Confere BPA, APAC, RAAS, CIHA e XML TISS antes do envio, contra o SIGTAP e o CNES. Relatório com o que fazer em cada achado, planilha e impressão. |
| 💰 **Simulador e valor da remessa** | Quanto a tabela SIGTAP paga por uma lista de procedimentos; valor do SA e do SH + SP **separados**; comparar duas remessas (antes e depois da correção). |
| 🔗 **TUSS × SIGTAP** | Ligações nos dois sentidos, com origem e data. Pares por semelhança de texto aparecem como **não confirmados**. |
| ⭐ **Favoritos e exportação** | Guarde procedimentos e notas no seu computador; exporte para Excel ou CSV. |
| ⬇️ **Baixa as tabelas sozinho** | Download com cortesia (uma conexão por servidor, retomada) e passo a passo para quem precisa baixar à mão. |
| 🛟 **Cuida do próprio banco** | Confere a integridade, guarda o arquivo danificado à parte e refaz a partir dos ZIPs. |
| 🔔 **Avisa e se atualiza** | Avisa quando há competência nova ou versão nova do programa. No Windows troca o executável depois de conferir o SHA-256. |

Mais detalhes, tela por tela, no [manual do faturista](docs/ajuda/README.md). As novidades de cada versão estão em [`docs/lancamentos/`](docs/lancamentos/).

<details>
<summary><b>Quanto cada parte já foi provada</b></summary>

<br>

- Layouts vêm das fontes oficiais e entram como dados. Cada carga do SIGTAP tem teste de reconstrução contra o ZIP oficial, byte a byte.
- **Nenhuma regra de conferência está confirmada.** Confirmar exige arquivo rejeitado real mais o retorno oficial; até lá a interface marca a regra como "não confirmada" e ela é alerta, não veredito.
- AIH não é conferida (o leiaute real do arquivo do hospital ainda não é conhecido). A CIHA é conferida só pela estrutura.
- O CNES público não traz serviço terceirizado, então a aptidão pode aparecer como "não apta" quando não é.
- Cada nota de versão lista o que foi provado, onde (Linux ou Windows) e o que **não** foi testado.

</details>

## O que ele não faz

- Não é prontuário, agendamento nem substituto do sistema de gestão do hospital.
- Não transmite nada ao DATASUS nem à ANS. Ele confere e orienta; quem envia é você.
- Não garante aprovação da produção.

## Instalar

Baixe a versão mais recente na página de [lançamentos](../../releases/latest). Nada de instalador e nada de administrador:

| Sistema | Arquivo |
|---|---|
| Windows (Intel/AMD) | `SIGTAP-Aberto-v…-windows-x64.exe` (ou o `.zip`) |
| Windows ARM | `SIGTAP-Aberto-v…-windows-arm64.exe` |
| Linux | `SIGTAP-Aberto-v…-linux-x64.AppImage` ou `-linux-arm64.AppImage` |
| macOS (Intel e Apple) | `SIGTAP-Aberto-v…-macos-universal.zip` |

Cada lançamento traz o `SHA256SUMS.txt` para conferir o download.

> [!NOTE]
> O programa ainda não tem assinatura digital: o Windows e o macOS mostram um aviso na primeira abertura. A página do lançamento explica como abrir em cada sistema.

## Primeiros passos

1. Coloque o arquivo numa pasta sua (por exemplo, `D:\SIGTAP Aberto`). O programa grava tudo ao lado dele.
2. Abra. Na primeira vez ele baixa a Tabela Unificada vigente e o território (IBGE e regiões de saúde).
3. Em **Dados**, escolha o escopo: histórico completo, últimos 6, 12 ou 24 meses, ou só as competências que você quiser. Baixe o CNES e a produção da sua UF para usar Minha unidade e a conferência.
4. Se a rede do hospital bloquear o download, a tela **Dados** tem o passo a passo para baixar à mão e importar.

Primeira vez? O [manual do faturista](docs/ajuda/README.md) tem uma página por tarefa.

## Princípios

- **Dados oficiais não são redistribuídos.** O repositório não contém nenhuma tabela oficial. O programa baixa tudo das fontes oficiais, na sua máquina, e mostra a fonte e a data em cada tela.
- **Dado de paciente não sai da sua máquina.** Arquivos de faturamento são lidos só localmente: sem telemetria, sem conta, sem nuvem, nada de paciente em log. Do arquivo de produção ficam só totais por estabelecimento.
- **Portátil.** Um executável, sem instalador e sem administrador.
- **Nada sem prova.** Cada regra e cada carga dizem o que foi provado e o que não foi.
- **Mensagens em português que dizem o que fazer.** Nunca "erro genérico".

## Linha de comando

O mesmo núcleo do aplicativo, para scripts e rotinas. Tudo sai em JSON.

O mesmo núcleo do aplicativo, para scripts e conferências. Tudo sai em JSON.

```sh
sigtap-aberto-cli competencias
sigtap-aberto-cli buscar "consulta medica"
sigtap-aberto-cli ficha 0301010072 --competencia 202609
sigtap-aberto-cli arvore-cid T
sigtap-aberto-cli mudou --competencia 202609
sigtap-aberto-cli conferir <pasta de zips>   # reconstrói cada competência e compara com o ZIP oficial
```

`sigtap-aberto-cli ajuda` lista todos os comandos.

## Compilar e testar

<details>
<summary><b>Pré-requisitos, scripts do Windows e testes</b></summary>

<br>

| Sistema | Precisa de |
|---------|-----------|
| Windows 10/11 | [Rust](https://rustup.rs) (`x86_64-pc-windows-msvc`), Build Tools do Visual Studio com "Desenvolvimento para desktop com C++", WebView2 Runtime (já vem no Windows 11), Git |
| Linux | Rust, `build-essential`, `pkg-config`, `libwebkit2gtk-4.1-dev`, `libxdo-dev`, `libssl-dev`, `librsvg2-dev` |

O `rustup` instala sozinho a versão fixada em `rust-toolchain.toml`.

No Windows, o caminho é um só: dois cliques em `scripts\windows\compilar.bat`. Ele confere o ambiente (Rust, ferramentas C++, WebView2, espaço em disco), mostra de qual versão do código está compilando, roda os testes, compila e empacota:

```bat
compilar.bat               :: confere, testa, compila e empacota
compilar.bat -Atualizar    :: antes, traz a versão mais nova do GitHub (só se a pasta não tiver alterações)
compilar.bat -SemTestes    :: mais rápido; não serve como prova
```

O resultado fica em `saida\`:

- `SIGTAP-Aberto\sigtap-aberto.exe`: o programa pronto para usar, com a linha de comando ao lado;
- `SIGTAP-Aberto-v<versão>-windows-x64.zip` e o `.sha256`: o mesmo pacote que o lançamento do GitHub publica.

Se algo faltar, o script para e diz o que instalar ou o que fazer. Outros scripts da pasta: `diagnostico.bat` (só lê o ambiente), `testar.bat` (só os testes), `provar_fase2.bat` (prova completa da fase, com dados reais).

Cada script grava um `.log` ao lado. No Linux ou no terminal:

```sh
(cd crates/app/web && npm ci && npm run build)   # o app exige crates/app/web/dist
cargo test --workspace
cargo build --release -p sa-app
cargo deny check licenses
```

Os testes que usam dados reais precisam dos arquivos oficiais na sua máquina: `SA_ZIPS_HISTORICO=<pasta dos ZIPs>` (reconstrução e carga) e `SA_SIGTAP_BANCO_CONSULTA=<banco já carregado>` (consultas). Sem essas variáveis, esses testes terminam sem rodar e aparecem como "ok". Por isso, só vale como prova a execução com os dados reais.

</details>

## Organização

<details>
<summary><b>Pastas do repositório</b></summary>

<br>

| Pasta | Conteúdo |
|-------|----------|
| `crates/core` | Competência, vigência, manifestos |
| `crates/sources` | Leitores de fontes (ZIP/TXT, DBC, DBF, JSON, CSV, XLSX) |
| `crates/packs` | Módulos de dados por escopo (SQLite + `ATTACH`) e saúde do banco |
| `crates/download` | Download com cortesia, retomada, modo manual e atualizador |
| `crates/query` | Consultas com saída JSON |
| `crates/unidade` | CNES por UF, minha unidade, aptidão, rede, favoritos e exportação |
| `crates/validate` | Conferência pré-envio de BPA, APAC, RAAS, CIHA e TISS |
| `crates/cli` | Linha de comando |
| `crates/app` | Aplicativo desktop (Tauri 2) |
| `crates/guarda` | Teste que impede dado oficial ou de paciente no repositório |
| `catalogo/` | Catálogo das fontes oficiais |
| `docs/` | Fases, estudos das fontes, decisões |

O estado de cada fase, com o que foi provado e o que não foi, está em [`docs/fases/`](docs/fases/).

O estado de cada fase, com o que foi provado e o que não foi, está em [`docs/fases/`](docs/fases/).

</details>

## Perguntas frequentes

<details>
<summary><b>Posso usar no computador do hospital?</b></summary>

Pode. Não precisa de instalação nem de administrador, e nada de paciente sai da máquina. Se a rede bloquear o download, use o passo a passo manual.
</details>

<details>
<summary><b>De onde vêm os dados?</b></summary>

Das fontes oficiais: Tabela Unificada no FTP do DATASUS, municípios na API de Localidades do IBGE e regiões de saúde na API do DEMAS. Cada tela mostra a fonte e a data de publicação do arquivo.
</details>

<details>
<summary><b>O programa mostrou algo diferente do site do SIGTAP. Qual vale?</b></summary>

O site oficial. Abra uma [issue](../../issues/new/choose) com o código do procedimento e a competência; é esse tipo de achado que melhora o programa. Não cole dado de paciente.
</details>

<details>
<summary><b>Por que AGPL?</b></summary>

Porque o que é público tem que permanecer público. Quem modificar e distribuir o programa, ou oferecê-lo como serviço pela rede, publica o código-fonte.
</details>

<details>
<summary><b>Como ajudo o projeto a continuar?</b></summary>

Reportando problemas, sugerindo melhorias ou contribuindo com código. Se quiser apoiar financeiramente, o botão **Sobre**, no rodapé do programa, tem a chave Pix e o QR Code. É voluntário e não dá acesso a nada a mais.
</details>

## Contribuir

Não precisa programar para ajudar: achar um dado diferente do site oficial, uma mensagem confusa ou um passo que travou já é contribuição valiosa. Leia o [guia de contribuição](CONTRIBUTING.md), a [política de segurança](SECURITY.md) e o [CLA](CLA.md).

> [!WARNING]
> **Nunca** cole dado de paciente (CPF, CNS, nome, número de AIH/APAC, linha de arquivo real) em issue, pull request, captura de tela ou log.

<a href="https://github.com/novagentecnologia/sigtap-aberto/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=novagentecnologia/sigtap-aberto" alt="Quem contribui" />
</a>

[![Histórico de estrelas](https://api.star-history.com/svg?repos=novagentecnologia/sigtap-aberto&type=Date)](https://star-history.com/#novagentecnologia/sigtap-aberto&Date)

## Licença

Código sob [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Os dados baixados pelo programa pertencem às suas fontes (Ministério da Saúde, DATASUS, ANS, IBGE) e seguem as licenças delas; veja [`docs/fontes/licenca-dos-dados.md`](docs/fontes/licenca-dos-dados.md).
