//! Lista fechada de rotas que a extensão pode chamar. A ponte e o gateway usam a mesma.

use crate::mensagem::Metodo;

/// Diz se a extensão pode chamar `caminho` (completo, com `/api/v1/`, sem query).
///
/// Ficam de fora, de propósito, decidir aprovação, mudar a lista de sites, chaves, provedores
/// e a execução direta de bot (a pergunta passa por `extensao/perguntar`, que cerca o texto
/// das páginas).
pub fn rota_da_extensao(metodo: Metodo, caminho: &str) -> bool {
    let Some(resto) = caminho.strip_prefix("/api/v1/") else {
        return false;
    };
    let partes: Vec<&str> = resto.split('/').collect();
    if !partes.iter().all(|p| trecho_simples(p)) {
        return false;
    }
    match metodo {
        Metodo::Get => matches!(
            partes.as_slice(),
            ["bots"]
                | ["projetos"]
                | ["threads"]
                | ["threads", _, "messages"]
                | ["execucoes", _, "eventos"]
                | ["extensao", "sites"]
                | ["extensao", "logins"]
                | ["peticoes"]
                | ["peticoes", _, "prontos", _, "texto"]
        ),
        Metodo::Post => matches!(
            partes.as_slice(),
            ["threads"]
                | ["threads", _, "messages"]
                | ["execucoes", _, "cancelar"]
                | ["extensao", "perguntar"]
                | ["extensao", "guardar"]
                | ["extensao", "pdf"]
                | ["extensao", "logins"]
                | ["extensao", "sites", "pedir"]
                | ["extensao", "agir"]
                | ["extensao", "registro"]
                | ["peticoes", _, "pje"]
                | ["peticoes", _, "pje", "sim" | "recibo"]
        ),
    }
}

/// Letras, dígitos, `-`, `_` e `.`, sem ser vazio nem só pontos: nada de `..`, `%`, query ou
/// barra invertida.
fn trecho_simples(trecho: &str) -> bool {
    trecho.bytes().any(|b| b != b'.')
        && trecho
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_so_a_lista_no_metodo_certo() {
        let so_get = [
            "bots",
            "projetos",
            "execucoes/7/eventos",
            "extensao/sites",
            "peticoes/7/prontos/peticao.pdf/texto",
        ];
        let so_post = [
            "execucoes/7/cancelar",
            "extensao/perguntar",
            "extensao/guardar",
            "extensao/pdf",
            "extensao/sites/pedir",
            "extensao/agir",
            "extensao/registro",
            "peticoes/7/pje",
            "peticoes/7/pje/sim",
            "peticoes/7/pje/recibo",
        ];
        let os_dois = ["threads", "threads/a-1/messages", "extensao/logins"];
        for (rotas, get, post) in [
            (&so_get[..], true, false),
            (&so_post[..], false, true),
            (&os_dois[..], true, true),
        ] {
            for rota in rotas {
                let caminho = format!("/api/v1/{rota}");
                assert_eq!(rota_da_extensao(Metodo::Get, &caminho), get, "{caminho}");
                assert_eq!(rota_da_extensao(Metodo::Post, &caminho), post, "{caminho}");
            }
        }
    }

    #[test]
    fn recusa_o_que_esta_fora_ou_disfarcado() {
        for caminho in [
            "",
            "bots",
            "/api/v2/bots",
            "/api/v1/bots/",
            "/api/v1//bots",
            "/api/v1/bots?x=1",
            "/api/v1/bots/meu-bot/executar",
            "/api/v1/threads/../messages",
            "/api/v1/threads/%2f/messages",
            "/api/v1/threads/a\\b/messages",
            "/api/v1/threads//messages",
            "/api/v1/aprovacoes/1/decidir",
            "/api/v1/extensao/ligacao/decidir",
            "/api/v1/extensao/sites/remover",
            "/api/v1/navegador/logins",
            "/api/v1/navegador/logins/copia",
            "/api/v1/peticoes/7/assinar",
            "/api/v1/peticoes/7/prontos/../texto",
            "/api/v1/provedores",
        ] {
            assert!(!rota_da_extensao(Metodo::Get, caminho), "GET {caminho}");
            assert!(!rota_da_extensao(Metodo::Post, caminho), "POST {caminho}");
        }
        assert!(!rota_da_extensao(Metodo::Post, "/api/v1/extensao/sites"));
    }
}
