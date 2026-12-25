<?php

use Exemplo\Banco\Conta;

function principal(): void
{
    $conta = new Conta();
    $conta->depositar(10);
    \Exemplo\Banco\formatar('fim');
}
