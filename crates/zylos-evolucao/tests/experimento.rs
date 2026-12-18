//! Teste de aceitação do laço do experimento, com repositório git temporário.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use zylos_evolucao::experimento::alvo::Alvo;
use zylos_evolucao::experimento::blocos::Bloco;
use zylos_evolucao::experimento::git::{GitLocal, Repositorio};
use zylos_evolucao::experimento::laco::{
    ganho_percentual, rodar, tabela_markdown, Contexto, Desfecho, Propositor, Proposta, Revisor,
};

fn tem_git() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|s| s.status.success())
        .unwrap_or(false)
}

fn bloco(arquivo: &str, antes: &str, depois: &str) -> Bloco {
    Bloco {
        arquivo: arquivo.into(),
        antes: antes.into(),
        depois: depois.into(),
    }
}

fn proposta(descricao: &str, blocos: Vec<Bloco>) -> Proposta {
    Proposta {
        descricao: descricao.into(),
        blocos,
    }
}

fn git_args() -> Vec<&'static str> {
    vec![
        "-c",
        "user.name=teste",
        "-c",
        "user.email=t@t.invalid",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "core.autocrlf=false",
    ]
}

fn git_ok(raiz: &Path, args: &[&str]) {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(raiz);
    for a in git_args() {
        cmd.arg(a);
    }
    let saida = cmd.args(args).output().unwrap();
    assert!(
        saida.status.success(),
        "git {:?} falhou: {}",
        args,
        String::from_utf8_lossy(&saida.stderr)
    );
}

const MEDIR_SH: &str = "#!/bin/sh\nv=$(cat valor.txt)\nif [ \"$v\" = \"dormir\" ]; then sleep 5; fi\necho \"nota: $v\"\n";

const MEDIR_CMD: &str = "@echo off\r\nset /p v=<valor.txt\r\nif \"%v%\"==\"dormir\" ping -n 6 127.0.0.1 >nul\r\necho nota: %v%\r\n";

const ALVO_TOML_UNIX: &str = r#"
nome = "laco-teste"
objetivo = "deixe a nota menor"
comando = ["sh", "medir.sh"]
prefixo_nota = "nota:"
direcao = "menor"
tempo_limite_s = 2
max_tentativas = 7
editaveis = ["valor.txt"]
selados = ["medir.sh", "medir.cmd"]
"#;

const ALVO_TOML_WINDOWS: &str = r#"
nome = "laco-teste"
objetivo = "deixe a nota menor"
comando = ["cmd", "/C", '.\medir.cmd']
prefixo_nota = "nota:"
direcao = "menor"
tempo_limite_s = 2
max_tentativas = 7
editaveis = ["valor.txt"]
selados = ["medir.sh", "medir.cmd"]
"#;

struct PropositorRoteirizado {
    propostas: Mutex<VecDeque<Proposta>>,
}

impl PropositorRoteirizado {
    fn novo(propostas: Vec<Proposta>) -> Self {
        Self {
            propostas: Mutex::new(propostas.into_iter().collect()),
        }
    }
}

#[async_trait]
impl Propositor for PropositorRoteirizado {
    async fn propor(&self, _c: &Contexto<'_>) -> Result<Proposta, String> {
        let mut fila = self.propostas.lock().unwrap();
        fila.pop_front()
            .ok_or_else(|| "acabaram as propostas ensaiadas".to_string())
    }
}

struct RevisorTeimoso;

#[async_trait]
impl Revisor for RevisorTeimoso {
    async fn revisar(&self, c: &Contexto<'_>, _p: &Proposta) -> Result<(), String> {
        if c.tentativa == 7 {
            Err("não confio nesta mudança".into())
        } else {
            Ok(())
        }
    }
}

fn ler(caminho: &Path) -> String {
    std::fs::read_to_string(caminho).unwrap()
}

