import unittest
from calc.listas import juntar_intervalos


class TestJuntarIntervalos(unittest.TestCase):
    def test_juntar(self):
        self.assertEqual(juntar_intervalos([[1, 3], [2, 6], [8, 10]]), [[1, 6], [8, 10]])
        self.assertEqual(juntar_intervalos([[8, 10], [1, 3], [2, 6]]), [[1, 6], [8, 10]])
