package exemplo.banco;

public final class Juros {
    static int aplicar(int valor) {
        return arredondar(valor * 1.01);
    }

    private static int arredondar(double valor) {
        return (int) valor;
    }
}
