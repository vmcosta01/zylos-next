Tarefa de código Rust no repositório zylos-next (edição 2021, `#![forbid(unsafe_code)]`). Responda com:
(a) um arquivo NOVO completo num bloco ```rust com a primeira linha `// ARQUIVO: crates/zylos-fluxos/src/portao.rs`;
(b) edições no arquivo existente `crates/zylos-fluxos/src/lib.rs`, cada uma no formato
```
BUSCAR
<trecho exato que existe hoje, copiado do texto abaixo>
TROCAR
<trecho novo>
FIM
```
Em TODO código (arquivo novo e blocos), cada linha começa com "¦ " (barra quebrada + espaço), inclusive linhas vazias e linhas só com "}" ou "});". Os marcadores BUSCAR/TROCAR/FIM ficam sem "¦ ". Termine a resposta com a linha "ACABOU".

Escreva o código já simples: explícito e legível; retorno cedo; nada de abstração ou comentário que não faz falta; nomes em português como o resto do projeto; mude só o necessário. Teste novo guarda comportamento, com valor esperado escrito à mão.

## O que fazer (item F45.3 do plano: bloco "portão")

Método ICM (só a ideia): cada etapa de um fluxo termina gravando `check.md` cuja PRIMEIRA linha é `pass` ou `fail: motivo`. Um bloco novo "portão" lê isso; `fail` para o fluxo ali e mostra o motivo.

### 1. Arquivo novo `crates/zylos-fluxos/src/portao.rs`

```rust
//! (doc curta: F45.3, bloco portão, ideia do método ICM do RinDig/icm-architect, MIT, sem código copiado)

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "veredito", content = "motivo", rename_all = "snake_case")]
pub enum Veredito { Passou, Reprovou(String) }

/// Lê a primeira linha não vazia do texto (tira espaços e um BOM `\u{feff}` do começo):
/// - `pass` (sem diferenciar maiúsculas; aceita `pass.` ou `pass:` sem nada depois) → Passou
/// - `fail` ou `fail: motivo` / `fail - motivo` / `fail motivo` (sem diferenciar maiúsculas) → Reprovou(motivo aparado);
///   motivo vazio vira "sem motivo escrito"
/// - texto vazio ou outra coisa → Err("a primeira linha da checagem precisa ser pass ou fail: motivo; veio: <linha cortada em 80 caracteres>")
/// Cuidado: `passou`, `failed`, `passageiro` NÃO são pass/fail (a palavra tem de ser exatamente pass/fail, seguida de fim, espaço, `:`, `-` ou `.`).
pub fn avaliar(texto: &str) -> Result<Veredito, String>;

/// O caminho do arquivo de checagem dentro da pasta do projeto do fluxo. Recusa (Err com motivo):
/// caminho vazio, absoluto (`/`, `\`, ou letra+`:`), com componente `..`. Aceita `\` como separador.
/// Devolve o caminho relativo normalizado com `/` (sem `./` do começo).
pub fn caminho_relativo(arquivo: &str) -> Result<String, String>;

pub const ARQUIVO_PADRAO: &str = "check.md";
```
Testes no fim do arquivo (`#[cfg(test)] mod testes`): pass simples; "PASS\n..." ; "\u{feff}  pass  "; "fail: faltou a fonte" → Reprovou("faltou a fonte"); "fail" → Reprovou("sem motivo escrito"); "passou" é Err; "failed" é Err; "" é Err; linhas vazias antes de "pass" contam como pass; caminho_relativo: "etapas/02/check.md" ok, "./a\\b.md" → "a/b.md", "../x" Err, "/etc/x" Err, "C:\\x" Err, "" Err.

### 2. Edições em `crates/zylos-fluxos/src/lib.rs`

- `pub mod portao;` junto dos outros `pub mod` (depois de `pub mod langflow;`).
- `TipoNo` ganha a variante `Portao` (doc: "Lê a checagem da etapa (`check.md`): `fail` para o fluxo ali (F45.3)."), entra em `TODOS` (que passa a ter 9) logo antes de `Saida`, e `nome()` devolve `"portao"`.
- `Fluxo` ganha o campo (depois de `gatilho_evento`):
```rust
    /// F45: pasta do projeto (método ICM) onde as etapas leem e gravam arquivos. Os blocos
    /// portão leem a checagem dentro dela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pasta: Option<String>,
```
  (Procure no arquivo outros lugares que constroem `Fluxo { ... }` com todos os campos; se houver, acrescente `pasta: None`. No trecho abaixo não há.)
