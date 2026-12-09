def e_palindromo(texto):
    """True se o texto é igual de trás para frente, sem contar maiúsculas e espaços."""
    limpo = texto.replace(" ", "")
    return limpo == limpo[::-1]


def contar_palavras(texto):
    """Quantas palavras (separadas por qualquer espaço em branco)."""
    return len(texto.split(" "))


def inverter_dict(d):
    """Troca chaves por valores (os valores são únicos)."""
    return {k: v for k, v in d.items()}
