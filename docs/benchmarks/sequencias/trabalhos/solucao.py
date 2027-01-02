class Fila:
    def __init__(self):
        self._todos = {}

    def _um(self, nome, situacao=None):
        t = self._todos.get(nome)
        if t is None or (situacao and t["situacao"] != situacao):
            raise ValueError(nome)
        return t

    def adicionar(self, nome, prioridade=0, depende_de=()):
        if nome in self._todos:
            raise ValueError(nome)
        antes = [self._um(d)["situacao"] for d in depende_de]
        perdido = "desistiu" in antes or "cancelado" in antes
        self._todos[nome] = {
            "situacao": "cancelado" if perdido else "espera",
            "prioridade": prioridade,
            "falhas": 0,
            "livre_em": None,
            "depende_de": list(depende_de),
        }

    def em_espera(self):
        nomes = [n for n, t in self._todos.items() if t["situacao"] == "espera"]
        return sorted(nomes, key=lambda n: -self._todos[n]["prioridade"])

    def _pode(self, t, agora):
        prontas = all(self._todos[d]["situacao"] == "concluido" for d in t["depende_de"])
        return prontas and (t["livre_em"] is None or t["livre_em"] <= agora)

    def pegar(self, agora):
        for nome in self.em_espera():
            if self._pode(self._todos[nome], agora):
                self._todos[nome]["situacao"] = "pego"
                return nome
        return None

    def concluir(self, nome):
        self._um(nome, "pego")["situacao"] = "concluido"

    def mudar_prioridade(self, nome, prioridade):
        self._um(nome, "espera")["prioridade"] = prioridade

    def falhar(self, nome, agora):
        t = self._um(nome, "pego")
        t["falhas"] += 1
        if t["falhas"] < 4:
            t["situacao"] = "espera"
            t["livre_em"] = agora + 10 * 2 ** (t["falhas"] - 1)
            return
        t["situacao"] = "desistiu"
        # As dependências vêm sempre antes, então uma passada alcança a cadeia toda.
        for outro in self._todos.values():
            if any(self._todos[d]["situacao"] in ("desistiu", "cancelado") for d in outro["depende_de"]):
                outro["situacao"] = "cancelado"

    def situacao(self, nome):
        return self._um(nome)["situacao"]
