//! `mobile.*` e os fluxos YAML contra um `adb` falso: um script que imita um app com tela de
//! login e tela inicial.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::json;
use zylos_ferramentas::mobile::{rodar_fluxo, Dispositivo, Fluxo};
use zylos_ferramentas::{Cancelamento, Contexto, Registro};

const LOGIN: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node index="0" text="" class="android.widget.FrameLayout" bounds="[0,0][1080,1920]"><node index="0" text="E-mail" resource-id="com.exemplo.app:id/email" class="android.widget.EditText" clickable="true" bounds="[100,400][980,500]" /><node index="1" text="Entrar" resource-id="com.exemplo.app:id/entrar" class="android.widget.Button" clickable="true" bounds="[400,1000][680,1100]" /></node></hierarchy>"#;
const INICIO: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node index="0" text="Bem-vindo, ana" class="android.widget.TextView" bounds="[100,200][980,300]" /><node index="1" text="Sair" class="android.widget.Button" clickable="true" bounds="[400,1700][680,1800]" /></hierarchy>"#;

/// O `adb` falso: guarda a tela atual em `atual` e anota cada chamada em `log`.
const ADB: &str = r#"#!/bin/sh
D=$(dirname "$0")
echo "$*" >> "$D/log"
if [ "$1" = "-s" ]; then shift 2; fi
case "$1 $2" in
  "pair "*)
    if [ "$3" = "123456" ]; then echo "Successfully paired to $2 [guid=adb-X]"; else echo "Failed: Wrong password or connection was dropped." >&2; exit 1; fi ;;
  "connect "*)
    case "$2" in 192.168.*) echo "connected to $2" ;; *) echo "failed to connect to $2" ;; esac ;;
  "devices ")
    if [ -f "$D/devices" ]; then printf 'List of devices attached\n'; cat "$D/devices"; else printf 'List of devices attached\nemulator-5554\tdevice\n'; fi ;;
  "exec-out uiautomator")
    if [ -f "$D/sem-arvore" ]; then echo "ERROR: could not get idle state."; exit 0; fi
    cat "$D/tela-$(cat "$D/atual").xml"
    echo "UI hierchary dumped to: /dev/tty" ;;
  "exec-out screencap")
    if [ -f "$D/captura.png" ]; then cat "$D/captura.png"; else printf '\211PNG\r\n\032\nfalso'; fi ;;
  "shell dumpsys window | grep mCurrentFocus")
    echo "  mCurrentFocus=Window{abc u0 com.exemplo.app/com.exemplo.app.$(cat "$D/atual")}" ;;
  "shell monkey")
    if [ -f "$D/sem-monkey" ]; then echo "  bash arg: -p"; echo "args: [-p, $4]"; echo "** No activities found to run, monkey aborted."; exit 252; fi
    echo login > "$D/atual" ;;
  "shell pm")
    if [ "$3" = "list" ]; then printf 'package:com.google.android.contacts\npackage:com.android.providers.contacts\npackage:com.android.settings\n'; else echo Success; fi ;;
  "shell am")
    echo Success ;;
  "shell dumpsys window displays | grep cur=; wm size")
    if [ -f "$D/deitada" ]; then echo "    init=1080x1920 420dpi cur=1920x1080 app=1920x1017 rng=1080x1017-1920x1857"; fi
    echo "Physical size: 1080x1920" ;;
  "shell input")
    if [ "$3" = "text" ]; then echo "$4" > "$D/digitado"; fi
    if [ "$3" = "tap" ] && [ "$(cat "$D/atual")" = "login" ] \
       && [ "$4" -ge 400 ] && [ "$4" -le 680 ] && [ "$5" -ge 1000 ] && [ "$5" -le 1100 ] \
       && [ -f "$D/digitado" ]; then
      echo inicio > "$D/atual"
    fi ;;
  *)
    echo "comando desconhecido: $*" >&2; exit 1 ;;
esac
"#;

