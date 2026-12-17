#!/usr/bin/env bash
# Ajudante do workflow `delegar` (GhostCLI no runner zylos-noturno).
# O repositório é público: o pedido não vai para o log, e a resposta volta cifrada com a sua
# chave pública. Este script cria o par de chaves, dispara o workflow e decifra a resposta.
#
#   scripts/delegar.sh chave DIR
#       cria DIR/privada.pem (fica só com você) e DIR/publica.b64 (vai no disparo)
#   scripts/delegar.sh disparar PASTA_DE_PEDIDOS DIR [MODELO] [PARALELO] [PROVEDOR]
#       empacota os *.md da pasta, dispara o workflow e imprime o id da execução.
#       PROVEDOR: ghostcli (padrão) ou nvidia (alternativa quando a GhostCLI está instável;
#       sem MODELO, usa nvidia/nemotron-3.5-super-vl-120b-a12b). Quem escreve ≠ quem revisa.
#   scripts/delegar.sh abrir RUN_ID DIR DESTINO
#       baixa o log da execução, confere o sha256 e decifra as respostas em DESTINO
#
# Precisa de: bash, gh (com acesso ao repositório), openssl 3, tar, base64, unzip, sha256sum.
set -euo pipefail

REPO="${ZYLOS_REPO:-vmcosta01/zylos-next}"

erro() { echo "delegar.sh: $*" >&2; exit 1; }

chave() {
  local dir="${1:?uso: chave DIR}"
  mkdir -p "$dir"
  umask 077
  openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out "$dir/privada.pem" 2>/dev/null
  openssl pkey -in "$dir/privada.pem" -pubout | base64 -w0 > "$dir/publica.b64"
  echo "$dir/publica.b64"
}

disparar() {
  local pasta="${1:?uso: disparar PASTA DIR [MODELO] [PARALELO] [PROVEDOR]}" dir="${2:?falta DIR}"
  local provedor="${5:-ghostcli}" padrao="claude-sonnet-5-5"
  [ "$provedor" = "nvidia" ] && padrao="nvidia/nemotron-3.5-super-vl-120b-a12b"
  local modelo="${3:-$padrao}" paralelo="${4:-4}"
  [ -f "$dir/publica.b64" ] || erro "rode antes: $0 chave $dir"
  ls "$pasta"/*.md >/dev/null 2>&1 || erro "nenhum .md em $pasta"
  local pedidos desde rotulo
  rotulo="$(openssl rand -hex 8)"
  [[ "$rotulo" =~ ^[0-9a-f]{16}$ ]] || erro "não consegui gerar o rótulo do disparo"
  pedidos="$(cd "$pasta" && find . -maxdepth 1 -type f -name '*.md' -print0 | tar --null -czf - -T - | base64 -w0)"
  desde="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  gh api -X POST "repos/$REPO/actions/workflows/delegar.yml/dispatches" \
    -f ref="${ZYLOS_REF:-master}" \
    -f "inputs[pedidos]=$pedidos" \
    -f "inputs[chave_publica]=$(cat "$dir/publica.b64")" \
    -f "inputs[modelo]=$modelo" \
    -f "inputs[paralelo]=$paralelo" \
    -f "inputs[provedor]=$provedor" \
    -f "inputs[rotulo]=$rotulo" >/dev/null
  # O dispatch não devolve o id. Cada disparo leva um rótulo aleatório que vira o nome da
  # execução (run-name); com várias frentes disparando juntas, "a mais nova" seria a de outra.
  local id="" i
  for i in $(seq 1 20); do
    id="$(gh api "repos/$REPO/actions/workflows/delegar.yml/runs?event=workflow_dispatch&per_page=50&created=>=$desde" \
      --jq "[.workflow_runs[] | select(.display_title == \"Delegar (GhostCLI) $rotulo\")] | first | .id // empty")"
    [ -n "$id" ] && break
    sleep 3
  done
  [ -n "$id" ] || erro "disparado, mas não achei a execução; veja a aba Actions"
  echo "$id"
}

abrir() {
  local run="${1:?uso: abrir RUN_ID DIR DESTINO}" dir="${2:?falta DIR}" destino="${3:?falta DESTINO}"
  [ -f "$dir/privada.pem" ] || erro "sem $dir/privada.pem"
  local tmp; tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' RETURN
  gh api "repos/$REPO/actions/runs/$run/logs" > "$tmp/log.zip" || erro "não consegui baixar o log da execução $run"
  unzip -q -o "$tmp/log.zip" -d "$tmp/log"
  local arq
  arq="$(grep -rl '=====DELEGAR-FIM=====' "$tmp/log" | head -n 1)" || true
  [ -n "$arq" ] || erro "a execução $run não tem bloco cifrado (ainda rodando, falhou antes, ou é de antes da correção)"
  # Tira o carimbo de hora que o GitHub põe no começo de cada linha.
  sed -E 's/^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z ?//; s/\r$//' "$arq" > "$tmp/limpo.txt"
  awk '/^=====DELEGAR-CHAVE=====$/{m=1;next} /^=====DELEGAR-DADOS=====$/{m=0} m' "$tmp/limpo.txt" | base64 -d > "$tmp/chave.enc"
  awk '/^=====DELEGAR-DADOS=====$/{m=1;next} /^=====DELEGAR-(MAC|SHA256)/{m=0} m' "$tmp/limpo.txt" | base64 -d > "$tmp/saida.enc"
  local esperado obtido
  esperado="$(sed -n 's/^=====DELEGAR-SHA256 \([0-9a-f]*\)=====$/\1/p' "$tmp/limpo.txt" | head -n 1)"
  obtido="$(cat "$tmp/chave.enc" "$tmp/saida.enc" | sha256sum | cut -d' ' -f1)"
  [ -n "$esperado" ] && [ "$esperado" = "$obtido" ] || erro "o bloco do log veio incompleto (sha256 não bate); baixe o artefato delegar-$run ou dispare de novo"
  openssl pkeyutl -decrypt -inkey "$dir/privada.pem" \
    -pkeyopt rsa_padding_mode:oaep -pkeyopt rsa_oaep_md:sha256 -pkeyopt rsa_mgf1_md:sha256 \
    -in "$tmp/chave.enc" -out "$tmp/k.cru"
  # Execuções antigas gravaram a senha com "\r\n" (openssl do Windows); a senha é só o hex.
  tr -d '\r\n' < "$tmp/k.cru" > "$tmp/k.txt"
  local mac
  mac="$(sed -n 's/^=====DELEGAR-MAC \([0-9a-f]*\)=====$/\1/p' "$tmp/limpo.txt" | head -n 1)"
  if [ -n "$mac" ]; then
    [ "$mac" = "$(openssl dgst -sha256 -mac HMAC -macopt "key:$(cat "$tmp/k.txt")" -r "$tmp/saida.enc" | cut -d' ' -f1)" ] \
      || erro "HMAC não confere: o bloco foi alterado"
  fi
  openssl enc -d -aes-256-cbc -pbkdf2 -iter 100000 -pass "file:$tmp/k.txt" -in "$tmp/saida.enc" -out "$tmp/saida.tgz"
  mkdir -p "$destino"
  tar xzf "$tmp/saida.tgz" -C "$destino" --no-same-owner
  ls "$destino"
}

cmd="${1:-}"; shift || true
case "$cmd" in
  chave) chave "$@" ;;
  disparar) disparar "$@" ;;
  abrir) abrir "$@" ;;
  *) sed -n '2,15p' "$0"; exit 2 ;;
esac
