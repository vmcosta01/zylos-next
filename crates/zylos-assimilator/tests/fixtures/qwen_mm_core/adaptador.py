"""Contrato JSON das partes puras do `core` do Qwen-MM-Plugins (F39.109, lote 2).

Entrada (stdin): {"funcao": str, ...argumentos}. Saída (stdout): {"resultado": ...}.
Funções:
- media_info: {"path": str, "probe": objeto do ffprobe, "raw": bool?, "erro_probe": str?} →
  os blocos de texto da ferramenta `media_info`. O ffprobe roda fora (no zylos, pelos
  executores da F17); aqui `probe_media` devolve o `probe` dado, ou lança RuntimeError com
  `erro_probe`. `require_file` só recusa caminho vazio (quem chama já conferiu o arquivo).
- parse_srt / parse_vtt: {"texto": str} → lista de [carimbo, texto].
- parse_pages: {"pages": str, "total": int} → índices de página (base 0).
O adaptador só confere tipos (`EntradaInvalidaError`) e chama o original sem mudar nada.
"""
import json
import os
import shutil
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, "original") if os.path.isdir(os.path.join(AQUI, "original")) else AQUI
PACOTES = os.path.join(AQUI, "_pacotes") if FONTE != AQUI else AQUI


def montar():
    """Refaz os pacotes do original a partir dos arquivos soltos."""
    sh = os.path.join(PACOTES, "shared")
    os.makedirs(sh, exist_ok=True)
    for nome in ("__init__.py", "env.py", "image.py", "video.py", "syscmd.py", "content.py"):
        shutil.copy(os.path.join(FONTE, nome), os.path.join(sh, nome))
    core = os.path.join(PACOTES, "qwen_mm_plugins_core")
    for sub in ("readers", "renderers"):
        os.makedirs(os.path.join(core, sub), exist_ok=True)
    open(os.path.join(core, "__init__.py"), "w").close()
    open(os.path.join(core, "readers", "__init__.py"), "w").close()
    shutil.copy(os.path.join(FONTE, "media_info.py"), os.path.join(core, "readers", "media_info.py"))
    shutil.copy(os.path.join(FONTE, "renderers__init__.py"), os.path.join(core, "renderers", "__init__.py"))
    for nome in ("code.py", "subtitle.py"):
        shutil.copy(os.path.join(FONTE, nome), os.path.join(core, "renderers", nome))
    sys.path.insert(0, PACOTES)


montar()

from shared import content  # noqa: E402
from qwen_mm_plugins_core.readers import media_info  # noqa: E402
from qwen_mm_plugins_core.renderers import parse_pages  # noqa: E402
from qwen_mm_plugins_core.renderers import subtitle  # noqa: E402


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def texto(d, k):
    v = d.get(k)
    if not isinstance(v, str):
        raise EntradaInvalidaError(f"{k} precisa ser texto")
    return v


def rodar(d):
    if not isinstance(d, dict):
        raise EntradaInvalidaError("a entrada precisa ser um objeto")
    f = d.get("funcao")
    if f == "media_info":
        path = texto(d, "path")
        probe = d.get("probe")
        erro = d.get("erro_probe")
        if erro is not None and not isinstance(erro, str):
            raise EntradaInvalidaError("erro_probe precisa ser texto")
        if erro is None and not isinstance(probe, dict):
            raise EntradaInvalidaError("probe precisa ser objeto")
        raw = d.get("raw", False)
        if not isinstance(raw, bool):
            raise EntradaInvalidaError("raw precisa ser true ou false")

        def probe_media(_p):
            if erro is not None:
                raise RuntimeError(erro)
            return probe

        media_info.probe_media = probe_media
        media_info.require_file = lambda p: content.require_file(p) if not p else None
        return media_info.handle({"path": path, "raw": raw})
    if f in ("parse_srt", "parse_vtt"):
        t = texto(d, "texto")
        fn = subtitle._parse_srt if f == "parse_srt" else subtitle._parse_vtt
        return [list(e) for e in fn(t)]
    if f == "parse_pages":
        total = d.get("total")
        if not isinstance(total, int) or isinstance(total, bool):
            raise EntradaInvalidaError("total precisa ser inteiro")
        return parse_pages(texto(d, "pages"), total)
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": rodar(d)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
