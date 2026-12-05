Você é um engenheiro Rust sênior escrevendo código para o zylos-next (workspace Rust, edição 2021, rust-version 1.82). Regras obrigatórias:
- Só Rust. Identificadores, comentários e mensagens em português do Brasil (sem acento em identificadores). Comentários curtos, só onde o porquê não é óbvio.
- Sem `unsafe`, sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` ou `Result<_, String>` simples.
- Só estas dependências externas (já no workspace): serde, serde_json, thiserror, chrono, sha2, hex, rusqlite 0.32 (bundled), tempfile e proptest (só dev), tokio. Nada de crate nova.
- Determinístico e sem rede: testes não podem depender de internet, relógio real (injete o tempo) nem de chave de API.
- Nada de dados pessoais, nomes de pessoas reais, caminhos de máquina, e-mails ou chaves no código ou nos testes (o repositório é público).
- O código tem de compilar sem avisos do clippy (`clippy::all`).
- Responda SÓ com os arquivos completos, cada um assim:
### ARQUIVO: caminho/relativo/ao/repo.rs
```rust
...conteúdo completo...
```
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~450 linhas no total.

TAREFA:
Item F39.16 (inspirado no memobase): perfil do usuário com fatos estáveis ("prefere Python", "fuso de Brasília"), sem depender de a busca achar a frase exata, e cada fato aponta para a execução e o passo que o geraram.

A crate `crates/zylos-fatos` já existe (rusqlite, serde, serde_json, chrono, thiserror; dev: tempfile) e o `lib.rs` declara `pub mod perfil;`. Escreva `crates/zylos-fatos/src/perfil.rs`:
- Tabela `perfil_fato(id INTEGER PK, tenant TEXT, topico TEXT, subtopico TEXT, valor TEXT, origem_execucao TEXT NOT NULL, origem_passo INTEGER NOT NULL, criado_em TEXT, atualizado_em TEXT, ativo INTEGER)` com UNIQUE parcial (tenant, topico, subtopico) WHERE ativo=1. Tópicos são livres mas normalizados (minúsculas, sem acento, espaços viram _), ex.: `preferencias/linguagem`, `local/fuso`.
- `pub struct Perfil { conn }` com `abrir(&Path)`, `em_memoria()`.
- `pub struct Origem { pub execucao: String, pub passo: u32 }`; a origem é obrigatória e validada: `execucao` não vazia, só [A-Za-z0-9_-], até 64 chars. Para validar contra o rastro real, receba `&dyn Fn(&Origem) -> bool` (o chamador liga no rastro das chamadas 14.5/14.6); origem que o rastro não conhece é recusada.
- Operações do curador, exatamente três, num JSON verificado: `{"operacoes":[{"op":"adicionar","topico":"..","subtopico":"..","valor":".."},{"op":"atualizar","topico":"..","subtopico":"..","valor":".."},{"op":"descartar","topico":"..","subtopico":".."}]}` com `#[serde(deny_unknown_fields, tag="op", rename_all="lowercase")]`. `pub fn aplicar(&mut self, tenant, json: &str, origem: &Origem, rastro_conhece: &dyn Fn(&Origem)->bool, agora: DateTime<Utc>) -> Result<Relatorio>`: tudo numa transação; JSON inválido, op desconhecida, valor vazio ou com mais de 200 chars, ou que pareça segredo (contém "senha", "password", "token", "api key", "secret", ou palavra ≥24 chars com letras e dígitos) => recusa a operação (conta em `Relatorio.recusadas` com motivo) sem abortar as outras. `adicionar` em tópico já ativo com mesmo valor é no-op; com valor diferente vira atualizar. `atualizar` desativa a linha antiga (histórico fica) e cria a nova com a nova origem. `descartar` desativa.
- `fatos(&self, tenant) -> Result<Vec<FatoPerfil>>` (ativos, com origem) e `historico(&self, tenant, topico, subtopico)`.
- `pub fn para_prompt(fatos: &[FatoPerfil], limite_chars: usize) -> String`: bloco markdown "## Perfil" com linhas `- topico/subtopico: valor`, cortado no limite.
- `pub fn responder(fatos: &[FatoPerfil], pergunta: &str) -> Option<&FatoPerfil>`: casa por tópico/subtópico e sinônimos simples (linguagem/language, fuso/timezone, idioma/lingua, editor) — base da avaliação abaixo.
- Testes: as três operações; origem inválida ou desconhecida do rastro é recusada; segredo recusado; tenants isolados; histórico guarda o valor antigo. Teste de avaliação `perfil_supera_busca_crua`: 20 conversas sintéticas fixas (cada uma: 4-6 falas do usuário, um fato estável dito de forma indireta numa fala e mudado em outra, e uma pergunta posterior que NÃO repete as palavras da fala original). Compare (a) perfil preenchido por operações do curador escritas à mão no teste com (b) busca crua por palavras em comum entre a pergunta e as falas (pega a fala com mais palavras em comum). Exija acerto do perfil >= 18/20 e estritamente maior que o da busca crua; imprima os dois números.
