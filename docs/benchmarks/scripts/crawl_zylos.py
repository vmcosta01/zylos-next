#!/usr/bin/env python3
"""Roda `zylos-cli crawl` no site do corpus e normaliza a saída para <pagina>.md.

Uso: crawl_zylos.py <url-do-indice> <pasta-saida> [binario-zylos-cli]
"""
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def main():
    url, saida = sys.argv[1], Path(sys.argv[2])
    binario = sys.argv[3] if len(sys.argv) > 3 else "zylos-cli"
    saida.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as bruto:
        amb = dict(os.environ, ZYLOS_WEB_PERMITIR_PRIVADOS="1")
        t = time.perf_counter()
        subprocess.run(
            [binario, "--format", "json", "crawl", url, "--profundidade", "1",
             "--max-paginas", "500", "--por-segundo", "1000", "--saida", bruto],
            check=True, env=amb, stdout=subprocess.DEVNULL,
        )
        segundos = time.perf_counter() - t
        n = 0
        for f in Path(bruto).glob("*.md"):
            if f.name == "INDICE.md":
                continue
            txt = f.read_text(encoding="utf-8")
            m = re.search(r"^Fonte: (\S+)", txt, re.M)
            if not m:
                continue
            nome = Path(m.group(1)).stem
            if not re.fullmatch(r"p\d{3}", nome):
                continue
            # tira o cabeçalho que a CLI põe (# título, Fonte:)
            corpo = txt.split("\n", 3)[3] if txt.count("\n") >= 3 else txt
            (saida / f"{nome}.md").write_text(corpo, encoding="utf-8")
            n += 1
    print(f"zylos: {n} páginas em {segundos:.2f} s ({n / segundos:.1f} pág/s)")


if __name__ == "__main__":
    main()
