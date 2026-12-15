Você vai escrever UM arquivo Rust novo, completo, para o repositório zylos-next (Rust, edição 2021, `#![forbid(unsafe_code)]` no crate). Responda só com o arquivo, num único bloco ```rust, e cada linha de código começando com "¦ " (barra quebrada + espaço) — inclusive linhas vazias ("¦ ") e linhas só com "}" ou "});". Nada fora do bloco além de uma linha final "FIM".

Escreva o código já simples: prefira o explícito e legível ao compacto e esperto; pouco aninhamento (retorno cedo, `?`); sem código, abstração ou comentário que não faz falta; nomes claros em português (como o resto do projeto); não junte responsabilidades numa função. Teste novo guarda comportamento: valor esperado escrito à mão, sem repetir outro teste.

## Arquivo: crates/zylos-agente/src/contrato.rs

Item F45.1 + base da F45.2 e F45.8 do plano (método ICM: a estrutura de pastas orquestra o agente; cada etapa tem um contrato curto `CONTEXT.md`).

Dependências disponíveis no crate: `serde` (derive), `serde_json`, `thiserror`, `glob = "0.3"`. Dev: `tempfile = "3"`. Nada mais.

### Formato do CONTEXT.md

```
---
teto_tokens: 8000
ao_estourar: bloquear
---
# Etapa 02 — rascunho

## Entradas
- ../01-pesquisa/output/notas.md
- referencias/estilo.md

