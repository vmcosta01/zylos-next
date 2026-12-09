"""Contrato JSON dos checks de texto do `edu-agent` do Qwen-MM-Plugins (F39.109, lote 6).

Entrada (stdin): {"funcao": "check_<nome>", "arquivos": {caminho relativo a `dist`: texto}}
(um nível acima é aceito, como "../STORYBOARD.md").
Saída (stdout): {"resultado": {"saida": texto impresso, "codigo": código de saída}}.
O adaptador monta os arquivos numa pasta `dist` temporária, roda o `main()` do check com
`sys.argv = [check, "dist"]` a partir da pasta pai (os caminhos impressos ficam relativos) e
devolve o que ele imprimiu e o código. Só confere tipos (`EntradaInvalidaError`).
Caminhos que dependem da máquina (`sys.executable` e a pasta dos scripts, que o
frac_unrendered imprime nas dicas) viram "python3" e "scripts" para a gravação ficar estável.
"""
import contextlib
import importlib
import io
import json
import os
import sys
import tempfile
from pathlib import Path

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, "original") if os.path.isdir(os.path.join(AQUI, "original")) else AQUI
CHECKS = (
    "caption_position",
    "caption_safe_zone",
    "caption_size",
    "cjk_font",
    "composition_root_id",
    "frac_unrendered",
    "katex_escaping",
    "no_hidden_content",
    "root_compositions",
    "scene_layout",
    "scene_overflow",
    "svg_height_bound",
    "svg_label_overlap",
    "svg_node_graph",
    "svg_transform_anim",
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
    texto = saida.getvalue()
    pasta = str(Path(mod.__file__).resolve().parent)
    texto = texto.replace(f"{sys.executable} {pasta}", "python3 scripts").replace(pasta, "scripts")
    return {"saida": texto, "codigo": codigo}


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": rodar(d)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
