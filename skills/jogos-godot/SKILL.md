---
name: jogos-godot
version: "1.0.0"
author: zylos
origem: medições do zylos com modelos escrevendo jogos (F93.31); método de gamedev-skills/awesome-gamedev-agent-skills (Apache-2.0)
license: MIT
description: "Jogo no Godot do pedido até a entrega: projeto que abre de primeira, teste jogando com as teclas e melhoria em passadas."
metadata:
  zylos:
    tags: [godot, jogo, gdscript, f93]
    related_skills: [pecas-3d]
---
# Jogos no Godot

## Quando usar

Antes de escrever ou mudar um jogo para `godot.rodar`. Se o jogo for 3D, leia também `pecas-3d`: personagem que anda, modelos e física Jolt.

## O projeto que abre de primeira

Quase todo jogo que não abre tem erro no `.tscn` ou no `project.godot` escrito à mão. Deixe os dois assim, curtos, e monte o resto no código:

```ini
config_version=5

[application]

config/name="Nome"
run/main_scene="res://main.tscn"

[display]

window/size/viewport_width=1152
window/size/viewport_height=648
```

```ini
[gd_scene load_steps=2 format=3]

[ext_resource type="Script" path="res://main.gd" id="1"]

[node name="Main" type="Node2D"]
script = ExtResource("1")
```

1. Crie nós, formas de colisão, malhas e textos em `_ready()`, com `Tipo.new()` e `add_child()`. Não escreva blocos, moedas ou inimigos um por um: use `for`.
2. Não escreva a seção `[input]`: um valor errado ali faz o Godot ignorar o arquivo inteiro. Setas, Enter e Esc já existem como `ui_left`, `ui_right`, `ui_up`, `ui_down`, `ui_accept` e `ui_cancel`. Para outras teclas, use `Input.is_physical_key_pressed(KEY_R)` ou, no aperto, `_unhandled_input(e)` com `e is InputEventKey and e.pressed and not e.echo and e.physical_keycode == KEY_R`.
3. Um arquivo `.gd` por tipo de objeto que tem vida própria; o resto fica em `main.gd`. Não repita nome de função.
4. O nó raiz guarda o que se confere: `var pontos := 0` e `var estado := "jogando"`.
5. Movimento e regra em `_physics_process(delta)`. Em `move_and_slide()`, `velocity` já é por segundo: não multiplique por `delta`.

6. `var x := ...` só vale quando o tipo é conhecido. Com valor de dicionário, de `Variant` ou de função sem tipo, escreva `var x: int = ...`; senão o roteiro não abre.

## Erros que passam despercebidos

- `queue_free()` só remove no fim do quadro. Conte pontos por uma variável, não pelos nós que sobraram, e ignore quem já tem `is_queued_for_deletion()`.
- Em sinal de colisão, criar corpo ou desligar uma forma na hora dá erro: use `call_deferred` ou `set_deferred`.
- Recomeçar com `get_tree().reload_current_scene()` não tira a pausa: ponha `get_tree().paused = false` antes. O recorde da sessão fica em `static var`, que sobrevive.
- Com o jogo pausado, só recebe tecla o nó com `process_mode = Node.PROCESS_MODE_ALWAYS`.
- Em jogo de grade, guarde a próxima direção e compare com a do último passo dado, não com a última tecla.
- `JSON.parse_string` devolve todo número como decimal: 3 volta 3.0 e não acha a chave 3 de um dicionário. Converta com `int()`.
- Em cena 3D sem luz, os objetos podem sair pretos. Crie câmera, luz e ambiente no código.

## Jogar antes de entregar

Chame `godot.rodar` com `jogadas`. O plano cobre começo, vitória, derrota e recomeço, e confere antes e depois de cada tecla:

```json
[{"conferir": "estado == 'jogando' and pontos == 0"},
 {"segurar": "Right"}, {"conferir": "pontos > 0", "ate": 5}, {"soltar": "Right"},
 {"tecla": "R"}, {"conferir": "pontos == 0"}]
```

A conta roda no nó raiz: use `get_node("Jogador").position.x`, porque `$Jogador` não vale ali. Se uma jogada falhar, conserte o jogo; só mude o plano se ele pedia algo que o jogo não promete.

## Melhorar em passadas

Com o jogo funcionando, cada passada muda uma coisa só: jogue, mude, jogue o mesmo plano de novo. Ficou melhor, guarde; piorou ou quebrou, desfaça. Pare em 3 passadas, ou no número que a pessoa pediu, e diga o que mudou em cada uma.

## Autoconferência

- [ ] `project.godot` e `main.tscn` ficaram curtos, e o resto é criado no código.
- [ ] As `jogadas` passaram do começo ao recomeço, com vitória e derrota.
- [ ] A resposta diz o que foi jogado e o que não foi testado, como o som.
