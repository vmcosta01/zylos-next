//! F26.3: para qualquer lista de migrações, o caminho até a última versão não muda o resultado,
//! e uma falha no meio deixa o banco inteiro na versão anterior.

use proptest::prelude::*;
use rusqlite::Connection;
use zylos_migracoes::{aplicar, aplicar_nomeado};

/// `aplicar` ou `aplicar_nomeado`: as propriedades são as mesmas.
#[derive(Debug, Clone, Copy)]
enum Modo {
    Arquivo,
    Nomeado,
}

impl Modo {
    fn aplicar(self, c: &Connection, lista: &[String]) -> rusqlite::Result<i64> {
        let sqls: Vec<&str> = lista.iter().map(String::as_str).collect();
        match self {
            Modo::Arquivo => aplicar(c, &sqls),
            Modo::Nomeado => aplicar_nomeado(c, "a", &sqls),
        }
    }

    fn versao(self, c: &Connection) -> i64 {
        match self {
            Modo::Arquivo => c
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap(),
            Modo::Nomeado => versao_nomeada(c, "a"),
        }
    }
}

fn versao_nomeada(c: &Connection, esquema: &str) -> i64 {
    c.query_row(
        "SELECT COALESCE(MAX(versao), 0) FROM zylos_migracoes WHERE esquema = ?1",
        [esquema],
        |r| r.get(0),
    )
    .unwrap()
}

fn modo() -> impl Strategy<Value = Modo> {
    prop_oneof![Just(Modo::Arquivo), Just(Modo::Nomeado)]
}

/// De 1 a 6 migrações sobre a tabela `t`: a primeira a cria, as outras são sorteadas.
fn migracoes(t: &'static str) -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(0..4u8, 0..=5).prop_map(move |tipos| {
        let base = format!("CREATE TABLE {t} (id INTEGER PRIMARY KEY, nome TEXT NOT NULL);");
        let resto = tipos.iter().enumerate().map(|(i, tipo)| match tipo {
            0 => format!("ALTER TABLE {t} ADD COLUMN c{i} TEXT NOT NULL DEFAULT 'd{i}';"),
            1 => format!("CREATE TABLE {t}_x{i} (id INTEGER PRIMARY KEY);"),
            2 => format!("CREATE INDEX {t}_i{i} ON {t} (nome);"),
            _ => format!("INSERT INTO {t} (nome) VALUES ('linha {i}');"),
        });
        std::iter::once(base).chain(resto).collect()
    })
}

fn banco() -> Connection {
    Connection::open_in_memory().unwrap()
}

/// O esquema (sem a tabela de controle) e todas as linhas de `t`, para comparar dois bancos.
fn retrato(c: &Connection) -> (Vec<String>, Vec<String>) {
    let esquema: Vec<String> = c
        .prepare("SELECT name || ': ' || sql FROM sqlite_master WHERE name NOT LIKE '%zylos_migracoes%' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    if !esquema.iter().any(|s| s.starts_with("t: ")) {
        return (esquema, vec![]);
    }
    let mut stmt = c.prepare("SELECT * FROM t ORDER BY id").unwrap();
    let colunas = stmt.column_count();
    let linhas = stmt
        .query_map([], |r| {
            (0..colunas)
                .map(|i| r.get::<_, rusqlite::types::Value>(i))
                .collect::<rusqlite::Result<Vec<_>>>()
                .map(|v| format!("{v:?}"))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    (esquema, linhas)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn em_pedacos_ou_de_uma_vez_da_no_mesmo(
        modo in modo(),
        lista in migracoes("t"),
        paradas in prop::collection::btree_set(0..=6usize, 0..=6),
    ) {
        let de_uma_vez = banco();
        modo.aplicar(&de_uma_vez, &lista).unwrap();

        let em_pedacos = banco();
        for n in paradas.into_iter().filter(|n| *n < lista.len()) {
            modo.aplicar(&em_pedacos, &lista[..n]).unwrap();
        }
        modo.aplicar(&em_pedacos, &lista).unwrap();
        prop_assert_eq!(retrato(&de_uma_vez), retrato(&em_pedacos));

        // Abrir de novo não muda nada.
        modo.aplicar(&em_pedacos, &lista).unwrap();
        prop_assert_eq!(retrato(&de_uma_vez), retrato(&em_pedacos));
        prop_assert_eq!(modo.versao(&em_pedacos), lista.len() as i64);
    }

    #[test]
    fn falha_no_meio_volta_e_depois_completa(
        modo in modo(),
        lista in migracoes("t"),
        sorteio in any::<prop::sample::Index>(),
    ) {
        let k = sorteio.index(lista.len());
        let mut quebrada = lista.clone();
        quebrada[k].push_str(" ISTO NAO E SQL;");

        let c = banco();
        prop_assert!(modo.aplicar(&c, &quebrada).is_err());
        prop_assert_eq!(modo.versao(&c), k as i64);
        let ate_k = banco();
        modo.aplicar(&ate_k, &lista[..k]).unwrap();
        prop_assert_eq!(retrato(&c), retrato(&ate_k));

        modo.aplicar(&c, &lista).unwrap();
        let inteiro = banco();
        modo.aplicar(&inteiro, &lista).unwrap();
        prop_assert_eq!(retrato(&c), retrato(&inteiro));
    }

    #[test]
    fn banco_mais_novo_e_recusado_sem_mudar(modo in modo(), lista in migracoes("t")) {
        let c = banco();
        modo.aplicar(&c, &lista).unwrap();
        let antes = retrato(&c);
        prop_assert!(modo.aplicar(&c, &lista[..lista.len() - 1]).is_err());
        prop_assert_eq!(antes, retrato(&c));
        prop_assert_eq!(modo.versao(&c), lista.len() as i64);
    }

    #[test]
    fn dois_esquemas_no_mesmo_arquivo_nao_se_misturam(
        a in migracoes("t"),
        b in migracoes("u"),
    ) {
        let sqls = |l: &[String], n: usize| l[..n.min(l.len())].to_vec();
        let junto = banco();
        for n in 1..=6 {
            // `n` passa do fim da lista mais curta: aí a abertura só confere a versão.
            for (nome, lista) in [("a", sqls(&a, n)), ("b", sqls(&b, n))] {
                let lista: Vec<&str> = lista.iter().map(String::as_str).collect();
                aplicar_nomeado(&junto, nome, &lista).unwrap();
            }
        }
        prop_assert_eq!(versao_nomeada(&junto, "a"), a.len() as i64);
        prop_assert_eq!(versao_nomeada(&junto, "b"), b.len() as i64);

        let separado = banco();
        aplicar_nomeado(&separado, "a", &a.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        aplicar_nomeado(&separado, "b", &b.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
        prop_assert_eq!(retrato(&junto), retrato(&separado));
    }
}
