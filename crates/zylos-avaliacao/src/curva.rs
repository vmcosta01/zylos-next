//! Curva de pontuação ao longo dos commits de uma execução: mede a árvore em
//! vários pontos da linha do tempo e confere o último ponto com o resultado
//! final informado.

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use zylos_prs::git::ambiente_do_teste;

/// Pontua uma árvore de repositório (caminho de trabalho) e devolve a nota.
pub trait Pontuador: Send + Sync {
    fn pontuar(&self, arvore: &Path) -> Result<f64, String>;
}
/// Pontuador que roda um comando na árvore e lê a nota da saída.
pub struct PorComando {
    pub comando: Vec<String>,
    /// Começo da linha que traz a nota, como `nota:`. Vale a última.
    pub prefixo: String,
    pub limite: Duration,
}

impl Pontuador for PorComando {
    /// O comando não herda o ambiente: o código medido não vê chave nem configuração de quem mede.
    fn pontuar(&self, arvore: &Path) -> Result<f64, String> {
        let (programa, argumentos) = self.comando.split_first().ok_or("comando vazio")?;
        let pasta = tempfile::tempdir().map_err(|e| format!("pasta temporária: {e}"))?;
        // Saída em arquivo: num cano, saída longa travaria o comando até o limite.
        let caminho = pasta.path().join("saida.txt");
        let saida = File::create(&caminho).map_err(|e| format!("saída: {e}"))?;
        let erros = saida.try_clone().map_err(|e| format!("saída: {e}"))?;
        let mut comando = Command::new(programa);
        comando
            .args(argumentos)
            .current_dir(arvore)
            .stdin(Stdio::null())
            .stdout(saida)
            .stderr(erros)
            .env_clear()
            .env("LANG", "C.UTF-8");
        let permitidas = ["PATH", "SystemRoot", "COMSPEC", "PATHEXT"].map(String::from);
        comando.envs(ambiente_do_teste(
            &|k| std::env::var(k).ok(),
            pasta.path(),
            &permitidas,
        ));
        for k in ["TMPDIR", "TEMP", "TMP"] {
            comando.env(k, pasta.path());
        }
        let mut filho = comando
            .spawn()
            .map_err(|e| format!("não consegui rodar {programa}: {e}"))?;
        let inicio = Instant::now();
        let status = loop {
            match filho.try_wait() {
                Ok(Some(s)) => break Some(s),
                Ok(None) if inicio.elapsed() < self.limite => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Ok(None) => {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    break None;
                }
                Err(e) => return Err(format!("esperar o comando: {e}")),
            }
        };
        let bytes = std::fs::read(&caminho).map_err(|e| format!("saída: {e}"))?;
        let texto = String::from_utf8_lossy(&bytes);
        // Só a última linha da nota vale: se ela não for número, uma anterior não a substitui.
        let nota = texto
            .lines()
            .filter_map(|l| l.trim().strip_prefix(&self.prefixo))
            .next_back()
            .and_then(|n| n.trim().parse().ok())
            .filter(|n: &f64| n.is_finite());
        let motivo = match status {
            None => format!("passou de {} s", self.limite.as_secs()),
            Some(s) if !s.success() => format!("terminou com {s}"),
            Some(_) => match nota {
                Some(n) => return Ok(n),
                None => format!("não escreveu uma linha `{} <número>`", self.prefixo),
            },
        };
        let linhas: Vec<&str> = texto.lines().collect();
        let fim = linhas[linhas.len().saturating_sub(5)..].join("\n");
        Err(format!("o comando {motivo}; fim da saída:\n{fim}"))
    }
}

const PONTOS_MINIMOS: usize = 6;

