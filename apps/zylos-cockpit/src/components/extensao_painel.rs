//! A extensão do navegador nas Preferências (F87): instalar, dar o primeiro sim, liberar sites
//! e desligar. As decisões só existem aqui; pela porta da extensão elas são recusadas.

use crate::components::hitl_approval_panel::data_local;
use crate::gateway_http::{get_json_detalhado, post_json_detalhado};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

const LIGACAO: &str = "/api/v1/extensao/ligacao";
const DECIDIR: &str = "/api/v1/extensao/ligacao/decidir";
const DESLIGAR: &str = "/api/v1/extensao/desligar";
const SITES: &str = "/api/v1/extensao/sites";
const REMOVER: &str = "/api/v1/extensao/sites/remover";
const INSTALAR: &str = "/api/v1/extensao/instalar";
const DESINSTALAR: &str = "/api/v1/extensao/desinstalar";
const REGISTRO: &str = "/api/v1/extensao/registro";

/// Com que frequência a tela confere se um navegador pediu para se ligar.
const CONFERIR_A_CADA: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Estado {
    ligacao: Ligacao,
    sites: Vec<Site>,
    pedidos: Vec<Site>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "situacao", rename_all = "snake_case")]
enum Ligacao {
    NaoPedida,
    Esperando,
    Aceita,
    Recusada,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Site {
    host: String,
    com_subdominios: bool,
}

impl Site {
    /// Como o zylos escreve e recebe: `*.` na frente vale para os endereços dentro dele.
    fn escrito(&self) -> String {
        if self.com_subdominios {
            format!("*.{}", self.host)
        } else {
            self.host.clone()
        }
    }
}

#[derive(Clone, Copy)]
struct Tela {
    estado: RwSignal<Option<Estado>>,
    /// A pasta para escolher no navegador, depois de instalar.
    pasta: RwSignal<Option<String>>,
    erro: RwSignal<Option<String>>,
}

impl Tela {
    fn conferir(self) {
        spawn_local(async move { self.mostrar(get_json_detalhado(LIGACAO).await) });
    }

    /// Toda decisão responde com o estado novo.
    fn decidir(self, rota: &'static str, corpo: Value) {
        spawn_local(async move { self.mostrar(post_json_detalhado(rota, &corpo).await) });
    }

    // A resposta pode chegar depois que a tela fechou: por isso os `try_`.
    fn mostrar(self, resposta: Result<Estado, String>) {
        let erro = match resposta {
            Ok(novo) => {
                // Trocar só quando mudou: a tela não se redesenha debaixo do clique.
                let mudou = |e: &Option<Estado>| e.as_ref() != Some(&novo);
                if self.estado.try_with_untracked(mudou) == Some(true) {
                    self.estado.try_set(Some(novo));
                }
                None
            }
            Err(e) => Some(e),
        };
        self.erro.try_set(erro);
    }

