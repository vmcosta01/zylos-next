//! `cargo xtask estado` (F39.90 + F39.36): confere `docs/estado.toml` contra o
//! repositório — caminhos, provas, marcadores `SIMULADO:` e rascunhos em produção.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

/// Como o TRACKRECORD marca cada item.
const SINAIS: [&str; 5] = ["✅", "🟡", "⬜", "🔵", "❌"];

#[derive(Debug, Deserialize)]
struct Estado {
    #[serde(default)]
    area: Vec<Area>,
}

#[derive(Debug, Deserialize)]
struct Area {
    nome: String,
    estado: String,
    #[serde(default)]
    fase: Option<String>,
    #[serde(default)]
    codigo: Vec<String>,
    #[serde(default)]
    provas: Vec<String>,
}

/// Confere o estado do repositório em `raiz` e devolve uma mensagem por problema.
///
/// Não imprime nada: quem chama decide o que fazer com a lista.
pub fn conferir(raiz: &Path) -> Result<Vec<String>> {
    let caminho = raiz.join("docs/estado.toml");
    let texto =
        std::fs::read_to_string(&caminho).with_context(|| format!("ler {}", caminho.display()))?;
    let estado: Estado =
        toml::from_str(&texto).with_context(|| format!("ler {}", caminho.display()))?;

    let mut problemas = Vec::new();
    for area in &estado.area {
        conferir_area(raiz, area, &mut problemas);
    }
    Ok(problemas)
}

fn conferir_area(raiz: &Path, area: &Area, problemas: &mut Vec<String>) {
    if area.estado == "adiado" {
        conferir_fase(raiz, area, problemas);
        return;
    }
    if !matches!(area.estado.as_str(), "estavel" | "beta" | "experimental") {
        problemas.push(format!(
            "área {}: estado desconhecido: {}",
            area.nome, area.estado
        ));
        return;
    }
    conferir_fase(raiz, area, problemas);
    for caminho in &area.codigo {
        if !raiz.join(caminho).exists() {
            problemas.push(format!("área {}: caminho não existe: {caminho}", area.nome));
        }
    }
    if (area.estado == "estavel" || area.estado == "beta") && area.provas.is_empty() {
        problemas.push(format!(
            "área {}: {} exige ao menos uma prova",
            area.nome, area.estado
        ));
    }
    for prova in &area.provas {
        conferir_prova(raiz, area, prova, problemas);
    }
    if area.estado == "estavel" {
        conferir_estavel(raiz, area, problemas);
    }
}

fn conferir_prova(raiz: &Path, area: &Area, prova: &str, problemas: &mut Vec<String>) {
    let Some((arquivo, nome)) = prova.rsplit_once("::") else {
        problemas.push(format!(
            "área {}: prova sem formato arquivo::nome: {prova}",
            area.nome
        ));
        return;
    };
    let caminho = raiz.join(arquivo);
    let Ok(texto) = std::fs::read_to_string(&caminho) else {
        problemas.push(format!(
            "área {}: prova em arquivo inexistente: {prova}",
            area.nome
        ));
        return;
    };
    if !tem_teste(&texto, nome) {
        problemas.push(format!(
            "área {}: prova {prova} sem `fn {nome}` com #[test] antes",
            area.nome
        ));
    }
}

/// Procura `fn nome` precedida, sem linha de código no meio, por `#[test]`,
/// `#[tokio::test...]` ou `proptest!`.
fn tem_teste(texto: &str, nome: &str) -> bool {
    let alvo = format!("fn {nome}(");
    let (mut viu_atributo, mut ignorado) = (false, false);
    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.starts_with("#[test]") || linha.starts_with("#[tokio::test") {
            viu_atributo = true;
            continue;
        }
        if linha.starts_with("#[ignore") {
            ignorado = true;
            continue;
        }
        if linha.starts_with("proptest!") {
            viu_atributo = true;
            continue;
        }
        if linha.contains(&alvo) {
            return viu_atributo && !ignorado;
        }
        if !linha.is_empty() && !linha.starts_with("//") && !linha.starts_with("#[") {
            (viu_atributo, ignorado) = (false, false);
        }
    }
    false
}

