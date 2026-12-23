//! 33.15, lote 2: as peças reais (executor do runbook YAML, juiz e redator por modelo, ensaio)
//! no ciclo de verdade. Só o shell e o modelo são falsos.

use std::path::Path;
use std::sync::Mutex;

use serde_json::{json, Value};
use zylos_documentos::correcao::{Ciclo, Executor, Juiz, PassoExecutado, Situacao};
use zylos_documentos::metodo::{interrogar, RegistroEmMemoria};
use zylos_documentos::pecas::{
    json_da_resposta, Comando, EnsaioRunbook, ExecutorRunbook, JuizModelo, Modelo, RedatorModelo,
    SISTEMA_JUIZ,
};
use zylos_documentos::{Incidente, Indice};

fn escrever(raiz: &Path, rel: &str, c: &str) {
    let p = raiz.join(rel);
    std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
    std::fs::write(p, c).expect("gravar");
}

const YAML: &str = r#"metadata:
  name: zylos-backup
  version: "1.0"
  trigger: backup_falhou
  audience: ["sre"]
  estimated_duration_minutes: 5
  tags: ["backup"]
preconditions:
  - check: "tem cargo"
    command: "cargo --version"
    expected: "exit_code:0"
steps:
  - id: copiar
    action: execute
    command: "cargo run -p zylos-cli --bin backup-velho"
    on_success: conferir
    on_failure: abort
  - id: avisar
    action: notify
    command: "echo aviso"
  - id: conferir
    action: validate
    command: "ls backups"
validation: []
rollback: []
"#;

fn repo(yaml: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().expect("tmp");
    let r = d.path();
    let esq = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/soar/runbook-schema.yaml"),
    )
    .expect("esquema");
    escrever(r, "docs/soar/runbook-schema.yaml", &esq);
    escrever(
        r,
        "Cargo.toml",
        "[workspace]\nmembers = [\"apps/zylos-cli\"]\n",
    );
    escrever(
        r,
        "apps/zylos-cli/Cargo.toml",
        "[package]\nname = \"zylos-cli\"\n",
    );
    escrever(r, "apps/zylos-cli/src/main.rs", "fn main() {}\n");
    escrever(
        r,
        "runbooks/rb-zylos-backup.md",
        "# Backup do zylos\n\n## Backup falhou\n\n```\ncargo run -p zylos-cli --bin backup-velho\n```\n",
    );
    escrever(r, "docs/soar/runbooks/zylos-backup.runbook.yaml", yaml);
    d
}

/// Shell falso: o binário velho não existe; o resto sai com 0. Guarda o que rodou.
#[derive(Default)]
struct ShellFalso {
    rodou: Mutex<Vec<String>>,
}
impl Comando for ShellFalso {
    async fn rodar(&self, id: &str, comando: &str, _t: u64) -> PassoExecutado {
        self.rodou.lock().expect("lock").push(comando.to_string());
        let velho = comando.contains("backup-velho");
        PassoExecutado {
            id: id.into(),
            comando: comando.into(),
            saida: if velho {
                "error: no bin target named `backup-velho`".into()
            } else {
                "ok".into()
            },
            codigo: Some(if velho { 101 } else { 0 }),
            ok: !velho,
        }
    }
}

/// Modelo falso: o juiz aponta o passo que falhou e inventa outro achado com código; o redator
/// troca o binário nos dois arquivos que recebeu.
struct ModeloFalso;
impl Modelo for ModeloFalso {
    async fn completar(&self, sistema: &str, texto: &str) -> Result<String, String> {
        if sistema == SISTEMA_JUIZ {
            return Ok(format!(
                "```json\n{}\n```",
                json!({
                    "resolvido": false,
                    "motivo": "o binário backup-velho não existe",
                    "achados": [
                        {"titulo": "binário velho", "comando": "cargo run -p zylos-cli --bin backup-velho"},
                        {"titulo": "inventado", "comando": "rm -rf /tmp/x", "codigo": 1}
                    ]
                })
            ));
        }
        let v: Value = serde_json::from_str(texto).map_err(|e| e.to_string())?;
        let correcoes: Vec<Value> = v["arquivos"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| {
                json!({
                    "caminho": a["caminho"],
                    "novo": a["conteudo"].as_str().unwrap_or_default()
                        .replace("--bin backup-velho", "--bin zylos-cli -- backup"),
                })
            })
            .collect();
        Ok(json!({ "correcoes": correcoes }).to_string())
    }
}

