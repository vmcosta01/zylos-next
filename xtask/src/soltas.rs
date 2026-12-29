//! `soltas`: função ou constante pública que ninguém usa reprova (F90, 90.1).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

pub(crate) mod leitura;

use leitura::{ler, Definicao, Leitura, Referencia};

const LISTA: &str = "docs/deriva/pecas-soltas.txt";

struct Solta {
    chave: String,
    caminho: PathBuf,
    linha: usize,
}

struct Pacote {
    dependencias: BTreeSet<String>,
}

struct Arquivo {
    caminho: PathBuf,
    pacote: String,
    leitura: Leitura,
}

fn executar_git(raiz: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let saida = Command::new("git")
        .arg("-C")
        .arg(raiz)
        .args(args)
        .output()
        .with_context(|| format!("falha ao rodar git {}", args.join(" ")))?;
    if !saida.status.success() {
        bail!(
            "git {} falhou: {}",
            args.join(" "),
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    Ok(saida.stdout)
}

fn ignorado(caminho: &Path) -> bool {
    caminho.starts_with("arquivo")
        || caminho.components().any(|p| {
            ["tests", "benches", "examples"]
                .iter()
                .any(|pasta| p.as_os_str() == *pasta)
        })
}

fn varrer(raiz: &Path) -> Result<Vec<PathBuf>> {
    // `--others`: arquivo recém-criado, antes do `git add`, também é conferido.
    let saida = executar_git(
        raiz,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            "*.rs",
            "*Cargo.toml",
        ],
    )?;
    let mut caminhos = Vec::new();
    for bruto in saida.split(|b| *b == 0) {
        if bruto.is_empty() {
            continue;
        }
        let caminho = PathBuf::from(String::from_utf8_lossy(bruto).into_owned());
        if !ignorado(&caminho) {
            caminhos.push(caminho);
        }
    }
    Ok(caminhos)
}

fn nome_pacote(tabela: &toml::Table) -> Option<String> {
    let pacote = tabela.get("package")?.as_table()?;
    pacote.get("name")?.as_str().map(str::to_owned)
}

fn dependencias(tabela: &toml::Table) -> BTreeSet<String> {
    let mut achadas = BTreeSet::new();
    let mut tabelas: Vec<&toml::Value> = Vec::new();
    for chave in ["dependencies", "build-dependencies"] {
        if let Some(v) = tabela.get(chave) {
            tabelas.push(v);
        }
    }
    if let Some(alvos) = tabela.get("target").and_then(|v| v.as_table()) {
        for alvo in alvos.values() {
            if let Some(deps) = alvo.as_table().and_then(|t| t.get("dependencies")) {
                tabelas.push(deps);
            }
        }
    }
    for tabela_deps in tabelas {
        let Some(tabela_deps) = tabela_deps.as_table() else {
            continue;
        };
        for (nome, valor) in tabela_deps {
            let nome_real = valor
                .as_table()
                .and_then(|t| t.get("package"))
                .and_then(|v| v.as_str())
                .unwrap_or(nome)
                .to_owned();
            achadas.insert(nome_real);
        }
    }
    achadas
}

/// Pasta onde ficam os módulos declarados neste arquivo.
fn pasta_filha(arquivo: &Path) -> PathBuf {
    let da_pasta = ["lib.rs", "main.rs", "mod.rs"]
        .iter()
        .any(|n| arquivo.ends_with(n));
    if da_pasta {
        arquivo.with_file_name("")
    } else {
        arquivo.with_extension("")
    }
}

/// Quem define e quem cita cada nome, para a decisão não varrer a árvore a cada peça.
struct Indice<'a> {
    /// nome da peça → (pacote, dono) de cada definição.
    definicoes: BTreeMap<&'a str, Vec<(&'a str, Option<&'a str>)>>,
    /// nome citado → (pacote, referência).
    referencias: BTreeMap<&'a str, Vec<(&'a str, &'a Referencia)>>,
}

