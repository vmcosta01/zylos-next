//! A pasta do clone: o que é dele, e como trocar sem estragar o que já estava lá.

use std::path::{Path, PathBuf};

use crate::clonar::{clonar, Baixador, PedidoClone, Relatorio};

/// O que a clonagem grava. Só isto é apagado ou trocado numa pasta de clone.
const ITENS: [&str; 4] = ["index.html", "clone.json", "recursos", "marcas"];
/// O resultado da comparação com o original.
pub(crate) const IGUALDADE: &str = "igualdade.json";
/// Onde o clone novo é montado antes de tomar o lugar do antigo.
const NOVO: &str = ".zylos-novo";
/// Onde o clone de antes espera enquanto o novo não está garantido.
const ANTERIOR: &str = ".zylos-anterior";

/// Pasta padrão do clone de um endereço: o nome do site, sem caractere que o Windows recusa.
pub fn nome_do_site(url: &str) -> String {
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let nome = host.replace(|c: char| !c.is_ascii_alphanumeric() && c != '.', "-");
    match nome.trim_matches(['.', '-']) {
        "" => "site".into(),
        n => n.to_string(),
    }
}

/// O clone só entra em pasta nova, vazia ou que já é de um clone.
pub fn conferir(destino: &Path) -> Result<(), String> {
    let mostrar = destino.display();
    let itens = match std::fs::read_dir(destino) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("não consegui abrir {mostrar}: {e}")),
    };
    let eh_clone = || {
        std::fs::read(destino.join("clone.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .is_some_and(|v| v["sha256_original"].is_string())
    };
    // Sobra de uma clonagem interrompida não conta.
    let vazia = itens
        .flatten()
        .all(|i| i.file_name() == NOVO || i.file_name() == ANTERIOR);
    if vazia || eh_clone() {
        return Ok(());
    }
    Err(format!(
        "a pasta {mostrar} já tem outras coisas; escolha uma pasta nova ou vazia"
    ))
}

/// Clona para `destino`. O clone que já estava lá só sai quando o novo está pronto.
pub async fn clonar_em(
    pedido: &PedidoClone,
    destino: &Path,
    baixador: &dyn Baixador,
) -> Result<Relatorio, String> {
    conferir(destino)?;
    let novo = destino.join(NOVO);
    apagar(&novo)?;
    let r = match clonar(pedido, &novo, baixador).await {
        Ok(r) => publicar(&novo, destino).map(|_| r),
        Err(e) => Err(e.to_string()),
    };
    let limpeza = apagar(&novo);
    let r = r?;
    limpeza?;
    apagar(&destino.join(IGUALDADE))?;
    Ok(r)
}

/// Troca o clone de `destino` pelo de `novo`. Se algo falhar no meio (arquivo em uso no
/// Windows, disco cheio), o de antes volta.
fn publicar(novo: &Path, destino: &Path) -> Result<(), String> {
    let lado = guardar(destino)?;
    if let Err(e) = mover(novo, destino) {
        devolver(&lado, destino)?;
        return Err(e);
    }
    apagar(&lado)
}

/// Põe o clone de lado, dentro da própria pasta, e devolve onde ficou.
pub(crate) fn guardar(destino: &Path) -> Result<PathBuf, String> {
    let lado = destino.join(ANTERIOR);
    apagar(&lado)?;
    std::fs::create_dir_all(&lado).map_err(|e| e.to_string())?;
    if let Err(e) = mover(destino, &lado) {
        mover(&lado, destino)?;
        return Err(e);
    }
    Ok(lado)
}

/// Devolve ao lugar o clone que estava de lado.
pub(crate) fn devolver(lado: &Path, destino: &Path) -> Result<(), String> {
    for item in ITENS {
        apagar(&destino.join(item))?;
    }
    mover(lado, destino)?;
    apagar(lado)
}

fn mover(de: &Path, para: &Path) -> Result<(), String> {
    for item in ITENS {
        let origem = de.join(item);
        if origem.exists() {
            std::fs::rename(&origem, para.join(item))
                .map_err(|e| format!("não consegui mover {item}: {e}"))?;
        }
    }
    Ok(())
}

/// Apaga um arquivo, uma pasta ou um link (nunca o que o link aponta).
pub(crate) fn apagar(p: &Path) -> Result<(), String> {
    let r = match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => Err(e),
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(p),
        Ok(_) => std::fs::remove_file(p),
    };
    r.map_err(|e| format!("não consegui apagar {}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clonar::{Baixado, Declaracao};

    struct Site(Option<&'static str>);

    #[async_trait::async_trait]
    impl Baixador for Site {
        async fn baixar(&self, url: &url::Url) -> Result<Baixado, String> {
            let corpo = self.0.ok_or("fora do ar")?;
            Ok(Baixado {
                url: url.clone(),
                tipo: "text/html".into(),
                corpo: corpo.into(),
            })
        }
    }

    fn pedido() -> PedidoClone {
        PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 10,
        }
    }

    #[tokio::test]
    async fn pasta_com_coisas_da_pessoa_nao_e_tocada() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("index.html"), "meu").unwrap();
        let r = clonar_em(&pedido(), d.path(), &Site(Some("<p>x</p>"))).await;
        assert!(r.unwrap_err().contains("já tem outras coisas"));
        assert_eq!(
            std::fs::read_to_string(d.path().join("index.html")).unwrap(),
            "meu"
        );
    }

    #[tokio::test]
    async fn clonar_de_novo_troca_e_falha_nao_perde_o_antigo() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("a/b");
        let ler = || std::fs::read_to_string(destino.join("index.html")).unwrap();
        clonar_em(&pedido(), &destino, &Site(Some("<p>um</p>")))
            .await
            .unwrap();
        std::fs::write(destino.join("anotacao.txt"), "minha").unwrap();
        std::fs::write(destino.join(IGUALDADE), "{}").unwrap();
        assert!(clonar_em(&pedido(), &destino, &Site(None)).await.is_err());
        assert!(ler().contains("um"));
        clonar_em(&pedido(), &destino, &Site(Some("<p>dois</p>")))
            .await
            .unwrap();
        assert!(ler().contains("dois") && !ler().contains("um<"));
        assert!(destino.join("anotacao.txt").exists());
        assert!(!destino.join(IGUALDADE).exists() && !destino.join(NOVO).exists());
    }

    #[tokio::test]
    async fn sobra_de_clonagem_interrompida_nao_impede_a_proxima() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join(NOVO).join("recursos")).unwrap();
        clonar_em(&pedido(), d.path(), &Site(Some("<p>x</p>")))
            .await
            .unwrap();
        assert!(d.path().join("index.html").exists() && !d.path().join(NOVO).exists());
        assert!(!d.path().join(ANTERIOR).exists());
    }

    #[test]
    fn nome_da_pasta_do_site() {
        assert_eq!(
            nome_do_site("https://www.exemplo.com.br/x"),
            "www.exemplo.com.br"
        );
        assert_eq!(nome_do_site("http://[::1]:80/"), "1");
        assert_eq!(nome_do_site("nada"), "site");
    }
}
