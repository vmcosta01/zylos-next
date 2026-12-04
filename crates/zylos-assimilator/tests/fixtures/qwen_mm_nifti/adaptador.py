"""Contrato JSON das partes puras do plugin `nifti` do Qwen-MM-Plugins (F39.109, lote 3).

Entrada (stdin): {"funcao": str, ...argumentos}. Saída (stdout): {"resultado": ...}.
Funções (todas de renderers/nifti.py; a leitura do .nii e o desenho ficam fora):
- resolve_slice_indices: {"axis_size": int, "opts": objeto} → [modo, pedido, índices, posições]
- sample_stride: {"shape": [int, int, int]} → int
- parse_volumes: {"volumes": qualquer, "total": int} → índices base 0
- resolve_intensity: {"valores": [números], "estatisticas": objeto, "opts": objeto} → objeto
- intensity_text: {"config": objeto, "slices": int, "retornadas": int|null} → texto
- format_number: {"valor": número|null} → texto
O adaptador só confere tipos (`EntradaInvalidaError`) e chama o original sem mudar nada.
Float não finito sai como texto ("nan", "inf", "-inf"); tupla sai como lista.
"""
import json
import math
import os
import shutil
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, "original") if os.path.isdir(os.path.join(AQUI, "original")) else AQUI
PACOTES = os.path.join(AQUI, "_pacotes") if FONTE != AQUI else AQUI


def montar():
    sh = os.path.join(PACOTES, "shared")
    os.makedirs(sh, exist_ok=True)
    for nome in ("__init__.py", "env.py"):
        shutil.copy(os.path.join(FONTE, nome), os.path.join(sh, nome))
    pac = os.path.join(PACOTES, "qwen_mm_plugins_nifti")
    os.makedirs(os.path.join(pac, "renderers"), exist_ok=True)
    open(os.path.join(pac, "__init__.py"), "w").close()
    open(os.path.join(pac, "renderers", "__init__.py"), "w").close()
    shutil.copy(os.path.join(FONTE, "metadata.py"), os.path.join(pac, "metadata.py"))
    shutil.copy(os.path.join(FONTE, "nifti.py"), os.path.join(pac, "renderers", "nifti.py"))
    sys.path.insert(0, PACOTES)


montar()

import numpy as np  # noqa: E402

from qwen_mm_plugins_nifti.renderers import nifti  # noqa: E402


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def inteiro(d, k):
    v = d.get(k)
    if not isinstance(v, int) or isinstance(v, bool):
        raise EntradaInvalidaError(f"{k} precisa ser inteiro")
    return v


def objeto(d, k):
    v = d.get(k)
    if not isinstance(v, dict):
        raise EntradaInvalidaError(f"{k} precisa ser objeto")
    return v


def limpo(v):
    if isinstance(v, (np.floating, np.integer)):
        v = v.item()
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
    if f == "resolve_slice_indices":
        return nifti._resolve_slice_indices(inteiro(d, "axis_size"), objeto(d, "opts"))
    if f == "sample_stride":
        s = d.get("shape")
        if not isinstance(s, list) or len(s) != 3 or any(not isinstance(x, int) or isinstance(x, bool) or x < 1 for x in s):
            raise EntradaInvalidaError("shape precisa ser 3 inteiros positivos")
        return nifti._sample_stride(tuple(s))
    if f == "parse_volumes":
        return nifti._parse_volumes(d.get("volumes"), inteiro(d, "total"))
    if f == "resolve_intensity":
        vals = d.get("valores")
        if not isinstance(vals, list) or any(not isinstance(x, (int, float)) or isinstance(x, bool) for x in vals):
            raise EntradaInvalidaError("valores precisa ser lista de números")
        arr = np.asarray(vals, dtype=np.float64)
        arr = arr[np.isfinite(arr)]
        return nifti._resolve_intensity(arr, objeto(d, "estatisticas"), objeto(d, "opts"))
    if f == "intensity_text":
        r = d.get("retornadas")
        if r is not None and (not isinstance(r, int) or isinstance(r, bool)):
            raise EntradaInvalidaError("retornadas precisa ser inteiro ou null")
        return nifti._intensity_text(objeto(d, "config"), inteiro(d, "slices"), r)
    if f == "format_number":
        v = d.get("valor")
        if v is not None and (not isinstance(v, (int, float)) or isinstance(v, bool)):
            raise EntradaInvalidaError("valor precisa ser número ou null")
        return nifti._format_number(v)
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": limpo(rodar(d))}, ensure_ascii=False))


if __name__ == "__main__":
    main()
