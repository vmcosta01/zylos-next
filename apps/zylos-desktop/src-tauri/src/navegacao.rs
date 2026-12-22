//! O cockpit roda dentro da própria janela do app: sem trava de navegação, um link
//! externo sairia do app e o usuário perderia o cockpit. Aqui decidimos o que fica,
//! o que vai para o navegador do sistema e o que é bloqueado.
//! Regras: esquemas `tauri`, `blob` e `about` ficam sempre; `data:` é sempre
//! bloqueado; `localhost` e `127.0.0.1` só ficam quando o app roda em modo de
//! desenvolvimento (`cfg!(debug_assertions)`), em produção saem para o navegador.
use tauri::{AppHandle, Runtime, Url};
use tauri_plugin_opener::OpenerExt;
use tracing::warn;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Decisao {
    Fica,
    AbreFora,
    Bloqueia,
}

pub fn decidir(url: &Url, dev: bool) -> Decisao {
    let esquema = url.scheme().to_ascii_lowercase();
    match esquema.as_str() {
        "tauri" | "blob" | "about" => Decisao::Fica,
        "http" | "https" if local(url, dev) => Decisao::Fica,
        "http" | "https" | "mailto" => Decisao::AbreFora,
        _ => Decisao::Bloqueia,
    }
}

fn local(url: &Url, dev: bool) -> bool {
    match url.host_str() {
        Some(host) => {
            let host = host.to_ascii_lowercase();
            if host == "tauri.localhost" {
                return true;
            }
            dev && matches!(host.as_str(), "localhost" | "127.0.0.1")
        }
        None => false,
    }
}

pub fn tratador<R: Runtime>(app: AppHandle<R>) -> impl Fn(&Url) -> bool + Send + 'static {
    move |url: &Url| match decidir(url, cfg!(debug_assertions)) {
        Decisao::Fica => true,
        Decisao::AbreFora => {
            if let Err(erro) = app.opener().open_url(url.as_str(), None::<&str>) {
                warn!(esquema = %url.scheme(), "opener falhou: {erro}");
            }
            false
        }
        Decisao::Bloqueia => {
            warn!(esquema = %url.scheme(), "navegação bloqueada");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decide como em produção (sem modo desenvolvimento).
    fn d(s: &str) -> Decisao {
        decidir(&Url::parse(s).expect("url inválida no teste"), false)
    }

    /// Decide como em modo desenvolvimento.
    fn dd(s: &str) -> Decisao {
        decidir(&Url::parse(s).expect("url inválida no teste"), true)
    }

    #[test]
    fn internos_permanecem_no_cockpit() {
        assert_eq!(d("tauri://localhost/x"), Decisao::Fica);
        assert_eq!(d("http://tauri.localhost/"), Decisao::Fica);
        assert_eq!(d("https://tauri.localhost/"), Decisao::Fica);
    }

    #[test]
    fn anexos_e_paginas_internas_tambem_ficam() {
        assert_eq!(d("blob:http://tauri.localhost/abc"), Decisao::Fica);
        assert_eq!(d("about:blank"), Decisao::Fica);
    }

    #[test]
    fn locais_saem_em_producao_e_ficam_em_desenvolvimento() {
        assert_eq!(d("http://localhost:8080/"), Decisao::AbreFora);
        assert_eq!(d("http://127.0.0.1:3917/api"), Decisao::AbreFora);
        assert_eq!(dd("http://localhost:8080/"), Decisao::Fica);
        assert_eq!(dd("http://127.0.0.1:3917/api"), Decisao::Fica);
        assert_eq!(dd("https://tauri.localhost/"), Decisao::Fica);
    }

    #[test]
    fn externos_saem_para_o_navegador_do_sistema() {
        assert_eq!(d("https://exemplo.com"), Decisao::AbreFora);
        assert_eq!(d("http://exemplo.com"), Decisao::AbreFora);
        assert_eq!(d("mailto:a@b.c"), Decisao::AbreFora);
    }

    #[test]
    fn hospede_parecido_com_local_nao_passa_de_exterior() {
        assert_eq!(d("https://localhost.exemplo.com"), Decisao::AbreFora);
        assert_eq!(dd("https://localhost.exemplo.com"), Decisao::AbreFora);
    }

    #[test]
    fn esquemas_nao_previstos_sao_bloqueados() {
        assert_eq!(d("file:///C:/x"), Decisao::Bloqueia);
        assert_eq!(d("javascript:alert(1)"), Decisao::Bloqueia);
        assert_eq!(d("ftp://x"), Decisao::Bloqueia);
    }

    #[test]
    fn data_e_sempre_bloqueado() {
        assert_eq!(d("data:text/plain,oi"), Decisao::Bloqueia);
        assert_eq!(d("data:text/html,x"), Decisao::Bloqueia);
        assert_eq!(dd("data:text/plain,oi"), Decisao::Bloqueia);
        assert_eq!(dd("data:text/html,x"), Decisao::Bloqueia);
    }

    #[test]
    fn esquema_em_maiusculas_se_guia_pelo_valor_minusculo() {
        assert_eq!(d("HTTPS://exemplo.com"), Decisao::AbreFora);
        assert_eq!(dd("HTTP://LOCALHOST:8080/"), Decisao::Fica);
        assert_eq!(d("HTTP://LOCALHOST:8080/"), Decisao::AbreFora);
        assert_eq!(d("TAURI://localhost/x"), Decisao::Fica);
    }
}
