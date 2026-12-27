//! F39.7 — o portão entre a memória proposta sozinha e a gravada, com git de verdade.

use std::sync::Arc;

use zylos_evolucao::{
    Acao, Desfecho, ErroEvolucao, Escrita, EstadoProposta, Evolucao, LivroEmMemoria, Mudanca,
    Nivel, Origem, Pastas, Politica,
};

const A: &str = "memoria/ana/memorias.md";
const INICIO: &str = "# Memórias\n\n- [preferencia 1.00] prefere respostas curtas (2026-12-01)\n";

fn abrir() -> (tempfile::TempDir, Evolucao) {
    let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let politica = Politica {
        nivel: Nivel::Sozinho,
    };
    let livro = Arc::new(LivroEmMemoria::default());
    let ev = ok(Evolucao::abrir(Pastas::na_casa(t.path()), politica, livro));
    (t, ev)
}

fn ok<T>(r: Result<T, ErroEvolucao>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

async fn propor(ev: &Evolucao, caminho: &str, texto: &str, confianca: Option<f64>) -> Desfecho {
    let m = Mudanca {
        origem: Origem::automatica("revisor-memoria"),
        motivo: "Revisor guarda 1 memória(s) da execução e1".into(),
        acao: None,
        escritas: vec![Escrita::texto(caminho, texto)],
    };
    ok(ev
        .propor_com_confianca(Acao::MemoriaPropria, m, confianca)
        .await)
}

fn ler(ev: &Evolucao, caminho: &str) -> String {
    ok(ev.conhecimento().ler(caminho)).unwrap_or_default()
}

fn pendentes(ev: &Evolucao) -> Vec<String> {
    ok(ev.propostas())
        .into_iter()
        .filter(|p| p.estado == EstadoProposta::Pendente)
        .map(|p| p.id)
        .collect()
}

#[tokio::test]
async fn a_linha_boa_entra_e_a_parecida_espera_a_pessoa() {
    let (_t, ev) = abrir();
    propor(&ev, A, INICIO, None).await;
    let boa = "- [fato 0.50] o escritório fica em Vitória (2026-12-02)\n";
    let parecida = "- [preferencia 1.00] prefere respostas longas (2026-12-02)\n";
    let d = propor(&ev, A, &format!("{INICIO}{parecida}{boa}"), None).await;
    assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
    assert_eq!(ler(&ev, A), format!("{INICIO}{boa}"));

    // A mesma linha noutro dia não pergunta de novo.
    let outro_dia = parecida.replace("12-02", "12-03");
    let d = propor(&ev, A, &format!("{INICIO}{boa}{outro_dia}"), None).await;
    assert_eq!(d, Desfecho::SemMudanca);

    // O sim da pessoa junta só a linha dela ao que o arquivo tem agora.
    let ids = pendentes(&ev);
    assert_eq!(ids.len(), 1);
    ok(ev.aprovar(&ids[0], "ana").await);
    assert_eq!(ler(&ev, A), format!("{INICIO}{boa}{parecida}"));
}

#[tokio::test]
async fn recusar_uma_linha_nao_cala_as_outras() {
    let (_t, ev) = abrir();
    propor(&ev, A, INICIO, None).await;
    let parecida = format!("{INICIO}- prefere respostas longas\n");
    let d = propor(&ev, A, &parecida, None).await;
    let Desfecho::Pendente { proposta } = d else {
        panic!("devia esperar a pessoa: {d:?}");
    };
    ok(ev.rejeitar(&proposta, "ana"));
    assert_eq!(propor(&ev, A, &parecida, None).await, Desfecho::SemMudanca);
    // Reescrever o arquivo inteiro também não traz a linha recusada de volta.
    let reescrito = format!(
        "# Outro título\n{}",
        parecida.trim_start_matches("# Memórias\n")
    );
    propor(&ev, A, &reescrito, None).await;
    let gravado = ler(&ev, A);
    assert!(gravado.starts_with("# Outro título"), "{gravado}");
    assert!(!gravado.contains("longas"), "{gravado}");
    let d = propor(
        &ev,
        A,
        &format!("{INICIO}- trabalha com inventários\n"),
        None,
    )
    .await;
    assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
}

#[tokio::test]
async fn repetida_na_pasta_nao_grava_e_outro_tenant_nao_conta() {
    let (_t, ev) = abrir();
    propor(&ev, A, INICIO, None).await;
    let igual = "- Prefere respostas curtas.\n";
    let d = propor(&ev, "memoria/ana/gostos.md", igual, None).await;
    assert_eq!(d, Desfecho::SemMudanca);
    let d = propor(&ev, "memoria/bia/memorias.md", igual, None).await;
    assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
}

#[tokio::test]
async fn pouca_confianca_espera_e_corrigir_ou_tirar_linha_passa() {
    let (_t, ev) = abrir();
    let d = propor(&ev, A, INICIO, Some(0.84)).await;
    assert!(matches!(d, Desfecho::Pendente { .. }), "{d:?}");
    assert_eq!(ler(&ev, A), "");

    let (_t, ev) = abrir();
    let d = propor(&ev, A, INICIO, Some(0.85)).await;
    assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
    let trocada = INICIO.replace("curtas", "bem curtas");
    for texto in [trocada.as_str(), "# Memórias\n"] {
        let d = propor(&ev, A, texto, None).await;
        assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
        assert_eq!(ler(&ev, A), texto);
    }
}
