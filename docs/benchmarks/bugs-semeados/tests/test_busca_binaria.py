import unittest
from calc.listas import busca_binaria


class TestBuscaBinaria(unittest.TestCase):
    def test_busca(self):
        lista = [1, 3, 5, 7, 9]
        for i, v in enumerate(lista):
            self.assertEqual(busca_binaria(lista, v), i)
        self.assertEqual(busca_binaria(lista, 4), -1)
        self.assertEqual(busca_binaria([], 1), -1)
