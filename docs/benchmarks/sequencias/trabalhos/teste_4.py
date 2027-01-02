import unittest

from trabalhos import Fila


class Teste4(unittest.TestCase):
    def test_espera_as_dependencias(self):
        f = Fila()
        f.adicionar("a")
        f.adicionar("b")
        f.adicionar("c", 9, ["a", "b"])
        self.assertEqual([f.pegar(0), f.pegar(0), f.pegar(0)], ["a", "b", None])
        f.concluir("a")
        self.assertIsNone(f.pegar(0))
        f.concluir("b")
        self.assertEqual(f.pegar(0), "c")

    def test_desconhecida_nao_guarda(self):
        f = Fila()
        with self.assertRaises(ValueError):
            f.adicionar("b", depende_de=["a"])
        self.assertEqual(f.em_espera(), [])
        f.adicionar("b")
        self.assertEqual(f.pegar(0), "b")

    def test_desistencia_cancela_em_cadeia(self):
        f = Fila()
        f.adicionar("a")
        f.adicionar("b", depende_de=["a"])
        f.adicionar("c", depende_de=["b"])
        f.adicionar("livre", -1)
        for agora in [0, 10, 30, 70]:
            self.assertEqual(f.pegar(agora), "a")
            f.falhar("a", agora)
        f.adicionar("d", depende_de=["c"])
        self.assertEqual([f.situacao(n) for n in "abcd"], ["desistiu"] + ["cancelado"] * 3)
        self.assertEqual((f.em_espera(), f.pegar(70)), (["livre"], "livre"))

    def test_falha_que_volta_nao_cancela(self):
        f = Fila()
        f.adicionar("a")
        f.adicionar("b", depende_de=["a"])
        f.falhar(f.pegar(0), 0)
        self.assertEqual((f.situacao("b"), f.pegar(9), f.pegar(10)), ("espera", None, "a"))