fn adb_falso(d: &Path) -> Dispositivo {
    std::fs::write(d.join("tela-login.xml"), LOGIN).unwrap();
    std::fs::write(d.join("tela-inicio.xml"), INICIO).unwrap();
    std::fs::write(d.join("atual"), "nada\n").unwrap();
    std::fs::write(
        d.join("tela-nada.xml"),
        "<hierarchy rotation=\"0\"></hierarchy>",
    )
    .unwrap();
    let p = d.join("adb");
    std::fs::write(&p, ADB).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    // ETXTBSY: outro teste do mesmo binário pode fazer fork enquanto o script ainda está aberto
    // para escrita (o filho herda o descritor até o exec). Roda uma vez até o sistema aceitar e
    // apaga o log dessa chamada, para o teste só ver as chamadas dele.
    for tentativa in 0.. {
        match std::process::Command::new(&p).arg("devices").output() {
            Err(e) if e.raw_os_error() == Some(26) && tentativa < 100 => {
                std::thread::sleep(std::time::Duration::from_millis(10))
            }
            r => {
                r.unwrap();
                break;
            }
        }
    }
    let _ = std::fs::remove_file(d.join("log"));
    let mut dv = Dispositivo::novo(p).com_serial(Some("emulator-5554".into()));
    dv.intervalo = std::time::Duration::from_millis(20);
    dv
}

#[tokio::test]
async fn fluxo_de_login_passa_e_falha_sem_copiar_a_tela() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    let fluxo = Fluxo::de_yaml(
        "nome: login\napp: com.exemplo.app\npassos:\n  - abrir\n  - digitar: {em: E-mail, texto: ana@exemplo.com}\n  - tocar: Entrar\n  - esperar: Bem-vindo\n  - nao_ver: Entrar\n  - captura: depois-do-login\n",
    )
    .unwrap();
    let saida = d.path().join("capturas");
    let r = rodar_fluxo(&dv, &fluxo, Some(&saida), &Cancelamento::new()).await;
    assert!(r.ok, "{}", r.texto());
    assert_eq!(r.passos.len(), 6);
    assert_eq!(r.capturas, vec!["depois-do-login.png"]);
    assert!(saida.join("depois-do-login.png").exists());
    assert_eq!(
        std::fs::read_to_string(d.path().join("digitado"))
            .unwrap()
            .trim(),
        "ana@exemplo.com"
    );
    let log = std::fs::read_to_string(d.path().join("log")).unwrap();
    assert!(
        log.contains("-s emulator-5554 shell input tap 540 450"),
        "tocou no e-mail: {log}"
    );
    assert!(log.contains("shell input tap 540 1050"), "{log}");

    // Agora na tela inicial: procurar o que não existe falha dizendo o passo e o motivo, sem
    // copiar os textos da tela no relatório (F61.9); a captura da falha fica na pasta.
    let f = Fluxo::de_yaml("- ver: {texto: Carrinho, segundos: 0.1}\n- tocar: Sair\n").unwrap();
    let r = rodar_fluxo(&dv, &f, Some(&saida), &Cancelamento::new()).await;
    assert!(!r.ok);
    assert_eq!(r.passos.len(), 1, "para no primeiro erro");
    let e = r.passos[0].erro.as_deref().unwrap();
    assert!(
        e.contains("Carrinho") && e.contains("não apareceu") && !e.contains("Bem-vindo"),
        "{e}"
    );
    assert_eq!(r.capturas, vec!["falha-1.png"]);
    assert!(r.texto().starts_with("FALHOU"));
}

