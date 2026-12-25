package exemplo.banco

typealias Centavos = Int

object Juros {
    fun aplicar(valor: Int): Int = arredondar(valor * 1.01)

    private fun arredondar(valor: Double): Int {
        return valor.toInt()
    }
}
