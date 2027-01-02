# zylos-personagem

Personagem 3D pronto para jogo (F112): de uma ficha curta sai um `.glb` com corpo, roupa, esqueleto e quatro movimentos, sem abrir programa nenhum. Quem usa é a ferramenta `personagem.criar`, do `zylos-ferramentas`.

## O que tem dentro

- `corpo`: da ficha às formas do corpo, do rosto, do cabelo e da roupa, com os ossos.
- `malha`: das formas à superfície, com cada ponto preso aos ossos certos.
- `movimento`: parado, andar, correr e pular, para pessoa e para bicho de quatro patas.
- `confere`: acha buraco, tranco, pé fora do chão, roupa furada e superfície esticada, e diz o que fazer.
- `compara`: mede a diferença para um desenho e ajusta a ficha.
- `foto`: foto do personagem em seis posições, para o bot olhar.
- `glb`: grava o arquivo que o Godot abre.
- `conta`: vetores e giros.

## Testar

```sh
cargo test -p zylos-personagem
cargo run --release -p zylos-personagem --example tres -- pasta-de-saida
```

O exemplo grava um menino, uma mulher e um cachorro, cada um com a foto e a conferência.

## Documentos

- [Runbook: imagem, vídeo, voz, OCR, checagens de material (zylos)](../../runbooks/rb-zylos-multimodal.md)
