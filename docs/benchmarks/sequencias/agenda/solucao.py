import json
from datetime import datetime, timedelta

FORMATO = "%Y-%m-%d %H:%M"


class Agenda:
    def __init__(self):
        self._itens = []

    def conflito(self, data, minutos):
        inicio = datetime.strptime(data, FORMATO)
        fim = inicio + timedelta(minutes=minutos)
        return any(inicio < i + timedelta(minutes=m) and i < fim for i, _, m in self._itens)

    def adicionar(self, titulo, data, minutos):
        if not isinstance(titulo, str) or not titulo or type(minutos) is not int or minutos <= 0:
            raise ValueError("compromisso inválido")
        if not isinstance(data, str) or self.conflito(data, minutos):
            raise ValueError("data inválida ou ocupada")
        self._itens.append((datetime.strptime(data, FORMATO), titulo, minutos))
        self._itens.sort(key=lambda i: i[0])

    def _tudo_ou_nada(self, comeco, novos):
        antes, self._itens = self._itens, list(comeco)
        try:
            for novo in novos:
                self.adicionar(*novo)
        except ValueError:
            self._itens = antes
            raise

    def adicionar_semanal(self, titulo, data, minutos, vezes):
        if vezes < 1:
            raise ValueError("vezes")
        inicio = datetime.strptime(data, FORMATO)
        datas = [(inicio + timedelta(weeks=n)).strftime(FORMATO) for n in range(vezes)]
        self._tudo_ou_nada(self._itens, [(titulo, d, minutos) for d in datas])

    def listar(self):
        return [{"titulo": t, "data": d.strftime(FORMATO), "minutos": m} for d, t, m in self._itens]

    def do_dia(self, dia):
        return [c for c in self.listar() if c["data"].startswith(dia)]

    def remover(self, titulo):
        for n, item in enumerate(self._itens):
            if item[1] == titulo:
                del self._itens[n]
                return True
        return False

    def remover_serie(self, titulo):
        antes = len(self._itens)
        self._itens = [i for i in self._itens if i[1] != titulo]
        return antes - len(self._itens)

    def exportar(self):
        return json.dumps(self.listar(), ensure_ascii=False)

    def importar(self, texto):
        itens = json.loads(texto)
        try:
            novos = [(i["titulo"], i["data"], i["minutos"]) for i in itens]
        except (KeyError, TypeError):
            raise ValueError("item inválido")
        if not isinstance(itens, list):
            raise ValueError("não é uma lista")
        self._tudo_ou_nada([], novos)
