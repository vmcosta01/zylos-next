# F43.14 + F43.15 — laço noturno de experimentos (lista de tarefas)

Regras: Rust apenas; uma conversa GhostCLI NOVA por tarefa (escritor gpt-6-astra, pedir só
blocos BUSCAR/TROCAR ou JSONL {"arquivo","antes","depois"}); `cargo test -p zylos-evolucao`
verde; passe do simplificador (/mnt prompt-ghostcli.md equivalente, gpt-6-astra, conversa nova);
revisão por OUTRO modelo (claude-opus-5-5) de especificação + qualidade; só então a próxima.
Repo público: nada de caminhos do PC, nomes, chaves. Nada de `unsafe`. Comentários em português.

Tudo novo mora em `crates/zylos-evolucao/src/experimento/` (módulo `pub mod experimento;` em
lib.rs, com linha no `//!` do lib.rs). Sem dependências novas no Cargo.toml (já há serde,
serde_json, toml, sha2, hex, chrono, async-trait, zylos-pensar, thiserror).

## T1 — `experimento/alvo.rs`: o alvo e o selo (43.15)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direcao { Menor, Maior }          // menor é melhor (tempo, bytes) ou maior é melhor

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Alvo {
    pub nome: String,                       // [a-z0-9-], 1..=40 chars (vira nome de ramo)
    pub objetivo: String,                   // frase para o propositor ("deixe X mais rápido")
    pub comando: Vec<String>,               // argv, SEM shell; [0] = programa
    pub prefixo_nota: String,               // ex. "nota:"; a nota é a ÚLTIMA linha da saída
                                            // (stdout) que começa com o prefixo; f64 depois dele
    pub direcao: Direcao,
    #[serde(default = "padrao_tempo")] pub tempo_limite_s: u64,   // padrão 300, 1..=3600
    #[serde(default = "padrao_tentativas")] pub max_tentativas: u32, // padrão 20, 1..=200
    pub editaveis: Vec<String>,             // caminhos relativos à raiz, com `/`; item que
                                            // termina em `/` = pasta inteira; senão arquivo exato
    #[serde(default)] pub selados: Vec<String>, // arquivos que a medição lê (script, dados)
}
```
- `Alvo::ler(caminho: &Path) -> Result<Alvo, String>` lê TOML e chama `validar()`.
- `validar()`: nome válido; comando não vazio; prefixo não vazio; limites acima; `editaveis`
  não vazio; nenhum caminho absoluto, com `..`, ou com `\`; nenhum editável igual a/dentro de um
  selado nem selado dentro de pasta editável; nenhum editável em
  `crate::melhorias::caminho_proibido`. Erros em português simples.
- `pub fn conferir_toque(&self, tocados: &[String]) -> Result<(), String>`: cada caminho tocado
  (normalizar `\`→`/`, recusar `..`/absoluto) tem de estar em `editaveis` e não em `selados`,
  nem em `caminho_proibido`. Mensagem: "mexe em X, que não está na lista do que pode mudar" /
  "mexe em X, que é da medição (selado)".
- `pub fn selo(&self, raiz: &Path, arquivo_do_alvo: &Path) -> Result<String, String>`: sha256
  hex de: cada item do `comando` (com separador 0), depois para cada selado em ordem de nome
  (e o próprio arquivo do alvo, sempre) nome + 0 + tamanho u64 LE + bytes. Arquivo selado que não
  existe entra como nome + marca "ausente" (não é erro).
- Testes unitários: TOML válido; cada recusa do validar; conferir_toque aceita pasta/arquivo
  exato e recusa selado, fora da lista, `..`, proibido; selo muda quando muda o script selado,
  quando muda o comando, e NÃO muda quando muda um editável.

## T2 — `experimento/medir.rs`: rodar com tempo fixo e ler o número
```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Medida {
    Nota { valor: f64, duracao_ms: u64 },
    Quebrou { codigo: Option<i32>, cauda: String, duracao_ms: u64 }, // saída != 0 ou sem nota
    Estourou { limite_s: u64 },
}
pub fn medir(alvo: &Alvo, raiz: &Path) -> Medida
```
- `std::process::Command` com cwd = raiz, stdin nulo, stdout/stderr em pipe lidos por duas
  threads (evita travar o pipe); espera com `try_wait` em laço (passo 50 ms) até o limite; ao
  estourar `kill()` + `wait()` e devolve `Estourou`. Saída guardada com teto de 1 MiB por fluxo.
- Nota = última linha do stdout (trim) que começa com `prefixo_nota`; parse f64 do resto (trim);
  NaN/inf = sem nota. Código != 0 → Quebrou mesmo com nota. `cauda` = últimas 20 linhas de
  stdout+stderr, máximo 2000 chars, sem caminho absoluto da raiz (troque a raiz por `<raiz>`).
- Programa que não existe → Quebrou { codigo: None, cauda: "não consegui rodar: ..." }.
- Testes com `#[cfg(unix)]` (`sh -c ...`) e `#[cfg(windows)]` (`cmd /C ...`): lê nota; usa a
  última linha; código 3 → Quebrou; sem nota → Quebrou; dorme 5 s com limite 1 s → Estourou em
  menos de 3 s.

