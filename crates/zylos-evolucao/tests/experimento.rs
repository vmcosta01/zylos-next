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
    ganho_percentual, rodar, tabela_markdown, Bots, Contexto, Desfecho, Estrategista, Propositor,
    Proposta, Relatorio, Revisor,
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
        ..Default::default()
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
medicao = "exata"
sem_conferencia = "a nota é o próprio valor"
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
medicao = "exata"
sem_conferencia = "a nota é o próprio valor"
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
        Bots {
            propositor: &propositor,
            revisor: Some(&RevisorTeimoso),
            estrategista: None,
        },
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
    assert_eq!(t.lines().count(), 12, "tabela: {}", t);
    assert!(t.contains("\nConfirmado: "), "tabela: {}", t);
    assert!(r.pronto_para_pr());
    assert!(t.contains("mantida"), "tabela: {}", t);
    assert!(t.contains("passou do tempo"), "tabela: {}", t);
    assert!(t.contains("recusada: o revisor recusou"), "tabela: {}", t);
}

/// Propositor falso que insiste na mesma ideia até receber uma direção nova (F43.17).
struct PropositorTeimoso;

#[async_trait]
impl Propositor for PropositorTeimoso {
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String> {
        Ok(match c.direcao {
            None => proposta("baixa para nove", vec![bloco("valor.txt", "10", "9")]),
            Some(_) => proposta("baixa para sete", vec![bloco("valor.txt", "9", "7")]),
        })
    }
}

struct EstrategistaFixo;

#[async_trait]
impl Estrategista for EstrategistaFixo {
    async fn novas_direcoes(&self, _c: &Contexto<'_>, _motivo: &str) -> Result<String, String> {
        Ok("tente sete".into())
    }
}

/// Repositório git temporário com o valor e o script de medição; devolve o alvo.
fn montar_repo(raiz: &Path, fora: &Path) -> (Alvo, PathBuf) {
    let (nome_script, script, alvo_toml) = if cfg!(windows) {
        ("medir.cmd", MEDIR_CMD, ALVO_TOML_WINDOWS)
    } else {
        ("medir.sh", MEDIR_SH, ALVO_TOML_UNIX)
    };
    std::fs::write(raiz.join("valor.txt"), "10\n").unwrap();
    std::fs::write(raiz.join(nome_script), script).unwrap();
    if cfg!(windows) {
        std::fs::write(raiz.join("medir.sh"), script).unwrap();
    } else {
        std::fs::write(raiz.join("medir.cmd"), MEDIR_CMD).unwrap();
    }
    let caminho = fora.join("alvo.toml");
    std::fs::write(&caminho, alvo_toml).unwrap();
    git_ok(raiz, &["init", "-b", "main"]);
    git_ok(raiz, &["add", "-A"]);
    git_ok(raiz, &["commit", "-m", "inicial"]);
    (Alvo::ler(&caminho).unwrap(), caminho)
}

#[tokio::test]
async fn ideia_repetida_troca_estrategia_antes_da_paciencia() {
    if !tem_git() {
        return;
    }
    let dir_raiz = tempfile::tempdir().unwrap();
    let raiz = dir_raiz.path();
    let dir_fora = tempfile::tempdir().unwrap();
    let (alvo, caminho) = montar_repo(raiz, dir_fora.path());
    let alvo = Alvo {
        max_tentativas: 4,
        paciencia: Some(5),
        ..alvo
    };
    let repo = GitLocal {
        raiz: raiz.to_path_buf(),
    };
    let r = rodar(
        &alvo,
        &caminho,
        &repo,
        raiz,
        Bots {
            propositor: &PropositorTeimoso,
            revisor: None,
            estrategista: Some(&EstrategistaFixo),
        },
        &dir_fora.path().join("saida"),
    )
    .await
    .unwrap();

    // 1 mantida, 2 e 3 recusadas por repetição, troca depois da 3, 4 mantida na direção nova
    assert_eq!(r.trocas.len(), 1, "{:?}", r.trocas);
    assert_eq!(r.trocas[0].apos_tentativa, 3);
    assert!(r.trocas[0].motivo.contains("repetiu"), "{:?}", r.trocas);
    assert_eq!(r.trocas[0].direcao, "tente sete");
    assert_eq!(r.linhas[4].desfecho, Desfecho::Mantida);
    assert_eq!(r.melhor, 7.0);
    assert!(tabela_markdown(&r).contains("Troca de estratégia depois da tentativa 3"));
}

