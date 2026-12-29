//! Resolução de usos para ids de símbolos.

use crate::tipos::Dono;
use crate::{Confianca, SimboloNodo, TipoAresta, TipoSimbolo, UsoCru};

/// Nomes genéricos: resolução restrita às regras 2, 3 e mesmo dono no mesmo arquivo.
const GENERICOS: [&str; 34] = [
    "new",
    "default",
    "clone",
    "into",
    "from",
    "unwrap",
    "expect",
    "map",
    "iter",
    "len",
    "push",
    "get",
    "insert",
    "to_string",
    "as_str",
    "ok",
    "err",
    "is_some",
    "is_none",
    "collect",
    "fmt",
    "eq",
    "cmp",
    "hash",
    "next",
    "and_then",
    "unwrap_or",
    "as_ref",
    "borrow",
    "lock",
    "send",
    "recv",
    "write",
    "read",
];

/// Crates de fora mais usados: caminho começando por eles nunca liga ao repositório.
pub(crate) const CRATES_DE_FORA: &[&str] = &[
    "std",
    "core",
    "alloc",
    "tokio",
    "serde",
    "serde_json",
    "anyhow",
    "thiserror",
    "tracing",
    "axum",
    "chrono",
    "futures",
    "reqwest",
    "rusqlite",
    "uuid",
    "regex",
    "tempfile",
    "leptos",
    "tauri",
    "hyper",
    "tower",
    "sha2",
    "base64",
    "hex",
    "rand",
    "url",
    "clap",
    "async_trait",
    "wasm_bindgen",
    "web_sys",
    "js_sys",
    "dashmap",
    "parking_lot",
    "once_cell",
    "walkdir",
    "tree_sitter",
    "toml",
    "serde_yaml",
    "bytes",
    "http",
    "mime",
    "wasmtime",
    "ort",
    "tokenizers",
];

/// Nomes de 1 letra também são genéricos.
fn eh_generico(nome: &str) -> bool {
    nome.chars().count() == 1 || GENERICOS.contains(&nome)
}

/// Métodos das bibliotecas padrão (iteradores, coleções, Option/Result, texto, atômicos,
/// futuros). Chamados com ponto num objeto qualquer (`x.all(..)`) são quase sempre deles, não
/// do método homônimo do repositório; só ligam se o dono bater (regras 2 e 6).
const METODOS_DA_BIBLIOTECA: &[&str] = &[
    "all",
    "any",
    "filter",
    "find",
    "fold",
    "position",
    "count",
    "sum",
    "max",
    "min",
    "take",
    "skip",
    "zip",
    "rev",
    "chain",
    "flat_map",
    "filter_map",
    "enumerate",
    "peekable",
    "last",
    "first",
    "contains",
    "starts_with",
    "ends_with",
    "split",
    "trim",
    "join",
    "replace",
    "to_owned",
    "to_lowercase",
    "to_uppercase",
    "parse",
    "as_bytes",
    "chars",
    "lines",
    "bytes",
    "extend",
    "retain",
    "drain",
    "clear",
    "remove",
    "pop",
    "sort",
    "sort_by",
    "sort_by_key",
    "dedup",
    "is_empty",
    "keys",
    "values",
    "entry",
    "or_insert",
    "or_default",
    "unwrap_or_else",
    "unwrap_or_default",
    "map_err",
    "ok_or",
    "ok_or_else",
    "as_deref",
    "as_mut",
    "store",
    "load",
    "swap",
    "fetch_add",
    "fetch_sub",
    "spawn",
    "poll",
    "call",
    "build",
    "finish",
    "start",
    "stop",
    "wait",
    "apply",
    "set",
    "reset",
    "flush",
    "truncate",
    "append",
    "get_mut",
    "iter_mut",
    "into_iter",
    "copied",
    "cloned",
    "by_ref",
    "then",
    "min_by_key",
    "max_by_key",
    "sort_unstable",
    "windows",
    "chunks",
    "send",
    "recv",
    "try_send",
    "try_recv",
    "subscribe",
    "status",
    "json",
    "text",
    "body",
    "header",
    "query",
    "execute",
    "prepare",
    "query_row",
    "query_map",
    "transaction",
    "commit",
    "rollback",
    "write_all",
    "read_to_string",
    "path",
    "display",
    "exists",
    "is_dir",
    "is_file",
    "file_name",
    "extension",
    "parent",
    "to_str",
    "to_vec",
    "as_slice",
    "as_ref",
    "borrow_mut",
    "take_while",
    "skip_while",
    "step_by",
    "partition",
    "for_each",
    "inspect",
    "flatten",
    "unzip",
    "product",
    "nth",
    "split_once",
    "strip_prefix",
    "strip_suffix",
    "trim_start",
    "trim_end",
    "matches",
    "push_str",
    "format",
    "elapsed",
    "duration_since",
    "merge",
    "update",
    "delete",
    "get_or_insert_with",
    "timestamp",
    "abs",
    "pow",
    "sqrt",
    "round",
    "floor",
    "ceil",
];

