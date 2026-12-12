//! F56.5: linha de base congelada antes de reescritas grandes (assimilador, /simplificar,
//! trilha D): testes e hashes antes, conferência do candidato depois.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusTeste {
    Passou,
    Falhou,
    Ignorado,
}

impl StatusTeste {
    /// Retorna o pior status entre `self` e `outro`.
    /// Ordem de gravidade: Falhou > Passou > Ignorado.
    fn pior(self, outro: Self) -> Self {
        match (self, outro) {
            (Self::Falhou, _) | (_, Self::Falhou) => Self::Falhou,
            (Self::Passou, _) | (_, Self::Passou) => Self::Passou,
            _ => Self::Ignorado,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinhaBase {
    /// caminho relativo → sha256 hex do conteúdo
    pub arquivos: BTreeMap<String, String>,
    /// nome do teste → status
    pub testes: BTreeMap<String, StatusTeste>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportQuebrado {
    pub arquivo_mantido: String,
    pub linha: u32,
    pub mensagem: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conferencia {
    pub barrado: bool,
    /// testes que passavam e agora falham
    pub quebrados: Vec<String>,
    /// testes que passavam e sumiram do candidato
    pub sumidos: Vec<String>,
    /// testes que falhavam e agora passam (informativo)
    pub consertados: Vec<String>,
    /// arquivos cujo hash mudou, novos ou apagados (ordenados)
    pub reescritos: Vec<String>,
    pub imports_quebrados: Vec<ImportQuebrado>,
    /// motivos em português, um por linha, vazio se não barrado
    pub motivos: Vec<String>,
}

/// Normaliza caminhos: troca `\` por `/` e remove `./` no início.
fn normalizar_caminho(caminho: &str) -> String {
    let mut s = caminho.replace('\\', "/");
    while s.starts_with("./") {
        s = s[2..].to_string();
    }
    s
}

/// Lê a saída de `cargo test`, `pytest -v`/`-rA` e `node --test` TAP.
/// Nome repetido: vale o pior (Falhou > Passou > Ignorado).
pub fn ler_testes(saida: &str) -> BTreeMap<String, StatusTeste> {
    let mut mapa = BTreeMap::new();

    let mut inserir = |nome: String, status: StatusTeste| {
        if nome.is_empty() {
            return;
        }
        mapa.entry(nome)
            .and_modify(|atual: &mut StatusTeste| *atual = atual.pior(status))
            .or_insert(status);
    };

    for linha in saida.lines() {
        let linha = linha.trim();

        // Formato cargo test: "test caminho::nome ... ok"
        // Também cobre "ignored" e "ignored, motivo"
        if let Some(resto) = linha.strip_prefix("test ") {
            if let Some(pos) = resto.find(" ... ") {
                let nome = resto[..pos].trim().to_string();
                let status_str = resto[pos + 5..].trim();
                let status = if status_str == "ok" {
                    StatusTeste::Passou
                } else if status_str.starts_with("FAILED") {
                    StatusTeste::Falhou
                } else if status_str.starts_with("ignored") {
                    StatusTeste::Ignorado
                } else {
                    continue;
                };
                inserir(nome, status);
                continue;
            }
        }

        // Formato pytest: "arquivo.py::nome PASSED" ou "FAILED arquivo.py::nome - assert"
        let partes: Vec<&str> = linha.split_whitespace().collect();
        if partes.len() >= 2 {
            if partes[0] == "PASSED" && partes[1].contains("::") {
                inserir(partes[1].to_string(), StatusTeste::Passou);
                continue;
            }
            if partes[0] == "FAILED" && partes[1].contains("::") {
                inserir(partes[1].to_string(), StatusTeste::Falhou);
                continue;
            }
            if partes[0] == "SKIPPED" && partes[1].contains("::") {
                inserir(partes[1].to_string(), StatusTeste::Ignorado);
                continue;
            }
            if partes[0] == "ERROR" && partes[1].contains("::") {
                inserir(partes[1].to_string(), StatusTeste::Falhou);
                continue;
            }
            if partes[1] == "PASSED" && partes[0].contains("::") {
                inserir(partes[0].to_string(), StatusTeste::Passou);
                continue;
            }
            if partes[1] == "FAILED" && partes[0].contains("::") {
                inserir(partes[0].to_string(), StatusTeste::Falhou);
                continue;
            }
            if partes[1] == "SKIPPED" && partes[0].contains("::") {
                inserir(partes[0].to_string(), StatusTeste::Ignorado);
                continue;
            }
            if partes[1] == "ERROR" && partes[0].contains("::") {
                inserir(partes[0].to_string(), StatusTeste::Falhou);
                continue;
            }
        }

        // Formato node TAP: "ok 1 - nome", "not ok 2 - nome", com possível "# SKIP"
        if let Some(resto) = linha.strip_prefix("ok ") {
            let sem_numero = resto.trim_start_matches(|c: char| c.is_ascii_digit());
            if let Some(nome) = sem_numero.strip_prefix(" - ") {
                if nome.contains("# SKIP") {
                    let nome_limpo = nome
                        .find('#')
                        .map(|i| nome[..i].trim())
                        .unwrap_or(nome)
                        .to_string();
                    inserir(nome_limpo, StatusTeste::Ignorado);
                } else {
                    inserir(nome.trim().to_string(), StatusTeste::Passou);
                }
            }
            continue;
        }
        if let Some(resto) = linha.strip_prefix("not ok ") {
            let sem_numero = resto.trim_start_matches(|c: char| c.is_ascii_digit());
            if let Some(nome) = sem_numero.strip_prefix(" - ") {
                if nome.contains("# SKIP") {
                    let nome_limpo = nome
                        .find('#')
                        .map(|i| nome[..i].trim())
                        .unwrap_or(nome)
                        .to_string();
                    inserir(nome_limpo, StatusTeste::Ignorado);
                } else {
                    inserir(nome.trim().to_string(), StatusTeste::Falhou);
                }
            }
            continue;
        }
    }

    mapa
}

/// Calcula o sha256 hex dos bytes fornecidos.
pub fn hash(conteudo: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(conteudo);
    let resultado = hasher.finalize();
    resultado
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
}

/// Monta a linha de base a partir de (caminho, conteúdo) e da saída dos testes.
pub fn congelar(arquivos: &[(String, Vec<u8>)], saida_testes: &str) -> LinhaBase {
    let mut map_arquivos = BTreeMap::new();
    for (caminho, conteudo) in arquivos {
        let caminho_norm = normalizar_caminho(caminho);
        map_arquivos.insert(caminho_norm, hash(conteudo));
    }
    LinhaBase {
        arquivos: map_arquivos,
        testes: ler_testes(saida_testes),
    }
}

/// Analisa a saída do compilador/interpretador para encontrar imports quebrados.
fn analisar_imports_quebrados(
    saida_compilador: &str,
    reescritos: &[String],
) -> Vec<ImportQuebrado> {
    let mut resultados = Vec::new();
    let linhas: Vec<&str> = saida_compilador.lines().collect();

    let codigos_rust = ["E0432", "E0433", "E0412", "E0425", "E0422", "E0603"];

    let mut i = 0;
    while i < linhas.len() {
        let linha = linhas[i];

        // Formato rustc: error[E0XXX]: mensagem
        if linha.starts_with("error[") {
            if let Some(fim_codigo) = linha.find(']') {
                let codigo = &linha[6..fim_codigo];
                if codigos_rust.contains(&codigo) {
                    let mensagem = linha.to_string();
                    // Procura a linha de seta nas próximas linhas
                    for j in (i + 1)..linhas.len().min(i + 10) {
                        let linha_seta = linhas[j].trim();
                        if let Some(caminho_linha) = linha_seta.strip_prefix("--> ") {
                            let partes: Vec<&str> = caminho_linha.split(':').collect();
                            if partes.len() >= 2 {
                                let caminho = normalizar_caminho(partes[0]);
                                if let Ok(num_linha) = partes[1].parse::<u32>() {
                                    if !reescritos.contains(&caminho) {
                                        resultados.push(ImportQuebrado {
                                            arquivo_mantido: caminho,
                                            linha: num_linha,
                                            mensagem,
                                        });
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }

        // Formato Python: File "caminho", line N
        if linha.starts_with("File \"") || linha.trim_start().starts_with("File \"") {
            let linha_trim = linha.trim_start();
            if let Some(resto) = linha_trim.strip_prefix("File \"") {
                if let Some(pos_aspas) = resto.find('"') {
                    let caminho_raw = &resto[..pos_aspas];
                    let depois = &resto[pos_aspas + 1..];
                    if let Some(resto_linha) = depois.trim_start().strip_prefix(", line ") {
                        let num_str: String = resto_linha
                            .chars()
                            .take_while(|c| c.is_ascii_digit())
                            .collect();
                        if let Ok(num_linha) = num_str.parse::<u32>() {
                            // Procura ImportError ou ModuleNotFoundError nas próximas linhas
                            for k in (i + 1)..linhas.len().min(i + 10) {
                                let prox = linhas[k].trim();
                                if prox.starts_with("ImportError:")
                                    || prox.starts_with("ModuleNotFoundError:")
                                {
                                    let caminho = normalizar_caminho(caminho_raw);
                                    if !reescritos.contains(&caminho) {
                                        resultados.push(ImportQuebrado {
                                            arquivo_mantido: caminho,
                                            linha: num_linha,
                                            mensagem: prox.to_string(),
                                        });
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        i += 1;
    }

    resultados
}

/// Confere o candidato contra a linha de base congelada.
pub fn conferir(
    base: &LinhaBase,
    depois_arquivos: &[(String, Vec<u8>)],
    saida_testes_depois: &str,
    saida_compilador: &str,
) -> Conferencia {
    let testes_depois = ler_testes(saida_testes_depois);

    let mut hashes_depois = BTreeMap::new();
    for (caminho, conteudo) in depois_arquivos {
        hashes_depois.insert(normalizar_caminho(caminho), hash(conteudo));
    }

    // Descobrir arquivos reescritos (hash mudou, novo ou apagado)
    let mut reescritos = Vec::new();
    for (caminho, hash_base) in &base.arquivos {
        match hashes_depois.get(caminho) {
            Some(hash_dep) if hash_dep == hash_base => {}
            _ => reescritos.push(caminho.clone()),
        }
    }
    for caminho in hashes_depois.keys() {
        if !base.arquivos.contains_key(caminho) {
            reescritos.push(caminho.clone());
        }
    }
    reescritos.sort();
    reescritos.dedup();

    // Comparar testes
    let mut quebrados = Vec::new();
    let mut sumidos = Vec::new();
    let mut consertados = Vec::new();

    for (nome, status_base) in &base.testes {
        match testes_depois.get(nome) {
            Some(status_dep) => {
                if *status_base == StatusTeste::Passou && *status_dep == StatusTeste::Falhou {
                    quebrados.push(nome.clone());
                }
                if *status_base != StatusTeste::Passou && *status_dep == StatusTeste::Passou {
                    consertados.push(nome.clone());
                }
            }
            None => {
                if *status_base == StatusTeste::Passou {
                    sumidos.push(nome.clone());
                }
            }
        }
    }

    quebrados.sort();
    sumidos.sort();
    consertados.sort();

    let imports_quebrados = analisar_imports_quebrados(saida_compilador, &reescritos);

    let barrado = !quebrados.is_empty() || !sumidos.is_empty() || !imports_quebrados.is_empty();

    let mut motivos = Vec::new();
    if barrado {
        for t in &quebrados {
            motivos.push(format!("teste que passava agora falha: {}", t));
        }
        for t in &sumidos {
            motivos.push(format!("teste que passava sumiu: {}", t));
        }
        for imp in &imports_quebrados {
            motivos.push(format!(
                "import quebrado entre mantido e reescrito: {}:{} — {}",
                imp.arquivo_mantido, imp.linha, imp.mensagem
            ));
        }
    }

    Conferencia {
        barrado,
        quebrados,
        sumidos,
        consertados,
        reescritos,
        imports_quebrados,
        motivos,
    }
}

/// Devolve os arquivos com `limite` ou mais falhas seguidas no fim do histórico.
pub fn sugerir_manter(historico: &[(String, bool)], limite: usize) -> Vec<String> {
    let mut falhas_seguidas: BTreeMap<String, usize> = BTreeMap::new();

    for (arquivo, passou) in historico {
        if *passou {
            falhas_seguidas.insert(arquivo.clone(), 0);
        } else {
            let contagem = falhas_seguidas.entry(arquivo.clone()).or_insert(0);
            *contagem += 1;
        }
    }

    let mut resultado: Vec<String> = falhas_seguidas
        .into_iter()
        .filter(|(_, contagem)| *contagem >= limite)
        .map(|(arquivo, _)| arquivo)
        .collect();

    resultado.sort();
    resultado.dedup();
    resultado
}

/// Resumo de uma linha para log/PR.
pub fn resumo(c: &Conferencia) -> String {
    let arquivos = c.reescritos.len();
    if c.barrado {
        format!(
            "candidato barrado ({arquivos} arquivo(s) reescrito(s)): {}",
            c.motivos.join("; ")
        )
    } else {
        format!(
            "candidato aprovado: {arquivos} arquivo(s) reescrito(s), nenhum teste que passava quebrou{}",
            if c.consertados.is_empty() {
                String::new()
            } else {
                format!(", {} consertado(s)", c.consertados.len())
            }
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teste_ler_testes_multiplos_formatos() {
        let saida = "\
running 4 tests
test a::b ... ok
test c ... FAILED
test d ... ignored, precisa de rede
test e::f ... ok

======================== pytest ========================
tests/t.py::test_x PASSED
FAILED tests/t.py::test_y - assert 1 == 2
tests/t.py::test_z SKIPPED

TAP version 13
ok 1 - soma basica
not ok 2 - subtracao falha
ok 3 - pulado # SKIP sem motivo";

        let testes = ler_testes(saida);

        assert_eq!(testes.get("a::b"), Some(&StatusTeste::Passou));
        assert_eq!(testes.get("c"), Some(&StatusTeste::Falhou));
        assert_eq!(testes.get("d"), Some(&StatusTeste::Ignorado));
        assert_eq!(testes.get("e::f"), Some(&StatusTeste::Passou));
        assert_eq!(testes.get("tests/t.py::test_x"), Some(&StatusTeste::Passou));
        assert_eq!(testes.get("tests/t.py::test_y"), Some(&StatusTeste::Falhou));
        assert_eq!(
            testes.get("tests/t.py::test_z"),
            Some(&StatusTeste::Ignorado)
        );
        assert_eq!(testes.get("soma basica"), Some(&StatusTeste::Passou));
        assert_eq!(testes.get("subtracao falha"), Some(&StatusTeste::Falhou));
        assert_eq!(testes.get("pulado"), Some(&StatusTeste::Ignorado));
    }

    #[test]
    fn teste_reescrita_mantem_comportamento() {
        let saida_testes = "test modulo::teste_um ... ok\ntest modulo::teste_dois ... ok\n";
        let base = congelar(
            &[
                ("src/lib.rs".to_string(), b"fn original() {}".to_vec()),
                ("src/outro.rs".to_string(), b"fn outro() {}".to_vec()),
            ],
            saida_testes,
        );

        let depois = vec![
            ("src/lib.rs".to_string(), b"fn reescrito() {}".to_vec()),
            ("src/outro.rs".to_string(), b"fn outro() {}".to_vec()),
        ];

        let conf = conferir(&base, &depois, saida_testes, "");

        assert!(!conf.barrado);
        assert!(conf.quebrados.is_empty());
        assert!(conf.sumidos.is_empty());
        assert_eq!(conf.reescritos, vec!["src/lib.rs".to_string()]);
        assert!(conf.motivos.is_empty());
    }

    #[test]
    fn teste_passava_agora_falha() {
        let saida_antes = "test modulo::critico ... ok\n";
        let base = congelar(
            &[("src/lib.rs".to_string(), b"conteudo".to_vec())],
            saida_antes,
        );

        let saida_depois = "test modulo::critico ... FAILED\n";
        let depois = vec![("src/lib.rs".to_string(), b"novo conteudo".to_vec())];

        let conf = conferir(&base, &depois, saida_depois, "");

        assert!(conf.barrado);
        assert_eq!(conf.quebrados, vec!["modulo::critico".to_string()]);
        assert!(conf.motivos.iter().any(|m| m.contains("modulo::critico")));
    }

    #[test]
    fn teste_passava_e_sumiu() {
        let saida_antes = "test modulo::existente ... ok\n";
        let base = congelar(
            &[("src/lib.rs".to_string(), b"conteudo".to_vec())],
            saida_antes,
        );

        let saida_depois = "";
        let depois = vec![("src/lib.rs".to_string(), b"novo conteudo".to_vec())];

        let conf = conferir(&base, &depois, saida_depois, "");

        assert!(conf.barrado);
        assert_eq!(conf.sumidos, vec!["modulo::existente".to_string()]);
        assert!(conf.motivos.iter().any(|m| m.contains("sumiu")));
    }

    #[test]
    fn teste_falhava_agora_passa() {
        let saida_antes = "test modulo::bug ... FAILED\n";
        let base = congelar(
            &[("src/lib.rs".to_string(), b"conteudo".to_vec())],
            saida_antes,
        );

        let saida_depois = "test modulo::bug ... ok\n";
        let depois = vec![("src/lib.rs".to_string(), b"corrigido".to_vec())];

        let conf = conferir(&base, &depois, saida_depois, "");

        assert!(!conf.barrado);
        assert_eq!(conf.consertados, vec!["modulo::bug".to_string()]);
        assert!(conf.quebrados.is_empty());
        assert!(conf.sumidos.is_empty());
    }

    #[test]
    fn teste_import_rustc_em_arquivo_mantido() {
        let saida_antes = "test algo ... ok\n";
        let base = congelar(
            &[
                (
                    "crates/x/src/mantido.rs".to_string(),
                    b"use novo::X;".to_vec(),
                ),
                (
                    "crates/x/src/novo.rs".to_string(),
                    b"pub struct X;".to_vec(),
                ),
            ],
            saida_antes,
        );

        let depois = vec![
            (
                "crates/x/src/mantido.rs".to_string(),
                b"use novo::X;".to_vec(),
            ),
            (
                "crates/x/src/novo.rs".to_string(),
                b"// reescrito vazio".to_vec(),
            ),
        ];

        let saida_compilador = "\
error[E0432]: unresolved import `novo::X`
  --> crates/x/src/mantido.rs:3:5
   |
3  | use novo::X;
   |     ^^^^^^^ no `X` in `novo`";

        let conf = conferir(&base, &depois, saida_antes, saida_compilador);

        assert!(conf.barrado);
        assert_eq!(conf.imports_quebrados.len(), 1);
        assert_eq!(
            conf.imports_quebrados[0].arquivo_mantido,
            "crates/x/src/mantido.rs"
        );
        assert_eq!(conf.imports_quebrados[0].linha, 3);
        assert!(conf.imports_quebrados[0].mensagem.contains("E0432"));
    }

    #[test]
    fn teste_import_rustc_em_arquivo_reescrito_nao_conta() {
        let saida_antes = "test algo ... ok\n";
        let base = congelar(
            &[
                ("crates/x/src/mantido.rs".to_string(), b"ok".to_vec()),
                (
                    "crates/x/src/reescrito.rs".to_string(),
                    b"use algo;".to_vec(),
                ),
            ],
            saida_antes,
        );

        let depois = vec![
            ("crates/x/src/mantido.rs".to_string(), b"ok".to_vec()),
            (
                "crates/x/src/reescrito.rs".to_string(),
                b"use outra_coisa;".to_vec(),
            ),
        ];

        let saida_compilador = "\
error[E0432]: unresolved import `algo`
  --> crates/x/src/reescrito.rs:1:5
   |
1  | use algo;
   |     ^^^^";

        let conf = conferir(&base, &depois, saida_antes, saida_compilador);

        // O erro está no arquivo reescrito, então não conta como import quebrado
        assert!(conf.imports_quebrados.is_empty());
    }

    #[test]
    fn teste_traceback_python_import_error() {
        let saida_antes = "tests/t.py::test_x PASSED\n";
        let base = congelar(
            &[
                ("app/mantido.py".to_string(), b"from novo import X".to_vec()),
                ("app/novo.py".to_string(), b"class X: pass".to_vec()),
            ],
            saida_antes,
        );

        let depois = vec![
            ("app/mantido.py".to_string(), b"from novo import X".to_vec()),
            ("app/novo.py".to_string(), b"# reescrito".to_vec()),
        ];

        let saida_compilador = "\
Traceback (most recent call last):
  File \"app/mantido.py\", line 2
    from novo import X
ImportError: cannot import name 'X' from 'novo'";

        let conf = conferir(&base, &depois, saida_antes, saida_compilador);

        assert!(conf.barrado);
        assert_eq!(conf.imports_quebrados.len(), 1);
        assert_eq!(conf.imports_quebrados[0].arquivo_mantido, "app/mantido.py");
        assert_eq!(conf.imports_quebrados[0].linha, 2);
        assert!(conf.imports_quebrados[0].mensagem.contains("ImportError"));
    }

    #[test]
    fn teste_sugerir_manter() {
        let historico = vec![
            ("a".to_string(), false),
            ("a".to_string(), false),
            ("b".to_string(), false),
            ("b".to_string(), true),
            ("c".to_string(), false),
        ];

        let resultado = sugerir_manter(&historico, 2);

        // "a" tem 2 falhas seguidas no fim, "b" zerou ao passar, "c" só tem 1
        assert_eq!(resultado, vec!["a".to_string()]);
    }
}
