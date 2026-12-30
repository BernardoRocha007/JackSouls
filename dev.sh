#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

export PATH="$HOME/.cargo/bin:$PATH"

# Encerra qualquer servidor anterior para evitar binário antigo em memória
pkill -f "target/.*/jacksouls-server" 2>/dev/null || true

SERVER_PID=""
cleanup() {
  if [[ -n "$SERVER_PID" ]] && kill -0 "$SERVER_PID" 2>/dev/null; then
    echo ""
    echo "Encerrando jacksouls-server (PID $SERVER_PID)..."
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

echo "Iniciando servidor Rust (release)..."
cargo run --release -p jacksouls-server &
SERVER_PID=$!

# Aguarda o /health responder antes de abrir o Vite
for _ in $(seq 1 60); do
  if ! kill -0 "$SERVER_PID" 2>/dev/null; then
    echo "Erro: jacksouls-server encerrou inesperadamente."
    exit 1
  fi
  if curl -fsS http://127.0.0.1:4000/health >/dev/null 2>&1; then
    echo "Servidor Rust online em http://127.0.0.1:4000"
    break
  fi
  sleep 0.5
done

echo "Iniciando cliente Web (Vite)... (Ctrl+C encerra tudo)"
pnpm dev:web
