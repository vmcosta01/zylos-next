# Registro do laço noturno (F43.14 + F43.15)

Cada tarefa: escrita na GhostCLI (conversa nova), passe do simplificador (conversa nova), revisão
por outro modelo (conversa nova), testes `cargo test -p zylos-evolucao` + clippy `-D warnings`.

## T1 — alvo e selo (`experimento/alvo.rs`)
- Escreveu: gpt-6-astra (1 resposta, 91 s). Simplificador: gpt-6-astra (2 blocos aplicados:
  `if let Some(motivo)` no lugar de chamar `caminho_proibido` duas vezes; tirou conversão morta).
- Revisou: claude-opus-5-5[1m]. Achados reais (4, todos corrigidos): faltava teste de toque em
  caminho proibido; o selo escolhia o arquivo pelo nome curto (um selado com o mesmo nome do
  arquivo do alvo seria lido do lugar errado); caminho vazio passava no `validar`; selado
  terminando em `/` (pasta) passava. Achados falsos: nenhum.
- Correções pequenas minhas: teste usava `Cargo.toml` como "proibido" (não é); `vec![..].into()`
  que não compilava.
- Testes: 6 unitários verdes; clippy limpo.

## T2 — medir (`experimento/medir.rs`)
- Escreveu: z-ai/glm-5.3[1m] (gpt-6-astra deu "instável" 2 vezes seguidas). Simplificador:
  gpt-6-astra (2 blocos: `mut fluxo` no parâmetro, `extend` no lugar de laço).
- Revisou: claude-opus-5-5[1m] (na 2ª tentativa; a 1ª deu "instável"). Achados reais (2,
  corrigidos): a nota em linha com espaço à esquerda era fatiada na linha não aparada (perdia a
  nota e podia entrar em pânico com espaço multibyte); o teste da cauda não exercitava a troca da
  raiz por `<raiz>`. Achados falsos: nenhum.
- Correções minhas: `replace(&Cow)` não compilava; no Windows o `timeout /t` falha com stdin nulo
  (troquei por `ping`); no estouro as threads de leitura não são mais esperadas (um neto do
  comando segura o pipe e o estouro levaria o tempo inteiro do neto).
- Testes: 12 unitários do módulo verdes; clippy limpo.

## T3 — blocos e git (`experimento/blocos.rs`, `experimento/git.rs`)
- Escreveu: gpt-6-astra. Simplificador: gpt-6-astra (2 blocos: leitura do arquivo novo antes de
  ler o atual; `match` trocado por `if`).
- Revisou: claude-opus-5-5[1m]. Achados reais (corrigidos pelo gpt-6-astra numa conversa nova):
  vários blocos no mesmo arquivo eram calculados contra o original (o 2º apagava o 1º); caminho
  vazio ou com componente vazio passava; `depois` com `\r\n` num arquivo LF; faltava teste de
  tudo-ou-nada com arquivo novo; nome de ramo começando com `-`; `git init` sem conferir status.
  Meio-falso: o nome do ramo nunca começa com `-` no laço (sempre `experimento/...`), mas a guarda
  é barata e ficou. Achados falsos: nenhum.
- Correções minhas: tipo de retorno do `repo_novo` nos testes; arquivo existente que não é texto
  agora dá erro em vez de ser tratado como ausente (seria sobrescrito por um bloco "arquivo novo").
- Testes: 26 unitários do módulo verdes; clippy limpo.
