#!/usr/bin/env python3
"""Os 5 padrões dos tutoriais do LangGraph (ReAct, humano no meio, reflexão, planejar e
executar, supervisor) contra o mesmo provedor falso do `bench_grafo` do Zylos, com os mesmos
prompts. Imprime, por exemplo, os tokens de entrada contados pelo provedor, o número de
pedidos e o resultado.

Uso: grafos_langgraph.py <url-do-provedor/v1>
"""
import ast
import json
import operator
import sys
import urllib.request
from typing import Annotated, TypedDict

from langchain_core.messages import HumanMessage, SystemMessage
from langchain_core.tools import tool
from langchain_openai import ChatOpenAI
from langgraph.checkpoint.memory import MemorySaver
from langgraph.graph import END, START, MessagesState, StateGraph
from langgraph.prebuilt import ToolNode, create_react_agent, tools_condition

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


def contagem(base, rota):
    url = base.rsplit("/v1", 1)[0] + "/" + rota
    req = urllib.request.Request(url, data=b"{}" if rota == "reset" else None,
                                 method="POST" if rota == "reset" else "GET")
    return json.loads(urllib.request.urlopen(req).read())


def chamar(modelo, sistema, prompt):
    return modelo.invoke([SystemMessage(sistema), HumanMessage(prompt)]).content


def cfg():
    return {"configurable": {"thread_id": "t"}}


def react(m):
    g = create_react_agent(m, tools=[calcular], prompt="Você calcula.")
    return g.invoke({"messages": [("user", "Quanto é 17*23?")]})["messages"][-1].content


def humano(m):
    ligado = m.bind_tools([calcular])

    def modelo(e: MessagesState):
        return {"messages": [ligado.invoke([SystemMessage("Você calcula.")] + e["messages"])]}

    b = StateGraph(MessagesState)
    b.add_node("modelo", modelo)
    b.add_node("tools", ToolNode([calcular]))
    b.add_edge(START, "modelo")
    b.add_conditional_edges("modelo", tools_condition)
    b.add_edge("tools", "modelo")
    g = b.compile(checkpointer=MemorySaver(), interrupt_before=["tools"])
    g.invoke({"messages": [("user", "Quanto é 17*23?")]}, cfg())
    assert g.get_state(cfg()).next == ("tools",), "não parou antes da ferramenta"
    return g.invoke(None, cfg())["messages"][-1].content


class EstReflexao(TypedDict, total=False):
    texto: str
    critica: str


def reflexao(m):
    def escrever(e):
        p = f"Escreva um parágrafo sobre grafos. Crítica anterior: {e.get('critica', 'nenhuma')}"
        return {"texto": chamar(m, "[papel:redator] Você escreve.", p)}

    def criticar(e):
        return {"critica": chamar(m, "[papel:critico] Você critica.", e["texto"])}

    b = StateGraph(EstReflexao)
    b.add_node("escrever", escrever)
    b.add_node("criticar", criticar)
    b.add_edge(START, "escrever")
    b.add_edge("escrever", "criticar")
    b.add_conditional_edges("criticar", lambda e: END if "APROVADO" in e["critica"] else "escrever")
    return b.compile(checkpointer=MemorySaver()).invoke({}, cfg())["texto"]


class EstPlano(TypedDict, total=False):
    plano: list
    feitos: Annotated[list, operator.add]
    resposta: str


def plano(m):
    def planejar(_e):
        t = chamar(m, "[papel:planejador] Você planeja.", "Planeje: um resumo da média de vendas")
        return {"plano": t.splitlines()}

    def executar(e):
        passo, *resto = e["plano"]
        return {"plano": resto, "feitos": [chamar(m, "[papel:executor] Você executa.", f"Passo: {passo}")]}

    def resumir(e):
        return {"resposta": chamar(m, "[papel:resumidor] Você resume.", "\n".join(e["feitos"]))}

    b = StateGraph(EstPlano)
    b.add_node("planejar", planejar)
    b.add_node("executar", executar)
    b.add_node("resumir", resumir)
    b.add_edge(START, "planejar")
    b.add_edge("planejar", "executar")
    b.add_conditional_edges("executar", lambda e: "executar" if e["plano"] else "resumir")
    b.add_edge("resumir", END)
    r = b.compile(checkpointer=MemorySaver()).invoke({}, cfg())
    return {"feitos": r["feitos"], "resposta": r["resposta"]}


class EstSuper(TypedDict, total=False):
    feitos: Annotated[list, operator.add]
    proximo: str


def supervisor(m):
    def sup(e):
        feitos = json.dumps(e.get("feitos", []), ensure_ascii=False, separators=(",", ":"))
        t = chamar(m, "[papel:supervisor] Você escolhe: pesquisador, escritor ou FIM.",
                   f"Feito até agora: {feitos}").strip()
        return {"proximo": END if t == "FIM" else t}

    def trabalhador(papel):
        def no(_e):
            return {"feitos": [chamar(m, f"[papel:{papel}] Você é o {papel}.",
                                      "Tarefa: relatório curto sobre grafos")]}
        return no

    b = StateGraph(EstSuper)
    b.add_node("supervisor", sup)
    b.add_node("pesquisador", trabalhador("pesquisador"))
    b.add_node("escritor", trabalhador("escritor"))
    b.add_edge(START, "supervisor")
    b.add_conditional_edges("supervisor", lambda e: e["proximo"])
    b.add_edge("pesquisador", "supervisor")
    b.add_edge("escritor", "supervisor")
    return b.compile(checkpointer=MemorySaver()).invoke({}, cfg())["feitos"]


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8766/v1"
    m = ChatOpenAI(base_url=base, api_key="sk-falsa", model="m", max_retries=0)
    saida = {}
    for nome, f in [("react", react), ("reflexao", reflexao), ("plano", plano),
                    ("supervisor", supervisor), ("humano", humano)]:
        contagem(base, "reset")
        r = f(m)
        n = contagem(base, "stats")
        saida[nome] = {"tokens": n["tokens_entrada_estimados"], "pedidos": n["pedidos"], "resultado": r}
    print(json.dumps(saida, ensure_ascii=False, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
