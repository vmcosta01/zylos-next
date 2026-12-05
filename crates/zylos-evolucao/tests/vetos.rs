//! 38.7 parte H: vetos travam repropostas, mesmo com outras palavras.

use std::sync::Arc;

use zylos_evolucao::autonomia::{Acao, Nivel, Politica};
use zylos_evolucao::conhecimento::{Escrita, Mudanca, Origem};
use zylos_evolucao::evolucao::{Desfecho, EstadoProposta, Evolucao, LivroEmMemoria, Pastas};

fn evolucao(casa: &tempfile::TempDir) -> Evolucao {
    Evolucao::abrir(
        Pastas::na_casa(casa.path()),
        Politica {
            nivel: Nivel::Observar,
        },
        Arc::new(LivroEmMemoria::default()),
    )
    .expect("abrir evolução")
}

fn mudanca_automatica(motivo: &str, caminho: &str) -> Mudanca {
    Mudanca {
        origem: Origem::Automatica {
            componente: "curador".to_string(),
        },
        motivo: motivo.to_string(),
        acao: None,
        escritas: vec![Escrita::texto(caminho, "conteúdo")],
    }
}

/// Recusa uma proposta pendente (a política em Observar sempre pede aprovação).
async fn recusar(ev: &Evolucao, motivo: &str, caminho: &str) {
    let d = ev
        .propor(Acao::Arquivar, mudanca_automatica(motivo, caminho))
        .await
        .expect("propor");
    let id = match d {
        Desfecho::Pendente { proposta } => proposta,
        outro => panic!("esperava Pendente, veio {outro:?}"),
    };
    let p = ev.rejeitar(&id, "Victor").expect("rejeitar");
    assert_eq!(p.estado, EstadoProposta::Rejeitada);
}

#[tokio::test]
async fn veto_trava_reproposta_mesmo_parafraseada() {
    // (motivo recusado, nova proposta, passa?)
    // 10 pares de paráfrase (false) e 5 ideias diferentes de verdade (true).
    let casos = [
        (
            "Arquivar skills antigas que ninguém usa",
            "Mover para o arquivo as skills sem uso há muito tempo",
            false,
        ),
        (
            "Arquivar skills antigas que ninguém usa",
            "Colocar no arquivo as skills abandonadas",
            false,
        ),
        (
            "Limpar memórias duplicadas do caderno",
            "Remover memórias repetidas do caderno",
            false,
        ),
        (
            "Limpar memórias duplicadas do caderno",
            "Eliminar do caderno as memórias duplicadas",
            false,
        ),
        (
            "Reescrever a wiki de plugins com exemplos",
            "Atualizar a wiki de plugins com exemplos novos",
            false,
        ),
        (
            "Reescrever a wiki de plugins com exemplos",
            "Refazer a documentação da wiki sobre plugins",
            false,
        ),
        (
            "Corrigir o resumo diário que repete frases",
            "Arrumar o resumo diário que repete as mesmas frases",
            false,
        ),
        (
            "Ajustar o índice da wiki que está desatualizado",
            "Atualizar o índice velho da wiki",
            false,
        ),
        (
            "Padronizar os títulos das memórias de projetos",
            "Uniformizar os títulos das memórias de projeto",
            false,
        ),
        (
            "Mover notas soltas para a pasta de rascunhos",
            "Transferir as notas soltas para os rascunhos",
            false,
        ),
        // Ideias diferentes de verdade: passam.
        (
            "Arquivar skills antigas que ninguém usa",
            "Criar uma wiki sobre receitas de deploy",
            true,
        ),
        (
            "Limpar memórias duplicadas do caderno",
            "Documentar o fluxo de aprovação de skills",
            true,
        ),
        (
            "Reescrever a wiki de plugins com exemplos",
            "Arquivar skills antigas que ninguém usa",
            true,
        ),
        (
            "Corrigir o resumo diário que repete frases",
            "Criar um índice de memórias por projeto",
            true,
        ),
        (
            "Padronizar os títulos das memórias de projetos",
            "Escrever um guia de curadoria de skills",
            true,
        ),
    ];
    for (recusado, novo, passa) in casos {
        let casa = tempfile::tempdir().expect("pasta");
        let ev = evolucao(&casa);
        // Caminhos diferentes: só a ideia (o texto) pode ligar as duas propostas.
        recusar(&ev, recusado, "wiki/primeira.md").await;
        let d = ev
            .propor(Acao::Arquivar, mudanca_automatica(novo, "wiki/segunda.md"))
            .await
            .expect("propor de novo");
        if passa {
            assert!(
                !matches!(d, Desfecho::Recusada { .. }),
                "ideia diferente foi barrada: {novo}"
            );
        } else {
            assert!(
                matches!(d, Desfecho::Recusada { .. }),
                "ideia vetada passou: {novo}"
            );
        }
    }
}

#[tokio::test]
async fn origem_pessoa_nunca_e_barrada() {
    let casa = tempfile::tempdir().expect("pasta");
    let ev = evolucao(&casa);
    recusar(
        &ev,
        "Arquivar skills antigas que ninguém usa",
        "skills/arquivo/teste.md",
    )
    .await;
    let m = Mudanca {
        origem: Origem::Pessoa,
        motivo: "Mover para o arquivo as skills sem uso há muito tempo".to_string(),
        acao: None,
        escritas: vec![Escrita::texto("skills/arquivo/teste.md", "conteúdo")],
    };
    let d = ev.propor(Acao::Arquivar, m).await.expect("propor");
    assert!(matches!(d, Desfecho::Pendente { .. }));
}

#[tokio::test]
async fn veto_da_conversa_bloqueia_e_retirar_veto_livra() {
    let casa = tempfile::tempdir().expect("pasta");
    let ev = evolucao(&casa);

    let id = ev
        .vetar_ideia("Não arquivar skills antigas que ninguém usa", "Victor")
        .expect("vetar");
    let lista = ev.vetos().expect("listar");
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].id, id);

    let m = mudanca_automatica("Arquivar skills antigas sem uso", "skills/arquivo/teste.md");
    let d = ev.propor(Acao::Arquivar, m.clone()).await.expect("propor");
    assert!(matches!(d, Desfecho::Recusada { .. }));

    ev.retirar_veto(&id).expect("retirar veto");
    assert!(ev.vetos().expect("listar").is_empty());
    let d = ev.propor(Acao::Arquivar, m).await.expect("propor de novo");
    assert!(matches!(d, Desfecho::Pendente { .. }));
}