impl<'a> Indice<'a> {
    fn novo(arquivos: &'a [Arquivo]) -> Self {
        let mut indice = Self {
            definicoes: BTreeMap::new(),
            referencias: BTreeMap::new(),
        };
        for arquivo in arquivos {
            for d in &arquivo.leitura.definicoes {
                indice
                    .definicoes
                    .entry(&d.nome)
                    .or_default()
                    .push((&arquivo.pacote, d.dono.as_deref()));
            }
            for r in &arquivo.leitura.referencias {
                indice
                    .referencias
                    .entry(&r.nome)
                    .or_default()
                    .push((&arquivo.pacote, r));
            }
        }
        indice
    }

    fn define(&self, nome: &str, serve: impl Fn(&str, Option<&str>) -> bool) -> bool {
        self.definicoes
            .get(nome)
            .is_some_and(|v| v.iter().any(|(pacote, dono)| serve(pacote, *dono)))
    }
}

fn decidir(pacotes: &BTreeMap<String, Pacote>, arquivos: &[Arquivo]) -> Vec<Solta> {
    let indice = Indice::novo(arquivos);
    let alcance: BTreeMap<&str, HashSet<&str>> = pacotes
        .keys()
        .map(|nome| (nome.as_str(), quem_alcanca(nome, pacotes)))
        .collect();
    let mut soltas = Vec::new();
    for arquivo in arquivos {
        for definicao in &arquivo.leitura.definicoes {
            let usada = indice
                .referencias
                .get(definicao.nome.as_str())
                .is_some_and(|refs| {
                    refs.iter().any(|(pacote, referencia)| {
                        (*pacote == arquivo.pacote
                            || alcance
                                .get(arquivo.pacote.as_str())
                                .is_some_and(|a| a.contains(pacote)))
                            && conta_referencia(
                                definicao,
                                &arquivo.pacote,
                                pacote,
                                referencia,
                                &indice,
                            )
                    })
                });
            if usada || definicao.motivo.is_some() {
                continue;
            }
            let chave = match &definicao.dono {
                Some(dono) => format!("{} {}::{}", arquivo.pacote, dono, definicao.nome),
                None => format!("{} {}", arquivo.pacote, definicao.nome),
            };
            soltas.push(Solta {
                chave,
                caminho: arquivo.caminho.clone(),
                linha: definicao.linha,
            });
        }
    }
    soltas
}

/// Pacotes que dependem de `nome`, direto ou por outros.
fn quem_alcanca<'a>(nome: &'a str, pacotes: &'a BTreeMap<String, Pacote>) -> HashSet<&'a str> {
    let mut achados = HashSet::new();
    let mut pilha = vec![nome];
    while let Some(atual) = pilha.pop() {
        for (outro, pacote) in pacotes {
            if pacote.dependencias.contains(atual) && achados.insert(outro.as_str()) {
                pilha.push(outro);
            }
        }
    }
    achados
}

/// A referência feita no pacote `c` pode ser à peça definida no pacote `k`?
fn conta_referencia(
    definicao: &Definicao,
    k: &str,
    c: &str,
    referencia: &Referencia,
    indice: &Indice,
) -> bool {
    let nome = definicao.nome.as_str();
    let dono = definicao.dono.as_deref();
    match referencia.qualificador.as_deref() {
        // `Outro::nome`, em que `Outro` tem a própria peça com esse nome, não é uso desta.
        Some(q) => {
            dono == Some(q) || !indice.define(nome, |p, d| (p == k || p == c) && d == Some(q))
        }
        None if c == k => true,
        None => match dono {
            // `x.nome()` sem o tipo de `x`: pode ser esta, mesmo que `c` tenha outra de nome igual.
            Some(_) => true,
            None => !indice.define(nome, |p, d| p == c && d.is_none()),
        },
    }
}

fn interpretar_lista(texto: &str) -> Result<BTreeSet<String>> {
    let mut chaves = BTreeSet::new();
    for (numero, linha) in (1..).zip(texto.lines()) {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        if linha.split_whitespace().count() != 2 {
            bail!("{LISTA}:{numero}: linha malformada: {linha}");
        }
        if !chaves.insert(linha.to_owned()) {
            bail!("{LISTA}:{numero}: linha repetida: {linha}");
        }
    }
    Ok(chaves)
}

/// A lista de hoje; `None` quando o arquivo ainda não existe.
fn ler_lista(raiz: &Path) -> Result<Option<BTreeSet<String>>> {
    let caminho = raiz.join(LISTA);
    if !caminho.exists() {
        return Ok(None);
    }
    let texto = fs::read_to_string(&caminho).with_context(|| format!("ler {LISTA}"))?;
    interpretar_lista(&texto).map(Some)
}

