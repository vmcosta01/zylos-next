//! 63.12, ponta de entrada: as falhas com prova de uma execução terminada.
//!
//! Cada programa que saiu com erro ou teste que ficou vermelho deixa a prova no passo
//! (`falha_comando`, ver `zylos_agente::saida_comando::prova`). Daqui sai uma [`Ocorrencia`] por
//! causa: a linha do erro, o artefato e o primeiro arquivo citado que existe na pasta onde a
//! execução trabalhou. O arquivo é conferido agora porque a pasta pode ser descartável. O
//! porquê fica vazio e é escrito depois ([`crate::regras_vigor::explicar`]).
//!
//! Falha sem programa (limite, provedor fora do ar) também sai, sem artefato: não vira regra,
//! mas aparece na contagem do que foi descartado.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;
use zylos_agente::{EstadoExecucao, Execucao, Passo, TipoPasso};
use zylos_egress::varredura::{mascarar, Segredos};

use crate::regras_com_prova::{arquivo_existe, causa_normalizada, Artefato, Ocorrencia};

const MAX_OCORRENCIAS: usize = 5;
const MAX_CANDIDATOS: usize = 200;
const MAX_CAUSA: usize = 200;

/// As falhas da execução, uma por causa. `raiz` é a pasta onde ela trabalhou.
pub fn extrair(e: &Execucao, raiz: Option<&Path>) -> Vec<Ocorrencia> {
    let mut achadas: Vec<Ocorrencia> = Vec::new();
    for passo in e.passos.iter().filter(|p| p.tipo == TipoPasso::Ferramenta) {
        let falha = &passo.detalhe["falha_comando"];
        if !falha.is_object() {
            continue;
        }
        let nova = montar(e, passo, falha, raiz);
        let causa = causa_normalizada(&nova.causa);
        // A mesma falha tentada várias vezes na mesma execução conta uma vez.
        match achadas
            .iter_mut()
            .find(|o| causa_normalizada(&o.causa) == causa)
        {
            Some(o) if !o.arquivo_conferido && nova.arquivo_conferido => *o = nova,
            Some(_) => {}
            None => achadas.push(nova),
        }
    }
    if achadas.is_empty() && e.estado == EstadoExecucao::Falhou {
        let erro = e.erro.as_deref().and_then(|t| t.lines().next());
        if let Some(erro) = erro.map(str::trim).filter(|t| !t.is_empty()) {
            achadas.push(ocorrencia(e, erro, Artefato::Nenhum, e.atualizada_em));
        }
    }
    achadas.truncate(MAX_OCORRENCIAS);
    achadas
}

fn ocorrencia(
    e: &Execucao,
    causa: &str,
    artefato: Artefato,
    quando: chrono::DateTime<chrono::Utc>,
) -> Ocorrencia {
    // Mascara antes de cortar: chave partida ao meio não seria reconhecida.
    let causa = mascarar(causa, &Segredos::novo()).0;
    Ocorrencia {
        quando,
        origem: e.bot.clone(),
        causa: causa.chars().take(MAX_CAUSA).collect(),
        porque: String::new(),
        artefato,
        arquivo: None,
        execucao: Some(e.id.clone()),
        arquivo_conferido: false,
    }
}

fn montar(e: &Execucao, passo: &Passo, falha: &Value, raiz: Option<&Path>) -> Ocorrencia {
    let ferramenta = passo.detalhe["nome"].as_str().unwrap_or("comando");
    let codigo = falha["codigo"].as_i64();
    let trecho = falha["trecho"].as_str().unwrap_or("");
    let artefato = artefato(
        trecho,
        falha["testes"].as_bool().unwrap_or(false),
        codigo,
        ferramenta,
    );
    let causa = causa(trecho).unwrap_or_else(|| match codigo {
        Some(c) => format!("{ferramenta} saiu com o código {c}"),
        None => format!("{ferramenta} falhou"),
    });
    let mut o = ocorrencia(e, &causa, artefato, passo.fim.unwrap_or(passo.inicio));
    o.arquivo = raiz.and_then(|r| buscar_arquivo(&passo.detalhe["argumentos"], trecho, r));
    o.arquivo_conferido = o.arquivo.is_some();
    o
}

