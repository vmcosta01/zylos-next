"""Contrato JSON das partes puras do omni-video2note do Qwen-MM-Plugins (F39.109, lote 8).

Entrada (stdin): {"funcao": str, ...argumentos}. Saída (stdout): {"resultado": ...}.
Rede (modelo Omni), ffmpeg, Pillow e disco ficam fora: o zylos faz esses efeitos e o plugin
faz o resto. Funções:
- plain_evidence {"text"}; recover_json_object {"text"}; json_payload {"text"}
- normalize_understanding {"raw", "duration", "language"} -> VideoUnderstanding.to_dict()
- build_document {"raw", "understanding", "duration", "max_steps", "title"?} -> [plan, draft]
- coerce_score {"value", "maximum"}; normalize_schema_payload {"schema", "raw"}
- normalize_understanding_payload {"raw"}; clean_fact {"value"}; unique_text {"values"}
- deduplicate_events {"events": [TimedEvent]}
- validar {"schema", "raw"} -> Schema.parse(raw).to_dict()
- rate {"value"}; bounded_time {"timestamp", "duration"}; uniform_anchor_times {"duration","count"}
- step_window {"start","end","duration","padding"?}; sample_window_times {"start","end","duration","step","limit"}
- fine_sample_times {"center","duration","radius","step","limit"}
- candidate_times_r1 {"start","end","duration","padding","dense_step","limit"}
- candidate_times_r2 {"center","duration","radius","fine_step","limit"}
- hamming_distance {"left","right"}; histogram_similarity {"left","right"}; entropy {"values"}
- are_near_duplicates {"left","right" (QualityMetrics), "hash_distance"?, "histogram_threshold"?}
- has_cjk {"text"}; section_labels {"language"}; all_text {"draft"}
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
PIPE = ("schemas", "note_builder", "model_gateway", "media", "frame_selection", "image_quality",
        "rendering", "config", "omni_client", "artifacts")
SHARED = ("api_omni", "api_openai", "dashscope_upload", "env", "syscmd", "video")


def montar():
    sh = os.path.join(PACOTES, "shared")
    os.makedirs(sh, exist_ok=True)
    shutil.copy(os.path.join(FONTE, "shared_init.py"), os.path.join(sh, "__init__.py"))
    for nome in SHARED:
        shutil.copy(os.path.join(FONTE, nome + ".py"), os.path.join(sh, nome + ".py"))
    pac = os.path.join(PACOTES, "qwen_mm_plugins_omni_video2note")
    pipe = os.path.join(pac, "pipeline")
    os.makedirs(pipe, exist_ok=True)
    open(os.path.join(pac, "__init__.py"), "w").close()
    open(os.path.join(pipe, "__init__.py"), "w").close()
    for nome in PIPE:
        shutil.copy(os.path.join(FONTE, nome + ".py"), os.path.join(pipe, nome + ".py"))
    sys.path.insert(0, PACOTES)


montar()

from qwen_mm_plugins_omni_video2note.pipeline import (  # noqa: E402
    frame_selection, image_quality, media, model_gateway, note_builder, rendering, schemas)


class EntradaInvalidaError(Exception):
    pass


class FuncaoDesconhecidaError(Exception):
    pass


def campo(d, k):
    if k not in d:
        raise EntradaInvalidaError(f"falta {k}")
    return d[k]


def texto(d, k):
    v = campo(d, k)
    if not isinstance(v, str):
        raise EntradaInvalidaError(f"{k} precisa ser texto")
    return v


def numero(d, k):
    v = campo(d, k)
    if isinstance(v, bool) or not isinstance(v, (int, float)):
        raise EntradaInvalidaError(f"{k} precisa ser número")
    return v


def inteiro(d, k):
    v = campo(d, k)
    if isinstance(v, bool) or not isinstance(v, int):
        raise EntradaInvalidaError(f"{k} precisa ser inteiro")
    return v


def esquema(d):
    nome = texto(d, "schema")
    cls = getattr(schemas, nome, None)
    if not (isinstance(cls, type) and issubclass(cls, schemas.StrictSchema)):
        raise EntradaInvalidaError(f"schema desconhecido: {nome}")
    return cls


def limpo(v):
    if isinstance(v, float) and not math.isfinite(v):
        return "nan" if math.isnan(v) else ("inf" if v > 0 else "-inf")
    if dataclasses.is_dataclass(v) and not isinstance(v, type):
        return limpo(v.to_dict() if hasattr(v, "to_dict") else dataclasses.asdict(v))
    if isinstance(v, (list, tuple)):
        return [limpo(x) for x in v]
    if isinstance(v, dict):
        return {str(k): limpo(x) for k, x in v.items()}
    return v


def metricas(v):
    if not isinstance(v, dict):
        raise EntradaInvalidaError("métricas precisam ser objeto")
    return image_quality.QualityMetrics(**v)


def rodar(d):
    if not isinstance(d, dict):
        raise EntradaInvalidaError("a entrada precisa ser um objeto")
    f = d.get("funcao")
    nb, mg, me, fs, iq, rd = note_builder, model_gateway, media, frame_selection, image_quality, rendering
    if f == "plain_evidence":
        return nb.plain_evidence(texto(d, "text"))
    if f == "recover_json_object":
        return nb.recover_json_object(texto(d, "text"))
    if f == "json_payload":
        return mg._json_payload(texto(d, "text"))
    if f == "normalize_understanding":
        return nb.normalize_understanding(campo(d, "raw"), duration=numero(d, "duration"),
                                          language=texto(d, "language"))
    if f == "build_document":
        und = schemas.VideoUnderstanding.parse(campo(d, "understanding"))
        title = d.get("title")
        if title is not None and not isinstance(title, str):
            raise EntradaInvalidaError("title precisa ser texto")
        plan, draft = nb.build_document(campo(d, "raw"), und, duration=numero(d, "duration"),
                                        max_steps=inteiro(d, "max_steps"), title=title)
        return [plan, draft]
    if f == "coerce_score":
        return mg._coerce_score(campo(d, "value"), numero(d, "maximum"))
    if f == "normalize_schema_payload":
        return mg._normalize_schema_payload(esquema(d), campo(d, "raw"))
    if f == "normalize_understanding_payload":
        return mg._normalize_understanding_payload(campo(d, "raw"))
    if f == "clean_fact":
        return mg._clean_fact(texto(d, "value"))
    if f == "unique_text":
        v = campo(d, "values")
        if not isinstance(v, list) or not all(isinstance(x, str) for x in v):
            raise EntradaInvalidaError("values precisa ser lista de textos")
        return mg._unique_text(v)
    if f == "deduplicate_events":
        ev = campo(d, "events")
        if not isinstance(ev, list):
            raise EntradaInvalidaError("events precisa ser lista")
        return mg._deduplicate_events([schemas.TimedEvent.parse(e) for e in ev])
    if f == "validar":
        return esquema(d).parse(campo(d, "raw"))
    if f == "rate":
        return me._rate(campo(d, "value"))
    if f == "bounded_time":
        return me._bounded_time(numero(d, "timestamp"), numero(d, "duration"))
    if f == "uniform_anchor_times":
        return me.uniform_anchor_times(numero(d, "duration"), inteiro(d, "count"))
    if f == "step_window":
        extra = {"padding": numero(d, "padding")} if "padding" in d else {}
        return me.step_window(numero(d, "start"), numero(d, "end"), numero(d, "duration"), **extra)
    if f == "sample_window_times":
        return me.sample_window_times(numero(d, "start"), numero(d, "end"), numero(d, "duration"),
                                      numero(d, "step"), inteiro(d, "limit"))
    if f == "fine_sample_times":
        return me.fine_sample_times(numero(d, "center"), numero(d, "duration"), numero(d, "radius"),
                                    numero(d, "step"), inteiro(d, "limit"))
    if f == "candidate_times_r1":
        return fs.candidate_times_r1(numero(d, "start"), numero(d, "end"), numero(d, "duration"),
                                     numero(d, "padding"), numero(d, "dense_step"), inteiro(d, "limit"))
    if f == "candidate_times_r2":
        return fs.candidate_times_r2(numero(d, "center"), numero(d, "duration"), numero(d, "radius"),
                                     numero(d, "fine_step"), inteiro(d, "limit"))
    if f == "hamming_distance":
        return iq.hamming_distance(texto(d, "left"), texto(d, "right"))
    if f == "histogram_similarity":
        return iq.histogram_similarity(campo(d, "left"), campo(d, "right"))
    if f == "entropy":
        return iq._entropy(campo(d, "values"))
    if f == "are_near_duplicates":
        extra = {}
        if "hash_distance" in d:
            extra["hash_distance"] = inteiro(d, "hash_distance")
        if "histogram_threshold" in d:
            extra["histogram_threshold"] = numero(d, "histogram_threshold")
        return iq.are_near_duplicates(metricas(campo(d, "left")), metricas(campo(d, "right")), **extra)
    if f == "has_cjk":
        return rd._has_cjk(texto(d, "text"))
    if f == "section_labels":
        return rd._section_labels(texto(d, "language"))
    if f == "all_text":
        return rd._all_text(schemas.DocumentDraft.parse(campo(d, "draft")))
    raise FuncaoDesconhecidaError(f"função desconhecida: {f!r}")


def main():
    d = json.loads(sys.stdin.read())
    print(json.dumps({"resultado": limpo(rodar(d))}, ensure_ascii=False))


if __name__ == "__main__":
    main()
