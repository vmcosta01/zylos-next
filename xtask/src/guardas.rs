//! `cargo xtask guardas [--rodar] [--so NOME] [--relatorio ARQ.md]`: mutação das guardas (F58.8).
//!
//! `guardas.toml` cataloga os pontos que bloqueiam ou elevam o risco de algo perigoso, cada um
//! com uma mutação que desliga a guarda. Sem `--rodar`, só confere o catálogo (cada trecho
//! `antes` existe uma vez só no arquivo; rápido, roda no CI de todo PR). Com `--rodar`, aplica
//! cada mutação, roda os testes do crate e classifica: pega (algum teste ficou vermelho), morta
//! (nenhum teste notou: a guarda não está protegida) ou inválida (a mutação não compila).
//! O arquivo original volta sempre, mesmo se o teste falhar no meio, e a volta é provada por
//! hash; uma cópia em `target/guardas-salvas` restaura numa próxima rodada se esta for
//! interrompida (63.16). Só conta como pega se ficar vermelho o teste que o catálogo diz em
//! `teste`; sem `teste`, a guarda precisa dizer em `redundante` qual checagem a cobre. O teste
//! também tem de aparecer como aprovado na rodada sem mutação: módulo atrás de um recurso do
//! cargo pede `recursos` no catálogo, senão o teste nem roda.
//! Roda no CI noturno.
//! É a skill `mordida-protocol` virando checagem.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

const ARQUIVO: &str = "guardas.toml";

#[derive(Debug, Deserialize)]
struct Catalogo {
    guarda: Vec<Guarda>,
}

#[derive(Debug, Deserialize)]
struct Guarda {
    nome: String,
    arquivo: String,
    antes: String,
    depois: String,
    porque: String,
    /// 63.16: o teste que tem de ficar vermelho com esta mutação. Vermelho em outro teste é
    /// "outra asserção". Só a guarda `redundante` pode ficar sem ele (278).
    #[serde(default)]
    teste: Option<String>,
    /// 63.16: a guarda é sombra de outra checagem (diz qual). A mutação ainda roda, mas
    /// passar verde vira "redundante" em vez de "morta" e não reprova a rodada.
    #[serde(default)]
    redundante: Option<String>,
    /// Recursos do cargo que ligam o módulo da guarda. Sem eles o teste nem é compilado, e a
    /// rodada verde não provaria nada.
    #[serde(default)]
    recursos: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Veredito {
    Pega,
    Morta,
    Invalida,
    /// 63.16: ficou vermelho, mas não no teste que devia pegar esta mutação.
    OutraAssercao,
    /// 63.16: verde, mas o catálogo explica qual checagem cobre esta guarda.
    Redundante,
}

impl Veredito {
    fn aceitavel(self) -> bool {
        matches!(self, Veredito::Pega | Veredito::Redundante)
    }
}

/// O que `cargo test` deu.
enum Resultado {
    Verde(String),
    Vermelho(String),
    NaoCompilou(String),
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let rodar = crate::chave(&mut args, "--rodar");
    let so = crate::opcao(&mut args, "--so")?;
    let relatorio = crate::opcao(&mut args, "--relatorio")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    // 63.16: uma rodada interrompida (Ctrl+C, queda) deixa a cópia do original; volta antes.
    for r in recuperar_interrompidas(&raiz)? {
        eprintln!("restaurado de uma rodada interrompida: {r}");
    }
    let texto = fs::read_to_string(raiz.join(ARQUIVO)).with_context(|| format!("ler {ARQUIVO}"))?;
    let catalogo: Catalogo =
        toml::from_str(&texto).with_context(|| format!("analisar {ARQUIVO}"))?;
    let problemas = conferir(&raiz, &catalogo.guarda);
    if !problemas.is_empty() {
        for p in &problemas {
            eprintln!("- {p}");
        }
        bail!(
            "{} problema(s) no catálogo de guardas (F58.8)",
            problemas.len()
        );
    }
    let escolhidas: Vec<&Guarda> = catalogo
        .guarda
        .iter()
        .filter(|g| so.as_deref().is_none_or(|n| n == g.nome))
        .collect();
    if escolhidas.is_empty() {
        bail!("nenhuma guarda com esse nome");
    }
    if !rodar {
        println!("guardas: catálogo ok ({} guardas)", catalogo.guarda.len());
        return Ok(());
    }

