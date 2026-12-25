namespace Exemplo.Banco;

public static class Juros
{
    public static int Aplicar(int valor) => Arredondar(valor * 1.01);

    private static int Arredondar(double valor)
    {
        return (int)valor;
    }
}