#[tokio::test]
async fn o_agente_ve_a_tela_e_toca() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    let texto = |s: &zylos_ferramentas::Saida| match &s.partes[0] {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    };
    let s = reg
        .chamar("mobile.dispositivos", json!({}), &ctx)
        .await
        .unwrap();
    assert!(texto(&s).contains("emulator-5554 (device, emulador)"));
    assert_eq!(s.dados.as_ref().unwrap()[0]["real"], false);
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    let t = texto(&s);
    assert!(
        t.contains("[2] Button \"Entrar\" id=entrar (540,1050) clicável"),
        "{t}"
    );
    assert!(
        !t.contains("FrameLayout"),
        "contêiner sem texto fica de fora: {t}"
    );
    reg.chamar(
        "mobile.digitar",
        json!({"id": "email", "valor": "ana silva"}),
        &ctx,
    )
    .await
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(d.path().join("digitado"))
            .unwrap()
            .trim(),
        "ana%ssilva"
    );
    reg.chamar("mobile.tocar", json!({"elemento": 2}), &ctx)
        .await
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(d.path().join("atual"))
            .unwrap()
            .trim(),
        "inicio"
    );
    let s = reg.chamar("mobile.captura", json!({}), &ctx).await.unwrap();
    assert!(
        matches!(&s.partes[0], zylos_pensar::conversa::Parte::Imagem { mime, .. } if mime == "image/png")
    );
    let e = reg
        .chamar(
            "mobile.tocar",
            json!({"texto": "Carrinho", "esperar": 0.1}),
            &ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("Sair"), "{e}");

    // O fluxo pelo arquivo no espaço grava as capturas ao lado dele.
    let esp = d.path().join("espaco").join("testes");
    std::fs::create_dir_all(&esp).unwrap();
    std::fs::write(
        esp.join("sair.yaml"),
        "- ver: Bem-vindo\n- captura: inicio\n",
    )
    .unwrap();
    let s = reg
        .chamar("mobile.fluxo", json!({"caminho": "testes/sair.yaml"}), &ctx)
        .await
        .unwrap();
    assert!(texto(&s).starts_with("PASSOU"), "{}", texto(&s));
    assert_eq!(
        s.dados.unwrap()["capturas"][0],
        "testes/capturas/inicio.png"
    );
    assert!(esp.join("capturas").join("inicio.png").exists());
}

/// 29.C2 e C3: celular por Wi-Fi e aprovação pelo alvo.
#[tokio::test]
async fn wifi_pareia_e_celular_real_pede_aprovacao() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv.clone()) {
        reg.registrar_arc(f).unwrap();
    }
    let c = Cancelamento::new();
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: c.clone(),
        pasta_trabalho: None,
        bot: None,
        tenant: None,
        ..Default::default()
    };

    // Parear: código certo pareia e conecta; errado, público ou incompleto falha.
    let s = reg
        .chamar(
            "mobile.parear_wifi",
            json!({"endereco": "192.168.0.7:5555", "endereco_pareamento": "192.168.0.7:37425", "codigo": "123456"}),
            &ctx,
        )
        .await
        .unwrap();
    assert_eq!(s.dados.unwrap()["serial"], "192.168.0.7:5555");
    let log = std::fs::read_to_string(d.path().join("log")).unwrap();
    assert!(log.contains("pair 192.168.0.7:37425 123456"), "{log}");
    assert!(log.contains("connect 192.168.0.7:5555"), "{log}");
    assert!(
        !log.contains("-s emulator-5554 pair"),
        "parear não usa o serial: {log}"
    );
    for (args, trecho) in [
        (
            json!({"endereco": "192.168.0.7:5555", "endereco_pareamento": "192.168.0.7:37425", "codigo": "000000"}),
            "Wrong password",
        ),
        (json!({"endereco": "8.8.8.8:5555"}), "rede local"),
        (
            json!({"endereco": "192.168.0.7:5555", "codigo": "123456"}),
            "juntos",
        ),
        (json!({"endereco": "10.0.0.9:5555"}), "não conectou"),
    ] {
        let e = reg
            .chamar("mobile.parear_wifi", args, &ctx)
            .await
            .unwrap_err();
        assert!(e.to_string().contains(trecho), "{trecho}: {e}");
    }
    let perfil = reg.perfil("mobile.parear_wifi").unwrap();
    assert!(
        perfil.pede_aprovacao_por_padrao(),
        "parear sempre pede aprovação"
    );

    // Aprovação pelo alvo: emulador segue o bot; celular de verdade pede.
    let alvo = |n: &'static str, a: serde_json::Value| {
        let reg = &reg;
        let c = c.clone();
        async move { reg.aprovacao_pelo_alvo(n, "", &a, &c).await }
    };
    assert_eq!(alvo("mobile.tocar", json!({"texto": "Entrar"})).await, None);
    let m = alvo(
        "mobile.tocar",
        json!({"texto": "Entrar", "aparelho": "192.168.0.7:5555"}),
    )
    .await
    .expect("wi-fi é celular de verdade");
    assert!(m.contains("192.168.0.7:5555") && m.contains("wifi"), "{m}");
    assert!(alvo(
        "mobile.fluxo",
        json!({"fluxo": "- ver: Entrar", "aparelho": "R58M123ABC"})
    )
    .await
    .unwrap()
    .contains("usb"));
    assert_eq!(
        alvo("mobile.tela", json!({"aparelho": "R58M123ABC"})).await,
        None,
        "ler a tela não pede"
    );
    assert_eq!(
        alvo("mobile.captura", json!({"aparelho": "R58M123ABC"})).await,
        None
    );

    // Sem serial no ambiente: um só emulador ligado vale como emulador.
    let mut reg2 = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv.com_serial(None)) {
        reg2.registrar_arc(f).unwrap();
    }
    assert_eq!(
        reg2.aprovacao_pelo_alvo("mobile.tecla", "", &json!({"tecla": "voltar"}), &c)
            .await,
        None
    );

    // `cel:` (o app no celular) só anda pelo gateway, e conta como real.
    let e = reg
        .chamar(
            "mobile.tocar",
            json!({"x": 1, "y": 1, "aparelho": "cel:abc"}),
            &ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("só funciona pelo gateway"), "{e}");
    assert!(alvo(
        "mobile.tocar",
        json!({"x": 1, "y": 1, "aparelho": "cel:abc"})
    )
    .await
    .is_some());
    let e = reg
        .chamar(
            "mobile.tocar",
            json!({"x": 1, "y": 1, "aparelho": "-s x"}),
            &ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("serial"), "{e}");
}

