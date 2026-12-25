namespace Exemplo.Banco;

public class Principal
{
    public static void Main(string[] args)
    {
        var conta = new Conta(Moeda.Real);
        conta?.Depositar(10);
    }
}
