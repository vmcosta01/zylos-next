import unittest
from calc.textos import contar_palavras


class TestContarPalavras(unittest.TestCase):
    def test_contar(self):
        self.assertEqual(contar_palavras("um dois tres"), 3)
        self.assertEqual(contar_palavras("  um   dois\ttres\n"), 3)
