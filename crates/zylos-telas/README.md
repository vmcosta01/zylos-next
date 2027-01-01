# zylos-telas

Telas ao vivo no chat (F85.8): lê a linguagem openui 1.0, em que o agente descreve uma tela que aparece aos poucos.

Leitor da linguagem openui 1.0 (F85.8): o agente descreve uma tela em texto curto, uma linha por peça, e ela aparece enquanto o texto chega.

## O que tem dentro

- `avaliar`: Do programa à tela: referências, contas, conferência dos campos e erros (seções 2, 3 e 8).
- `biblioteca`: As peças que uma tela pode usar, lidas de um LibrarySpec (JSON).
- `catalogo`: As peças que o zylos sabe desenhar, e o guia que o agente lê antes de escrever uma tela.
- `edicao`: Junta um remendo ao programa atual: o agente manda só as linhas que mudam (seção 7).
- `funcoes`: As funções que toda tela tem: contar, somar, filtrar, ordenar e arredondar (seção 3.4).
- `regras`: As regras de um campo de formulário: obrigatório, e-mail, tamanho e as outras (seção 5.4).
- `sessao`: A tela viva: guarda o que a pessoa mexeu e o que as ferramentas devolveram (seções 5 e 6).
- `sintaxe`: Do texto do programa às expressões: palavras, linhas e gramática (seções 1.3 a 1.6 e 4).
- `so_texto`: A tela em texto corrido, para os canais que não desenham (Telegram, WhatsApp, e-mail).
- `texto`: Do texto do agente ao texto do programa: tira as cercas de markdown (seção 1.2).
- `tipos`: Os tipos que os módulos da linguagem de telas dividem.
- `valor`: Conversão de valores: número, verdade, texto e igualdade solta, como no ECMAScript.

## Testar

```sh
cargo test -p zylos-telas
```

## Documentos

- [Runbook: conversa no cockpit e CLI (zylos)](../../runbooks/rb-zylos-chat.md)
