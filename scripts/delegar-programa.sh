#!/usr/bin/env bash
# Guarda, no PC, o programa que o workflow `delegar.yml` usa, para nenhum pedido esperar compilação.
#
#   delegar-programa.sh preparar [--novo]   deixa um programa pronto; só compila se não houver.
#                                           Com --novo (rodada da noite), compila se o guardado
#                                           não for o deste commit.
#   delegar-programa.sh achar               escreve o caminho do programa.
#   delegar-programa.sh descartar           apaga o guardado que não abriu.
#
# Até 25/12/2026 a mudança no `zylos-pensar` obrigava o próximo pedido a compilar. Com os dois
# runners compilando juntos, o limite do job cortou quatro pedidos no meio e parou a fila por mais
# de duas horas. O programa só leva texto ao modelo, então o de antes atende até a noite.
#
#   - Só o master guarda: código de um ramo nunca roda no pedido de outro.
#   - Um ramo usa o guardado, salvo se mudou o próprio delegar; aí compila o dele, sem guardar.
#   - A pasta é uma só para os runners do PC, e só um deles compila por vez.
#
# O log é público e a pasta fica no perfil do usuário do PC: nenhum caminho pode sair daqui, a não
# ser pelo `achar`, que quem chama põe numa variável.
set -euo pipefail

cofre="${ZYLOS_DELEGAR_COFRE:-${LOCALAPPDATA:-$RUNNER_WORKSPACE}/zylos-delegar}"
command -v cygpath >/dev/null && cofre="$(cygpath -m "$cofre")"
trava="$cofre/compilando"
exemplos="$CARGO_TARGET_DIR/debug/examples"

delegar="$(git rev-parse HEAD:examples/delegar.rs HEAD:examples/src | sha256sum | cut -c1-16)"
# A semana refaz o programa mesmo quando a mudança está em outra parte do zylos.
exato="$cofre/pronto-$delegar-$(git rev-parse HEAD:crates/zylos-pensar | cut -c1-16)-$(date +%G%V)"

no_master() { [ "${GITHUB_REF:-}" = refs/heads/master ]; }

# Pastas guardadas, da mais nova para a mais velha.
guardados() { ls -1td "$cofre"/pronto-"${1:-}"*/ 2>/dev/null || true; }

guardado() {
  if no_master && [ -f "$exato/delegar.exe" ]; then
    echo "$exato/delegar.exe"
    return
  fi
  local filtro="$delegar-" pasta
  no_master && filtro=""
  while read -r pasta; do
    if [ -f "$pasta/delegar.exe" ]; then
      echo "${pasta%/}/delegar.exe"
      return
    fi
  done < <(guardados "$filtro")
}

compilar() {
  cargo build -q -p zylos-exemplos --example delegar \
    || cargo build -q -j 1 -p zylos-exemplos --example delegar
}

# Guarda o programa com as DLLs que o cargo põe ao lado dele. Entra pronto, de uma vez: outro
# runner nunca vê uma pasta pela metade.
guardar() {
  local novo="$cofre/novo-$$" st=0 pasta
  rm -rf "$novo" 2>/dev/null || true
  if ! { mkdir -p "$novo" && cp "$exemplos/delegar.exe" "$novo/"; } 2>/dev/null; then
    echo "::warning::não consegui guardar o programa do delegar"
    return
  fi
  find "$exemplos" -maxdepth 1 -name '*.dll' -exec cp -t "$novo" {} + 2>/dev/null || true
  # Sem ZYLOS_BOT ele abre, reclama e sai com 101. Outra saída = não abriu (DLL faltando).
  env -u ZYLOS_BOT "$novo/delegar.exe" >/dev/null 2>&1 || st=$?
  if [ "$st" != 101 ]; then
    rm -rf "$novo" 2>/dev/null || true
    echo "::warning::o programa do delegar não abriu fora da pasta de compilação (saída $st); não guardei"
    return
  fi
  rm -rf "$exato" 2>/dev/null || true
  mv -T "$novo" "$exato" 2>/dev/null || { echo "::warning::não consegui guardar o programa do delegar"; return; }
  # Fica também o anterior: um pedido de outro runner pode estar usando.
  guardados | tail -n +3 | while read -r pasta; do rm -rf "$pasta" 2>/dev/null || true; done
  echo "programa do delegar guardado"
}

# Um runner compila por vez. Quem compila renova a trava a cada minuto; parada há mais de 5
# minutos, é de um job que morreu.
pegar_trava() {
  mkdir -p "$cofre" 2>/dev/null || true
  local avisou=nao
  # Arquivo criado pelo próprio bash (`set -C` só cria se não existir). `mkdir` não serve: o do
  # Ubuntu 26.04 confere antes de criar, e dois ao mesmo tempo saem os dois com sucesso.
  until (set -C; : > "$trava") 2>/dev/null; do
    [ -d "$cofre" ] || { echo "::error::sem pasta para guardar o programa do delegar"; exit 1; }
    if [ -n "$(find "$trava" -maxdepth 0 -mmin +5 2>/dev/null)" ]; then
      rm -rf "$trava" 2>/dev/null || true
      continue
    fi
    [ "$avisou" = sim ] || echo "outro runner está compilando; esperando"
    avisou=sim
    sleep "${ZYLOS_DELEGAR_PAUSA_S:-20}"
  done
  # `$$` é o roteiro: se o job morreu sem limpar, a renovação para junto.
  ( while sleep 60 && kill -0 $$ && [ -f "$trava" ]; do touch "$trava"; done ) >/dev/null 2>&1 &
  local renova=$!
  trap 'kill '"$renova"' 2>/dev/null || true; rm -rf "$trava" 2>/dev/null || true' EXIT
}

preparar() {
  local novo=nao
  [ "${1:-}" = --novo ] && novo=sim
  serve() {
    if [ "$novo" = sim ]; then [ -f "$exato/delegar.exe" ]; else [ -n "$(guardado)" ]; fi
  }
  if serve; then echo "programa guardado: sem compilar"; return; fi
  pegar_trava
  # Enquanto esperava, o outro runner pode ter guardado.
  if serve; then echo "programa guardado: sem compilar"; return; fi
  echo "compilando o programa do delegar"
  compilar
  if no_master; then guardar; fi
}

achar() {
  local p
  p="$(guardado)"
  echo "${p:-$exemplos/delegar.exe}"
}

descartar() {
  local p
  p="$(guardado)"
  [ -z "$p" ] || rm -rf "$(dirname "$p")" 2>/dev/null || true
}

case "${1:-}" in
  preparar) preparar "${2:-}" ;;
  achar) achar ;;
  descartar) descartar ;;
  *) sed -n '2,10p' "$0"; exit 2 ;;
esac
