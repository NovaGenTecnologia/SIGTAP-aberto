#!/usr/bin/env bash
# Varredura de telas com dados sintéticos (Linux): gera ZIPs, carrega o banco, sobe a ponte e roda o Playwright.
# Pré-requisitos: sigtap-aberto-cli compilado (cargo build --release -p sa-cli) e `npm ci && npm run build` em crates/app/web.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cli="${SA_CI_CLI:-$raiz/target/release/sigtap-aberto-cli}"
python3 "$raiz/scripts/ci/gerar_sigtap_sintetico.py" "$tmp/zips"
"$cli" carregar "$tmp/zips" --banco "$tmp/sigtap.db" > /dev/null
mkdir -p "$tmp/dados"
cd "$raiz/crates/app/web"
SA_CI_CLI="$cli" SA_CI_BANCO="$tmp/sigtap.db" SA_CI_DADOS="$tmp/dados" npx playwright test -c playwright.ci.config.ts "$@"
