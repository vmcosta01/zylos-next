import unittest
from calc.numeros import media


class TestMedia(unittest.TestCase):
    def test_media(self):
        self.assertEqual(media([2, 4]), 3)
        self.assertAlmostEqual(media([1, 2]), 1.5)
