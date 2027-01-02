import unittest

from decimal import Decimal

from vendas import ler, liquido, por_mes, tabela, totais


class Teste4(unittest.TestCase):
    def test_desconto_atravessa_tudo(self):
        v = ler("mes;produto;valor;desconto\n2030-01;A;200,00;10\n2030-01;B;1.000,00;\n2030-02;A;100;2,5")
        self.assertEqual([x["desconto"] for x in v], [Decimal(10), Decimal(0), Decimal("2.5")])
        self.assertEqual(totais(v), {"A": Decimal("277.50"), "B": Decimal(1000)})
        self.assertEqual(por_mes(v), {"2030-01": Decimal(1180), "2030-02": Decimal("97.5")})
        self.assertEqual(tabela(v), "2030-01  1.180,00\n2030-02     97,50")

    def test_devolucao(self):
        v = ler("mes;produto;valor;desconto\n2030-01;A;50;0\n2030-01;A;-1.080,00;50")
        self.assertEqual(tabela(v), "2030-01  -490,00")

    def test_arredonda_para_longe_do_zero(self):
        for valor, certo in [("0.25", "0.13"), ("-0.25", "-0.13")]:
            self.assertEqual(liquido({"valor": Decimal(valor), "desconto": Decimal(50)}), Decimal(certo))
        self.assertEqual(liquido({"valor": Decimal("3.10")}), Decimal("3.10"))

    def test_desconto_invalido_pula(self):
        puladas = []
        v = ler("mes;produto;valor;desconto\n2030-01;A;1;101\n2030-01;A;1;-1\n2030-01;A;1;x\n2030-01;A;1\n2030-01;A;1;100", puladas)
        self.assertEqual((len(v), puladas), (1, [2, 3, 4, 5]))
        self.assertNotIn("desconto", ler("mes;produto;valor\n2030-01;A;1")[0])
