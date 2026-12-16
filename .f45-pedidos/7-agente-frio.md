# F45.12 — teste do "agente frio" + F45.13 uma casa por fato

Onde: `crates/zylos-documentos/src/agente_frio.rs` e `crates/zylos-documentos/src/fatos.rs` (novos) + ações `zylos-cli documentos frio [PASTA]` e `zylos-cli documentos fatos [PASTA]`.

## 45.12 — orientar-se só lendo os arquivos. `frio(raiz) -> Relatorio { problemas: Vec<String>, notas: Vec<String> }`, cada regra um problema claro:
- existe uma entrada pequena na raiz (`README.md`, `AGENTS.md`, `CLAUDE.md` ou `ZYLOS.md`) com no máximo 300 linhas;
- toda pasta de etapa (pasta que tem `output/` ou `check.md`, ou nome `NN-algo`) tem `CONTEXT.md`;
- dá para saber o status: cada etapa com `check.md` tem a primeira linha `pass` ou `fail: ...`; etapa sem `check.md` vira nota "não conferida";
- links e entradas sem quebra (`links::conferir`);
- nenhum fato duplicado (45.13).
- Saída com erro se houver problema. Testes: projeto exemplo bem feito passa; malfeito (sem entrada, etapa sem CONTEXT.md, check.md inválido) falha com os 3 problemas.

## 45.13 — `fatos(raiz) -> Vec<Duplicado { trecho, lugares: Vec<(arquivo, linha)> }>`: frases (linhas de texto, fora de blocos de código e títulos, com 8+ palavras depois de normalizar minúsculas/sem acento/espaços) que aparecem iguais em 2+ arquivos diferentes. Sugestão impressa: "deixe em <primeiro arquivo> e ponha um link nos outros". Ignora `_index.md` e arquivos `status: stub`. Testes: fato copiado é apontado com os 2 lugares; frase curta não; mesma frase no mesmo arquivo não.
