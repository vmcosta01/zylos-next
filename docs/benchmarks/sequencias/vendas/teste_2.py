import unittest

from decimal import Decimal

from vendas import ler, totais


class Teste2(unittest.TestCase):
    def test_valores_brasileiros(self):
        v = ler("mes;produto;valor\n2030-01;A;1.234,56\n2030-01;B;1234.56\n2030-01;C;10,5\n2030-01;D;1.000.000,00")
        self.assertEqual([x["valor"] for x in v], [Decimal(n) for n in ["1234.56", "1234.56", "10.5", "1000000"]])

    def test_pula_e_anota_a_linha(self):
        puladas = []
        v = ler("mes;produto;valor\n\n2030-01;A;1,00\nruim\n2030-13;A;1\n2030-01;;1\n2030-01;B;xx\n2030-01;C;2", puladas)
        self.assertEqual(totais(v), {"A": Decimal(1), "C": Decimal(2)})
        self.assertEqual(puladas, [4, 5, 6, 7])

    def test_sem_lista_pula_calado(self):
        self.assertEqual(ler("mes;produto;valor\nruim"), [])
