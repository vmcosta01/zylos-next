import re
from decimal import ROUND_HALF_UP, Decimal

COLUNAS = ["mes", "produto", "valor", "desconto"]


def _numero(texto):
    if "," in texto:
        texto = texto.replace(".", "").replace(",", ".")
    if not re.fullmatch(r"-?\d+(\.\d+)?", texto):
        raise ValueError(texto)
    return Decimal(texto)


def _venda(linha, colunas):
    partes = [p.strip() for p in linha.split(";")]
    if len(partes) != len(colunas) or not partes[1] or not re.fullmatch(r"\d{4}-(0[1-9]|1[0-2])", partes[0]):
        raise ValueError(linha)
    venda = {"mes": partes[0], "produto": partes[1], "valor": _numero(partes[2])}
    if len(partes) == 4:
        venda["desconto"] = _numero(partes[3] or "0")
        if not 0 <= venda["desconto"] <= 100:
            raise ValueError(linha)
    return venda


def ler(texto, puladas=None):
    linhas = texto.splitlines() or [""]
    colunas = linhas[0].strip().split(";")
    if colunas not in (COLUNAS[:3], COLUNAS):
        raise ValueError("cabeçalho")
    vendas = []
    for n, linha in enumerate(linhas[1:], 2):
        if not linha.strip():
            continue
        try:
            vendas.append(_venda(linha, colunas))
        except ValueError:
            if puladas is not None:
                puladas.append(n)
    return vendas


def liquido(venda):
    valor = venda["valor"] * (100 - venda.get("desconto", 0)) / 100
    return valor.quantize(Decimal("0.01"), ROUND_HALF_UP)


def _somar(vendas, chave):
    soma = {}
    for v in vendas:
        soma[v[chave]] = soma.get(v[chave], Decimal(0)) + liquido(v)
    return soma


def totais(vendas):
    return _somar(vendas, "produto")


def por_mes(vendas):
    return dict(sorted(_somar(vendas, "mes").items()))


def tabela(vendas):
    meses = {m: f"{t:,.2f}".translate(str.maketrans(",.", ".,")) for m, t in por_mes(vendas).items()}
    largura = max(map(len, meses.values()), default=0)
    return "\n".join(f"{m}  {t:>{largura}}" for m, t in meses.items())
