//! 38.7 parte H: vetos travam repropostas, mesmo com outras palavras.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use zylos_agente::Cerebro;
use zylos_evolucao::autonomia::{Acao, Nivel, Politica};
use zylos_evolucao::conhecimento::{Escrita, Mudanca, Origem};
use zylos_evolucao::evolucao::{Desfecho, EstadoProposta, Evolucao, LivroEmMemoria, Pastas};
use zylos_evolucao::Revisor;
use zylos_pensar::conversa::{
    DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa, UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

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

/// (ideia recusada na conversa, o que a evolução propõe, é a mesma ideia?). As palavras erram
/// nestes dez: deixam passar os oito primeiros e barram os dois últimos.
const SO_O_MODELO_ACERTA: &[(&str, &str, bool)] = &[
    (
        "mandar resumo do dia por e-mail",
        "Enviar todo fim de tarde uma mensagem de correio eletrônico com o que aconteceu",
        true,
    ),
    (
        "apagar os rascunhos com mais de 30 dias",
        "Excluir minutas antigas, com mais de um mês",
        true,
    ),
    (
        "usar emojis nas mensagens para clientes",
        "Colocar carinhas nas respostas a clientes",
        true,
    ),
    (
        "criar um bot só para agenda",
        "Montar um assistente dedicado ao calendário",
        true,
    ),
    (
        "juntar as skills de planilha numa só",
        "Unificar as skills que mexem com Excel",
        true,
    ),
    (
        "guardar cópia das conversas na nuvem",
        "Fazer backup dos chats em servidor externo",
        true,
    ),
    (
        "trocar o modelo do bot de atendimento",
        "Substituir o LLM usado pelo robô que atende",
        true,
    ),
    (
        "resumir a memória toda semana",
        "Compactar as lembranças a cada sete dias",
        true,
    ),
    (
        "aumentar o limite de gasto por dia",
        "Avisar quando o gasto do dia passar da metade",
        false,
    ),
    (
        "trocar o modelo do bot de atendimento",
        "Deixar o bot de atendimento mais educado",
        false,
    ),
];

/// Modelo de mentira: acha na tabela a proposta que veio no pedido e responde o `n` da ideia
/// que ela repete. Com `fixa`, responde sempre aquele texto.
#[derive(Default)]
struct Juiz {
    fixa: Option<&'static str>,
    chamadas: AtomicUsize,
}

#[async_trait]
impl Cerebro for Juiz {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "juiz"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        let [Mensagem::Usuario { partes }] = mensagens else {
            panic!("esperava uma mensagem só, da pessoa");
        };
        let [Parte::Texto { texto }] = partes.as_slice() else {
            panic!("esperava só texto");
        };
        let pedido: serde_json::Value = serde_json::from_str(texto).expect("o pedido é um JSON");
        let proposta = pedido["proposta"].as_str().expect("proposta");
        let (vetada, _, mesma) = SO_O_MODELO_ACERTA
            .iter()
            .find(|(_, nova, _)| proposta.starts_with(nova))
            .expect("proposta da tabela");
        let n = pedido["recusadas"]
            .as_array()
            .expect("recusadas")
            .iter()
            .find(|r| *mesma && r["ideia"] == *vetada)
            .map_or(0, |r| r["n"].as_u64().expect("n"));
        let texto = self
            .fixa
            .map_or_else(|| format!("{{\"repete\": {n}}}"), str::to_string);
        Ok(RespostaConversa {
            partes: vec![Parte::texto(texto)],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: Some(UsoConversa::default()),
        })
    }
}

fn juiz(fixa: Option<&'static str>, preco: f64) -> (Revisor, Arc<Juiz>) {
    let j = Arc::new(Juiz {
        fixa,
        ..Juiz::default()
    });
    let revisor = Revisor {
        cerebro: j.clone(),
        tarifa: Arc::new(move |_, _, _, _| Some(preco)),
    };
    (revisor, j)
}

async fn barrada(ev: &Evolucao, nova: &str, juiz: &Revisor) -> bool {
    let d = ev
        .propor_julgando(
            Acao::Arquivar,
            mudanca_automatica(nova, "wiki/nova.md"),
            Some(juiz),
        )
        .await
        .expect("propor");
    matches!(d, Desfecho::Recusada { .. })
}

/// Defeito 262: a ideia vetada voltava escrita com outras palavras, e uma ideia diferente sobre
/// o mesmo assunto era barrada.
#[tokio::test]
async fn com_modelo_a_ideia_reescrita_e_barrada_e_a_diferente_passa() {
    for (vetada, nova, mesma) in SO_O_MODELO_ACERTA {
        let casa = tempfile::tempdir().expect("pasta");
        let ev = evolucao(&casa);
        ev.vetar_ideia(vetada, "Victor").expect("vetar");
        // Outra ideia recusada, para o número da resposta ter de apontar a certa.
        ev.vetar_ideia("mudar a cor da tela de entrada", "Victor")
            .expect("vetar");
        let (revisor, j) = juiz(None, 0.001);
        assert_eq!(barrada(&ev, nova, &revisor).await, *mesma, "{nova}");
        assert_eq!(j.chamadas.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn sem_resposta_que_preste_valem_as_palavras() {
    let (vetada, nova, _) = SO_O_MODELO_ACERTA[8];
    // Fora do formato, número que não existe e chamada que não cabe no teto do dia.
    for (fixa, preco, chamadas) in [
        (Some("não sei"), 0.001, 1),
        (Some("{\"repete\": 7}"), 0.001, 1),
        (None, 99.0, 0),
    ] {
        let casa = tempfile::tempdir().expect("pasta");
        let ev = evolucao(&casa);
        ev.vetar_ideia(vetada, "Victor").expect("vetar");
        let (revisor, j) = juiz(fixa, preco);
        assert!(barrada(&ev, nova, &revisor).await, "{fixa:?}");
        assert_eq!(j.chamadas.load(Ordering::SeqCst), chamadas, "{fixa:?}");
    }
}

#[tokio::test]
async fn texto_igual_ou_nada_recusado_nao_gasta_modelo() {
    let casa = tempfile::tempdir().expect("pasta");
    let ev = evolucao(&casa);
    let (revisor, j) = juiz(None, 0.001);
    let (vetada, nova, _) = SO_O_MODELO_ACERTA[0];
    assert!(!barrada(&ev, nova, &revisor).await);
    ev.vetar_ideia(vetada, "Victor").expect("vetar");
    assert!(barrada(&ev, "Mandar resumo do dia, por E-MAIL.", &revisor).await);
    assert_eq!(j.chamadas.load(Ordering::SeqCst), 0);
}