    let mut alvos: Vec<(String, &[String])> = escolhidas
        .iter()
        .map(|g| Ok((pacote(&g.arquivo)?, g.recursos.as_slice())))
        .collect::<Result<_>>()?;
    alvos.sort();
    alvos.dedup();
    for (c, recursos) in &alvos {
        let daqui: Vec<&Guarda> = escolhidas
            .iter()
            .copied()
            .filter(|g| pacote(&g.arquivo).is_ok_and(|p| p == *c) && g.recursos == *recursos)
            .collect();
        // Uma guarda sem `teste` é medida pelo crate inteiro, que então tem de estar verde.
        let testes: Option<Vec<&str>> = daqui.iter().map(|g| g.teste.as_deref()).collect();
        match testar(&raiz, c, recursos, &testes.unwrap_or_default())? {
            Resultado::Verde(saida) => {
                let parados = nao_rodaram(&daqui, &saida);
                if !parados.is_empty() {
                    bail!(
                        "testes do catálogo que não rodaram em {c}: {} (falta `recursos` na guarda?)",
                        parados.join(", ")
                    );
                }
            }
            Resultado::Vermelho(saida) => {
                eprintln!("{}", falhas(&saida));
                bail!("os testes de {c} já falham sem mutação: conserte antes de medir as guardas");
            }
            Resultado::NaoCompilou(erro) => {
                eprintln!("{erro}");
                bail!("{c} não compila sem mutação: conserte antes de medir as guardas");
            }
        }
    }
    let mut resultados = Vec::new();
    for g in escolhidas {
        let mut v = mutar_e_testar(&raiz, g)?;
        if v == Veredito::Morta && g.redundante.is_some() {
            v = Veredito::Redundante;
        }
        println!("{:<10} {}", rotulo(v), g.nome);
        resultados.push((g, v));
    }
    let md = relatorio_md(&resultados);
    if let Some(r) = relatorio {
        fs::write(&r, &md).with_context(|| format!("gravar {r}"))?;
    }
    let ruins = resultados.iter().filter(|(_, v)| !v.aceitavel()).count();
    if ruins > 0 {
        eprint!("{md}");
        bail!("{ruins} guarda(s) morta(s) ou com mutação inválida");
    }
    let sombras = resultados
        .iter()
        .filter(|(_, v)| *v == Veredito::Redundante)
        .count();
    println!(
        "guardas: {} de {} mutações pegas pelos testes; {sombras} redundante(s), cobertas por outra checagem",
        resultados.len() - sombras,
        resultados.len()
    );
    Ok(())
}

fn rotulo(v: Veredito) -> &'static str {
    match v {
        Veredito::Pega => "pega",
        Veredito::Morta => "MORTA",
        Veredito::Invalida => "INVÁLIDA",
        Veredito::OutraAssercao => "OUTRA-ASSERÇÃO",
        Veredito::Redundante => "redundante",
    }
}

/// Existe `fn <teste>` em algum `.rs` do crate da guarda?
fn teste_existe(raiz: &Path, arquivo: &str, teste: &str) -> bool {
    let Ok(c) = pacote(arquivo) else {
        return false;
    };
    let alvo = format!("fn {teste}(");
    let mut pilha = vec![raiz.join("crates").join(c)];
    while let Some(d) = pilha.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                pilha.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && fs::read_to_string(&p).is_ok_and(|t| t.contains(&alvo))
            {
                return true;
            }
        }
    }
    false
}

