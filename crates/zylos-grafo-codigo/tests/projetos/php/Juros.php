<?php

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
