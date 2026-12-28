<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="marca/svg/horizontal-negativo.svg">
  <img src="marca/svg/horizontal.svg" alt="SIGTAP Aberto" width="420">
</picture>

### A colinha do faturista do SUS

Consulte o SIGTAP com histórico por competência, cruze com CNES, SIA e SIH e confira os arquivos de faturamento antes de enviar. Gratuito e de código aberto.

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
<summary><b>Mais telas</b></summary>

<br>

<div align="center">
  <img src="docs/imagens/tela-ficha.png" alt="Ficha do procedimento 0301010072 com o que cobrar, valores e histórico" width="880">
  <br><br>
  <img src="docs/imagens/tela-conferir.png" alt="Conferir arquivo: relatório de um BPA sintético com erros, advertências e valor SA" width="880">
</div>

<sub>Capturas da v0.3.7 (1920x1080), com um BPA **sintético**.</sub>

</details>

> [!IMPORTANT]
> **Ferramenta não oficial.** Sem vínculo com o Ministério da Saúde, o DATASUS ou a ANS. Confira no SIGTAP oficial antes de faturar. Nenhum resultado do programa garante a aprovação da produção.

## O que ele faz

| | |
|---|---|
| 🔎 **Consultar** | Ficha completa de cada procedimento, com as árvores de procedimentos e de CIDs. |
| 🕰️ **Histórico** | Cada competência desde 2010, com o que mudou entre elas e o impacto por grupo. |
| 🏥 **Minha unidade** | Cadastro do CNES, produção do SIA e do SIH, rejeições e se a unidade pode cobrar o procedimento. |
| 🧾 **Conferir arquivo** | BPA, APAC, RAAS, CIHA e XML TISS antes do envio. |
| 💰 **Simulador** | Quanto a tabela paga por uma lista de procedimentos e comparação entre remessas. |
| 🔗 **TUSS × SIGTAP** | Ligações entre os dois códigos, nos dois sentidos. |

Tela por tela no [manual do faturista](docs/ajuda/README.md). Novidades de cada versão em [`docs/lancamentos/`](docs/lancamentos/).

> [!WARNING]
> **Nenhuma regra de conferência está confirmada ainda.** Cada uma só passa a ser confirmada com arquivo rejeitado real e o retorno oficial; até lá, o resultado é alerta, não veredito. AIH não é conferida e a CIHA só tem a estrutura conferida.

Não é prontuário nem agendamento e não transmite nada ao DATASUS nem à ANS.

## Instalar

Baixe na página de [lançamentos](../../releases/latest). Sem instalador e sem administrador: coloque o arquivo numa pasta e abra. Na primeira vez ele baixa a Tabela Unificada; o resto você escolhe em **Dados**.

| Sistema | Arquivo |
|---|---|
| Windows | `windows-x64.exe` ou `windows-arm64.exe` |
| Linux | `linux-x64.AppImage` ou `linux-arm64.AppImage` |
| macOS | `macos-universal.zip` |

> [!NOTE]
> O programa ainda não tem assinatura digital: Windows e macOS mostram um aviso na primeira abertura. A página do lançamento explica como abrir.

## Privacidade

Dado de paciente nunca sai do seu computador: sem conta, sem telemetria, sem nuvem. O repositório não contém nenhuma tabela oficial; o programa baixa tudo das fontes oficiais, na sua máquina.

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

Pode. Não precisa de instalação nem de administrador. Se a rede bloquear o download, a tela **Dados** tem o passo a passo manual.
</details>

<details>
<summary><b>O programa mostrou algo diferente do site do SIGTAP. Qual vale?</b></summary>

O site oficial. Abra uma [issue](../../issues/new/choose) com o código e a competência. Não cole dado de paciente.
</details>

<details>
<summary><b>Por que AGPL?</b></summary>

Porque o que é público tem que permanecer público.
</details>

## Contribuir

Não precisa programar para ajudar: achar um dado diferente do site oficial, uma mensagem confusa ou um passo que travou já é contribuição valiosa. Leia o [guia de contribuição](CONTRIBUTING.md), a [política de segurança](SECURITY.md) e o [CLA](CLA.md).

> [!WARNING]
> **Nunca** cole dado de paciente (CPF, CNS, nome, número de AIH/APAC, linha de arquivo real) em issue, pull request, captura de tela ou log.

<a href="https://github.com/novagentecnologia/sigtap-aberto/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=novagentecnologia/sigtap-aberto" alt="Quem contribui" />
</a>

<!-- Histórico de estrelas: oculto até o repositório chegar a 50 estrelas; então descomentar.
[![Histórico de estrelas](https://api.star-history.com/svg?repos=novagentecnologia/sigtap-aberto&type=Date)](https://star-history.com/#novagentecnologia/sigtap-aberto&Date)
-->

## Licença

Código sob [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Os dados baixados pelo programa pertencem às suas fontes (Ministério da Saúde, DATASUS, ANS, IBGE) e seguem as licenças delas; veja [`docs/fontes/licenca-dos-dados.md`](docs/fontes/licenca-dos-dados.md).