fn conferir_estavel(raiz: &Path, area: &Area, problemas: &mut Vec<String>) {
    let permitidos = ler_permitidos(raiz);
    for caminho in &area.codigo {
        let Ok(texto) = std::fs::read_to_string(raiz.join(caminho)) else {
            continue;
        };
        for (indice, linha) in texto.lines().enumerate() {
            if linha.contains("// SIMULADO:") {
                problemas.push(format!(
                    "{}:{}: área {} estavel com // SIMULADO:",
                    caminho,
                    indice + 1,
                    area.nome
                ));
            }
        }
        if let Some(perm) = permitidos
            .get(caminho.as_str())
            .filter(|p| *p != "permanente")
        {
            problemas.push(format!(
                "{caminho}: área {} estavel com simulação não permanente em \
                 scripts/simulados_permitidos.txt: {perm}",
                area.nome
            ));
        }
    }
}

fn ler_permitidos(raiz: &Path) -> std::collections::BTreeMap<String, String> {
    let mut mapa = std::collections::BTreeMap::new();
    let Ok(texto) = std::fs::read_to_string(raiz.join("scripts/simulados_permitidos.txt")) else {
        return mapa;
    };
    for linha in texto.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let colunas: Vec<&str> = linha.split_whitespace().collect();
        if colunas.len() >= 2 {
            mapa.insert(
                colunas[0].to_string(),
                colunas.last().unwrap_or(&"").to_string(),
            );
        }
    }
    mapa
}

/// A nota envelhece quando a fase citada anda: área adiada não pode ter item pronto, e
/// área beta ou experimental não pode apontar para uma fase já toda pronta.
fn conferir_fase(raiz: &Path, area: &Area, problemas: &mut Vec<String>) {
    let Some(fase) = &area.fase else {
        return;
    };
    let Ok(texto) = std::fs::read_to_string(raiz.join("docs/TRACKRECORD.md")) else {
        return;
    };
    // `F29` é a fase inteira; `29.G3` é um item só.
    let da_fase = |item: &str| match fase.strip_prefix('F') {
        Some(numero) => item
            .strip_prefix(numero)
            .is_some_and(|r| r.starts_with('.')),
        None => item == fase.as_str(),
    };
    let (mut prontos, mut total) = (0usize, 0usize);
    for linha in texto.lines() {
        let colunas: Vec<&str> = linha.split('|').map(str::trim).collect();
        if !colunas.get(1).is_some_and(|item| da_fase(item)) {
            continue;
        }
        // A coluna do estado muda de lugar entre as tabelas: vale a célula que é só o sinal.
        let Some(sinal) = colunas.iter().find(|c| SINAIS.contains(c)) else {
            continue;
        };
        total += 1;
        if *sinal == "✅" {
            prontos += 1;
        }
    }
    if area.estado == "adiado" && prontos > 0 {
        problemas.push(format!(
            "área {}: a fase {fase} tem {prontos} itens prontos: a área não está adiada",
            area.nome
        ));
    } else if area.estado != "adiado" && total > 0 && prontos == total {
        problemas.push(format!(
            "área {}: a fase {fase} está toda pronta: reveja o estado e a nota, ou cite a fase \
             que falta",
            area.nome
        ));
    }
}

fn eh_rascunho(nome: &str) -> bool {
    ["SIMULADO", "simulado_", "PLACEHOLDER_", "placeholder_"]
        .iter()
        .any(|p| nome.starts_with(p))
}

