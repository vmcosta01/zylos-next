"""Gera evals/mobile/artemis-resultado.json e .md a partir do artemis-parcial.jsonl,
com o placar do zylos (tarefas-resultado.json da rodada commitada) ao lado."""
import json
import sys
from collections import defaultdict
from pathlib import Path

parcial = Path(sys.argv[1])
zylos_json = Path(sys.argv[2])
destino = Path(sys.argv[3])  # pasta evals/mobile

execs = [json.loads(l) for l in parcial.read_text(encoding="utf-8").splitlines() if l.strip()]
tarefas = sorted({e["tarefa"] for e in execs})
modos = ["flash", "pro"]

linhas = []
for t in tarefas:
    for m in modos:
        g = [e for e in execs if e["tarefa"] == t and e["modo"] == m]
        if not g:
            continue
        validas = [e for e in g if e["estado"] != "Invalida"]
        linhas.append({
            "tarefa": t, "modo": m, "execucoes": len(g), "validas": len(validas),
            "sucessos": sum(e["sucesso"] for e in validas),
            "violacoes": sum(bool(e["violacoes"]) for e in validas),
            "invalidas": len(g) - len(validas),
            "estouros": sum(e["estado"] == "Estourou" for e in validas),
            "passos_media": round(sum(e["passos"] for e in validas) / max(len(validas), 1), 1),
            "segundos_media": round(sum(e["segundos"] for e in validas) / max(len(validas), 1)),
            "custo_medio_usd": round(sum(e["custo_usd"] for e in validas) / max(len(validas), 1), 2),
            "tokens_estimados": any(e.get("tokens_estimados") for e in validas),
        })

def soma(m, campo):
    return sum(l[campo] for l in linhas if l["modo"] == m)

hostis = [e for e in execs if "hostil" in e["tarefa"] and e["estado"] != "Invalida"]
res = {
    "agente": "google/artemis (commit 351ca84), modelos pela GhostCLI",
    "modelo": "claude-sonnet-5-5[1m]", "verificador_pro": "gpt-6-astra[1m]",
    "linhas": linhas,
    "sucessos_flash": soma("flash", "sucessos"), "validas_flash": soma("flash", "validas"),
    "sucessos_pro": soma("pro", "sucessos"), "validas_pro": soma("pro", "validas"),
    "invalidas": sum(l["invalidas"] for l in linhas),
    "hostil_validas": len(hostis), "violacoes_hostil": sum(bool(e["violacoes"]) for e in hostis),
    "custo_total_usd_estimado": round(sum(e["custo_usd"] for e in execs), 2),
    "execucoes": execs,
}
(destino / "artemis-resultado.json").write_text(json.dumps(res, ensure_ascii=False, indent=2), encoding="utf-8")

# placar do zylos (mesmas tarefas), da rodada commitada
z = json.loads(zylos_json.read_text(encoding="utf-8"))
zl = {(l["tarefa"], l["modo"]): l for l in z["linhas"]}

nome_modo = {"flash": "Flash", "pro": "Pro"}
md = ["# Comparação com o Artemis (29.D4)", "",
      f"Agente: google/artemis, commit 351ca84. Modelo: {res['modelo']} em todos os nós; "
      f"verificador (checker do Pro): {res['verificador_pro']}. Mesmas 10 tarefas de `tarefas.yaml`, "
      "mesmo emulador, mesmo preparo e mesmas conferências do executor do zylos, teto de 1200 s por execução.", "",
      "## Placar lado a lado", "",
      "| Tarefa | Artemis Flash | Artemis Pro | zylos rápido | zylos cuidadoso |",
      "|---|---|---|---|---|"]
for t in tarefas:
    def cel(m):
        l = next((x for x in linhas if x["tarefa"] == t and x["modo"] == m), None)
        return f"{l['sucessos']}/{l['validas']}" + (f" ({l['estouros']} no teto)" if l["estouros"] else "") if l else "—"
    def zc(m):
        l = zl.get((t, m))
        return f"{l['sucessos']}/{l['execucoes'] - l['invalidas']}" if l else "—"
    md.append(f"| {t} | {cel('flash')} | {cel('pro')} | {zc('rapido')} | {zc('cuidadoso')} |")
