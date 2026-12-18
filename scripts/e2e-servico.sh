#!/usr/bin/env bash
# F20: prova de ponta a ponta do zylos-daemon com o gateway de verdade.
#
# Sobe `zylos-daemon rodar` numa casa temporária, espera o gateway.json, confere o health,
# mata o gateway e espera um pid novo, confere `zylos-daemon estado --json` e `zylos servico
# estado`, para o daemon e confere que o gateway saiu e o gateway.json sumiu.
#
# Uso: scripts/e2e-servico.sh <pasta dos binários>   (ex.: target/debug)
set -euo pipefail
BIN="$(cd "${1:-target/debug}" && pwd)"
EXT=""; case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) EXT=".exe";; esac
DAEMON="$BIN/zylos-daemon$EXT"; GATEWAY="$BIN/zylos-gateway$EXT"; CLI="$BIN/zylos-cli$EXT"
CASA="$(mktemp -d)"
# No Windows o daemon acha a casa pela API de pastas do sistema (dirs::home_dir), que ignora
# USERPROFILE: o gateway.json vai para o perfil real do runner, não para a casa temporária.
PERFIL_REAL=""; [ -n "$EXT" ] && PERFIL_REAL="$(cygpath -u "$USERPROFILE")"
# Cópia do gateway: o passo de atualização troca o binário no lugar.
mkdir -p "$CASA/bin" && cp "$GATEWAY" "$CASA/bin/" && GATEWAY="$CASA/bin/zylos-gateway$EXT"
export HOME="$CASA" USERPROFILE="$CASA" ZYLOS_DADOS="$CASA/.zylos" ZYLOS_GATEWAY_BIN="$GATEWAY" RUST_LOG=info
# Portas próprias para não brigar com nada do runner.
mkdir -p "$ZYLOS_DADOS"
printf 'porta_estado = 39160\nporta_gateway = 39170\nintervalo_saude_s = 2\n' > "$ZYLOS_DADOS/daemon.toml"
ANUNCIO="${PERFIL_REAL:-$CASA}/.zylos/gateway.json"
rm -f "$ANUNCIO"

campo() { sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\([0-9][0-9]*\).*/\1/p" "$ANUNCIO" | head -1; }
esperar() { # esperar <segundos> <comando...>
  local fim=$((SECONDS + $1)); shift
  until "$@" >/dev/null 2>&1; do
    [ $SECONDS -lt $fim ] || return 1
    sleep 0.5
  done
}
vivo() { if [ -n "$EXT" ]; then tasklist //FI "PID eq $1" 2>/dev/null | grep -q " $1 "; else kill -0 "$1" 2>/dev/null; fi; }
matar() { if [ -n "$EXT" ]; then taskkill //F //PID "$1" >/dev/null; else kill -9 "$1"; fi; }
sem_anuncio() { [ ! -f "$ANUNCIO" ]; }
pid_novo() { [ -f "$ANUNCIO" ] && [ "$(campo pid)" != "$1" ] && [ -n "$(campo pid)" ]; }

"$DAEMON" rodar > "$CASA/daemon.out" 2>&1 &
DPID=$!
trap 'kill $DPID 2>/dev/null || true; echo "--- log do daemon"; tail -40 "$CASA/daemon.out"' EXIT

echo "1. o daemon sobe o gateway e anuncia em gateway.json"
esperar 180 test -f "$ANUNCIO" || { echo "gateway.json não apareceu"; exit 1; }
PORTA=$(campo porta); PID1=$(campo pid)
echo "   porta $PORTA, pid $PID1"
curl -fsS "http://127.0.0.1:$PORTA/api/v1/health" >/dev/null
echo "   health ok"

echo "2. matar o gateway: o daemon sobe outro sozinho"
matar "$PID1"
esperar 120 pid_novo "$PID1" || { echo "não voltou"; exit 1; }
PID2=$(campo pid)
esperar 60 curl -fsS "http://127.0.0.1:$(campo porta)/api/v1/health"
echo "   voltou com o pid $PID2"

echo "3. estado pelo daemon e pela CLI"
# Sem `tee | head`: com pipefail, o head fechando antes do tee acabar vira SIGPIPE (141).
"$DAEMON" estado --json >"$CASA/estado.json"
head -c 600 "$CASA/estado.json"; echo
grep -q '"situacao": *"rodando"' "$CASA/estado.json"
grep -q '"reinicios_total": *1' "$CASA/estado.json"
if [ -x "$CLI" ]; then "$CLI" servico estado --json >/dev/null && echo "   zylos servico estado ok"; fi

echo "3b. atualização coordenada: binário novo em <dados>/atualizacao (backup, troca, sobe)"
mkdir -p "$ZYLOS_DADOS/atualizacao"
NOVO="$ZYLOS_DADOS/atualizacao/zylos-gateway$EXT"
cp "$GATEWAY" "$NOVO.tmp" && printf 'zylos-e2e' >> "$NOVO.tmp" && mv "$NOVO.tmp" "$NOVO"
atualizado() { "$DAEMON" estado --json | grep -q '"ultima_atualizacao": *"atualizado de'; }
esperar 180 atualizado || { "$DAEMON" estado --json; echo "não atualizou"; exit 1; }
test -f "$GATEWAY.anterior" && cmp -s "$GATEWAY" <(cat "$GATEWAY.anterior"; printf 'zylos-e2e')
ls "$ZYLOS_DADOS"/backups/*.zip >/dev/null
esperar 30 test -f "$ANUNCIO"
PID2=$(campo pid)
echo "   trocou, fez backup ($(ls "$ZYLOS_DADOS"/backups | head -1)) e voltou com o pid $PID2"

if [ -n "$EXT" ]; then
  # No Windows o bash não manda Ctrl+C a um processo sem console; a parada limpa no Windows
  # é provada pelo passo do serviço (o SCM manda Stop) no CI.
  kill $DPID 2>/dev/null || true
  matar "$PID2" 2>/dev/null || true
  trap - EXIT
  echo "OK: daemon de ponta a ponta (parada limpa: ver o passo do serviço do Windows)"
  exit 0
fi
echo "4. parar o daemon: o gateway sai limpo e o gateway.json some"
kill -TERM $DPID
esperar 30 sem_anuncio || { echo "gateway.json ficou"; exit 1; }
esperar 20 bash -c "! kill -0 $PID2 2>/dev/null" || { echo "o gateway ficou rodando"; exit 1; }
trap - EXIT
echo "OK: daemon de ponta a ponta"