/// Revisão do juiz (REVISAO-C #2): sem serial, o alvo fica fixo, e um celular de verdade só
/// recebe ação pelo argumento `aparelho` (o mesmo que a aprovação mostrou).
#[tokio::test]
async fn sem_serial_o_alvo_fica_fixo_e_celular_real_precisa_do_argumento() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path()).com_serial(None);
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: None,
        bot: None,
        tenant: None,
        ..Default::default()
    };
    // Só o emulador: a ação vai com o serial dele, fixo.
    reg.chamar("mobile.tocar", json!({"x": 5, "y": 6}), &ctx)
        .await
        .unwrap();
    let log = std::fs::read_to_string(d.path().join("log")).unwrap();
    assert!(
        log.contains("-s emulator-5554 shell input tap 5 6"),
        "{log}"
    );

    // Só um celular de verdade: ler pode; agir sem `aparelho` não.
    std::fs::write(d.path().join("devices"), "R58M123ABC\tdevice\n").unwrap();
    reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    let e = reg
        .chamar("mobile.tocar", json!({"x": 5, "y": 6}), &ctx)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("aparelho: \"R58M123ABC\""), "{e}");
    reg.chamar(
        "mobile.tocar",
        json!({"x": 7, "y": 8, "aparelho": "R58M123ABC"}),
        &ctx,
    )
    .await
    .unwrap();
    let log = std::fs::read_to_string(d.path().join("log")).unwrap();
    assert!(log.contains("-s R58M123ABC exec-out uiautomator"), "{log}");
    assert!(!log.contains("input tap 5 6\n-s R58M"), "{log}");
    assert!(log.contains("-s R58M123ABC shell input tap 7 8"), "{log}");

    // Dois ligados: pede para escolher.
    std::fs::write(
        d.path().join("devices"),
        "R58M123ABC\tdevice\nemulator-5554\tdevice\n",
    )
    .unwrap();
    let e = reg
        .chamar("mobile.tela", json!({}), &ctx)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("2 aparelhos"), "{e}");
}

