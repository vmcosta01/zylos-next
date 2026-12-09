"""Contrato JSON da leitura de NIfTI do plugin `nifti` do Qwen-MM-Plugins (F39.109, lote 7).

Entrada (stdin): {"funcao": str, "arquivo": {"nome": str, "b64": str}, ...}. Saída: {"resultado": ...}.
O adaptador grava os bytes num arquivo temporário com o nome pedido (o nibabel escolhe o
formato pela extensão: .nii ou .nii.gz) e chama o original sem mudar nada.
Funções:
- metadados: load_image + header_metadata → {"orientacao": [[eixo, sentido]...], "metadados": {...}}
- render: render(caminho, **opts) com {"opts": objeto}. O desenho final da imagem
  (`labeled_image`, que redimensiona e codifica em PNG/JPEG pelo `shared.image`) é trocado por
  um bloco com os pixels em tons de cinza crus: {"type": "image", "forma": [altura, largura],
  "pixels_b64": bytes uint8 linha a linha}. O zylos codifica a imagem com o pipeline dele.
  Opcional: "limite_exato" e "max_amostras" trocam MAX_EXACT_VOLUME_BYTES e
  MAX_INTENSITY_SAMPLES (para exercitar a amostragem sem volumes de 64 MB).
- Em `metadados`, max_obliquity_degrees sai arredondado a 9 casas: o np.arccos do original muda
  o último bit conforme a CPU (SVML com AVX-512 ou libm), então o valor cru não é estável.
Float não finito sai como texto ("nan", "inf", "-inf"); tupla sai como lista.
"""
import base64
import json
import math
import os
import shutil
import sys
import tempfile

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

from qwen_mm_plugins_nifti import metadata  # noqa: E402
from qwen_mm_plugins_nifti.renderers import nifti  # noqa: E402


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def bloco_cru(label, image, budget="large"):
    a = np.asarray(image, dtype=np.uint8)
    h, w = a.shape
    return [
        {"type": "text", "text": f"{label} {h}x{w} (HxW)"},
        {"type": "image", "forma": [h, w], "pixels_b64": base64.b64encode(a.tobytes()).decode()},
    ]


nifti.labeled_image = bloco_cru


def arquivo(d, pasta):
    a = d.get("arquivo")
    if not isinstance(a, dict) or not isinstance(a.get("nome"), str) or not isinstance(a.get("b64"), str):
        raise EntradaInvalidaError("arquivo precisa ser {nome, b64}")
    nome = os.path.basename(a["nome"])
    if not nome or nome in (".", ".."):
        raise EntradaInvalidaError("nome inválido")
    try:
        dados = base64.b64decode(a["b64"], validate=True)
    except Exception:
        raise EntradaInvalidaError("b64 inválido")
    caminho = os.path.join(pasta, nome)
    with open(caminho, "wb") as f:
        f.write(dados)
    return caminho


def limpo(v):
    if isinstance(v, (np.floating, np.integer, np.bool_)):
        v = v.item()
    if isinstance(v, float) and not math.isfinite(v):
        return "nan" if math.isnan(v) else ("inf" if v > 0 else "-inf")
    if isinstance(v, np.ndarray):
        v = v.tolist()
    if isinstance(v, (list, tuple)):
        return [limpo(x) for x in v]
    if isinstance(v, dict):
        return {k: limpo(x) for k, x in v.items()}
    return v


def rodar(d, pasta):
    if not isinstance(d, dict):
        raise EntradaInvalidaError("a entrada precisa ser um objeto")
    for chave, nome in (("limite_exato", "MAX_EXACT_VOLUME_BYTES"), ("max_amostras", "MAX_INTENSITY_SAMPLES")):
        if chave in d:
            v = d[chave]
            if not isinstance(v, int) or isinstance(v, bool) or v < 1:
                raise EntradaInvalidaError(f"{chave} precisa ser inteiro positivo")
            setattr(nifti, nome, v)
    f = d.get("funcao")
    if f == "metadados":
        img = metadata.load_image(arquivo(d, pasta))
        orientacao, meta = metadata.header_metadata(img)
        # np.arccos muda o último bit conforme a CPU (SVML com AVX-512 ou libm): 9 casas bastam
        meta["max_obliquity_degrees"] = round(meta["max_obliquity_degrees"], 9)
        return {"orientacao": orientacao, "metadados": meta}
    if f == "render":
        opts = d.get("opts", {})
        if not isinstance(opts, dict):
            raise EntradaInvalidaError("opts precisa ser objeto")
        return nifti.render(arquivo(d, pasta), **opts)
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.load(sys.stdin)
    with tempfile.TemporaryDirectory() as pasta:
        try:
            r = limpo(rodar(d, pasta))
        except Exception as e:
            # o caminho temporário muda a cada execução: tira das mensagens
            e.args = tuple(a.replace(pasta + os.sep, "").replace(pasta, "") if isinstance(a, str) else a for a in e.args)
            raise
    print(json.dumps({"resultado": r}, ensure_ascii=False))


if __name__ == "__main__":
    main()