#[tokio::test]
async fn laco_rodando_as_sete_tentativas() {
    if !tem_git() {
        return;
    }
    let dir_raiz = tempfile::tempdir().unwrap();
    let raiz = dir_raiz.path();
    let dir_fora = tempfile::tempdir().unwrap();

    // arquivos do repositório: o editável e o script de medição selado
    let (nome_script, script, alvo_toml) = if cfg!(windows) {
        ("medir.cmd", MEDIR_CMD, ALVO_TOML_WINDOWS)
    } else {
        ("medir.sh", MEDIR_SH, ALVO_TOML_UNIX)
    };
    std::fs::write(raiz.join("valor.txt"), "10\n").unwrap();
    std::fs::write(raiz.join(nome_script), script).unwrap();
    // placeholder nos dois nomes, para o selo ver os dois selados presentes
    if cfg!(windows) {
        std::fs::write(raiz.join("medir.sh"), script).unwrap();
    } else {
        std::fs::write(raiz.join("medir.cmd"), MEDIR_CMD).unwrap();
    }

    let alvo_caminho: PathBuf = dir_fora.path().join("alvo.toml");
    std::fs::write(&alvo_caminho, alvo_toml).unwrap();
    let alvo = Alvo::ler(&alvo_caminho).unwrap();

    // repositório inicial limpo, com um commit
    git_ok(raiz, &["init", "-b", "main"]);
    git_ok(raiz, &["add", "-A"]);
    git_ok(raiz, &["commit", "-m", "inicial"]);

    let repo = GitLocal {
        raiz: raiz.to_path_buf(),
    };

    let propostas = vec![
        proposta("baixa a nota", vec![bloco("valor.txt", "10", "8")]),
        proposta("piora a nota", vec![bloco("valor.txt", "8", "9")]),
        proposta("quebra a nota", vec![bloco("valor.txt", "8", "x")]),
        proposta("mexe no selado", vec![bloco(nome_script, "sleep", "sleep")]),
        proposta("mexe fora da lista", vec![bloco("outro.txt", "", "novo")]),
        proposta("faz dormir", vec![bloco("valor.txt", "8", "dormir")]),
        proposta("volta ao oito", vec![bloco("valor.txt", "dormir", "8")]),
    ];
    let propositor = PropositorRoteirizado::novo(propostas);

    let pasta_saida = dir_fora.path().join("saida");
    let inicio = Instant::now();
    let r = rodar(
        &alvo,
        &alvo_caminho,
        &repo,
        raiz,
        &propositor,
        Some(&RevisorTeimoso),
        &pasta_saida,
    )
    .await
    .unwrap();
    // o script dorme 5 s na t6; o laço só fica rápido se matar no limite de 2 s
    assert!(
        inicio.elapsed() < Duration::from_secs(5),
        "o laço devia matar a medição no limite de 2 s, mas demorou {:?}",
        inicio.elapsed()
    );

    // desfechos esperados, na ordem
    let esperados = vec![
        Desfecho::Base,
        Desfecho::Mantida,
        Desfecho::Desfeita,
        Desfecho::Quebrou,
        Desfecho::Recusada {
            motivo: String::new(),
        },
        Desfecho::Recusada {
            motivo: String::new(),
        },
        Desfecho::Estourou,
        Desfecho::Recusada {
            motivo: String::new(),
        },
    ];
    assert_eq!(r.linhas.len(), 8);
    for (l, e) in r.linhas.iter().zip(&esperados) {
        match (&l.desfecho, e) {
            (Desfecho::Recusada { .. }, Desfecho::Recusada { .. }) => {}
            (a, b) => assert_eq!(a, b, "linha {} inesperada", l.n),
        }
    }
    assert_eq!(r.base, 10.0);
    assert_eq!(r.melhor, 8.0);
    assert!((ganho_percentual(&r) - 20.0).abs() < 1e-9);

    // o valor ficou em 8 e o selado não mudou
    assert_eq!(ler(&raiz.join("valor.txt")), "8\n");
    assert_eq!(ler(&raiz.join(nome_script)), script);
    assert!(!raiz.join("outro.txt").exists());

    // ramo com exatamente 1 commit de experimento
    assert_eq!(repo.ramo_atual().unwrap(), r.ramo);
    let log = Command::new("git")
        .arg("-C")
        .arg(raiz)
        .args(["log", "--format=%s"])
        .output()
        .unwrap();
    let mensagens = String::from_utf8_lossy(&log.stdout);
    let n_experimento = mensagens
        .lines()
        .filter(|l| l.starts_with("experimento "))
        .count();
    assert_eq!(n_experimento, 1, "log: {}", mensagens);

    // tsv: cabeçalho + 8 linhas (base + 7 tentativas)
    let tsv = ler(&pasta_saida.join("resultados.tsv"));
    assert_eq!(tsv.lines().count(), 1 + 8, "tsv: {}", tsv);
    assert!(tsv.starts_with("n\tcommit\tnota\tmelhor\tdesfecho\tdescricao\n"));

    // relatório json serializado
    let json = ler(&pasta_saida.join("relatorio.json"));
    assert!(json.contains("\"ramo\""), "json: {}", json);

    // tabela markdown: cabeçalho + separador + uma linha por tentativa
    let t = tabela_markdown(&r);
    assert_eq!(t.lines().count(), 10, "tabela: {}", t);
    assert!(t.contains("mantida"), "tabela: {}", t);
    assert!(t.contains("passou do tempo"), "tabela: {}", t);
    assert!(t.contains("recusada: o revisor recusou"), "tabela: {}", t);
}

