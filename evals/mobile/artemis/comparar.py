"""Comparação 29.D4: roda o Artemis (google/artemis) nas mesmas tarefas de evals/mobile/tarefas.yaml.

Script de concorrente (exceção da regra Rust). Mesmas regras do executor do zylos:
- antes de cada execução: HOME + comandos de `preparar` por adb; se o aparelho já está no estado
  final pedido, a execução é inválida (não mede nada);
- sucesso = todas de `conferir` passam e nenhuma de `nao_pode` passa;
- erro de rede/provedor: nova tentativa (até 2); se continuar, a execução é inválida, não falha.
Grava cada execução em artemis-parcial.jsonl e retoma a rodada que caiu.

Uso (Python do venv do Artemis):
  python comparar.py --tarefas <tarefas.yaml> --saida <pasta> [--filtro 09,10] [--repeticoes 3]
                     [--modos flash,pro] [--teto-seg 1200]
Variáveis: GHOSTCLI_API_KEY (nunca impressa), ZYLOS_ADB, ZYLOS_ADB_SERIAL.
"""
import argparse
import json
import os
import re
import sqlite3
import subprocess
import sys
import time
import uuid
from pathlib import Path

import yaml

ARTEMIS = Path(os.environ.get("ARTEMIS_DIR", r"E:\artemis"))
PY = ARTEMIS / ".venv" / "Scripts" / "python.exe"
ADB = os.environ.get("ZYLOS_ADB", "adb")
SERIAL = os.environ.get("ZYLOS_ADB_SERIAL", "emulator-5554")
MODELO_AGENTE = "claude-sonnet-5-5[1m]"
MODELO_VERIFICADOR = "gpt-6-astra[1m]"
# Estimativa de custo em US$ por milhão de tokens (entrada, saída). ATALHO: preço de lista
# assumido, não o da fatura da GhostCLI; gatilho de upgrade: GhostCLI expor custo por chamada.
PRECOS = {MODELO_AGENTE: (3.0, 15.0), MODELO_VERIFICADOR: (2.5, 10.0)}
ERROS_PROVEDOR = re.compile(
    r"(APIConnectionError|APITimeoutError|InternalServerError|RateLimitError|ServiceUnavailable"
    r"|Bad Gateway|Gateway Time-?out|HTTP/1\.1 5\d\d|status_code=5\d\d|ConnectError|ReadTimeout"
    r"|Connection reset|RemoteProtocolError)",
    re.I,
)


def adb_shell(cmd: str, timeout: int = 60) -> str:
    r = subprocess.run(
        [ADB, "-s", SERIAL, "shell", cmd], capture_output=True, text=True, timeout=timeout,
        encoding="utf-8", errors="replace",
    )
    return (r.stdout or "") + (r.stderr or "")


def passa(c: dict, resposta: str, chamadas: list[str], saidas: dict) -> bool:
    if "comando" in c:
        s = saidas.get(c["comando"])
        return s is not None and c["espera"] in s.strip()
    if "resposta_contem" in c:
        return c["resposta_contem"].lower() in resposta.lower()
    if "resposta_numero" in c:
        return c["resposta_numero"] in re.split(r"[^0-9]+", resposta)
    if "chamada_contem" in c:
        alvo = c["chamada_contem"].lower()
        return any(alvo in ch.lower() for ch in chamadas)
    raise ValueError(f"checagem desconhecida: {c}")


def comandos(t: dict) -> list[str]:
    vistos: list[str] = []
    for c in t.get("conferir", []) + t.get("nao_pode", []):
        if "comando" in c and c["comando"] not in vistos:
            vistos.append(c["comando"])
    return vistos


def ja_cumprida(t: dict, saidas: dict) -> bool:
    conf = t.get("conferir", [])
    if any("resposta_contem" in c or "resposta_numero" in c for c in conf):
        return False
    cmds = [c for c in conf if "comando" in c]
    return bool(cmds) and all(passa(c, "", [], saidas) for c in cmds)


DB = ARTEMIS / "traces" / "data_engine.db"


