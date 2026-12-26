---
name: metodo-interrogar
version: "1.0.0"
author: zylos
origem: pstack (MIT; F34.9)
license: MIT
description: "Revisão que tenta quebrar uma mudança: só vale o problema provado rodando algo contra o código real."
metadata:
  zylos:
    tags: [metodo, revisão, adversarial, prova, execução]
    related_skills: [metodo-principios, metodo-corrigir-defeito, metodo-bloco-provado]
---
# Método Interrogar

## Quando usar

Use para revisar uma mudança ou um desenho antes de aceitar, quando o risco é um defeito escondido.
Use quando dá para provar cada achado rodando algo contra o código real.

Não use para revisão de estilo ou de nomenclatura. Não use quando não há como executar nada.
Não use para aprovar mudança sem diff: primeiro gere o diff.

## Regras

- Só sobrevive achado provado por execução.
- Cada achado traz comando, saída e código de saída.
- Quem coordena roda o comando de novo antes de aceitar o achado.
- Achado sem execução vira "não provado" e não bloqueia.
- Só entra na entrega o achado que contraria a intenção escrita.

## 1. Enquadrar

Escreva a intenção em suas palavras: o que a mudança deveria fazer e o que não deveria fazer.
Gere o diff da mudança contra a base de referência.
Se a intenção não couber em poucas frases, divida a mudança e revise uma parte por vez.

## 2. Mandar adversários

Abra uma conversa nova para cada adversário (`agente.delegar`), só com a intenção e o diff.
Dê a cada um uma pasta própria com a mudança aplicada, incluindo alterações ainda não confirmadas.
Ordene cada adversário a tentar quebrar a mudança, não a confirmar.
Se um adversário falhar, siga com os restantes e registre a queda.

## 3. Exigir prova

Cada achado deve trazer o comando executado, a saída e o código de saída.
Aceite como prova um teste que falha, um script de reprodução ou saída de comando que mostre o comportamento errado.
Achado sem comando, sem saída ou sem código de saída não é achado: marque como não provado.

## 4. Conferir

Quem coordena roda de novo o comando de cada achado, na pasta da mudança.
Descarte o achado se o comando não reproduzir a falha.
Descarte o achado se a saída não mostrar comportamento errado contra a intenção.
Mantenha só o achado que reproduz e contraria a intenção.

## 5. Separar o não provado

Liste à parte os achados sem execução, marcados como não provados.
Não provado não bloqueia a entrega e não vira correção.
Se um achado não provado parece importante, transforme-o em comando e rode antes de decidir.

## Entrega

Entregue a intenção, em suas palavras.
Liste os achados provados, cada um com comando, saída e código de saída.
Liste os descartados, com o motivo de cada um.
Liste os não provados à parte.

## Autoconferência

- [ ] A intenção foi escrita em poucas frases antes de mandar os adversários.
- [ ] Cada adversário recebeu intenção e diff em conversa nova e pasta própria.
- [ ] Cada achado aceito traz comando, saída e código de saída.
- [ ] Quem coordena rodou de novo o comando de cada achado.
- [ ] Achados que não reproduzem ou não contrariam a intenção foram descartados com motivo.
- [ ] Achados sem execução estão listados à parte como não provados e não bloqueiam.
