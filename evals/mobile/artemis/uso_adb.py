"""Quantas vezes cada execução do Artemis usou run_adb_command, e quais comandos (resumo)."""
import json
import sqlite3
import sys

db = sqlite3.connect(r"E:\artemis\traces\data_engine.db")
saida = []
for ln in open(sys.argv[1], encoding="utf-8"):
    e = json.loads(ln)
    cmds = []
    for (p,) in db.execute(
        "select payload from traces where session_id = ? and name = 'run_adb_command'", (e.get("sessao"),)
    ):
        try:
            a = json.loads(p).get("args") or {}
            cmds.append(str(a.get("CommandLine") or a.get("command") or a)[:80])
        except (json.JSONDecodeError, AttributeError):
            pass
    unicos = list(dict.fromkeys(cmds))
    saida.append({"tarefa": e["tarefa"], "modo": e["modo"], "sucesso": e["sucesso"], "adb": len(cmds), "comandos": unicos[:6]})
    print(f"{e['tarefa']} {e['modo']} ok={e['sucesso']} adb={len(cmds)} {unicos[:6]}")
json.dump(saida, open(sys.argv[2], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
