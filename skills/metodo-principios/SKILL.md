---
name: metodo-principios
version: "1.0.0"
author: zylos
origem: pstack — poteto-mode e playbooks (MIT; F34.9)
license: MIT
description: Porta de entrada do pacote de métodos. Roteia a situação para a skill certa e fixa os princípios que valem sempre.
metadata:
  zylos:
    tags: [metodo, principios, roteador, qualidade]
    related_skills: [metodo-corrigir-defeito, metodo-refatorar, metodo-abrir-pr, metodo-arena, metodo-interrogar, metodo-registro-decisoes, metodo-raio-de-impacto, metodo-entrevistar-desenho, metodo-bloco-provado]
---
# Método — Princípios e Roteador

## Quando usar

Use no início de qualquer tarefa de código, antes de abrir outra skill do pacote.

Não use para executar a tarefa em si: esta skill roteia e fixa princípios. A execução fica na skill escolhida.

## Regras

- Atacar a premissa antes de construir: se a premissa cair, pare e reporte.
- Provar que funciona executando: sem saída de comando, não há prova.
- Causa raiz e não sintoma: conserte onde o defeito nasce.
- Unidades pequenas e verificáveis: cada passo termina com critério de parada.
- Testar comportamento e não implementação: o teste quebra se o comportamento mudar, não se o código mudar.
- Separar o estado compartilhado antes de paralelizar: defina quem escreve o quê antes de delegar.
- Operação repetível sem efeito dobrado: rodar duas vezes não muda o resultado.
- Explicar todo número: todo número tem origem, comando ou medição.
- Guardar o contexto: delegue leitura longa a uma filha com contexto novo.
- Não travar esperando a pessoa quando o passo é reversível; parar quando é irreversível.
- Transformar lição repetida em estrutura: teste ou trava, não aviso.

## Roteador

| Situação | Skill do pacote |
|---|---|
| Defeito relatado | `metodo-corrigir-defeito` |
| Código funciona, mas está difícil de mudar | `metodo-refatorar` |
| Abrir PR | `metodo-abrir-pr` |
| Decidir entre abordagens | `metodo-arena` |
| Interrogar uma decisão ou premissa | `metodo-interrogar` |
| Registrar decisão | `metodo-registro-decisoes` |
| Medir impacto de uma mudança | `metodo-raio-de-impacto` |
| Entrevistar sobre o desenho | `metodo-entrevistar-desenho` |
| Provar um bloco antes de seguir | `metodo-bloco-provado` |

## Como aplicar

1. Leia a situação e escolha uma linha da tabela.
2. Carregue a skill escolhida com `skills.ler` e siga-a.
3. Se a situação não couber em nenhuma linha, aplique as Regras e escolha a mais próxima.
4. Se a premissa da tarefa estiver errada, pare antes de construir e reporte o que derrubou a premissa.

## Autoconferência

- [ ] Escolhi uma skill da tabela antes de começar a executar.
- [ ] Cada número que escrevi tem origem ou medição.
- [ ] Nenhum passo irreversível foi dado sem confirmação.
- [ ] Lições repetidas viraram teste ou trava, não aviso.
