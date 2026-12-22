#!/usr/bin/env python3
"""crawl4AI nas páginas reais da lista (F25.1a): grava pNNN.md bruto e "fit" (com o filtro de
poda, o modo recomendado pelo crawl4AI para texto principal).

Uso: real_crawl4ai.py <lista.txt> <pasta-bruto> <pasta-fit>
"""
import asyncio
import json
import sys
import time
from pathlib import Path

from crawl4ai import AsyncWebCrawler, BrowserConfig, CacheMode, CrawlerRunConfig
from crawl4ai.content_filter_strategy import PruningContentFilter
from crawl4ai.markdown_generation_strategy import DefaultMarkdownGenerator


def ler_lista(arq):
    for linha in Path(arq).read_text(encoding="utf-8").splitlines():
        linha = linha.strip()
        if linha and not linha.startswith("#"):
            yield linha.split(" ", 1)[1].strip()


async def main():
    urls = list(ler_lista(sys.argv[1]))
    bruto, fit = Path(sys.argv[2]), Path(sys.argv[3])
    bruto.mkdir(parents=True, exist_ok=True)
    fit.mkdir(parents=True, exist_ok=True)
    cfg = CrawlerRunConfig(
        cache_mode=CacheMode.BYPASS,
        markdown_generator=DefaultMarkdownGenerator(content_filter=PruningContentFilter()),
    )
    t = time.perf_counter()
    async with AsyncWebCrawler(config=BrowserConfig(headless=True, verbose=False)) as c:
        res = await c.arun_many(urls, config=cfg)
    segundos = time.perf_counter() - t
    por_url = {r.url: r for r in res}
    n = 0
    for i, u in enumerate(urls):
        r = por_url.get(u)
        if r is None or not r.success:
            continue
        md = r.markdown
        (bruto / f"p{i:03}.md").write_text(str(md.raw_markdown), encoding="utf-8")
        (fit / f"p{i:03}.md").write_text(str(md.fit_markdown or ""), encoding="utf-8")
        n += 1
    (bruto / "resumo.json").write_text(json.dumps({"segundos": segundos, "paginas": n}))
    print(f"crawl4ai: {n} páginas em {segundos:.2f} s ({n * 60 / segundos:.1f} pág/min)")


if __name__ == "__main__":
    asyncio.run(main())
