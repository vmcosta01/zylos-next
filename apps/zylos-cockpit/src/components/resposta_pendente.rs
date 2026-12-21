//! F46.6: marca de execução em andamento no localStorage. Se o app fechar no meio
//! de uma resposta, a marca deixa religar o fluxo ao voltar, e o texto final entra
//! na conversa como qualquer resposta do bot.
//!
//! Chave: "zylos.chat.pendente.<thread_id>"; valor JSON {"execucao": id, "desde_ms": n}.

/// Uma marca vale por 24 h; depois disso é ignorada e apagada.
const VIGENCIA_MS: u64 = 24 * 60 * 60 * 1000;

/// Chave do localStorage para a marca desta thread.
fn chave(thread: &str) -> String {
    format!("zylos.chat.pendente.{thread}")
}

/// O JSON da marca: {"execucao": id, "desde_ms": n}.
fn para_json(execucao: &str, desde_ms: u64) -> String {
    serde_json::json!({ "execucao": execucao, "desde_ms": desde_ms }).to_string()
}

/// Lê o JSON da marca; `None` se estiver quebrado.
fn de_json(valor: &str) -> Option<(String, u64)> {
    let v: serde_json::Value = serde_json::from_str(valor).ok()?;
    Some((v["execucao"].as_str()?.to_string(), v["desde_ms"].as_u64()?))
}

/// A marca venceu (passou de 24 h desde que foi feita)?
fn venceu(desde_ms: u64, agora_ms: u64) -> bool {
    agora_ms.saturating_sub(desde_ms) > VIGENCIA_MS
}

thread_local! {
    /// Execuções que esta página já acompanha (começou ou religou). Trocar de conversa e voltar
    /// não religa de novo uma resposta que o envio original ainda vai gravar; depois de
    /// reiniciar o app a lista começa vazia e a marca do localStorage manda.
    static ACOMPANHANDO: std::cell::RefCell<std::collections::HashSet<String>> =
        Default::default();
}

fn armazenamento() -> Option<web_sys::Storage> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.local_storage().ok().flatten())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Guarda a marca desta thread apontando para a execução que começou agora.
pub fn marcar(thread: &str, execucao: &str, agora_ms: u64) {
    ACOMPANHANDO.with(|a| a.borrow_mut().insert(execucao.to_string()));
    if let Some(s) = armazenamento() {
        let _ = s.set_item(&chave(thread), &para_json(execucao, agora_ms));
    }
}

/// Apaga a marca: a resposta já foi guardada na conversa.
pub fn limpar(thread: &str) {
    if let Some(s) = armazenamento() {
        let _ = s.remove_item(&chave(thread));
    }
}

/// O que fazer com a marca lida: religar a execução, ignorar ou apagar.
#[derive(Debug, PartialEq, Eq)]
enum Decisao {
    Religar(String),
    Ignorar,
    Apagar,
}

fn decidir(bruto: &str, agora_ms: u64, acompanhando: impl Fn(&str) -> bool) -> Decisao {
    match de_json(bruto) {
        None => Decisao::Apagar,
        Some((_, desde)) if venceu(desde, agora_ms) => Decisao::Apagar,
        Some((execucao, _)) if acompanhando(&execucao) => Decisao::Ignorar,
        Some((execucao, _)) => Decisao::Religar(execucao),
    }
}

/// A execução a religar para esta thread, se a marca vale e esta página ainda não a acompanha.
/// Marca vencida ou quebrada é apagada na hora.
pub fn ler(thread: &str, agora_ms: u64) -> Option<String> {
    let s = armazenamento()?;
    let bruto = s.get_item(&chave(thread)).ok().flatten()?;
    let ja = |id: &str| ACOMPANHANDO.with(|a| a.borrow().contains(id));
    match decidir(&bruto, agora_ms, ja) {
        Decisao::Religar(id) => {
            ACOMPANHANDO.with(|a| a.borrow_mut().insert(id.clone()));
            Some(id)
        }
        Decisao::Ignorar => None,
        Decisao::Apagar => {
            let _ = s.remove_item(&chave(thread));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chave_usa_a_thread() {
        assert_eq!(chave("t1"), "zylos.chat.pendente.t1");
    }

    #[test]
    fn json_vai_e_volta() {
        assert_eq!(
            de_json(&para_json("r7", 123)),
            Some(("r7".to_string(), 123))
        );
        assert_eq!(de_json("{ quebrado"), None);
    }

    #[test]
    fn religa_so_o_que_esta_pagina_nao_acompanha() {
        let bruto = para_json("r1", 0);
        assert_eq!(
            decidir(&bruto, 10, |_| false),
            Decisao::Religar("r1".into())
        );
        assert_eq!(decidir(&bruto, 10, |id| id == "r1"), Decisao::Ignorar);
        assert_eq!(decidir(&bruto, VIGENCIA_MS + 1, |_| false), Decisao::Apagar);
        assert_eq!(decidir("{ quebrado", 10, |_| false), Decisao::Apagar);
    }

    #[test]
    fn marca_vence_em_24h() {
        assert!(!venceu(0, VIGENCIA_MS));
        assert!(venceu(0, VIGENCIA_MS + 1));
    }
}
