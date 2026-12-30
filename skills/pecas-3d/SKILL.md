---
name: pecas-3d
version: "1.0.0"
author: zylos
origem: medições do zylos com modelos escrevendo peças (F93.25)
license: MIT
description: "Peça 3D com medida, impressão 3D ou modelo para jogo: escolhe entre Blender e Sculta e evita os erros que deixam a peça aberta ou partida."
metadata:
  zylos:
    tags: [blender, 3d, impressao, stl, glb, godot, f93]
    related_skills: [sculta]
---
# Peças 3D

## Quando usar

Antes de `blender.criar`, `sculta.criar`, `blender.compactar` ou de um jogo 3D em `godot.rodar`.

## Qual programa

- **Blender** (`blender.criar`): imagem realista, cenário, personagem, animação e formas livres.
- **Sculta** (`sculta.criar`): peça com medidas para impressão 3D (.stl, .3mf) ou engenharia (.step). Leia a skill `sculta` antes. Se ele não estiver instalado, use o Blender; só o .step fica sem saída.

## Peça única no Blender

1. `bpy.ops.object.join()` empilha as malhas e não funde os sólidos. Para uma peça só, use o modificador BOOLEAN com UNION e aplique.
2. Sólidos que só se encostam numa face não se fundem bem. Faça uma parte avançar um pouco para dentro da outra. No corte, a ferramenta passa um pouco da superfície, menos na face que define a medida.
3. Some primeiro tudo o que é cheio; corte depois todos os vazios.
4. Use `solver = 'EXACT'`, aplique um modificador de cada vez, com o objeto ativo, e apague a ferramenta depois.
5. `primitive_cube_add(size=1)` centra o cubo na posição dada. No cilindro, `depth` é a altura inteira e a posição também é o centro. Aplique a escala antes do BOOLEAN.
6. Forma qualquer: `mesh.from_pydata`, com todas as faces e as normais para fora.

```python
import bpy

def booleano(alvo, outro, operacao):
    m = alvo.modifiers.new("b", "BOOLEAN")
    m.operation, m.solver, m.object = operacao, "EXACT", outro
    bpy.context.view_layer.objects.active = alvo
    bpy.ops.object.modifier_apply(modifier="b")
    bpy.data.objects.remove(outro)
```

## Alterar um modelo pronto

- `partir_de` abre o .glb, .stl, .obj, .fbx ou .blend antes do roteiro. O original não muda; o resultado sai em `modelo`, com outro nome.
- Ache a peça pelo que ela é, e não por um nome adivinhado: imprima `[(o.name, tuple(o.dimensions)) for o in bpy.data.objects]` numa primeira passada.
- Não chame `read_factory_settings` nem apague tudo no começo do roteiro: isso joga fora o modelo.

## Cor que chega ao arquivo

- .glb, .obj e .fbx guardam cor lisa no `Base Color` do Principled BSDF ou uma imagem ligada a ele. Ruído, rampa e outros nós de conta só aparecem na `imagem`; no arquivo, a peça sai sem cor.
- .stl não guarda cor nenhuma.

## Modelo para jogo

- Página da web: `blender.compactar` com `para: "web"` deixa o .glb bem menor. No three.js, ligue o `MeshoptDecoder` no `GLTFLoader`.
- Godot: ele recusa .glb comprimido. Use o arquivo original, ou `para: "godot"` com `simplificar`.

## Jogo 3D no Godot

- O `project.godot` escrito à mão usa a física antiga. Para o Jolt, que o Godot já traz:

```ini
[physics]

3d/physics_engine="Jolt Physics"
```

- Navegação e ruído também já vêm nele: `NavigationRegion3D` e `FastNoiseLite`.
- Com `foto`, `godot.rodar` mostra a tela no fim de `segundos` (só no Windows). Sem câmera ou sem luz, a tela sai lisa ou escura.

## Autoconferência

A ferramenta devolve as medidas e o estado de cada peça.

- Compare as três medidas com o pedido, uma por uma. O volume ajuda a achar furo que não furou.
- "pedaços soltos" ou "malha não fecha" numa peça que devia ser uma só é defeito: volte aos passos 1 a 4.
- Plano, folha e tecido são abertos de propósito, e um cenário tem vários objetos.
- Medida certa não prova forma certa: peça também a `imagem` com `quatro_lados` e olhe cada vista. Ela é rápida; a `imagem` comum fica para o fim, com a câmera e a luz do roteiro.
- "Ficou de fora do arquivo" ou "Perdeu a cor" quer dizer que o arquivo não é igual à cena: conserte, ou conte à pessoa. Ferramenta de corte escondida pode ficar de fora; melhor apagá-la.
- Não diga que a peça está pronta com um defeito desses em aberto: conte à pessoa.

Em .stl, cada 1 vira 1 mm no fatiador. Peça de 4 cm sai com 40, e não com 0.04.