/// A lista como estava em `referencia`; `None` quando o arquivo não existia nela.
fn lista_em(raiz: &Path, referencia: &str) -> Result<Option<BTreeSet<String>>> {
    let commit = format!("{referencia}^{{commit}}");
    executar_git(
        raiz,
        &["rev-parse", "--verify", "--end-of-options", &commit],
    )?;
    if executar_git(raiz, &["ls-tree", "--name-only", referencia, "--", LISTA])?.is_empty() {
        return Ok(None);
    }
    let texto = executar_git(raiz, &["show", &format!("{referencia}:{LISTA}")])?;
    interpretar_lista(&String::from_utf8_lossy(&texto)).map(Some)
}

fn escrever_lista(raiz: &Path, chaves: &BTreeSet<String>) -> Result<()> {
    let caminho = raiz.join(LISTA);
    if let Some(pasta) = caminho.parent() {
        fs::create_dir_all(pasta).with_context(|| format!("criar {}", pasta.display()))?;
    }
    let mut texto = String::from(
        "# Peças soltas: funções e constantes públicas que o programa não usa (cargo xtask soltas).\n\
        # Formato: <pacote> <nome> ou <pacote> <Tipo>::<nome>. A lista é uma catraca: só encolhe.\n\
        # É dívida, não aprovação: ligue a peça, apague ou escreva acima dela\n\
        # \"// peça solta: motivo\", e rode com --base para tirar a linha.\n",
    );
    for chave in chaves {
        texto.push_str(chave);
        texto.push('\n');
    }
    fs::write(&caminho, texto).with_context(|| format!("gravar {LISTA}"))
}

fn carregar(raiz: &Path) -> Result<(BTreeMap<String, Pacote>, Vec<Arquivo>)> {
    let mut pacotes = BTreeMap::new();
    let mut pastas: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut fontes = Vec::new();
    for caminho in varrer(raiz)? {
        let texto = fs::read_to_string(raiz.join(&caminho))
            .with_context(|| format!("ler {}", caminho.display()))?;
        if caminho.extension().is_some_and(|e| e == "rs") {
            fontes.push((caminho, texto));
            continue;
        }
        let tabela: toml::Table = texto
            .parse()
            .with_context(|| format!("ler {}", caminho.display()))?;
        if let (Some(nome), Some(pasta)) = (nome_pacote(&tabela), caminho.parent()) {
            pastas.insert(pasta.to_path_buf(), nome.clone());
            let dependencias = dependencias(&tabela);
            pacotes.insert(nome, Pacote { dependencias });
        }
    }
    let mut arquivos = Vec::new();
    for (caminho, texto) in fontes {
        let Some(pacote) = caminho.ancestors().skip(1).find_map(|p| pastas.get(p)) else {
            continue;
        };
        let leitura = ler(&texto).with_context(|| format!("ler {}", caminho.display()))?;
        arquivos.push(Arquivo {
            pacote: pacote.clone(),
            caminho,
            leitura,
        });
    }
    tirar_modulos_de_teste(&mut arquivos);
    Ok((pacotes, arquivos))
}

/// Caminho dos fontes em Rust que não são módulo só de teste.
pub(crate) fn fontes_de_producao(raiz: &Path) -> Result<Vec<PathBuf>> {
    let (_, arquivos) = carregar(raiz)?;
    Ok(arquivos.into_iter().map(|a| a.caminho).collect())
}

/// `#[cfg(test)] mod x;` tira da conta o arquivo do módulo e tudo que está embaixo dele.
fn tirar_modulos_de_teste(arquivos: &mut Vec<Arquivo>) {
    let modulos: Vec<PathBuf> = arquivos
        .iter()
        .flat_map(|a| {
            let base = pasta_filha(&a.caminho);
            let nomes = a.leitura.modulos_de_teste.iter();
            nomes.map(move |m| base.join(m)).collect::<Vec<_>>()
        })
        .collect();
    arquivos.retain(|a| {
        !modulos
            .iter()
            .any(|m| a.caminho.starts_with(m) || a.caminho == m.with_extension("rs"))
    });
}

