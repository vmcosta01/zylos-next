//! `cargo xtask celular-android`: acerta o projeto que o `cargo tauri android init` gera.
//!
//! A pasta `gen/android` não vai para o git, então o que o app precisa a mais no manifesto
//! entra aqui: nada de backup nem de tráfego em claro fora do próprio aparelho, uma activity
//! só, e os filtros de compartilhar e de assistente.

use std::path::Path;

use anyhow::{bail, Context, Result};

const GERADO: &str = "apps/zylos-celular/src-tauri/gen/android/app/src/main";

/// O proxy do app escuta em `127.0.0.1` sem TLS; todo o resto da rede é TLS fixado.
const REDE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="false" />
    <domain-config cleartextTrafficPermitted="true">
        <domain includeSubdomains="false">127.0.0.1</domain>
        <domain includeSubdomains="false">localhost</domain>
        <domain includeSubdomains="false">tauri.localhost</domain>
        <domain includeSubdomains="false">ipc.localhost</domain>
    </domain-config>
</network-security-config>
"#;

const DOMINIOS: [&str; 5] = ["root", "file", "database", "sharedpref", "external"];

/// Android 11: `fullBackupContent`.
fn backup_antigo() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<full-backup-content>\n{}</full-backup-content>\n",
        exclusoes("    ")
    )
}

/// Android 12 em diante: vale também para a cópia direta de um celular para outro.
fn backup_novo() -> String {
    let e = exclusoes("        ");
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<data-extraction-rules>\n    <cloud-backup>\n{e}    </cloud-backup>\n    <device-transfer>\n{e}    </device-transfer>\n</data-extraction-rules>\n"
    )
}

fn exclusoes(recuo: &str) -> String {
    DOMINIOS
        .iter()
        .map(|d| format!("{recuo}<exclude domain=\"{d}\" path=\".\" />\n"))
        .collect()
}

const FILTROS: [(&str, &str); 2] = [
    (
        "android.intent.action.SEND",
        r#"<data android:mimeType="text/plain" />"#,
    ),
    ("android.intent.action.ASSIST", ""),
];

/// Idempotente: rodar de novo não muda nada.
fn acertar_manifesto(texto: &str) -> Result<String> {
    let mut t = texto.to_string();
    for (nome, valor) in [
        ("allowBackup", "false"),
        ("fullBackupContent", "@xml/zylos_backup"),
        ("dataExtractionRules", "@xml/zylos_extracao"),
        ("networkSecurityConfig", "@xml/zylos_rede"),
        ("usesCleartextTraffic", "false"),
    ] {
        t = com_atributo(&t, "<application", nome, valor)?;
    }
    t = com_atributo(&t, "<activity", "launchMode", "singleTask")?;
    for (acao, dado) in FILTROS {
        if t.contains(acao) {
            continue;
        }
        let fim = t
            .find("</activity>")
            .context("manifesto sem </activity>: o projeto gerado mudou")?;
        t.insert_str(
            fim,
            &format!(
                "<intent-filter>\n                <action android:name=\"{acao}\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                {dado}\n            </intent-filter>\n        "
            ),
        );
    }
    Ok(t)
}

/// Põe ou troca `android:<nome>` na primeira tag `tag`, sem tocar em outra.
fn com_atributo(texto: &str, tag: &str, nome: &str, valor: &str) -> Result<String> {
    let inicio = texto
        .match_indices(tag)
        .map(|(i, _)| i + tag.len())
        .find(|i| texto[*i..].starts_with(char::is_whitespace) || texto[*i..].starts_with('>'))
        .with_context(|| format!("manifesto sem {tag}>"))?;
    let fim = inicio + texto[inicio..].find('>').context("tag sem fim")?;
    let atributos = &texto[inicio..fim];
    let chave = format!("android:{nome}=\"");
    let novos = match atributos.find(&chave) {
        Some(i) => {
            let v = i + chave.len();
            let f = v + atributos[v..].find('"').context("atributo sem aspas")?;
            format!("{}{valor}{}", &atributos[..v], &atributos[f..])
        }
        None => format!("\n            {chave}{valor}\"{atributos}"),
    };
    Ok(format!("{}{novos}{}", &texto[..inicio], &texto[fim..]))
}

pub fn rodar(args: Vec<String>) -> Result<()> {
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    acertar(&crate::raiz().join(GERADO))
}

