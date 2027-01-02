import unittest

from calculo import ErroDeConta, avaliar


class Teste1(unittest.TestCase):
    def test_precedencia(self):
        for texto, valor in [("2+3*4", 14), ("(2+3)*4", 20), ("10/4", 2.5), ("1-2-3", -4), (" 8 / 2 / 2 ", 2)]:
            self.assertEqual(avaliar(texto), valor, texto)

    def test_decimais_e_tipo(self):
        self.assertEqual(avaliar("1.5+2.25"), 3.75)
        self.assertIsInstance(avaliar("2"), float)

    def test_erros(self):
        for texto in ["", "2+", "(2+3", "2+3)", "1/0", "2 3", "2a", "*2", "()"]:
            with self.assertRaises(ErroDeConta, msg=texto):
                avaliar(texto)