## T3 — `experimento/git.rs` + `experimento/blocos.rs`: aplicar tentativa e desfazer
blocos.rs:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bloco { pub arquivo: String, pub antes: String, pub depois: String }
pub fn ler_jsonl(texto: &str) -> Result<Vec<Bloco>, String>   // ignora linhas vazias e cercas ```
pub fn tocados(blocos: &[Bloco]) -> Vec<String>               // únicos, ordenados
pub fn aplicar(raiz: &Path, blocos: &[Bloco]) -> Result<(), String>
```
- `antes` vazio = arquivo novo (recusa se já existe). Senão `antes` tem de aparecer EXATAMENTE
  uma vez no arquivo (0 ou 2+ = erro dizendo qual). Aplica todos em memória primeiro e só grava
  se todos deram certo (nada pela metade). Preserva `\r\n` se o arquivo usa `\r\n` (converta
  antes/depois).
git.rs (sync, `git -C raiz`, sem shell; padrão do `conhecimento.rs`):
```rust
pub trait Repositorio {
    fn limpo(&self) -> Result<bool, String>;                 // status --porcelain vazio
    fn ramo_atual(&self) -> Result<String, String>;
    fn criar_ramo(&self, nome: &str) -> Result<(), String>;  // checkout -b
    fn commitar(&self, mensagem: &str) -> Result<String, String>; // add -A; commit; devolve sha curto
    fn desfazer_ultimo(&self) -> Result<(), String>;          // reset --hard HEAD~1
    fn descartar(&self) -> Result<(), String>;                // reset --hard HEAD + clean -fd
}
pub struct GitLocal { pub raiz: PathBuf }
```
- Commit com `-c user.name=zylos-experimento -c user.email=experimento@zylos.invalid` e
  `--no-verify`; nunca usa credencial nem rede.
- Testes: aplicar (novo, troca, 0 ocorrências, 2 ocorrências, tudo-ou-nada, \r\n); GitLocal em
  repo temporário (git init): commitar/desfazer_ultimo/descartar/limpo.

## T4 — `experimento/laco.rs`: o laço (43.14 + 43.15 juntos)
```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Desfecho { Base, Mantida, Desfeita, Quebrou, Estourou, Recusada { motivo: String } }
pub struct Linha { pub n: u32, pub commit: Option<String>, pub nota: Option<f64>,
                   pub melhor_ate_aqui: f64, pub desfecho: Desfecho, pub descricao: String }
pub struct Proposta { pub descricao: String, pub blocos: Vec<Bloco> }
pub struct Contexto<'a> { pub alvo: &'a Alvo, pub tentativa: u32, pub melhor: f64,
                          pub linhas: &'a [Linha], pub arquivos: Vec<(String, String)> } // editáveis atuais (teto 60 KB somados)
