using System;

namespace Exemplo.Banco
{
    public interface IRegistro
    {
        void Anotar(string texto);
    }

    public enum Moeda { Real, Dolar }

    public struct Valor
    {
        public int Centavos;
        public int Dobro() => Centavos * 2;
    }

    public record Resumo(int Total);

    public abstract class Base
    {
        protected void Conferir(int valor)
        {
            if (valor < 0) throw new ArgumentException("negativo");
        }
    }

    public class Conta : Base, IRegistro
    {
        private int saldo;
        public int Saldo { get { return Juros.Aplicar(saldo); } }

        public Conta(Moeda moeda)
        {
            Anotar("abriu");
        }

        public void Anotar(string texto) => Console.WriteLine(texto);

        public void Depositar(int valor)
        {
            this.Conferir(valor);
            int Local(int x) { return x; }
            saldo += Juros.Aplicar<int>(Local(valor));
        }
    }
}