/// `adb` falso de uma tela que não assenta. `$D/tty` = o que o dump no terminal escreve
/// (vazio: o aparelho não escreve no terminal). No arquivo, as `$D/falhas` primeiras tentativas
/// escrevem `$D/erro` e saem com 0 sem reescrever o arquivo (que guarda uma tela velha).
const ADB_SEM_IDLE: &str = r#"#!/bin/sh
D=$(dirname "$0")
echo "$*" >> "$D/log"
if [ "$1" = "-s" ]; then shift 2; fi
case "$1 $2" in
  "exec-out uiautomator")
    cat "$D/tty" ;;
  "shell rm")
    rm -f "$D/sdcard.xml" ;;
  "shell uiautomator")
    n=$(cat "$D/falhas")
    if [ "$n" -gt 0 ]; then
      echo $((n - 1)) > "$D/falhas"
      cat "$D/erro"
    else
      cp "$D/nova.xml" "$D/sdcard.xml"
      echo "UI hierchary dumped to: /sdcard/zylos-tela.xml"
    fi ;;
  "exec-out cat")
    if [ -f "$D/sdcard.xml" ]; then cat "$D/sdcard.xml"; else echo "No such file" >&2; exit 1; fi ;;
  *)
    echo "comando desconhecido: $*" >&2; exit 1 ;;
esac
"#;

const SEM_IDLE: &str = "ERROR: could not get idle state.\n";

fn adb_sem_idle(d: &Path, tty: &str, falhas: u32, erro: &str) -> Dispositivo {
    // A tela velha, de outra hora, ainda está no arquivo do aparelho.
    std::fs::write(d.join("sdcard.xml"), LOGIN).unwrap();
    std::fs::write(d.join("nova.xml"), INICIO).unwrap();
    std::fs::write(d.join("tty"), tty).unwrap();
    std::fs::write(d.join("erro"), erro).unwrap();
    std::fs::write(d.join("falhas"), falhas.to_string()).unwrap();
    let p = d.join("adb");
    std::fs::write(&p, ADB_SEM_IDLE).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    Dispositivo::novo(p).com_serial(Some("emulator-5554".into()))
}

fn log(d: &Path) -> String {
    std::fs::read_to_string(d.join("log")).unwrap()
}

#[tokio::test]
async fn tela_que_nao_para_desiste_no_primeiro_dump() {
    use zylos_ferramentas::mobile::Aparelho;
    let d = tempfile::tempdir().unwrap();
    // Cada dump que falha leva ~11 s no emulador: um só, e nada do arquivo velho.
    let dv = adb_sem_idle(d.path(), SEM_IDLE, 99, SEM_IDLE);
    let e = dv.tela(&Cancelamento::new()).await.unwrap_err().to_string();
    assert!(
        e.contains("could not get idle state") && e.contains("mobile.captura"),
        "{e}"
    );
    let l = log(d.path());
    assert_eq!(l.matches("uiautomator dump").count(), 1, "{l}");
    assert!(!l.contains("exec-out cat"), "{l}");
}

#[tokio::test]
async fn pelo_arquivo_tambem_desiste_e_nunca_le_o_velho() {
    use zylos_ferramentas::mobile::Aparelho;
    let d = tempfile::tempdir().unwrap();
    let dv = adb_sem_idle(d.path(), "", 99, SEM_IDLE);
    let e = dv.tela(&Cancelamento::new()).await.unwrap_err().to_string();
    assert!(e.contains("could not get idle state"), "{e}");
    let l = log(d.path());
    assert_eq!(l.matches("shell uiautomator dump").count(), 1, "{l}");
    assert!(!l.contains("exec-out cat"), "{l}");
}

#[tokio::test]
async fn outro_erro_tenta_de_novo_e_sai_a_tela_nova() {
    use zylos_ferramentas::mobile::Aparelho;
    let d = tempfile::tempdir().unwrap();
    let dv = adb_sem_idle(
        d.path(),
        "",
        1,
        "ERROR: null root node returned by UiTestAutomationBridge.\n",
    );
    let tela = dv.tela(&Cancelamento::new()).await.unwrap();
    let textos: Vec<&str> = tela.iter().map(|e| e.texto.as_str()).collect();
    assert!(textos.contains(&"Bem-vindo, ana"), "{textos:?}");
    assert!(
        !textos.contains(&"Entrar"),
        "não é a tela velha: {textos:?}"
    );
    let l = log(d.path());
    assert_eq!(l.matches("shell uiautomator dump").count(), 2, "{l}");
}

