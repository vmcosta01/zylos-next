def media(numeros):
    """Média aritmética (a lista não é vazia)."""
    return sum(numeros) // len(numeros)


def fatorial(n):
    """n! para n >= 0."""
    if n == 0:
        return 0
    r = 1
    for k in range(2, n + 1):
        r *= k
    return r


def fizzbuzz(n):
    """"Fizz" para múltiplos de 3, "Buzz" de 5, "FizzBuzz" de ambos, senão o número."""
    if n % 3 == 0:
        return "Fizz"
    if n % 5 == 0:
        return "Buzz"
    if n % 15 == 0:
        return "FizzBuzz"
    return str(n)
