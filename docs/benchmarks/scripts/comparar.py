#!/usr/bin/env python3
"""Compara o Markdown extraído com o texto principal conhecido.

Para cada página: precisão, revocação e F1 por palavras (multiconjunto), e quantas frases
do entorno (`ENTORNO-...`) vazaram. Aceita várias saídas: `nome=pasta`, cada pasta com um
`<pagina>.md` por página (p000.md...).

Uso: comparar.py <pasta-verdade> nome=pasta [nome=pasta...] [--json saida.json]
"""
import json
import re
import sys
from collections import Counter
from pathlib import Path

PALAVRA = re.compile(r"[a-zà-ú0-9]+")


def palavras(t):
    t = re.sub(r"\(https?://[^)]*\)|https?://\S+", " ", t.lower())
    t = re.sub(r"entorno-[a-z]+-[0-9-]+", " ", t)
    return Counter(PALAVRA.findall(t))


def medir(verdade, saida):
    v, s = palavras(verdade), palavras(saida)
    comum = sum((v & s).values())
    p = comum / max(1, sum(s.values()))
    r = comum / max(1, sum(v.values()))
    f = 0 if p + r == 0 else 2 * p * r / (p + r)
    vazou = len(set(re.findall(r"ENTORNO-[a-z]+-[0-9-]+", saida)))
    return p, r, f, vazou


def main():
    args = sys.argv[1:]
    saida_json = None
    if "--json" in args:
        i = args.index("--json")
        saida_json = args[i + 1]
        del args[i : i + 2]
    verdade = Path(args[0])
    relatorio = {}
    for par in args[1:]:
        nome, pasta = par.split("=", 1)
        pasta = Path(pasta)
        ps, rs, fs, vz, faltou = [], [], [], [], 0
        for v in sorted(verdade.glob("*.txt")):
            arq = pasta / (v.stem + ".md")
            if not arq.exists():
                faltou += 1
                ps.append(0); rs.append(0); fs.append(0); vz.append(0)
                continue
            p, r, f, z = medir(v.read_text(encoding="utf-8"), arq.read_text(encoding="utf-8"))
            ps.append(p); rs.append(r); fs.append(f); vz.append(z)
        n = len(ps)
        relatorio[nome] = {
            "paginas": n,
            "faltaram": faltou,
            "precisao": sum(ps) / n,
            "revocacao": sum(rs) / n,
            "f1": sum(fs) / n,
            "entorno_vazado_por_pagina": sum(vz) / n,
        }
    print(f"{'saída':<22} {'F1':>6} {'precisão':>9} {'revocação':>10} {'lixo/pág':>9} {'faltaram':>9}")
    for nome, m in relatorio.items():
        print(f"{nome:<22} {m['f1']:>6.3f} {m['precisao']:>9.3f} {m['revocacao']:>10.3f} {m['entorno_vazado_por_pagina']:>9.2f} {m['faltaram']:>9}")
    if saida_json:
        Path(saida_json).write_text(json.dumps(relatorio, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
