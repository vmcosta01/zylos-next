import unittest

from decimal import Decimal

from vendas import ler, totais


class Teste1(unittest.TestCase):
    def test_le_e_soma(self):
        v = ler("mes;produto;valor\n2030-01;A;10.50\n\n2030-02;B;2.25\n2030-02;A;1.50\n")
        self.assertEqual(v[0], {"mes": "2030-01", "produto": "A", "valor": Decimal("10.50")})
        self.assertEqual([x["produto"] for x in v], ["A", "B", "A"])
        self.assertEqual(totais(v), {"A": Decimal("12.00"), "B": Decimal("2.25")})

    def test_vazio(self):
        self.assertEqual(ler("mes;produto;valor"), [])
        self.assertEqual(totais([]), {})

    def test_outro_cabecalho(self):
        for texto in ["", "produto;valor\nA;1.00"]:
            with self.assertRaises(ValueError):
                ler(texto)
