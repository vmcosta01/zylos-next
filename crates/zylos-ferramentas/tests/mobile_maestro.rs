//! F25.1g contra um `adb` falso com dois aparelhos: gravação de fluxo pelos toques, asserção
//! visual com imagem de referência, execução em paralelo nos dois aparelhos com vídeo e o
//! relatório em HTML.
#![cfg(unix)]

use std::io::Cursor;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use image::{ImageFormat, Rgba, RgbaImage};
use zylos_ferramentas::mobile::gravar::gravar;
use zylos_ferramentas::mobile::relatorio::{html, rodar_em_paralelo, Distribuicao, Trabalho};
use zylos_ferramentas::mobile::{rodar_fluxo, Alvo, Dispositivo, Fluxo, Passo};
use zylos_ferramentas::Cancelamento;

const LOGIN: &str = r#"<hierarchy rotation="0"><node index="0" text="" class="android.widget.FrameLayout" bounds="[0,0][1080,1920]"><node index="0" text="" resource-id="com.exemplo.app:id/email" class="android.widget.EditText" focused="true" clickable="true" bounds="[100,400][980,500]" /><node index="1" text="Entrar" resource-id="com.exemplo.app:id/entrar" class="android.widget.Button" clickable="true" bounds="[400,1000][680,1100]" /></node></hierarchy>"#;
const INICIO: &str = r#"<hierarchy rotation="0"><node index="0" text="Bem-vindo, ana" class="android.widget.TextView" bounds="[100,200][980,300]" /></hierarchy>"#;

/// Estado por aparelho em `$D/<serial>/`. `getevent -lt` toca o e-mail, "digita" (troca a
/// tela para `login2` e toca no teclado), toca em Entrar e aperta voltar.
const ADB: &str = r#"#!/bin/sh
D=$(dirname "$0")
S=nenhum
if [ "$1" = "-s" ]; then S=$2; shift 2; fi
E="$D/$S"
mkdir -p "$E"
echo "$*" >> "$E/log"
case "$1 $2" in
  "devices ")
    printf 'List of devices attached\nemulator-5554\tdevice\nemulator-5556\tdevice\n' ;;
  "exec-out uiautomator")
    cat "$D/tela-$(cat "$E/atual" 2>/dev/null || echo nada).xml" ;;
  "exec-out screencap")
    cat "$D/tela-$(cat "$E/atual" 2>/dev/null || echo nada).png" ;;
  "shell monkey")
    echo login > "$E/atual" ;;
  "shell dumpsys window displays | grep cur=; wm size")
    echo "Physical size: 1080x1920" ;;
  "shell dumpsys")
    if [ "$3" = "window" ]; then echo "  mFrame=[0,1200][1080,1920]"; else echo "mInputShown=true"; fi ;;
  "shell getevent")
    if [ "$3" = "-lp" ]; then cat "$D/lp"; exit 0; fi
    cat "$D/ev-email"; sleep 0.5
    echo login2 > "$E/atual"
    cat "$D/ev-teclado"; sleep 0.5
    cat "$D/ev-entrar"; sleep 0.3
    cat "$D/ev-voltar" ;;
  "shell input")
    if [ "$3" = "tap" ] && [ "$4" -ge 400 ] && [ "$4" -le 680 ] && [ "$5" -ge 1000 ] && [ "$5" -le 1100 ]; then
      echo inicio > "$E/atual"
    fi ;;
  "shell screenrecord")
    echo "mp4 de $S" > "$E/$(basename "$5")"
    while [ ! -f "$E/parar" ]; do sleep 0.05; done
    rm -f "$E/parar" ;;
  "shell pkill")
    touch "$E/parar" ;;
  "pull /sdcard/zylos-video-1.mp4"|"pull /sdcard/zylos-video-2.mp4")
    cp "$E/$(basename "$2")" "$3" ;;
  "shell rm")
    rm -f "$E/$(basename "$4")" ;;
  *)
    echo "comando desconhecido: $*" >&2; exit 1 ;;
esac
"#;

const LP: &str = "add device 1: /dev/input/event1\n  name: \"virtio_input_multi_touch_1\"\n  events:\n    ABS (0003): ABS_MT_POSITION_X     : value 0, min 0, max 32767, fuzz 0, flat 0, resolution 0\n                ABS_MT_POSITION_Y     : value 0, min 0, max 32767, fuzz 0, flat 0, resolution 0\n";

fn toque(t: f64, x: i64, y: i64) -> String {
    let (x, y) = (x * 32768 / 1080, y * 32768 / 1920);
    let l = |t: f64, tipo: &str, cod: &str, v: String| {
        format!("[{t:>14.6}] /dev/input/event1: {tipo:<12} {cod:<20} {v}\n")
    };
    [
        l(t, "EV_ABS", "ABS_MT_TRACKING_ID", "00000001".into()),
        l(t, "EV_ABS", "ABS_MT_POSITION_X", format!("{x:08x}")),
        l(t, "EV_ABS", "ABS_MT_POSITION_Y", format!("{y:08x}")),
        l(t, "EV_SYN", "SYN_REPORT", "00000000".into()),
        l(t + 0.08, "EV_ABS", "ABS_MT_TRACKING_ID", "ffffffff".into()),
        l(t + 0.08, "EV_SYN", "SYN_REPORT", "00000000".into()),
    ]
    .concat()
}

