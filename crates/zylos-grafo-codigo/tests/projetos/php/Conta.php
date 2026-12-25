<?php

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
