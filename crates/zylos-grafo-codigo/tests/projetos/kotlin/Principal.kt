package exemplo.banco

fun main() {
    val conta = Conta.nova()
    conta?.depositar(10)
    listOf(1, 2).forEach { conta.dobrar() }
}
