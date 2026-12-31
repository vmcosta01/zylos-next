//! 93.15 e 93.16: a arte sai no tamanho pedido, com a marca, sem texto cortado e com contraste;
//! trocar a marca muda a próxima arte sem mudar o pedido. Pula sem Chrome.
#![cfg(feature = "navegador")]

use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};
use zylos_browser::cdp::achar_executavel;
use zylos_ferramentas::marca::{ferramentas, Marcas};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{arte, Contexto, Ferramenta, Saida};

struct Mesa {
    pasta: tempfile::TempDir,
    todas: Vec<Arc<dyn Ferramenta>>,
}

impl Mesa {
    fn nova() -> Self {
        let pasta = tempfile::tempdir().unwrap();
        let marcas = Marcas::nova(pasta.path().join("casa"));
        std::fs::create_dir(pasta.path().join("trabalho")).unwrap();
        let mut todas = ferramentas(&marcas);
        let nada = |_: &str| None;
        todas.push(arte::ferramenta(
            Sessoes::travadas_do_ambiente(&nada, OpcoesWeb::do_ambiente(&nada)),
            marcas,
        ));
        Self { pasta, todas }
    }

    fn arquivo(&self, nome: &str) -> std::path::PathBuf {
        self.pasta.path().join("trabalho").join(nome)
    }

    async fn usar(&self, nome: &str, a: Value) -> Result<Saida, String> {
        let ctx = Contexto {
            pasta_trabalho: Some(self.arquivo("")),
            ..Default::default()
        };
        let f = self.todas.iter().find(|f| f.perfil().nome == nome).unwrap();
        f.executar(a, &ctx).await.map_err(|e| e.to_string())
    }

    async fn guardar(&self, primaria: &str, texto: &str) {
        let a = json!({
            "cores": {"primaria": primaria, "texto": texto, "fundo": "#faf7f0"},
            "letra_titulo": "DejaVu Serif", "letra_texto": "DejaVu Sans"
        });
        self.usar("marca.guardar", a).await.unwrap();
    }
}

fn abrir(p: &Path) -> image::RgbImage {
    image::open(p).unwrap().to_rgb8()
}

#[tokio::test(flavor = "multi_thread")]
async fn artes_com_a_marca() {
    if achar_executavel().is_none() {
        eprintln!("sem Chrome: pulando");
        return;
    }
    let m = Mesa::nova();
    let pedido = |formato: &str, caminho: &str| {
        json!({
            "formato": formato, "caminho": caminho,
            "titulo": "Quem tem direito ao auxílio-acidente?",
            "texto": "Explicamos o que diz a lei <e quando pedir>.",
            "contato": "OAB/ES 12.345"
        })
    };
    let sem = m.usar("arte.criar", pedido("post", "a.png")).await;
    assert!(sem.unwrap_err().contains("marca.guardar"));

    m.guardar("#0b3d2e", "#222222").await;
    for (formato, l, a) in [
        ("post", 1080, 1080),
        ("retrato", 1080, 1350),
        ("story", 1080, 1920),
        ("banner", 1200, 628),
        ("capa", 1640, 624),
        ("cartao", 1003, 650),
        ("folheto", 1747, 2481),
        ("cartaz", 2481, 3509),
    ] {
        let nome = format!("artes/{formato}.png");
        let s = m.usar("arte.criar", pedido(formato, &nome)).await.unwrap();
        assert_eq!(s.partes.len(), 2);
        let img = abrir(&m.arquivo(&nome));
        assert_eq!(img.dimensions(), (l, a), "{formato}");
        assert_eq!(img.get_pixel(2, 2).0, [0x0b, 0x3d, 0x2e], "{formato}");
    }

    // O mesmo pedido, com a marca trocada.
    m.guardar("#7a1f2b", "#222222").await;
    m.usar("arte.criar", pedido("post", "b.png")).await.unwrap();
    assert_eq!(
        abrir(&m.arquivo("b.png")).get_pixel(2, 2).0,
        [0x7a, 0x1f, 0x2b]
    );

    let mut foto = pedido("retrato", "foto.png");
    foto["imagem"] = json!("b.png");
    m.usar("arte.criar", foto).await.unwrap();
    assert_eq!(
        abrir(&m.arquivo("foto.png")).get_pixel(2, 1345).0,
        [0x7a, 0x1f, 0x2b]
    );

    m.usar("arte.criar", pedido("cartaz", "c.pdf"))
        .await
        .unwrap();
    let pdf = std::fs::read(m.arquivo("c.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let pdf = String::from_utf8_lossy(&pdf);
    assert_eq!(pdf.matches("/Type /Page\n").count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn recusa_o_que_nao_se_le() {
    if achar_executavel().is_none() {
        eprintln!("sem Chrome: pulando");
        return;
    }
    let m = Mesa::nova();
    m.guardar("#0b3d2e", "#222222").await;
    let longo = json!({"formato": "cartao", "caminho": "x.png", "titulo": "Oi", "texto": "palavra ".repeat(240)});
    let e = m.usar("arte.criar", longo).await.unwrap_err();
    assert!(e.contains("não cabe") && e.contains("palavra"), "{e}");

    let pagina = |corpo: &str| std::fs::write(m.arquivo("p.html"), corpo).unwrap();
    let pedido = || json!({"formato": "post", "caminho": "x.png", "html": "p.html"});
    pagina("<html><head></head><body><p style='width: 60px; overflow: hidden; white-space: nowrap'>texto comprido demais</p></body></html>");
    let e = m.usar("arte.criar", pedido()).await.unwrap_err();
    assert!(e.contains("texto comprido demais"), "{e}");
    pagina("<div style='background: #0b3d2e'><p style='color: #1d5a45'>quase invisível</p></div>");
    let e = m.usar("arte.criar", pedido()).await.unwrap_err();
    assert!(
        e.contains("contraste") && e.contains("quase invisível"),
        "{e}"
    );
    pagina("<img src='falta.png'>");
    assert!(m.usar("arte.criar", pedido()).await.is_err());
    pagina("<img src='../../casa/segredo.png'>");
    assert!(m.usar("arte.criar", pedido()).await.is_err());
    assert!(!m.arquivo("x.png").exists());

    pagina("<body style='margin: 0; background: linear-gradient(#fff, #eee)'><h1 style='font-family: \"Letra Que Falta\"; color: var(--marca-texto)'>Boa leitura</h1></body>");
    let s = m.usar("arte.criar", pedido()).await.unwrap();
    let s = serde_json::to_string(&s.partes[0]).unwrap();
    assert!(
        s.contains("degradê") && s.contains("Letra Que Falta"),
        "{}",
        s
    );

    m.guardar("#0b3d2e", "#d9d5cc").await;
    let fraco = json!({"formato": "post", "caminho": "y.png", "titulo": "Oi", "texto": "Texto claro no fundo claro"});
    let e = m.usar("arte.criar", fraco).await.unwrap_err();
    assert!(e.contains("contraste"), "{e}");
}