fn png(cor: [u8; 4], quadrado: Option<[u8; 4]>) -> Vec<u8> {
    let i = RgbaImage::from_fn(108, 192, |x, y| match quadrado {
        Some(c) if (30..70).contains(&x) && (80..120).contains(&y) => Rgba(c),
        _ => Rgba(cor),
    });
    let mut v = Vec::new();
    i.write_to(&mut Cursor::new(&mut v), ImageFormat::Png)
        .unwrap();
    v
}

fn preparar(d: &Path) -> Dispositivo {
    let w = |n: &str, c: &[u8]| std::fs::write(d.join(n), c).unwrap();
    w("tela-login.xml", LOGIN.as_bytes());
    w(
        "tela-login2.xml",
        LOGIN
            .replace(r#"text="" resource-id"#, r#"text="ana@x.com" resource-id"#)
            .as_bytes(),
    );
    w("tela-inicio.xml", INICIO.as_bytes());
    w("tela-nada.xml", b"<hierarchy rotation=\"0\"></hierarchy>");
    w("tela-login.png", &png([240, 240, 240, 255], None));
    w(
        "tela-inicio.png",
        &png([240, 240, 240, 255], Some([0, 90, 200, 255])),
    );
    w("lp", LP.as_bytes());
    w("ev-email", toque(1.0, 540, 450).as_bytes());
    w("ev-teclado", toque(2.0, 300, 1700).as_bytes());
    w("ev-entrar", toque(3.0, 540, 1050).as_bytes());
    w(
        "ev-voltar",
        b"[       4.000000] /dev/input/event0: EV_KEY       KEY_BACK             DOWN\n[       4.050000] /dev/input/event0: EV_KEY       KEY_BACK             UP\n",
    );
    let p = d.join("adb");
    std::fs::write(&p, ADB).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut dv = Dispositivo::novo(p).com_serial(Some("emulator-5554".into()));
    dv.intervalo = std::time::Duration::from_millis(20);
    dv
}

#[tokio::test]
async fn grava_o_fluxo_pelos_toques_e_ele_roda() {
    let d = tempfile::tempdir().unwrap();
    let dv = preparar(d.path());
    let mut vistos = Vec::new();
    let f = gravar(
        &dv,
        Some("login gravado".into()),
        Some("com.exemplo.app".into()),
        &Cancelamento::new(),
        |p| vistos.push(p.descrever()),
    )
    .await
    .unwrap();
    assert_eq!(
        f.passos,
        vec![
            Passo::Abrir(None),
            Passo::Digitar {
                texto: "ana@x.com".into(),
                em: Some(Alvo::Id("email".into())),
                limpar: false,
                enter: false,
            },
            Passo::Tocar(Alvo::Texto("Entrar".into())),
            Passo::Tecla("voltar".into()),
        ],
        "{}",
        f.para_yaml()
    );
    assert!(!vistos.is_empty());
    // O YAML gravado roda: abre, digita, toca em Entrar e chega na tela inicial.
    let y = f.para_yaml();
    let mut lido = Fluxo::de_yaml(&y).unwrap();
    lido.passos.pop(); // sem o voltar
    lido.passos.push(Passo::Ver {
        alvo: Alvo::Texto("Bem-vindo".into()),
        segundos: Some(2.0),
    });
    let dv2 = dv.clone().com_serial(Some("emulator-5556".into()));
    let r = rodar_fluxo(&dv2, &lido, None, &Cancelamento::new()).await;
    assert!(r.ok, "{}", r.texto());
}

#[tokio::test]
async fn parecido_com_grava_referencia_compara_e_mostra_a_diferenca() {
    let d = tempfile::tempdir().unwrap();
    let dv = preparar(d.path());
    std::fs::create_dir_all(d.path().join("emulator-5554")).unwrap();
    std::fs::write(d.path().join("emulator-5554/atual"), "login").unwrap();
    let pasta = d.path().join("fluxos");
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(
        pasta.join("visual.yaml"),
        "nome: visual\npassos:\n  - parecido_com: ref/login.png\n",
    )
    .unwrap();
    let f = Fluxo::de_arquivo(&pasta.join("visual.yaml")).unwrap();
    let saida = d.path().join("saida");
    // 1ª vez: grava a referência e passa com nota.
    let r = rodar_fluxo(&dv, &f, Some(&saida), &Cancelamento::new()).await;
    assert!(r.ok, "{}", r.texto());
    assert!(r.passos[0]
        .nota
        .as_deref()
        .unwrap()
        .contains("referência gravada"));
    assert!(pasta.join("ref/login.png").exists());
    // 2ª vez: igual, passa sem nota.
    let r = rodar_fluxo(&dv, &f, Some(&saida), &Cancelamento::new()).await;
    assert!(r.ok && r.passos[0].nota.is_none(), "{}", r.texto());
    // A tela muda (quadrado azul de 40x40 em 108x192): falha e grava a diferença.
    std::fs::write(d.path().join("emulator-5554/atual"), "inicio").unwrap();
    let r = rodar_fluxo(&dv, &f, Some(&saida), &Cancelamento::new()).await;
    assert!(!r.ok);
    let e = r.passos[0].erro.as_deref().unwrap();
    assert!(
        e.contains("diferente de ref/login.png") && e.contains("diferenca-1.png"),
        "{e}"
    );
    assert!(saida.join("diferenca-1.png").exists());
    // Uma região longe do quadrado continua igual.
    let g = Fluxo::de_yaml("- parecido_com: {imagem: ref/login.png, regiao: {x: 0, y: 150, largura: 108, altura: 42}}\n").unwrap();
    let g = Fluxo {
        pasta: Some(pasta.clone()),
        ..g
    };
    let r = rodar_fluxo(&dv, &g, Some(&saida), &Cancelamento::new()).await;
    assert!(r.ok, "{}", r.texto());
    // Sem leitor de imagem configurado, ver_na_imagem explica o que falta.
    let h = Fluxo::de_yaml("- ver_na_imagem: Bem-vindo\n").unwrap();
    let r = rodar_fluxo(&dv, &h, None, &Cancelamento::new()).await;
    assert!(r.passos[0]
        .erro
        .as_deref()
        .unwrap()
        .contains("ZYLOS_VLM_OCR_URL"));
}

#[tokio::test]
async fn roda_em_dois_aparelhos_ao_mesmo_tempo_com_video_e_html() {
    let d = tempfile::tempdir().unwrap();
    let dv = preparar(d.path());
    let login = Fluxo::de_yaml(
        "app: com.exemplo.app\npassos:\n  - abrir\n  - tocar: Entrar\n  - ver: Bem-vindo\n  - captura: depois\n",
    )
    .unwrap();
    let quebrado = Fluxo::de_yaml(
        "app: com.exemplo.app\npassos:\n  - abrir\n  - ver: {texto: Carrinho, segundos: 0.1}\n",
    )
    .unwrap();
    let seriais = vec!["emulator-5554".to_string(), "emulator-5556".to_string()];
    let saida = d.path().join("saida");
    let trabalhos = vec![
        Trabalho {
            nome: "login".into(),
            fluxo: login.clone(),
        },
        Trabalho {
            nome: "quebrado".into(),
            fluxo: quebrado.clone(),
        },
    ];
    // Em cada aparelho: 2 fluxos x 2 aparelhos, com vídeo.
    let ex = rodar_em_paralelo(
        &dv,
        &seriais,
        trabalhos.clone(),
        Distribuicao::EmCada,
        &saida,
        true,
        &Cancelamento::new(),
    )
    .await;
    let resumo: Vec<(String, String, bool)> = ex
        .iter()
        .map(|e| (e.fluxo.clone(), e.dispositivo.clone(), e.relatorio.ok))
        .collect();
    assert_eq!(
        resumo,
        vec![
            ("login".into(), "emulator-5554".into(), true),
            ("login".into(), "emulator-5556".into(), true),
            ("quebrado".into(), "emulator-5554".into(), false),
            ("quebrado".into(), "emulator-5556".into(), false),
        ]
    );
    for e in &ex {
        assert_eq!(e.videos, vec!["video-1.mp4"], "{}", e.pasta);
        let v = std::fs::read_to_string(saida.join(&e.pasta).join("video-1.mp4")).unwrap();
        assert_eq!(v.trim(), format!("mp4 de {}", e.dispositivo));
    }
    assert!(saida.join("emulator-5556/login/depois.png").exists());
    assert!(saida.join("emulator-5554/quebrado/falha-2.png").exists());
    // Os dois aparelhos trabalharam ao mesmo tempo: cada um tem o seu log.
    for s in &seriais {
        let log = std::fs::read_to_string(d.path().join(s).join("log")).unwrap();
        assert!(log.contains("shell screenrecord"), "{log}");
        assert!(
            log.contains("shell rm -f /sdcard/zylos-video-1.mp4"),
            "{log}"
        );
    }
    let h = html("Fluxos mobile", &ex);
    assert!(
        h.contains("2 de 4 execução(ões) passaram, em 2 aparelho(s)"),
        "{h}"
    );
    assert!(h.contains("src=\"emulator-5556/login/video-1.mp4\""));

    // Dividir: cada fluxo uma vez só, sem vídeo.
    let ex = rodar_em_paralelo(
        &dv,
        &seriais,
        trabalhos,
        Distribuicao::Dividir,
        &d.path().join("saida2"),
        false,
        &Cancelamento::new(),
    )
    .await;
    assert_eq!(ex.len(), 2);
    assert_eq!(ex[0].fluxo, "login");
    assert_eq!(ex[1].fluxo, "quebrado");
    assert!(ex.iter().all(|e| e.videos.is_empty()));
}