#[tokio::test]
async fn paciencia_para_sem_ganho() {
    if !tem_git() {
        return;
    }
    let dir_raiz = tempfile::tempdir().unwrap();
    let raiz = dir_raiz.path();
    let dir_fora = tempfile::tempdir().unwrap();
    let (alvo, caminho) = montar_repo(raiz, dir_fora.path());
    let alvo = Alvo {
        max_tentativas: 10,
        paciencia: Some(3),
        ..alvo
    };
    let repo = GitLocal {
        raiz: raiz.to_path_buf(),
    };
    let r = rodar(
        &alvo,
        &caminho,
        &repo,
        raiz,
        Bots {
            propositor: &PropositorTeimoso,
            revisor: None,
            estrategista: None,
        },
        &dir_fora.path().join("saida"),
    )
    .await
    .unwrap();
    // base, 1 mantida e 3 repetidas: a paciência de 3 para antes da quinta
    assert_eq!(r.linhas.len(), 5, "{:?}", r.linhas);
    assert!(r.trocas.is_empty());
}

/// F65.9: guarda o que o propositor viu na memória na primeira chamada.
struct PropositorQueLembra {
    nome: String,
    propostas: Mutex<VecDeque<Proposta>>,
    viu_na_primeira: Mutex<Option<Vec<String>>>,
}

#[async_trait]
impl Propositor for PropositorQueLembra {
    fn nome(&self) -> String {
        self.nome.clone()
    }
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String> {
        let mut viu = self.viu_na_primeira.lock().unwrap();
        if viu.is_none() {
            *viu = Some(c.memoria.iter().map(|t| t.propositor.clone()).collect());
        }
        self.propostas
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| "acabaram".to_string())
    }
}

fn repo_de_teste() -> (tempfile::TempDir, String, &'static str) {
    let d = tempfile::tempdir().unwrap();
    let raiz = d.path();
    let (nome_script, script) = if cfg!(windows) {
        ("medir.cmd", MEDIR_CMD)
    } else {
        ("medir.sh", MEDIR_SH)
    };
    std::fs::write(raiz.join("valor.txt"), "10\n").unwrap();
    std::fs::write(raiz.join("medir.sh"), MEDIR_SH).unwrap();
    std::fs::write(raiz.join("medir.cmd"), MEDIR_CMD).unwrap();
    git_ok(raiz, &["init", "-b", "main"]);
    git_ok(raiz, &["add", "-A"]);
    git_ok(raiz, &["commit", "-m", "inicial"]);
    let _ = script;
    (
        d,
        nome_script.into(),
        if cfg!(windows) {
            ALVO_TOML_WINDOWS
        } else {
            ALVO_TOML_UNIX
        },
    )
}

