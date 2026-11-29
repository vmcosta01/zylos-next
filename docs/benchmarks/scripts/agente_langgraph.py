#!/usr/bin/env python3
"""O mesmo trabalho do bench do Zylos num agente LangGraph (create_react_agent), contra o
mesmo provedor falso: N tarefas em sequência, depois C execuções ao mesmo tempo.

Uso: agente_langgraph.py <url-do-provedor/v1> [tarefas] [simultaneas]
"""
import asyncio
import ast
import json
import operator
import os
import statistics
import sys
import time
import urllib.request

import psutil
from langchain_core.tools import tool
from langchain_openai import ChatOpenAI
from langgraph.prebuilt import create_react_agent

OPS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}


def avaliar(n):
    if isinstance(n, ast.Expression):
        return avaliar(n.body)
    if isinstance(n, ast.Constant):
        return n.value
    if isinstance(n, ast.BinOp):
        return OPS[type(n.op)](avaliar(n.left), avaliar(n.right))
    raise ValueError("expressão não suportada")


@tool
def calcular(expressao: str) -> str:
    """Calcula uma expressão aritmética."""
    v = avaliar(ast.parse(expressao, mode="eval"))
    return str(int(v) if float(v).is_integer() else v)


def stats(base, rota="stats", corpo=None):
    url = base.rsplit("/v1", 1)[0] + "/" + rota
    req = urllib.request.Request(url, data=corpo, method="POST" if corpo is not None else "GET")
    return json.loads(urllib.request.urlopen(req).read())


def rss_mb():
    return psutil.Process(os.getpid()).memory_info().rss / 1e6


async def main():
    base = sys.argv[1]
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 30
    c = int(sys.argv[3]) if len(sys.argv) > 3 else 10
    modelo = ChatOpenAI(base_url=base, api_key="sk-falsa", model="m", max_retries=0)
    agente = create_react_agent(modelo, tools=[calcular], prompt="Você calcula.")
    tarefas = [f"Quanto é {i}*7+{i}?" for i in range(1, n + 1)]
    rss_parado = rss_mb()
    # aquece
    await agente.ainvoke({"messages": [("user", "Quanto é 1+1?")]})
    stats(base, "reset", b"{}")
    tempos, certas = [], 0
    for i, t in enumerate(tarefas, 1):
        ini = time.perf_counter()
        r = await agente.ainvoke({"messages": [("user", t)]})
        tempos.append((time.perf_counter() - ini) * 1000)
        if r["messages"][-1].content == f"Dá {i * 7 + i}.":
            certas += 1
    s = stats(base)
    ini = time.perf_counter()
    await asyncio.gather(*[agente.ainvoke({"messages": [("user", f"Quanto é {i}+1?")]}) for i in range(c)])
    paralelo = (time.perf_counter() - ini) * 1000
    print(json.dumps({
        "framework": "langgraph",
        "tarefas": n,
        "certas": certas,
        "ms_por_tarefa_mediana": statistics.median(tempos),
        "ms_por_tarefa_p95": sorted(tempos)[int(0.95 * (n - 1))],
        "tokens_entrada_por_tarefa": s["tokens_entrada_estimados"] / n,
        "pedidos_por_tarefa": s["pedidos"] / n,
        "simultaneas": c,
        "ms_simultaneas_total": paralelo,
        "rss_mb_parado": rss_parado,
        "rss_mb_depois": rss_mb(),
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    asyncio.run(main())
