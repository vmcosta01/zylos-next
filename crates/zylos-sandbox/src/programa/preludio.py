import json as _json, os as _os, sys as _sys, traceback as _tb

_M = "\x1eZYLOS "
_seq = [0]


class ErroFerramenta(Exception):
    def __init__(self, ferramenta, mensagem):
        super().__init__(f"{ferramenta}: {mensagem}")
        self.ferramenta = ferramenta


def _enviar(o):
    _sys.stdout.write(_M + _json.dumps(o, ensure_ascii=False, default=str) + "\n")
    _sys.stdout.flush()


def _receber():
    l = _sys.stdin.readline()
    if not l:
        raise RuntimeError("o zylos não respondeu (tempo total do programa esgotado)")
    return _json.loads(l)


def _lote(chamadas):
    ids, lote = [], []
    for nome, args in chamadas:
        _seq[0] += 1
        ids.append(_seq[0])
        lote.append({"id": _seq[0], "nome": nome, "args": args})
    _enviar({"t": "chamar", "lote": lote})
    r = {x["id"]: x for x in _receber()["lote"]}
    return [(c[0], r.get(i, {"ok": False, "erro": "sem resposta"})) for c, i in zip(chamadas, ids)]


def _args(posicional, nomeados):
    if posicional is not None and nomeados:
        raise TypeError("passe um dicionário ou argumentos nomeados, não os dois")
    return posicional if posicional is not None else nomeados


def _valor(nome, x):
    if x.get("ok"):
        return x.get("valor")
    raise ErroFerramenta(nome, x.get("erro"))


class _Caminho:
    def __init__(self, p):
        self._p = p

    def __getattr__(self, k):
        if k.startswith("__"):
            raise AttributeError(k)
        return _Caminho(f"{self._p}.{k}")

    def __call__(self, _a=None, **kw):
        nome, x = _lote([(self._p, _args(_a, kw))])[0]
        return _valor(nome, x)

    def pedido(self, _a=None, **kw):
        """Prepara a chamada para zylos.paralelo([...]) sem executar."""
        return (self._p, _args(_a, kw))


class _Zylos:
    def __getattr__(self, k):
        if k.startswith("__"):
            raise AttributeError(k)
        return _Caminho(k)

    def paralelo(self, pedidos):
        """Roda várias chamadas de uma vez: zylos.paralelo([zylos.web.ler.pedido(url=u) for u in urls])."""
        lista = [(p[0], p[1] if len(p) > 1 and p[1] is not None else {}) for p in pedidos]
        return [_valor(n, x) for n, x in _lote(lista)]

    def responder(self, valor):
        """Define o resultado do programa (o mesmo que `resultado = valor`)."""
        _g["resultado"] = valor


zylos = _Zylos()
_os.chdir("/work")
_sys.path.insert(0, "/work")
_arq = _sys.argv[1]
_g = {"__name__": "__main__", "__file__": "programa.py", "zylos": zylos, "ErroFerramenta": ErroFerramenta}
try:
    exec(compile(open(_arq).read(), "programa.py", "exec"), _g)
    _fim = {"t": "fim", "valor": _g.get("resultado")}
except BaseException as e:  # noqa: B902 (o erro do programa vai inteiro para o modelo)
    _ex = _tb.format_exception(type(e), e, e.__traceback__)
    _pilha = "".join(l for l in _ex if "<string>" not in l)
    _fim = {"t": "erro", "nome": type(e).__name__, "mensagem": str(e), "pilha": _pilha}
try:
    _enviar(_fim)
except (TypeError, ValueError):
    _enviar({"t": "fim", "valor": repr(_fim.get("valor"))})
try:
    _receber()
except Exception:
    pass
