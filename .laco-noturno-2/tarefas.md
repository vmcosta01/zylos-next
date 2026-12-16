# Laço noturno, parte 2: 43.16, 43.17 e pendências do #302 (lista de tarefas)

Ramo `claude/laco-noturno-2`, empilhado no `claude/project-thread-ph90rn` (PR #302). PR novo
com base no ramo do #302. Mesmas regras da parte 1: uma conversa GhostCLI NOVA por tarefa
(gpt-6-astra escreve, só blocos BUSCAR/TROCAR ou JSONL, linhas de código com prefixo "¦ "),
`cargo test -p zylos-evolucao` + clippy + fmt verdes, passe do simplificador (conversa nova),
revisão por OUTRO modelo (claude-opus-5-5[1m]; 502 → claude-fable-5.2[1m]), conferir cada achado
no código, commit por tarefa, registro em `.laco-noturno-2/registro.md`. No PC: nada na placa de
vídeo, no máximo 2 compilações ao mesmo tempo (`-j` padrão, mas uma `cargo` por vez + no máximo
uma outra). Repo público: sem caminhos do PC, nomes, IP, chaves. Sem `unsafe`. Só Rust.
Campos novos de struct serializada levam `#[serde(default)]` (relatório antigo continua lendo).

## T7 — mediana de N medições (`alvo.rs`, `medir.rs`, `laco.rs`)
- `Alvo.repeticoes: u32` (`#[serde(default = "um")]`, 1..=9, validar). 
- `pub fn medir_varias(alvo, raiz) -> (Medida, Vec<f64>)`: roda `medir` até `repeticoes` vezes;
  a primeira medição que não for `Nota` encerra e é devolvida (quebrou/estourou vale para a
  tentativa inteira). Todas `Nota` → `Medida::Nota { valor: mediana, duracao_ms: soma }` (com
  número par: média dos dois do meio) e o vetor das notas na ordem em que saíram.
- `Linha.notas: Vec<f64>` (serde default) recebe o vetor; base também mede `repeticoes` vezes.
- tsv ganha coluna `notas` (valores separados por `;`), no fim, depois das atuais.
- Testes: mediana ímpar/par; uma quebra no meio encerra; repeticoes 0 ou 10 recusado no validar.

## T8 — cauda do erro na tabela (`laco.rs`)
- `Linha.erro: Option<String>` (serde default): para `Quebrou`, a `cauda` da medida reduzida a
  uma linha (quebras → " ⏎ ", tabs → espaço), no máximo 300 chars (corta no começo, mantendo o
  FIM, que é onde está o erro, com "…" na frente). Para `Recusada` por falha de aplicar blocos,
  o motivo já está no desfecho; `erro` fica `None`.
- tsv ganha coluna `erro` (depois de `notas`); `tabela_markdown` mostra o erro entre parênteses
  depois de "quebrou". Escapar `|` na tabela markdown.
- Teste: no teste de aceitação, a linha "quebrou" traz o erro do script de medição (faça o
  script escrever uma mensagem conhecida em stderr quando o conteúdo não for número).

## T9 — 43.16 regra de simplicidade no portão (`alvo.rs`, `laco.rs`, `blocos.rs`)
- `pub fn saldo_de_linhas(blocos: &[Bloco]) -> i64` em blocos.rs: soma de
  `linhas(depois) - linhas(antes)` (linhas = `lines().count()`).
- Alvo: `ganho_por_linha_pct: f64` (default 0.1; ≥ 0) e `empate_pct: f64` (default 0.5; 0..=10).
- Decisão nova (função pura `pub fn decidir(direcao, melhor, nova, saldo, alvo) -> Decisao` com
  `enum Decisao { Mantem { por_simplicidade: bool }, Desfaz }`, testada à parte):
  - ganho_pct = melhora relativa (positivo = melhor, pela direção).
  - saldo > 0: mantém só se ganho_pct > saldo × ganho_por_linha_pct (ex.: +20 linhas pede > 2%).
  - saldo ≤ 0: mantém se ganho_pct > 0, OU se saldo < 0 e ganho_pct ≥ −empate_pct (apagou código e
    a nota ficou igual dentro do empate) → `por_simplicidade: true`.
  - senão desfaz.
- O "melhor" só passa a ser a nota nova quando ela é de fato melhor; uma mantida por
  simplicidade com nota um pouco pior NÃO piora o `melhor` (guarda o melhor de verdade), mas o
  código fica. Documente isso no `//!`.
- `Desfecho::Mantida` ganha campo `#[serde(default)] simplificou: bool` (variante struct
  `Mantida { simplificou: bool }`; ajuste todos os usos) e a tabela mostra "mantida (menos código)".
- A pergunta do propositor (bots.rs) passa a citar a regra com os números do alvo.
- Testes (critério do plano): mudança que apaga código e mantém a nota é mantida; ganho mínimo
  (ex. 0,5%) com +20 linhas é recusado (Desfeita); ganho grande com +20 linhas é mantido.

## T10 — 43.17 laço de fora que percebe quando o de dentro empacou (`laco.rs`, `bots.rs`)
- Alvo: `paciencia: u32` (default 5, 1..=50) e `max_trocas: u32` (default 2, 0..=5).
- `pub fn chave_da_proposta(p: &Proposta) -> String`: sha256 hex dos blocos normalizados (arquivo,
  antes e depois com espaços de fim de linha e `\r` tirados).
- Proposta com chave já vista neste experimento → `Recusada { motivo: "ideia repetida (igual à
  tentativa N)" }` SEM aplicar nem medir.
- Contador `sem_ganho`: soma 1 a cada tentativa que não melhorou o `melhor` de verdade (desfeita,
  quebrou, estourou, recusada, ou mantida por simplicidade); zera quando melhora. Ideia repetida
  conta 2 (sinal mais forte de empaque).
- Empacou = `sem_ganho >= paciencia`. Aí, se `trocas < max_trocas`: troca de estratégia —
  `Contexto.estrategia: Estrategia` (novo campo; `enum Estrategia { Normal, NovaDirecao { vez:
  u32, ja_tentado: Vec<String> } }`, `ja_tentado` = descrições únicas das tentativas até aqui,
  no máximo 30), zera `sem_ganho`, `trocas += 1`, e grava uma linha de nota no relatório
  (`Relatorio.trocas: Vec<u32>` com o número da tentativa em que trocou; serde default). Se
  `trocas == max_trocas` e empacou de novo: para e `Relatorio.fim = Some("empacou: ...")`
  (`fim: Option<String>`, serde default; também preencha nos outros finais: "tentativas
  esgotadas", "3 erros seguidos do propositor").
- Fonte de ideias externa opcional (33.6): trait `FonteIdeias { fn ideias(&self, alvo: &Alvo) ->
  Vec<String> }` (sync), parâmetro `Option<&dyn FonteIdeias>` em `rodar`; quando troca de
  estratégia, as ideias entram em `NovaDirecao.sugestoes: Vec<String>`. No CLI passe `None` por
  ora (anote que ligar ao pesquisador 33.6 fica para depois).
- bots.rs: com `NovaDirecao`, a pergunta diz claramente: "as ideias abaixo já foram tentadas e
  não deram ganho; proponha uma direção BEM diferente (outro algoritmo, outra estrutura, apagar
  código)" + lista + sugestões.
- Teste (critério do plano): propositor falso que devolve sempre a mesma proposta (que piora)
  com paciencia = 4: a 2ª proposta já é recusada como repetida, a troca de estratégia acontece
  ANTES da tentativa 4 (antes do limite de paciência contado só por rodadas), o propositor
  recebe `NovaDirecao` na tentativa seguinte, e com max_trocas = 1 o laço termina com fim
  "empacou" antes de `max_tentativas`.

## T11 — `--pr` ao vivo + docs + trackrecord
- Atualize `docs/experimentos/exemplo-rag-e5.toml` (repeticoes = 3, paciencia, ganho_por_linha_pct,
  empate_pct com comentários simples) e a seção em `docs/agente.md`.
- Teste ao vivo do `--pr`: num CLONE NOVO e descartável de vmcosta01/zylos-next (fora da cópia
  principal), crie o alvo de brinquedo `docs/experimentos/brinquedo/` (programa lento + script
  selado, como no teste da parte 1) commitado SÓ no clone, rode `zylos evolucao experimento ...
  --pr` com 3 tentativas (opus-5-5 propõe, glm-5.3 revisa). Confirme que: o ramo
  `experimento/...` foi enviado, o PR saiu em RASCUNHO, título e corpo com a tabela e o selo.
  Anote o número do PR, FECHE o PR (sem merge) e apague o ramo remoto (se a trava do PC
  pedir confirmação, deixe o ramo e anote). Não faça merge de nada.
- `docs/trackrecord.d/<PR>.md` (o número sai quando o PR for aberto; deixe como
  `laco-noturno-2.md` que eu renomeio): 43.16, 43.17 e as pendências do #302 com a evidência.