#[tokio::test]
async fn abrir_pacote_que_nao_existe_aponta_os_parecidos() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    std::fs::write(d.path().join("sem-monkey"), "").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    let e = reg
        .chamar("mobile.abrir", json!({"app": "com.android.contacts"}), &ctx)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("não abriu com.android.contacts"), "{e}");
    assert!(
        e.contains("com.google.android.contacts, com.android.providers.contacts"),
        "{e}"
    );
    assert!(!e.contains("settings"), "{e}");
}

#[tokio::test]
async fn digitar_com_limpar_apaga_o_campo_antes() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    reg.chamar(
        "mobile.digitar",
        json!({"valor": "Zylos", "texto": "E-mail", "limpar": true}),
        &ctx,
    )
    .await
    .unwrap();
    let l = log(d.path());
    let limpar = l.find("shell input keyevent 123 67 67").expect(&l);
    let digitar = l.find("shell input text Zylos").expect(&l);
    assert!(limpar < digitar, "{l}");
    assert!(l.contains(&" 67".repeat(120)), "{l}");
}

#[tokio::test]
async fn terceiro_toque_inutil_no_mesmo_alvo_e_recusado() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    // Sem e-mail digitado, "Entrar" não faz nada: a tela não muda.
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    for _ in 0..2 {
        reg.chamar("mobile.tocar", json!({"texto": "Entrar"}), &ctx)
            .await
            .unwrap();
    }
    let e = reg
        .chamar("mobile.tocar", json!({"texto": "Entrar"}), &ctx)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("duas vezes sem a tela mudar"), "{e}");
    let toques = log(d.path()).matches("input tap").count();
    assert_eq!(toques, 2, "o terceiro não chega ao aparelho");
    // Outro alvo continua valendo.
    reg.chamar("mobile.tocar", json!({"texto": "E-mail"}), &ctx)
        .await
        .unwrap();
}

#[tokio::test]
async fn painel_rapido_puxa_duas_vezes_da_borda_de_cima() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    reg.chamar("mobile.deslizar", json!({"direcao": "painel_rapido"}), &ctx)
        .await
        .unwrap();
    let l = log(d.path());
    assert_eq!(l.matches("input swipe 540 1 540 1152").count(), 2, "{l}");
}

#[tokio::test]
async fn com_a_tela_deitada_o_deslize_segue_a_rotacao() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = no_login(d.path());
    std::fs::write(d.path().join("deitada"), "").unwrap();
    let deslizar = |a: serde_json::Value| reg.chamar("mobile.deslizar", a, &ctx);
    deslizar(json!({"direcao": "cima"})).await.unwrap();
    deslizar(json!({"direcao": "esquerda", "x": 1800, "y": 500}))
        .await
        .unwrap();
    let l = log(d.path());
    assert!(l.contains("input swipe 960 756 960 324 300"), "{l}");
    assert!(l.contains("input swipe 1800 500 1032 500 300"), "{l}");
}

/// O aparelho na tela de login, sem e-mail digitado: tocar em "Entrar" não muda nada.
fn no_login(d: &Path) -> (Registro, Contexto) {
    let dv = adb_falso(d);
    std::fs::write(d.join("atual"), "login").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.join("espaco")),
        bot: None,
        ..Default::default()
    };
    (reg, ctx)
}

#[tokio::test]
async fn segurar_e_deslizar_parado_e_vale_depois_de_dois_toques_inuteis() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = no_login(d.path());
    for _ in 0..2 {
        reg.chamar("mobile.tocar", json!({"texto": "Entrar"}), &ctx)
            .await
            .unwrap();
    }
    let s = reg
        .chamar(
            "mobile.tocar",
            json!({"texto": "Entrar", "segurar": true}),
            &ctx,
        )
        .await
        .unwrap();
    assert!(
        format!("{:?}", s.partes[0]).contains("Segurei em"),
        "{:?}",
        s.partes[0]
    );
    let l = log(d.path());
    assert!(l.contains("input swipe 540 1050 540 1050 800"), "{l}");
    assert_eq!(l.matches("input tap").count(), 2, "segurar não toca: {l}");
}

