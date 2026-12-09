import unittest
from calc.listas import soma_lista


class TestSomaLista(unittest.TestCase):
    def test_soma(self):
        self.assertEqual(soma_lista([1, 2, 3, 4]), 10)
        self.assertEqual(soma_lista([]), 0)
        self.assertEqual(soma_lista([7]), 7)