## Não carregue
- ../01-pesquisa/rascunhos/**
- segredos.md

## Processo
Texto livre (várias linhas) dizendo o que fazer.

## Saídas
- output/rascunho.md

## Checagem
Texto livre: como a etapa é conferida. A etapa grava check.md com `pass` ou `fail: motivo` na primeira linha.
```

Regras do parser:
- Frontmatter opcional entre a primeira linha `---` e a próxima `---`; chaves `teto_tokens` (u32) e `ao_estourar` (`bloquear` ou `avisar`; padrão `avisar`). Chave desconhecida é ignorada; valor inválido é erro.
- Títulos de seção `## ` comparados sem maiúsculas/minúsculas e sem acento nas formas: "entradas"; "não carregue" ou "nao carregue"; "processo"; "saídas" ou "saidas"; "checagem". Outras seções `##` são ignoradas. O `# título` vira `titulo` (sem o `# `), opcional.
- Em Entradas, Não carregue e Saídas, cada item é uma linha `- caminho` (ou `* caminho`); tire crases em volta (`` `a.md` `` → `a.md`). Linhas que não são item são ignoradas nessas seções.
- Processo e Checagem: texto da seção sem as linhas vazias do começo e do fim.
- Obrigatórios: pelo menos 1 entrada? NÃO (etapa inicial pode não ter). Obrigatórios: seção Processo não vazia e seção Checagem não vazia; faltando, erro `ErroContrato::FaltaSecao("processo")` / `("checagem")`.
- Caminho de entrada/saída absoluto (começa com `/`, `\`, ou letra+`:`) é erro `ErroContrato::CaminhoAbsoluto(String)`.

### API pública (exatamente estes nomes)

```rust
pub const NOME_ARQUIVO: &str = "CONTEXT.md";
pub const TETO_PADRAO: u32 = 8_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AoEstourar { #[default] Avisar, Bloquear }

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Contrato {
    pub titulo: String,
    pub entradas: Vec<String>,
    pub nao_carregar: Vec<String>,
    pub processo: String,
    pub saidas: Vec<String>,
    pub checagem: String,
    pub teto_tokens: u32,          // TETO_PADRAO se não vier no frontmatter
    pub ao_estourar: AoEstourar,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroContrato {
    #[error("o contrato não tem a seção {0}")] FaltaSecao(&'static str),
    #[error("caminho absoluto no contrato: {0}")] CaminhoAbsoluto(String),
    #[error("valor inválido no cabeçalho: {0}")] Cabecalho(String),
    #[error("a entrada {0} sai da pasta do projeto")] ForaDaRaiz(String),
    #[error("a entrada {0} está na lista do que não carregar")] EntradaExcluida(String),
    #[error("não consegui ler a entrada {0}: {1}")] Leitura(String, String),
    #[error("a etapa passa do teto: {usados} tokens de {teto}")] Teto { usados: u32, teto: u32 },
}

pub fn ler(texto: &str) -> Result<Contrato, ErroContrato>;

/// Uma entrada lida do disco.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EntradaLida { pub caminho: String, pub texto: String }

/// O que a etapa recebe: o contrato e só as entradas declaradas.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ContextoEtapa {
    pub texto: String,              // bloco pronto para a tarefa do agente
    pub entradas: Vec<EntradaLida>,
    pub tokens_estimados: u32,      // (texto.chars().count() + 3) / 4
    pub estourou: bool,             // tokens_estimados > teto_tokens
}

impl Contrato {
    /// O padrão de "não carregue" casa com `caminho` (relativo à pasta da etapa, com `/`).
    pub fn excluido(&self, caminho: &str) -> bool;
    /// Lê as entradas (relativas a `pasta_etapa`) e monta o bloco. `raiz` é a pasta do projeto:
    /// nenhuma entrada pode sair dela (canonicalize + starts_with; link simbólico para fora conta como fora).
    pub fn montar(&self, raiz: &std::path::Path, pasta_etapa: &std::path::Path) -> Result<ContextoEtapa, ErroContrato>;
}

/// Normaliza um caminho relativo: troca `\` por `/`, resolve `.` e `..` só no texto (sem tocar o disco),
/// tira `./` do começo. `..` além do começo fica como `..` no começo.
pub fn normalizar(caminho: &str) -> String;
```

Detalhes de `excluido`: normalize os dois lados com `normalizar`; casa se o padrão for igual ao caminho, se o caminho estiver dentro do padrão tomado como pasta (`padrao` + "/" é prefixo do caminho), ou se `glob::Pattern::new(padrao)` casar com `MatchOptions { case_sensitive: !cfg!(any(windows, target_os = "macos")), require_literal_separator: true, require_literal_leading_dot: false }`. Padrão de glob inválido não casa (sem pânico).

Detalhes de `montar`, nesta ordem:
1. Para cada entrada: se `excluido(entrada)` → `EntradaExcluida`. Junte `pasta_etapa.join(entrada)`, `canonicalize` (erro → `Leitura(entrada, erro.to_string())`), e se não `starts_with(raiz.canonicalize())` → `ForaDaRaiz`. Leia com `std::fs::read_to_string` (erro → `Leitura`).
2. `texto` = 
```
<contrato-da-etapa titulo="{titulo}">
## Processo
{processo}

## Saídas esperadas
- {saida1}
- ...

## Checagem
{checagem}
</contrato-da-etapa>
<entrada caminho="{caminho}">
{texto do arquivo}
</entrada>
...
```
   (a lista de saídas some se vazia; uma `<entrada>` por entrada, na ordem do contrato).
3. `tokens_estimados` = `(texto.chars().count() as u32 + 3) / 4`; `estourou` = `> teto_tokens`. Se estourou e `ao_estourar == Bloquear` → `Err(Teto { usados, teto })`. Se `Avisar`, devolve Ok com `estourou = true`.

### Testes (`#[cfg(test)] mod testes`), use `tempfile::tempdir()`:
1. `le_o_exemplo_completo`: o exemplo acima vira o Contrato esperado (escreva o esperado à mão, incluindo teto 8000 e Bloquear).
2. `sem_frontmatter_usa_padroes`: teto 8000, Avisar.
3. `falta_checagem_da_erro`.
4. `entrada_absoluta_da_erro` (use "/etc/passwd").
5. `monta_so_as_entradas_declaradas`: pasta com `etapa/CONTEXT.md`-equivalente (o contrato em memória), `etapa/a.md` declarado e `etapa/b.md` não declarado; o texto contém o conteúdo de a.md e NÃO contém o de b.md.
6. `entrada_excluida_nunca_e_lida`: entrada `../01/rascunhos/x.md` com exclusão `../01/rascunhos/**` → `EntradaExcluida`.
7. `entrada_que_sai_da_raiz_da_erro`: raiz = tempdir/proj, entrada `../../fora.md` existente fora da raiz → `ForaDaRaiz`.
8. `edicao_da_saida_anterior_chega_na_etapa_seguinte`: etapa 01 grava `01/output/r.md` = "v1"; a pessoa reescreve para "v2 corrigida"; `montar` da etapa 02 (entrada `../01/output/r.md`) contém "v2 corrigida" e não "v1".
9. `teto_bloquear_e_avisar`: teto 10 com Bloquear → `Err(Teto{..})`; com Avisar → Ok e `estourou == true`.
10. `excluido_casa_pasta_glob_e_igual`: casos `"segredos.md"` vs `"segredos.md"` (sim), `"a/b"` vs `"a/b/c.md"` (sim), `"a/*.md"` vs `"a/x.md"` (sim), `"a/*.md"` vs `"a/b/x.md"` (não), `"./a/../s.md"` vs `"s.md"` (sim).

Comece o arquivo com um `//!` curto explicando o que é o contrato de etapa (F45.1/F45.2/F45.8, método ICM do RinDig/icm-architect, MIT — só a ideia, nenhum código copiado).