fn soltas_de(raiz: &Path) -> Result<Vec<Solta>> {
    let (pacotes, arquivos) = carregar(raiz)?;
    Ok(decidir(&pacotes, &arquivos))
}

fn regravar(raiz: &Path, soltas: &[Solta]) -> Result<()> {
    let atuais: BTreeSet<String> = soltas.iter().map(|s| s.chave.clone()).collect();
    let nova = match ler_lista(raiz)? {
        Some(antiga) => antiga.intersection(&atuais).cloned().collect(),
        None => atuais.clone(),
    };
    escrever_lista(raiz, &nova)?;
    println!(
        "soltas: {LISTA} gravado com {} peça(s); {} nova(s) ficaram de fora",
        nova.len(),
        atuais.len() - nova.len()
    );
    Ok(())
}

/// Os problemas de hoje, um por linha, prontos para imprimir.
fn problemas(
    soltas: &[Solta],
    lista: &BTreeSet<String>,
    antes: Option<&BTreeSet<String>>,
) -> Vec<String> {
    let mut achados: Vec<String> = soltas
        .iter()
        .filter(|s| !lista.contains(&s.chave))
        .map(|s| {
            format!(
                "{}:{}: `{}` não é usada pelo programa: ligue, apague ou escreva acima dela \"// peça solta: motivo\"",
                s.caminho.display(),
                s.linha,
                s.chave
            )
        })
        .collect();
    if let Some(antes) = antes {
        achados.extend(
            lista
                .difference(antes)
                .map(|c| format!("{LISTA}: linha nova `{c}`; a lista só encolhe")),
        );
    }
    achados
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = crate::chave(&mut args, "--base");
    let desde = crate::opcao(&mut args, "--desde")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let soltas = soltas_de(&raiz)?;
    if base {
        return regravar(&raiz, &soltas);
    }
    let lista = ler_lista(&raiz)?.unwrap_or_default();
    let antes = match desde {
        Some(referencia) => lista_em(&raiz, &referencia)?,
        None => None,
    };
    let atuais: BTreeSet<&str> = soltas.iter().map(|s| s.chave.as_str()).collect();
    let resolvidas = lista
        .iter()
        .filter(|c| !atuais.contains(c.as_str()))
        .count();
    if resolvidas > 0 {
        eprintln!("aviso: {resolvidas} linha(s) de {LISTA} já não são soltas; rode com --base");
    }
    let problemas = problemas(&soltas, &lista, antes.as_ref());
    if problemas.is_empty() {
        println!("soltas: ok ({} na lista)", lista.len());
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!("soltas: {} problema(s)", problemas.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    const DEP_A: &str = "\n[dependencies]\na = { path = \"../a\" }\n";

    /// Repositório de teste com os pacotes `a`, `b` (depende de `a`) e `c` (não depende).
    fn repo(arquivos: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let raiz = dir.path();
        executar_git(raiz, &["init", "-q"]).expect("git init");
        for (nome, deps) in [("a", ""), ("b", DEP_A), ("c", "")] {
            escrever(
                raiz,
                &format!("{nome}/Cargo.toml"),
                &format!("[package]\nname = \"{nome}\"\n{deps}"),
            );
        }
        for (caminho, texto) in arquivos {
            escrever(raiz, caminho, texto);
        }
        executar_git(raiz, &["add", "-A"]).expect("git add");
        dir
    }

    fn escrever(raiz: &Path, relativo: &str, conteudo: &str) {
        let caminho = raiz.join(relativo);
        fs::create_dir_all(caminho.parent().expect("pasta")).expect("criar pasta");
        fs::write(caminho, conteudo).expect("escrever");
    }

    fn chaves(arquivos: &[(&str, &str)]) -> Vec<String> {
        let dir = repo(arquivos);
        let soltas = soltas_de(dir.path()).expect("conferir");
        soltas.into_iter().map(|s| s.chave).collect()
    }

    const PLANTADAS: &str = "pub fn plantada() {}\npub const PLANTADA: u8 = 1;\n";

    #[test]
    fn plantadas_sem_uso_reprovam_com_e_sem_teste() {
        assert_eq!(
            chaves(&[("a/src/lib.rs", PLANTADAS)]),
            ["a plantada", "a PLANTADA"]
        );
        let com_teste = format!(
            "{PLANTADAS}#[cfg(test)]\nmod testes {{\n    fn t() {{ super::plantada(); let _ = super::PLANTADA; }}\n}}\n"
        );
        assert_eq!(chaves(&[("a/src/lib.rs", &com_teste)]).len(), 2);
    }

    #[test]
    fn chamadas_por_quem_depende_passam() {
        let b = "fn usa() { a::plantada(); let _ = a::PLANTADA; }";
        assert!(chaves(&[("a/src/lib.rs", PLANTADAS), ("b/src/lib.rs", b)]).is_empty());
    }

    #[test]
    fn nome_igual_em_outro_pacote_nao_esconde() {
        let igual = "fn usa() { plantada(); } pub fn plantada() {}";
        for outro in ["b/src/lib.rs", "c/src/lib.rs"] {
            assert_eq!(
                chaves(&[("a/src/lib.rs", "pub fn plantada() {}"), (outro, igual)]),
                ["a plantada"],
                "{outro}"
            );
        }
    }

    #[test]
    fn metodo_de_outro_tipo_nao_esconde() {
        let a = "pub struct X; impl X { pub fn abrir() {} } pub struct Y; impl Y { pub fn abrir() {} } fn f() { Y::abrir(); }";
        assert_eq!(chaves(&[("a/src/lib.rs", a)]), ["a X::abrir"]);
    }

    #[test]
    fn metodo_chamado_sem_o_tipo_conta_mesmo_com_outro_de_nome_igual() {
        let usa = "pub struct Z; impl Z { pub fn chegou() {} } fn f(x: u8) { x.chegou(); }";
        let define = "pub struct Fila; impl Fila { pub fn chegou(&self) {} }";
        assert!(!chaves(&[("a/src/lib.rs", define), ("b/src/lib.rs", usa)])
            .contains(&"a Fila::chegou".to_owned()));
    }

    #[test]
    fn exemplo_teste_e_modulo_de_teste_em_arquivo_nao_contam() {
        let usa = "fn main() { a::plantada(); }";
        let achadas = chaves(&[
            (
                "a/src/lib.rs",
                "pub fn plantada() {}\n#[cfg(test)]\nmod provas;\n",
            ),
            ("a/src/provas.rs", "fn t() { crate::plantada(); }"),
            ("a/examples/x.rs", usa),
            ("a/tests/x.rs", usa),
        ]);
        assert_eq!(achadas, ["a plantada"]);
    }

    #[test]
    fn motivo_passa() {
        let texto = "// peça solta: usada pelo instalador\npub fn plantada() {}\n";
        assert!(chaves(&[("a/src/lib.rs", texto)]).is_empty());
    }

    #[test]
    fn a_base_nasce_cheia_e_depois_so_encolhe() {
        let dir = repo(&[("a/src/lib.rs", PLANTADAS)]);
        let raiz = dir.path();
        let lista = || ler_lista(raiz).expect("lista").expect("existe");
        regravar(raiz, &soltas_de(raiz).expect("conferir")).expect("criar");
        assert_eq!(lista().len(), 2);
        escrever(
            raiz,
            "a/src/lib.rs",
            "pub fn plantada() {}\npub fn nova() {}\n",
        );
        let soltas = soltas_de(raiz).expect("conferir");
        regravar(raiz, &soltas).expect("encolher");
        assert_eq!(lista(), BTreeSet::from(["a plantada".to_owned()]));
        assert_eq!(problemas(&soltas, &lista(), None).len(), 1);
    }

    #[test]
    fn linha_nova_na_lista_reprova() {
        let antes = BTreeSet::from(["a x".to_owned()]);
        let hoje = BTreeSet::from(["a x".to_owned(), "a y".to_owned()]);
        assert_eq!(problemas(&[], &hoje, Some(&antes)).len(), 1);
        assert!(problemas(&[], &antes, Some(&hoje)).is_empty());
    }

    #[test]
    fn arvore_em_dia() {
        let raiz = crate::raiz();
        let soltas = soltas_de(&raiz).expect("conferir a árvore");
        let lista = ler_lista(&raiz).expect("ler a lista").unwrap_or_default();
        let achados = problemas(&soltas, &lista, None);
        assert!(achados.is_empty(), "{}", achados.join("\n"));
    }
}
