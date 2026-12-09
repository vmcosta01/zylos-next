"""Contrato JSON dos checks do `edu-agent` que medem a página no Chrome (F39.109, lote 9).

Entrada (stdin): {"funcao": "check_<nome>", "arquivos": {caminho relativo a `dist`: texto},
"chrome": bool, "medicao": texto ou null, "stderr": texto, "falha": texto ou null}.
Saída (stdout): {"resultado": {"saida": texto impresso, "codigo": código de saída}}.

O original roda um driver Node (puppeteer) que imprime um JSON com as medidas. Aqui o driver
não roda: `chrome` diz se o Chrome foi achado, `medicao` é o que o driver teria impresso
(stdout), `stderr` o erro dele e `falha` a mensagem da exceção ao lançar o processo (null se
lançou). Assim a gravação cobre só a lógica Python em volta da medição; a medição em si (o
JavaScript dentro da página) é a mesma nos dois lados.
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
CHECKS = ("scene_fit", "render_overlap", "smooth_curve_render", "circuit_closed")


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def caminho_ok(rel):
    partes = rel.replace("\\", "/").split("/")
    return rel and not rel.startswith("/") and ".." not in partes and "" not in partes and "\x00" not in rel


class _Proc:
    def __init__(self, stdout, stderr):
        self.stdout = stdout
        self.stderr = stderr
        self.returncode = 0


class _Subprocess:
    """Troca o `subprocess` do módulo: devolve a medição dada em vez de rodar o Node."""

    def __init__(self, medicao, stderr, falha):
        self.medicao, self.stderr, self.falha = medicao, stderr, falha

    def run(self, cmd, **kw):
        if self.falha is not None:
            raise RuntimeError(self.falha)
        return _Proc(self.medicao, self.stderr)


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
    chrome = d.get("chrome", True)
    medicao = d.get("medicao", "")
    stderr = d.get("stderr", "")
    falha = d.get("falha")
    if not isinstance(chrome, bool):
        raise EntradaInvalidaError("chrome precisa ser booleano")
    if medicao is not None and not isinstance(medicao, str):
        raise EntradaInvalidaError("medicao precisa ser texto ou null")
    if not isinstance(stderr, str):
        raise EntradaInvalidaError("stderr precisa ser texto")
    if falha is not None and not isinstance(falha, str):
        raise EntradaInvalidaError("falha precisa ser texto ou null")
    sys.path.insert(0, FONTE)
    mod = importlib.import_module(funcao)
    mod.find_chrome = lambda: "/chrome" if chrome else None
    mod.build_node_env = lambda: {}
    mod.subprocess = _Subprocess(medicao, stderr, falha)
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
            with contextlib.redirect_stdout(saida), contextlib.redirect_stderr(io.StringIO()):
                codigo = mod.main()
        finally:
            os.chdir(antes)
    return {"saida": saida.getvalue(), "codigo": codigo}


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": rodar(d)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
