#!/usr/bin/env python3
"""Roda o crawl4AI nas mesmas páginas e grava o Markdown bruto e o "fit" (com o filtro de
poda, o modo recomendado pelo crawl4AI para texto principal).

Uso: crawl_crawl4ai.py <url-do-indice> <pasta-saida-bruto> <pasta-saida-fit>
"""
import asyncio
import re
import sys
import time
import urllib.request
from pathlib import Path

from crawl4ai import AsyncWebCrawler, BrowserConfig, CacheMode, CrawlerRunConfig
from crawl4ai.content_filter_strategy import PruningContentFilter
from crawl4ai.markdown_generation_strategy import DefaultMarkdownGenerator


async def main():
    indice, bruto, fit = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    bruto.mkdir(parents=True, exist_ok=True)
    fit.mkdir(parents=True, exist_ok=True)
    html = urllib.request.urlopen(indice).read().decode()
    base = indice.rsplit("/", 1)[0]
    urls = [f"{base}/{h}" for h in re.findall(r"href='(p\d{3}\.html)'", html)]
    cfg = CrawlerRunConfig(
        cache_mode=CacheMode.BYPASS,
        markdown_generator=DefaultMarkdownGenerator(content_filter=PruningContentFilter()),
    )
    t = time.perf_counter()
    async with AsyncWebCrawler(config=BrowserConfig(headless=True, verbose=False)) as c:
        res = await c.arun_many(urls, config=cfg)
    segundos = time.perf_counter() - t
    n = 0
    for r in res:
        if not r.success:
            continue
        nome = Path(r.url).stem
        md = r.markdown
        (bruto / f"{nome}.md").write_text(str(md.raw_markdown), encoding="utf-8")
        (fit / f"{nome}.md").write_text(str(md.fit_markdown or ""), encoding="utf-8")
        n += 1
    print(f"crawl4ai: {n} páginas em {segundos:.2f} s ({n / segundos:.1f} pág/s)")


if __name__ == "__main__":
    asyncio.run(main())
