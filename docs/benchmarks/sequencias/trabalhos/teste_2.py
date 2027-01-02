import unittest

from trabalhos import Fila


class Teste2(unittest.TestCase):
    def test_maior_prioridade_primeiro(self):
        f = Fila()
        for nome, p in [("a", 0), ("b", 5), ("c", 5), ("d", -1)]:
            f.adicionar(nome, p)
        self.assertEqual(f.em_espera(), ["b", "c", "a", "d"])
        self.assertEqual([f.pegar(0) for _ in range(5)], ["b", "c", "a", "d", None])

    def test_mudar_mantem_a_chegada(self):
        f = Fila()
        for nome in "abc":
            f.adicionar(nome)
        f.mudar_prioridade("c", 3)
        f.mudar_prioridade("a", 3)
        self.assertEqual(f.em_espera(), ["a", "c", "b"])

    def test_mudar_so_em_espera(self):
        f = Fila()
        f.adicionar("a")
        f.pegar(0)
        for nome in ["a", "x"]:
            with self.assertRaises(ValueError):
                f.mudar_prioridade(nome, 1)