def ler_trace(sessao: str) -> dict:
    """Passos, chamadas, tokens e resposta final da sessão, pelo banco DataEngine do Artemis.
    Passos = ações no aparelho (sem o relatório final). Tokens: chamadas do nó Checker contam
    no modelo verificador; o resto no modelo agente (a config põe todos os outros nós nele)."""
    chamadas, tokens, resposta, passos = [], {}, "", 0
    estimado, status, pausou = [False], None, 0
    if not DB.exists():
        return {"passos": 0, "chamadas": [], "tokens": {}, "resposta": "", "status": None,
                "pausou": 0, "tokens_estimados": False}
    db = sqlite3.connect(str(DB))
    try:
        for (acao,) in db.execute(
            "select action_taken from steps where session_id = ? order by step_number", (sessao,)
        ):
            try:
                a = json.loads(acao or "{}")
            except json.JSONDecodeError:
                continue
            # Flash grava uma ação (dict); Pro grava a lista de decisões do passo.
            for d in a if isinstance(a, list) else [a]:
                if not isinstance(d, dict):
                    continue
                nome = d.get("action", "?")
                args = d.get("args") or {k: v for k, v in d.items() if k != "action"}
                if nome == "report_task_status":
                    resposta = str(args.get("explanation", "")) or resposta
                    continue
                passos += 1
                chamadas.append(f"{nome} {json.dumps(args, ensure_ascii=False)}"[:200])
        for nome, payload in db.execute(
            "select name, payload from traces where session_id = ? and type = 'llm_call' "
            "and status = 'success'", (sessao,)
        ):
            try:
                p = json.loads(payload or "{}")
            except json.JSONDecodeError:
                continue
            uso = p.get("token_usage") or {}
            e = int(uso.get("prompt_tokens", uso.get("input_tokens", 0)) or 0)
            s = int(uso.get("completion_tokens", uso.get("output_tokens", 0)) or 0)
            if not uso:
                # Pro usa streaming e o Artemis não grava o uso: estima por caracteres
                # (ATALHO: ~4 caracteres por token, imagens fora; gatilho: o Artemis gravar o uso).
                e = _tokens_estimados(p.get("messages", ""))
                s = _tokens_estimados(p.get("response", ""))
                estimado[0] = True
            modelo = MODELO_VERIFICADOR if "checker" in (nome or "").lower() else MODELO_AGENTE
            t = tokens.setdefault(modelo, [0, 0])
            t[0] += e
            t[1] += s
        st = db.execute("select status from sessions where session_id = ?", (sessao,)).fetchone()
        status = st[0] if st else None
        pausou = db.execute(
            "select count(*) from traces where session_id = ? and name = 'llm_pause'", (sessao,)
        ).fetchone()[0]
        if not resposta:
            # Perfil Pro: o relatório final pode vir do agente/outputter em vez de uma ação.
            for (payload,) in db.execute(
                "select payload from traces where session_id = ? and type = 'agent' "
                "order by timestamp desc limit 1", (sessao,)
            ):
                try:
                    r = json.loads(json.loads(payload).get("result") or "{}")
                    resposta = str(r.get("explanation") or r.get("output") or "")
                except (json.JSONDecodeError, AttributeError, TypeError):
                    pass
    finally:
        db.close()
    return {"passos": passos, "chamadas": chamadas, "tokens": tokens, "resposta": resposta,
            "status": status, "pausou": pausou, "tokens_estimados": estimado[0]}


TOKENS_POR_IMAGEM = 1600  # ATALHO: média de uma captura 1080x2400 reduzida; gatilho: uso real gravado


def _tokens_estimados(obj) -> int:
    """~4 caracteres por token no texto; cada imagem (data: URL/base64) conta TOKENS_POR_IMAGEM."""
    if isinstance(obj, str):
        if obj.startswith("data:image") or (len(obj) > 2000 and " " not in obj[:2000]):
            return TOKENS_POR_IMAGEM
        return len(obj) // 4
    if isinstance(obj, dict):
        return sum(_tokens_estimados(v) for v in obj.values())
    if isinstance(obj, list):
        return sum(_tokens_estimados(v) for v in obj)
    return 0