fn acertar(principal: &Path) -> Result<()> {
    let manifesto = principal.join("AndroidManifest.xml");
    let texto = std::fs::read_to_string(&manifesto).with_context(|| {
        format!(
            "{} não existe; rode antes `cargo tauri android init` em apps/zylos-celular/src-tauri",
            manifesto.display()
        )
    })?;
    std::fs::write(&manifesto, acertar_manifesto(&texto)?)?;
    let xml = principal.join("res/xml");
    std::fs::create_dir_all(&xml)?;
    for (nome, conteudo) in [
        ("zylos_rede.xml", REDE.to_string()),
        ("zylos_backup.xml", backup_antigo()),
        ("zylos_extracao.xml", backup_novo()),
    ] {
        std::fs::write(xml.join(nome), conteudo)?;
    }
    println!("projeto Android acertado em {}", principal.display());
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::Value;

    /// Como o tauri-cli 2.13 gera.
    const GERADO_PELO_TAURI: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.INTERNET" />
    <application
        android:icon="@mipmap/ic_launcher"
        android:label="@string/app_name"
        android:theme="@style/Theme.zylos"
        android:usesCleartextTraffic="${usesCleartextTraffic}">
        <activity
            android:configChanges="orientation|keyboardHidden"
            android:launchMode="singleTask"
            android:name=".MainActivity"
            android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
        <provider android:name="androidx.core.content.FileProvider" android:exported="false">
        </provider>
    </application>
</manifest>
"#;

    #[test]
    fn acerta_o_manifesto_uma_vez_so() {
        let uma = acertar_manifesto(GERADO_PELO_TAURI).unwrap();
        assert_eq!(acertar_manifesto(&uma).unwrap(), uma);
        for (trecho, vezes) in [
            ("android:allowBackup=\"false\"", 1),
            ("android:usesCleartextTraffic=\"false\"", 1),
            ("android:dataExtractionRules=\"@xml/zylos_extracao\"", 1),
            ("android:launchMode=", 1),
            ("android.intent.action.SEND\"", 1),
            ("android.intent.action.ASSIST\"", 1),
            ("${", 0),
        ] {
            assert_eq!(uma.matches(trecho).count(), vezes, "{trecho}\n{uma}");
        }
        // Os filtros ficam na activity, não no provider.
        assert!(uma.find("ASSIST").unwrap() < uma.find("</activity>").unwrap());
    }

    #[test]
    fn projeto_estranho_e_erro() {
        assert!(acertar_manifesto("<manifest></manifest>").is_err());
        assert!(acertar_manifesto("<manifest><application /></manifest>").is_err());
    }

    #[test]
    fn grava_os_xml_ao_lado_do_manifesto() {
        let d = tempfile::tempdir().unwrap();
        assert!(acertar(d.path()).is_err());
        std::fs::write(d.path().join("AndroidManifest.xml"), GERADO_PELO_TAURI).unwrap();
        acertar(d.path()).unwrap();
        let novo = std::fs::read_to_string(d.path().join("res/xml/zylos_extracao.xml")).unwrap();
        assert_eq!(novo.matches("<exclude ").count(), 2 * DOMINIOS.len());
    }

    fn json(arq: &str) -> Value {
        let c = crate::raiz().join("apps/zylos-celular/src-tauri").join(arq);
        serde_json::from_str(&std::fs::read_to_string(c).unwrap()).unwrap()
    }

    /// A WebView só fala com o proxy do próprio app, e só com os comandos listados.
    #[test]
    fn a_janela_do_app_nao_alcanca_a_rede_nem_arquivos() {
        let conf = json("tauri.conf.json");
        assert_eq!(conf["identifier"], "dev.zylos.celular");
        let csp = &conf["app"]["security"]["csp"];
        assert_eq!(
            csp["connect-src"],
            "'self' ipc: http://ipc.localhost http://127.0.0.1:*"
        );
        assert_eq!(csp["frame-src"], "'none'");
        for arq in ["capabilities/principal.json", "capabilities/camera.json"] {
            let c = json(arq);
            assert_eq!(c["windows"], serde_json::json!(["main"]));
            for p in c["permissions"].as_array().unwrap() {
                let p = p.as_str().unwrap();
                assert!(
                    p.starts_with("allow-")
                        || p.starts_with("core:event:allow-")
                        || p.starts_with("barcode-scanner:allow-"),
                    "{arq}: {p}"
                );
            }
        }
    }
}