    fn arquivos(self, rota: &'static str) {
        spawn_local(async move {
            let erro = match post_json_detalhado::<_, Value>(rota, &json!({})).await {
                Ok(v) => {
                    let pasta = v["pasta"].as_str().map(str::to_string);
                    self.pasta.try_set(pasta);
                    None
                }
                Err(e) => Some(e),
            };
            self.erro.try_set(erro);
        });
    }
}

#[component]
pub fn ExtensaoDoNavegador() -> impl IntoView {
    let tela = Tela {
        estado: RwSignal::new(None),
        pasta: RwSignal::new(None),
        erro: RwSignal::new(None),
    };
    tela.conferir();
    if let Ok(relogio) = set_interval_with_handle(move || tela.conferir(), CONFERIR_A_CADA) {
        on_cleanup(move || relogio.clear());
    }
    view! {
        <p>{crate::t!(
            "Um painel ao lado da página, no Chrome e no Edge: lê a página que você anexar, responde citando o trecho e guarda nas suas coleções.",
            "A panel beside the page, in Chrome and Edge: it reads the page you attach, answers quoting the passage and saves it to your collections."
        )}</p>
        {move || tela.estado.get().map(|e| view! {
            <Situacao tela ligacao=e.ligacao />
            <Sites tela liberados=e.sites pedidos=e.pedidos />
        })}
        <OQueFez />
        <div style="display:flex;gap:8px;flex-wrap:wrap">
            <button class="btn btn-sm" data-teste="extensao-instalar" on:click=move |_| tela.arquivos(INSTALAR)>
                {crate::t!("Instalar no navegador", "Install in the browser")}
            </button>
            <button class="btn btn-sm" data-teste="extensao-tirar-do-pc" on:click=move |_| tela.arquivos(DESINSTALAR)>
                {crate::t!("Tirar do computador", "Remove from this computer")}
            </button>
        </div>
        {move || tela.pasta.get().map(passos)}
        {move || tela.erro.get().map(|e| view! { <p role="alert" style="margin:0">{e}</p> })}
    }
}

/// O navegador não deixa um programa instalar a extensão sozinho: este pedaço é da pessoa.
fn passos(pasta: String) -> impl IntoView {
    view! {
        <ol data-teste="extensao-passos">
            <li>{crate::t!("No Chrome, abra chrome://extensions; no Edge, edge://extensions.", "In Chrome, open chrome://extensions; in Edge, edge://extensions.")}</li>
            <li>{crate::t!("Ligue o Modo do desenvolvedor.", "Turn on Developer mode.")}</li>
            <li>{crate::t!("Clique em Carregar sem compactação e escolha esta pasta:", "Click Load unpacked and choose this folder:")} " " <code>{pasta}</code></li>
            <li>{crate::t!("Clique no ícone do zylos no navegador e volte aqui para dizer sim.", "Click the zylos icon in the browser and come back here to say yes.")}</li>
        </ol>
    }
}

#[component]
fn Situacao(tela: Tela, ligacao: Ligacao) -> impl IntoView {
    let frase = match ligacao {
        Ligacao::NaoPedida => crate::t!("Nenhum navegador pediu para se ligar ainda.", "No browser has asked to connect yet."),
        Ligacao::Esperando => crate::t!(
            "Um navegador quer se ligar ao zylos. Diga sim só se foi você que abriu a extensão agora.",
            "A browser wants to connect to zylos. Say yes only if you just opened the extension yourself."
        ),
        Ligacao::Aceita => crate::t!("A extensão está ligada.", "The extension is connected."),
        Ligacao::Recusada => crate::t!("A extensão está desligada.", "The extension is off."),
    };
    let sim = move |rotulo| {
        view! {
            <button class="btn btn-sm" data-teste="extensao-sim"
                on:click=move |_| tela.decidir(DECIDIR, json!({ "aceitar": true }))>{rotulo}</button>
        }
    };
    let botoes = match ligacao {
        Ligacao::NaoPedida => ().into_any(),
        Ligacao::Esperando => view! {
            {sim(crate::t!("Sim, ligar", "Yes, connect"))}
            <button class="btn btn-sm" data-teste="extensao-nao"
                on:click=move |_| tela.decidir(DECIDIR, json!({ "aceitar": false }))>{crate::t!("Não", "No")}</button>
        }
        .into_any(),
        Ligacao::Aceita => view! {
            <button class="btn btn-sm" data-teste="extensao-desligar"
                on:click=move |_| tela.decidir(DESLIGAR, json!({}))>{crate::t!("Desligar e parar tudo", "Turn off and stop everything")}</button>
        }
        .into_any(),
        Ligacao::Recusada => sim(crate::t!("Ligar de novo", "Connect again")).into_any(),
    };
    view! {
        <p role="status" data-teste="extensao-situacao" style="margin:0">{frase}</p>
        <div style="display:flex;gap:8px">{botoes}</div>
    }
}

#[component]
fn Sites(tela: Tela, liberados: Vec<Site>, pedidos: Vec<Site>) -> impl IntoView {
    let botao = move |site: &Site, rota: &'static str, rotulo| {
        let corpo = json!({ "site": site.escrito() });
        view! { <button class="btn btn-sm" on:click=move |_| tela.decidir(rota, corpo.clone())>{rotulo}</button> }
    };
    let pedido = move |site: Site| {
        view! {
            <li data-teste="extensao-pedido">
                {crate::t!("O painel pede para ler", "The panel asks to read")} " " <strong>{site.escrito()}</strong> " "
                {botao(&site, SITES, crate::t!("Liberar", "Allow"))} " "
                {botao(&site, REMOVER, crate::t!("Não", "No"))}
            </li>
        }
    };
    let liberado = move |site: Site| {
        view! {
            <li data-teste="extensao-site">{site.escrito()} " " {botao(&site, REMOVER, crate::t!("Tirar", "Remove"))}</li>
        }
    };
    let vazio = liberados.is_empty().then(|| {
        view! { <p style="margin:0">{crate::t!("Nenhum site liberado.", "No allowed sites.")}</p> }
    });
    let novo = NodeRef::<leptos::html::Input>::new();
    let liberar = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let site = novo.get_untracked().map(|campo| campo.value());
        if let Some(site) = site.filter(|s| !s.trim().is_empty()) {
            tela.decidir(SITES, json!({ "site": site.trim() }));
        }
    };
    view! {
        <ul>{pedidos.into_iter().map(pedido).collect_view()}</ul>
        <h3>{crate::t!("Sites que o painel pode ler", "Sites the panel can read")}</h3>
        {vazio}
        <ul>{liberados.into_iter().map(liberado).collect_view()}</ul>
        <form on:submit=liberar style="display:flex;gap:8px;flex-wrap:wrap">
            <input class="input" node_ref=novo placeholder="exemplo.com.br" data-teste="extensao-novo-site"
                aria-label=crate::t!("Site para liberar", "Site to allow") />
            <button class="btn btn-sm" type="submit">{crate::t!("Liberar", "Allow")}</button>
        </form>
        <p style="color:var(--ink-2);margin:0">{crate::t!(
            "Com *. na frente, vale também para os endereços dentro dele. Os bancos, gerenciadores de senha e telas de login mais usados nunca são lidos, nem se você liberar.",
            "With *. in front, it also covers addresses inside it. The most used banks, password managers and login screens are never read, even if you allow them."
        )}</p>
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Registro {
    acoes: Vec<Acao>,
}

/// Uma linha do registro: a intenção antes de agir ou o desfecho depois.
#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Acao {
    volta: u64,
    ordem: u64,
    acao: String,
    controle: String,
    site: String,
    desfecho: Option<String>,
    quando: String,
}