fn inc() -> Incidente {
    Incidente {
        id: "inc-77".into(),
        titulo: "Backup noturno falhou".into(),
        categoria: "backup_falhou".into(),
        origem: "monitor".into(),
        severidade: "alta".into(),
        descricao: String::new(),
    }
}

#[tokio::test]
async fn executor_segue_o_grafo_e_para_no_abort() {
    let d = repo(YAML);
    let sh = ShellFalso::default();
    let ex = ExecutorRunbook {
        raiz: d.path(),
        comando: &sh,
    }
    .executar_texto(YAML)
    .await;
    assert!(!ex.ok, "{ex:?}");
    assert_eq!(
        *sh.rodou.lock().expect("lock"),
        vec![
            "cargo --version",
            "cargo run -p zylos-cli --bin backup-velho"
        ]
    );
    assert_eq!(ex.achados().len(), 1);
    assert_eq!(ex.achados()[0].codigo, Some(101));
    assert!(ex.resumo.contains("abort"), "{}", ex.resumo);
}

#[tokio::test]
async fn comando_arriscado_e_passo_humano_param_sem_rodar() {
    let arriscado = YAML.replace("cargo run -p zylos-cli --bin backup-velho", "rm -rf $ALVO");
    let d = repo(&arriscado);
    let sh = ShellFalso::default();
    let ex = ExecutorRunbook {
        raiz: d.path(),
        comando: &sh,
    }
    .executar_texto(&arriscado)
    .await;
    assert!(!ex.ok);
    assert!(ex.resumo.contains("confirmação"), "{}", ex.resumo);
    assert!(!sh
        .rodou
        .lock()
        .expect("lock")
        .iter()
        .any(|c| c.contains("rm ")));
    assert!(ex.achados().is_empty(), "parar não é falha provada");

    let humano = YAML.replace(
        "    on_success: conferir\n",
        "    on_success: conferir\n    human_approval_required: true\n",
    );
    let ex = ExecutorRunbook {
        raiz: d.path(),
        comando: &sh,
    }
    .executar_texto(&humano)
    .await;
    assert!(
        !ex.ok && ex.resumo.contains("pede uma pessoa"),
        "{}",
        ex.resumo
    );
    assert!(ex.achados().is_empty());
}

#[tokio::test]
async fn juiz_nao_inventa_prova() {
    let d = repo(YAML);
    let sh = ShellFalso::default();
    let ind = Indice::montar(d.path());
    let doc = ind
        .documento("docs/soar/runbooks/zylos-backup.runbook.yaml")
        .expect("doc")
        .clone();
    let exec = ExecutorRunbook {
        raiz: d.path(),
        comando: &sh,
    }
    .executar(&doc, &inc())
    .await;
    let v = JuizModelo {
        modelo: &ModeloFalso,
        raiz: d.path(),
    }
    .julgar(&doc, &inc(), &exec)
    .await;
    assert_eq!(v.achados.len(), 2);
    let real = &v.achados[0];
    assert_eq!(real.codigo, Some(101));
    assert!(
        real.saida.contains("no bin target"),
        "saída vem da execução"
    );
    let inventado = &v.achados[1];
    assert_eq!(
        inventado.codigo, None,
        "achado sem passo executado fica sem prova"
    );
    assert!(!inventado.provado());
}

