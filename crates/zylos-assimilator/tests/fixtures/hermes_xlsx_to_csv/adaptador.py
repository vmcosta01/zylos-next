"""Contrato JSON da skill `xlsx_to_csv.py` do Hermes Agent, para a gravação do assimilador.

Entrada (stdin): {"arquivo_b64": str, "aba": str?, "delimitador": str?, "so_valores": bool?}
Saída (stdout): {"csv": str, "aba": str, "linhas": int}

O adaptador só traduz: grava a planilha num arquivo, chama o `main` do script original com os
argumentos de linha de comando e lê o CSV que ele escreveu. Os erros viram tipos estáveis para
o portão comparar (a mensagem do openpyxl muda com a versão).
"""
import base64
import binascii
import contextlib
import io
import json
import os
import sys
import tempfile

import xlsx_to_csv


class EntradaInvalidaError(Exception):
    pass


class ArquivoInvalidoError(Exception):
    pass


class AbaNaoEncontradaError(Exception):
    pass


def ler_entrada():
    d = json.load(sys.stdin)
    if not isinstance(d, dict) or not isinstance(d.get("arquivo_b64"), str):
        raise EntradaInvalidaError("arquivo_b64 é obrigatório")
    texto = d["arquivo_b64"]
    try:
        dados = base64.b64decode(texto, validate=True)
    except (binascii.Error, ValueError):
        raise EntradaInvalidaError("arquivo_b64 não é base64") from None
    if base64.b64encode(dados).decode() != texto:
        raise EntradaInvalidaError("arquivo_b64 não é base64")
    aba = d.get("aba")
    if aba is not None and not isinstance(aba, str):
        raise EntradaInvalidaError("aba precisa ser texto")
    delim = d.get("delimitador", ",")
    if not isinstance(delim, str) or len(delim) != 1:
        raise EntradaInvalidaError("delimitador precisa ser um caractere")
    so_valores = d.get("so_valores", False)
    if not isinstance(so_valores, bool):
        raise EntradaInvalidaError("so_valores precisa ser true ou false")
    return dados, aba, delim, so_valores


def main():
    dados, aba, delim, so_valores = ler_entrada()
    pasta = tempfile.mkdtemp()
    xlsx = os.path.join(pasta, "entrada.xlsx")
    csv_saida = os.path.join(pasta, "saida.csv")
    with open(xlsx, "wb") as fh:
        fh.write(dados)
    argv = [xlsx, csv_saida, "--delimiter", delim]
    if aba:
        argv += ["--sheet", aba]
    if so_valores:
        argv.append("--data-only")
    relato = io.StringIO()
    try:
        with contextlib.redirect_stdout(relato):
            xlsx_to_csv.main(argv)
    except KeyError as e:
        if "does not exist" in str(e):
            raise AbaNaoEncontradaError(f"a aba {aba} não existe") from None
        raise ArquivoInvalidoError("não é uma planilha .xlsx") from None
    except Exception:
        raise ArquivoInvalidoError("não é uma planilha .xlsx") from None
    r = json.loads(relato.getvalue())
    with open(csv_saida, encoding="utf-8", newline="") as fh:
        texto = fh.read()
    print(json.dumps({"csv": texto, "aba": r["sheet"], "linhas": r["rows"]}, ensure_ascii=False))


if __name__ == "__main__":
    main()
