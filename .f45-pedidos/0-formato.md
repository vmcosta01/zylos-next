# Formato de resposta (vale para todos os pedidos desta pasta)

Responda só com:
- arquivo NOVO: um bloco ```rust cuja primeira linha é `// ARQUIVO: <caminho>`;
- edição de arquivo existente: uma linha `// ARQUIVO: <caminho>` e depois blocos
```
BUSCAR
<trecho exato que existe hoje>
TROCAR
<trecho novo>
FIM
```
Em TODO código, cada linha começa com "¦ " (barra quebrada + espaço), inclusive linhas vazias e linhas só com "}" ou "});". Marcadores (`// ARQUIVO:`, BUSCAR, TROCAR, FIM) sem "¦ ". Termine com a linha "ACABOU". Nunca mande um arquivo existente inteiro.

Escreva o código já simples: siga AGENTS.md e o estilo do código em volta; explícito e legível; retorno cedo; sem abstração, comentário ou caso especial que não faz falta; nomes em português; mude só o necessário. Teste novo guarda comportamento: valor esperado escrito à mão, sem repetir outro teste. Rust edição 2021, `#![forbid(unsafe_code)]`, sem `unwrap` fora de teste, sem crates novos.
