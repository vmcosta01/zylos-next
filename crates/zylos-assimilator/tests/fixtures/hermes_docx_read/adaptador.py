"""Contrato JSON da skill `docx_read.py` do Hermes Agent, para a gravação do assimilador.

Entrada (stdin): {"arquivo_b64": str, "modo": "texto"|"estrutura"|"estilos"}
Saída (stdout): {"modo": str, "resultado": <o JSON que o script imprimiu>}

O adaptador só traduz: grava o documento num tempdir, chama o `main` do script original com os
argumentos de linha de comando e captura o stdout. Os erros viram tipos estáveis para
o portão comparar. Se o script original imprimir caminhos absolutos do tempdir, eles são
substituídos por "entrada.docx" na saída final.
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

import docx_read


class EntradaInvalidaError(Exception):
    pass


class ArquivoInvalidoError(Exception):
    pass


MODOS_VALIDOS = {
    "texto": "--text",
    "estrutura": "--structure",
    "estilos": "--styles",
}


def ler_entrada():
    """Lê e valida a entrada JSON do stdin."""
    try:
        d = json.load(sys.stdin)
    except json.JSONDecodeError:
        raise EntradaInvalidaError("entrada não é um JSON válido")

    if not isinstance(d, dict):
        raise EntradaInvalidaError("entrada precisa ser um objeto JSON")

    if "arquivo_b64" not in d or not isinstance(d.get("arquivo_b64"), str):
        raise EntradaInvalidaError("arquivo_b64 é obrigatório e precisa ser string")

    if "modo" not in d or not isinstance(d.get("modo"), str):
        raise EntradaInvalidaError("modo é obrigatório e precisa ser string")

    modo = d["modo"]
    if modo not in MODOS_VALIDOS:
        raise EntradaInvalidaError(f"modo desconhecido: {modo}")

    texto_b64 = d["arquivo_b64"]
    try:
        dados = base64.b64decode(texto_b64, validate=True)
    except (binascii.Error, ValueError):
        raise EntradaInvalidaError("arquivo_b64 não é base64 válido") from None

    # Verificação canônica
    if base64.b64encode(dados).decode("ascii") != texto_b64:
        raise EntradaInvalidaError("arquivo_b64 não é canônico")

    return dados, modo


def _executar(pasta):
    dados, modo = ler_entrada()
    caminho_docx = os.path.join(pasta, "entrada.docx")

    with open(caminho_docx, "wb") as fh:
        fh.write(dados)

    argv = [caminho_docx, MODOS_VALIDOS[modo]]
    saida = io.StringIO()

    try:
        with contextlib.redirect_stdout(saida):
            # `docx_read.main()` não recebe argv: lê `sys.argv`, então troca por um momento.
            argv_antigo = sys.argv
            sys.argv = ["docx_read.py"] + argv
            try:
                codigo_saida = docx_read.main()
            finally:
                sys.argv = argv_antigo
            if codigo_saida != 0:
                raise ArquivoInvalidoError("script retornou código de erro")
    except SystemExit as e:
        if e.code not in (0, None):
            raise ArquivoInvalidoError("script chamou sys.exit com erro") from None
    except Exception as e:
        # Captura erros de parsing do python-docx (ex: BadZipFile, KeyError, etc.)
        tipo = type(e).__name__
        raise ArquivoInvalidoError("não é um arquivo .docx") from None

    texto_saida = saida.getvalue().strip()

    # Sanitiza caminhos do tempdir caso o script original os imprima
    texto_saida = texto_saida.replace(caminho_docx, "entrada.docx")
    texto_saida = texto_saida.replace(pasta, ".")

    try:
        resultado_json = json.loads(texto_saida)
    except json.JSONDecodeError:
        raise ArquivoInvalidoError("saída do script não é JSON válido") from None

    resposta = {
        "modo": modo,
        "resultado": resultado_json,
    }
    print(json.dumps(resposta, ensure_ascii=False))


def main():
    pasta = tempfile.mkdtemp()
    try:
        _executar(pasta)
    finally:
        shutil.rmtree(pasta, ignore_errors=True)


if __name__ == "__main__":
    main()