/// A pasta do crate (até antes de `src/`, `tests/`, `examples/` ou `benches/`).
pub(crate) fn crate_de(arquivo: &str) -> &str {
    for marca in ["/src/", "/tests/", "/examples/", "/benches/"] {
        if let Some(i) = arquivo.find(marca) {
            return &arquivo[..i];
        }
    }
    ""
}

/// O símbolo é um sintético de módulo (nome igual ao arquivo sem caminho nem extensão).
fn eh_modulo_sintetico(s: &SimboloNodo) -> bool {
    s.tipo == TipoSimbolo::Modulo
        && s.nome
            == std::path::Path::new(&s.arquivo)
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("")
}

/// O tipo é usável como valor de tipo (para UsaTipo e Implementa).
fn eh_tipo(t: TipoSimbolo) -> bool {
    matches!(
        t,
        TipoSimbolo::Struct
            | TipoSimbolo::Enum
            | TipoSimbolo::Trait
            | TipoSimbolo::Tipo
            | TipoSimbolo::Classe
            | TipoSimbolo::Interface
    )
}

/// O qualificador é receptor implícito.
fn qualificador_self(q: &Option<String>) -> bool {
    matches!(q.as_deref(), Some("self") | Some("Self") | Some("this"))
}

/// Último segmento de um caminho qualificado: `crate::m` -> `m`.
fn ultimo_segmento(qual: &str) -> &str {
    qual.rsplit("::").next().unwrap_or(qual)
}

/// Nome do arquivo sem extensão: `src/m.rs` e `src/m/mod.rs` -> `m`.
fn stem_do_arquivo(arquivo: &str) -> &str {
    let p = std::path::Path::new(arquivo);
    let sem_ext = p.file_stem().and_then(|n| n.to_str()).unwrap_or("");
    // Se o stem é "mod", usa o nome do diretório pai.
    if sem_ext == "mod" {
        if let Some(pai) = p.parent() {
            if let Some(n) = pai.file_name().and_then(|n| n.to_str()) {
                return n;
            }
        }
    }
    sem_ext
}

/// Diretório do arquivo, normalizado.
fn diretorio(arquivo: &str) -> String {
    match std::path::Path::new(arquivo).parent() {
        Some(p) if p.as_os_str().is_empty() => String::new(),
        Some(p) => p.to_string_lossy().replace('\\', "/"),
        None => String::new(),
    }
}