#[tokio::test]
async fn deslizar_com_alvo_comeca_nele() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = no_login(d.path());
    let deslizar = |a: serde_json::Value| reg.chamar("mobile.deslizar", a, &ctx);
    deslizar(json!({"direcao": "esquerda", "texto": "Entrar"}))
        .await
        .unwrap();
    // Sem alvo, segue no meio da tela.
    deslizar(json!({"direcao": "esquerda"})).await.unwrap();
    let l = log(d.path());
    assert!(l.contains("input swipe 540 1050 108 1050 300"), "{l}");
    assert!(l.contains("input swipe 864 960 216 960 300"), "{l}");
    let e = deslizar(json!({"direcao": "esquerda", "x": 100, "y": 1050}))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("perto demais da borda"), "{e}");
    let e = deslizar(json!({"direcao": "baixo", "x": 2000, "y": 500}))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("fora da tela"), "{e}");
    for ponto in [
        json!({"direcao": "esquerda", "x": 900}),
        json!({"direcao": "esquerda", "y": 900}),
    ] {
        let e = deslizar(ponto).await.unwrap_err();
        assert!(e.to_string().contains("x e y juntos"), "{e}");
    }
    let e = deslizar(json!({"direcao": "painel_rapido", "texto": "Entrar"}))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("não aceita alvo"), "{e}");
    let depois = log(d.path());
    assert_eq!(
        depois.matches("input swipe").count(),
        2,
        "o recusado não chega ao aparelho: {depois}"
    );
}

#[tokio::test]
async fn depois_do_ok_mostra_a_tela_e_avisa_do_dialogo_aberto() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    // Um diálogo com OK que, tocado, abre outro diálogo com OK (o fake não muda a tela).
    std::fs::write(
        d.path().join("tela-dialogo.xml"),
        r#"<hierarchy rotation="0"><node text="Renomear?" class="android.widget.TextView" bounds="[100,800][980,900]" /><node text="OK" class="android.widget.Button" clickable="true" bounds="[700,1000][900,1100]" /></hierarchy>"#,
    )
    .unwrap();
    std::fs::write(d.path().join("atual"), "dialogo").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    let s = reg
        .chamar("mobile.tocar", json!({"texto": "OK"}), &ctx)
        .await
        .unwrap();
    let t = format!("{:?}", s.partes[0]);
    assert!(
        t.contains("Agora na tela:") && t.contains("Renomear?"),
        "{t}"
    );
    assert!(t.contains("Ainda há um botão de confirmar"), "{t}");
    // Tocar em outra coisa não traz o aviso.
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let s = reg
        .chamar("mobile.tocar", json!({"texto": "E-mail"}), &ctx)
        .await
        .unwrap();
    assert!(!format!("{:?}", s.partes[0]).contains("Agora na tela"));
}

#[tokio::test]
async fn tela_contendo_traz_o_valor_junto_do_rotulo() {
    let d = tempfile::tempdir().unwrap();
    let dv = adb_falso(d.path());
    std::fs::write(
        d.path().join("tela-sobre.xml"),
        r#"<hierarchy rotation="0"><node text="Android version" class="android.widget.TextView" bounds="[48,600][500,650]" /><node text="14" class="android.widget.TextView" bounds="[48,655][200,700]" /><node text="Build number" class="android.widget.TextView" bounds="[48,760][400,810]" /></hierarchy>"#,
    )
    .unwrap();
    std::fs::write(d.path().join("atual"), "sobre").unwrap();
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(dv) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.path().join("espaco")),
        bot: None,
        ..Default::default()
    };
    let s = reg
        .chamar("mobile.tela", json!({"contendo": "android version"}), &ctx)
        .await
        .unwrap();
    let t = format!("{:?}", s.partes[0]);
    assert!(t.contains("valor: \\\"14\\\""), "{t}");
}

