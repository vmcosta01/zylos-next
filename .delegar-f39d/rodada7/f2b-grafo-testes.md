Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.62 (inspirado no memex): grafo de fatos bitemporal em SQLite. Perguntas "o que era verdade em tal momento" têm resposta; fatos antigos saem do contexto sozinhos.

A crate `crates/zylos-fatos` já existe (Cargo.toml com rusqlite, serde, serde_json, chrono, thiserror; dev: tempfile) e o `lib.rs` declara `pub mod grafo;`. Escreva `crates/zylos-fatos/src/grafo.rs`:
- `pub struct Fato { pub id: i64, pub sujeito: String, pub predicado: String, pub objeto: String, pub escopo: Option<Escopo>, pub valido_desde: DateTime<Utc>, pub valido_ate: Option<DateTime<Utc>>, pub gravado_em: DateTime<Utc>, pub origem: Option<String> }` e `pub struct Escopo { pub arquivo: String, pub commit: String }` (serde).
- `pub struct Grafo { conn: rusqlite::Connection }` com `abrir(caminho: &Path)` e `em_memoria()`. Use WAL e `busy_timeout` de 5 s. Esquema criado na abertura (`CREATE TABLE IF NOT EXISTS fato (...)`, índices em (sujeito,predicado) e (escopo_arquivo)).
- `afirmar(&mut self, sujeito, predicado, objeto, escopo: Option<&Escopo>, quando: DateTime<Utc>, origem: Option<&str>) -> Result<i64>`: IDEMPOTENTE — se o mesmo triplo (sujeito,predicado,objeto, mesmo escopo) já está ativo (valido_ate NULL), devolve o id existente sem duplicar. Se existe outro objeto ativo para o mesmo (sujeito,predicado,escopo), fecha o antigo com valido_ate = quando (predicado funcional, um valor por vez) e insere o novo. Tudo numa transação IMMEDIATE.
- `retratar(&mut self, sujeito, predicado, quando) -> Result<usize>`: fecha os ativos.
- `ativos(&self, sujeito: Option<&str>) -> Result<Vec<Fato>>` e `em(&self, as_of: DateTime<Utc>, sujeito: Option<&str>) -> Result<Vec<Fato>>`: fatos válidos naquele instante (valido_desde <= as_of e (valido_ate NULL ou valido_ate > as_of)).
- `expirar_escopo(&mut self, arquivo: &str, commit_atual: &str, quando) -> Result<usize>`: fecha todo fato ativo com escopo naquele arquivo e commit diferente do atual (o arquivo mudou, o fato pode ter ficado velho).
- `para_contexto(&self, limite: usize) -> Result<Vec<Fato>>`: só os ativos, mais novos primeiro.
- Datas guardadas como texto RFC 3339 com milissegundos (ordenáveis). Erro: `#[derive(thiserror::Error)] pub enum ErroGrafo`.
- Testes: as_of antes/depois de uma troca de valor; inserção idempotente (afirmar 3x = 1 linha); expiração por escopo só atinge o arquivo certo com commit diferente; teste de concorrência com arquivo temporário: 4 threads, cada uma com sua própria conexão `Grafo::abrir` no mesmo arquivo, afirmando o mesmo triplo 25 vezes e triplos próprios — no fim há exatamente 1 linha ativa do triplo comum e nenhum erro de banco ocupado.

=== PROBLEMA A CORRIGIR (só o módulo de testes) ===
Outro colega está mudando o `Grafo` para `conn: Connection` sem Mutex, com `afirmar/retratar/expirar_escopo(&mut self, ...)` e leitura `&self`; `Grafo::abrir(&Path) -> Resultado<Grafo>` e `Grafo::em_memoria()` continuam. Reescreva os testes para essa API: use `let mut g` onde houver escrita. O teste de concorrência tem de usar 4 threads, CADA UMA abrindo sua própria conexão `Grafo::abrir(&caminho)` no mesmo arquivo temporário (nada de Arc<Grafo> compartilhado), afirmando o mesmo triplo 25 vezes e triplos próprios; no fim, com uma conexão nova, exatamente 1 linha ativa do triplo comum e nenhum erro. Responda com UMA edição JSONL que troca o módulo de testes inteiro (o "antes" vai de `#[cfg(test)]` até o fim do arquivo).

