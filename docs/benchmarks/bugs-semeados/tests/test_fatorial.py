import unittest
from calc.numeros import fatorial


class TestFatorial(unittest.TestCase):
    def test_fatorial(self):
        self.assertEqual(fatorial(0), 1)
        self.assertEqual(fatorial(1), 1)
        self.assertEqual(fatorial(5), 120)
