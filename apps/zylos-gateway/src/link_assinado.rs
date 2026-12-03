//! Link assinado para decidir uma aprovação fora do cockpit (fase F15, tarefa 15.8), por
//! exemplo num e-mail.
//!
//! O link carrega o id da aprovação, o tenant, o `dono` de quem vai decidir e o vencimento,
//! assinados com HMAC-SHA256. A chave é `ZYLOS_LINKS_SEGREDO` (32 caracteres ou mais) ou,
//! sem ela, uma chave aleatória guardada em `~/.zylos/links.chave` (criada no primeiro uso,
//! só o dono do arquivo lê). Vale uma vez: a decisão fecha o pedido, e o mesmo link depois só
//! mostra que já foi decidido. Abrir o link (GET) nunca decide nada, porque leitores de e-mail
//! e antivírus abrem links sozinhos: a decisão é um POST do formulário da página.

use std::sync::OnceLock;

use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::cofre_tenant::hmac_sha256;

/// Validade máxima de um link, em segundos (o pedido pode vencer antes).
pub const VALIDADE_MAX: i64 = 24 * 3600;

/// O que o link diz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conteudo {
    /// Id da aprovação.
    #[serde(rename = "a")]
    pub aprovacao: String,
    #[serde(rename = "t")]
    pub tenant: String,
    /// Quem decide (fica registrado como autor da decisão).
    #[serde(rename = "d")]
    pub dono: String,
    /// Vence em (segundos Unix).
    #[serde(rename = "e")]
    pub expira_em: i64,
}

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
}

/// Assina: `<conteúdo em base64url>.<hmac em base64url>`.
pub fn assinar(chave: &[u8], c: &Conteudo) -> String {
    let corpo = b64().encode(serde_json::to_vec(c).unwrap_or_default());
    let assinatura = b64().encode(hmac_sha256(chave, corpo.as_bytes()));
    format!("{corpo}.{assinatura}")
}

/// Confere a assinatura e o vencimento.
pub fn conferir(chave: &[u8], token: &str, agora: i64) -> Option<Conteudo> {
    if token.len() > 2048 {
        return None;
    }
    let (corpo, assinatura) = token.split_once('.')?;
    let veio = b64().decode(assinatura).ok()?;
    let certa = hmac_sha256(chave, corpo.as_bytes());
    if veio.len() != certa.len()
        || veio
            .iter()
            .zip(certa.iter())
            .fold(0u8, |a, (x, y)| a | (x ^ y))
            != 0
    {
        return None;
    }
    let c: Conteudo = serde_json::from_slice(&b64().decode(corpo).ok()?).ok()?;
    (c.expira_em > agora).then_some(c)
}

/// A chave desta instalação.
pub fn chave() -> Result<Vec<u8>, String> {
    static CHAVE: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();
    CHAVE
        .get_or_init(|| {
            if let Some(s) =
                crate::bots_api::ambiente("ZYLOS_LINKS_SEGREDO").filter(|s| s.trim().len() >= 32)
            {
                return Ok(s.trim().as_bytes().to_vec());
            }
            let arquivo = zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("links.chave");
            chave_do_arquivo(&arquivo)
        })
        .clone()
}

/// Lê a chave do arquivo ou cria uma nova (32 bytes aleatórios, em hex).
pub fn chave_do_arquivo(arquivo: &std::path::Path) -> Result<Vec<u8>, String> {
    if let Ok(t) = std::fs::read_to_string(arquivo) {
        let t = t.trim();
        if t.len() >= 64 {
            return Ok(t.as_bytes().to_vec());
        }
    }
    let mut b = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    let texto = hex::encode(b);
    if let Some(p) = arquivo.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    gravar_privado(arquivo, &texto).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    Ok(texto.into_bytes())
}

#[cfg(unix)]
fn gravar_privado(arquivo: &std::path::Path, texto: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(arquivo)?;
    f.write_all(texto.as_bytes())
}

#[cfg(not(unix))]
fn gravar_privado(arquivo: &std::path::Path, texto: &str) -> std::io::Result<()> {
    std::fs::write(arquivo, texto)
}

/// O endereço público do gateway (`ZYLOS_URL_PUBLICA`), sem a barra do fim. Sem ele, o link
/// sai só com o caminho.
pub fn url_publica() -> Option<String> {
    crate::bots_api::ambiente("ZYLOS_URL_PUBLICA")
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// Caminho da página do link.
pub fn caminho(token: &str) -> String {
    format!("/api/v1/aprovacoes/link/{token}")
}

/// Escapa texto para HTML.
pub fn html(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Uma página simples (sem script nem recurso de fora).
pub fn pagina(titulo: &str, corpo_html: &str) -> String {
    format!(
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <meta name=\"referrer\" content=\"no-referrer\"><title>{t}</title>\
         <style>body{{font-family:system-ui,sans-serif;max-width:40rem;margin:2rem auto;padding:0 1rem;\
         color:#1b1b1f;background:#fafafa}}pre{{white-space:pre-wrap;background:#eee;padding:.75rem;\
         border-radius:.5rem}}button{{font-size:1rem;padding:.6rem 1.2rem;margin-right:.5rem;\
         border-radius:.5rem;border:1px solid #888;cursor:pointer}}.sim{{background:#1f7a3a;color:#fff}}\
         .nao{{background:#a32020;color:#fff}}@media (prefers-color-scheme:dark){{body{{background:#16161a;\
         color:#eee}}pre{{background:#26262c}}}}</style></head><body><h1>{t}</h1>{corpo_html}</body></html>",
        t = html(titulo)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(exp: i64) -> Conteudo {
        Conteudo {
            aprovacao: "ap-1".into(),
            tenant: "acme".into(),
            dono: "acme:ana".into(),
            expira_em: exp,
        }
    }

    #[test]
    fn assina_confere_e_recusa_adulterado_ou_vencido() {
        let k = b"uma-chave-de-teste-com-32-bytes!!";
        let t = assinar(k, &c(1_000));
        assert_eq!(conferir(k, &t, 999), Some(c(1_000)));
        assert_eq!(conferir(k, &t, 1_000), None, "vencido");
        assert_eq!(conferir(b"outra-chave-de-teste-com-32-byte", &t, 1), None);
        // Trocar o dono no conteúdo invalida a assinatura.
        let (_, sig) = t.split_once('.').unwrap();
        let mut outro = c(1_000);
        outro.dono = "acme:eva".into();
        let corpo = b64().encode(serde_json::to_vec(&outro).unwrap());
        assert_eq!(conferir(k, &format!("{corpo}.{sig}"), 1), None);
        assert_eq!(conferir(k, "lixo", 1), None);
        assert_eq!(conferir(k, &"a.".repeat(2000), 1), None);
    }

    #[test]
    fn chave_fica_no_arquivo_e_e_reaproveitada() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("z").join("links.chave");
        let k1 = chave_do_arquivo(&a).unwrap();
        assert_eq!(k1.len(), 64);
        assert_eq!(chave_do_arquivo(&a).unwrap(), k1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = std::fs::metadata(&a).unwrap().permissions().mode();
            assert_eq!(m & 0o077, 0, "só o dono lê");
        }
    }

    #[test]
    fn escapa_html() {
        assert_eq!(
            html("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
    }
}
