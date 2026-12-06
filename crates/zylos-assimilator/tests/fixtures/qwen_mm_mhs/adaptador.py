"""Contrato JSON das regras puras do protocolo MHS (hardware) do Qwen-MM-Plugins (F39.109, lote 4).

Entrada (stdin): {"funcao": str, ...argumentos}. Saída (stdout): {"resultado": ...}.
Funções (protocol.py, config.py e http_client.py; HTTP e msgpack de verdade ficam fora):
- normalize_device_summary: {"raw": qualquer, "adapter": str}
- normalize_meta: {"raw": qualquer, "id": str}
- check_read: {"meta": qualquer, "id": str, "capability": str} (meta passa por normalize_meta)
- check_write: {"meta": qualquer, "id": str, "capability": str, "params": objeto, "confirm": bool}
- command_accepted: {"payload": objeto, "where": str}
- format_number: {"valor": número}
- to_content_blocks: {"raw": qualquer, "where": str} (imagem só por `path`, que o host nunca vê)
- parse_adapter: {"raw": qualquer, "index": int} → campos do Adapter
- segment: {"valor": str}
O adaptador só confere tipos (`EntradaInvalidaError`) e chama o original sem mudar nada.
"""
import dataclasses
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
    for nome in ("__init__.py", "env.py", "content.py"):
        shutil.copy(os.path.join(FONTE, nome), os.path.join(sh, nome))
    pac = os.path.join(PACOTES, "qwen_mm_plugins_mhs")
    os.makedirs(pac, exist_ok=True)
    open(os.path.join(pac, "__init__.py"), "w").close()
    for nome in ("protocol.py", "config.py", "http_client.py"):
        shutil.copy(os.path.join(FONTE, nome), os.path.join(pac, nome))
    sys.path.insert(0, PACOTES)


montar()

from qwen_mm_plugins_mhs import config, http_client, protocol  # noqa: E402


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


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
    if f == "normalize_device_summary":
        return protocol.normalize_device_summary(d.get("raw"), texto(d, "adapter"))
    if f == "normalize_meta":
        return protocol.normalize_meta(d.get("raw"), texto(d, "id"))
    if f in ("check_read", "check_write"):
        meta = protocol.normalize_meta(d.get("meta"), texto(d, "id"))
        cap = texto(d, "capability")
        if f == "check_read":
            return protocol.check_read(meta, cap)
        params = d.get("params")
        if not isinstance(params, dict):
            raise EntradaInvalidaError("params precisa ser objeto")
        confirm = d.get("confirm")
        if not isinstance(confirm, bool):
            raise EntradaInvalidaError("confirm precisa ser true ou false")
        return protocol.check_write(meta, cap, params, confirm)
    if f == "command_accepted":
        payload = d.get("payload")
        if not isinstance(payload, dict):
            raise EntradaInvalidaError("payload precisa ser objeto")
        return protocol.command_accepted(payload, texto(d, "where"))
    if f == "format_number":
        v = d.get("valor")
        if isinstance(v, bool) or not isinstance(v, (int, float)):
            raise EntradaInvalidaError("valor precisa ser número")
        return protocol.format_number(v)
    if f == "to_content_blocks":
        return protocol.to_content_blocks(d.get("raw"), texto(d, "where"))
    if f == "parse_adapter":
        i = d.get("index")
        if not isinstance(i, int) or isinstance(i, bool):
            raise EntradaInvalidaError("index precisa ser inteiro")
        return dataclasses.asdict(config._parse_adapter(d.get("raw"), i))
    if f == "segment":
        return http_client.segment(texto(d, "valor"))
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.load(sys.stdin)
    print(json.dumps({"resultado": limpo(rodar(d))}, ensure_ascii=False))


if __name__ == "__main__":
    main()
