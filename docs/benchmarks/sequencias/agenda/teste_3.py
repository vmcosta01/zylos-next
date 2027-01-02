import unittest

from agenda import Agenda


class Teste3(unittest.TestCase):
    def test_semanas_seguidas(self):
        a = Agenda()
        a.adicionar_semanal("Aula", "2030-01-28 09:00", 60, 3)
        self.assertEqual([c["data"][:10] for c in a.listar()], ["2030-01-28", "2030-02-04", "2030-02-11"])
        self.assertTrue(a.conflito("2030-02-04 09:30", 10))

    def test_conflito_no_meio_nao_guarda_nenhuma(self):
        a = Agenda()
        a.adicionar("X", "2030-01-14 09:30", 30)
        for vezes in [3, 0]:
            with self.assertRaises(ValueError):
                a.adicionar_semanal("Aula", "2030-01-07 09:00", 60, vezes)
        self.assertEqual([c["titulo"] for c in a.listar()], ["X"])

    def test_remover_um_ou_a_serie(self):
        a = Agenda()
        a.adicionar_semanal("Aula", "2030-01-07 09:00", 60, 4)
        a.adicionar("X", "2030-01-07 12:00", 30)
        self.assertTrue(a.remover("Aula"))
        self.assertEqual((a.remover_serie("Aula"), a.remover_serie("Aula")), (3, 0))
        self.assertEqual([c["titulo"] for c in a.listar()], ["X"])