#[tokio::test]
async fn modelo_trocado_retoma_da_memoria_antes_da_primeira_acao() {
    if !tem_git() {
        return;
    }
    let fora = tempfile::tempdir().unwrap();
    let saida = fora.path().join("saida");
    let alvo_caminho = fora.path().join("alvo.toml");

    // Noite 1, modelo A: uma tentativa com hipótese e um palpite.
    let (d1, _, toml) = repo_de_teste();
    std::fs::write(&alvo_caminho, toml).unwrap();
    let alvo = Alvo::ler(&alvo_caminho).unwrap();
    let a = PropositorQueLembra {
        nome: "modelo-a".into(),
        propostas: Mutex::new(
            vec![
                Proposta {
                    problema: "nota alta".into(),
                    porque: "valor menor dá nota menor".into(),
                    previsao: Some(8.0),
                    ..proposta("baixa", vec![bloco("valor.txt", "10", "8")])
                },
                proposta("chute", vec![bloco("valor.txt", "8", "9")]),
            ]
            .into(),
        ),
        viu_na_primeira: Mutex::new(None),
    };
    let repo1 = GitLocal {
        raiz: d1.path().to_path_buf(),
    };
    rodar(
        &alvo,
        &alvo_caminho,
        &repo1,
        d1.path(),
        Bots {
            propositor: &a,
            revisor: None,
            estrategista: None,
        },
        &saida,
    )
    .await
    .unwrap();
    assert_eq!(a.viu_na_primeira.lock().unwrap().as_deref(), Some(&[][..]));
    let manha = ler(&saida.join("manha.md"));
    let palpites = manha.find("## Palpites").unwrap();
    let hipoteses = manha.find("## Com hipótese").unwrap();
    let chute = manha.find("chute").expect("o palpite aparece");
    assert!(palpites < chute && chute < hipoteses, "{manha}");
    assert!(manha.contains("nota alta"), "{manha}");

    // Noite 2, modelo B, outro clone: antes da primeira ação já vê o que A tentou.
    let (d2, _, _) = repo_de_teste();
    let b = PropositorQueLembra {
        nome: "modelo-b".into(),
        propostas: Mutex::new(VecDeque::new()),
        viu_na_primeira: Mutex::new(None),
    };
    let repo2 = GitLocal {
        raiz: d2.path().to_path_buf(),
    };
    rodar(
        &alvo,
        &alvo_caminho,
        &repo2,
        d2.path(),
        Bots {
            propositor: &b,
            revisor: None,
            estrategista: None,
        },
        &saida,
    )
    .await
    .unwrap();
    let viu = b.viu_na_primeira.lock().unwrap().clone().unwrap();
    assert!(
        viu.iter().filter(|p| *p == "modelo-a").count() >= 2,
        "o modelo B viu: {viu:?}"
    );
}

/// F98: a nota tem ruído e o programa tem um resultado a conferir.
#[cfg(unix)]
mod prova {
    use super::*;

    /// A nota é a primeira palavra de `valor.txt` vezes um ruído de até 2%; a segunda é o
    /// resultado. Com `manhoso`, a mudança só é rápida nas primeiras 7 execuções.
    const RUIDOSO: &str = r#"#!/bin/sh
read v resultado modo < valor.txt
if [ "$modo" = "manhoso" ]; then
  echo x >> "$CONTADOR"
  [ "$(wc -l < "$CONTADOR")" -gt 7 ] && v=1000
fi
r=$(od -An -N2 -tu2 /dev/urandom)
echo "id $r"
echo "resultado: $resultado"
echo "nota: $((v * (1000 + r % 20)))"
"#;

    const ALVO: &str = r#"
nome = "ruidoso"
objetivo = "deixe a nota menor"
comando = ["sh", "medir.sh"]
prefixo_nota = "nota:"
prefixo_resultado = "resultado:"
direcao = "menor"
tempo_limite_s = 20
editaveis = ["valor.txt"]
selados = ["medir.sh"]
"#;

    async fn noite(propostas: Vec<Proposta>) -> (tempfile::TempDir, tempfile::TempDir, Relatorio) {
        let (repo_dir, fora) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let raiz = repo_dir.path();
        let contador = fora.path().join("contador").display().to_string();
        std::fs::write(raiz.join("valor.txt"), "1000 42\nlinha\nlinha\n").unwrap();
        std::fs::write(
            raiz.join("medir.sh"),
            RUIDOSO.replace("$CONTADOR", &contador),
        )
        .unwrap();
        git_ok(raiz, &["init", "-b", "main"]);
        git_ok(raiz, &["add", "-A"]);
        git_ok(raiz, &["commit", "-m", "inicial"]);
        let caminho = fora.path().join("alvo.toml");
        std::fs::write(&caminho, ALVO).unwrap();
        let alvo = Alvo {
            max_tentativas: propostas.len() as u32,
            empacou_apos: 0,
            ..Alvo::ler(&caminho).unwrap()
        };
        let r = rodar(
            &alvo,
            &caminho,
            &GitLocal {
                raiz: raiz.to_path_buf(),
            },
            raiz,
            Bots {
                propositor: &PropositorRoteirizado::novo(propostas),
                revisor: None,
                estrategista: None,
            },
            &fora.path().join("saida"),
        )
        .await
        .unwrap();
        // A cópia do original some no fim.
        assert!(!fora.path().join("saida/original").exists());
        (repo_dir, fora, r)
    }

