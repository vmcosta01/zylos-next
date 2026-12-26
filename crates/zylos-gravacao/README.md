# zylos-gravacao

Ensinar uma tarefa gravando a tela (F65.17): a pessoa grava o procedimento explicando em voz
alta, e a gravação vira um roteiro em Markdown que alimenta a entrevista de tarefa (F47.1).

Tudo roda na máquina de quem usa. O teclado nunca é lido, porque ali passam senhas.

## Como usar

```sh
zylos-cli ensinar gravar minha-tarefa     # Enter começa, Enter termina
zylos-cli ensinar roteiro minha-tarefa    # escreve roteiro.md e a pasta fotos
```

Para o bot, a ferramenta `gravacao.roteiro` faz o segundo passo. Gravar é só no terminal, com a
pessoa presente. O passo a passo e as falhas comuns estão em
[`rb-zylos-integracoes.md`](../../runbooks/rb-zylos-integracoes.md).

## Módulos

| Módulo | O que faz |
|---|---|
| `capturar` | Grava a tela e o microfone com o ffmpeg; no Windows, anota os cliques e o título da janela |
| `midia` | Roda o ffmpeg e o whisper.cpp, com cancelamento |
| `transcricao` | Lê a saída do whisper.cpp e marca o trecho duvidoso (também usada em `zylos-cli audiencia`) |
| `fotos` | Escolhe até 60 momentos (cliques primeiro, depois falas) e tira as fotos |
| `marcas` | Lê e grava `marcas.jsonl` |
| `roteiro` | Monta o Markdown |
| `processar` | Junta tudo |

## Limites

- Grava no Windows e no Linux com X11. No Linux, sem anotar cliques.
- A transcrição é rascunho: trecho de baixa confiança sai com `«?revisar»`.
- Os testes usam vídeo sintético, uma tela Xvfb e um `whisper-cli` de mentira. A prova com voz e
  com o whisper.cpp de verdade é feita à mão.
