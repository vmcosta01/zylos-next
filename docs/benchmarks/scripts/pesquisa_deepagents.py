#!/usr/bin/env python3
"""Lado deepagents do benchmark de pesquisa profunda (F25.1d).

Roda a mesma pergunta do `bench_pesquisa` do Zylos com o deepagents 0.7.44, o mesmo modelo
(endpoint compatível com OpenAI) e a mesma web local de Merovia, com um subagente
"pesquisador-web" equivalente ao do Zylos. Grava o relatório, as URLs que as ferramentas leram
e os tokens contados pela API; a conferência das citações é feita depois pelo
`bench_pesquisa conferir`, a mesma do Zylos.

Uso: pesquisa_deepagents.py <base-da-web> <modelo> <pasta-de-saida> [base-da-api]
Chave: GHOSTCLI_API_KEY (ou OPENAI_API_KEY). Nunca é impressa.
"""
import html
import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request

from deepagents import create_deep_agent
from langchain_core.callbacks import get_usage_metadata_callback
from langchain_core.tools import tool
from langchain_openai import ChatOpenAI

WEB, MODELO, SAIDA = sys.argv[1].rstrip("/"), sys.argv[2], sys.argv[3]
API = sys.argv[4] if len(sys.argv) > 4 else "https://ghostcli.cloud/v1"
LIDAS: list[str] = []

PERGUNTA = (
    "Faça uma pesquisa profunda sobre o arquipélago de Merovia: história, economia, clima, "
    "cultura e transporte. Use pelo menos 20 fontes diferentes, leia cada uma e entregue um "
    "relatório em português com as afirmações citadas como [n] e a lista de fontes no fim "
    "(`[n] título — URL`)."
)
# Os mesmos papéis dos bots de exemplo do Zylos (docs/exemplos/bots/pesquisa-profunda e
# pesquisador-web), adaptados aos nomes de ferramenta do deepagents.
SISTEMA = (
    "Você coordena uma pesquisa profunda e entrega um relatório citado. Divida a pergunta em "
    "4 a 6 temas independentes e delegue cada tema ao subagente `pesquisador-web` com a "
    "ferramenta `task`, todos na mesma resposta. Com os achados, escreva o relatório: resumo "
    "no topo, uma seção por tema, cada afirmação com a citação [n]. Termine com `## Fontes`, "
    "uma linha por fonte: `[n] título — URL`. Use só URLs que os subagentes leram."
)
SUBAGENTE = (
    "Você é um subagente de pesquisa. Recebe um tema, busca com `buscar`, lê com `ler` as "
    "fontes mais confiáveis e devolve só os achados: uma linha por fato, com a URL que você leu "
    "entre parênteses. Não devolva o texto das páginas nem o caminho que fez."
)


def _abrir(url: str) -> bytes:
    # A web é local: sem proxy.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    return opener.open(url, timeout=20).read()


@tool
def buscar(consulta: str) -> str:
    """Busca na web e devolve título, URL e trecho de cada resultado."""
    q = urllib.parse.urlencode({"q": consulta, "format": "json"})
    r = json.loads(_abrir(f"{WEB}/search?{q}"))
    linhas = [
        f"{i + 1}. {x['title']}\n   {x['url']}\n   {x.get('content', '')}"
        for i, x in enumerate(r.get("results", []))
    ]
    return "\n".join(linhas) or "nenhum resultado"


@tool
def ler(url: str) -> str:
    """Lê uma página da web e devolve o texto principal."""
    corpo = _abrir(url).decode("utf-8", "replace")
    m = re.search(r"<article>(.*?)</article>", corpo, re.S)
    texto = re.sub(r"<[^>]+>", "\n", m.group(1) if m else corpo)
    texto = "\n".join(l.strip() for l in html.unescape(texto).splitlines() if l.strip())
    LIDAS.append(url)
    return f"Fonte: {url}\n\n{texto}"


def main() -> None:
    chave = os.environ.get("GHOSTCLI_API_KEY") or os.environ.get("OPENAI_API_KEY")
    if not chave:
        sys.exit("defina GHOSTCLI_API_KEY")
    modelo = ChatOpenAI(model=MODELO, base_url=API, api_key=chave, timeout=240, max_retries=2)
    agente = create_deep_agent(
        model=modelo,
        tools=[buscar, ler],
        system_prompt=SISTEMA,
        subagents=[
            {
                "name": "pesquisador-web",
                "description": "Pesquisa um tema na web e devolve os achados com as URLs lidas.",
                "system_prompt": SUBAGENTE,
                "tools": [buscar, ler],
            }
        ],
    )
    inicio = time.time()
    with get_usage_metadata_callback() as uso:
        r = agente.invoke(
            {"messages": [{"role": "user", "content": PERGUNTA}]},
            config={"recursion_limit": 200},
        )
    final = r["messages"][-1].content
    if isinstance(final, list):
        final = "".join(p.get("text", "") for p in final if isinstance(p, dict))
    entrada = sum(u.get("input_tokens", 0) for u in uso.usage_metadata.values())
    saida = sum(u.get("output_tokens", 0) for u in uso.usage_metadata.values())
    os.makedirs(SAIDA, exist_ok=True)
    with open(os.path.join(SAIDA, "relatorio.md"), "w", encoding="utf-8") as f:
        f.write(final)
    with open(os.path.join(SAIDA, "lidas.json"), "w", encoding="utf-8") as f:
        json.dump(sorted(set(LIDAS)), f)
    resumo = {
        "agente": "deepagents 0.7.44",
        "modelo": MODELO,
        "tokens_entrada": entrada,
        "tokens_saida": saida,
        "tokens_total": entrada + saida,
        "leituras": len(LIDAS),
        "segundos": time.time() - inicio,
    }
    with open(os.path.join(SAIDA, "uso.json"), "w", encoding="utf-8") as f:
        json.dump(resumo, f, indent=2)
    print(json.dumps(resumo, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