/// Filtra candidatos por tipo de aresta e método, pela regra 1.
fn passavel(uso: &UsoCru, tipo: TipoSimbolo) -> bool {
    match uso.tipo {
        TipoAresta::UsaTipo | TipoAresta::Implementa => eh_tipo(tipo),
        TipoAresta::Chama => {
            if uso.metodo {
                tipo == TipoSimbolo::Metodo
            } else {
                matches!(tipo, TipoSimbolo::Funcao | TipoSimbolo::Macro)
                    || (uso.qualificador.is_some() && tipo == TipoSimbolo::Metodo)
                    || tipo == TipoSimbolo::Struct
                    || tipo == TipoSimbolo::Classe
            }
        }
    }
}

/// Código de `tests/`, `examples/` e `benches/` vira um binário à parte: só quem está na mesma
/// pasta enxerga o que ele define.
fn visivel(de: &SimboloNodo, s: &SimboloNodo) -> bool {
    // Relativo à raiz do crate: `examples/src/lib.rs` é a biblioteca de um crate chamado
    // `examples`, não um exemplo.
    let resto = s.arquivo[crate_de(&s.arquivo).len()..].trim_start_matches('/');
    let separado = ["tests/", "examples/", "benches/"]
        .iter()
        .any(|p| resto.starts_with(p));
    !separado || diretorio(&s.arquivo) == diretorio(&de.arquivo)
}

/// Ordena e remove repetições de ids.
fn ids_ordenados(ids: Vec<usize>) -> Vec<usize> {
    let mut v = ids;
    v.sort_unstable();
    v.dedup();
    v
}

/// Resolve um uso para os ids prováveis e a confiança da ligação.
#[cfg(test)]
pub(crate) fn resolver(
    simbolos: &[SimboloNodo],
    de: &SimboloNodo,
    uso: &UsoCru,
) -> (Vec<usize>, Confianca) {
    resolver_com_traits(simbolos, de, uso, &std::collections::HashSet::new(), None)
}

/// Resolve sabendo quais nomes são traits (ou interfaces) e, quando o código deixa claro, de que
/// tipo é quem recebe a chamada (F92.5).
///
/// Em Rust, chamada de método sem tipo claro e com mais de um método de mesmo nome sai sempre
/// como possível (`Baixa`): a regra comum escolhe o mais provável, mas não garante.
pub(crate) fn resolver_com_traits(
    simbolos: &[SimboloNodo],
    de: &SimboloNodo,
    uso: &UsoCru,
    traits: &std::collections::HashSet<(&str, &str)>,
    receptor: Option<Dono>,
) -> (Vec<usize>, Confianca) {
    // Candidatos pela regra 1.
    let candidatos: Vec<&SimboloNodo> = simbolos
        .iter()
        .filter(|s| {
            s.nome == uso.nome_alvo
                && !eh_modulo_sintetico(s)
                && passavel(uso, s.tipo)
                && visivel(de, s)
        })
        .collect();
    if let Some(dono) = receptor {
        if let Some(achado) = pelo_receptor(&candidatos, dono, traits) {
            return achado;
        }
    }
    let metodo_de_rust =
        uso.metodo && !qualificador_self(&uso.qualificador) && de.arquivo.ends_with(".rs");
    let incerto = metodo_de_rust && (candidatos.len() > 1 || receptor.is_some());
    let (ids, confianca) = pela_regra_comum(&candidatos, de, uso, traits);
    (ids, if incerto { Confianca::Baixa } else { confianca })
}

