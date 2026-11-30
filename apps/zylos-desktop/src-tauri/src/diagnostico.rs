//! "Ajuda → Gerar diagnóstico" (19.E3) e a leitura de logs para a aba Logs do cockpit (19.E4).
//!
//! O diagnóstico é um `.zip` na pasta `<dados>/diagnosticos/` com:
//! - `resumo.json`: versão do app, sistema, arquitetura, situação do gateway e as respostas de
//!   `/health`, `/sistema/executores` e `/sistema/busca` (o mesmo que o `zylos-cli doutor`
//!   confere: executores de código, provedores de busca, saúde);
//! - `desktop.log` e `gateway.log`: as últimas 2.000 linhas de cada um;
//! - `desktop.json`: a configuração do desktop, sem o token do gateway remoto.
//!
//! Tudo passa por [`crate::logs::mascarar`]: os valores das chaves do cofre, o token do
//! processo e o do remoto saem, e o detector do F14 tira o resto. Nada é enviado sozinho:
//! o app só abre a pasta com o arquivo para a pessoa decidir o que fazer.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::config::ConfigDesktop;
use crate::logs;

/// Linhas de cada log no diagnóstico.
pub const LINHAS_NO_DIAGNOSTICO: usize = 2000;

/// Fontes de log que o cockpit pode ler.
pub fn prefixo_da_fonte(fonte: &str) -> Option<&'static str> {
    match fonte {
        "desktop" => Some("desktop"),
        "gateway" => Some("gateway"),
        _ => None,
    }
}

/// Segredos que nunca saem: valores do cofre, token do processo e do remoto.
pub fn segredos_conhecidos(cfg: &ConfigDesktop, token: Option<&str>) -> Vec<String> {
    let (vars, _) = crate::segredos::ambiente(&crate::segredos::CofreSistema, &cfg.chaves_no_cofre);
    let mut v: Vec<String> = vars.into_iter().map(|(_, valor)| valor).collect();
    v.extend(token.map(str::to_string));
    v.extend(cfg.gateway_remoto.as_ref().and_then(|r| r.token.clone()));
    v
}

/// Últimas linhas de um log, já mascaradas.
pub fn ler(pasta: &Path, prefixo: &str, linhas: usize, conhecidos: &[String]) -> Vec<String> {
    logs::ultimas_linhas(pasta, prefixo, linhas)
        .into_iter()
        .map(|l| logs::mascarar(&l, conhecidos))
        .collect()
}

/// Configuração sem o token do remoto.
pub fn config_sem_segredos(cfg: &ConfigDesktop) -> Value {
    let mut v = serde_json::to_value(cfg).unwrap_or(Value::Null);
    if let Some(t) = v.pointer_mut("/gateway_remoto/token") {
        if !t.is_null() {
            *t = Value::String("••••".into());
        }
    }
    v
}

/// O que vai no zip, já pronto (separado da escrita para dar para testar).
pub struct Conteudo {
    pub resumo: Value,
    pub desktop: Vec<String>,
    pub gateway: Vec<String>,
    pub config: Value,
}

/// Grava o zip em `pasta` e devolve o caminho.
pub fn gravar_zip(
    pasta: &Path,
    agora_unix: u64,
    c: &Conteudo,
    conhecidos: &[String],
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(pasta)?;
    let caminho = pasta.join(format!("zylos-diagnostico-{agora_unix}.zip"));
    let arquivo = std::fs::File::create(&caminho)?;
    let mut zip = zip::ZipWriter::new(arquivo);
    let opcoes = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let json_mascarado = |v: &Value| {
        let mut v = v.clone();
        logs::mascarar_json(&mut v, conhecidos);
        serde_json::to_string_pretty(&v).unwrap_or_default()
    };
    let partes: [(&str, String); 4] = [
        ("resumo.json", json_mascarado(&c.resumo)),
        ("desktop.json", json_mascarado(&c.config)),
        ("desktop.log", c.desktop.join("\n")),
        ("gateway.log", c.gateway.join("\n")),
    ];
    for (nome, texto) in partes {
        zip.start_file(nome, opcoes)
            .map_err(std::io::Error::other)?;
        zip.write_all(texto.as_bytes())?;
    }
    zip.finish().map_err(std::io::Error::other)?;
    Ok(caminho)
}

