import unittest

from estoque import Estoque


class Teste1(unittest.TestCase):
    def test_soma_e_consulta(self):
        e = Estoque()
        e.adicionar("arroz", 10)
        e.adicionar("arroz", 5)
        self.assertEqual((e.consultar("arroz"), e.consultar("feijao")), (15, 0))

    def test_remove(self):
        e = Estoque()
        e.adicionar("arroz", 10)
        e.remover("arroz", 4)
        self.assertEqual(e.consultar("arroz"), 6)

    def test_sem_saldo_nada_muda(self):
        e = Estoque()
        e.adicionar("arroz", 3)
        for produto, quantidade in [("arroz", 4), ("feijao", 1)]:
            with self.assertRaises(ValueError):
                e.remover(produto, quantidade)
        self.assertEqual(e.consultar("arroz"), 3)

    def test_lista_so_o_que_tem(self):
        e = Estoque()
        for produto in ["banana", "milho", "arroz"]:
            e.adicionar(produto, 2)
        e.remover("banana", 2)
        self.assertEqual(e.listar(), ["arroz", "milho"])