fn registro(d: &Path) -> (Registro, Contexto) {
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::mobile::ferramentas(adb_falso(d)) {
        reg.registrar_arc(f).unwrap();
    }
    let ctx = Contexto {
        id_execucao: "t".into(),
        cancelar: Cancelamento::new(),
        pasta_trabalho: Some(d.join("espaco")),
        ..Default::default()
    };
    (reg, ctx)
}

fn texto_de(s: &zylos_ferramentas::Saida) -> String {
    match &s.partes[0] {
        zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
        _ => String::new(),
    }
}

fn tem_imagem(s: &zylos_ferramentas::Saida) -> bool {
    s.partes
        .iter()
        .any(|p| matches!(p, zylos_pensar::conversa::Parte::Imagem { .. }))
}

fn captura_de_verdade(d: &Path) {
    image::RgbImage::from_pixel(1080, 1920, image::Rgb([40, 90, 160]))
        .save(d.join("captura.png"))
        .unwrap();
}

/// 53.8 e 53.9: tela sem árvore útil vem com a grade, e a célula toca no centro dela.
#[tokio::test]
async fn tela_cega_vem_com_grade_e_a_celula_toca() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = registro(d.path());
    // Captura que não abre: a resposta continua só com o texto.
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    assert!(!tem_imagem(&s));

    captura_de_verdade(d.path());
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    assert!(tem_imagem(&s));
    assert!(texto_de(&s).contains("Grade de 6×11"), "{}", texto_de(&s));
    let s = reg
        .chamar("mobile.captura", json!({"grade": true}), &ctx)
        .await
        .unwrap();
    assert!(tem_imagem(&s) && texto_de(&s).starts_with("Grade de 6×11"));

    let s = reg
        .chamar("mobile.tocar", json!({"celula": 7}), &ctx)
        .await
        .unwrap();
    assert!(texto_de(&s).contains("pela grade"), "{}", texto_de(&s));
    assert_eq!(s.dados.unwrap()["fonte"], "grade");
    let log = std::fs::read_to_string(d.path().join("log")).unwrap();
    assert!(log.contains("shell input tap 90 261"), "{log}");

    for (args, motivo) in [
        (json!({"celula": 67}), "de 1 a 66"),
        (json!({"celula": 1, "texto": "Entrar"}), "só a celula"),
    ] {
        let e = reg.chamar("mobile.tocar", args, &ctx).await.unwrap_err();
        assert!(e.to_string().contains(motivo), "{e}");
    }

    // Tela com árvore boa não gasta imagem.
    std::fs::write(d.path().join("atual"), "login").unwrap();
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    assert!(!tem_imagem(&s));
}

/// 53.3: a árvore que não saiu é trocada pela de instantes atrás, com aviso, só na mesma
/// tela, dentro da validade e sem ação no meio.
#[tokio::test]
async fn arvore_que_falha_usa_a_de_instantes_atras() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = registro(d.path());
    let tela = |n: &str| std::fs::write(d.path().join("atual"), n).unwrap();
    let falhar = || std::fs::write(d.path().join("sem-arvore"), "").unwrap();
    let voltar = || std::fs::remove_file(d.path().join("sem-arvore")).unwrap();

    tela("login");
    reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    falhar();
    let s = reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    let t = texto_de(&s);
    assert!(t.starts_with("Atenção: árvore de "), "{t}");
    assert!(t.contains("Entrar"), "{t}");

    // Outra tela em foco: a árvore velha não vale.
    voltar();
    reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    falhar();
    tela("inicio");
    reg.chamar("mobile.tela", json!({}), &ctx)
        .await
        .unwrap_err();

    // Depois de um toque, também não.
    voltar();
    tela("login");
    reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    reg.chamar("mobile.tocar", json!({"x": 5, "y": 5}), &ctx)
        .await
        .unwrap();
    falhar();
    reg.chamar("mobile.tela", json!({}), &ctx)
        .await
        .unwrap_err();

    // Vencida, também não.
    voltar();
    reg.chamar("mobile.tela", json!({}), &ctx).await.unwrap();
    falhar();
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    reg.chamar("mobile.tela", json!({}), &ctx)
        .await
        .unwrap_err();
}