/// Catálogo bem formado: nomes únicos, arquivo dentro de `crates/`, `antes` uma vez só.
fn conferir(raiz: &Path, guardas: &[Guarda]) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut nomes = std::collections::BTreeSet::new();
    for g in guardas {
        if !nomes.insert(g.nome.as_str()) {
            problemas.push(format!("`{}`: nome repetido", g.nome));
        }
        if g.antes == g.depois || g.porque.trim().is_empty() {
            problemas.push(format!(
                "`{}`: `depois` igual a `antes` ou sem `porque`",
                g.nome
            ));
        }
        if g.antes.contains('\n') {
            problemas.push(format!("`{}`: `antes` precisa ser uma linha só", g.nome));
        }
        if pacote(&g.arquivo).is_err() {
            problemas.push(format!(
                "`{}`: arquivo precisa estar em crates/<crate>/",
                g.nome
            ));
            continue;
        }
        if g.redundante.as_deref().is_some_and(|r| r.trim().is_empty()) {
            problemas.push(format!(
                "`{}`: `redundante` precisa dizer qual checagem cobre a guarda",
                g.nome
            ));
        }
        if g.teste.is_none() && g.redundante.is_none() {
            problemas.push(format!(
                "`{}`: falta `teste`, o que tem de ficar vermelho com a mutação (63.16)",
                g.nome
            ));
        }
        if let Some(t) = &g.teste {
            if !teste_existe(raiz, &g.arquivo, t) {
                problemas.push(format!(
                    "`{}`: o teste `{t}` não existe no crate (63.16)",
                    g.nome
                ));
            }
        }
        match fs::read_to_string(raiz.join(&g.arquivo)) {
            Err(_) => problemas.push(format!("`{}`: `{}` não existe", g.nome, g.arquivo)),
            Ok(t) => match t.matches(g.antes.as_str()).count() {
                1 => {}
                0 => problemas.push(format!(
                    "`{}`: o trecho `antes` sumiu de {}{}",
                    g.nome,
                    g.arquivo,
                    if t.contains(g.depois.as_str()) {
                        " e a mutação está lá: uma rodada interrompida deixou o arquivo mutado \
                         (desfaça com git checkout)"
                    } else {
                        " (o código mudou: atualize o catálogo)"
                    }
                )),
                n => problemas.push(format!(
                    "`{}`: o trecho `antes` aparece {n} vezes em {}",
                    g.nome, g.arquivo
                )),
            },
        }
    }
    problemas
}

/// `crates/<nome>/...` → `<nome>` (no zylos a pasta tem o nome do pacote).
fn pacote(arquivo: &str) -> Result<String> {
    let mut partes = arquivo.split('/');
    match (partes.next(), partes.next(), partes.next()) {
        (Some("crates"), Some(c), Some(_)) if !c.is_empty() && c != ".." => Ok(c.to_string()),
        _ => bail!("{arquivo} não está em crates/<crate>/"),
    }
}

/// Roda os testes do crate com estes nomes (todos, se a lista vier vazia), sem parar no primeiro
/// arquivo vermelho: o teste do catálogo pode estar no seguinte. Sem `-q`, para a lista de testes
/// vermelhos sair no stdout.
fn testar(raiz: &Path, pacote: &str, recursos: &[String], testes: &[&str]) -> Result<Resultado> {
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.args(["test", "--no-fail-fast", "-p", pacote]);
    if !recursos.is_empty() {
        cargo.args(["--features", &recursos.join(",")]);
    }
    if !testes.is_empty() {
        cargo.arg("--").args(testes);
    }
    let saida = cargo
        .current_dir(raiz)
        .output()
        .with_context(|| format!("rodar cargo test -p {pacote}"))?;
    if saida.status.success() {
        let texto = String::from_utf8_lossy(&saida.stdout).into_owned();
        return Ok(Resultado::Verde(texto));
    }
    let erro = String::from_utf8_lossy(&saida.stderr).into_owned();
    Ok(if erro.contains("could not compile") {
        Resultado::NaoCompilou(erro)
    } else {
        // O motivo de um binário que caiu (sinal, memória) só sai no stderr.
        let fim: Vec<&str> = erro.lines().rev().take(20).collect();
        let mut texto = String::from_utf8_lossy(&saida.stdout).into_owned();
        for l in fim.iter().rev() {
            texto.push_str(l);
            texto.push('\n');
        }
        Resultado::Vermelho(texto)
    })
}

/// As linhas que dizem o que falhou: os testes vermelhos e tudo depois do primeiro `failures:`.
/// Sem nenhuma (o binário caiu no meio), o fim da saída.
fn falhas(saida: &str) -> String {
    let linhas: Vec<&str> = saida.lines().collect();
    let corte = linhas
        .iter()
        .position(|l| l.trim() == "failures:")
        .unwrap_or(linhas.len().saturating_sub(40));
    linhas
        .iter()
        .enumerate()
        .filter(|(i, l)| *i >= corte || l.trim_end().ends_with("... FAILED"))
        .map(|(_, l)| *l)
        .collect::<Vec<_>>()
        .join("\n")
}

/// O teste `nome` aparece na saída do libtest com este fim (`test a::b::nome ... FAILED`)?
fn terminou_em(saida: &str, nome: &str, fim: &str) -> bool {
    saida.lines().any(|l| {
        let l = l.trim();
        l.ends_with(fim)
            && l.strip_prefix("test ")
                .and_then(|r| r.split_whitespace().next())
                .is_some_and(|t| t.rsplit("::").next() == Some(nome))
    })
}

fn ficou_vermelho(saida: &str, nome: &str) -> bool {
    terminou_em(saida, nome, "... FAILED")
}

