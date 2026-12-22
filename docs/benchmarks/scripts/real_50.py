#!/usr/bin/env python3
"""Zylos contra crawl4AI em 50 páginas reais (F25.1a).

1. Referência do texto principal: o trafilatura (um terceiro, que não é nenhum dos dois) lê
   cada página. Página que ele não consegue ler sai da conta dos dois.
2. Roda o `bench_rastreador` do Zylos e o `real_crawl4ai.py`, cada um medido do lado de fora:
   tempo total e pico de memória da árvore de processos (inclui o Chromium).
3. F1 por palavras de cada saída contra a referência (o mesmo `medir` de `comparar.py`); do
   crawl4AI vale o melhor entre o bruto e o "fit".

Uso: real_50.py <lista.txt> <binario bench_rastreador> <pasta-trabalho> [--json saida.json]
Precisa de: pip install crawl4ai trafilatura psutil && crawl4ai-setup
"""
import json
import subprocess
import sys
import threading
import time
from pathlib import Path

import psutil
import trafilatura

sys.path.insert(0, str(Path(__file__).parent))
from comparar import medir  # noqa: E402


def ler_lista(arq):
    for linha in Path(arq).read_text(encoding="utf-8").splitlines():
        linha = linha.strip()
        if linha and not linha.startswith("#"):
            cat, url = linha.split(" ", 1)
            yield cat, url.strip()


def medido(cmd, env=None):
    """Roda `cmd` e devolve (segundos, pico de RSS da árvore em MB, saída)."""
    t = time.perf_counter()
    p = psutil.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env, text=True)
    pico = [0]

    def amostrar():
        while p.poll() is None:
            try:
                total = p.memory_info().rss + sum(
                    c.memory_info().rss for c in p.children(recursive=True)
                )
                pico[0] = max(pico[0], total)
            except psutil.Error:
                pass
            time.sleep(0.1)

    th = threading.Thread(target=amostrar, daemon=True)
    th.start()
    saida, _ = p.communicate()
    th.join()
    if p.returncode != 0:
        print(saida)
        raise SystemExit(f"{cmd[0]} saiu com {p.returncode}")
    return time.perf_counter() - t, pico[0] / 1e6, saida


def main():
    args = sys.argv[1:]
    saida_json = None
    if "--json" in args:
        i = args.index("--json")
        saida_json = args[i + 1]
        del args[i : i + 2]
    lista, binario, trabalho = args[0], args[1], Path(args[2])
    paginas = list(ler_lista(lista))
    verdade = trabalho / "verdade"
    verdade.mkdir(parents=True, exist_ok=True)
    validas = []
    for i, (cat, url) in enumerate(paginas):
        html = trafilatura.fetch_url(url)
        txt = trafilatura.extract(html) if html else None
        if txt and len(txt.split()) >= 30:
            (verdade / f"p{i:03}.txt").write_text(txt, encoding="utf-8")
            validas.append((i, cat, url))
    print(f"referência: {len(validas)} de {len(paginas)} páginas legíveis pelo trafilatura")

    seg_z, mem_z, out = medido([binario, lista, str(trabalho / "zylos")])
    print(out.strip())
    seg_c, mem_c, out = medido(
        [sys.executable, str(Path(__file__).parent / "real_crawl4ai.py"), lista,
         str(trabalho / "c4a-bruto"), str(trabalho / "c4a-fit")]
    )
    print(out.strip())

    def notas(pasta):
        fs = {}
        for i, cat, _ in validas:
            arq = pasta / f"p{i:03}.md"
            v = (verdade / f"p{i:03}.txt").read_text(encoding="utf-8")
            fs[i] = medir(v, arq.read_text(encoding="utf-8"))[2] if arq.exists() else 0.0
        return fs

    z, cb, cf = notas(trabalho / "zylos"), notas(trabalho / "c4a-bruto"), notas(trabalho / "c4a-fit")
    media = lambda d: sum(d.values()) / max(1, len(d))  # noqa: E731
    ok = lambda p: sum(1 for i, _, _ in validas if (p / f"p{i:03}.md").exists())  # noqa: E731
    n_z, n_c = ok(trabalho / "zylos"), ok(trabalho / "c4a-bruto")
    por_cat = {}
    for i, cat, _ in validas:
        c = por_cat.setdefault(cat, {"paginas": 0, "zylos": 0.0, "crawl4ai_fit": 0.0, "crawl4ai_bruto": 0.0})
        c["paginas"] += 1
        c["zylos"] += z[i]
        c["crawl4ai_fit"] += cf[i]
        c["crawl4ai_bruto"] += cb[i]
    for c in por_cat.values():
        for k in ("zylos", "crawl4ai_fit", "crawl4ai_bruto"):
            c[k] = round(c[k] / c["paginas"], 3)
    melhor_c4a = max(media(cb), media(cf))
    r = {
        "paginas_validas": len(validas),
        "f1": {"zylos": round(media(z), 3), "crawl4ai_bruto": round(media(cb), 3),
               "crawl4ai_fit": round(media(cf), 3)},
        "lidas": {"zylos": n_z, "crawl4ai": n_c},
        "paginas_por_minuto": {"zylos": round(n_z * 60 / seg_z, 1), "crawl4ai": round(n_c * 60 / seg_c, 1)},
        "pico_memoria_mb": {"zylos": round(mem_z), "crawl4ai": round(mem_c)},
        "por_categoria": por_cat,
    }
    r["aceite"] = {
        "texto": media(z) >= melhor_c4a,
        "velocidade": r["paginas_por_minuto"]["zylos"] >= r["paginas_por_minuto"]["crawl4ai"],
        "memoria": mem_z < mem_c,
    }
    print(json.dumps(r, indent=2, ensure_ascii=False))
    if saida_json:
        Path(saida_json).write_text(json.dumps(r, indent=2, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
