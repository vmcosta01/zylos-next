import unittest

from trabalhos import Fila


class Teste3(unittest.TestCase):
    def test_espera_cresce_ate_desistir(self):
        f = Fila()
        f.adicionar("a")
        agora = 100
        for espera in [10, 20, 40]:
            self.assertEqual(f.pegar(agora), "a")
            f.falhar("a", agora)
            self.assertEqual((f.situacao("a"), f.em_espera()), ("espera", ["a"]))
            self.assertIsNone(f.pegar(agora + espera - 1))
            agora += espera
        self.assertEqual(f.pegar(agora), "a")
        f.falhar("a", agora)
        self.assertEqual((f.situacao("a"), f.em_espera(), f.pegar(9999)), ("desistiu", [], None))

    def test_volta_com_prioridade_e_lugar(self):
        f = Fila()
        for nome, p in [("a", 1), ("b", 1), ("c", 0)]:
            f.adicionar(nome, p)
        f.falhar(f.pegar(0), 0)
        self.assertEqual(f.em_espera(), ["a", "b", "c"])
        self.assertEqual([f.pegar(5), f.pegar(10), f.pegar(10)], ["b", "a", "c"])

    def test_so_falha_o_que_foi_pego(self):
        f = Fila()
        f.adicionar("a")
        for nome in ["a", "x"]:
            with self.assertRaises(ValueError):
                f.falhar(nome, 0)
