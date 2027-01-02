---
name: sculta
version: "1.0.0"
author: zylos
origem: wrong-nebula/sculta 0.6.0 (guia oficial, MIT), adaptado e medido na F93.28
license: MIT
description: "Linguagem do Sculta para a ferramenta sculta.criar: peça exata de impressão 3D ou engenharia, com sintaxe, limites e receitas prontas."
metadata:
  zylos:
    tags: [sculta, 3d, cad, impressao, stl, 3mf, step, f93]
    related_skills: [pecas-3d]
---
# Sculta

## Quando usar

Antes de escrever um roteiro `.sculta` para `sculta.criar`. A linguagem é própria e parece Python sem ser: quem escreve de cabeça erra quase sempre.

## Regras

1. **Unidade e eixos.** Z para cima, em metros se nada for dito. Comece peça em milímetros com `units("mm")`.
2. **Posição.** Todo sólido nasce centrado em (0,0,0), também na altura. Use `z0=0` para apoiar no chão ou `at=(x,y,z)` para o centro.
3. **Atribuição e etapas.** `nome = forma | etapa | etapa`. Em linha nova, a etapa começa por `|`.
4. **Uma peça por nome.** Toda variável com sólido sai no arquivo. Ponha `_` na frente das ferramentas de corte e das partes provisórias: `_furo = cyl(2, 10)`.
5. **Somar e cortar.** `add(outra)` funde; `cut(ferramenta)` tira; `cut(ferramenta, at=[(x,y,z), ...])` repete o corte. No `add`, as partes entram um pouco uma na outra; no `cut`, a ferramenta passa da peça.
6. **Listas.** `[expr for i in range(n) if cond]` funciona e vale como a união das formas. Não existe bloco `for`, `if` nem `while`.
7. **Funções** numa linha só: `def f(a=1) = expr`.
8. **Ângulos.** `rot(x, y, z)` usa graus; `sin` e `cos` usam radianos: `cos(2 * pi * i / n)`. Trocar os dois põe os furos no lugar errado sem mudar o volume.
9. **Texto.** Nome de variável sem acento. `#` abre comentário; `//` é divisão inteira.
10. **Ordem.** `bevel()` antes de `shell()`.

Na dúvida sobre `radial()` e `array()`, prefira a lista com `cos` e `sin` do exemplo das engrenagens.

## Limites

4.096 comandos por roteiro, 200.000 faces por peça, 512 itens por lista e 256 cópias em `array()` ou `radial()`.

## Receitas

### Par de engrenagens
```sculta
units("mm")
m = 2.0
z1 = 12
z2 = 24
h = 8.0
cd = m * (z1 + z2) / 2

def ring(n, r, z=0) = [(r * cos(2 * pi * i / n), r * sin(2 * pi * i / n), z) for i in range(n)]

_hole = cyl(2.5, h + 4)
pinion = gear(z1, module=m, h=h, bore=3, z0=0)
  | mat("steel", color=(0.62, 0.68, 0.76), metallic=0.9, roughness=0.25)
wheel = gear(z2, module=m, h=h, bore=4, z0=0)
  | cut(_hole, at=ring(6, 13, h / 2))
  | rot(0, 0, 180 / z2)
  | move(cd, 0, 0)
  | mat("brass", color=(0.82, 0.66, 0.28), metallic=0.88, roughness=0.28)
```

### Placa com cinco furos
```sculta
flange = box(4, 2, 0.4)
  | mat("brushed_steel", color=(0.55, 0.68, 0.85), metallic=0.9, roughness=0.25)
  | cut(cyl(0.5, 1.0))
  | cut(cyl(0.25, 1.0), at=[(-1.4,-0.5,0), (-1.4,0.5,0), (1.4,-0.5,0), (1.4,0.5,0)])
```

### Caixa oca com cantos chanfrados
```sculta
enclosure = box(3.0, 2.0, 1.0, z0=0)
  | bevel(vertical, 0.2, segs=3)
  | shell(0.15, open_top=true)
  | mat("anodized_teal", color=(0.18, 0.56, 0.60), metallic=0.7, roughness=0.35)
```

### Parafuso com rosca
```sculta
_head = cyl(0.7, 0.4, segs=6, z0=0)
_shank = thread(0.32, 0.42, 0.16, 6) | align_z0(0.38)
bolt = _head | add(_shank)
  | mat("titanium", color=(0.74, 0.78, 0.84), metallic=0.92, roughness=0.22)
```

### Caneca com alça
```sculta
_body = cyl(0.5, 1.0, segs=32, z0=0) | shell(0.08, open_top=true)
_handle = arc_tube(center=(0.48, 0, 0.5), rx=0.26, rz=0.28, start=-85, end=85, r=0.065)
mug = _body | add(_handle)
  | mat("terracotta", color=(0.72, 0.36, 0.24), metallic=0.0, roughness=0.72)
```

## Referências

Receitas e limites do guia oficial do [Sculta](https://github.com/wrong-nebula/sculta), de Wrong Nebula, licença MIT. Testado com a versão 0.6.0; o projeto muda quase todo dia.

## Autoconferência

A resposta traz as medidas, o volume e os defeitos de cada peça. Compare com o pedido e olhe a imagem, que mostra quatro lados. Erro volta em inglês com a linha (`line 2: unknown identifier`): conserte só aquela linha e gere de novo.

Se o mesmo erro voltar três vezes, faça a peça no Blender (skill `pecas-3d`).