/// Quem recebe a chamada tem tipo claro: o método é o dele. `None` se o tipo é do repositório e
/// não tem esse método (vem de um macro, ou do tipo que ele embrulha).
fn pelo_receptor(
    candidatos: &[&SimboloNodo],
    receptor: Dono,
    traits: &std::collections::HashSet<(&str, &str)>,
) -> Option<(Vec<usize>, Confianca)> {
    let ids = |vale: &dyn Fn(&SimboloNodo, &str) -> bool| -> Vec<usize> {
        let donos = candidatos
            .iter()
            .filter_map(|s| Some((s, s.dono.as_deref()?)));
        ids_ordenados(
            donos
                .filter(|(s, d)| vale(s, d))
                .map(|(s, _)| s.id)
                .collect(),
        )
    };
    let do_tipo = match receptor {
        Dono::DoRepositorio { nome, pasta } => {
            ids(&|s, dono| dono == nome && crate_de(&s.arquivo) == pasta)
        }
        // `impl Trait for String`: o método é do repositório, o tipo não.
        Dono::DeFora { nome } => ids(&|_, dono| Some(dono) == nome),
    };
    if !do_tipo.is_empty() {
        let certo = do_tipo.len() == 1;
        return Some((
            do_tipo,
            if certo {
                Confianca::Alta
            } else {
                Confianca::Baixa
            },
        ));
    }
    if matches!(receptor, Dono::DeFora { .. }) {
        return Some((Vec::new(), Confianca::Baixa));
    }
    // O método pode vir de um trait do repositório, com o corpo escrito nele.
    let mut de_trait = ids(&|s, dono| traits.contains(&(s.arquivo.as_str(), dono)));
    de_trait.truncate(8);
    (!de_trait.is_empty()).then_some((de_trait, Confianca::Baixa))
}

