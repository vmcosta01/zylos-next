import unittest

from agenda import Agenda


class Teste2(unittest.TestCase):
    def test_conflito_e_borda(self):
        a = Agenda()
        a.adicionar("A", "2030-01-10 09:00", 60)
        for data, minutos, esperado in [("09:30", 10, True), ("08:30", 120, True), ("10:00", 30, False), ("08:00", 60, False)]:
            self.assertEqual(a.conflito("2030-01-10 " + data, minutos), esperado, data)

    def test_adicionar_com_conflito_nao_guarda(self):
        a = Agenda()
        a.adicionar("A", "2030-01-10 23:30", 60)
        with self.assertRaises(ValueError):
            a.adicionar("B", "2030-01-11 00:15", 30)
        self.assertEqual(len(a.listar()), 1)

    def test_do_dia(self):
        a = Agenda()
        a.adicionar("C", "2030-01-11 08:00", 30)
        a.adicionar("B", "2030-01-10 15:00", 30)
        a.adicionar("A", "2030-01-10 09:00", 30)
        self.assertEqual([c["titulo"] for c in a.do_dia("2030-01-10")], ["A", "B"])
        self.assertEqual(a.do_dia("2030-02-01"), [])
