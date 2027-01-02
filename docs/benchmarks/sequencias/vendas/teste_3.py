import unittest

from decimal import Decimal

from vendas import ler, por_mes, tabela, totais


class Teste3(unittest.TestCase):
    def test_por_mes_em_ordem(self):
        v = ler("mes;produto;valor\n2030-02;A;1\n2030-01;A;2\n2030-02;B;3")
        self.assertEqual(list(por_mes(v).items()), [("2030-01", Decimal(2)), ("2030-02", Decimal(4))])

    def test_tabela_alinhada(self):
        v = ler("mes;produto;valor\n2030-02;A;7,5\n2030-01;A;1.234,56\n2030-03;A;1000000")
        self.assertEqual(tabela(v), "2030-01      1.234,56\n2030-02          7,50\n2030-03  1.000.000,00")
        self.assertEqual(tabela([]), "")

    def test_totais_seguem(self):
        self.assertEqual(totais(ler("mes;produto;valor\n2030-01;A;1,10\n2030-02;A;2,20")), {"A": Decimal("3.30")})
