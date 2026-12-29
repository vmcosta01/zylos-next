//! F37.15 parte 2 + F58.4: `agente.delegar` com `isolar` dá ao subagente uma cópia própria do repositório, que volta pela quarentena.

use std::collections::VecDeque;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
    UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro(Mutex<VecDeque<RespostaConversa>>);

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(RespostaConversa {
                partes: vec![Parte::texto("fim")],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: Some(UsoConversa::default()),
            }))
    }
}

fn delegar(id: &str, tarefa: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "agente.delegar".into(),
            argumentos: json!({"tarefa": tarefa, "isolar": true}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    }
}

/// A filha "escreve" `<tarefa>.txt` na pasta que recebeu (se a tarefa pede).
struct DelegadorQueEscreve(Mutex<Vec<subagentes::PedidoDelegacao>>);

#[async_trait]
impl subagentes::Delegador for DelegadorQueEscreve {
    async fn iniciar(&self, p: subagentes::PedidoDelegacao) -> Result<String, String> {
        let w = p.worktree.clone().ok_or("sem worktree")?;
        if p.tarefa.starts_with("escreva") {
            std::fs::write(Path::new(&w.pasta).join(format!("{}.txt", p.tarefa)), "x").unwrap();
        }
        let mut l = self.0.lock().unwrap();
        l.push(p);
        Ok(format!("filha-{}", l.len()))
    }
    async fn esperar(&self, id: &str, _: CancellationToken) -> subagentes::Delegado {
        subagentes::Delegado {
            execucao_id: id.into(),
            estado: EstadoExecucao::Concluida,
            resposta: Some("feito".into()),
            erro: None,
            gasto: Gasto::default(),
            segundos_parado: 0.0,
            sem_testar: false,
            fontes_lidas: Vec::new(),
        }
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn texto_do_resultado(e: &Execucao, id: &str) -> String {
    e.mensagens
        .iter()
        .find_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } if id_chamada == id => Some(format!("{partes:?}")),
            _ => None,
        })
        .unwrap()
}

#[tokio::test]
async fn subagente_isolado_trabalha_na_propria_worktree_e_devolve_a_branch() {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q"]);
    std::fs::write(d.path().join("a.txt"), "um").unwrap();
    git(d.path(), &["add", "-A"]);
    git(d.path(), &["commit", "-q", "-m", "inicio"]);
    let cerebro = Arc::new(Roteiro(Mutex::new(
        vec![delegar("d1", "escreva-b"), delegar("d2", "so-leia")].into(),
    )));
    let dg = Arc::new(DelegadorQueEscreve(Mutex::new(vec![])));
    let a = Agente::novo(cerebro, Registro::com_embutidas())
        .com_pasta_fixa(d.path())
        .com_delegador(dg.clone(), 0);
    let p = PedidoExecucao {
        bot: "teste".into(),
        sistema: "s".into(),
        tarefa: "divida".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = a.executar(p, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let pedidos = dg.0.lock().unwrap();
    let w1 = pedidos[0].worktree.clone().unwrap();
    assert!(w1.pasta.contains(".zylos"), "{}", w1.pasta);
    // A filha que escreveu deixou um commit na branch dela; a pasta do pai não mudou.
    let t1 = texto_do_resultado(&e, "d1");
    assert!(t1.contains(&format!("git merge {}", w1.branch)), "{t1}");
    assert!(!d.path().join("escreva-b.txt").exists());
    git(d.path(), &["merge", "-q", &w1.branch]);
    assert!(d.path().join("escreva-b.txt").exists());
    // A que não mudou nada não deixa worktree nem branch.
    let w2 = pedidos[1].worktree.clone().unwrap();
    assert!(texto_do_resultado(&e, "d2").contains("não mudou nenhum arquivo"));
    assert!(!Path::new(&w2.pasta).exists());
}

#[tokio::test]
async fn isolar_sem_repositorio_volta_erro() {
    let d = tempfile::tempdir().unwrap();
    let cerebro = Arc::new(Roteiro(Mutex::new(vec![delegar("d1", "x")].into())));
    let dg = Arc::new(DelegadorQueEscreve(Mutex::new(vec![])));
    let a = Agente::novo(cerebro, Registro::com_embutidas())
        .com_pasta_fixa(d.path())
        .com_delegador(dg.clone(), 0);
    let p = PedidoExecucao {
        bot: "teste".into(),
        sistema: "s".into(),
        tarefa: "t".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let e = a.executar(p, CancellationToken::new()).await;
    assert!(texto_do_resultado(&e, "d1").contains("repositório git"));
    assert!(dg.0.lock().unwrap().is_empty());
}
