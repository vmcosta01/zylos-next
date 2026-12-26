//! Os projetos inventados de `linguagens.rs`: o nome de cada arquivo e o texto dele.
//!
//! Moram aqui, e não em arquivos soltos, porque o repositório só aceita código em Rust fora das
//! exceções (`examples/tests/regras.rs`).

pub const JAVA: &[(&str, &str)] = &[
    (
        "Conta.java",
        r#"package exemplo.banco;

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
"#,
    ),
    (
        "Juros.java",
        r#"package exemplo.banco;

public final class Juros {
    static int aplicar(int valor) {
        return arredondar(valor * 1.01);
    }

    private static int arredondar(double valor) {
        return (int) valor;
    }
}
"#,
    ),
    (
        "Principal.java",
        r#"package exemplo.banco;

public class Principal {
    public static void main(String[] args) {
        Conta conta = new Conta(Moeda.REAL);
        Runnable tarefa = () -> conta.depositar(10);
        tarefa.run();
    }
}
"#,
    ),
];

pub const CSHARP: &[(&str, &str)] = &[
    (
        "Conta.cs",
        r#"using System;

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
"#,
    ),
    (
        "Juros.cs",
        r#"namespace Exemplo.Banco;

public static class Juros
{
    public static int Aplicar(int valor) => Arredondar(valor * 1.01);

    private static int Arredondar(double valor)
    {
        return (int)valor;
    }
}
"#,
    ),
    (
        "Principal.cs",
        r#"namespace Exemplo.Banco;

public class Principal
{
    public static void Main(string[] args)
    {
        var conta = new Conta(Moeda.Real);
        conta?.Depositar(10);
    }
}
"#,
    ),
];

pub const KOTLIN: &[(&str, &str)] = &[
    (
        "Conta.kt",
        r#"package exemplo.banco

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
"#,
    ),
    (
        "Juros.kt",
        r#"package exemplo.banco

typealias Centavos = Int

object Juros {
    fun aplicar(valor: Int): Int = arredondar(valor * 1.01)

    private fun arredondar(valor: Double): Int {
        return valor.toInt()
    }
}
"#,
    ),
    (
        "Principal.kt",
        r#"package exemplo.banco

fun main() {
    val conta = Conta.nova()
    conta?.depositar(10)
    listOf(1, 2).forEach { conta.dobrar() }
}
"#,
    ),
];

pub const PHP: &[(&str, &str)] = &[
    (
        "Conta.php",
        r#"<?php

namespace Exemplo\Banco;

interface Registro
{
    public function anotar(string $texto): void;
}

enum Moeda: string
{
    case Real = 'R$';

    public function sigla(): string
    {
        return $this->value;
    }
}

trait Conferencia
{
    protected function conferir(int $valor): void
    {
        if ($valor < 0) {
            throw new \InvalidArgumentException('negativo');
        }
    }
}

abstract class Base
{
}

class Conta extends Base implements Registro
{
    use Conferencia;

    private int $saldo = 0;

    public function anotar(string $texto): void
    {
        echo formatar($texto);
    }

    public function depositar(int $valor): void
    {
        $this->conferir($valor);
        $this->saldo += Juros::aplicar($valor);
        $this?->anotar('depositou');
    }
}

function formatar(string $texto): string
{
    return trim($texto);
}
"#,
    ),
    (
        "Juros.php",
        r#"<?php

namespace Exemplo\Banco;

final class Juros
{
    public static function aplicar(int $valor): int
    {
        return self::arredondar($valor * 1.01);
    }

    private static function arredondar(float $valor): int
    {
        return (int) $valor;
    }
}
"#,
    ),
    (
        "principal.php",
        r#"<?php

use Exemplo\Banco\Conta;

function principal(): void
{
    $conta = new Conta();
    $conta->depositar(10);
    \Exemplo\Banco\formatar('fim');
}
"#,
    ),
];