/// As guardas cujo teste não aparece como aprovado numa rodada verde: o módulo está desligado
/// ou o teste está ignorado, e a mutação sairia "morta" sem ninguém ter olhado para ela.
fn nao_rodaram(guardas: &[&Guarda], saida: &str) -> Vec<String> {
    guardas
        .iter()
        .filter_map(|g| Some((g, g.teste.as_deref()?)))
        .filter(|(_, t)| !terminou_em(saida, t, "... ok"))
        .map(|(g, t)| format!("`{t}` (guarda `{}`)", g.nome))
        .collect()
}

fn sha256_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// Pasta das cópias dos originais enquanto uma mutação está aplicada.
fn pasta_salvas(raiz: &Path) -> PathBuf {
    raiz.join("target").join("guardas-salvas")
}

#[derive(serde::Serialize, Deserialize)]
struct Salva {
    arquivo: String,
    original: String,
    /// Hash do conteúdo mutado: só restaura se o arquivo ainda está assim (não apaga
    /// edição feita depois da interrupção).
    mutado_sha256: String,
}

/// Restaura os originais deixados por uma rodada interrompida. Devolve os arquivos restaurados.
fn recuperar_interrompidas(raiz: &Path) -> Result<Vec<String>> {
    let pasta = pasta_salvas(raiz);
    let Ok(entradas) = fs::read_dir(&pasta) else {
        return Ok(Vec::new());
    };
    let mut feitos = Vec::new();
    for e in entradas.flatten() {
        let texto = fs::read_to_string(e.path())?;
        let s: Salva = serde_json::from_str(&texto)
            .with_context(|| format!("cópia ilegível em {}", e.path().display()))?;
        pacote(&s.arquivo)?;
        let alvo = raiz.join(&s.arquivo);
        let atual = sha256_hex(&fs::read(&alvo)?);
        if atual == sha256_hex(s.original.as_bytes()) {
            // A mutação nem chegou a ficar no disco: só tira a cópia.
            fs::remove_file(e.path())?;
            continue;
        }
        if atual != s.mutado_sha256 {
            bail!(
                "{} mudou desde a rodada interrompida; confira à mão (o original está em {})",
                s.arquivo,
                e.path().display()
            );
        }
        fs::write(&alvo, &s.original)?;
        fs::remove_file(e.path())?;
        feitos.push(s.arquivo);
    }
    Ok(feitos)
}

/// Devolve o conteúdo original ao arquivo quando sai de escopo (inclusive em erro).
struct Restaurar {
    caminho: PathBuf,
    original: String,
}

impl Drop for Restaurar {
    fn drop(&mut self) {
        if let Err(e) = fs::write(&self.caminho, &self.original) {
            eprintln!(
                "ATENÇÃO: não deu para restaurar {}: {e}",
                self.caminho.display()
            );
        }
    }
}

fn mutar_e_testar(raiz: &Path, g: &Guarda) -> Result<Veredito> {
    let caminho = raiz.join(&g.arquivo);
    let original = fs::read_to_string(&caminho)?;
    let hash = sha256_hex(original.as_bytes());
    let mutado = original.replacen(&g.antes, &g.depois, 1);
    // 63.16: a cópia em disco sobrevive a uma interrupção; a próxima rodada restaura.
    let salvas = pasta_salvas(raiz);
    fs::create_dir_all(&salvas)?;
    let copia = salvas.join(format!("{}.json", g.nome));
    fs::write(
        &copia,
        serde_json::to_vec(&Salva {
            arquivo: g.arquivo.clone(),
            original: original.clone(),
            mutado_sha256: sha256_hex(mutado.as_bytes()),
        })?,
    )?;
    let volta = Restaurar {
        caminho: caminho.clone(),
        original,
    };
    fs::write(&caminho, mutado)?;
    // Primeiro só o teste do catálogo. Se ele não notou, o crate inteiro diz se algum outro nota.
    let nome = pacote(&g.arquivo)?;
    let mut r = testar(raiz, &nome, &g.recursos, g.teste.as_deref().as_slice());
    if g.teste.is_some() && matches!(r, Ok(Resultado::Verde(_))) {
        r = testar(raiz, &nome, &g.recursos, &[]);
    }
    drop(volta);
    // Restauração provada por hash antes de seguir.
    let agora = sha256_hex(&fs::read(&caminho)?);
    if agora != hash {
        bail!(
            "{} não voltou ao original depois da guarda {} (hash diferente); a cópia ficou em {}",
            g.arquivo,
            g.nome,
            copia.display()
        );
    }
    fs::remove_file(&copia)?;
    Ok(match r? {
        Resultado::Vermelho(saida) => match &g.teste {
            Some(t) if !ficou_vermelho(&saida, t) => Veredito::OutraAssercao,
            _ => Veredito::Pega,
        },
        Resultado::Verde(_) => Veredito::Morta,
        Resultado::NaoCompilou(_) => Veredito::Invalida,
    })
}

