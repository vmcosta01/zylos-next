import unittest
from calc.listas import maior


class TestMaior(unittest.TestCase):
    def test_maior(self):
        self.assertEqual(maior([3, 9, 2]), 9)
        self.assertEqual(maior([-5, -2, -8]), -2)
