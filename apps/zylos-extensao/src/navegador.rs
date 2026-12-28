//! O que a extensão pede ao navegador, pelo `navegador.js`.

use std::future::Future;
use std::pin::pin;

use futures::future::{select, Either};
use gloo_timers::future::TimeoutFuture;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use zylos_extensao_nucleo::acao::{Desfecho, Passo, Tela};
use zylos_extensao_nucleo::pagina::Pagina;
use zylos_extensao_nucleo::sites::Site;

/// Uma aba da janela atual. Sem permissão para ela, `titulo` e `url` vêm vazios.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Aba {
    pub id: i32,
    pub titulo: String,
    pub url: String,
    pub ativa: bool,
}

/// Um documento aberto dentro da aba: a página do topo ou um quadro dela.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Quadro {
    /// Identidade do documento: muda quando a página navega.
    pub documento: String,
    pub url: String,
    pub topo: bool,
    /// Quantos quadros tem dentro dele, inclusive os que o navegador não deixa ver.
    pub filhos: usize,
}

/// Um arquivo para pôr num campo de anexo, com o resumo que a pessoa conferiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conteudo {
    pub nome: String,
    pub tipo: String,
    pub sha256: String,
    pub base64: String,
}

/// O navegador, atrás de um trait para o teste usar um falso.
pub trait Navegador {
    /// As abas da janela atual.
    async fn abas(&self) -> Result<Vec<Aba>, String>;
    /// Os documentos da aba em que o navegador deixa entrar.
    async fn quadros(&self, aba: i32) -> Result<Vec<Quadro>, String>;
    /// Lê um documento, ou só o trecho selecionado nele. Falha se a aba já saiu dele.
    async fn ler(&self, aba: i32, documento: &str, trecho: bool) -> Result<Pagina, String>;
    /// Os controles de um documento. Falha se o quadro não está à mostra.
    async fn olhar(&self, aba: i32, documento: &str) -> Result<Tela, String>;
    /// Faz um passo num documento. Num clique, `impressao` diz como a tela tem de estar.
    async fn agir(
        &self,
        aba: i32,
        documento: &str,
        passo: &Passo,
        impressao: Option<&str>,
        conteudos: &[Conteudo],
    ) -> Result<Desfecho, String>;
}

/// O navegador de verdade.
#[derive(Clone, Copy)]
pub struct Chrome;

impl Navegador for Chrome {
    async fn abas(&self) -> Result<Vec<Aba>, String> {
        de_json(js::abas().await)
    }

    async fn quadros(&self, aba: i32) -> Result<Vec<Quadro>, String> {
        de_json(js::quadros(aba).await)
    }

    async fn ler(&self, aba: i32, documento: &str, trecho: bool) -> Result<Pagina, String> {
        de_json(js::no_leitor(aba, documento, "ler", trecho.into()).await)
    }

    async fn olhar(&self, aba: i32, documento: &str) -> Result<Tela, String> {
        de_json(js::no_leitor(aba, documento, "olhar", JsValue::NULL).await)
    }

    async fn agir(
        &self,
        aba: i32,
        documento: &str,
        passo: &Passo,
        impressao: Option<&str>,
        conteudos: &[Conteudo],
    ) -> Result<Desfecho, String> {
        let pedido = json!({ "passo": passo, "impressao": impressao, "conteudos": conteudos });
        let agir = pin!(js::no_leitor(
            aba,
            documento,
            "agir",
            pedido.to_string().into()
        ));
        match select(agir, pin!(self.saiu(aba, documento))).await {
            Either::Left((resposta, _)) => de_json(resposta),
            Either::Right(_) => Err("a página saiu do lugar no meio do passo".to_string()),
        }
    }
}

impl Chrome {
    /// Termina quando o documento não está mais na aba. O navegador pode guardar a página de onde
    /// a pessoa saiu, para o botão de voltar: aí o passo que ela fazia nunca responde.
    async fn saiu(&self, aba: i32, documento: &str) {
        let mut faltas = 0;
        while faltas < 2 {
            TimeoutFuture::new(1_000).await;
            let quadros = self.quadros(aba).await.unwrap_or_default();
            if quadros.iter().any(|q| q.documento == documento) {
                faltas = 0;
            } else {
                faltas += 1;
            }
        }
    }
}

/// Pede ao navegador acesso a `sites`, os que a pessoa liberou no zylos. O navegador só mostra a
/// pergunta se a chamada vier direto do clique, por isso ela sai antes de o futuro ser esperado.
pub fn pedir_permissao(sites: &[Site]) -> impl Future<Output = Result<bool, String>> {
    let resposta = js::pedir_permissao(sites.iter().map(origem).collect());
    async move {
        let deu = JsFuture::from(resposta).await.map_err(texto_do_erro)?;
        Ok(deu == JsValue::TRUE)
    }
}

/// Devolve ao navegador todo acesso que a pessoa deu.
pub async fn largar_permissoes() -> Result<(), String> {
    js::largar_permissoes().await.map_err(texto_do_erro)
}

fn origem(site: &Site) -> String {
    let subdominios = if site.com_subdominios { "*." } else { "" };
    format!("*://{subdominios}{}/*", site.host)
}

fn de_json<T: DeserializeOwned>(resposta: Result<JsValue, JsValue>) -> Result<T, String> {
    let texto = resposta.map_err(texto_do_erro)?.as_string();
    serde_json::from_str(&texto.unwrap_or_default()).map_err(|e| e.to_string())
}

fn texto_do_erro(erro: JsValue) -> String {
    if let Some(erro) = erro.dyn_ref::<js_sys::Error>() {
        return erro.message().into();
    }
    erro.as_string()
        .unwrap_or_else(|| "erro do navegador".to_string())
}

pub(crate) mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(raw_module = "./navegador.js")]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub fn ligar(
            ao_receber: &Closure<dyn FnMut(String)>,
            ao_cair: &Closure<dyn FnMut(String)>,
        ) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch)]
        pub fn enviar(porta: &JsValue, texto: &str) -> Result<(), JsValue>;
        #[wasm_bindgen(catch)]
        pub async fn abas() -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch)]
        pub async fn quadros(aba: i32) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch, js_name = noLeitor)]
        pub async fn no_leitor(
            aba: i32,
            documento: &str,
            funcao: &str,
            argumento: JsValue,
        ) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(js_name = pedirPermissao)]
        pub fn pedir_permissao(origens: Vec<String>) -> js_sys::Promise;
        #[wasm_bindgen(catch, js_name = largarPermissoes)]
        pub async fn largar_permissoes() -> Result<(), JsValue>;
        pub fn versao() -> String;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acesso_pedido_vai_so_ate_onde_a_pessoa_liberou() {
        let site = |com_subdominios| Site {
            host: "tjes.jus.br".into(),
            com_subdominios,
        };
        assert_eq!(origem(&site(false)), "*://tjes.jus.br/*");
        assert_eq!(origem(&site(true)), "*://*.tjes.jus.br/*");
    }
}
