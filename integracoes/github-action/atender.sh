#!/usr/bin/env bash
# Monta o bot, liga o gateway só nesta máquina, atende o evento e desliga.
set -euo pipefail

falhar() { echo "::error::$1"; exit 1; }

echo "::add-mask::$CHAVE"
[ -n "$CHAVE" ] || falhar "a entrada chave está vazia: confira o segredo do repositório"
[[ "$MODELO" =~ ^[A-Za-z0-9._:/@-]+$ ]] || falhar "modelo com caractere inválido"
[[ "$CORRIGIR" = sim || "$CORRIGIR" = nao ]] || falhar "corrigir precisa ser sim ou nao"
case "$PROVEDOR" in
  anthropic | openai | openrouter | groq | mistral | gemini | together) ;;
  proprio)
    [[ "$ENDERECO" =~ ^https?://[A-Za-z0-9._:/-]+$ ]] || falhar "provedor proprio precisa da entrada endereco"
    ;;
  *) falhar "provedor desconhecido: use anthropic, openai, openrouter, groq, mistral, gemini, together ou proprio" ;;
esac
nome_chave="${PROVEDOR^^}_API_KEY"

raiz="$RUNNER_TEMP/zylos"
umask 077
rm -rf "$raiz/casa"
mkdir -p "$raiz/casa/bots" "$raiz/casa/dados" "$raiz/casa/hermes"
if [ "$PROVEDOR" = proprio ]; then
  cat > "$raiz/casa/provedores.toml" << TOML
[[provedor]]
nome = "proprio"
lingua = "openai_chat"
endereco = "$ENDERECO"
nome_chave = "$nome_chave"
suporta_ferramentas = true
TOML
fi

if [ -z "$BOT" ]; then
  BOT="zylos-github"
  mkdir "$raiz/casa/bots/$BOT"
  cp "$GITHUB_ACTION_PATH/ALMA.md" "$raiz/casa/bots/$BOT/ALMA.md"
  cat > "$raiz/casa/bots/$BOT/bot.toml" << TOML
provedor = "$PROVEDOR"
modelo = "$MODELO"
nome_exibicao = "zylos no GitHub"

[ferramentas]
permitidas = ["arquivos.*", "git.status", "git.diff", "plano.*"]

[espaco]
pasta = "$GITHUB_WORKSPACE"
TOML
else
  [[ "$BOT" =~ ^[a-z0-9_-]+$ ]] || falhar "bot com caractere inválido"
  bots="$(realpath -e "$GITHUB_WORKSPACE/$PASTA_BOTS")" || falhar "pasta-bots não existe"
  [[ "$bots/" = "$(realpath "$GITHUB_WORKSPACE")"/* ]] || falhar "pasta-bots precisa ficar no repositório"
  [ -f "$bots/$BOT/bot.toml" ] || falhar "não achei o bot.toml do bot pedido em pasta-bots"
  cp -r "$bots/$BOT" "$raiz/casa/bots/$BOT"
fi

# `env -i`: o gateway, onde o bot roda, não recebe o token do GitHub nem os do Actions.
# Só a medição de cobertura passa: sem ela, o gateway medido grava `*.profraw` na pasta do
# repositório, e a pasta deixa de estar limpa.
endereco="127.0.0.1:38917"
cobertura=()
[ -z "${LLVM_PROFILE_FILE:-}" ] || cobertura=("LLVM_PROFILE_FILE=$LLVM_PROFILE_FILE")
env -i PATH="$PATH" HOME="$raiz/casa" LANG=C.UTF-8 "${cobertura[@]}" \
  RUST_LOG=warn ZYLOS_EVOLUCAO=desligado \
  ZYLOS_LISTEN="$endereco" \
  ZYLOS_BOTS_DIR="$raiz/casa/bots" \
  ZYLOS_DADOS="$raiz/casa/dados" \
  HERMES_HOME="$raiz/casa/hermes" \
  ZYLOS_PROVEDORES="$raiz/casa/provedores.toml" \
  ZYLOS_PASTAS_APROVADAS="$GITHUB_WORKSPACE" \
  ZYLOS_PASTAS_DESCARTAVEIS="$GITHUB_WORKSPACE" \
  "$nome_chave=$CHAVE" \
  "$raiz/bin/zylos-gateway" > "$raiz/gateway.log" 2>&1 &
gateway=$!
desligar() {
  kill "$gateway" 2> /dev/null || return 0
  for _ in $(seq 20); do
    kill -0 "$gateway" 2> /dev/null || return 0
    sleep 0.5
  done
  kill -9 "$gateway" 2> /dev/null || true
}
trap desligar EXIT

for _ in $(seq 60); do
  curl -fs "http://$endereco/api/v1/health" > /dev/null && break
  kill -0 "$gateway" 2> /dev/null || break
  sleep 1
done
if ! curl -fs "http://$endereco/api/v1/health" > /dev/null; then
  tail -n 40 "$raiz/gateway.log"
  falhar "o zylos não ligou; as últimas linhas do registro estão acima"
fi

opcoes=(--bot "$BOT" --gatilho "$GATILHO" --max-usd "$MAX_USD" --max-passos "$MAX_PASSOS"
  --max-segundos "$MAX_SEGUNDOS")
[ "$CORRIGIR" = nao ] || opcoes+=(--corrigir)
env -u CHAVE -u TOKEN ZYLOS_GITHUB_TOKEN="$TOKEN" ZYLOS_DADOS="$raiz/casa/dados" \
  "$raiz/bin/zylos-cli" --gateway-url "http://$endereco" github atender "${opcoes[@]}"
