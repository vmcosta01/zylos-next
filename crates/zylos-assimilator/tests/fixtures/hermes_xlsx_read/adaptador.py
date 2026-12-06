"""Contrato JSON da skill `xlsx_read.py` do Hermes Agent, para a gravação do assimilador.

Entrada (stdin): {"arquivo_b64": str, "modo": str, "aba"?: str, "so_valores"?: bool}
Saída (stdout): {"modo": str, "resultado": <JSON ou texto>}

O adaptador só traduz: grava a planilha num arquivo temporário, chama o `main` do script
original trocando sys.argv temporariamente e capturando stdout. Os erros viram tipos estáveis
para o portão comparar. Modos que gravam arquivo (--out) não são suportados por este adaptador.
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

# Importa o módulo original para chamar main(argv) diretamente
import xlsx_read


class EntradaInvalidaError(Exception):
    pass


class ArquivoInvalidoError(Exception):
    pass


class AbaNaoEncontradaError(Exception):
    pass


MODOS_VALIDOS = frozenset({"folhas", "json", "csv", "formulas", "notas", "nomes"})


def ler_entrada():
    """Lê e valida o JSON de entrada via stdin."""
    try:
        d = json.load(sys.stdin)
    except json.JSONDecodeError as exc:
        raise EntradaInvalidaError("entrada não é um JSON válido") from exc

    if not isinstance(d, dict):
        raise EntradaInvalidaError("entrada precisa ser um objeto JSON")

    # Validação do base64
    if "arquivo_b64" not in d or not isinstance(d.get("arquivo_b64"), str):
        raise EntradaInvalidaError("arquivo_b64 é obrigatório e deve ser string")
    texto = d["arquivo_b64"]
    try:
        dados = base64.b64decode(texto, validate=True)
    except (binascii.Error, ValueError):
        raise EntradaInvalidaError("arquivo_b64 não é base64 válido") from None
    # Verifica se é canônico (re-codificar gera o mesmo texto)
    if base64.b64encode(dados).decode("ascii") != texto:
        raise EntradaInvalidaError("arquivo_b64 não é canônico")

    # Validação do modo
    if "modo" not in d or not isinstance(d.get("modo"), str):
        raise EntradaInvalidaError("modo é obrigatório e deve ser string")
    modo = d["modo"]
    if modo not in MODOS_VALIDOS:
        raise EntradaInvalidaError(f"modo desconhecido: {modo}")

    # Validação das opções
    aba = d.get("aba")
    if aba is not None and not isinstance(aba, str):
        raise EntradaInvalidaError("aba precisa ser texto")

    so_valores = d.get("so_valores", False)
    if not isinstance(so_valores, bool):
        raise EntradaInvalidaError("so_valores precisa ser true ou false")

    return dados, modo, aba, so_valores


def _executar(pasta):
    dados, modo, aba, so_valores = ler_entrada()

    # Grava o arquivo num tempdir para o openpyxl ler
    xlsx = os.path.join(pasta, "entrada.xlsx")
    with open(xlsx, "wb") as fh:
        fh.write(dados)

    # Monta os argumentos como se fossem sys.argv
    argv = [xlsx]

    mapa_modos = {
        "folhas": "--sheets",
        "json": "--json",
        "csv": "--csv",
        "formulas": "--formulas",
        "notas": "--notes",
        "nomes": "--names",
    }
    argv.append(mapa_modos[modo])

    if aba is not None:
        argv.extend(["--sheet", aba])
    if so_valores:
        argv.append("--data-only")

    captura = io.StringIO()
    try:
        # O script usa argparse que lê sys.argv se argv=None.
        # Passamos argv explicitamente para main(argv).
        with contextlib.redirect_stdout(captura):
            codigo_retorno = xlsx_read.main(argv)
            # Se main retornar None (não deveria, mas por segurança), trata como 0
            if codigo_retorno is None:
                codigo_retorno = 0
            if codigo_retorno != 0:
                raise RuntimeError(f"script retornou código {codigo_retorno}")
    except SystemExit as exc:
        # argparse dá SystemExit(2) em erro de argumento, ou SystemExit(0) em help
        if exc.code == 0:
            saida = captura.getvalue()
        else:
            raise EntradaInvalidaError(f"erro nos argumentos: {exc}") from None
    except KeyError as exc:
        # openpyxl levanta KeyError "Worksheet X does not exist." quando a aba não existe
        if "does not exist" in str(exc):
            raise AbaNaoEncontradaError(f"a aba {aba} não existe") from None
        raise ArquivoInvalidoError("não é uma planilha .xlsx") from None
    except Exception:
        raise ArquivoInvalidoError("não é uma planilha .xlsx") from None

    saida = captura.getvalue()

    # Tenta parsear como JSON; se falhar, devolve como texto puro
    try:
        resultado = json.loads(saida)
    except json.JSONDecodeError:
        resultado = saida

    print(json.dumps({"modo": modo, "resultado": resultado}, ensure_ascii=False))


def main():
    pasta = tempfile.mkdtemp()
    try:
        _executar(pasta)
    finally:
        shutil.rmtree(pasta, ignore_errors=True)


if __name__ == "__main__":
    main()
