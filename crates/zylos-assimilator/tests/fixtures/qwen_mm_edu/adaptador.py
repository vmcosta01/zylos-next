"""Contrato JSON dos checks de texto do `edu-agent` do Qwen-MM-Plugins (F39.109, lote 5).

Entrada (stdin): {"funcao": "check_<nome>", "arquivos": {caminho relativo a `dist`: texto}}
(um nível acima é aceito, como "../STORYBOARD.md").
Saída (stdout): {"resultado": {"saida": texto impresso, "codigo": código de saída}}.
O adaptador monta os arquivos numa pasta `dist` temporária, roda o `main()` do check com
`sys.argv = [check, "dist"]` a partir da pasta pai (os caminhos impressos ficam relativos) e
devolve o que ele imprimiu e o código. Só confere tipos (`EntradaInvalidaError`).
"""
import contextlib
import importlib
import io
import json
import os
import sys
import tempfile

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, "original") if os.path.isdir(os.path.join(AQUI, "original")) else AQUI
CHECKS = (
    "asset_mirror", "no_glass", "animation_on_timeline", "chromosome_example", "katex_cjk",
    "scene_coverage", "caption_overflow", "composition_format", "svg_filter_bbox",
    "circuit_inventory",
)


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def caminho_ok(rel):
    # Aceita um nível acima de `dist` ("../STORYBOARD.md"): alguns checks leem o projeto.
    if rel.startswith("../"):
        rel = rel[3:]
    partes = rel.replace("\\", "/").split("/")
    return rel and not rel.startswith("/") and ".." not in partes and "" not in partes and "\x00" not in rel


def rodar(d):
    funcao = d.get("funcao")
    if not isinstance(funcao, str) or not funcao.startswith("check_") or funcao[6:] not in CHECKS:
        raise FuncaoDesconhecidaError(f"função desconhecida: {funcao!r}")
    arquivos = d.get("arquivos")
    if not isinstance(arquivos, dict):
        raise EntradaInvalidaError("arquivos precisa ser objeto")
    for rel, texto in arquivos.items():
        if not caminho_ok(rel):
            raise EntradaInvalidaError(f"caminho inválido: {rel!r}")
        if not isinstance(texto, str):
            raise EntradaInvalidaError(f"conteúdo de {rel!r} precisa ser texto")
    sys.path.insert(0, FONTE)
    mod = importlib.import_module(funcao)
    with tempfile.TemporaryDirectory() as raiz:
        dist = os.path.join(raiz, "dist")
        os.makedirs(dist)
        for rel, texto in arquivos.items():
            alvo = os.path.join(dist, rel)
            if os.path.isdir(alvo):
                raise EntradaInvalidaError(f"caminho inválido: {rel!r}")
            os.makedirs(os.path.dirname(alvo), exist_ok=True)
            with open(alvo, "w", encoding="utf-8", newline="") as f:
                f.write(texto)
        antes = os.getcwd()
        os.chdir(raiz)
        saida = io.StringIO()
        try:
            sys.argv = [funcao, "dist"]
            with contextlib.redirect_stdout(saida):
                codigo = mod.main()
        finally:
            os.chdir(antes)
    return {"saida": saida.getvalue(), "codigo": codigo}


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": rodar(d)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
