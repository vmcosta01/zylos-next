import copy
from datetime import date


class Estoque:
    def __init__(self):
        self._lotes, self._reservas, self._passado = {}, {}, []

    def _conferir(self, produto, quantidade):
        if not isinstance(produto, str) or not produto:
            raise ValueError("produto")
        if type(quantidade) is not int or quantidade <= 0:
            raise ValueError("quantidade")

    def _validos(self, produto):
        return [l for l in self._lotes.get(produto, []) if l[0] is None or l[0] >= date.today()]

    def _guardar(self):
        self._passado.append(copy.deepcopy((self._lotes, self._reservas)))

    def _tirar(self, produto, quantidade):
        self._conferir(produto, quantidade)
        if self.consultar(produto) < quantidade:
            raise ValueError("saldo")
        self._guardar()
        saiu = []
        for lote in sorted(self._validos(produto), key=lambda l: l[0] or date.max):
            n = min(lote[1], quantidade)
            lote[1] -= n
            quantidade -= n
            if n:
                saiu.append([lote[0], n])
        return saiu

    def adicionar(self, produto, quantidade, validade=None):
        self._conferir(produto, quantidade)
        if validade is not None:
            validade = date.fromisoformat(validade)
        self._guardar()
        self._lotes.setdefault(produto, []).append([validade, quantidade])

    def remover(self, produto, quantidade):
        self._tirar(produto, quantidade)

    def transferir(self, origem, destino, quantidade):
        self._conferir(destino, quantidade)
        saiu = self._tirar(origem, quantidade)
        self._lotes.setdefault(destino, []).extend(saiu)

    def reservar(self, produto, quantidade):
        self._tirar(produto, quantidade)
        self._reservas[produto] = self.reservado(produto) + quantidade

    def reservado(self, produto):
        return self._reservas.get(produto, 0)

    def desfazer(self):
        if not self._passado:
            return False
        self._lotes, self._reservas = self._passado.pop()
        return True

    def consultar(self, produto):
        return sum(n for _, n in self._validos(produto))

    def listar(self):
        return sorted(p for p in self._lotes if self.consultar(p) > 0)