- `esquemas()` ganha, antes de `"saida"`:
```rust
        "portao": {"type": "object", "properties": {
            "arquivo": texto("Checagem dentro da pasta do fluxo (padrão check.md); primeira linha pass ou fail: motivo"),
            "texto": texto("Ou o texto da checagem; ex.: {{revisor.resposta}}")
        }},
```
- `validar_config`: `TipoNo::Portao` → se tiver `texto` não vazio, ok; senão o `arquivo` (padrão `portao::ARQUIVO_PADRAO`) passa por `portao::caminho_relativo` (erro vira `problema(Some(no), format!("arquivo: {e}"))`). O braço final `TipoNo::Entrada | TipoNo::Juntar | TipoNo::Humano | TipoNo::Saida => {}` continua igual.
- `validar(f)`: se algum nó é `Portao` SEM `texto` não vazio e `f.pasta` é `None` ou vazio → `problema(Some(&n.id), "o portão lê a checagem na pasta do fluxo: preencha pasta")`.
- `traduzir`: braço `TipoNo::Portao` → `("portao".into(), "checar".into(), c.clone())`.
- `para_dag`: depois de traduzir, para nó `Portao` com `f.pasta` = Some(p), acrescente `payload["pasta"] = json!(p)` (só se payload for objeto).
- Teste novo no `mod tests` de lib.rs: `portao_valida_e_vai_para_o_dag`: fluxo entrada → portão (config `{"arquivo": "etapas/01/check.md"}`) → saída, com `"pasta": "/tmp/proj"`: `validar` vazio; `para_dag` tem nó com subsystem "portao", action "checar", payload {"arquivo": "etapas/01/check.md", "pasta": "/tmp/proj"}. Mesmo fluxo sem `pasta` → `validar` acusa o portão. Portão com `{"arquivo": "../fora.md"}` → problema.

### Trechos atuais de lib.rs (copie BUSCAR exatamente daqui)

```rust
pub mod agenda;
pub mod expressao;
pub mod gatilhos;
pub mod langflow;
```

```rust
    /// Uma pessoa aprova na caixa de aprovações.
    Humano,
    /// O resultado do fluxo.
    Saida,
}

impl TipoNo {
    pub const TODOS: [TipoNo; 8] = [
        TipoNo::Entrada,
        TipoNo::Agente,
        TipoNo::Ferramenta,
        TipoNo::Condicao,
        TipoNo::Laco,
        TipoNo::Juntar,
        TipoNo::Humano,
        TipoNo::Saida,
    ];
```

```rust
            TipoNo::Humano => "humano",
            TipoNo::Saida => "saida",
```

```rust
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gatilho_evento: Option<GatilhoEvento>,
}
```

```rust
        "saida": {"type": "object", "properties": {
            "valor": {"description": "O resultado; sem ele, as saídas anteriores"}
        }}
    })
}
```

```rust
        TipoNo::Entrada | TipoNo::Juntar | TipoNo::Humano | TipoNo::Saida => {}
    }
}
```

```rust
        validar_config(n.tipo, &n.config, &n.id, &mut out);
    }
```

```rust
        outro => (outro.nome().into(), outro.nome().into(), c.clone()),
    }
}
```

```rust
            let (subsystem, action, payload) = traduzir(n.tipo, &n.config);
            NoDag {
```

```rust
    #[test]
    fn exemplo_valido_vira_dag() {
```

Funções e tipos que já existem em lib.rs e você pode usar: `problema(no: Option<&str>, m: impl Into<String>) -> Problema`, `campo_texto(c: &Value, k: &str) -> Option<&str>` (None se ausente ou só espaços), `json!`, `Value`. `para_dag(f: &Fluxo) -> Vec<NoDag>`; `NoDag { id, subsystem, action, payload: Value, depends_on, ramo }`. `Fluxo` deriva Deserialize com `#[serde(default)]` nos campos opcionais; nos testes, construa fluxos com `serde_json::from_value(json!({...})).unwrap()` como o teste `exemplo()` faz: `{"id": "x", "nome": "X", "nos": [{"id": "inicio", "tipo": "entrada"}, ...], "arestas": [{"de": "inicio", "para": "p"}, ...]}`.