#[tokio::test]
async fn ciclo_com_pecas_reais_corrige_e_ensaia() {
    let d = repo(YAML);
    let r = d.path();
    let indice = Indice::montar(r);
    let reg = RegistroEmMemoria::default();
    let sh = ShellFalso::default();
    let ciclo = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorRunbook {
            raiz: r,
            comando: &sh,
        },
        juiz: &JuizModelo {
            modelo: &ModeloFalso,
            raiz: r,
        },
        redator: &RedatorModelo {
            modelo: &ModeloFalso,
        },
        ensaio: &EnsaioRunbook {
            raiz: r,
            comando: &sh,
        },
        registro: &reg,
        gravar: true,
    };
    let rel = ciclo.rodar(&inc()).await;
    assert!(
        matches!(rel.situacao, Situacao::Corrigido { .. }),
        "{:#?}",
        rel.situacao
    );
    assert_eq!(rel.recusados.len(), 1, "o achado inventado foi recusado");
    let ens = rel.ensaio.clone().expect("ensaio").expect("ensaio ok");
    assert!(ens.contains("todos ok"), "{ens}");
    // O ensaio rodou o comando novo.
    assert!(sh
        .rodou
        .lock()
        .expect("lock")
        .iter()
        .any(|c| c.contains("--bin zylos-cli -- backup")));
    let y = std::fs::read_to_string(r.join("docs/soar/runbooks/zylos-backup.runbook.yaml"))
        .expect("yaml");
    assert!(y.contains("--bin zylos-cli -- backup"));
}