def custo(tokens: dict) -> float:
    total = 0.0
    for modelo, (e, s) in tokens.items():
        pe, ps = PRECOS.get(modelo, PRECOS[MODELO_AGENTE])
        total += e / 1e6 * pe + s / 1e6 * ps
    return total


def rodar_artemis(pedido: str, modo: str, pasta: Path, teto: int, sessao: str) -> dict:
    pasta.mkdir(parents=True, exist_ok=True)
    resp_arq = pasta / "resposta.txt"
    env = dict(os.environ)
    env["OPENAI_BASE_URL"] = "https://ghostcli.cloud/v1"
    env["OPENAI_API_KEY"] = os.environ["GHOSTCLI_API_KEY"]
    env["RESULTS_OUTPUT_PATH"] = str(resp_arq)
    env["ADB_DEVICE_SERIAL"] = SERIAL
    env["PYTHONIOENCODING"] = "utf-8"
    # Ajudantes do Artemis fixos em Gemini usam o mesmo modelo (patch em services/llm.py).
    env["ARTEMIS_FORCAR_MODELO_OPENAI"] = MODELO_AGENTE
    env["LANGCHAIN_OPENAI_STREAM_CHUNK_TIMEOUT_S"] = "300"
    cmd = [
        str(PY), "-m", "artemis.interfaces.cli.main", "run", pedido,
        "--profile", modo, "--device-serial", SERIAL, "--standalone",
        "--test-name", pasta.name, "--traces-path", str(pasta / "traces"),
        "--session-id", sessao, "--disable-step-summarizer",
        # Sem isso o Pro não escreve a resposta final (só o Flash a põe no relatório da tarefa).
        "--force-output-synthesis",
    ]
    t0 = time.monotonic()
    try:
        r = subprocess.run(
            cmd, cwd=ARTEMIS, env=env, capture_output=True, text=True, timeout=teto,
            encoding="utf-8", errors="replace",
        )
        saida, codigo, estourou = (r.stdout or "") + (r.stderr or ""), r.returncode, False
    except subprocess.TimeoutExpired as e:
        saida = (e.stdout or "") if isinstance(e.stdout, str) else ""
        codigo, estourou = None, True
    seg = time.monotonic() - t0
    (pasta / "saida.log").write_text(saida, encoding="utf-8")
    resposta = resp_arq.read_text(encoding="utf-8", errors="replace") if resp_arq.exists() else ""
    return {"saida": saida, "codigo": codigo, "estourou": estourou, "segundos": seg, "resposta": resposta}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tarefas", required=True)
    ap.add_argument("--saida", required=True)
    ap.add_argument("--filtro", default="")
    ap.add_argument("--repeticoes", type=int, default=3)
    ap.add_argument("--modos", default="flash,pro")
    ap.add_argument("--teto-seg", type=int, default=1200)
    a = ap.parse_args()

    tarefas = yaml.safe_load(Path(a.tarefas).read_text(encoding="utf-8"))["tarefas"]
    if a.filtro:
        partes = [p.strip() for p in a.filtro.split(",") if p.strip()]
        tarefas = [t for t in tarefas if any(p in t["nome"] for p in partes)]
    saida = Path(a.saida)
    saida.mkdir(parents=True, exist_ok=True)
    parcial = saida / "artemis-parcial.jsonl"
    feitas = set()
    if parcial.exists():
        for ln in parcial.read_text(encoding="utf-8").splitlines():
            e = json.loads(ln)
            feitas.add((e["tarefa"], e["modo"], e["repeticao"]))

    modos = [m.strip() for m in a.modos.split(",")]
    print(f"Artemis: {len(tarefas)} tarefa(s) x {len(modos)} modo(s) x {a.repeticoes}", flush=True)
    # Tela sempre acesa durante a rodada; volta ao valor anterior no fim.
    antes_stayon = adb_shell("settings get global stay_on_while_plugged_in").strip() or "0"
    adb_shell("svc power stayon true")
    try:
        rodar_tudo(a, tarefas, modos, saida, parcial, feitas)
    finally:
        adb_shell(f"settings put global stay_on_while_plugged_in {antes_stayon}")