/// Pergunta ao gateway o que o `doutor` olharia. Falha vira texto no resumo, não erro.
pub async fn perguntar_ao_gateway(
    http: &reqwest::Client,
    base: &str,
    token: Option<&str>,
) -> Value {
    let mut saida = serde_json::Map::new();
    for (chave, rota) in [
        ("health", "/api/v1/health"),
        ("executores", "/api/v1/sistema/executores"),
        ("busca", "/api/v1/sistema/busca"),
    ] {
        let mut req = http
            .get(format!("{}{rota}", base.trim_end_matches('/')))
            .timeout(std::time::Duration::from_secs(5));
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        let v = match req.send().await {
            Ok(r) => {
                let status = r.status().as_u16();
                match r.json::<Value>().await {
                    Ok(j) if (200..300).contains(&status) => j,
                    Ok(j) => json!({ "status": status, "corpo": j }),
                    Err(e) => json!({ "status": status, "erro": e.to_string() }),
                }
            }
            Err(e) => json!({ "erro": e.to_string() }),
        };
        saida.insert(chave.into(), v);
    }
    Value::Object(saida)
}

/// Dados do sistema para o resumo.
pub fn sistema() -> Value {
    json!({
        "app": env!("CARGO_PKG_VERSION"),
        "so": std::env::consts::OS,
        "familia": std::env::consts::FAMILY,
        "arquitetura": std::env::consts::ARCH,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn zip_tem_as_quatro_partes_e_nenhum_segredo() {
        let dir = tempfile::tempdir().unwrap();
        let segredo = "valor-do-cofre-9876543210".to_string();
        let cfg = ConfigDesktop {
            gateway_remoto: Some(crate::config::GatewayRemoto {
                url: "https://g.exemplo".into(),
                token: Some("token-do-remoto-abcdef".into()),
            }),
            ..Default::default()
        };
        let c = Conteudo {
            resumo: json!({ "sistema": sistema(), "nota": format!("usou {segredo}") }),
            desktop: vec![format!("linha com {segredo}")]
                .into_iter()
                .map(|l| logs::mascarar(&l, std::slice::from_ref(&segredo)))
                .collect(),
            gateway: vec!["gateway pronto".into()],
            config: config_sem_segredos(&cfg),
        };
        let caminho = gravar_zip(dir.path(), 42, &c, std::slice::from_ref(&segredo)).unwrap();
        assert!(caminho.ends_with("zylos-diagnostico-42.zip"));
        let mut z = zip::ZipArchive::new(std::fs::File::open(&caminho).unwrap()).unwrap();
        let mut nomes: Vec<String> = z.file_names().map(|n| n.unwrap().into_owned()).collect();
        nomes.sort();
        assert_eq!(
            nomes,
            ["desktop.json", "desktop.log", "gateway.log", "resumo.json"]
        );
        let mut tudo = String::new();
        for i in 0..z.len() {
            z.by_index(i).unwrap().read_to_string(&mut tudo).unwrap();
        }
        assert!(!tudo.contains(&segredo), "{tudo}");
        assert!(!tudo.contains("token-do-remoto-abcdef"), "{tudo}");
        assert!(tudo.contains("gateway pronto"));
        assert!(tudo.contains(std::env::consts::OS));
    }

    #[test]
    fn so_duas_fontes_de_log() {
        assert_eq!(prefixo_da_fonte("desktop"), Some("desktop"));
        assert_eq!(prefixo_da_fonte("gateway"), Some("gateway"));
        assert_eq!(prefixo_da_fonte("../etc"), None);
    }
}
