//! `mobile.fluxo` com `passos` e a tela final, contra um `adb` falso.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::json;
use zylos_ferramentas::{Cancelamento, Contexto, Registro};

const LOGIN: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes'?><hierarchy rotation="0"><node index="0" text="E-mail" resource-id="com.exemplo.app:id/email" class="android.widget.EditText" clickable="true" bounds="[100,400][980,500]" /><node index="1" text="Entrar" resource-id="com.exemplo.app:id/entrar" class="android.widget.Button" clickable="true" bounds="[400,1000][680,1100]" /></node></hierarchy>"#;
const INICIO: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes'?><hierarchy rotation="0"><node index="0" text="Bem-vindo, ana" class="android.widget.TextView" bounds="[100,200][980,300]" /><node index="1" text="Sair" resource-id="com.exemplo.app:id/sair" class="android.widget.Button" clickable="true" bounds="[400,1700][680,1800]" /></node></hierarchy>"#;

const ADB: &str = r#"#!/bin/sh
D=$(dirname "$0")
echo "$*" >> "$D/log"
if [ "$1" = "-s" ]; then shift 2; fi
case "$1 $2" in
 "devices ")
 printf 'List of devices attached\nemulator-5554\tdevice\n' ;;
 "exec-out uiautomator")
 cat "$D/tela-$(cat "$D/atual").xml"
 echo "UI hierchary dumped to: /dev/tty" ;;
 "exec-out screencap")
  printf '\211PNG\r\n\032\nfalso' ;;
 "shell dumpsys window | grep mCurrentFocus")
 echo " mCurrentFocus=Window{abc u0 com.exemplo.app/com.exemplo.app.$(cat "$D/atual")}" ;;
 "shell monkey")
 echo login > "$D/atual" ;;
 "shell pm")
 if [ "$3" = "list" ]; then printf 'package:com.exemplo.app\n'; else echo Success; fi ;;
 "shell am")
 echo Success ;;
 "shell dumpsys window displays | grep cur=; wm size")
 echo "Physical size: 1080x1920" ;;
 "shell input")
 if [ "$3" = "text" ]; then echo "$4" > "$D/digitado"; fi
  if [ "$3" = "keyevent" ]; then echo "$4" >> "$D/teclas"; fi
 if [ "$3" = "tap" ] && [ "$(cat "$D/atual")" = "login" ] \
 && [ "$4" -ge 400 ] && [ "$4" -le 680 ] && [ "$5" -ge 1000 ] && [ "$5" -le 1100 ] \
 && [ -f "$D/digitado" ]; then
 echo inicio > "$D/atual"
 fi ;;
 *)
 echo "comando desconhecido: $*" >&2; exit 1 ;;
esac
"#;

fn adb_falso(d: &Path) -> zylos_ferramentas::mobile::Dispositivo {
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
    let mut dv =
        zylos_ferramentas::mobile::Dispositivo::novo(p).com_serial(Some("emulator-5554".into()));
    dv.intervalo = std::time::Duration::from_millis(20);
    dv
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

fn log(d: &Path) -> String {
    std::fs::read_to_string(d.join("log")).unwrap_or_default()
}

#[tokio::test]
async fn login_inteiro_numa_chamada_com_tela_final_fora_dos_dados() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = registro(d.path());
    let s = reg
        .chamar(
            "mobile.fluxo",
            json!({"passos": [
             {"abrir": "com.exemplo.app"},
             {"digitar": {"texto": "ana@exemplo.com", "em": "E-mail", "limpar": true}},
            {"tocar": "Entrar"},
            ]}),
            &ctx,
        )
        .await
        .unwrap();
    let texto = texto_de(&s);
    assert!(texto.contains("Bem-vindo, ana"), "{texto}");
    assert!(texto.contains("Tela onde parou"), "{texto}");
    let dados = serde_json::to_string(&s.dados).unwrap();
    assert!(
        !dados.contains("Bem-vindo"),
        "o relatório não copia a tela: {dados}"
    );
    let l = log(d.path());
    let limpar = l.find("shell input keyevent 123 67 67").expect(&l);
    let digitar = l.find("shell input text ana@exemplo.com").expect(&l);
    assert!(limpar < digitar, "{l}");
}

#[tokio::test]
async fn erro_no_segundo_passo_nao_executa_o_terceiro_e_mostra_a_tela() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = registro(d.path());
    let s = reg
        .chamar(
            "mobile.fluxo",
            json!({"passos": [
            {"abrir": "com.exemplo.app"},
               {"tocar": "Botão que não existe"},
            {"tocar": "Entrar"},
            ]}),
            &ctx,
        )
        .await
        .unwrap();
    let texto = texto_de(&s);
    assert!(texto.contains("E-mail"), "{texto}");
    assert!(texto.contains("Tela onde parou"), "{texto}");
    let l = log(d.path());
    assert!(
        !l.contains("shell input tap 540 1050"),
        "o terceiro passo não tocou: {l}"
    );
}

#[tokio::test]
async fn passos_junto_de_fluxo_e_erro() {
    let d = tempfile::tempdir().unwrap();
    let (reg, ctx) = registro(d.path());
    let e = reg
        .chamar(
            "mobile.fluxo",
            json!({"fluxo": "abrir: com.exemplo.app", "passos": [{"abrir": "com.exemplo.app"}]}),
            &ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("um só de"), "{e}");
}
