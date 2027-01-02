import re

NOME = r"[^\W\d_]\w*"
PECA = re.compile(r"\s*(?:(\d+(?:[.,]\d+)?(?![\d.,]))|(" + NOME + r")|([-+*/^();]))")


class ErroDeConta(Exception):
    pass


class _Leitor:
    def __init__(self, texto, variaveis, funcoes, fundo):
        self.variaveis, self.funcoes, self.fundo = variaveis, funcoes, fundo
        self.pecas, fim = [], 0
        texto = texto.rstrip()
        while fim < len(texto):
            m = PECA.match(texto, fim)
            if not m:
                raise ErroDeConta("caractere inválido")
            self.pecas.append(m.groups())
            fim = m.end()

    def sinal(self, *aceitos):
        if self.pecas and self.pecas[0][2] in aceitos:
            return self.pecas.pop(0)[2]
        return None

    def exigir(self, sinal):
        if not self.sinal(sinal):
            raise ErroDeConta("falta " + sinal)

    def tudo(self):
        valor = self.soma()
        if self.pecas:
            raise ErroDeConta("sobra no fim")
        return valor

    def soma(self):
        valor = self.produto()
        while True:
            s = self.sinal("+", "-")
            if not s:
                return valor
            outro = self.produto()
            valor = valor + outro if s == "+" else valor - outro

    def produto(self):
        valor = self.unario()
        while True:
            s = self.sinal("*", "/")
            if not s:
                return valor
            outro = self.unario()
            if s == "/" and outro == 0:
                raise ErroDeConta("divisão por zero")
            valor = valor * outro if s == "*" else valor / outro

    def unario(self):
        if self.sinal("-"):
            return -self.unario()
        base = self.valor()
        if not self.sinal("^"):
            return base
        try:
            valor = base ** self.unario()
        except ArithmeticError:
            raise ErroDeConta("potência")
        if isinstance(valor, complex):
            raise ErroDeConta("sem resultado real")
        return valor

    def valor(self):
        if self.sinal("("):
            valor = self.soma()
            self.exigir(")")
            return valor
        numero, nome, _ = self.pecas.pop(0) if self.pecas else (None, None, None)
        if numero:
            return float(numero.replace(",", "."))
        if nome and self.sinal("("):
            return self.chamar(nome)
        if nome not in self.variaveis:
            raise ErroDeConta("falta um valor")
        return self.variaveis[nome]

    def chamar(self, nome):
        argumentos = []
        if not self.sinal(")"):
            argumentos.append(self.soma())
            while self.sinal(";"):
                argumentos.append(self.soma())
            self.exigir(")")
        parametros, corpo = self.funcoes.get(nome, (None, None))
        if parametros is None or len(parametros) != len(argumentos) or self.fundo == 50:
            raise ErroDeConta("chamada de " + nome)
        variaveis = dict(self.variaveis_globais(), **dict(zip(parametros, argumentos)))
        leitor = _Leitor(corpo, variaveis, self.funcoes, self.fundo + 1)
        leitor.globais = self.variaveis_globais()
        return leitor.tudo()

    def variaveis_globais(self):
        return getattr(self, "globais", self.variaveis)


class Calculadora:
    def __init__(self):
        self._variaveis, self._funcoes = {}, {}

    def _conferir(self, nome):
        if not re.fullmatch(NOME, nome):
            raise ErroDeConta("nome inválido")

    def definir(self, nome, valor):
        self._conferir(nome)
        self._variaveis[nome] = float(valor)

    def definir_funcao(self, nome, parametros, corpo):
        self._conferir(nome)
        self._funcoes[nome] = (list(parametros), corpo)

    def avaliar(self, texto):
        return _Leitor(texto, self._variaveis, self._funcoes, 0).tudo()


def avaliar(texto):
    return Calculadora().avaliar(texto)