fn artefato(trecho: &str, testes: bool, codigo: Option<i64>, ferramenta: &str) -> Artefato {
    if let Some(nome) = nome_teste(trecho) {
        return Artefato::TesteVermelho { nome };
    }
    if testes {
        return Artefato::TesteVermelho {
            nome: ferramenta.to_string(),
        };
    }
    // O Windows devolve códigos sem sinal de 32 bits: o corte guarda os mesmos bits.
    match codigo.map(|c| c as i32) {
        Some(codigo) if codigo != 0 => Artefato::SaidaNaoZero { codigo },
        _ => Artefato::Nenhum,
    }
}

/// O primeiro teste vermelho nomeado na saída (cargo, pytest, jest/vitest).
fn nome_teste(trecho: &str) -> Option<String> {
    trecho.lines().map(str::trim).find_map(|linha| {
        let nome = linha
            .strip_prefix("test ")
            .and_then(|r| r.strip_suffix("... FAILED"))
            .or_else(|| {
                let r = linha.strip_prefix("FAILED ")?;
                let r = r.split_once(" - ").map_or(r, |(nome, _)| nome);
                r.contains("::").then_some(r)
            })
            .or_else(|| linha.strip_prefix("✕ "))
            .or_else(|| linha.strip_prefix("× "))?
            .trim();
        (!nome.is_empty()).then(|| nome.to_string())
    })
}

/// A linha que diz o erro; `None` se a saída não tem nenhuma linha útil.
fn causa(trecho: &str) -> Option<String> {
    let linhas: Vec<&str> = trecho
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !eh_marcador(l))
        .collect();
    if let Some(l) = linhas.iter().rev().find(|l| erro_do_python(l)) {
        return Some(l.to_string());
    }
    if let Some(i) = linhas.iter().position(|l| eh_linha_de_erro(l)) {
        // No Rust, a mensagem do pânico vem na linha seguinte.
        let mensagem = linhas
            .get(i + 1)
            .filter(|_| linhas[i].contains("panicked at"));
        return Some(match mensagem {
            Some(m) => format!("{} {m}", linhas[i]),
            None => linhas[i].to_string(),
        });
    }
    linhas.last().map(|l| l.to_string())
}

/// `ValueError: ...`, `pacote.modulo.MeuException: ...`.
fn erro_do_python(linha: &str) -> bool {
    linha.split_once(':').is_some_and(|(tipo, _)| {
        (tipo.ends_with("Error") || tipo.ends_with("Exception"))
            && tipo != "Error"
            && tipo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    })
}

fn eh_marcador(texto: &str) -> bool {
    texto.starts_with("executor:")
        || texto.starts_with("código de saída:")
        || texto.starts_with("---")
}

fn eh_linha_de_erro(texto: &str) -> bool {
    // "FAILED" só em maiúsculas: "3 passed; 0 failed" não é erro.
    if texto.contains("FAILED") {
        return true;
    }
    let t = texto.to_lowercase();
    [
        "error[e",
        "error:",
        "erro:",
        "panicked at",
        "fatal:",
        "assertion",
        "not found",
    ]
    .iter()
    .any(|m| t.contains(m))
}

/// O primeiro arquivo citado, na saída e depois nos argumentos, que existe dentro de `raiz`.
fn buscar_arquivo(argumentos: &Value, trecho: &str, raiz: &Path) -> Option<String> {
    let mut textos = vec![trecho];
    for chave in ["caminho", "arquivo", "path"] {
        textos.extend(argumentos[chave].as_str());
    }
    textos_do_json(argumentos, &mut textos);
    let mut vistos = BTreeSet::new();
    textos
        .into_iter()
        .flat_map(candidatos)
        .filter_map(|c| normalizar(c, raiz))
        .filter(|c| vistos.insert(c.clone()))
        .take(MAX_CANDIDATOS)
        .find(|c| arquivo_existe(raiz, c))
}

