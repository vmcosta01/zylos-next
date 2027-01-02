import unittest

from calculo import ErroDeConta, avaliar


class Teste2(unittest.TestCase):
    def test_potencia(self):
        for texto, valor in [("2^3^2", 512), ("2^3*4", 32), ("-2^2", -4), ("(-2)^2", 4), ("2^-1", 0.5)]:
            self.assertEqual(avaliar(texto), valor, texto)

    def test_menos_na_frente(self):
        for texto, valor in [("--5", 5), ("2*-3", -6), ("4--1", 5), ("-(1+2)", -3)]:
            self.assertEqual(avaliar(texto), valor, texto)

    def test_virgula(self):
        self.assertEqual(avaliar("1,5+2,5"), 4)
        self.assertEqual(avaliar("2,5*1.5"), 3.75)

    def test_erros(self):
        for texto in ["2^", "^2", "2^^3", "1,2,3", "1.2,3", "-", "(-1)^0.5", "0^-1"]:
            with self.assertRaises(ErroDeConta, msg=texto):
                avaliar(texto)