=== crates/zylos-fatos/src/grafo.rs: módulo de testes (atual) ===
#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use std::thread;
    use tempfile::NamedTempFile;

    fn t1() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-01T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }
    fn t2() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-02T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }
    fn t3() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2024-01-03T00:00:00.000Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn bitemporal_as_of() {
        let g = Grafo::em_memoria().unwrap();
        g.afirmar("s", "p", "v1", None, t1(), None).unwrap();
        g.afirmar("s", "p", "v2", None, t2(), None).unwrap();

        let antes = g.em(t1(), None).unwrap();
        assert_eq!(antes.len(), 1);
        assert_eq!(antes[0].objeto, "v1");

        let depois = g.em(t3(), None).unwrap();
        assert_eq!(depois.len(), 1);
        assert_eq!(depois[0].objeto, "v2");
    }

    #[test]
    fn idempotencia() {
        let g = Grafo::em_memoria().unwrap();
        let id1 = g.afirmar("s", "p", "o", None, t1(), None).unwrap();
        let id2 = g.afirmar("s", "p", "o", None, t2(), None).unwrap();
        let id3 = g.afirmar("s", "p", "o", None, t3(), None).unwrap();
        assert_eq!(id1, id2);
        assert_eq!(id2, id3);
        assert_eq!(g.ativos(None).unwrap().len(), 1);
    }

    #[test]
    fn expiracao_por_escopo() {
        let g = Grafo::em_memoria().unwrap();
        let e1 = Escopo { arquivo: "a.rs".into(), commit: "c1".into() };
        let e2 = Escopo { arquivo: "a.rs".into(), commit: "c2".into() };
        let e3 = Escopo { arquivo: "b.rs".into(), commit: "c1".into() };

        g.afirmar("s1", "p", "o", Some(&e1), t1(), None).unwrap();
        g.afirmar("s2", "p", "o", Some(&e3), t1(), None).unwrap();

        let n = g.expirar_escopo("a.rs", "c2", t2()).unwrap();
        assert_eq!(n, 1);

        let ativos = g.ativos(None).unwrap();
        assert_eq!(ativos.len(), 1);
        assert_eq!(ativos[0].escopo.as_ref().unwrap().arquivo, "b.rs");

        // c2 nao foi fechado porque eh o commit atual
        g.afirmar("s3", "p", "o", Some(&e2), t1(), None).unwrap();
        let n2 = g.expirar_escopo("a.rs", "c2", t3()).unwrap();
        assert_eq!(n2, 0);
    }

    #[test]
    fn concorrencia() {
        let tmp = NamedTempFile::new().unwrap();
        let caminho = tmp.path().to_path_buf();
        let g = Arc::new(Grafo::abrir(&caminho).unwrap());

        let mut handles = Vec::new();
        for i in 0..4u32 {
            let g_clone = Arc::clone(&g);
            let h = thread::spawn(move || {
                for _ in 0..25 {
                    g_clone.afirmar("comum", "p", "v", None, t1(), None).unwrap();
                }
                g_clone
                    .afirmar(&format!("prop_{i}"), "p", "v", None, t1(), None)
                    .unwrap();
            });
            handles.push(h);
        }
        for h in handles {
            h.join().unwrap();
        }

        let ativos = g.ativos(None).unwrap();
        let comuns: Vec<_> = ativos.iter().filter(|f| f.sujeito == "comum").collect();
        assert_eq!(comuns.len(), 1);
        assert_eq!(ativos.len(), 5); // 1 comum + 4 proprios
    }
}
