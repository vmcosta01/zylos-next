//! F29 29.D2/29.D3: `mobile.tocar` acha pelo OCR o que não está na árvore e confere a tela
//! depois da ação. `adb` e leitor de texto falsos. Rascunho: claude-sonnet-5-5 via GhostCLI;
//! reescrito pelo coordenador.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};
use zylos_ferramentas::mobile::localizar::{LeitorTexto, LinhaLida, PalavraLida};
use zylos_ferramentas::mobile::Dispositivo;
use zylos_ferramentas::{Cancelamento, Contexto, Registro};

/// Uma WebView: o botão "Aceitar todos" só existe na imagem.
const WEB: &str = r#"<hierarchy rotation="0"><node index="0" text="" resource-id="app:id/web" class="android.webkit.WebView" clickable="false" bounds="[0,48][540,1200]" /></hierarchy>"#;
const BEM_VINDO: &str = r#"<hierarchy rotation="0"><node index="0" text="Bem-vindo" class="android.widget.TextView" bounds="[20,300][500,360]" /></hierarchy>"#;

/// `atual` diz a tela; tocar dentro do botão (40..500 x 1060..1120) leva a `depois`.
const ADB: &str = r#"#!/bin/sh
D=$(dirname "$0")
if [ "$1" = "-s" ]; then shift 2; fi
case "$1 $2" in
  "devices ") printf 'List of devices attached\nemulator-5554\tdevice\n' ;;
  "exec-out uiautomator") cat "$D/tela-$(cat "$D/atual").xml" ;;
  "exec-out screencap") cat "$D/captura-$(cat "$D/atual").png" ;;
  "shell dumpsys window displays | grep cur=; wm size") echo "Physical size: 540x1200" ;;
  "shell input")
    if [ "$3" = "tap" ] && [ "$4" -ge 40 ] && [ "$4" -lt 500 ] && [ "$5" -ge 1060 ] && [ "$5" -lt 1120 ]; then
      cat "$D/depois" > "$D/atual"
    fi ;;
  *) echo "comando desconhecido: $*" >&2; exit 1 ;;
esac
"#;

const PNG_WEB: &[u8] = b"\x89PNG\r\n\x1a\nweb";

/// Lê "Aceitar todos" só na captura da WebView.
struct LeitorFalso;

impl LeitorTexto for LeitorFalso {
    fn nome(&self) -> String {
        "falso".into()
    }
    fn ler(&self, png: &[u8]) -> Result<Vec<LinhaLida>, String> {
        if png != PNG_WEB {
            return Ok(Vec::new());
        }
        let p = |t: &str, c| PalavraLida {
            texto: t.into(),
            caixa: c,
        };
        Ok(vec![LinhaLida {
            texto: "Aceitar todos".into(),
            caixa: [52, 1075, 220, 1105],
            palavras: vec![
                p("Aceitar", [52, 1075, 140, 1105]),
                p("todos", [148, 1075, 220, 1105]),
            ],
        }])
    }
}

/// Monta o aparelho na tela `web`; tocar no botão leva à tela `depois`.
fn montar(d: &Path, depois: &str) -> Registro {
    std::fs::write(d.join("tela-web.xml"), WEB).unwrap();
    std::fs::write(d.join("tela-bem.xml"), BEM_VINDO).unwrap();
    std::fs::write(d.join("captura-web.png"), PNG_WEB).unwrap();
    std::fs::write(d.join("captura-bem.png"), b"\x89PNG\r\n\x1a\nbem").unwrap();
    std::fs::write(d.join("atual"), "web").unwrap();
    std::fs::write(d.join("depois"), depois).unwrap();
    let adb = d.join("adb");
    std::fs::write(&adb, ADB).unwrap();
    std::fs::set_permissions(&adb, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut dv = Dispositivo::novo(adb)
        .com_serial(Some("emulator-5554".into()))
        .com_leitor(Arc::new(LeitorFalso));
    dv.intervalo = std::time::Duration::from_millis(20);
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    reg
}

async fn tocar(reg: &Registro, d: &Path, args: Value) -> (String, Value) {
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.join("espaco")),
        bot: None,
        ..Default::default()
    };
    let s = reg.chamar("mobile.tocar", args, &ctx).await.unwrap();
    let texto = match &s.partes[0] {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    };
    (texto, s.dados.unwrap())
}