#[tokio::test]
async fn sem_falha_provada_nao_corrige() {
    // Sem YAML executável (só o .md): nada roda, nada provado, nada muda.
    let d = repo(YAML);
    let r = d.path();
    std::fs::remove_file(r.join("docs/soar/runbooks/zylos-backup.runbook.yaml")).expect("rm");
    let indice = Indice::montar(r);
    let reg = RegistroEmMemoria::default();
    let sh = ShellFalso::default();
    let antes = std::fs::read_to_string(r.join("runbooks/rb-zylos-backup.md")).expect("md");
    let rel = Ciclo {
        raiz: r,
        indice: &indice,
        executor: &ExecutorRunbook {
            raiz: r,
            comando: &sh,
        },
        juiz: &JuizModelo {
            modelo: &ModeloFalso,
            raiz: r,
        },
        redator: &RedatorModelo {
            modelo: &ModeloFalso,
        },
        ensaio: &EnsaioRunbook {
            raiz: r,
            comando: &sh,
        },
        registro: &reg,
        gravar: false,
    }
    .rodar_em(&inc(), Some("runbooks/rb-zylos-backup.md"))
    .await;
    match &rel.situacao {
        Situacao::NaoCorrigido { motivo } => assert!(motivo.contains("nada provado"), "{motivo}"),
        s => panic!("{s:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(r.join("runbooks/rb-zylos-backup.md")).expect("md"),
        antes
    );
}

#[test]
fn json_dentro_de_texto() {
    #[derive(serde::Deserialize)]
    struct X {
        a: u8,
    }
    let x: X = json_da_resposta("claro! ```json\n{\"a\": 3}\n``` pronto").expect("json");
    assert_eq!(x.a, 3);
    assert!(json_da_resposta::<X>("sem json").is_none());
}

#[tokio::test]
async fn juiz_prova_com_o_passo_que_falhou_quando_o_comando_se_repete() {
    use zylos_documentos::correcao::Execucao;
    let d = repo(YAML);
    let ind = Indice::montar(d.path());
    let doc = ind
        .documento("docs/soar/runbooks/zylos-backup.runbook.yaml")
        .expect("doc")
        .clone();
    let cmd = "cargo run -p zylos-cli --bin backup-velho";
    let exec = Execucao {
        ok: false,
        resumo: "x".into(),
        passos: vec![
            PassoExecutado {
                id: "pre1".into(),
                comando: cmd.into(),
                saida: "ok".into(),
                codigo: Some(0),
                ok: true,
            },
            PassoExecutado {
                id: "copiar".into(),
                comando: cmd.into(),
                saida: "no bin target".into(),
                codigo: Some(101),
                ok: false,
            },
        ],
    };
    let v = JuizModelo {
        modelo: &ModeloFalso,
        raiz: d.path(),
    }
    .julgar(&doc, &inc(), &exec)
    .await;
    assert_eq!(v.achados[0].codigo, Some(101));
}

#[test]
fn caminho_fora_da_raiz_e_recusado() {
    use zylos_documentos::pecas::caminho_dentro;
    assert!(caminho_dentro("docs/soar/runbooks/a.runbook.yaml"));
    assert!(!caminho_dentro("/etc/a.runbook.yaml"));
    assert!(!caminho_dentro("../segredo.runbook.yaml"));
    assert!(!caminho_dentro("docs/../../x.runbook.yaml"));
}

/// Máquina sem executor de bash: nada roda.
struct ShellAusente;
impl Comando for ShellAusente {
    async fn rodar(&self, id: &str, comando: &str, _t: u64) -> PassoExecutado {
        PassoExecutado {
            id: id.into(),
            comando: comando.into(),
            saida: "nenhum executor de código disponível para bash".into(),
            codigo: None,
            ok: false,
        }
    }
}

/// O juiz diz que a falha é do ambiente, mas aponta o passo; conta os pedidos ao redator.
#[derive(Default)]
struct ModeloAmbiente {
    pedidos_ao_redator: Mutex<usize>,
}
impl Modelo for ModeloAmbiente {
    async fn completar(&self, sistema: &str, _texto: &str) -> Result<String, String> {
        if sistema != SISTEMA_JUIZ {
            *self.pedidos_ao_redator.lock().expect("lock") += 1;
            return Err("o redator não devia ser chamado".into());
        }
        Ok(json!({
            "resolvido": false,
            "motivo": "a falha não vem do documento, vem do ambiente",
            "achados": [{
                "titulo": "o passo copiar falhou",
                "comando": "cargo run -p zylos-cli --bin backup-velho"
            }]
        })
        .to_string())
    }
}

/// 33.15, rodada 4 do aceite: o passo sem bash virava achado provado com código -1.
#[tokio::test]
async fn passo_que_nao_rodou_nao_e_prova_nem_segue_o_on_failure() {
    let yaml = YAML
        .replace("on_failure: abort", "on_failure: avisar")
        .replace(
            "  - check: \"tem cargo\"\n    command: \"cargo --version\"\n    expected: \"exit_code:0\"\n",
            "",
        )
        .replace("preconditions:\n", "preconditions: []\n");
    let d = repo(&yaml);
    let ex = ExecutorRunbook {
        raiz: d.path(),
        comando: &ShellAusente,
    };
    let e = ex.executar_texto(&yaml).await;
    assert!(!e.ok);
    assert_eq!(e.passos.len(), 1, "{}", e.resumo);
    assert_eq!(e.passos[0].id, "copiar");
    assert!(e.resumo.contains("não rodou"), "{}", e.resumo);
    let (provados, recusados) = interrogar(e.achados());
    assert!(provados.is_empty());
    assert_eq!(recusados.len(), 1);

    let modelo = ModeloAmbiente::default();
    let indice = Indice::montar(d.path());
    let reg = RegistroEmMemoria::default();
    let rel = Ciclo {
        raiz: d.path(),
        indice: &indice,
        executor: &ex,
        juiz: &JuizModelo {
            modelo: &modelo,
            raiz: d.path(),
        },
        redator: &RedatorModelo { modelo: &modelo },
        ensaio: &EnsaioRunbook {
            raiz: d.path(),
            comando: &ShellAusente,
        },
        registro: &reg,
        gravar: true,
    }
    .rodar(&inc())
    .await;
    match &rel.situacao {
        Situacao::NaoCorrigido { motivo } => assert!(motivo.contains("não rodou"), "{motivo}"),
        s => panic!("{s:?}"),
    }
    assert!(rel.veredito.expect("veredito").achados.is_empty());
    assert_eq!(*modelo.pedidos_ao_redator.lock().expect("lock"), 0);
}
