//! Os arquivos do PC dentro do app do celular (F95 95.4): navegar na pasta que o dono
//! escolheu no PC e baixar, com o PIN ou a digital a cada arquivo.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::json;

use super::projeto_biblioteca::tamanho_legivel;
use crate::auth::url_encode;
use crate::gateway_http::get_json_detalhado_http;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
struct Lista {
    escolhida: bool,
    pasta: String,
    itens: Vec<Item>,
    cortada: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Item {
    nome: String,
    pasta: bool,
    tamanho: u64,
}

fn juntar(pasta: &str, nome: &str) -> String {
    if pasta.is_empty() {
        nome.into()
    } else {
        format!("{pasta}/{nome}")
    }
}

fn acima(pasta: &str) -> &str {
    pasta.rsplit_once('/').map_or("", |(mae, _)| mae)
}

/// "45%"; sem o total, o que já chegou.
fn andamento(feito: u64, total: u64) -> String {
    if total == 0 {
        return tamanho_legivel(feito);
    }
    format!(
        "{}%",
        (feito as f64 / total as f64 * 100.0).min(100.0) as u32
    )
}

#[component]
pub fn PcArquivos() -> impl IntoView {
    let lista = RwSignal::new(None::<Lista>);
    let aviso = RwSignal::new(None::<String>);
    let baixando = RwSignal::new(None::<String>);
    let progresso = crate::nativo::baixando();

    // A resposta de uma pasta pedida antes não pode cobrir a da última.
    let vez = StoredValue::new(0_u32);
    let abrir = Callback::new(move |pasta: String| {
        vez.update_value(|v| *v += 1);
        let minha = vez.get_value();
        spawn_local(async move {
            let rota = format!("/api/v1/celular/arquivos?pasta={}", url_encode(&pasta));
            let r = get_json_detalhado_http::<Lista>(&rota).await;
            if vez.try_get_value() != Some(minha) {
                return;
            }
            match r {
                Ok(l) => {
                    lista.try_set(Some(l));
                    aviso.try_set(None);
                }
                // Sem permissão, a parte da tela do PC já explica o que fazer.
                Err(e) if e.status == Some(403) => drop(lista.try_set(None)),
                Err(e) => drop(aviso.try_set(Some(e.into()))),
            }
        });
    });
    abrir.run(String::new());

    let baixar = Callback::new({
        let progresso = progresso.clone();
        move |arquivo: String| {
            if baixando.get_untracked().is_some() {
                return;
            }
            baixando.set(Some(arquivo.clone()));
            aviso.set(None);
            progresso.set(None);
            spawn_local(async move {
                if crate::nativo::pedir_confirmacao().await {
                    let pedido = json!({ "arquivo": arquivo });
                    let fim = match crate::nativo::invocar::<bool>("arquivo_baixar", pedido).await {
                        Ok(true) => {
                            crate::t!("Arquivo guardado no celular.", "File saved on the phone.")
                                .into()
                        }
                        Ok(false) => {
                            crate::t!("O arquivo não foi guardado.", "The file was not saved.")
                                .into()
                        }
                        Err(e) => e,
                    };
                    aviso.try_set(Some(fim));
                }
                baixando.try_set(None);
            });
        }
    });

    let andando = move || {
        baixando.get()?;
        let texto = progresso.get().map(|(f, t)| andamento(f, t));
        Some(format!(
            "{} {}",
            crate::t!("Baixando…", "Downloading…"),
            texto.unwrap_or_default()
        ))
    };
    view! {
        <section class="cel-controle" class:cel-vazio=move || lista.get().is_none() && aviso.get().is_none()>
            {move || (lista.get().is_some() || aviso.get().is_some()).then(|| view! {
                <h3>{crate::t!("Arquivos do PC", "PC files")}</h3>
            })}
            {move || andando().map(|t| view! { <p role="status">{t}</p> })}
            {move || aviso.get().map(|a| view! { <p role="status">{a}</p> })}
            {move || (lista.get().is_none() && aviso.get().is_some()).then(|| view! {
                <button class="btn" on:click=move |_| abrir.run(String::new())>
                    {crate::t!("Tentar de novo", "Try again")}
                </button>
            })}
            {move || lista.get().map(|l| view! { <Pasta l abrir baixar baixando /> })}
        </section>
    }
}

#[component]
fn Pasta(
    l: Lista,
    abrir: Callback<String>,
    baixar: Callback<String>,
    baixando: RwSignal<Option<String>>,
) -> impl IntoView {
    if !l.escolhida {
        return view! {
            <p>{crate::t!(
                "Para baixar arquivos aqui, escolha uma pasta no PC, em Celular.",
                "To download files here, choose a folder on the PC, under Phone."
            )}</p>
            <button class="btn" on:click=move |_| abrir.run(String::new())>
                {crate::t!("Já escolhi", "I chose one")}
            </button>
        }
        .into_any();
    }
    let voltar = (!l.pasta.is_empty()).then(|| {
        let mae = acima(&l.pasta).to_string();
        view! {
            <p>{l.pasta.clone()}</p>
            <button class="btn" on:click=move |_| abrir.run(mae.clone())>
                {crate::t!("Voltar", "Back")}
            </button>
        }
    });
    let vazia = l.itens.is_empty();
    let linhas = l
        .itens
        .into_iter()
        .map(|i| {
            let caminho = juntar(&l.pasta, &i.nome);
            let (acao, texto) = if i.pasta {
                (abrir, crate::t!("Abrir", "Open"))
            } else {
                (baixar, crate::t!("Baixar", "Download"))
            };
            let rotulo = format!("{texto} {}", i.nome);
            view! {
                <li>
                    <span>{i.nome} " " <small>{(!i.pasta).then(|| tamanho_legivel(i.tamanho))}</small></span>
                    <button class="btn" aria-label=rotulo disabled=move || baixando.get().is_some()
                        on:click=move |_| acao.run(caminho.clone())>{texto}</button>
                </li>
            }
        })
        .collect_view();
    view! {
        {voltar}
        {vazia.then(|| view! { <p>{crate::t!("Esta pasta está vazia.", "This folder is empty.")}</p> })}
        <ul class="cel-lista">{linhas}</ul>
        {l.cortada.then(|| view! {
            <p>{crate::t!(
                "Só os primeiros 500 itens aparecem.",
                "Only the first 500 items are shown."
            )}</p>
        })}
    }
    .into_any()
}

/// No PC: a pasta que o celular pode ler.
#[component]
pub fn PastaDoCelular() -> impl IntoView {
    const ROTA: &str = "/api/v1/hermes/desktop/relay/pasta";
    #[derive(Deserialize)]
    struct Escolhida {
        pasta: Option<String>,
    }
    let atual = RwSignal::new(None::<String>);
    let digitada = RwSignal::new(String::new());
    let erro = RwSignal::new(None::<String>);
    let no_desktop = crate::nativo::no_desktop();

    spawn_local(async move {
        if let Ok(e) = crate::gateway_http::get_json::<Escolhida>(ROTA).await {
            atual.try_set(e.pasta);
        }
    });
    let gravar = move |pasta: Option<String>| {
        spawn_local(async move {
            let corpo = json!({ "pasta": pasta });
            let r = crate::gateway_http::post_json_detalhado::<_, Escolhida>(ROTA, &corpo).await;
            match r {
                Ok(e) => {
                    atual.try_set(e.pasta);
                    erro.try_set(None);
                }
                Err(e) => drop(erro.try_set(Some(e))),
            }
        });
    };
    let escolher = move |_| {
        spawn_local(async move {
            let r = crate::nativo::invocar::<Option<String>>("escolher_pasta", json!({})).await;
            if let Ok(Some(pasta)) = r {
                gravar(Some(pasta));
            }
        });
    };
    view! {
        <section class="relay-section" data-teste="pasta-do-celular">
            <h3>{crate::t!("Arquivos para o celular", "Files for the phone")}</h3>
            <p>{crate::t!(
                "Os celulares com permissão para a tela deste PC podem baixar o que estiver nesta pasta. Eles não mudam nem apagam nada.",
                "Phones allowed to see this PC's screen can download what is in this folder. They cannot change or delete anything."
            )}</p>
            <p role="status">{move || atual.get().unwrap_or_else(|| {
                crate::t!("Nenhuma pasta escolhida.", "No folder chosen.").into()
            })}</p>
            {move || erro.get().map(|e| view! { <p class="relay-error" role="alert">{e}</p> })}
            {if no_desktop {
                view! {
                    <button class="pair-btn" on:click=escolher>
                        {crate::t!("Escolher pasta", "Choose folder")}
                    </button>
                }.into_any()
            } else {
                view! {
                    <input type="text" aria-label=crate::t!("Caminho completo da pasta", "Full folder path")
                        prop:value=move || digitada.get()
                        on:input=move |ev| digitada.set(event_target_value(&ev)) />
                    <button class="pair-btn" on:click=move |_| gravar(Some(digitada.get_untracked()))>
                        {crate::t!("Usar esta pasta", "Use this folder")}
                    </button>
                }.into_any()
            }}
            <Show when=move || atual.get().is_some()>
                <button class="pair-btn" on:click=move |_| gravar(None)>
                    {crate::t!("Parar de mostrar", "Stop sharing")}
                </button>
            </Show>
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminhos_e_andamento() {
        assert_eq!(juntar("", "a"), "a");
        assert_eq!(juntar("a/b", "c"), "a/b/c");
        assert_eq!((acima("a/b/c"), acima("a")), ("a/b", ""));
        assert_eq!(andamento(1, 3), "33%");
        assert_eq!(andamento(9, 3), "100%");
        assert_eq!(andamento(10, 0), "10 B");
    }
}
