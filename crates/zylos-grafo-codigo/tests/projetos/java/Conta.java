package exemplo.banco;

import java.util.List;

interface Registro {
    void anotar(String texto);
}

enum Moeda {
    REAL,
    DOLAR;

    String sigla() {
        return "R$";
    }
}

abstract class Base {
    protected void conferir(int valor) {
        if (valor < 0) {
            throw new IllegalArgumentException("negativo");
        }
    }
}

public class Conta extends Base implements Registro {
    private int saldo;
    private final Moeda moeda;

    public Conta(Moeda moeda) {
        this.moeda = moeda;
    }

    @Override
    public void anotar(String texto) {
        System.out.println(moeda.sigla() + texto);
    }

    public void depositar(int valor) {
        this.conferir(valor);
        saldo += Juros.aplicar(valor);
        anotar("depositou");
    }

    record Resumo(int total, List<String> linhas) {
        int dobro() {
            return total * 2;
        }
    }
}