/// Uma linha por passo. Intenção sem desfecho fica: algo pode ter acontecido sem ser anotado.
fn um_por_passo(acoes: Vec<Acao>) -> Vec<Acao> {
    let terminou = |a: &Acao| {
        let par = (a.volta, a.ordem);
        acoes
            .iter()
            .any(|b| b.desfecho.is_some() && (b.volta, b.ordem) == par)
    };
    let fica = |a: &&Acao| a.desfecho.is_some() || !terminou(a);
    acoes.iter().filter(fica).cloned().collect()
}

/// O que a extensão fez nas páginas. O que foi digitado não aparece porque não é guardado.
#[component]
fn OQueFez() -> impl IntoView {
    let acoes = RwSignal::new(None::<Result<Vec<Acao>, String>>);
    let mostrar = move |_| {
        spawn_local(async move {
            let resposta = get_json_detalhado::<Registro>(REGISTRO).await;
            acoes.try_set(Some(resposta.map(|r| um_por_passo(r.acoes))));
        });
    };
    let linha = |a: Acao| {
        let fim = a.desfecho.unwrap_or_else(|| {
            crate::t!(
                "sem resposta; confira na página",
                "no result; check the page"
            )
            .to_string()
        });
        view! {
            <li>{data_local(&a.quando)} ", " {a.site} ": " {a.acao} " " <strong>{a.controle}</strong> ", " {fim}</li>
        }
    };
    let lista = move || {
        match acoes.get()? {
        Err(e) => Some(view! { <p role="alert" style="margin:0">{e}</p> }.into_any()),
        Ok(v) if v.is_empty() => Some(
            view! { <p style="margin:0">{crate::t!("Ela ainda não preencheu nem clicou em nada.", "It has not filled in or clicked anything yet.")}</p> }
                .into_any(),
        ),
        Ok(v) => Some(view! { <ul data-teste="extensao-registro">{v.into_iter().map(linha).collect_view()}</ul> }.into_any()),
    }
    };
    view! {
        <h3>{crate::t!("O que ela fez nas páginas", "What it did on pages")}</h3>
        <button class="btn btn-sm" style="align-self:flex-start" data-teste="extensao-ver-registro" on:click=mostrar>
            {crate::t!("Mostrar os últimos passos", "Show the latest steps")}
        </button>
        {lista}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_o_que_o_zylos_manda() {
        let texto = r#"{"ligacao":{"situacao":"aceita","em":"2026-12-25T10:00:00Z","por":"dono"},
            "sites":[{"host":"a.test","com_subdominios":true}],
            "pedidos":[{"host":"b.test","com_subdominios":false}]}"#;
        let estado: Estado = serde_json::from_str(texto).unwrap();
        assert_eq!(estado.ligacao, Ligacao::Aceita);
        assert_eq!(estado.sites[0].escrito(), "*.a.test");
        assert_eq!(estado.pedidos[0].escrito(), "b.test");
    }

    #[test]
    fn passo_sem_desfecho_continua_na_lista() {
        let texto = r#"{"acoes":[
            {"volta":2,"ordem":1,"fase":"intencao","acao":"clicar","controle":"Enviar","site":"a.test",
             "sim":true,"desfecho":null,"quando":"2026-12-26T10:01:00Z","quem":"dono"},
            {"volta":1,"ordem":1,"fase":"desfecho","acao":"preencher","controle":"Nome","site":"a.test",
             "sim":true,"desfecho":"feito","quando":"2026-12-26T10:00:01Z","quem":"dono"},
            {"volta":1,"ordem":1,"fase":"intencao","acao":"preencher","controle":"Nome","site":"a.test",
             "sim":true,"desfecho":null,"quando":"2026-12-26T10:00:00Z","quem":"dono"}]}"#;
        let registro: Registro = serde_json::from_str(texto).unwrap();
        let passos = um_por_passo(registro.acoes);
        let vistos: Vec<_> = passos
            .iter()
            .map(|a| (a.controle.as_str(), a.desfecho.as_deref()))
            .collect();
        assert_eq!(vistos, [("Enviar", None), ("Nome", Some("feito"))]);
    }
}