/// Pedido de uma curva de pontuação.
pub struct Pedido {
    pub repo: PathBuf,
    pub de: String,
    pub ate: String,
    pub pontos: usize,
    pub resultado_final: f64,
    pub tolerancia: f64,
}
/// Um ponto da curva.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ponto {
    pub commit: String,
    pub quando: String,
    pub assunto: String,
    pub nota: Option<f64>,
    pub delta: Option<f64>,
    pub erro: Option<String>,
}
/// A curva completa, pronta para serializar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Curva {
    pub pontos: Vec<Ponto>,
    pub resultado_final: f64,
    pub verificada: bool,
    pub repontuado: u8,
    pub avisos: Vec<String>,
}
/// Escolhe até `n` commits espaçados por igual, sempre com o primeiro e o último.
fn escolher(commits: &[String], n: usize) -> Vec<String> {
    if commits.len() <= n || n < 2 {
        return commits.to_vec();
    }
    (0..n)
        .map(|i| commits[i * (commits.len() - 1) / (n - 1)].clone())
        .collect()
}

/// Mede a curva do pedido, pontuando cada ponto escolhido numa cópia nova.
pub fn medir(p: &Pedido, pont: &dyn Pontuador) -> Result<Curva, String> {
    if p.pontos < PONTOS_MINIMOS {
        return Err(format!(
            "peça ao menos {PONTOS_MINIMOS} pontos (pediu {})",
            p.pontos
        ));
    }
    let escolhidos = escolher(&listar_commits(&p.repo, &p.de, &p.ate)?, p.pontos);
    let mut avisos = Vec::new();
    if escolhidos.len() < PONTOS_MINIMOS {
        avisos.push(format!(
            "só {} commits no trecho: poucos pontos para ver a forma da curva",
            escolhidos.len()
        ));
    }
    let mut pontos = Vec::new();
    let mut anterior = None;
    let mut repontuado = 0;
    let mut verificada = false;
    for (i, commit) in escolhidos.iter().enumerate() {
        let mut medida = pontuar_ponto(&p.repo, commit, pont);
        if i + 1 == escolhidos.len() {
            // O último ponto tem de dar o resultado informado; nota que oscila ganha 2 chances.
            let bate = |m: &Result<f64, String>| matches!(m, Ok(n) if (n - p.resultado_final).abs() <= p.tolerancia);
            while !bate(&medida) && repontuado < 2 {
                repontuado += 1;
                medida = pontuar_ponto(&p.repo, commit, pont);
            }
            verificada = bate(&medida);
        }
        let descricao = git(&p.repo, &["show", "-s", "--format=%aI %s", commit])?;
        let (quando, assunto) = descricao.split_once(' ').unwrap_or((&descricao, ""));
        let nota = medida.as_ref().ok().copied();
        pontos.push(Ponto {
            commit: commit.clone(),
            quando: quando.to_string(),
            assunto: assunto.to_string(),
            nota,
            delta: nota.zip(anterior).map(|(n, a)| n - a),
            erro: medida.err(),
        });
        anterior = nota.or(anterior);
    }
    Ok(Curva {
        pontos,
        resultado_final: p.resultado_final,
        verificada,
        repontuado,
        avisos,
    })
}

/// Pontua um commit numa cópia nova (worktree), removida sempre.
fn pontuar_ponto(repo: &Path, commit: &str, pont: &dyn Pontuador) -> Result<f64, String> {
    let pasta = tempfile::tempdir().map_err(|e| format!("pasta temporária: {e}"))?;
    let copia = pasta.path().join("arvore");
    let destino = copia.to_string_lossy();
    git(repo, &["worktree", "add", "--detach", &destino, commit])?;
    let nota = pont.pontuar(&copia);
    git(repo, &["worktree", "remove", "--force", &destino])?;
    nota
}

/// Roda um git sem os ganchos do repositório medido e devolve a saída.
fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let saida = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args[0]))?;
    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr);
        return Err(format!("git {} falhou: {}", args[0], erro.trim()));
    }
    Ok(String::from_utf8_lossy(&saida.stdout).trim().to_string())
}

/// Os commits de `de` (inclusive) a `ate`, do mais antigo ao mais novo.
fn listar_commits(repo: &Path, de: &str, ate: &str) -> Result<Vec<String>, String> {
    let resolver = |r: &str| {
        let alvo = format!("{r}^{{commit}}");
        git(repo, &["rev-parse", "--verify", "--end-of-options", &alvo])
    };
    let (de, ate) = (resolver(de)?, resolver(ate)?);
    let trecho = format!("{de}..{ate}");
    let lista = git(repo, &["rev-list", "--first-parent", "--reverse", &trecho])?;
    let mut commits = vec![de];
    commits.extend(lista.lines().map(str::to_string));
    Ok(commits)
}