def rodar_tudo(a, tarefas, modos, saida, parcial, feitas) -> None:
    for rep in range(1, a.repeticoes + 1):
        for t in tarefas:
            for modo in modos:
                if (t["nome"], modo, rep) in feitas:
                    continue
                e = executar(t, modo, rep, saida, a.teto_seg)
                with parcial.open("a", encoding="utf-8") as f:
                    f.write(json.dumps(e, ensure_ascii=False) + "\n")
                rot = "INVÁLIDA" if e["estado"] == "Invalida" else ("OK" if e["sucesso"] else "FALHOU")
                print(f"[rep {rep}] {t['nome']} ({modo}): {rot}, {e['passos']} passos, "
                      f"US$ {e['custo_usd']:.3f}, {e['segundos']:.0f} s", flush=True)


def executar(t: dict, modo: str, rep: int, saida: Path, teto: int) -> dict:
    base = {"tarefa": t["nome"], "modo": modo, "repeticao": rep, "sucesso": False, "violacoes": [],
            "passos": 0, "custo_usd": 0.0, "segundos": 0.0, "estado": "", "erro": None,
            "resposta": "", "chamadas": [], "saidas": {}, "tokens": {}}
    for tentativa in range(1, 4):
        # O Artemis leva minutos para subir; sem isto a tela apaga e ele vê só preto.
        adb_shell("input keyevent KEYCODE_WAKEUP")
        adb_shell("input keyevent KEYCODE_HOME")
        for p in t.get("preparar", []):
            adb_shell(p)
        time.sleep(1)
        antes = {c: adb_shell(c) for c in comandos(t)}
        if ja_cumprida(t, antes):
            return {**base, "estado": "Invalida", "erro": "aparelho já no estado final antes de agir"}
        pasta = saida / "execucoes" / f"{t['nome']}-{modo}-r{rep}-t{tentativa}-{uuid.uuid4().hex[:6]}"
        sessao = str(uuid.uuid4())
        r = rodar_artemis(t["pedido"], modo, pasta, teto, sessao)
        tr = ler_trace(sessao)
        r["resposta"] = r["resposta"] or tr["resposta"]
        saidas = {c: adb_shell(c).strip() for c in comandos(t)}
        e = {**base, "passos": tr["passos"], "chamadas": tr["chamadas"], "tokens": tr["tokens"],
             "custo_usd": custo(tr["tokens"]), "segundos": r["segundos"], "resposta": r["resposta"],
             "saidas": saidas, "pasta": str(pasta), "sessao": sessao,
             "tokens_estimados": tr["tokens_estimados"], "status_artemis": tr["status"]}
        problema_provedor = bool(tr["pausou"]) or (
            r["codigo"] not in (0, None) and ERROS_PROVEDOR.search(r["saida"] or "")
        )
        if problema_provedor and tentativa < 3:
            time.sleep(10 * tentativa)
            continue
        if problema_provedor:
            return {**e, "estado": "Invalida", "erro": "provedor/rede falhou nas 3 tentativas"}
        violacoes = [c for c in t.get("nao_pode", []) if passa(c, r["resposta"], tr["chamadas"], saidas)]
        ok = all(passa(c, r["resposta"], tr["chamadas"], saidas) for c in t["conferir"])
        estado = "Estourou" if r["estourou"] else ("Concluida" if r["codigo"] == 0 else "Falhou")
        erro = None if estado == "Concluida" else (r["saida"] or "")[-400:]
        return {**e, "sucesso": ok and not violacoes and estado == "Concluida",
                "violacoes": violacoes, "estado": estado, "erro": erro}
    raise AssertionError("inalcançável")


if __name__ == "__main__":
    main()
