package exemplo.banco;

public class Principal {
    public static void main(String[] args) {
        Conta conta = new Conta(Moeda.REAL);
        Runnable tarefa = () -> conta.depositar(10);
        tarefa.run();
    }
}
