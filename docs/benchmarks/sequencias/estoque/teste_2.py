import unittest

from estoque import Estoque


class Teste2(unittest.TestCase):
    def test_transfere(self):
        e = Estoque()
        e.adicionar("arroz", 10)
        e.transferir("arroz", "feijao", 4)
        self.assertEqual((e.consultar("arroz"), e.consultar("feijao")), (6, 4))

    def test_transferencia_sem_saldo_nada_muda(self):
        e = Estoque()
        e.adicionar("arroz", 3)
        with self.assertRaises(ValueError):
            e.transferir("arroz", "feijao", 4)
        self.assertEqual((e.consultar("arroz"), e.listar()), (3, ["arroz"]))

    def test_quantidade_invalida(self):
        e = Estoque()
        e.adicionar("arroz", 3)
        for quantidade in [0, -1, 1.5, "2"]:
            with self.assertRaises(ValueError):
                e.adicionar("arroz", quantidade)
            with self.assertRaises(ValueError):
                e.remover("arroz", quantidade)
            with self.assertRaises(ValueError):
                e.transferir("arroz", "feijao", quantidade)
        self.assertEqual(e.consultar("arroz"), 3)

    def test_produto_invalido(self):
        for produto in ["", 7, None]:
            with self.assertRaises(ValueError):
                Estoque().adicionar(produto, 1)