/// Procura definições de rascunho em `apps/*/src` e `crates/*/src` e exige que
/// nenhum seja usado fora de `#[cfg(test)]` e fora de comentário.
pub fn conferir_rascunhos(raiz: &Path) -> Result<Vec<String>> {
    let mut problemas = Vec::new();
    let mut arquivos = Vec::new();
    for grupo in ["apps", "crates"] {
        for pasta in std::fs::read_dir(raiz.join(grupo))
            .into_iter()
            .flatten()
            .flatten()
        {
            coletar_rs(&pasta.path().join("src"), &mut arquivos);
        }
    }
    let mut definicoes: Vec<(String, String)> = Vec::new();
    for caminho in &arquivos {
        let Ok(texto) = std::fs::read_to_string(caminho) else {
            continue;
        };
        for linha in texto.lines() {
            if let Some(nome) = definicao_rascunho(linha) {
                definicoes.push((nome, caminho.display().to_string()));
            }
        }
    }
    for (nome, origem) in &definicoes {
        for caminho in &arquivos {
            let Ok(texto) = std::fs::read_to_string(caminho) else {
                continue;
            };
            // O módulo de testes fecha o arquivo; `#[cfg(test)]` num item solto não.
            let mut em_teste = false;
            let mut anterior = "";
            for (indice, linha) in texto.lines().enumerate() {
                em_teste |= anterior == "#[cfg(test)]" && linha.starts_with("mod ");
                anterior = linha;
                if em_teste
                    || linha.trim_start().starts_with("//")
                    || definicao_rascunho(linha).as_deref() == Some(nome.as_str())
                {
                    continue;
                }
                if linha.contains(nome.as_str()) {
                    problemas.push(format!(
                        "{}:{}: usa o rascunho {nome} definido em {origem}",
                        caminho.display(),
                        indice + 1
                    ));
                }
            }
        }
    }
    Ok(problemas)
}

fn definicao_rascunho(linha: &str) -> Option<String> {
    let linha = linha.trim_start();
    let resto = linha
        .strip_prefix("pub ")
        .or_else(|| linha.strip_prefix("pub(crate) "))
        .unwrap_or(linha);
    for palavra in ["const ", "fn ", "struct ", "enum ", "type "] {
        if let Some(nome) = resto.strip_prefix(palavra) {
            let nome = nome
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()?
                .to_string();
            if eh_rascunho(&nome) {
                return Some(nome);
            }
        }
    }
    None
}

fn coletar_rs(diretorio: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(diretorio) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            coletar_rs(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            saida.push(caminho);
        }
    }
}

