#!/usr/bin/env bash
# Põe zylos-gateway e zylos-cli em $RUNNER_TEMP/zylos/bin: da pasta BINARIOS ou do release.
set -euo pipefail

falhar() { echo "::error::$1"; exit 1; }

[ "$(uname -sm)" = "Linux x86_64" ] || falhar "a Action do zylos só roda em Linux x86_64"

raiz="$RUNNER_TEMP/zylos"
rm -rf "$raiz"
mkdir -p "$raiz/bin"

if [ -n "$BINARIOS" ]; then
  origem="$BINARIOS"
else
  repo="vmcosta01/zylos-next"
  if [ -z "$VERSAO" ]; then
    # O token só vai para o api.github.com, por arquivo de configuração e não por argumento.
    VERSAO="$(printf 'header = "Authorization: Bearer %s"\n' "$TOKEN" |
      curl -fsSL --retry 3 --config - "https://api.github.com/repos/$repo/releases?per_page=1" |
      jq -r '.[0].tag_name // empty')"
  fi
  [[ "$VERSAO" =~ ^v[0-9A-Za-z.-]+$ ]] || falhar "a versão precisa ser uma tag como v1.2.0"
  nome="zylos-$VERSAO-x86_64-unknown-linux-gnu"
  base="https://github.com/$repo/releases/download/$VERSAO"
  curl -fsSL --retry 3 -o "$raiz/$nome.tar.gz" "$base/$nome.tar.gz"
  curl -fsSL --retry 3 -o "$raiz/SHA256SUMS.txt" "$base/SHA256SUMS.txt"
  soma="$(awk -v n="$nome.tar.gz" '$2 == n || $2 == "*" n { print $1 }' "$raiz/SHA256SUMS.txt")"
  [ -n "$soma" ] || falhar "o release $VERSAO não traz a soma de $nome.tar.gz"
  echo "$soma  $raiz/$nome.tar.gz" | sha256sum --check --quiet ||
    falhar "o arquivo baixado não confere com a soma do release"
  tar -xzf "$raiz/$nome.tar.gz" -C "$raiz"
  origem="$raiz/$nome"
fi

install -m 755 "$origem/zylos-gateway" "$origem/zylos-cli" "$raiz/bin/"
"$raiz/bin/zylos-cli" github atender --help > /dev/null 2>&1 ||
  falhar "esta versão do zylos ainda não tem o modo GitHub; use uma mais nova"