/// As regras que olham o nome, o qualificador e a vizinhança. Uma chamada de método ambígua entre
/// várias implementações liga à declaração do trait, como o rust-analyzer faz quando o receptor
/// é `dyn Trait` ou genérico.
fn pela_regra_comum(
    candidatos: &[&SimboloNodo],
    de: &SimboloNodo,
    uso: &UsoCru,
    traits: &std::collections::HashSet<(&str, &str)>,
) -> (Vec<usize>, Confianca) {
    // Regra 5: nomes genéricos só pelas regras 2, 3 e mesmo dono no mesmo arquivo.
    if eh_generico(&uso.nome_alvo) {
        let mut restritos: Vec<&SimboloNodo> = Vec::new();
        if qualificador_self(&uso.qualificador) {
            restritos.extend(candidatos.iter().copied().filter(|s| s.dono == de.dono));
        } else if let Some(qual) = uso.qualificador.as_deref() {
            let seg = ultimo_segmento(qual);
            restritos.extend(
                candidatos.iter().copied().filter(|s| {
                    s.dono.as_deref() == Some(seg) || stem_do_arquivo(&s.arquivo) == seg
                }),
            );
        } else {
            restritos.extend(
                candidatos
                    .iter()
                    .copied()
                    .filter(|s| s.dono == de.dono && s.arquivo == de.arquivo),
            );
        }
        if restritos.len() == 1 {
            return (vec![restritos[0].id], Confianca::Alta);
        }
        if restritos.len() > 1 {
            return (
                ids_ordenados(restritos.iter().map(|s| s.id).collect()),
                Confianca::Baixa,
            );
        }
        return (Vec::new(), Confianca::Baixa);
    }

    // Regra 2: self/Self/this prefere o mesmo dono.
    if qualificador_self(&uso.qualificador) {
        let mesmo_dono: Vec<&SimboloNodo> = candidatos
            .iter()
            .copied()
            .filter(|s| s.dono == de.dono)
            .collect();
        if mesmo_dono.len() == 1 {
            return (vec![mesmo_dono[0].id], Confianca::Alta);
        }
        if mesmo_dono.len() > 1 {
            return (
                ids_ordenados(mesmo_dono.iter().map(|s| s.id).collect()),
                Confianca::Baixa,
            );
        }
    }

    // Regra 3: outro qualificador bate com dono ou com o stem do arquivo.
    if let Some(qual) = uso.qualificador.as_deref() {
        if !qualificador_self(&uso.qualificador) {
            let seg = ultimo_segmento(qual);
            let batem: Vec<&SimboloNodo> = candidatos
                .iter()
                .copied()
                .filter(|s| s.dono.as_deref() == Some(seg) || stem_do_arquivo(&s.arquivo) == seg)
                .collect();
            if batem.len() == 1 {
                return (vec![batem[0].id], Confianca::Alta);
            }
            if batem.len() > 1 {
                return (
                    ids_ordenados(batem.iter().map(|s| s.id).collect()),
                    Confianca::Baixa,
                );
            }
            // O caminho começa por `crate`, `self`, `super` ou pelo nome de um crate do
            // repositório (`zylos_rag::f`): procura só dentro desse crate.
            let primeiro = qual.split("::").next().unwrap_or("");
            let crate_alvo = if matches!(primeiro, "crate" | "self" | "super") {
                Some(crate_de(&de.arquivo).to_string())
            } else {
                let pasta = primeiro.replace('_', "-");
                candidatos
                    .iter()
                    .map(|s| crate_de(&s.arquivo))
                    .find(|c| {
                        let ultima = c.rsplit('/').next();
                        ultima == Some(pasta.as_str()) || ultima == Some(primeiro)
                    })
                    .map(str::to_string)
            };
            if let Some(alvo) = crate_alvo {
                let do_crate: Vec<&SimboloNodo> = candidatos
                    .iter()
                    .copied()
                    .filter(|s| crate_de(&s.arquivo) == alvo)
                    .collect();
                return resolver_por_local(de, &do_crate);
            }
            // `Utc::now()`, `Instant::now()`, `std::fs::read`: tipo ou biblioteca conhecida
            // que nenhum candidato tem como dono, então a função é de fora.
            if !uso.metodo {
                let modulo_local = primeiro.starts_with(|c: char| c.is_ascii_lowercase())
                    && !CRATES_DE_FORA.contains(&primeiro);
                if !modulo_local {
                    return (Vec::new(), Confianca::Baixa);
                }
                // `zylos_exemplos::f` cujo crate mora numa pasta de outro nome, ou módulo
                // reexportado: pela regra 4, sem passar de média.
                let (ids, conf) = resolver_por_local(de, candidatos);
                let conf = if conf == Confianca::Alta {
                    Confianca::Media
                } else {
                    conf
                };
                return (ids, conf);
            }
        }
    }

    // Regra 6: método sem qualificador self prefere o mesmo dono, com teto Media.
    if uso.metodo && !qualificador_self(&uso.qualificador) {
        let mesmo_dono: Vec<&SimboloNodo> = candidatos
            .iter()
            .copied()
            .filter(|s| s.dono == de.dono)
            .collect();
        if mesmo_dono.len() == 1 {
            return (vec![mesmo_dono[0].id], Confianca::Media);
        }
        if mesmo_dono.len() > 1 {
            return (
                ids_ordenados(mesmo_dono.iter().map(|s| s.id).collect()),
                Confianca::Baixa,
            );
        }
        // Sem dono igual e nome de método da biblioteca: é dela.
        if METODOS_DA_BIBLIOTECA.contains(&uso.nome_alvo.as_str()) {
            return (Vec::new(), Confianca::Baixa);
        }
        // Sem dono igual: regra 4 com teto Media.
        let (ids, conf) = resolver_por_local(de, candidatos);
        // Continua ambíguo e um dos candidatos é a declaração no trait: liga só a ela.
        if ids.len() > 1 {
            let do_trait: Vec<&SimboloNodo> = candidatos
                .iter()
                .copied()
                .filter(|s| {
                    s.dono
                        .as_deref()
                        .is_some_and(|d| traits.contains(&(s.arquivo.as_str(), d)))
                })
                .collect();
            if do_trait.len() == 1 {
                return (vec![do_trait[0].id], Confianca::Media);
            }
        }
        let conf = if conf == Confianca::Alta {
            Confianca::Media
        } else {
            conf
        };
        return (ids, conf);
    }

    // Regra 4.
    resolver_por_local(de, candidatos)
}

