//! As partes da tela. O que elas fazem está em [`crate::tela`].

use leptos::prelude::*;
use zylos_extensao_nucleo::mensagem::Situacao;
use zylos_extensao_nucleo::sites::host_da_url;

use crate::conversa::{Fala, Papel};
use crate::fazer::FazerNaPagina;
use crate::leitura::Lida;
use crate::login::CopiarLogin;
use crate::navegador::Aba;
use crate::tela::{Alvo, Aviso, Projeto, Tela};

#[component]
pub fn Painel() -> impl IntoView {
    let tela = Tela::abrir();
    view! {
        <Show
            when=move || tela.situacao.get() == Situacao::Ligada
            fallback=move || view! {
                <p class="situacao" role="status">{move || frase_da_situacao(tela.situacao.get())}</p>
            }
        >
            <Escolhas tela />
            <CopiarLogin tela />
            <Falas tela />
            <Anexos tela />
            <Avisos tela />
            <Pergunta tela />
            <FazerNaPagina tela />
            <Guardar tela />
        </Show>
    }
}

fn frase_da_situacao(situacao: Situacao) -> &'static str {
    match situacao {
        Situacao::Desligado => "O zylos está fechado. Abra o aplicativo.",
        Situacao::EsperandoSim => {
            "Falta o seu sim: abra o zylos, Preferências, Extensão do navegador."
        }
        Situacao::Recusada => "A extensão está desligada no zylos.",
        Situacao::ArquivoAlterado => "Os arquivos da extensão mudaram. Reinstale pelo zylos.",
        Situacao::Ligada => "",
    }
}

/// O bot, com o modelo dele, e a conversa.
#[component]
fn Escolhas(tela: Tela) -> impl IntoView {
    let bots = move || {
        let opcao = |bot: crate::tela::Bot| {
            let rotulo = match &bot.modelo {
                Some(modelo) => format!("{} ({modelo})", bot.nome),
                None => bot.nome.clone(),
            };
            let nome = bot.nome.clone();
            let escolhido = move || tela.bot.with(|b| *b == nome);
            view! { <option value=bot.nome prop:selected=escolhido>{rotulo}</option> }
        };
        tela.bots.get().into_iter().map(opcao).collect_view()
    };
    let guardadas = move || {
        let guardadas = tela.guardadas.get().into_iter();
        guardadas
            .map(|g| {
                let id = g.id.clone();
                let aberta = move || tela.conversa_id.with(|c| *c == id);
                view! { <option value=g.id prop:selected=aberta>{g.name}</option> }
            })
            .collect_view()
    };
    view! {
        <header>
            <label>
                "Bot"
                <select
                    on:change=move |ev| tela.bot.set(event_target_value(&ev))
                    disabled=move || tela.rodando()
                >
                    <option value="" prop:selected=move || tela.bot.with(String::is_empty)>"Escolha um bot"</option>
                    {bots}
                </select>
            </label>
            <label>
                "Conversa"
                <select
                    on:change=move |ev| tela.abrir_conversa(event_target_value(&ev))
                    disabled=move || tela.rodando()
                >
                    <option value="" prop:selected=move || tela.conversa_id.with(String::is_empty)>"Conversa nova"</option>
                    {guardadas}
                </select>
            </label>
        </header>
    }
}

#[component]
fn Falas(tela: Tela) -> impl IntoView {
    let quantas = move || tela.conversa.with(|c| c.falas.len());
    view! {
        <section class="falas" aria-label="Conversa" aria-live="polite">
            <For each=move || 0..quantas() key=|i| *i let:i>
                <UmaFala fala=Signal::derive(move || tela.conversa.with(|c| c.falas.get(i).cloned())) />
            </For>
            {move || {
                let erro = tela.conversa.with(|c| c.erro.clone());
                erro.map(|e| view! { <p class="erro" role="alert">{e}</p> })
            }}
        </section>
    }
}

/// Sempre como texto: nada do que o modelo escreve vira link, imagem ou HTML.
#[component]
fn UmaFala(fala: Signal<Option<Fala>>) -> impl IntoView {
    let conteudo = move |fala: Fala| {
        let quem = match fala.papel {
            Papel::Pessoa => "Você",
            Papel::Zylos => "zylos",
        };
        let usou = (!fala.ferramentas.is_empty())
            .then(|| view! { <p class="miudo">"Usou: " {fala.ferramentas.join(", ")}</p> });
        let nao_confere = |trecho: String| {
            view! { <p class="erro">"Este trecho não está na página: “" {trecho} "”"</p> }
        };
        view! {
            <article>
                <h2>{quem}</h2>
                {usou}
                <p class="texto">{fala.texto}</p>
                {fala.nao_conferem.into_iter().map(nao_confere).collect_view()}
            </article>
        }
    };
    move || fala.get().map(conteudo)
}

/// Os botões de anexar, as abas para escolher e o que já foi anexado.
#[component]
fn Anexos(tela: Tela) -> impl IntoView {
    let anexados = move || {
        let anexos = tela.anexos.get().into_iter().enumerate();
        anexos
            .map(|(i, lida)| view! { <UmAnexo tela i lida /> })
            .collect_view()
    };
    view! {
        <section aria-label="Páginas">
            <div class="botoes">
                <button on:click=move |_| tela.anexar(Alvo::AbaAtual)>"Anexar esta página"</button>
                <button on:click=move |_| tela.anexar(Alvo::Trecho)>"Anexar só o trecho selecionado"</button>
                <button on:click=move |_| tela.mostrar_abas()>"Escolher abas"</button>
            </div>
            <Show when=move || !tela.abas.with(Vec::is_empty)>
                <Abas tela />
            </Show>
            <ul>{anexados}</ul>
        </section>
    }
}

