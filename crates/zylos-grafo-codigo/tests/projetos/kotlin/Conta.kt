package exemplo.banco

interface Registro {
    fun anotar(texto: String)
}

enum class Moeda { REAL, DOLAR }

data class Resumo(val total: Int)

open class Base {
    protected fun conferir(valor: Int) {
        require(valor >= 0)
    }
}

class Conta(private val moeda: Moeda) : Base(), Registro {
    private var saldo = 0

    override fun anotar(texto: String) = println(texto)

    fun depositar(valor: Int) {
        this.conferir(valor)
        saldo += Juros.aplicar(valor)
        anotar("depositou")
    }

    companion object {
        fun nova(): Conta = Conta(Moeda.REAL)
    }
}

fun Conta.dobrar() {
    depositar(2)
}