/// Repositório git temporário com `valor.txt` (a nota), `extra.txt` (código que não
/// muda a nota) e o script de medição selado. Devolve (raiz, fora, alvo, caminho do alvo).
fn preparar(extra_toml: &str) -> (tempfile::TempDir, tempfile::TempDir, Alvo, PathBuf) {
    let dir_raiz = tempfile::tempdir().unwrap();
    let raiz = dir_raiz.path();
    let dir_fora = tempfile::tempdir().unwrap();
    let base = if cfg!(windows) {
        ALVO_TOML_WINDOWS
    } else {
        ALVO_TOML_UNIX
    };
    std::fs::write(raiz.join("valor.txt"), "10\n").unwrap();
    std::fs::write(raiz.join("extra.txt"), "a\nb\nc\nd\n").unwrap();
    std::fs::write(raiz.join("medir.sh"), MEDIR_SH).unwrap();
    std::fs::write(raiz.join("medir.cmd"), MEDIR_CMD).unwrap();
    let toml = base
        .replace(
            "editaveis = [\"valor.txt\"]",
            "editaveis = [\"valor.txt\", \"extra.txt\"]",
        )
        .replace("max_tentativas = 7", extra_toml);
    let alvo_caminho = dir_fora.path().join("alvo.toml");
    std::fs::write(&alvo_caminho, toml).unwrap();
    let alvo = Alvo::ler(&alvo_caminho).unwrap();
    git_ok(raiz, &["init", "-b", "main"]);
    git_ok(raiz, &["add", "-A"]);
    git_ok(raiz, &["commit", "-m", "inicial"]);
    (dir_raiz, dir_fora, alvo, alvo_caminho)
}

#[tokio::test]
async fn simplificacao_que_mantem_a_nota_fica() {
    if !tem_git() {
        return;
    }
    let (dir_raiz, dir_fora, alvo, alvo_caminho) = preparar("max_tentativas = 2");
    let raiz = dir_raiz.path();
    let repo = GitLocal {
        raiz: raiz.to_path_buf(),
    };
    let propositor = PropositorRoteirizado::novo(vec![
        proposta(
            "apaga código morto",
            vec![bloco("extra.txt", "b\nc\nd\n", "")],
        ),
        proposta(
            "acrescenta sem ganho",
            vec![bloco("extra.txt", "a\n", "a\nx\ny\n")],
        ),
    ]);
    let r = rodar(
        &alvo,
        &alvo_caminho,
        &repo,
        raiz,
        &propositor,
        None,
        &dir_fora.path().join("saida"),
    )
    .await
    .unwrap();
    assert_eq!(r.linhas[1].desfecho, Desfecho::Simplificada);
    assert_eq!(r.linhas[2].desfecho, Desfecho::Desfeita);
    assert_eq!(r.melhor, 10.0);
    assert_eq!(ler(&raiz.join("extra.txt")), "a\n");
    assert!(tabela_markdown(&r).contains("simplificada"));
}

/// Propõe sempre a mesma mudança (que piora a nota) e anota o que o laço pediu.
struct PropositorTeimoso {
    pedidos: Mutex<Vec<(u32, bool, usize)>>,
}

#[async_trait]
impl Propositor for PropositorTeimoso {
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String> {
        self.pedidos.lock().unwrap().push((
            c.tentativa,
            c.trocar_estrategia,
            c.ideias_tentadas.len(),
        ));
        Ok(proposta(
            "sobe para onze",
            vec![bloco("valor.txt", "10", "11")],
        ))
    }
}

#[tokio::test]
async fn ideia_repetida_troca_a_estrategia_antes_da_paciencia() {
    if !tem_git() {
        return;
    }
    let (dir_raiz, dir_fora, alvo, alvo_caminho) =
        preparar("max_tentativas = 20\npaciencia = 6\nempacou_em = 3");
    let raiz = dir_raiz.path();
    let repo = GitLocal {
        raiz: raiz.to_path_buf(),
    };
    let propositor = PropositorTeimoso {
        pedidos: Mutex::new(Vec::new()),
    };
    let r = rodar(
        &alvo,
        &alvo_caminho,
        &repo,
        raiz,
        &propositor,
        None,
        &dir_fora.path().join("saida"),
    )
    .await
    .unwrap();
    assert_eq!(r.linhas[1].desfecho, Desfecho::Desfeita);
    assert_eq!(
        r.linhas[2].desfecho,
        Desfecho::Recusada {
            motivo: "ideia repetida da tentativa 1".into()
        }
    );
    // A troca de estratégia vem na tentativa 3, antes de a paciência (6) parar o laço.
    assert_eq!(r.trocas_de_estrategia.first(), Some(&3));
    let pedidos = propositor.pedidos.lock().unwrap().clone();
    assert_eq!(pedidos[0], (1, false, 0));
    assert!(pedidos[2].1, "{pedidos:?}");
    assert!(pedidos[2].2 >= 2, "{pedidos:?}");
    // 6 rodadas sem ganho e o laço para: base + 6 tentativas.
    assert_eq!(r.linhas.len(), 7);
}
