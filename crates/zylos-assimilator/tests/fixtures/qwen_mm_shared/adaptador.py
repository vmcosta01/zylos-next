"""Contrato JSON das funções puras de `shared` do Qwen-MM-Plugins (F39.109, lote 1).

Entrada (stdin): {"funcao": str, ...argumentos}. Saída (stdout): {"resultado": ...}.
Funções: smart_resize, norm_to_pixel, budget_to_pixels, compute_dynamic_fps, parse_time,
format_timestamp, parse_grounding. O adaptador só confere os tipos dos argumentos (erro
`EntradaInvalidaError`) e chama o original sem mudar nada. Float não finito sai como texto
("nan", "inf", "-inf"), porque JSON não tem esses valores.
"""
import json
import math
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
if os.path.isdir(os.path.join(AQUI, "original")):
    sys.path.insert(0, os.path.join(AQUI, "original"))
    sys.path.insert(0, os.path.join(AQUI, "original", "grounding"))
else:
    # Na gravação o assimilador copia os arquivos soltos para uma pasta temporária: refaz o
    # pacote `shared` ali antes de importar.
    import shutil

    os.makedirs(os.path.join(AQUI, "shared"), exist_ok=True)
    for nome in ("__init__.py", "env.py", "image.py", "video.py", "syscmd.py"):
        shutil.copy(os.path.join(AQUI, nome), os.path.join(AQUI, "shared", nome))
    sys.path.insert(0, AQUI)

import logging  # noqa: E402

logging.disable(logging.CRITICAL)

from shared.env import IMAGE_BUDGET_TOKENS, VIDEO_BUDGET_TOKENS  # noqa: E402
from shared.image import budget_to_pixels, norm_to_pixel, smart_resize  # noqa: E402
from shared.video import compute_dynamic_fps, format_timestamp, parse_time  # noqa: E402
from grounding import parse_grounding  # noqa: E402


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def inteiro(d, k):
    v = d.get(k)
    if not isinstance(v, int) or isinstance(v, bool):
        raise EntradaInvalidaError(f"{k} precisa ser inteiro")
    return v


def numero(d, k):
    v = d.get(k)
    if not isinstance(v, (int, float)) or isinstance(v, bool):
        raise EntradaInvalidaError(f"{k} precisa ser número")
    return v


def texto(d, k):
    v = d.get(k)
    if not isinstance(v, str):
        raise EntradaInvalidaError(f"{k} precisa ser texto")
    return v


def limpo(v):
    if isinstance(v, float) and not math.isfinite(v):
        return "nan" if math.isnan(v) else ("inf" if v > 0 else "-inf")
    if isinstance(v, (list, tuple)):
        return [limpo(x) for x in v]
    if isinstance(v, dict):
        return {k: limpo(x) for k, x in v.items()}
    return v


def rodar(d):
    if not isinstance(d, dict):
        raise EntradaInvalidaError("a entrada precisa ser um objeto")
    f = d.get("funcao")
    if f == "smart_resize":
        kw = {}
        if "factor" in d:
            kw["factor"] = inteiro(d, "factor")
        return list(smart_resize(inteiro(d, "height"), inteiro(d, "width"), inteiro(d, "min_pixels"),
                                 inteiro(d, "max_pixels"), **kw))
    if f == "norm_to_pixel":
        bbox = d.get("bbox")
        if not isinstance(bbox, list) or any(not isinstance(x, int) or isinstance(x, bool) for x in bbox):
            raise EntradaInvalidaError("bbox precisa ser lista de inteiros")
        return norm_to_pixel(bbox, inteiro(d, "img_w"), inteiro(d, "img_h"))
    if f == "budget_to_pixels":
        tipo = texto(d, "tipo")
        if tipo not in ("imagem", "video"):
            raise EntradaInvalidaError("tipo precisa ser imagem ou video")
        mapa = IMAGE_BUDGET_TOKENS if tipo == "imagem" else VIDEO_BUDGET_TOKENS
        return budget_to_pixels(texto(d, "budget"), mapa)
    if f == "compute_dynamic_fps":
        return list(compute_dynamic_fps(numero(d, "duration"), numero(d, "native_fps"), inteiro(d, "min_frames"),
                                        inteiro(d, "max_frames"), numero(d, "default_fps")))
    if f == "parse_time":
        v = d.get("valor")
        if isinstance(v, bool) or not (v is None or isinstance(v, (int, float, str))):
            raise EntradaInvalidaError("valor precisa ser número, texto ou null")
        return parse_time(v)
    if f == "format_timestamp":
        return format_timestamp(numero(d, "seconds"), numero(d, "max_seconds"))
    if f == "parse_grounding":
        return parse_grounding(texto(d, "texto"), inteiro(d, "img_w"), inteiro(d, "img_h"))
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": limpo(rodar(d))}, ensure_ascii=False))


if __name__ == "__main__":
    main()
