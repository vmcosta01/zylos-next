import unittest

from datetime import date, timedelta

from estoque import Estoque


class Teste3(unittest.TestCase):
    def dia(self, n):
        return (date.today() + timedelta(days=n)).isoformat()

    def test_validade_invalida(self):
        e = Estoque()
        for validade in ["32/12/2030", "2030-13-01"]:
            with self.assertRaises(ValueError):
                e.adicionar("leite", 5, validade)
        self.assertEqual(e.consultar("leite"), 0)

    def test_vencido_nao_conta_nem_sai(self):
        e = Estoque()
        e.adicionar("leite", 5, self.dia(-1))
        self.assertEqual((e.consultar("leite"), e.listar()), (0, []))
        with self.assertRaises(ValueError):
            e.remover("leite", 1)
        e.adicionar("leite", 2, self.dia(0))
        self.assertEqual(e.consultar("leite"), 2)

    def test_gasta_primeiro_o_que_vence_antes(self):
        e = Estoque()
        e.adicionar("leite", 1)
        e.adicionar("leite", 2, self.dia(20))
        e.adicionar("leite", 4, self.dia(5))
        e.transferir("leite", "promocao", 5)
        self.assertEqual((e.consultar("leite"), e.consultar("promocao")), (2, 5))

    def test_transferido_leva_a_validade(self):
        e = Estoque()
        e.adicionar("leite", 3, validade=self.dia(3))
        e.transferir("leite", "queijo", 3)
        e.adicionar("queijo", 1)
        e.remover("queijo", 3)
        self.assertEqual((e.consultar("queijo"), e.listar()), (1, ["queijo"]))
