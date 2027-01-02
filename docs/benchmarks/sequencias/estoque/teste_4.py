import unittest

from datetime import date, timedelta

from estoque import Estoque


class Teste4(unittest.TestCase):
    def test_reserva(self):
        e = Estoque()
        e.adicionar("arroz", 10)
        e.reservar("arroz", 4)
        e.reservar("arroz", 6)
        self.assertEqual((e.consultar("arroz"), e.reservado("arroz")), (0, 10))
        self.assertEqual((e.listar(), e.reservado("feijao")), ([], 0))

    def test_reserva_recusada_nada_muda(self):
        e = Estoque()
        e.adicionar("arroz", 3)
        for quantidade in [4, 0, "1"]:
            with self.assertRaises(ValueError):
                e.reservar("arroz", quantidade)
        self.assertEqual((e.consultar("arroz"), e.reservado("arroz")), (3, 0))

    def test_desfaz_em_serie(self):
        e = Estoque()
        e.adicionar("arroz", 10)
        e.transferir("arroz", "feijao", 4)
        e.reservar("arroz", 5)
        with self.assertRaises(ValueError):
            e.remover("arroz", 2)
        self.assertTrue(e.desfazer())
        self.assertEqual((e.consultar("arroz"), e.reservado("arroz")), (6, 0))
        self.assertTrue(e.desfazer())
        self.assertEqual((e.consultar("arroz"), e.listar()), (10, ["arroz"]))
        self.assertTrue(e.desfazer())
        self.assertFalse(e.desfazer())

    def test_desfazer_devolve_o_lote_certo(self):
        ontem, futuro = [(date.today() + timedelta(days=n)).isoformat() for n in (-1, 9)]
        e = Estoque()
        e.adicionar("leite", 2, futuro)
        e.adicionar("leite", 1, ontem)
        e.remover("leite", 2)
        e.desfazer()
        self.assertEqual(e.consultar("leite"), 2)
