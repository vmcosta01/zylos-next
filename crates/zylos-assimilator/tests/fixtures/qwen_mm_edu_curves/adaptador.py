"""Contrato JSON de `check_curves_rendered` do `edu-agent` (F39.109, lote 9c).

Entrada (stdin): {"funcao": "check_curves_rendered", "arquivos": {caminho relativo a `dist`:
texto}, "chrome": bool, "medicao": texto ou null, "stderr": texto, "falha": texto ou null,
"ffmpeg": bool, "quadros": {"<t com 3 casas>": PNG RGB 8 bits em base64, ou null}}.
Saída (stdout): {"resultado": {"saida": texto impresso, "codigo": código de saída}}.

O original roda um driver Node (puppeteer) que mede a página e o ffmpeg para tirar um quadro do
vídeo. Aqui nenhum dos dois roda: `medicao` é o que o driver teria impresso, `stderr` o erro dele,
`falha` a mensagem da exceção ao lançar o processo; `ffmpeg` diz se o ffmpeg foi achado e
`quadros` traz, para cada instante pedido, o quadro que o ffmpeg teria devolvido (PNG sem perda,
que vira os mesmos bytes rgb24). Assim a gravação cobre só a lógica Python em volta da medição.
"""
import base64
import contextlib
import importlib
import io
import json
import os
import struct
import sys
import tempfile
import zlib

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, "original") if os.path.isdir(os.path.join(AQUI, "original")) else AQUI


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def caminho_ok(rel):
    partes = rel.replace("\\", "/").split("/")
    return rel and not rel.startswith("/") and ".." not in partes and "" not in partes and "\x00" not in rel


def png_rgb(dados):
    """Decodifica PNG RGB 8 bits sem entrelaçamento: (largura, altura, bytes rgb24)."""
    if dados[:8] != b"\x89PNG\r\n\x1a\n":
        raise EntradaInvalidaError("quadro não é PNG")
    pos, ihdr, idat = 8, None, b""
    while pos + 8 <= len(dados):
        n, tipo = struct.unpack(">I4s", dados[pos:pos + 8])
        corpo = dados[pos + 8:pos + 8 + n]
        if tipo == b"IHDR":
            ihdr = struct.unpack(">IIBBBBB", corpo)
        elif tipo == b"IDAT":
            idat += corpo
        elif tipo == b"IEND":
            break
        pos += 12 + n
    if ihdr is None or ihdr[2] != 8 or ihdr[3] != 2 or ihdr[6] != 0:
        raise EntradaInvalidaError("quadro precisa ser PNG RGB 8 bits sem entrelaçamento")
    w, h = ihdr[0], ihdr[1]
    try:
        cru = zlib.decompress(idat)
    except zlib.error:
        raise EntradaInvalidaError("quadro PNG corrompido")
    linha = w * 3
    if len(cru) != h * (linha + 1):
        raise EntradaInvalidaError("quadro PNG corrompido")
    out = bytearray(h * linha)
    ant = bytearray(linha)
    for y in range(h):
        f = cru[y * (linha + 1)]
        lin = bytearray(cru[y * (linha + 1) + 1:(y + 1) * (linha + 1)])
        if f == 0:
            out[y * linha:(y + 1) * linha] = lin
            ant = lin
            continue
        for i in range(linha):
            a = lin[i - 3] if i >= 3 else 0
            b = ant[i]
            c = ant[i - 3] if i >= 3 else 0
            if f == 0:
                p = 0
            elif f == 1:
                p = a
            elif f == 2:
                p = b
            elif f == 3:
                p = (a + b) // 2
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                p = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
            else:
                raise EntradaInvalidaError("quadro PNG corrompido")
            lin[i] = (lin[i] + p) & 0xFF
        out[y * linha:(y + 1) * linha] = lin
        ant = lin
    return w, h, bytes(out)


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
    if funcao != "check_curves_rendered":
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
    ffmpeg = d.get("ffmpeg", True)
    quadros = d.get("quadros", {})
    if not isinstance(chrome, bool) or not isinstance(ffmpeg, bool):
        raise EntradaInvalidaError("chrome e ffmpeg precisam ser booleanos")
    if medicao is not None and not isinstance(medicao, str):
        raise EntradaInvalidaError("medicao precisa ser texto ou null")
    if not isinstance(stderr, str):
        raise EntradaInvalidaError("stderr precisa ser texto")
    if falha is not None and not isinstance(falha, str):
        raise EntradaInvalidaError("falha precisa ser texto ou null")
    if not isinstance(quadros, dict):
        raise EntradaInvalidaError("quadros precisa ser objeto")
    decodificados = {}
    for k, v in quadros.items():
        if v is None:
            decodificados[k] = None
            continue
        if not isinstance(v, str):
            raise EntradaInvalidaError("quadro precisa ser texto base64 ou null")
        try:
            bruto = base64.b64decode(v, validate=True)
        except Exception:
            raise EntradaInvalidaError("quadro com base64 inválido")
        decodificados[k] = png_rgb(bruto)

    sys.path.insert(0, FONTE)
    mod = importlib.import_module(funcao)
    mod.find_chrome = lambda: "/chrome" if chrome else None
    mod.build_node_env = lambda: {}
    mod.subprocess = _Subprocess(medicao, stderr, falha)
    mod.which = lambda nome: ("/usr/bin/" + nome) if (nome == "ffmpeg" and ffmpeg) else None

    def extract_frame(video, t):
        q = decodificados.get(f"{t:.3f}")
        if q is None:
            return None
        w, h, data = q
        # Como o original: o ffmpeg devolve w*h*3 bytes e o check só aceita >= 1920*1080*3.
        if len(data) < mod.FRAME_W * mod.FRAME_H * 3:
            return None
        return (mod.FRAME_W, mod.FRAME_H, data[:mod.FRAME_W * mod.FRAME_H * 3])

    mod.extract_frame = extract_frame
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
