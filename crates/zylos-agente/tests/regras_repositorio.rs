//! Regras do repositório e pré-commit (F25.1i), com um cérebro de roteiro.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::{SecaoAprovacao, SecaoProgramador};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

#[derive(Default)]
struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
    sistemas: Mutex<Vec<String>>,
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        s: &str,
        _m: &[Mensagem],
        _f: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.sistemas.lock().unwrap().push(s.to_string());
        Ok(self
            .respostas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim")))
    }
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn chamar(id: &str, nome: &str, a: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// `codigo.executar` falso: sai com 1 quando `src/lib.rs` tem "TODO" (o "lint" do repo).
struct Lint(Perfil, Arc<Mutex<Vec<Value>>>);

#[async_trait]
impl Ferramenta for Lint {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.1.lock().unwrap().push(a);
        let t = std::fs::read_to_string(ctx.pasta_trabalho.as_ref().unwrap().join("src/lib.rs"))
            .unwrap_or_default();
        let ruim = t.contains("TODO");
        Ok(Saida::texto(if ruim {
            "lint: TODO proibido"
        } else {
            "lint ok"
        })
        .com_dados(json!({"codigo_saida": i32::from(ruim)})))
    }
}

/// `git.commit` falso: conta os commits.
struct Commit(Perfil, Arc<Mutex<u32>>);

#[async_trait]
impl Ferramenta for Commit {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        *self.1.lock().unwrap() += 1;
        Ok(Saida::texto("commit feito"))
    }
}

fn esquema() -> Value {
    json!({"type": "object", "additionalProperties": true})
}

fn resultados(e: &Execucao) -> Vec<(String, bool)> {
    e.mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, erro, .. } => Some((
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                *erro,
            )),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn le_as_regras_da_raiz_e_da_subpasta_e_o_pre_commit_barra() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("AGENTS.md"),
        "Mensagens de commit começam com feat: ou fix:.",
    )
    .unwrap();
    std::fs::create_dir_all(d.path().join("src")).unwrap();
    std::fs::write(d.path().join("src/CLAUDE.md"), "Nada de TODO no código.").unwrap();

    let c = Arc::new(Roteiro::default());
    c.respostas.lock().unwrap().extend([
        chamar(
            "e1",
            "arquivos.escrever",
            json!({"caminho": "src/lib.rs", "conteudo": "// TODO\n"}),
        ),
        chamar("c1", "git.commit", json!({"mensagem": "feat: lib"})),
        chamar(
            "e2",
            "arquivos.escrever",
            json!({"caminho": "src/lib.rs", "conteudo": "pub fn um() -> u8 { 1 }\n"}),
        ),
        chamar("c2", "git.commit", json!({"mensagem": "feat: lib"})),
        texto("Pronto."),
    ]);
    let lint_args = Arc::new(Mutex::new(Vec::new()));
    let commits = Arc::new(Mutex::new(0));
    let mut r = Registro::com_nativas();
    r.registrar_arc(Arc::new(Lint(
        Perfil::novo(
            "codigo.executar",
            "Roda código.",
            esquema(),
            Efeito::EscritaLocal,
        ),
        lint_args.clone(),
    )))
    .unwrap();
    r.registrar_arc(Arc::new(Commit(
        Perfil::novo("git.commit", "Faz commit.", esquema(), Efeito::EscritaLocal),
        commits.clone(),
    )))
    .unwrap();
    let a = Agente::novo(c.clone(), r).com_pasta_fixa(d.path());
    let mut e = Execucao::nova(PedidoExecucao {
        bot: "dev".into(),
        sistema: "Você programa.".into(),
        tarefa: "Crie a lib e faça o commit".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    let prog = SecaoProgramador {
        regras: true,
        pre_commit: vec!["cargo clippy -- -D warnings".into()],
        ..Default::default()
    };
    e.ganchos = prog.ganchos_pre_commit();
    e.programador = Some(prog);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);

    // A regra da raiz foi para o prompt de sistema desde a primeira volta.
    let s = c.sistemas.lock().unwrap();
    assert!(s[0].contains("# Regras do repositório") && s[0].contains("feat: ou fix:"));
    assert!(
        !s[0].contains("Nada de TODO"),
        "a da subpasta só entra quando o agente chega lá"
    );
    // A da subpasta foi junto do resultado da primeira escrita em src/ (uma vez só).
    let r = resultados(&e);
    assert!(
        r[0].0.contains("src/CLAUDE.md") && r[0].0.contains("Nada de TODO"),
        "{r:?}"
    );
    assert!(!r[2].0.contains("Nada de TODO"), "{r:?}");
    assert_eq!(e.regras_lidas, vec!["AGENTS.md", "src/CLAUDE.md"]);
    // O pré-commit barrou o primeiro commit (TODO) e deixou o segundo.
    assert!(
        r[1].1 && r[1].0.contains("Pré-commit") && r[1].0.contains("TODO proibido"),
        "{r:?}"
    );
    assert!(!r[3].1, "{r:?}");
    assert_eq!(*commits.lock().unwrap(), 1);
    let l = lint_args.lock().unwrap();
    assert_eq!(l.len(), 2);
    assert_eq!(
        l[0],
        json!({"linguagem": "bash", "codigo": "cargo clippy -- -D warnings"})
    );
}

#[tokio::test]
async fn sem_regras_ligadas_nada_entra() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("AGENTS.md"), "Regra secreta.").unwrap();
    let c = Arc::new(Roteiro::default());
    c.respostas.lock().unwrap().push_back(texto("ok"));
    let a = Agente::novo(c.clone(), Registro::com_nativas()).com_pasta_fixa(d.path());
    let mut e = Execucao::nova(PedidoExecucao {
        bot: "dev".into(),
        sistema: "Você programa.".into(),
        tarefa: "x".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert!(!c.sistemas.lock().unwrap()[0].contains("Regra secreta"));
    assert!(e.regras_lidas.is_empty());
}
