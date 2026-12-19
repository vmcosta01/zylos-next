//! F37.2: o agente numa pasta fixa lê `ZYLOS.md`/`AGENTS.md`/`CLAUDE.md` da raiz no começo,
//! o `ZYLOS.md` de uma subpasta só quando toca nela, e as regras com `caminhos:` só quando
//! toca um arquivo que casa. O modelo é um roteiro que guarda o que recebeu.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

#[derive(Default)]
struct Roteiro {
    falas: Mutex<VecDeque<RespostaConversa>>,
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
        sistema: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.sistemas.lock().unwrap().push(sistema.to_string());
        Ok(self
            .falas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(RespostaConversa {
                partes: vec![Parte::texto("Pronto: li os arquivos pedidos.")],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            }))
    }
}

fn le(caminho: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: format!("ler-{caminho}"),
            nome: "arquivos.ler".into(),
            argumentos: json!({ "caminho": caminho }),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

fn escreve(p: &std::path::Path, rel: &str, texto: &str) {
    let c = p.join(rel);
    std::fs::create_dir_all(c.parent().unwrap()).unwrap();
    std::fs::write(c, texto).unwrap();
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "programador".into(),
        sistema: "Você programa.".into(),
        tarefa: "Leia o código.".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn resultados(e: &Execucao) -> Vec<String> {
    e.mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => Some(
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            _ => None,
        })
        .collect()
}

fn registro() -> Registro {
    let mut r = Registro::novo();
    for f in zylos_ferramentas::arquivos::todas() {
        r.registrar_arc(f).unwrap();
    }
    r
}

#[tokio::test]
async fn le_raiz_no_comeco_e_subpasta_ao_tocar() {
    let repo = tempfile::tempdir().unwrap();
    let casa = tempfile::tempdir().unwrap();
    let r = repo.path();
    escreve(casa.path(), "ZYLOS.md", "REGRA-DO-USUARIO");
    escreve(r, "AGENTS.md", "REGRA-AGENTS");
    escreve(r, "CLAUDE.md", "REGRA-CLAUDE");
    escreve(r, "ZYLOS.md", "REGRA-ZYLOS\n@docs/estilo.md");
    escreve(r, "docs/estilo.md", "REGRA-IMPORTADA");
    escreve(r, "crates/a/ZYLOS.md", "REGRA-DA-SUBPASTA");
    escreve(r, "crates/a/lib.rs", "fn a() {}");
    escreve(r, "crates/b/ZYLOS.md", "REGRA-NUNCA-TOCADA");
    escreve(
        r,
        ".zylos/regras/rust.md",
        "---\ncaminhos:\n  - \"crates/**/*.rs\"\n---\nREGRA-DE-RUST",
    );
    escreve(r, ".zylos/regras/geral.md", "REGRA-GERAL");

    let roteiro = Arc::new(Roteiro::default());
    roteiro
        .falas
        .lock()
        .unwrap()
        .extend([le("crates/a/lib.rs"), le("crates/a/lib.rs")]);
    let agente = Agente::novo(roteiro.clone(), registro())
        .com_pasta_fixa(r)
        .com_instrucoes(instrucoes::Origens {
            raiz: Some(r.to_path_buf()),
            casa: Some(casa.path().to_path_buf()),
        });
    let e = agente.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);

    // Começo: usuário, AGENTS, CLAUDE, ZYLOS (o mais específico por último), importado, regra
    // sem caminho. Nada das subpastas nem da regra de Rust.
    let sistema = roteiro.sistemas.lock().unwrap()[0].clone();
    let ordem: Vec<usize> = [
        "Você programa.",
        "REGRA-DO-USUARIO",
        "REGRA-AGENTS",
        "REGRA-CLAUDE",
        "REGRA-ZYLOS",
        "REGRA-IMPORTADA",
        "REGRA-GERAL",
    ]
    .iter()
    .map(|t| {
        sistema
            .find(t)
            .unwrap_or_else(|| panic!("falta {t}:\n{sistema}"))
    })
    .collect();
    assert!(ordem.windows(2).all(|w| w[0] < w[1]), "{sistema}");
    for t in ["REGRA-DA-SUBPASTA", "REGRA-NUNCA-TOCADA", "REGRA-DE-RUST"] {
        assert!(!sistema.contains(t), "{t} entrou cedo:\n{sistema}");
    }

    // Ao tocar crates/a/lib.rs: a subpasta e a regra de Rust chegam com o resultado, uma vez.
    let res = resultados(&e);
    assert_eq!(res.len(), 2);
    assert!(res[0].contains("REGRA-DA-SUBPASTA"), "{}", res[0]);
    assert!(res[0].contains("REGRA-DE-RUST"), "{}", res[0]);
    assert!(res[0].contains("fn a() {}"), "{}", res[0]);
    assert!(!res[1].contains("REGRA-DA-SUBPASTA"), "repetiu: {}", res[1]);
    assert!(!res.iter().any(|t| t.contains("REGRA-NUNCA-TOCADA")));
    // O sistema não muda depois (o cache de prompt continua valendo).
    let sistemas = roteiro.sistemas.lock().unwrap();
    assert!(sistemas.iter().all(|s| s == &sistemas[0]));
    assert!(e.instrucoes_iniciais);
    // Começo: usuário, AGENTS, CLAUDE, ZYLOS, importado, regra geral. Tocadas: subpasta e regra.
    assert_eq!(
        e.instrucoes_carregadas.len(),
        6,
        "{:?}",
        e.instrucoes_carregadas
    );
    assert_eq!(e.instrucoes_tocadas.len(), 2, "{:?}", e.instrucoes_tocadas);
    // A execução gravada (checkpoint) leva a lista e volta igual.
    let v: Value = serde_json::to_value(&e).unwrap();
    let de_volta: Execucao = serde_json::from_value(v).unwrap();
    assert_eq!(de_volta.instrucoes_carregadas, e.instrucoes_carregadas);
    assert_eq!(de_volta.instrucoes_tocadas, e.instrucoes_tocadas);
}

