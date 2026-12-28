#!/usr/bin/env bash
# Varredura de telas com dados sintéticos (Linux): gera ZIPs, carrega o banco, sobe a ponte e roda o Playwright.
# Pré-requisitos: sigtap-aberto-cli e o exemplo gerar_dbc_sinteticos compilados (cargo build -p sa-cli -p sa-unidade --example gerar_dbc_sinteticos) e `npm ci && npm run build` em crates/app/web.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cli="$(realpath "${SA_CI_CLI:-$raiz/target/release/sigtap-aberto-cli}")"
python3 "$raiz/scripts/ci/gerar_sigtap_sintetico.py" "$tmp/zips"
"$cli" carregar "$tmp/zips" --banco "$tmp/sigtap.db" > /dev/null
# CNES e produção de MS sintéticos (.dbc falsos), importados pelo próprio CLI; a unidade escolhida é o CNES 2000001.
gerador="${SA_CI_GERADOR:-$raiz/target/debug/examples/gerar_dbc_sinteticos}"
"$gerador" "$tmp/dbc" > /dev/null
mkdir -p "$tmp/dados"
"$cli" cnes-importar MS --origem "$tmp/dbc/cnes" --dados "$tmp/dados" --banco "$tmp/sigtap.db" > /dev/null
"$cli" producao-importar MS --origem "$tmp/dbc/producao" --dados "$tmp/dados" --banco "$tmp/sigtap.db" > /dev/null
"$cli" unidade-definir MS 2000001 --dados "$tmp/dados" --banco "$tmp/sigtap.db" > /dev/null
cd "$raiz/crates/app/web"
SA_CI_CLI="$cli" SA_CI_BANCO="$tmp/sigtap.db" SA_CI_DADOS="$tmp/dados" npx playwright test -c playwright.ci.config.ts "$@"