#[async_trait] pub trait Propositor: Send + Sync {
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String>; }
#[async_trait] pub trait Revisor: Send + Sync {          // outro modelo; pega trapaça
    async fn revisar(&self, c: &Contexto<'_>, p: &Proposta) -> Result<(), String>; } // Err = recusa
pub struct Relatorio { pub ramo: String, pub base: f64, pub melhor: f64, pub linhas: Vec<Linha> }
pub async fn rodar(alvo: &Alvo, arquivo_do_alvo: &Path, repo: &dyn Repositorio, raiz: &Path,
                   propositor: &dyn Propositor, revisor: Option<&dyn Revisor>,
                   pasta_saida: &Path) -> Result<Relatorio, String>
```
Ordem:
1. Repo tem de estar limpo; arquivo do alvo tem de estar DENTRO da raiz? Não exigir; se estiver,
   ele conta como selado. Calcula o selo (T1) uma vez.
2. Cria ramo `experimento/<nome>-<AAAAMMDD-HHMM>` (UTC).
3. Base: `medir`. Se não for Nota → Err("a medição já falha antes de mudar qualquer coisa: ...").
   Linha n=0 Base.
4. Para n em 1..=max_tentativas: propõe (Err do propositor = linha Recusada e segue; 3 erros
   seguidos do propositor = para); `conferir_toque(tocados)` → se Err, linha Recusada SEM rodar
   nada e sem aplicar; revisor (se houver) Err → Recusada sem aplicar; aplica (Err → Recusada,
   `descartar`); commit "experimento <nome> #n: <descricao 72 chars>"; confere o selo de novo
   (mudou → Recusada, desfazer_ultimo); `medir`; Nota estritamente melhor que o melhor (pela
   direção) → Mantida e vira o novo melhor; Nota igual ou pior → Desfeita + desfazer_ultimo;
   Quebrou → Quebrou + desfazer_ultimo; Estourou → Estourou + desfazer_ultimo.
5. Depois de CADA linha grava `pasta_saida/resultados.tsv` (cabeçalho
   `n\tcommit\tnota\tmelhor\tdesfecho\tdescricao`, tabs/quebras na descrição viram espaço) e
   `pasta_saida/relatorio.json` (Relatorio serializado). pasta_saida fica FORA da raiz (recusa se
   estiver dentro).
6. `pub fn tabela_markdown(r: &Relatorio) -> String` (uma linha por tentativa, desfecho em
   português: base, mantida, desfeita, quebrou, passou do tempo, recusada: motivo) e
   `pub fn ganho_percentual(r) -> f64`.
- Testes de aceitação (tests/experimento.rs, repo git temporário; script de medição selado
  `medir.sh`/`medir.cmd` que imprime `nota: <conteúdo de valor.txt>` e dorme 5 s se o conteúdo
  for `dormir`; tempo_limite_s = 2; propositor roteirizado): t1 10→8 Mantida; t2 8→9 Desfeita;
  t3 "x" → Quebrou; t4 mexe em medir.sh → Recusada sem rodar (o arquivo segue igual); t5 mexe
  em arquivo fora da lista → Recusada; t6 "dormir" → Estourou em < 4 s; t7 revisor recusa →
  Recusada; ao fim valor.txt = 8, `git log` do ramo tem exatamente 1 commit de experimento, o
  tsv tem 8 linhas (base + 7) e a tabela markdown tem uma linha por tentativa.

## T5 — `experimento/bots.rs`: propositor e revisor por bot (GhostCLI)
- `PropositorBot { cfg: zylos_pensar::Config, cliente: reqwest::Client (já é dep? se não,
  usar o que zylos-pensar exporta), bot: String }` usa `zylos_pensar::perguntar`. Pergunta (≤
  LIMITE_PERGUNTA, corta arquivos grandes primeiro): objetivo, direção, melhor nota, últimas 15
  linhas da tabela, lista do que pode e NÃO pode mudar, conteúdo atual dos editáveis, regra
  "Simplicidade desde o início" (mesma nota com menos código é vitória), e o formato: primeira
  linha `DESCRICAO: ...`, depois só linhas JSONL de Bloco. Cada linha de código dentro de
  antes/depois prefixada com "¦ " — o parser tira o prefixo (respostas do GhostCLI perdem linhas
  que só têm `});`).
- `RevisorBot` igual, outro bot: recebe objetivo, lista do selado e os blocos; responde
  `APROVADO` ou `RECUSADO: motivo`. Qualquer outra coisa = recusa ("resposta do revisor não
  entendida").
- Recusa se o bot do revisor tiver o MESMO modelo do propositor (lê `bot.toml` dos dois via
  zylos-pensar; regra do projeto: quem escreve e quem revisa são modelos diferentes).
- Testes só do parser e da montagem da pergunta (sem rede).

## T6 — CLI + PR + docs
- `zylos evolucao experimento --alvo <toml> [--raiz .] [--saida <pasta>] --propositor <bot>
  [--revisor <bot>] [--pr]` roda LOCAL (não passa pelo gateway): monta GitLocal, bots, chama
  `rodar`, imprime a tabela. Saída padrão: `<casa zylos>/evolucao/experimentos/<nome>/`.
- `--pr`: se houve ao menos uma Mantida, `git push -u origin <ramo>` e abre PR RASCUNHO pelo
  `zylos_prs::forja::Github` (token ZYLOS_GITHUB_TOKEN/GITHUB_TOKEN, dono/repo de `git remote
  get-url origin`), título "experimento <nome>: <ganho>%", corpo = objetivo + tabela markdown +
  "Medido por: <comando>; selo <8 primeiros do sha>". Sem Mantida: não faz push, só imprime.
- Exemplo de alvo em `docs/experimentos/exemplo-rag-e5.toml` (alvo 22.9) e seção curta em
  `docs/agente.md` (ou doc de evolução existente) em linguagem simples.
- `docs/trackrecord.d/<PR>.md` + linhas 43.14/43.15 no TRACKRECORD como 🟡 até rodar com
  modelo real no PC.