fn curto(commit: &str) -> &str {
    commit.get(..8).unwrap_or(commit)
}

impl Curva {
    /// Renderiza a curva como markdown: tabela, extremos e verificação.
    pub fn markdown(&self) -> String {
        let mut saida = String::new();
        if !self.verificada {
            saida.push_str("## NÃO VERIFICADA\n\n");
        }
        saida.push_str(&format!(
            "## Curva de pontuação ({} pontos)\n\n",
            self.pontos.len()
        ));
        if !self.avisos.is_empty() {
            for aviso in &self.avisos {
                saida.push_str(&format!("> {aviso}\n"));
            }
            saida.push('\n');
        }
        saida.push_str("| commit | quando | assunto | nota | delta |\n");
        saida.push_str("|---|---|---|---|---|\n");
        for ponto in &self.pontos {
            let nota = ponto
                .nota
                .map(|n| format!("{n:.6}"))
                .unwrap_or_else(|| "—".to_string());
            let delta = ponto
                .delta
                .map(|d| format!("{d:+.6}"))
                .unwrap_or_else(|| "—".to_string());
            saida.push_str(&format!(
                "| `{}` | {} | {} | {} | {} |\n",
                curto(&ponto.commit),
                ponto.quando,
                ponto.assunto.replace('|', "\\|"),
                nota,
                delta
            ));
        }
        saida.push('\n');
        let com_delta = || self.pontos.iter().filter_map(|p| Some((p, p.delta?)));
        let maior = com_delta().max_by(|a, b| a.1.total_cmp(&b.1));
        let menor = com_delta().min_by(|a, b| a.1.total_cmp(&b.1));
        for (rotulo, achado) in [
            ("Mais ajudou", maior.filter(|m| m.1 > 0.0)),
            ("Mais atrapalhou", menor.filter(|m| m.1 < 0.0)),
        ] {
            if let Some((p, d)) = achado {
                saida.push_str(&format!("{rotulo}: `{}` ({d:+.6})\n", curto(&p.commit)));
            }
        }
        for p in &self.pontos {
            if let Some(e) = &p.erro {
                saida.push_str(&format!("Sem nota em `{}`: {e}\n", curto(&p.commit)));
            }
        }
        saida.push_str(&format!(
            "\nResultado final informado: {:.6}\n",
            self.resultado_final
        ));
        if self.repontuado > 0 {
            saida.push_str(&format!("Repontuado: {} vez(es)\n", self.repontuado));
        }
        if self.verificada {
            saida.push_str("Verificada: sim\n");
        } else {
            saida.push_str("Verificada: não\n");
        }
        saida
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    /// Pontuador de mentira que lê o número de `n.txt` na árvore.
    struct LeNtxt;
    impl Pontuador for LeNtxt {
        fn pontuar(&self, arvore: &Path) -> Result<f64, String> {
            let texto = std::fs::read_to_string(arvore.join("n.txt"))
                .map_err(|e| format!("ler n.txt: {e}"))?;
            texto
                .trim()
                .parse::<f64>()
                .map_err(|e| format!("n.txt inválido: {e}"))
        }
    }
    /// Pontuador que falha nas primeiras `falhas` chamadas e depois acerta.
    struct Instavel {
        falhas: usize,
        chamadas: AtomicUsize,
    }
    impl Pontuador for Instavel {
        fn pontuar(&self, arvore: &Path) -> Result<f64, String> {
            let n = self.chamadas.fetch_add(1, Ordering::SeqCst);
            if n < self.falhas {
                return Err("instável".to_string());
            }
            LeNtxt.pontuar(arvore)
        }
    }
    /// Monta um repositório com 8 commits, cada um mudando `n.txt` para o
    /// índice do commit (0..=7).
    fn repo_com_8_commits() -> (tempfile::TempDir, Vec<String>) {
        let pasta = tempfile::tempdir().expect("tempdir");
        let repo = pasta.path();
        let git = |args: &[&str]| {
            let saida = Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(args)
                .env("GIT_AUTHOR_NAME", "Teste")
                .env("GIT_AUTHOR_EMAIL", "teste@exemplo")
                .env("GIT_COMMITTER_NAME", "Teste")
                .env("GIT_COMMITTER_EMAIL", "teste@exemplo")
                .output()
                .expect("git");
            assert!(saida.status.success(), "git {:?} falhou", args);
        };
        git(&["init", "-q"]);
        let mut commits = Vec::new();
        for i in 0..8 {
            std::fs::write(repo.join("n.txt"), format!("{i}\n")).expect("escrever n.txt");
            git(&["add", "n.txt"]);
            git(&["commit", "-q", "-m", &format!("commit {i}")]);
            let hash = String::from_utf8_lossy(
                &Command::new("git")
                    .arg("-C")
                    .arg(repo)
                    .arg("rev-parse")
                    .arg("HEAD")
                    .output()
                    .expect("rev-parse")
                    .stdout,
            )
            .trim()
            .to_string();
            commits.push(hash);
        }
        (pasta, commits)
    }
    #[test]
    fn curva_de_6_pontos_com_deltas_e_verificada() {
        let (_pasta, commits) = repo_com_8_commits();
        let repo = _pasta.path().to_path_buf();
        let pedido = Pedido {
            repo,
            de: commits[0].clone(),
            ate: commits[7].clone(),
            pontos: 6,
            resultado_final: 7.0,
            tolerancia: 0.000001,
        };
        let curva = medir(&pedido, &LeNtxt).expect("medir");
        assert_eq!(curva.pontos.len(), 6);
        assert!(curva.verificada);
        assert_eq!(curva.repontuado, 0);
        assert_eq!(curva.pontos[0].nota, Some(0.0));
        assert_eq!(curva.pontos[0].delta, None);
        assert_eq!(curva.pontos[5].nota, Some(7.0));
        assert!(curva.pontos[1].delta.is_some());
        assert!(curva.pontos.iter().all(|p| p.erro.is_none()));
    }
    #[test]
    fn final_diferente_nao_verifica_apos_2_repontuacoes() {
        let (_pasta, commits) = repo_com_8_commits();
        let repo = _pasta.path().to_path_buf();
        let pedido = Pedido {
            repo,
            de: commits[0].clone(),
            ate: commits[7].clone(),
            pontos: 6,
            resultado_final: 99.0,
            tolerancia: 0.000001,
        };
        let curva = medir(&pedido, &LeNtxt).expect("medir");
        assert!(!curva.verificada);
        assert_eq!(curva.repontuado, 2);
        assert_eq!(curva.pontos[5].nota, Some(7.0));
    }
    #[test]
    fn pontuador_instavel_acerta_na_segunda() {
        let (_pasta, commits) = repo_com_8_commits();
        let repo = _pasta.path().to_path_buf();
        let pedido = Pedido {
            repo,
            de: commits[0].clone(),
            ate: commits[7].clone(),
            pontos: 6,
            resultado_final: 7.0,
            tolerancia: 0.000001,
        };
        // Falha nos 5 primeiros pontos e na primeira medida do último.
        let instavel = Instavel {
            falhas: 6,
            chamadas: AtomicUsize::new(0),
        };
        let curva = medir(&pedido, &instavel).expect("medir");
        assert!(curva.verificada);
        assert_eq!(curva.repontuado, 1);
    }
    #[test]
    fn nenhuma_copia_sobra_apos_medir() {
        let (_pasta, commits) = repo_com_8_commits();
        let repo = _pasta.path().to_path_buf();
        let pedido = Pedido {
            repo: repo.clone(),
            de: commits[0].clone(),
            ate: commits[7].clone(),
            pontos: 6,
            resultado_final: 7.0,
            tolerancia: 0.000001,
        };
        let _ = medir(&pedido, &LeNtxt).expect("medir");
        let saida = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .arg("worktree")
            .arg("list")
            .output()
            .expect("worktree list");
        let texto = String::from_utf8_lossy(&saida.stdout);
        assert_eq!(texto.lines().count(), 1, "sobrou worktree: {texto}");
    }
    #[test]
    fn por_comando_nao_enxerga_variavel_do_pai() {
        let pasta = tempfile::tempdir().expect("tempdir");
        std::env::set_var("ZYLOS_TESTE_SECRETO", "valor-do-pai");
        let pontuador = PorComando {
            comando: vec![
                "sh".to_string(),
                "-c".to_string(),
                "if [ -n \"$ZYLOS_TESTE_SECRETO\" ]; then echo 'nota: 1'; else echo 'nota: 0'; fi"
                    .to_string(),
            ],
            prefixo: "nota:".to_string(),
            limite: Duration::from_secs(10),
        };
        let nota = pontuador.pontuar(pasta.path()).expect("pontuar");
        assert_eq!(nota, 0.0);
        std::env::remove_var("ZYLOS_TESTE_SECRETO");
    }
    #[test]
    fn escolher_mantem_extremos_e_nao_repete() {
        let commits: Vec<String> = (0..10).map(|i| format!("c{i}")).collect();
        let escolhidos = escolher(&commits, 6);
        assert_eq!(escolhidos.len(), 6);
        assert_eq!(escolhidos.first().map(String::as_str), Some("c0"));
        assert_eq!(escolhidos.last().map(String::as_str), Some("c9"));
        let unicos: std::collections::HashSet<_> = escolhidos.iter().collect();
        assert_eq!(unicos.len(), escolhidos.len());
        // Menos commits que n: todos.
        assert_eq!(escolher(&commits[..3], 6).len(), 3);
    }
    #[test]
    fn markdown_mostra_nao_verificada_e_extremos() {
        let curva = Curva {
            pontos: vec![
                Ponto {
                    commit: "aaaa1111bbbb".to_string(),
                    quando: "2026-01-01T00:00:00+00:00".to_string(),
                    assunto: "primeiro".to_string(),
                    nota: Some(1.0),
                    delta: None,
                    erro: None,
                },
                Ponto {
                    commit: "cccc2222dddd".to_string(),
                    quando: "2026-01-02T00:00:00+00:00".to_string(),
                    assunto: "segundo".to_string(),
                    nota: Some(3.0),
                    delta: Some(2.0),
                    erro: None,
                },
            ],
            resultado_final: 3.0,
            verificada: false,
            repontuado: 2,
            avisos: vec!["menos de 6 pontos: 2 ponto(s) medido(s)".to_string()],
        };
        let texto = curva.markdown();
        assert!(texto.contains("NÃO VERIFICADA"));
        assert!(texto.contains("Mais ajudou"));
        assert!(!texto.contains("Mais atrapalhou"));
        assert!(texto.contains("1.000000"));
        assert!(texto.contains("+2.000000"));
    }
    #[test]
    fn por_comando_erro_sem_nota() {
        let pasta = tempfile::tempdir().expect("tempdir");
        let pontuador = PorComando {
            comando: vec![
                "sh".to_string(),
                "-c".to_string(),
                "echo sem-nota; exit 3".to_string(),
            ],
            prefixo: "nota:".to_string(),
            limite: Duration::from_secs(10),
        };
        let erro = pontuador.pontuar(pasta.path()).expect_err("deve falhar");
        assert!(erro.contains("3"));
    }
    #[test]
    fn por_comando_so_vale_a_ultima_nota() {
        let pasta = tempfile::tempdir().expect("tempdir");
        let rodar = |fala: &str| {
            let comando = vec!["sh".to_string(), "-c".to_string(), format!("echo {fala}")];
            let prefixo = "nota:".to_string();
            let limite = Duration::from_secs(10);
            PorComando {
                comando,
                prefixo,
                limite,
            }
            .pontuar(pasta.path())
        };
        assert_eq!(rodar("nota: 1; echo nota: 2"), Ok(2.0));
        assert!(rodar("nota: 5; echo nota: NaN").is_err());
        assert!(rodar("nota: 5; echo nota: falhou").is_err());
    }
}