fn relatorio_md(resultados: &[(&Guarda, Veredito)]) -> String {
    let pegas = resultados
        .iter()
        .filter(|(_, v)| *v == Veredito::Pega)
        .count();
    let mut md = format!(
        "## Mutação das guardas (F58.8)\n\n{pegas} de {} mutações pegas pelos testes.\n\n",
        resultados.len()
    );
    let ruins: Vec<_> = resultados.iter().filter(|(_, v)| !v.aceitavel()).collect();
    if !ruins.is_empty() {
        md.push_str("| Guarda | Situação | O que fica desprotegido |\n|---|---|---|\n");
        for (g, v) in ruins {
            let porque = g.porque.replace('|', "\\|");
            let _ = writeln!(md, "| `{}` | {} | {porque} |", g.nome, rotulo(*v));
        }
    }
    let sombras: Vec<_> = resultados
        .iter()
        .filter(|(_, v)| *v == Veredito::Redundante)
        .collect();
    if !sombras.is_empty() {
        md.push_str("\nRedundantes (outra checagem cobre):\n\n");
        for (g, _) in sombras {
            let _ = writeln!(
                md,
                "- `{}`: {}",
                g.nome,
                g.redundante.as_deref().unwrap_or_default()
            );
        }
    }
    md
}

#[cfg(test)]
mod testes {
    use super::*;

    fn g(nome: &str, arquivo: &str, antes: &str) -> Guarda {
        Guarda {
            nome: nome.into(),
            arquivo: arquivo.into(),
            antes: antes.into(),
            depois: "false".into(),
            porque: "x".into(),
            teste: None,
            redundante: Some("outra checagem".into()),
            recursos: Vec::new(),
        }
    }

    #[test]
    fn falhas_mostra_o_nome_do_teste_vermelho() {
        let saida = "running 2 tests\ntest a::boa ... ok\ntest a::ruim ... FAILED\n\n\
                     failures:\n\n---- a::ruim stdout ----\npanicked: motivo\n";
        let f = falhas(saida);
        assert!(f.contains("test a::ruim ... FAILED"), "{f}");
        assert!(f.contains("panicked: motivo"), "{f}");
        assert!(!f.contains("a::boa"), "{f}");
    }

