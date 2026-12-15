<!-- modelo: z-ai/glm-5.3[1m] -->
use reqwest::header::{HeaderMap, HeaderValue};
use std::collections::BTreeSet;
use zylos_egress::varredura::{mascarar, Segredos};

/// Monta o trecho de erro seguro: tira a chave do bot, outros segredos conhecidos e corta.
pub fn trecho_seguro(texto: &str, chave: &Segredo) -> String {
    let sem = crate::linguas::sem_chave(texto, chave);
    let (mas, _) = mascarar(&sem, &Segredos::novo());
    crate::linguas::cortar(&mas)
}

/// Le o identificador do pedido dos cabecalhos, aceitando so valores seguramente exibiveis.
pub fn id_pedido(cab: &HeaderMap, chave: &Segredo) -> Option<String> {
    let valor = cab
        .get("x-request-id")
        .or_else(|| cab.get("request-id"))?;
    let texto = std::str::from_utf8(valor.as_bytes()).ok()?;
    if texto.is_empty() || texto.len() > 128 {
        return None;
    }
    if !texto.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return None;
    }
    if !chave.vazio() && chave.expor().chars().count() >= crate::linguas::MIN_CHAVE_MASCARADA {
        let k = chave.expor();
        if k.contains(texto) || texto.contains(k) {
            return None;
        }
    }
    Some(texto.to_string())
}

/// Trecho seguro do erro, com o id do pedido no fim quando disponivel.
pub fn trecho_com_pedido(texto: &str, chave: &Segredo, cab: &HeaderMap) -> String {
    let trecho = trecho_seguro(texto, chave);
    match id_pedido(cab, chave) {
        Some(id) => format!("{} (pedido {})", trecho, id),
        None => trecho,
    }
}

#[cfg(test)]
mod testes_46_1 {
    use super::*;
    use crate::chaves::Segredo;

    fn chave_bot() -> Segredo {
        Segredo::de_fora(&format!("sk-teste-{}", "0123456789abcdefghij"))
    }

    fn corpo() -> String {
        format!(
            "erro: {} outra {} url {}",
            format!("sk-teste-{}", "0123456789abcdefghij"),
            format!("sk-ant-api03-{}", "A".repeat(28)),
            format!("postgres://ana:{}@db/x", "s3nha")
        )
    }

    #[test]
    fn nenhuma_chave_aparece() {
        let chave = chave_bot();
        let res = trecho_seguro(&corpo(), &chave);
        assert!(!res.contains(&format!("sk-teste-{}", "0123456789abcdefghij")));
        assert!(!res.contains(&format!("sk-ant-api03-{}", "A".repeat(28))));
        assert!(!res.contains(&format!("postgres://ana:{}@db/x", "s3nha")));
        assert!(!res.contains("s3nha"));
    }

    #[test]
    fn corpo_grande_e_cortado() {
        let corpo = "x".repeat(5000);
        let res = trecho_seguro(&corpo, &chave_bot());
        assert!(res.chars().count() <= 301);
    }

    #[test]
    fn id_valido_e_aceito() {
        let mut cab = HeaderMap::new();
        cab.insert("x-request-id", HeaderValue::from_static("req_01ABcd-9"));
        let res = trecho_com_pedido(&corpo(), &chave_bot(), &cab);
        assert!(res.contains("(pedido req_01ABcd-9)"));
    }

    #[test]
    fn ids_recusados() {
        let chave = chave_bot();
        let pedaco = &chave.expor()[..20];
        let casos = [
            "",
            &"a".repeat(129),
            "com espaco",
            "com/barra",
            "com\u{e9}acento",
            chave.expor(),
            pedaco,
        ];
        for caso in casos {
            let mut cab = HeaderMap::new();
            cab.insert("x-request-id", HeaderValue::from_str(caso).unwrap_or_else(|_| HeaderValue::from_bytes(caso.as_bytes()).unwrap()));
            assert_eq!(id_pedido(&cab, &chave), None, "recusou falhou para: {:?}", caso);
        }
    }

    #[test]
    fn x_request_id_tem_prioridade() {
        let mut cab = HeaderMap::new();
        cab.insert("request-id", HeaderValue::from_static("req_secundario"));
        cab.insert("x-request-id", HeaderValue::from_static("req_principal"));
        let res = trecho_com_pedido(&corpo(), &chave_bot(), &cab);
        assert!(res.contains("(pedido req_principal)"));
        assert!(!res.contains("req_secundario"));
    }

    #[test]
    valor_com_acento_e_recusado() {
        let mut cab = HeaderMap::new();
        cab.insert("x-request-id", HeaderValue::from_bytes("ré".as_bytes()).unwrap());
        assert_eq!(id_pedido(&cab, &chave_bot()), None);
    }
}

— z-ai/glm-5.3 via GhostCLI · entrada 1505 / saída 1348 tokens