#[tokio::test]
async fn alvo_so_na_imagem_e_tocado_pelo_ocr_e_a_tela_muda() {
    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "bem");
    let (t, dados) = tocar(
        &reg,
        d.path(),
        json!({"texto": "Aceitar todos", "esperar": 1}),
    )
    .await;
    assert_eq!(dados["fonte"], "ocr", "{t}");
    assert_eq!(dados["ponto"], json!([136, 1090]));
    assert_eq!(dados["verificacao"]["tela_mudou"], true);
    assert_eq!(dados["verificacao"]["alvo_esperado_visto"], Value::Null);
    assert!(
        t.contains("leitura da tela (OCR)") && t.contains("tela mudou"),
        "{t}"
    );
}

#[tokio::test]
async fn toque_sem_efeito_diz_que_a_tela_nao_mudou() {
    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "web");
    let (t, dados) = tocar(&reg, d.path(), json!({"texto": "Aceitar todos"})).await;
    assert_eq!(dados["verificacao"]["tela_mudou"], false);
    assert!(t.contains("Confira com mobile.tela"), "{t}");
}

#[tokio::test]
async fn esperar_ver_diz_se_o_esperado_apareceu() {
    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "bem");
    let (t, dados) = tocar(
        &reg,
        d.path(),
        json!({"texto": "Aceitar todos", "esperar_ver": "Bem-vindo"}),
    )
    .await;
    assert_eq!(dados["verificacao"]["alvo_esperado_visto"], true, "{t}");
    assert!(t.contains("\"Bem-vindo\" apareceu"), "{t}");

    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "bem");
    let (t, dados) = tocar(
        &reg,
        d.path(),
        json!({"texto": "Aceitar todos", "esperar_ver": "Tchau"}),
    )
    .await;
    assert_eq!(dados["verificacao"]["alvo_esperado_visto"], false, "{t}");
}

#[tokio::test]
async fn sem_arvore_a_tela_vem_da_captura() {
    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "web");
    // Tela que não para de animar: o uiautomator não devolve a árvore.
    std::fs::write(
        d.path().join("tela-sem.xml"),
        "ERROR: could not get idle state.\n",
    )
    .unwrap();
    std::fs::write(d.path().join("captura-sem.png"), PNG_WEB).unwrap();
    std::fs::write(d.path().join("atual"), "sem").unwrap();
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        ..Default::default()
    };
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    let t = match &s.partes[0] {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    };
    assert!(t.contains("Texto lido pela captura (OCR)"), "{t}");
    assert!(t.contains("\"Aceitar todos\" em (136, 1090)"), "{t}");

    // Filtro que não acha nada ainda diz de onde veio a leitura.
    let s = reg
        .chamar("mobile.tela", json!({"contendo": "Carrinho"}), &ctx)
        .await
        .unwrap();
    let t = match &s.partes[0] {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    };
    assert!(t.contains("nenhum texto lido casa com o filtro"), "{t}");
}

#[tokio::test]
async fn sem_arvore_o_toque_acha_pelo_ocr_e_confere_pelas_capturas() {
    let d = tempfile::tempdir().unwrap();
    let reg = montar(d.path(), "sem2");
    // As duas telas não param de animar: nem antes nem depois do toque há árvore.
    for t in ["sem", "sem2"] {
        std::fs::write(
            d.path().join(format!("tela-{t}.xml")),
            "ERROR: could not get idle state.\n",
        )
        .unwrap();
    }
    std::fs::write(d.path().join("captura-sem.png"), PNG_WEB).unwrap();
    std::fs::write(d.path().join("captura-sem2.png"), b"\x89PNG\r\n\x1a\nsem2").unwrap();
    std::fs::write(d.path().join("atual"), "sem").unwrap();
    let (t, dados) = tocar(&reg, d.path(), json!({"texto": "Aceitar todos"})).await;
    assert_eq!(dados["fonte"], "ocr", "{t}");
    assert_eq!(dados["ponto"], json!([136, 1090]));
    assert_eq!(dados["verificacao"]["tela_mudou"], true, "{t}");

    // Por coordenada, sem árvore e sem OCR que ajude, o toque também não vira erro.
    std::fs::write(d.path().join("atual"), "sem").unwrap();
    std::fs::write(d.path().join("depois"), "sem").unwrap();
    let (t, dados) = tocar(&reg, d.path(), json!({"x": 10, "y": 10})).await;
    assert!(t.starts_with("Toquei em"), "{t}");
    assert_eq!(dados["verificacao"]["tela_mudou"], false, "{t}");
}
