import unittest

from trabalhos import Fila


class Teste1(unittest.TestCase):
    def test_ordem_de_chegada(self):
        f = Fila()
        f.adicionar("a")
        f.adicionar("b")
        self.assertEqual([f.pegar(0), f.pegar(0), f.pegar(0)], ["a", "b", None])

    def test_situacao(self):
        f = Fila()
        f.adicionar("a")
        vistas = [f.situacao("a")]
        f.pegar(0)
        vistas.append(f.situacao("a"))
        f.concluir("a")
        self.assertEqual(vistas + [f.situacao("a")], ["espera", "pego", "concluido"])

    def test_erros(self):
        f = Fila()
        f.adicionar("a")
        for acao in [lambda: f.adicionar("a"), lambda: f.concluir("a"), lambda: f.concluir("x"), lambda: f.situacao("x")]:
            with self.assertRaises(ValueError):
                acao()
        f.pegar(0)
        f.concluir("a")
        for acao in [lambda: f.adicionar("a"), lambda: f.concluir("a")]:
            with self.assertRaises(ValueError):
                acao()