pub fn rodar(args: Vec<String>) -> Result<()> {
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let mut problemas = conferir(&raiz)?;
    problemas.extend(conferir_rascunhos(&raiz)?);
    if problemas.is_empty() {
        println!("estado do repositório confere");
        Ok(())
    } else {
        for p in &problemas {
            eprintln!("{p}");
        }
        bail!("{} problema(s) no estado do repositório", problemas.len())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn raiz_com(arquivos: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (caminho, conteudo) in arquivos {
            let destino = dir.path().join(caminho);
            fs::create_dir_all(destino.parent().unwrap()).unwrap();
            fs::write(destino, conteudo).unwrap();
        }
        dir
    }

    fn estado_basico() -> &'static str {
        r#"[[area]]
nome = "x"
estado = "estavel"
codigo = ["crates/x/src/lib.rs"]
provas = ["crates/x/tests/y.rs::meu_teste"]
"#
    }

    #[test]
    fn area_com_codigo_e_prova_confere() {
        let dir = raiz_com(&[
            ("docs/estado.toml", estado_basico()),
            ("crates/x/src/lib.rs", "pub fn f() {}\n"),
            ("crates/x/tests/y.rs", "#[test]\nfn meu_teste() {}\n"),
        ]);
        assert!(conferir(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn estavel_com_simulado_falha() {
        let dir = raiz_com(&[
            ("docs/estado.toml", estado_basico()),
            ("crates/x/src/lib.rs", "// SIMULADO: #1\npub fn f() {}\n"),
            ("crates/x/tests/y.rs", "#[test]\nfn meu_teste() {}\n"),
        ]);
        let problemas = conferir(dir.path()).unwrap();
        assert!(problemas.iter().any(|p| p.contains("SIMULADO")));
    }

    #[test]
    fn estavel_com_simulado_teste_nao_falha() {
        let dir = raiz_com(&[
            ("docs/estado.toml", estado_basico()),
            (
                "crates/x/src/lib.rs",
                "// SIMULADO(teste): #1\npub fn f() {}\n",
            ),
            ("crates/x/tests/y.rs", "#[test]\nfn meu_teste() {}\n"),
        ]);
        assert!(conferir(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn beta_sem_prova_falha() {
        let dir = raiz_com(&[
            (
                "docs/estado.toml",
                "[[area]]\nnome = \"x\"\nestado = \"beta\"\ncodigo = [\"crates/x/src/lib.rs\"]\nprovas = []\n",
            ),
            ("crates/x/src/lib.rs", "pub fn f() {}\n"),
        ]);
        let problemas = conferir(dir.path()).unwrap();
        assert!(problemas.iter().any(|p| p.contains("prova")));
    }

    #[test]
    fn prova_com_ignore_falha() {
        let dir = raiz_com(&[
            ("docs/estado.toml", estado_basico()),
            ("crates/x/src/lib.rs", "pub fn f() {}\n"),
            (
                "crates/x/tests/y.rs",
                "#[test]\nfn outro() {}\n#[test]\n#[ignore]\nfn meu_teste() {}\n",
            ),
        ]);
        let problemas = conferir(dir.path()).unwrap();
        assert!(problemas.iter().any(|p| p.contains("meu_teste")));
    }

    #[test]
    fn adiada_com_fase_pronta_falha() {
        let dir = raiz_com(&[
            (
                "docs/estado.toml",
                "[[area]]\nnome = \"x\"\nestado = \"adiado\"\nfase = \"F27\"\n",
            ),
            ("docs/TRACKRECORD.md", "| 27.8 | título | ✅ | ok |\n"),
        ]);
        let problemas = conferir(dir.path()).unwrap();
        assert!(problemas.iter().any(|p| p.contains("F27")));
    }

    #[test]
    fn beta_com_a_fase_toda_pronta_pede_revisao() {
        let estado = "[[area]]\nnome = \"x\"\nestado = \"beta\"\nfase = \"F27\"\n\
                      provas = [\"y.rs::t\"]\n";
        let prova = ("y.rs", "#[test]\nfn t() {}\n");
        let pronta = "| 27.1 | título | ✅ | #1 |\n";
        let falta = "| 27.2 | título | 🟡 | #2 |\n";
        let so_pronta = raiz_com(&[
            ("docs/estado.toml", estado),
            ("docs/TRACKRECORD.md", pronta),
            prova,
        ]);
        let problemas = conferir(so_pronta.path()).unwrap();
        assert!(
            problemas.iter().any(|p| p.contains("toda pronta")),
            "{problemas:?}"
        );
        let com_falta = raiz_com(&[
            ("docs/estado.toml", estado),
            ("docs/TRACKRECORD.md", &format!("{pronta}{falta}")),
            prova,
        ]);
        assert!(conferir(com_falta.path()).unwrap().is_empty());
    }

    #[test]
    fn o_repositorio_confere() {
        let raiz = crate::raiz();
        let mut problemas = conferir(&raiz).unwrap();
        problemas.extend(conferir_rascunhos(&raiz).unwrap());
        assert!(problemas.is_empty(), "{}", problemas.join("\n"));
    }

    #[test]
    fn rascunho_usado_em_producao_falha() {
        let dir = raiz_com(&[
            ("crates/x/src/lib.rs", "pub const SIMULADO_VALOR: u8 = 1;\n"),
            (
                "crates/x/src/main.rs",
                "fn main() { let _ = SIMULADO_VALOR; }\n",
            ),
        ]);
        let problemas = conferir_rascunhos(dir.path()).unwrap();
        assert!(problemas.iter().any(|p| p.contains("SIMULADO_VALOR")));
    }

    #[test]
    fn rascunho_so_em_teste_nao_falha() {
        let dir = raiz_com(&[
            (
                "crates/x/src/lib.rs",
                "pub const SIMULADO_VALOR: u8 = 1;\n#[cfg(test)]\nmod testes {\n    #[test]\n    fn usa() { let _ = super::SIMULADO_VALOR; }\n}\n",
            ),
        ]);
        assert!(conferir_rascunhos(dir.path()).unwrap().is_empty());
    }
}
