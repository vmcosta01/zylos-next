import unittest

from calculo import Calculadora, ErroDeConta, avaliar


class Teste4(unittest.TestCase):
    def nova(self):
        c = Calculadora()
        c.definir("x", 10)
        c.definir_funcao("dobro", ["n"], "n*2")
        c.definir_funcao("soma", ["a", "b"], "a+b")
        c.definir_funcao("mais_x", ["a"], "a+x")
        c.definir_funcao("esconde", ["x"], "dobro(x)+1")
        return c

    def test_chamadas(self):
        c = self.nova()
        for texto, valor in [("dobro(21)", 42), ("soma(1,5; 2)", 3.5), ("soma(dobro(2); 1)^2", 25), ("mais_x(1)", 11), ("esconde(3)+x", 17)]:
            self.assertEqual(c.avaliar(texto), valor, texto)

    def test_sem_parametros(self):
        c = Calculadora()
        c.definir_funcao("sete", [], "7")
        self.assertEqual(c.avaliar("sete()*2"), 14)

    def test_erros(self):
        c = self.nova()
        c.definir_funcao("f", ["n"], "f(n)")
        for texto in ["g(1)", "soma(1)", "dobro(1; 2)", "dobro(", "dobro()", "f(1)", "n"]:
            with self.assertRaises(ErroDeConta, msg=texto):
                c.avaliar(texto)

    def test_cinquenta_chamadas_cabem(self):
        c = Calculadora()
        c.definir_funcao("f0", ["n"], "n+1")
        for i in range(1, 51):
            c.definir_funcao("f%d" % i, ["n"], "f%d(n)+1" % (i - 1))
        self.assertEqual(c.avaliar("f49(0)"), 50)
        with self.assertRaises(ErroDeConta):
            c.avaliar("f50(0)")
