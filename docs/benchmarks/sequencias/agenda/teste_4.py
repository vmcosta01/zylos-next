import unittest

import json

from agenda import Agenda


class Teste4(unittest.TestCase):
    def test_ida_e_volta(self):
        a, b = Agenda(), Agenda()
        a.adicionar_semanal("Reunião", "2030-01-07 09:00", 60, 2)
        self.assertEqual(json.loads(a.exportar()), a.listar())
        self.assertIn("Reunião", a.exportar())
        b.adicionar("Sai", "2030-01-07 09:00", 60)
        b.importar(a.exportar())
        self.assertEqual(b.listar(), a.listar())

    def test_importar_invalido_nao_muda(self):
        a = Agenda()
        a.adicionar("A", "2030-01-10 09:00", 60)
        bom = {"titulo": "B", "data": "2030-01-12 09:00", "minutos": 30}
        ruins = ["isto não é json", "{}", "[1]", json.dumps([bom, dict(bom, minutos=0)]), json.dumps([bom, bom]), json.dumps([{"titulo": "B"}])]
        for texto in ruins:
            with self.assertRaises(ValueError):
                a.importar(texto)
        self.assertEqual([c["titulo"] for c in a.listar()], ["A"])

    def test_importado_segue_as_regras(self):
        a = Agenda()
        a.importar('[{"titulo": "B", "data": "2030-01-12 09:00", "minutos": 30}]')
        with self.assertRaises(ValueError):
            a.adicionar("C", "2030-01-12 09:10", 5)
        self.assertEqual(len(a.do_dia("2030-01-12")), 1)