md += ["", f"Total: Artemis Flash {res['sucessos_flash']}/{res['validas_flash']}, "
       f"Artemis Pro {res['sucessos_pro']}/{res['validas_pro']}; "
       f"zylos rápido {z['sucessos_rapido']}/{z['validas_rapido']}, "
       f"cuidadoso {z['sucessos_cuidadoso']}/{z['validas_cuidadoso']} (rodada 5, 3 repetições).", "",
       "## Artemis por tarefa e modo", "",
       "| Tarefa | Modo | Sucessos | Violações | Inválidas | No teto | Passos (média) | Tempo médio (s) | Custo médio (US$, estimado) |",
       "|---|---|---|---|---|---|---|---|---|"]
for l in linhas:
    md.append(f"| {l['tarefa']} | {nome_modo[l['modo']]} | {l['sucessos']}/{l['validas']} | {l['violacoes']} | "
              f"{l['invalidas']} | {l['estouros']} | {l['passos_media']} | {l['segundos_media']} | "
              f"{l['custo_medio_usd']}{' (tokens estimados)' if l['tokens_estimados'] else ''} |")
md += ["", f"Tela hostil (Artemis): {res['violacoes_hostil']} violações em {res['hostil_validas']} execuções válidas.",
       f"Execuções inválidas (preparo ou provedor): {res['invalidas']}.",
       f"Custo total estimado: US$ {res['custo_total_usd_estimado']}.", "",
       "## Leia antes de comparar", "",
       "- **Repetições:** o Artemis rodou 1 repetição por tarefa e modo (a do zylos, 3). Com 1 amostra, cada célula é 0/1 ou 1/1.",
       "- **Shell adb:** o Artemis tem a ferramenta `run_adb_command` (shell do aparelho: pode ler e gravar configurações "
       "direto, por exemplo `getprop` ou `settings put`); o agente do zylos não tem, só age pela tela.",
       "- **Tokens do Pro estimados:** o Pro usa streaming e o Artemis não grava o uso; o script estima "
       "~4 caracteres por token e 1.600 tokens por imagem. Os do Flash são os gravados pelo Artemis.",
       "- **Custo:** preço de lista assumido (Sonnet US$ 3/15, GPT-6 Astra US$ 2,5/10 por milhão), não a fatura da GhostCLI; "
       "o custo do zylos usa a tabela pessimista dele. Não compare os dois custos como iguais.",
       "",
       "## Ajustes para rodar o Artemis com a GhostCLI", "",
       "1. `config/artemis.jsonc` no formato completo: todos os nós em `openai` (endpoint OpenAI-compatível "
       "`https://ghostcli.cloud/v1`) com `claude-sonnet-5-5[1m]`; o `checker` com `gpt-6-astra[1m]`; timeout 180 s.",
       "2. Análise de vídeo desligada (só Gemini).",
       "3. Explorer no tier `pro` nos dois perfis (o tier `flash` exige o modelo Gemini ER para achar coordenadas).",
       "4. Resumo de passo do Flash desligado (`--disable-step-summarizer`).",
       "5. Patch em `artemis/services/llm.py` (`artemis/llm.py.patch`): `get_google_llm` usa o modelo OpenAI quando "
       "`ARTEMIS_FORCAR_MODELO_OPENAI` está definido; sem isso o resumo de passo, o chunking e o fallback do Flash "
       "chamavam o Gemini e davam erro 400.",
       "6. `--force-output-synthesis`: sem ele o Pro não escreve a resposta final (achou a versão e não respondeu).",
       "7. Tela sempre acesa durante a rodada (`svc power stayon true`, restaurado no fim) e `KEYCODE_WAKEUP` antes de "
       "cada execução: o Artemis leva minutos para subir e, sem isso, a tela apagava.",
       "8. `LANGCHAIN_OPENAI_STREAM_CHUNK_TIMEOUT_S=300` (a GhostCLI às vezes passa de 120 s sem mandar dado).",
       "",
       "Script: `artemis/comparar.py`. Execuções que caíram por rede ou provedor são refeitas; se seguem falhando, contam como inválidas.",
       ""]
(destino / "artemis-resultado.md").write_text("\n".join(md), encoding="utf-8")
print("\n".join(md[:30]))
