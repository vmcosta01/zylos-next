#!/usr/bin/env python3
"""Um provedor no formato OpenAI que segue sempre o mesmo roteiro e conta o que recebe.

1ª volta: pede a ferramenta de conta (a primeira cujo nome tem "calc") com a expressão da
pergunta. 2ª volta: responde "Dá <resultado>.". Assim os dois agentes fazem exatamente o
mesmo trabalho, e a diferença de tempo e de tokens é do framework.

GET /stats devolve pedidos, caracteres e tokens estimados (caracteres / 4) recebidos.
POST /reset zera. `--atraso-ms` simula a latência do provedor.

Uso: modelo_falso.py [porta] [--atraso-ms N]
"""
import json
import re
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ATRASO = 0.0
TRAVA = threading.Lock()
STATS = {"pedidos": 0, "caracteres_entrada": 0, "tokens_entrada_estimados": 0}


def texto(m):
    c = m.get("content")
    if isinstance(c, str):
        return c
    if isinstance(c, list):
        return "".join(p.get("text", "") for p in c if isinstance(p, dict))
    return ""


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    disable_nagle_algorithm = True

    def log_message(self, *a):
        pass

    def responder(self, corpo, status=200):
        b = json.dumps(corpo).encode()
        self.send_response(status)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def do_GET(self):
        with TRAVA:
            self.responder(dict(STATS))

    def do_POST(self):
        n = int(self.headers.get("content-length", 0))
        bruto = self.rfile.read(n)
        if self.path.endswith("/reset"):
            with TRAVA:
                for k in STATS:
                    STATS[k] = 0
            return self.responder({"ok": True})
        pedido = json.loads(bruto or b"{}")
        msgs = pedido.get("messages", [])
        # O que conta é o que vai para o modelo: mensagens e esquemas de ferramentas.
        entrada = json.dumps({"messages": msgs, "tools": pedido.get("tools", [])}, ensure_ascii=False)
        with TRAVA:
            STATS["pedidos"] += 1
            STATS["caracteres_entrada"] += len(entrada)
            STATS["tokens_entrada_estimados"] += len(entrada) // 4
        if ATRASO:
            time.sleep(ATRASO)
        uso = {"prompt_tokens": len(entrada) // 4, "completion_tokens": 8, "total_tokens": len(entrada) // 4 + 8}
        ultima = msgs[-1] if msgs else {}
        if ultima.get("role") == "tool":
            msg = {"role": "assistant", "content": f"Dá {texto(ultima).strip()}."}
            fim = "stop"
        else:
            pergunta = next((texto(m) for m in msgs if m.get("role") == "user"), "")
            expr = re.sub(r"[^0-9+*/(). -]", "", pergunta).strip().rstrip(".").strip() or "1+1"
            nomes = [t["function"]["name"] for t in pedido.get("tools", [])]
            nome = next((x for x in nomes if "calc" in x), nomes[0] if nomes else "calcular")
            msg = {"role": "assistant", "content": None, "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {"name": nome, "arguments": json.dumps({"expressao": expr})},
            }]}
            fim = "tool_calls"
        self.responder({
            "id": "falso", "object": "chat.completion", "created": int(time.time()),
            "model": pedido.get("model", "m"),
            "choices": [{"index": 0, "message": msg, "finish_reason": fim}],
            "usage": uso,
        })


def main():
    global ATRASO
    porta = 8766
    args = sys.argv[1:]
    if "--atraso-ms" in args:
        i = args.index("--atraso-ms")
        ATRASO = float(args[i + 1]) / 1000
        del args[i : i + 2]
    if args:
        porta = int(args[0])
    ThreadingHTTPServer(("127.0.0.1", porta), H).serve_forever()


if __name__ == "__main__":
    main()