#[component]
fn Abas(tela: Tela) -> impl IntoView {
    let visiveis = move || {
        let abas = tela.abas.get().into_iter();
        // Sem host é página do próprio navegador: não há o que ler.
        abas.filter_map(|aba: Aba| Some((host_da_url(&aba.url)?, aba)))
            .map(|(host, aba)| {
                view! {
                    <li>
                        <span>{aba.titulo} " · " {host}</span>
                        <button on:click=move |_| tela.anexar(Alvo::Aba(aba.id))>"Anexar"</button>
                    </li>
                }
            })
            .collect_view()
    };
    let escondidas = move || {
        tela.abas
            .with(|abas| abas.iter().filter(|a| a.url.is_empty()).count())
    };
    view! {
        <ul>{visiveis}</ul>
        <Show when=move || { escondidas() > 0 }>
            <p class="miudo">{escondidas} " abas o navegador ainda não deixa ver."</p>
            <button on:click=move |_| tela.dar_acesso()>"Dar acesso aos sites liberados"</button>
        </Show>
        <button on:click=move |_| tela.abas.set(Vec::new())>"Fechar a lista"</button>
    }
}

#[component]
fn UmAnexo(tela: Tela, i: usize, lida: Lida) -> impl IntoView {
    let detalhes = detalhes_do_anexo(&lida);
    view! {
        <li>
            <span>
                {lida.titulo} " · " {host_da_url(&lida.url)}
                {detalhes.into_iter().map(|d| view! { <small>{d}</small> }).collect_view()}
            </span>
            <button aria-label="Tirar esta página" on:click=move |_| tela.tirar_anexo(i)>"Tirar"</button>
        </li>
    }
}

/// O que ficou de fora da leitura.
fn detalhes_do_anexo(lida: &Lida) -> Vec<String> {
    let soma = |de: fn(&zylos_extensao_nucleo::pagina::Pagina) -> usize| -> usize {
        lida.paginas.iter().map(de).sum()
    };
    let conta = |n: usize, um: &str, varios: &str| match n {
        0 => None,
        1 => Some(format!("1 {um}")),
        n => Some(format!("{n} {varios}")),
    };
    let cortada = lida.paginas.iter().any(|p| p.cortada);
    [
        conta(
            soma(|p| p.retirados),
            "campo de senha, código ou cartão retirado",
            "campos de senha, código ou cartão retirados",
        ),
        conta(
            soma(|p| p.ocultos),
            "texto escondido ficou de fora",
            "textos escondidos ficaram de fora",
        ),
        conta(
            lida.quadros_pulados,
            "quadro de outro site ficou de fora",
            "quadros de outro site ficaram de fora",
        ),
        cortada.then(|| "página grande: só o começo foi lido".to_string()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[component]
fn Avisos(tela: Tela) -> impl IntoView {
    let aviso = move |aviso: Aviso| {
        match aviso {
        Aviso::Frase(frase) => frase.into_any(),
        Aviso::SemAcesso => view! {
            "Clique no ícone do zylos nesta aba, ou dê acesso aos sites liberados. "
            <button on:click=move |_| tela.dar_acesso()>"Dar acesso aos sites liberados"</button>
        }
        .into_any(),
        Aviso::NaoLiberado(host) => view! {
            {host.clone()} " não está liberado no zylos. "
            <button on:click=move |_| tela.pedir_para_liberar(host.clone())>"Pedir para liberar"</button>
        }
        .into_any(),
    }
    };
    view! { <div class="aviso" role="status">{move || tela.aviso.get().map(aviso)}</div> }
}

/// A caixa da pergunta. Enter envia; Shift+Enter quebra a linha.
#[component]
fn Pergunta(tela: Tela) -> impl IntoView {
    let texto = RwSignal::new(String::new());
    let enviar = move || {
        if tela.perguntar(&texto.get_untracked()) {
            texto.set(String::new());
        }
    };
    let ao_teclar = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" && !ev.shift_key() && !ev.is_composing() {
            ev.prevent_default();
            enviar();
        }
    };
    view! {
        <section aria-label="Pergunta">
            <textarea
                aria-label="Sua pergunta"
                placeholder="Pergunte ao zylos"
                rows="3"
                prop:value=move || texto.get()
                on:input=move |ev| texto.set(event_target_value(&ev))
                on:keydown=ao_teclar
            ></textarea>
            <Show
                when=move || tela.rodando()
                fallback=move || view! { <button class="principal" on:click=move |_| enviar()>"Enviar"</button> }
            >
                <button class="principal" on:click=move |_| tela.parar()>"Parar"</button>
            </Show>
        </section>
    }
}

#[component]
fn Guardar(tela: Tela) -> impl IntoView {
    let colecao = RwSignal::new("Navegador".to_string());
    let projetos = move || {
        let opcao = |p: &Projeto| view! { <option value=p.nome.clone()></option> };
        tela.projetos.with(|ps| ps.iter().map(opcao).collect_view())
    };
    view! {
        <section class="guardar" aria-label="Guardar">
            <label>
                "Coleção"
                <input
                    list="projetos"
                    prop:value=move || colecao.get()
                    on:input=move |ev| colecao.set(event_target_value(&ev))
                />
            </label>
            <datalist id="projetos">{projetos}</datalist>
            <div class="botoes">
                <button on:click=move |_| tela.guardar(Alvo::AbaAtual, colecao.get_untracked())>"Guardar esta página"</button>
                <button on:click=move |_| tela.guardar(Alvo::Trecho, colecao.get_untracked())>"Guardar só o trecho selecionado"</button>
            </div>
        </section>
    }
}