#[tokio::test]
async fn sem_origens_nada_muda() {
    let repo = tempfile::tempdir().unwrap();
    escreve(repo.path(), "ZYLOS.md", "REGRA-ZYLOS");
    let roteiro = Arc::new(Roteiro::default());
    let agente = Agente::novo(roteiro.clone(), registro()).com_pasta_fixa(repo.path());
    let e = agente.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(roteiro.sistemas.lock().unwrap()[0], "Você programa.");
    assert!(!e.instrucoes_iniciais);
    assert!(e.instrucoes_carregadas.is_empty());
}

#[tokio::test]
async fn bifurcacao_nao_repete_o_comeco() {
    let repo = tempfile::tempdir().unwrap();
    escreve(repo.path(), "ZYLOS.md", "REGRA-ZYLOS");
    let origens = instrucoes::Origens {
        raiz: Some(repo.path().to_path_buf()),
        casa: None,
    };
    let roteiro = Arc::new(Roteiro::default());
    let agente = Agente::novo(roteiro.clone(), registro())
        .com_pasta_fixa(repo.path())
        .com_instrucoes(origens);
    let primeira = agente.executar(pedido(), CancellationToken::new()).await;
    // Uma cópia (como a bifurcação do gateway faz) roda de novo pelo `executar_existente`.
    let mut copia = primeira.clone();
    copia.estado = EstadoExecucao::Pendente;
    agente
        .executar_existente(&mut copia, CancellationToken::new())
        .await;
    assert_eq!(
        copia.sistema.matches("REGRA-ZYLOS").count(),
        1,
        "{}",
        copia.sistema
    );
}

/// F60.8: um ZYLOS.local.md troca só a seção de testes do ZYLOS.md e envolve o resto; a pilha
/// diz o que aconteceu com cada arquivo.
#[test]
fn camadas_trocam_secao_e_pilha_relata() {
    let d = tempfile::tempdir().unwrap();
    escreve(
        d.path(),
        "ZYLOS.md",
        "# Projeto\n\n## Testes\nrode tudo\n\n## Estilo\nsem tabs\n",
    );
    escreve(
        d.path(),
        "ZYLOS.local.md",
        "---\nmodo: trocar\nsecao: Testes\n---\nrode só o crate meu",
    );
    let fontes = instrucoes::do_inicio(Some(d.path()), None, &mut Vec::new());
    let bloco = instrucoes::bloco(&fontes, false);
    assert!(bloco.contains("rode só o crate meu"), "{bloco}");
    assert!(!bloco.contains("rode tudo"), "{bloco}");
    assert!(bloco.contains("sem tabs"), "{bloco}");
    assert!(!bloco.contains("modo: trocar"), "{bloco}");

    let (_, pilha) = instrucoes::pilha_do_inicio(Some(d.path()), None);
    assert_eq!(pilha.relatorio[0].origem, "ZYLOS.md");
    assert_eq!(
        pilha.relatorio[0].estados,
        [camadas::Estado::SecaoTrocada {
            secao: "Testes".into(),
            por: "ZYLOS.local.md".into()
        }]
    );
}
