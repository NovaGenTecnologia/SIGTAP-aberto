#!/usr/bin/env bash
# Prepara um contêiner Linux novo (sessão na nuvem) para compilar e testar o workspace inteiro.
# Rode uma vez por sessão: bash scripts/nuvem/preparar.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
if ! pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
  sudo_cmd=""; [ "$(id -u)" -ne 0 ] && sudo_cmd="sudo"
  $sudo_cmd apt-get update -qq
  $sudo_cmd apt-get install -y -qq libwebkit2gtk-4.1-dev libxdo-dev libssl-dev librsvg2-dev
fi
# O Tauri exige crates/app/web/dist ao compilar o app.
if [ ! -d crates/app/web/dist ]; then
  (cd crates/app/web && npm ci --silent && npm run build --silent)
fi
echo "Pronto: cargo test --workspace --locked"
