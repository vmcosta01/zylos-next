# zylos-gravacao

Ensinar uma tarefa gravando a tela (F65.17): a pessoa grava o procedimento explicando em voz
alta, e a gravação vira um roteiro em Markdown que alimenta a entrevista de tarefa (F47.1) e um guia com prints, em Word ou
PDF, para outra pessoa seguir.

Tudo roda na máquina de quem usa. O teclado nunca é lido, porque ali passam senhas.

## Como usar

```sh
zylos-cli ensinar gravar minha-tarefa     # Enter começa, p pausa e volta, Enter termina
zylos-cli ensinar cortar minha-tarefa --de 1:05 --ate 1:20   # tira o que não devia aparecer
zylos-cli ensinar roteiro minha-tarefa    # escreve roteiro.md, guia.json e a pasta fotos
zylos-cli ensinar guia minha-tarefa --nome "Fulano" --pdf    # cobre os dados e faz o documento
```

No app, a mesma coisa fica em Documentos. Para o bot, `gravacao.roteiro` lê a gravação e
`gravacao.guia` escreve o guia. Gravar só começa com uma pessoa, no terminal ou no app. O passo a passo e as falhas comuns estão em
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
| `cortar` | Tira um trecho do vídeo e apaga o que tinha sido feito dele |
| `guia` | O passo a passo (`guia.json`) e o Word |
| `tarja` | Cobre dados sigilosos nas fotos, com o tesseract, e nos textos; guarda quais fotos já foram conferidas |

## Limites

- Grava no Windows e no Linux com X11. No Linux, sem anotar cliques.
- A tarja automática depende do que o tesseract lê; por isso o app mostra cada print antes do
  documento, e a pessoa cobre à mão o que faltou.
- A transcrição é rascunho: trecho de baixa confiança sai com `«?revisar»`.
- Os testes usam vídeo sintético, uma tela Xvfb e um `whisper-cli` de mentira. A prova com voz e
  com o whisper.cpp de verdade é feita à mão.
