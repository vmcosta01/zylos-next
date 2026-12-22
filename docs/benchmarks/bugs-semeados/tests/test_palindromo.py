import unittest
from calc.textos import e_palindromo


class TestPalindromo(unittest.TestCase):
    def test_palindromo(self):
        self.assertTrue(e_palindromo("Ame a ema"))
        self.assertTrue(e_palindromo("ovo"))
        self.assertFalse(e_palindromo("zylos"))
