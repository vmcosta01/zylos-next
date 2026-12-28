//! "Anota isso" sem conexão (F89.12): a anotação fica no aparelho até o gateway confirmar.
//!
//! Cada uma tem a sua chave no localStorage, `zylos.anotar.<chave>`: duas abas não apagam a
//! anotação uma da outra. O gateway ignora chave repetida, então mandar de novo não duplica.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gateway_http::{self as http, ErroHttp};
use crate::nativo;

const PREFIXO: &str = "zylos.anotar.";
const DO_CELULAR: &str = "celular:";
/// De quanto em quanto tempo o que ficou no aparelho é mandado de novo.
pub const TENTAR_MS: u32 = 20_000;
/// Avisa as telas que uma anotação chegou ao gateway.
pub const EVENTO: &str = "zylos-anotado";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anotacao {
    pub chave: String,
    pub texto: String,
    pub quando: String,
    /// Quem escreveu ([`eu`]): outra conta no mesmo aparelho não recebe a anotação.
    quem: String,
}

/// Quem está usando. No celular é o PC pareado: o que foi escrito para um não vai a outro.
/// `None`: celular sem par, e nada é enviado.
fn eu() -> Option<String> {
    match nativo::injetado() {
        Some(i) if i.celular => i.pc.map(|pc| format!("{DO_CELULAR}{pc}")),
        _ => Some(crate::auth::current_user()),
    }
}

fn local() -> Option<web_sys::Storage> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()?.local_storage().ok().flatten()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// As que `serve` aceita pelo dono, da mais antiga para a mais nova.
fn escolher(brutas: impl Iterator<Item = String>, serve: impl Fn(&str) -> bool) -> Vec<Anotacao> {
    let mut todas: Vec<Anotacao> = brutas
        .filter_map(|b| serde_json::from_str(&b).ok())
        .filter(|a: &Anotacao| serve(&a.quem))
        .collect();
    todas.sort_by(|a, b| a.quando.cmp(&b.quando));
    todas
}

fn guardadas(serve: impl Fn(&str) -> bool) -> Vec<Anotacao> {
    let Some(s) = local() else { return Vec::new() };
    let chaves = (0..s.length().unwrap_or(0)).filter_map(|i| s.key(i).ok().flatten());
    let brutas = chaves
        .filter(|c| c.starts_with(PREFIXO))
        .filter_map(|c| s.get_item(&c).ok().flatten());
    escolher(brutas, serve)
}

/// As anotações desta pessoa que ainda não chegaram ao gateway.
pub fn no_aparelho() -> Vec<Anotacao> {
    eu().map_or_else(Vec::new, |eu| guardadas(|quem| quem == eu))
}

/// No celular, as que foram escritas para outro PC: só vão a este se a pessoa mandar.
pub fn de_outro_pc() -> Vec<Anotacao> {
    match eu() {
        Some(eu) if nativo::no_celular() => {
            guardadas(|quem| quem.starts_with(DO_CELULAR) && quem != eu)
        }
        _ => Vec::new(),
    }
}

fn gravar(a: &Anotacao) -> bool {
    let (Some(s), Ok(json)) = (local(), serde_json::to_string(a)) else {
        return false;
    };
    s.set_item(&format!("{PREFIXO}{}", a.chave), &json).is_ok()
}

/// A anotação de outro PC passa a ser deste.
pub fn trazer(a: Anotacao) -> bool {
    eu().is_some_and(|quem| gravar(&Anotacao { quem, ..a }))
}

pub fn apagar(chave: &str) {
    if let Some(s) = local() {
        let _ = s.remove_item(&format!("{PREFIXO}{chave}"));
    }
}

/// Guarda no aparelho. `false`: o navegador não deixou, e o texto precisa ficar na tela.
pub fn guardar(texto: &str) -> bool {
    let Some(quem) = eu() else { return false };
    gravar(&Anotacao {
        chave: uuid::Uuid::new_v4().simple().to_string(),
        texto: texto.to_string(),
        quando: String::from(js_sys::Date::new_0().to_iso_string()),
        quem,
    })
}

/// Manda o que está no aparelho e devolve o que o gateway fez de cada uma, com o primeiro erro.
pub async fn enviar() -> (Vec<Value>, Option<ErroHttp>) {
    let mut feitas = Vec::new();
    let mut erro = None;
    for a in no_aparelho() {
        // O celular mudou de PC no meio do envio.
        if eu().as_ref() != Some(&a.quem) {
            break;
        }
        let corpo = serde_json::json!({
            "chave": a.chave, "texto": a.texto, "quando": a.quando, "canal": "tela",
        });
        match http::post_json_detalhado_http("/api/v1/cerebro/anotar", &corpo).await {
            Ok(v) => {
                apagar(&a.chave);
                feitas.push(v);
            }
            Err(e) => {
                let sem_conexao = e.status.is_none();
                erro.get_or_insert(e);
                if sem_conexao {
                    break;
                }
            }
        }
    }
    if !feitas.is_empty() {
        if let (Some(w), Ok(ev)) = (web_sys::window(), web_sys::Event::new(EVENTO)) {
            let _ = w.dispatch_event(&ev);
        }
    }
    (feitas, erro)
}

/// Liga o reenvio (uma vez, ao montar o app): na abertura, a cada 20 s e quando a rede volta.
#[cfg(target_arch = "wasm32")]
pub fn ligar() {
    use std::{cell::Cell, rc::Rc};
    use wasm_bindgen::{closure::Closure, JsCast};

    // No celular o app é montado de novo a cada pareamento.
    thread_local!(static LIGADO: Cell<bool> = const { Cell::new(false) });
    if LIGADO.replace(true) {
        return;
    }

    let ocupado: Rc<Cell<bool>> = Rc::default();
    let tentar = move || {
        if ocupado.get() || no_aparelho().is_empty() {
            return;
        }
        ocupado.set(true);
        let ocupado = ocupado.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let _ = enviar().await;
            ocupado.set(false);
        });
    };
    tentar();
    let ao_voltar = Closure::<dyn FnMut()>::new(tentar.clone());
    if let Some(w) = web_sys::window() {
        let _ = w.add_event_listener_with_callback("online", ao_voltar.as_ref().unchecked_ref());
    }
    ao_voltar.forget();
    gloo_timers::callback::Interval::new(TENTAR_MS, tentar).forget();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_as_da_pessoa_na_ordem_em_que_escreveu() {
        let a = |chave: &str, quando: &str, quem: &str| {
            serde_json::to_string(&Anotacao {
                chave: chave.into(),
                texto: "t".into(),
                quando: quando.into(),
                quem: quem.into(),
            })
            .unwrap()
        };
        let brutas = vec![
            a("2", "2026-12-26T10:05:00.000Z", "local"),
            "quebrada".to_string(),
            a("3", "2026-12-26T10:01:00.000Z", "outra"),
            a("1", "2026-12-26T10:00:00.000Z", "local"),
        ];
        let chaves: Vec<String> = escolher(brutas.into_iter(), |quem| quem == "local")
            .into_iter()
            .map(|a| a.chave)
            .collect();
        assert_eq!(chaves, ["1", "2"]);
    }
}
