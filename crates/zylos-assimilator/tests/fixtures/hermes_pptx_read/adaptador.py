"""Contrato JSON da skill `pptx_read.py` do Hermes Agent, para a gravação do assimilador.

Entrada (stdin): {"arquivo_b64": str, "modo": "padrao" | "outline" | "notas"}
Saída (stdout): {"modo": str, "resultado": <JSON ou texto>}

O adaptador traduz o contrato JSON para chamadas ao script original, capturando o stdout.
Erros viram tipos estáveis para o portão comparar.
"""
import base64
import binascii
import contextlib
import io
import json
import os
import shutil
import sys
import tempfile

import pptx_read


class EntradaInvalidaError(Exception):
    pass


class ArquivoInvalidoError(Exception):
    pass


MODOS_VALIDOS = {"padrao", "outline", "notas"}


def ler_entrada():
    try:
        d = json.load(sys.stdin)
    except json.JSONDecodeError:
        raise EntradaInvalidaError("entrada não é um JSON válido")

    if not isinstance(d, dict):
        raise EntradaInvalidaError("entrada precisa ser um objeto JSON")

    if "arquivo_b64" not in d or not isinstance(d.get("arquivo_b64"), str):
        raise EntradaInvalidaError("arquivo_b64 é obrigatório e precisa ser texto")

    texto = d["arquivo_b64"]
    try:
        dados = base64.b64decode(texto, validate=True)
    except (binascii.Error, ValueError):
        raise EntradaInvalidaError("arquivo_b64 não é base64 válido") from None

    # Verifica se o base64 é canônico
    if base64.b64encode(dados).decode() != texto:
        raise EntradaInvalidaError("arquivo_b64 não é canônico")

    if "modo" not in d or not isinstance(d.get("modo"), str):
        raise EntradaInvalidaError("modo é obrigatório e precisa ser texto")

    modo = d["modo"]
    if modo not in MODOS_VALIDOS:
        raise EntradaInvalidaError(f"modo desconhecido: {modo}")

    return dados, modo


def _executar(pasta):
    dados, modo = ler_entrada()

    caminho_pptx = os.path.join(pasta, "entrada.pptx")

    with open(caminho_pptx, "wb") as fh:
        fh.write(dados)

    # Monta argv conforme o modo solicitado
    argv = [caminho_pptx]
    if modo == "outline":
        argv.append("--outline")
    elif modo == "notas":
        argv.append("--notes")
    # "padrao" não recebe flags extras

    relato = io.StringIO()
    try:
        with contextlib.redirect_stdout(relato):
            pptx_read.main(argv)
    except SystemExit as e:
        if e.code not in (0, None):
            raise ArquivoInvalidoError("o script original abortou com erro") from None
    except Exception:
        # Arquivo corrompido ou que não é .pptx (o python-pptx muda o tipo do erro entre versões).
        raise ArquivoInvalidoError("não é um arquivo .pptx") from None

    saida_bruta = relato.getvalue()

    # Remove qualquer vestígio do caminho temporário por segurança
    saida_bruta = saida_bruta.replace(caminho_pptx, "entrada.pptx")
    saida_bruta = saida_bruta.replace(pasta, ".")

    # Tenta decodificar como JSON; se falhar, mantém como texto
    try:
        resultado = json.loads(saida_bruta)
    except json.JSONDecodeError:
        resultado = saida_bruta

    resposta = {
        "modo": modo,
        "resultado": resultado
    }

    # Imprime garantindo que caracteres fora do ASCII não sejam escapados
    print(json.dumps(resposta, ensure_ascii=False))


def main():
    pasta = tempfile.mkdtemp()
    try:
        _executar(pasta)
    finally:
        shutil.rmtree(pasta, ignore_errors=True)


if __name__ == "__main__":
    main()
