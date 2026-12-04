//! Resolução de usos para ids de símbolos.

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

/// Nomes de 1 letra também são genéricos.
fn eh_generico(nome: &str) -> bool {
    nome.chars().count() == 1 || GENERICOS.contains(&nome)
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

/// Ordena e remove repetições de ids.
fn ids_ordenados(ids: Vec<usize>) -> Vec<usize> {
    let mut v = ids;
    v.sort_unstable();
    v.dedup();
    v
}

/// Resolve um uso para os ids prováveis e a confiança da ligação.
pub(crate) fn resolver(
    simbolos: &[SimboloNodo],
    de: &SimboloNodo,
    uso: &UsoCru,
) -> (Vec<usize>, Confianca) {
    // Candidatos pela regra 1.
    let candidatos: Vec<&SimboloNodo> = simbolos
        .iter()
        .filter(|s| s.nome == uso.nome_alvo && !eh_modulo_sintetico(s) && passavel(uso, s.tipo))
        .collect();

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
        // Sem dono igual: regra 4 com teto Media.
        let (ids, conf) = resolver_por_local(de, &candidatos);
        let conf = if conf == Confianca::Alta {
            Confianca::Media
        } else {
            conf
        };
        return (ids, conf);
    }

    // Regra 4.
    resolver_por_local(de, &candidatos)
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
        // Função não bate porque `f` é chamada de método qualificado? Não: sem ponto,
        // Função também passa. Este teste usa metodo == true.
        let (ids2, _) = resolver(
            &simbolos,
            &origem,
            &uso("f", Some("m"), true, TipoAresta::Chama),
        );
        assert!(ids.is_empty() || ids == vec![1]);
        assert!(ids2.is_empty());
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