    #[tokio::test]
    async fn so_fica_o_ganho_provado_com_o_mesmo_resultado() {
        let (raiz, _fora, r) = noite(vec![
            proposta(
                "não muda nada",
                vec![bloco("valor.txt", "1000 42", "1000 42 x")],
            ),
            proposta(
                "rápido e errado",
                vec![bloco("valor.txt", "1000 42", "500 41")],
            ),
            proposta(
                "rápido e certo",
                vec![bloco("valor.txt", "1000 42", "700 42")],
            ),
            proposta("mais curto", vec![bloco("valor.txt", "linha\nlinha\n", "")]),
            proposta(
                "bem mais lento",
                vec![bloco("valor.txt", "700 42", "1400 42")],
            ),
        ])
        .await;
        let d: Vec<&Desfecho> = r.linhas.iter().map(|l| &l.desfecho).collect();
        assert!(matches!(d[1], Desfecho::NaoProvada { .. }), "{d:?}");
        assert!(
            matches!(d[2], Desfecho::ResultadoMudou { motivo } if motivo.contains("41")),
            "{d:?}"
        );
        assert_eq!(d[3], &Desfecho::Mantida);
        assert_eq!(d[4], &Desfecho::Simplificada);
        assert!(
            matches!(d[5], Desfecho::NaoProvada { motivo } if motivo.contains("claramente pior")),
            "{d:?}"
        );
        assert_eq!(r.linhas[3].prova.unwrap().vitorias, 7);
        assert!(r.ruido_pct > 0.0 && r.ruido_pct < 5.0, "{}", r.ruido_pct);
        assert!(r.menor_ganho_pct >= 3.0 && r.menor_ganho_pct <= 15.0);
        assert!(r.pronto_para_pr());
        let g = ganho_percentual(&r);
        assert!((25.0..35.0).contains(&g), "{g}");
        assert_eq!(ler(&raiz.path().join("valor.txt")), "700 42\n");
    }

    /// Uma medição que depende da pasta não serve, e a noite para antes de gastar tentativa.
    #[tokio::test]
    async fn medicao_que_depende_da_pasta_para_a_noite() {
        let (repo_dir, fora) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let raiz = repo_dir.path();
        let medir = "case $PWD in */original) v=1200;; *) v=1000;; esac\n\
                     echo resultado: 1; echo nota: $((v + $(od -An -N1 -tu1 /dev/urandom) / 20))\n";
        std::fs::write(raiz.join("valor.txt"), "1\n").unwrap();
        std::fs::write(raiz.join("medir.sh"), medir).unwrap();
        git_ok(raiz, &["init", "-b", "main"]);
        git_ok(raiz, &["add", "-A"]);
        git_ok(raiz, &["commit", "-m", "inicial"]);
        let caminho = fora.path().join("alvo.toml");
        std::fs::write(&caminho, ALVO).unwrap();
        let saida = fora.path().join("saida");
        // Sobra de uma noite interrompida: uma cópia pela metade não atrapalha.
        std::fs::create_dir_all(saida.join("original")).unwrap();
        std::fs::write(saida.join("original/.git"), "gitdir: /nada\n").unwrap();
        let erro = rodar(
            &Alvo::ler(&caminho).unwrap(),
            &caminho,
            &GitLocal {
                raiz: raiz.to_path_buf(),
            },
            raiz,
            Bots {
                propositor: &PropositorRoteirizado::novo(vec![]),
                revisor: None,
                estrategista: None,
            },
            &saida,
        )
        .await
        .unwrap_err();
        assert!(erro.contains("em cada pasta"), "{erro}");
        assert!(!saida.join("original").exists());
    }

    #[tokio::test]
    async fn ganho_que_nao_se_repete_nao_vira_pr() {
        let (_raiz, fora, r) = noite(vec![proposta(
            "ganho que some",
            vec![bloco("valor.txt", "1000 42", "500 42 manhoso")],
        )])
        .await;
        assert_eq!(r.linhas[1].desfecho, Desfecho::Mantida);
        assert!(!r.pronto_para_pr(), "{:?}", r.confirmacao);
        assert!(tabela_markdown(&r).contains("NÃO confirmado"));
        assert!(ler(&fora.path().join("saida/manha.md")).contains("NÃO confirmado"));
    }
}