fn textos_do_json<'a>(v: &'a Value, textos: &mut Vec<&'a str>) {
    match v {
        Value::String(t) => textos.push(t),
        Value::Object(o) => o.values().for_each(|v| textos_do_json(v, textos)),
        Value::Array(a) => a.iter().for_each(|v| textos_do_json(v, textos)),
        _ => {}
    }
}

/// Pedaços do texto com cara de caminho, sem pontuação nem `:linha:coluna` no fim.
fn candidatos(texto: &str) -> impl Iterator<Item = &str> {
    texto
        .split(|c: char| c.is_whitespace() || "\"'`()[]{}<>,;=".contains(c))
        .map(|p| {
            // `tests/x.py::nome` do pytest.
            let p = p.split("::").next().unwrap_or(p);
            sem_posicao(p)
        })
        .filter(|p| p.contains('.') || p.contains('/') || p.contains('\\'))
}

/// Tira a pontuação e o `:linha:coluna` do fim (mas não o `3` de `a.mp3`).
fn sem_posicao(p: &str) -> &str {
    let mut p = p.trim_end_matches(['.', ':', '!', '?']);
    while let Some((antes, n)) = p.rsplit_once(':') {
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        p = antes;
    }
    p
}

/// O caminho relativo à raiz, com `/`. O sandbox monta a pasta em `/work`.
fn normalizar(candidato: &str, raiz: &Path) -> Option<String> {
    let c = candidato.replace('\\', "/");
    let r = raiz.to_string_lossy().replace('\\', "/");
    // O Windows escreve a raiz canônica com `\\?\` na frente, e a saída dos programas não.
    let r = r.trim_start_matches("//?/").trim_end_matches('/');
    let dentro = c
        .get(..r.len())
        .filter(|inicio| {
            !r.is_empty() && (*inicio == r || (cfg!(windows) && inicio.eq_ignore_ascii_case(r)))
        })
        .and_then(|_| c[r.len()..].strip_prefix('/'));
    let c = dentro
        .or_else(|| c.strip_prefix("/work/"))
        .unwrap_or(&c)
        .trim_start_matches("./");
    (!c.is_empty() && !c.starts_with('/')).then(|| c.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_agente::PedidoExecucao;

    fn execucao() -> Execucao {
        Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    fn passo_com_falha(e: &mut Execucao, codigo: i64, testes: bool, trecho: &str) {
        let agora = chrono::Utc::now();
        e.passos.push(Passo {
            numero: e.passos.len() as u32 + 1,
            tipo: TipoPasso::Ferramenta,
            inicio: agora,
            fim: Some(agora),
            uso: None,
            custo_usd: None,
            detalhe: json!({
                "nome": "codigo.executar",
                "argumentos": {},
                "falha_comando": {"codigo": codigo, "testes": testes, "trecho": trecho},
            }),
        });
    }

    #[test]
    fn traceback_python_com_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a.py"), "").unwrap();
        let mut e = execucao();
        passo_com_falha(
            &mut e,
            1,
            false,
            "Traceback (most recent call last):\n  File \"/work/src/a.py\", line 3\nValueError: x",
        );
        let achadas = extrair(&e, Some(dir.path()));
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].causa, "ValueError: x");
        assert_eq!(achadas[0].arquivo.as_deref(), Some("src/a.py"));
        assert!(achadas[0].arquivo_conferido);
    }

    #[test]
    fn teste_do_cargo() {
        let mut e = execucao();
        passo_com_falha(
            &mut e,
            101,
            true,
            "test modulo::nome ... FAILED\nfailures:\n modulo::nome",
        );
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
        assert_eq!(
            achadas[0].artefato,
            Artefato::TesteVermelho {
                nome: "modulo::nome".into()
            }
        );
    }

    #[test]
    fn teste_do_pytest() {
        let mut e = execucao();
        passo_com_falha(
            &mut e,
            1,
            true,
            "FAILED tests/x.py::nome - AssertionError: quebrou",
        );
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
        assert_eq!(
            achadas[0].artefato,
            Artefato::TesteVermelho {
                nome: "tests/x.py::nome".into()
            }
        );
    }

    #[test]
    fn causa_ignora_contagem_e_junta_o_panico() {
        assert_eq!(
            causa("test result: ok. 3 passed; 0 failed\nerror[E0308]: mismatched types").as_deref(),
            Some("error[E0308]: mismatched types")
        );
        assert_eq!(
            causa("thread 'x' panicked at src/lib.rs:5:9:\nfaltou o campo").as_deref(),
            Some("thread 'x' panicked at src/lib.rs:5:9: faltou o campo")
        );
        assert_eq!(causa("executor: wasm\ncódigo de saída: 1"), None);
    }

    #[test]
    fn caminho_com_linha_e_raiz_absoluta_vira_relativo() {
        let raiz = Path::new("/casa/projeto");
        let achar = |t: &str| candidatos(t).filter_map(|c| normalizar(c, raiz)).next();
        assert_eq!(achar("em src/a.rs:12:5."), Some("src/a.rs".into()));
        assert_eq!(
            achar("em /casa/projeto/src/a.rs:3"),
            Some("src/a.rs".into())
        );
        assert_eq!(achar("em /casa/projeto2/a.rs"), None);
        assert_eq!(achar("em /work/b.py"), Some("b.py".into()));
        assert_eq!(achar("abrir som.mp3:"), Some("som.mp3".into()));
        // Windows: barra invertida, e a raiz canônica com `\\?\` que a saída não mostra.
        assert_eq!(
            achar(r#"File "scripts\soma.py", line 3"#),
            Some("scripts/soma.py".into())
        );
        let raiz = Path::new(r"\\?\C:\projeto");
        let achar = |t: &str| candidatos(t).filter_map(|c| normalizar(c, raiz)).next();
        assert_eq!(
            achar(r#"File "C:\projeto\scripts\soma.py", line 3"#),
            Some("scripts/soma.py".into())
        );
    }

    #[test]
    fn mesma_falha_tres_vezes_conta_uma() {
        let mut e = execucao();
        for _ in 0..3 {
            passo_com_falha(&mut e, 1, false, "error: algo quebrou");
        }
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
    }

    #[test]
    fn codigo_zero_nunca_vira_saida_nao_zero() {
        let mut e = execucao();
        passo_com_falha(&mut e, 0, false, "tudo certo");
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].artefato, Artefato::Nenhum);
    }

    #[test]
    fn arquivo_fora_da_raiz_nao_conta() {
        let dir = tempfile::tempdir().unwrap();
        let mut e = execucao();
        passo_com_falha(&mut e, 1, false, "error: ../x.rs:1:1\nerror: /etc/passwd");
        let achadas = extrair(&e, Some(dir.path()));
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].arquivo, None);
        assert!(!achadas[0].arquivo_conferido);
    }

    #[test]
    fn execucao_falha_sem_comando() {
        let mut e = execucao();
        e.erro = Some("falhou feio\nsegunda linha".into());
        e.estado = EstadoExecucao::Falhou;
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].artefato, Artefato::Nenhum);
        assert_eq!(achadas[0].causa, "falhou feio");
    }

    #[test]
    fn segredo_mascarado_na_causa() {
        let mut e = execucao();
        passo_com_falha(
            &mut e,
            1,
            false,
            "error: chave sk-ant-api03-abcdefghijklmnopqrstuvwxyz vazou",
        );
        let achadas = extrair(&e, None);
        assert_eq!(achadas.len(), 1);
        assert!(!achadas[0]
            .causa
            .contains("sk-ant-api03-abcdefghijklmnopqrstuvwxyz"));
    }
}
