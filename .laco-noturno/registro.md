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

## T4 — o laço (`experimento/laco.rs` + `tests/experimento.rs`)
- Escreveu: gpt-6-astra. A 1ª resposta (laço + teste juntos) veio com as linhas de código
  grudadas sem o prefixo `¦` (não dava para reconstruir por causa dos comentários `//`);
  descartada e pedida em 2 partes: laço (gpt-6-astra) e teste de aceitação (z-ai/glm-5.3[1m],
  porque o gpt-6-astra deu "instável"). Simplificador: gpt-6-astra (1 bloco na decisão da nota).
- Revisou: claude-fable-5.2[1m] (claude-opus-5-5[1m] deu "instável"). Achados reais (3,
  corrigidos pelo gpt-6-astra numa conversa nova): falha do `descartar` era ignorada (a próxima
  tentativa cometeria lixo; agora para o experimento); a pasta de saída era criada antes de
  conferir que fica fora da raiz; o teste de aceitação não media o tempo (agora `rodar` inteiro
  em < 5 s, o que só acontece se o processo que dorme 5 s for morto no limite de 2 s).
  Desvio apontado e mantido de propósito: `Relatorio` tem o campo `direcao` a mais (o
  `ganho_percentual(r)` precisa dele). Achados falsos: nenhum.
- Correções minhas: no Windows desta máquina `NoDefaultCurrentDirectoryInExePath=1` faz o `cmd`
  não achar `medir.cmd` na pasta atual (o teste usa `.\medir.cmd`); o tsv tem cabeçalho + 8
  linhas (base + 7), o teste contava 8 no total; import sem uso.
- Testes: `cargo test -p zylos-evolucao` inteiro verde (259 unitários + integração); clippy limpo.

## T5 — propositor e revisor por bot (`experimento/bots.rs`)
- Escreveu: gpt-6-astra. Simplificador: XiaomiMiMo/MiMo-V2.6-Pro[1m] (gpt-6-astra "instável"),
  2 blocos aplicados.
- `zylos-pensar` ganhou só `pub use reqwest;` (o zylos-evolucao usa o cliente sem depender do
  reqwest direto; sem dependência nova no Cargo.toml).
- Revisou: claude-fable-5.2[1m] (claude-opus-5-5[1m] "instável"). Achados reais (corrigidos
  pelo gpt-6-astra numa conversa nova, mais ajustes meus): motivo de recusa com quebra de linha
  bagunçava a tabela na pergunta; a pergunta podia passar do teto em silêncio. Achado meu na
  conferência: o teto é em bytes e o código contava chars (texto acentuado passaria do limite);
  o corte jogava fora o arquivo inteiro (agora guarda o começo). Meio-real: JSON quebrado numa
  linha `{` aborta a proposta — agora só aborta se a linha tiver `"arquivo"` (senão é prosa).
  Achado falso: "`Config::de` não existe" (existe no zylos-pensar).
- Correções minhas: as respostas trouxeram linhas grudadas com `¦` no meio e `fn` perdido no
  começo de testes; o teste de modelos gravava `a.toml`/`b.toml` soltos (o zylos-pensar lê
  `<bot>/bot.toml` + `ALMA.md`) e comparava bots com modelos diferentes esperando erro; `Alvo` de
  teste com campos que não existem; a marca de corte perdeu um espaço.
- Testes: 37 unitários do módulo verdes; clippy limpo.

## T6 — CLI, PR, exemplo e docs
- Escreveu: z-ai/glm-5.3[1m] (gpt-6-astra "instável"). Lógica em `apps/zylos-cli/src/experimento.rs`
  (`zylos evolucao experimento`, roda local, sem gateway); exemplo `docs/experimentos/exemplo-rag-e5.toml`
  (alvo 22.9); o exemplo `perfil_modelo` passou a imprimir `nota: <ms>`; seção em `docs/agente.md`;
  `docs/trackrecord.d/claude-project-thread-ph90rn.md` com 43.14/43.15 em 🟡 (o README do
  trackrecord.d proíbe editar `docs/TRACKRECORD.md` direto no PR, então a linha ficou só ali).
- Simplificador: gpt-6-astra (2 blocos). Revisou: claude-opus-5-5[1m] — SEM PROBLEMAS.
- Correções minhas (compilação): `Alvo::do_arquivo` → `Alvo::ler`; `casa_zylos` não devolve
  Option; `GitLocal::novo` não existe (struct literal); conversão do revisor para `&dyn Revisor`.
- Testes: `cargo test -p zylos-cli --bin zylos-cli experimento` verde (`dono_repo`); clippy de
  zylos-cli e zylos-rag limpo.

## Estouro de pilha do CLI (achado no teste real)
- O `zylos-cli` de depuração passou a estourar a pilha do `main` até no `--version` depois do T6
  (conferido: a base do ramo e o commit do T5 compilados à parte respondem `--version`; o do T6
  não). Tirar a chamada do experimento do `match` não resolveu, então não é o futuro do laço:
  o `main` já estava perto do 1 MiB padrão do Windows e o subcomando novo passou do limite.
  Release não estoura.
- Conserto: `apps/zylos-cli/build.rs` pede pilha de 8 MiB para o binário no Windows/MSVC (a
  mesma do Linux). As opções do comando viraram uma struct `clap::Args` (`Opcoes`) e a chamada
  ficou em `Box::pin` (menos código no `evolucao.rs`). Testes do zylos-cli (80) verdes; clippy
  limpo; `--version` e `evolucao experimento --help` respondem no build de depuração.

## Resumo
Feito: T1–T6 (alvo e selo, medição com tempo fixo, blocos e git, laço com revisor e selo,
propositor/revisor por bot GhostCLI, comando `zylos evolucao experimento` com `--pr`, exemplo do
alvo 22.9, docs e trackrecord.d) e o teste com modelo real (1403 → 176 ms, 87,5%).
Modelos: escrita gpt-6-astra (glm-5.3 quando o astra estava instável), simplificador gpt-6-astra
ou MiMo-V2.6-Pro, revisão claude-opus-5-5 ou claude-fable-5.2 — sempre conversa nova.
Falta / próximos passos:
- 43.14/43.15 seguem 🟡 no trackrecord.d até o Victor rodar um alvo de verdade (ex.: o
  exemplo do 22.9) e decidir; `--pr` não foi exercitado com GitHub de verdade (só a função que
  lê dono/repo tem teste).
- `zylos_pensar::perguntar` sem stream perde respostas longas (HTTP 502 aos ~110 s da GhostCLI):
  3 de 5 tentativas do teste real. Sugestão: stream, ou repetir no 502 sem gastar a tentativa.
- Procurar o `antes` tolerando espaços no fim de linha (1 tentativa recusada por isso).
- O arquivo `.laco-noturno/` sai antes do PR (é a lista de tarefas e este registro).