/// Regra 4: mesmo arquivo -> Alta se único; único no repositório -> Media; senão até 8, Baixa.
fn resolver_por_local(de: &SimboloNodo, candidatos: &[&SimboloNodo]) -> (Vec<usize>, Confianca) {
    let mesmo_arquivo: Vec<&SimboloNodo> = candidatos
        .iter()
        .copied()
        .filter(|s| s.arquivo == de.arquivo)
        .collect();
    if mesmo_arquivo.len() == 1 {
        return (vec![mesmo_arquivo[0].id], Confianca::Alta);
    }
    if candidatos.len() == 1 {
        return (vec![candidatos[0].id], Confianca::Media);
    }
    // Vários no repositório, um só no mesmo crate: é ele.
    let mesmo_crate: Vec<&SimboloNodo> = candidatos
        .iter()
        .copied()
        .filter(|s| crate_de(&s.arquivo) == crate_de(&de.arquivo))
        .collect();
    if mesmo_crate.len() == 1 {
        return (vec![mesmo_crate[0].id], Confianca::Media);
    }
    // Nada a devolver.
    if candidatos.is_empty() {
        return (Vec::new(), Confianca::Baixa);
    }
    // Vários: até 8, mesmo diretório de `de` primeiro, depois por id.
    let dir_de = diretorio(&de.arquivo);
    let mut ordenados: Vec<&SimboloNodo> = candidatos.to_vec();
    ordenados.sort_by_key(|s| {
        let mesmo_dir = u8::from(diretorio(&s.arquivo) != dir_de);
        (mesmo_dir, s.id)
    });
    let ids: Vec<usize> = ordenados.iter().take(8).map(|s| s.id).collect();
    (ids_ordenados(ids), Confianca::Baixa)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn sim(
        id: usize,
        nome: &str,
        tipo: TipoSimbolo,
        arquivo: &str,
        dono: Option<&str>,
    ) -> SimboloNodo {
        SimboloNodo {
            id,
            nome: nome.to_string(),
            tipo,
            arquivo: arquivo.to_string(),
            linha: 1,
            linha_fim: 2,
            dono: dono.map(str::to_string),
        }
    }

    fn uso(nome: &str, qual: Option<&str>, metodo: bool, tipo: TipoAresta) -> UsoCru {
        UsoCru {
            nome_alvo: nome.to_string(),
            qualificador: qual.map(str::to_string),
            metodo,
            tipo,
            linha: 5,
        }
    }

    fn de(arquivo: &str, dono: Option<&str>) -> SimboloNodo {
        sim(0, "origem", TipoSimbolo::Funcao, arquivo, dono)
    }

    #[test]
    fn metodo_ambiguo_liga_a_declaracao_do_trait() {
        let simbolos = vec![
            sim(
                0,
                "pensar",
                TipoSimbolo::Metodo,
                "a/cerebro.rs",
                Some("Cerebro"),
            ),
            sim(
                1,
                "pensar",
                TipoSimbolo::Metodo,
                "b/openai.rs",
                Some("OpenAi"),
            ),
            sim(
                2,
                "pensar",
                TipoSimbolo::Metodo,
                "c/local.rs",
                Some("Local"),
            ),
        ];
        let traits: std::collections::HashSet<(&str, &str)> =
            [("a/cerebro.rs", "Cerebro")].into_iter().collect();
        let (ids, conf) = resolver_com_traits(
            &simbolos,
            &de("d/agente.rs", None),
            &uso("pensar", None, true, TipoAresta::Chama),
            &traits,
            None,
        );
        assert_eq!(ids, vec![0]);
        // Pode ser qualquer uma das três: não se sabe o tipo de quem recebe a chamada.
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn unico_no_mesmo_arquivo_e_alta() {
        let simbolos = vec![sim(1, "aux", TipoSimbolo::Funcao, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("aux", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn unico_no_repositorio_e_media() {
        let simbolos = vec![sim(1, "aux", TipoSimbolo::Funcao, "src/b.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("aux", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Media);
    }

    #[test]
    fn varios_candidatos_e_baixa_ate_8() {
        let mut simbolos = Vec::new();
        for i in 1..=10 {
            simbolos.push(sim(i, "aux", TipoSimbolo::Funcao, "src/d.rs", None));
        }
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("aux", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids.len(), 8);
        assert_eq!(conf, Confianca::Baixa);
        // Sem repetição e ordenado.
        let mut copia = ids.clone();
        copia.dedup();
        assert_eq!(ids, copia);
        assert!(ids.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn mesmo_diretorio_primeiro_na_baixa() {
        let simbolos = vec![
            sim(1, "aux", TipoSimbolo::Funcao, "src/x.rs", None),
            sim(2, "aux", TipoSimbolo::Funcao, "src/a.rs", None),
        ];
        // Sem candidato no próprio arquivo: vários, Baixa, ids ordenados.
        let origem = de("src/c.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("aux", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1, 2]);
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn self_prefere_mesmo_dono() {
        let simbolos = vec![
            sim(1, "f", TipoSimbolo::Metodo, "src/a.rs", Some("Conta")),
            sim(2, "f", TipoSimbolo::Metodo, "src/b.rs", Some("Banco")),
        ];
        let origem = de("src/a.rs", Some("Conta"));
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("f", Some("self"), true, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn qualificador_bate_com_dono() {
        let simbolos = vec![sim(
            1,
            "novo",
            TipoSimbolo::Metodo,
            "src/x.rs",
            Some("Conta"),
        )];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("novo", Some("Conta"), false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn qualificador_bate_com_stem_do_arquivo() {
        let simbolos = vec![sim(1, "d", TipoSimbolo::Funcao, "src/m.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("d", Some("m"), false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn qualificador_mod_rs_usa_o_diretorio() {
        let simbolos = vec![sim(1, "d", TipoSimbolo::Funcao, "src/m/mod.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("d", Some("m"), false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn qualificador_com_multiplos_segmentos_usa_o_ultimo() {
        let simbolos = vec![sim(1, "d", TipoSimbolo::Funcao, "src/m.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("d", Some("crate::m"), false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn generico_so_com_dono_igual_no_mesmo_arquivo() {
        let simbolos = vec![sim(
            1,
            "clone",
            TipoSimbolo::Metodo,
            "src/a.rs",
            Some("Conta"),
        )];
        // Sem dono em `de`: não resolve.
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("clone", None, true, TipoAresta::Chama),
        );
        assert!(ids.is_empty());
        assert_eq!(conf, Confianca::Baixa);
        // Com dono igual: resolve.
        let origem2 = de("src/a.rs", Some("Conta"));
        let (ids2, conf2) = resolver(
            &simbolos,
            &origem2,
            &uso("clone", None, true, TipoAresta::Chama),
        );
        assert_eq!(ids2, vec![1]);
        assert_eq!(conf2, Confianca::Alta);
    }

    #[test]
    fn generico_com_qualificador_self_e_alta() {
        let simbolos = vec![sim(
            1,
            "map",
            TipoSimbolo::Metodo,
            "src/a.rs",
            Some("Conta"),
        )];
        let origem = de("src/a.rs", Some("Conta"));
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("map", Some("self"), true, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn generico_com_qualificador_bate_e_alta() {
        let simbolos = vec![sim(
            1,
            "lock",
            TipoSimbolo::Metodo,
            "src/x.rs",
            Some("Cache"),
        )];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("lock", Some("Cache"), false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn nome_de_uma_letra_e_generico() {
        let simbolos = vec![sim(1, "d", TipoSimbolo::Funcao, "src/b.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("d", None, false, TipoAresta::Chama),
        );
        assert!(ids.is_empty());
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn metodo_sem_self_prefere_mesmo_dono_com_media() {
        let simbolos = vec![sim(
            1,
            "calcular",
            TipoSimbolo::Metodo,
            "src/b.rs",
            Some("Conta"),
        )];
        let origem = de("src/a.rs", Some("Conta"));
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("calcular", None, true, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Media);
    }

    #[test]
    fn metodo_unico_no_arquivo_sem_dono_igual_fica_media() {
        let simbolos = vec![sim(1, "calcular", TipoSimbolo::Metodo, "src/a.rs", None)];
        let origem = de("src/a.rs", Some("Conta"));
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("calcular", None, true, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Media);
    }

    #[test]
    fn metodo_unico_fora_do_arquivo_sem_dono_igual_fica_media() {
        let simbolos = vec![sim(1, "calcular", TipoSimbolo::Metodo, "src/b.rs", None)];
        let origem = de("src/a.rs", Some("Conta"));
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("calcular", None, true, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Media);
    }

    #[test]
    fn chamada_de_metodo_qualificado_so_aceita_metodo() {
        let simbolos = vec![sim(1, "f", TipoSimbolo::Funcao, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, _) = resolver(
            &simbolos,
            &origem,
            &uso("f", Some("m"), false, TipoAresta::Chama),
        );
        // As chamadas com qualificador `m` (com e sem ponto) não ligam à função `f` solta,
        // pois o qualificador `m` não é dono de `f` nem módulo dela.
        let (ids2, _) = resolver(
            &simbolos,
            &origem,
            &uso("f", Some("m"), true, TipoAresta::Chama),
        );
        assert!(ids.is_empty(), "esperava vazio, mas obteve: {ids:?}");
        assert!(ids2.is_empty(), "esperava vazio, mas obteve: {ids2:?}");
    }

    #[test]
    fn metodo_com_ponto_so_aceita_metodo() {
        let simbolos = vec![sim(1, "f", TipoSimbolo::Funcao, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(&simbolos, &origem, &uso("f", None, true, TipoAresta::Chama));
        assert!(ids.is_empty());
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn usa_tipo_so_aceita_tipos() {
        let simbolos = vec![
            sim(1, "T", TipoSimbolo::Struct, "src/a.rs", None),
            sim(2, "T", TipoSimbolo::Funcao, "src/a.rs", None),
        ];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("T", None, false, TipoAresta::UsaTipo),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn implementa_so_aceita_tipos() {
        let simbolos = vec![sim(1, "Fmt", TipoSimbolo::Trait, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("Fmt", None, false, TipoAresta::Implementa),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn modulo_sintetico_nunca_e_candidato() {
        let simbolos = vec![sim(1, "a", TipoSimbolo::Modulo, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("a", None, false, TipoAresta::UsaTipo),
        );
        assert!(ids.is_empty());
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn construtor_aceita_struct() {
        let simbolos = vec![sim(1, "Conta", TipoSimbolo::Struct, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("Conta", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1]);
        assert_eq!(conf, Confianca::Alta);
    }

    #[test]
    fn sem_candidatos_devolve_vazio_baixa() {
        let simbolos = vec![sim(1, "outro", TipoSimbolo::Funcao, "src/a.rs", None)];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("falta", None, false, TipoAresta::Chama),
        );
        assert!(ids.is_empty());
        assert_eq!(conf, Confianca::Baixa);
    }

    #[test]
    fn dois_no_mesmo_arquivo_sem_outro_dado_e_baixa() {
        let simbolos = vec![
            sim(1, "aux", TipoSimbolo::Funcao, "src/a.rs", None),
            sim(2, "aux", TipoSimbolo::Funcao, "src/a.rs", None),
        ];
        let origem = de("src/a.rs", None);
        let (ids, conf) = resolver(
            &simbolos,
            &origem,
            &uso("aux", None, false, TipoAresta::Chama),
        );
        assert_eq!(ids, vec![1, 2]);
        assert_eq!(conf, Confianca::Baixa);
    }
}
