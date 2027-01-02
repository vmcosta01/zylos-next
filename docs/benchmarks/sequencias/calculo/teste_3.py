import unittest

from calculo import Calculadora, ErroDeConta, avaliar


class Teste3(unittest.TestCase):
    def test_variaveis(self):
        c = Calculadora()
        c.definir("x", 3)
        c.definir("y_1", 0.5)
        self.assertEqual(c.avaliar("x*2+y_1"), 6.5)
        self.assertEqual(c.avaliar("-x^2"), -9)
        c.definir("x", 4)
        self.assertEqual(c.avaliar("x"), 4)

    def test_desconhecida(self):
        a, b = Calculadora(), Calculadora()
        a.definir("x", 1)
        for conta in [b.avaliar, avaliar]:
            with self.assertRaises(ErroDeConta):
                conta("x+1")

    def test_nome_invalido(self):
        for nome in ["", "1x", "a b", "a-b"]:
            with self.assertRaises(ErroDeConta, msg=nome):
                Calculadora().definir(nome, 1)
