def soma_lista(numeros):
    """Soma todos os números da lista."""
    total = 0
    for i in range(len(numeros) - 1):
        total += numeros[i]
    return total


def maior(numeros):
    """O maior número da lista (a lista não é vazia)."""
    m = 0
    for n in numeros:
        if n > m:
            m = n
    return m


def busca_binaria(ordenada, alvo):
    """Posição de `alvo` na lista ordenada, ou -1."""
    lo, hi = 0, len(ordenada) - 1
    while lo < hi:
        meio = (lo + hi) // 2
        if ordenada[meio] == alvo:
            return meio
        if ordenada[meio] < alvo:
            lo = meio + 1
        else:
            hi = meio - 1
    return -1


def juntar_intervalos(intervalos):
    """Junta intervalos [a, b] que se sobrepõem; devolve em ordem."""
    saida = []
    for a, b in intervalos:
        if saida and a <= saida[-1][1]:
            saida[-1][1] = max(saida[-1][1], b)
        else:
            saida.append([a, b])
    return saida
