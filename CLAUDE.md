# Notas para sessões de IA neste repositório

Leia só isto e o painel; não releia o repositório inteiro.

## Preparar a nuvem (Linux)
`bash scripts/nuvem/preparar.sh` instala o WebKitGTK e gera `crates/app/web/dist`. Depois `cargo test --workspace --locked`.
Rode só o que falhou ao corrigir (`cargo test -p <crate> <nome>`); o conjunto inteiro roda no CI.

## Regras que já custaram retrabalho
- Não declare causa de bug sem conferir no dado real; hipótese vai marcada como hipótese e a prova no Windows a confirma (ex.: P59 foi corrigido duas vezes).
- Varreduras de fonte em testes devem cortar em `#[cfg(test)]\nmod ` (um `#[cfg(test)]` solto no meio de arquivo quebra a varredura).
- Impressão usa CSS `:has`; só vale depois de provar no WebView2 do Windows.
- Dados reais e de paciente nunca entram no repositório nem em log; testes usam dados sintéticos.
- Auto mode bloqueia `rm -rf` em lote: apague por caminho exato e só o que a própria sessão criou (`_prova_*`).
- CI do macOS só em release e no disparo manual. Se um job ficar 15 min sem máquina, rode de novo uma vez.
- "Manter arquivos baixados" vem ligado por padrão só em build de desenvolvimento (`--features desenvolvimento` no sa-app, `manter-por-padrao` no sa-unidade; `prova_fixa.ps1` já usa). Pacotes de release nunca ligam o recurso; nunca use `--all-features` em build que vá para release. Dado com CPF continua sendo apagado.
- Provas no Windows rodam no SSD: `C:\Projetos\SIGTAP-aberto` (padrão do `prova_fixa.ps1`). Dados de prova: `dados_base` (cópia de `teste_sp\dados`, sem `modelos` nem acervo); cada thread copia para `dados_<thread>\dados` com robocopy e roda o exe de lá, com `SA_DEPURACAO_PORTA` própria. Download do CNES: um por vez.
- Commits só com e-mail permitido pelo job "autoria" (noreply@anthropic.com ou o da NovaGen).

## Economia de contexto (o custo maior é reler contexto a cada chamada)
- Leia só o item do painel que vai pegar, não o painel inteiro; memória: só o arquivo do assunto.
- Filtre saída de comando (`| tail -30`, `--jq`, `grep`); leia arquivo grande com offset/limit; docs/fases e docs/fontes só por busca.
- Rode só o teste do crate que mudou; o CI roda o resto. Não repita comando que já passou sem mudança de arquivo.
- Termine a thread cedo: registre estado e próximo passo no painel e na memória e encerre; a continuação abre thread nova.