    #[test]
    fn catalogo_confere_trecho_unico_e_nomes() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("crates/c/src")).unwrap();
        fs::write(
            d.path().join("crates/c/src/lib.rs"),
            "if a {}\nif b {}\nif b {}\n",
        )
        .unwrap();
        let p = conferir(
            d.path(),
            &[
                g("um", "crates/c/src/lib.rs", "if a {"),
                g("um", "crates/c/src/lib.rs", "if b {"),
                g("tres", "crates/c/src/lib.rs", "if z {"),
                g("quatro", "src/x.rs", "if a {"),
            ],
        );
        assert_eq!(p.len(), 4, "{p:?}");
        assert!(p[0].contains("repetido"));
        assert!(p[1].contains("2 vezes"));
        assert!(p[2].contains("sumiu"));
        assert!(p[3].contains("crates/<crate>"));
    }

    /// Defeito 278: sem dizer o teste, qualquer vermelho contava como prova da guarda.
    #[test]
    fn guarda_sem_teste_nem_explicacao_reprova() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("crates/c/src")).unwrap();
        fs::write(d.path().join("crates/c/src/lib.rs"), "if a {}\n").unwrap();
        let mut guarda = g("um", "crates/c/src/lib.rs", "if a {");
        guarda.redundante = None;
        let p = conferir(d.path(), &[guarda]);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("falta `teste`"));
    }

    #[test]
    fn restaurar_devolve_o_arquivo_mesmo_com_erro() {
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("a.rs");
        fs::write(&c, "original").unwrap();
        let r: Result<()> = (|| {
            let _v = Restaurar {
                caminho: c.clone(),
                original: "original".into(),
            };
            fs::write(&c, "mutado")?;
            bail!("falhou no meio")
        })();
        assert!(r.is_err());
        assert_eq!(fs::read_to_string(&c).unwrap(), "original");
    }

    #[test]
    fn vermelho_so_conta_no_teste_certo() {
        let saida = "running 3 tests\ntest a::b::guarda_ifs ... FAILED\ntest a::outro ... ok\n";
        assert!(ficou_vermelho(saida, "guarda_ifs"));
        assert!(!ficou_vermelho(saida, "outro"));
        assert!(!ficou_vermelho(saida, "nenhum"));
        assert!(!ficou_vermelho(saida, "ifs"), "só o nome inteiro do teste");
    }

    /// A guarda da foto com chave saiu "morta" porque o módulo dela nem era compilado.
    #[test]
    fn teste_que_nao_rodou_e_apontado() {
        let guarda = |nome: &str, teste: Option<&str>| {
            let mut x = g(nome, "crates/c/src/lib.rs", "x");
            x.teste = teste.map(Into::into);
            x
        };
        let guardas = [
            guarda("rodou", Some("passa")),
            guarda("desligada", Some("sumiu")),
            guarda("parada", Some("ignorado")),
            guarda("sombra", None),
        ];
        let saida = "running 2 tests\ntest a::passa ... ok\ntest a::ignorado ... ignored\n";
        assert_eq!(
            nao_rodaram(&guardas.iter().collect::<Vec<_>>(), saida),
            [
                "`sumiu` (guarda `desligada`)",
                "`ignorado` (guarda `parada`)"
            ]
        );
    }

    #[test]
    fn rodada_interrompida_e_restaurada_na_proxima() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("crates/c/src")).unwrap();
        fs::write(d.path().join("crates/c/src/lib.rs"), "mutado").unwrap();
        fs::create_dir_all(pasta_salvas(d.path())).unwrap();
        fs::write(
            pasta_salvas(d.path()).join("g.json"),
            serde_json::to_vec(&Salva {
                arquivo: "crates/c/src/lib.rs".into(),
                original: "original".into(),
                mutado_sha256: sha256_hex(b"mutado"),
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            recuperar_interrompidas(d.path()).unwrap(),
            vec!["crates/c/src/lib.rs".to_string()]
        );
        assert_eq!(
            fs::read_to_string(d.path().join("crates/c/src/lib.rs")).unwrap(),
            "original"
        );
        assert!(recuperar_interrompidas(d.path()).unwrap().is_empty());
    }

    #[test]
    fn nao_restaura_por_cima_de_edicao_feita_depois() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("crates/c/src")).unwrap();
        fs::write(d.path().join("crates/c/src/lib.rs"), "editado à mão").unwrap();
        fs::create_dir_all(pasta_salvas(d.path())).unwrap();
        fs::write(
            pasta_salvas(d.path()).join("g.json"),
            serde_json::to_vec(&Salva {
                arquivo: "crates/c/src/lib.rs".into(),
                original: "original".into(),
                mutado_sha256: sha256_hex(b"mutado"),
            })
            .unwrap(),
        )
        .unwrap();
        assert!(recuperar_interrompidas(d.path()).is_err());
        assert_eq!(
            fs::read_to_string(d.path().join("crates/c/src/lib.rs")).unwrap(),
            "editado à mão"
        );
    }

    #[test]
    fn relatorio_lista_so_as_que_nao_foram_pegas() {
        let a = g("a", "crates/c/src/lib.rs", "x");
        let b = g("b", "crates/c/src/lib.rs", "y");
        let md = relatorio_md(&[(&a, Veredito::Pega), (&b, Veredito::Morta)]);
        assert!(md.contains("1 de 2"));
        assert!(md.contains("| `b` | MORTA |"));
        assert!(!md.contains("| `a` |"));
    }

    #[test]
    fn redundante_nao_reprova_e_sai_em_secao_propria() {
        let mut r = g("r", "crates/c/src/lib.rs", "z");
        r.redundante = Some("a lista de sistema já cobre /dev".into());
        let md = relatorio_md(&[(&r, Veredito::Redundante)]);
        assert!(Veredito::Redundante.aceitavel());
        assert!(!md.contains("| `r` |"));
        assert!(md.contains("- `r`: a lista de sistema já cobre /dev"));
    }

    #[test]
    fn catalogo_do_repositorio_esta_em_dia() {
        let raiz = crate::raiz();
        let texto = fs::read_to_string(raiz.join(ARQUIVO)).unwrap();
        let c: Catalogo = toml::from_str(&texto).unwrap();
        assert!(c.guarda.len() >= 20);
        assert_eq!(conferir(&raiz, &c.guarda), Vec::<String>::new());
    }
}
