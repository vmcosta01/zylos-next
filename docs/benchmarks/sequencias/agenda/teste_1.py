import unittest

from agenda import Agenda


class Teste1(unittest.TestCase):
    def test_lista_por_data(self):
        a = Agenda()
        a.adicionar("Audiência", "2030-01-10 14:00", 60)
        a.adicionar("Reunião", "2030-01-10 09:00", 30)
        self.assertEqual(a.listar(), [
            {"titulo": "Reunião", "data": "2030-01-10 09:00", "minutos": 30},
            {"titulo": "Audiência", "data": "2030-01-10 14:00", "minutos": 60},
        ])

    def test_recusa_o_invalido(self):
        a = Agenda()
        for item in [("", "2030-01-10 09:00", 30), ("X", "10/01/2030", 30), ("X", "2030-01-10 09:00", 0)]:
            with self.assertRaises(ValueError):
                a.adicionar(*item)
        self.assertEqual(a.listar(), [])

    def test_remove_o_primeiro_por_data(self):
        a = Agenda()
        a.adicionar("A", "2030-01-12 09:00", 30)
        a.adicionar("A", "2030-01-11 09:00", 30)
        self.assertTrue(a.remover("A"))
        self.assertEqual([c["data"] for c in a.listar()], ["2030-01-12 09:00"])
        self.assertFalse(a.remover("B"))
