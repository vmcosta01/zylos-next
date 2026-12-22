import unittest
from calc.textos import inverter_dict


class TestInverterDict(unittest.TestCase):
    def test_inverter(self):
        self.assertEqual(inverter_dict({"a": 1, "b": 2}), {1: "a", 2: "b"})
