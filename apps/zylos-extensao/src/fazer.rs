//! Preencher e clicar na página: o pedido, o cartão que a pessoa confere e o que já foi feito.

use std::rc::Rc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use leptos::html::H2;
use leptos::prelude::*;
use leptos::task::spawn_local;
use sha2::{Digest, Sha256};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{File, HtmlInputElement};
use zylos_extensao_nucleo::acao::{Arquivo, Desfecho, Passo};
use zylos_extensao_nucleo::sites::host_da_url;

use crate::maos::NaAba;
use crate::navegador::{Chrome, Conteudo};
use crate::passos::{clicar, preencher, proxima, Cartao, Feito, Rodada};
use crate::tela::{Peticao, Tela};

/// Telas olhadas por pedido.
const MAX_VOLTAS: u32 = 25;
const MAX_ARQUIVO: usize = 10 * 1024 * 1024;
/// O botão de aceitar nasce desligado, para um clique que já vinha não valer.
const TRAVA_MS: u32 = 450;

type Maos = Rc<NaAba<Chrome>>;

#[derive(Clone, Copy)]
pub struct Fazer {
    /// Vazio quando nada está em andamento.
    maos: StoredValue<Option<Maos>, LocalStorage>,
    voltas: StoredValue<u32>,
    andando: RwSignal<bool>,
    cartao: RwSignal<Option<Rodada>>,
    /// Por passo do cartão: a pessoa deixou marcado, e os arquivos que escolheu.
    marcados: RwSignal<Vec<bool>>,
    arquivos: RwSignal<Vec<Vec<Conteudo>>>,
    feitos: RwSignal<Vec<Feito>>,
    aviso: RwSignal<Option<String>>,
}

impl Fazer {
    pub fn novo() -> Self {
        Self {
            maos: StoredValue::new_local(None),
            voltas: StoredValue::new(0),
            andando: RwSignal::default(),
            cartao: RwSignal::default(),
            marcados: RwSignal::default(),
            arquivos: RwSignal::default(),
            feitos: RwSignal::default(),
            aviso: RwSignal::default(),
        }
    }

    /// Começa numa aba. Larga o que estava em andamento.
    pub fn comecar(self, maos: NaAba<Chrome>) {
        self.parar();
        let maos = Rc::new(maos);
        self.maos.set_value(Some(maos.clone()));
        self.voltas.set_value(0);
        self.feitos.set(Vec::new());
        self.aviso.set(None);
        self.andando.set(true);
        spawn_local(self.rodar(maos));
    }

    /// Nenhum passo começa depois daqui.
    pub fn parar(self) {
        if let Some(maos) = self.maos.get_value() {
            maos.parar();
            self.terminar("Parado.");
        }
    }

    fn terminar(self, frase: impl Into<String>) {
        self.maos.set_value(None);
        self.cartao.set(None);
        self.arquivos.set(Vec::new());
        self.andando.set(false);
        self.aviso.set(Some(frase.into()));
    }

    /// Olha a tela e pede o próximo passo, até a pessoa ter o que conferir ou acabar.
    async fn rodar(self, maos: Maos) {
        loop {
            if maos.parado() {
                return;
            }
            if self.voltas.get_value() >= MAX_VOLTAS {
                return self.terminar("Parei depois de 25 telas. Peça de novo para continuar.");
            }
            self.voltas.update_value(|v| *v += 1);
            let rodada = proxima(&*maos, &self.feitos.get_untracked()).await;
            if maos.parado() {
                return;
            }
            let livre = match rodada {
                Err(motivo) | Ok(Rodada::Fim(motivo)) => return self.terminar(motivo),
                Ok(Rodada::Clicar(cartao)) if cartao.motivo.is_none() => cartao,
                Ok(rodada) => return self.mostrar(rodada),
            };
            let feito = clicar(&*maos, &livre, false).await;
            if !self.juntar(&maos, feito.map(|f| vec![f])) {
                return;
            }
        }
    }

    fn mostrar(self, rodada: Rodada) {
        if let Rodada::Preencher(cartao) = &rodada {
            self.marcados.set(vec![true; cartao.passos.len()]);
            self.arquivos.set(vec![Vec::new(); cartao.passos.len()]);
        }
        self.cartao.set(Some(rodada));
    }

    /// Põe na lista o que foi feito. Devolve se dá para seguir.
    fn juntar(self, maos: &NaAba<Chrome>, resultado: Result<Vec<Feito>, String>) -> bool {
        let feitos = match resultado {
            Ok(feitos) => feitos,
            Err(motivo) => {
                if !maos.parado() {
                    self.terminar(motivo);
                }
                return false;
            }
        };
        let incerto = feitos
            .iter()
            .find(|f| matches!(f.desfecho, Desfecho::Incerto { .. }))
            .map(Feito::frase);
        self.feitos.update(|todos| todos.extend(feitos));
        if maos.parado() {
            return false;
        }
        if let Some(frase) = incerto {
            self.terminar(format!("{frase}. Confira na página antes de continuar."));
            return false;
        }
        true
    }

    /// O clique da pessoa no cartão. `verdadeiro` é o `isTrusted` do evento.
    fn aceitar(self, verdadeiro: bool) {
        let (Some(rodada), Some(maos)) = (self.cartao.get_untracked(), self.maos.get_value())
        else {
            return;
        };
        let (Rodada::Preencher(cartao) | Rodada::Clicar(cartao)) = &rodada else {
            return;
        };
        if let Err(motivo) = cartao.aceitar(verdadeiro, js_sys::Date::now()) {
            return self.aviso.set(Some(motivo));
        }
        // Sai da tela antes de qualquer espera: um segundo clique não acha mais o cartão.
        self.cartao.set(None);
        self.aviso.set(None);
        let arquivos = self.arquivos.get_untracked();
        let marcados = self.marcados.get_untracked();
        spawn_local(async move {
            let resultado = match rodada {
                Rodada::Preencher(mut cartao) => {
                    let marcados = por_arquivos(&mut cartao, &arquivos, marcados);
                    if !marcados.contains(&true) {
                        return self.terminar("Nada ficou marcado para fazer.");
                    }
                    maos.escolher_arquivos(arquivos.concat());
                    preencher(&*maos, &cartao, &marcados).await
                }
                Rodada::Clicar(cartao) => clicar(&*maos, &cartao, true).await.map(|f| vec![f]),
                Rodada::Fim(_) => return,
            };
            if self.juntar(&maos, resultado) {
                self.rodar(maos).await;
            }
        });
    }

    fn recusar(self) {
        self.parar();
        self.aviso.set(Some("Não fiz.".to_string()));
    }

    /// Lê os arquivos escolhidos para o passo `i` do cartão que nasceu em `nasceu`.
    async fn ler_arquivos(self, nasceu: f64, i: usize, arquivos: Vec<File>) {
        let mut lidos = Vec::new();
        for arquivo in arquivos {
            match ler_arquivo(&arquivo).await {
                Ok(lido) => lidos.push(lido),
                Err(motivo) => return self.aviso.set(Some(motivo)),
            }
        }
        let mesmo = self
            .cartao
            .with_untracked(|c| matches!(c, Some(Rodada::Preencher(c)) if c.nasceu == nasceu));
        if mesmo {
            self.arquivos.update(|todos| {
                if let Some(lugar) = todos.get_mut(i) {
                    *lugar = lidos;
                }
            });
        }
    }
}

/// Põe no cartão os arquivos que a pessoa escolheu. Anexo sem arquivo fica de fora.
fn por_arquivos(
    cartao: &mut Cartao,
    escolhidos: &[Vec<Conteudo>],
    mut marcados: Vec<bool>,
) -> Vec<bool> {
    let passos = cartao.passos.iter_mut().zip(escolhidos).zip(&mut marcados);
    for ((passo, escolhidos), marcado) in passos {
        let Passo::Anexar { arquivos, .. } = passo else {
            continue;
        };
        if arquivos.is_empty() {
            let pedido = |c: &Conteudo| Arquivo {
                nome: c.nome.clone(),
                tipo: c.tipo.clone(),
                sha256: c.sha256.clone(),
                rota: String::new(),
            };
            *arquivos = escolhidos.iter().map(pedido).collect();
            *marcado &= !arquivos.is_empty();
        }
    }
    marcados
}

async fn ler_arquivo(arquivo: &File) -> Result<Conteudo, String> {
    let nome = arquivo.name();
    if arquivo.size() > MAX_ARQUIVO as f64 {
        return Err(format!("{nome} passa de 10 MB"));
    }
    let corpo = JsFuture::from(arquivo.array_buffer()).await;
    let corpo = corpo.map_err(|_| format!("não deu para ler {nome}"))?;
    let bytes = js_sys::Uint8Array::new(&corpo).to_vec();
    Ok(Conteudo {
        nome,
        tipo: arquivo.type_(),
        sha256: format!("{:x}", Sha256::digest(&bytes)),
        base64: STANDARD.encode(&bytes),
    })
}

/// O que vai para o campo, inteiro.
fn valor_do_passo(passo: &Passo) -> String {
    match passo {
        Passo::Preencher { valor, .. } | Passo::Escolher { valor, .. } => valor.clone(),
        Passo::Marcar { marcado: true, .. } => "marcar".to_string(),
        Passo::Marcar { .. } => "desmarcar".to_string(),
        Passo::Anexar { arquivos, .. } => {
            let nomes: Vec<&str> = arquivos.iter().map(|a| a.nome.as_str()).collect();
            nomes.join(", ")
        }
        Passo::Baixar { .. } => "baixar para o zylos".to_string(),
        Passo::Clicar { .. } => String::new(),
    }
}

#[component]
pub fn FazerNaPagina(tela: Tela) -> impl IntoView {
    let fazer = tela.fazer;
    let texto = RwSignal::new(String::new());
    let feitos = move || {
        let item = |f: &Feito| view! { <li>{f.frase()}</li> };
        fazer.feitos.with(|fs| fs.iter().map(item).collect_view())
    };
    let cartao = move || match fazer.cartao.get()? {
        Rodada::Preencher(cartao) => Some(view! { <Conferir fazer cartao /> }.into_any()),
        Rodada::Clicar(cartao) => Some(view! { <Permitir fazer cartao /> }.into_any()),
        Rodada::Fim(_) => None,
    };
    view! {
        <section aria-label="Fazer na página">
            <textarea
                aria-label="O que fazer nesta página"
                placeholder="O que fazer nesta página: preencher, escolher, clicar"
                rows="2"
                prop:value=move || texto.get()
                on:input=move |ev| texto.set(event_target_value(&ev))
            ></textarea>
            <div class="botoes">
                <button
                    disabled=move || fazer.andando.get()
                    on:click=move |_| tela.pedir_na_pagina(&texto.get_untracked())
                >"Fazer nesta página"</button>
                <Show when=move || fazer.andando.get()>
                    <button on:click=move |_| fazer.parar()>"Parar"</button>
                </Show>
            </div>
            <Show when=move || !tela.peticoes.with(Vec::is_empty)>
                <Peticoes tela />
            </Show>
            <ul aria-label="O que já foi feito">{feitos}</ul>
            {cartao}
            <p class="texto" role="status">{move || fazer.aviso.get()}</p>
        </section>
    }
}

/// As petições prontas, para levar uma ao tribunal na página aberta.
#[component]
fn Peticoes(tela: Tela) -> impl IntoView {
    let escolhida = RwSignal::new(String::new());
    let opcoes = move || {
        let opcao = |p: &Peticao| {
            let nome = format!("{} · {}", p.dados.numero, p.dados.representado);
            view! { <option value=p.id.clone()>{nome}</option> }
        };
        tela.peticoes.with(|ps| ps.iter().map(opcao).collect_view())
    };
    view! {
        <label>
            "Petição pronta"
            <select on:change=move |ev| escolhida.set(event_target_value(&ev))>
                <option value="">"Escolha uma petição"</option>
                {opcoes}
            </select>
        </label>
        <button
            disabled=move || tela.fazer.andando.get() || escolhida.with(String::is_empty)
            on:click=move |_| tela.levar_peticao(escolhida.get_untracked())
        >"Protocolar nesta página"</button>
    }
}

/// A lista de preenchimentos, com um sim só.
#[component]
fn Conferir(fazer: Fazer, cartao: Cartao) -> impl IntoView {
    let nasceu = cartao.nasceu;
    let linha = |(i, passo): (usize, &Passo)| {
        let marcado = move || fazer.marcados.with(|m| m.get(i) == Some(&true));
        let marcar = move |ev| {
            let marcado = event_target_checked(&ev);
            fazer.marcados.update(|m| {
                if let Some(lugar) = m.get_mut(i) {
                    *lugar = marcado;
                }
            });
        };
        let escolher = move |ev: web_sys::Event| {
            let campo = ev.target().and_then(|t| t.dyn_into().ok());
            let lista = campo.and_then(|c: HtmlInputElement| c.files());
            let arquivos = lista.map(|l| (0..l.length()).filter_map(|i| l.get(i)).collect());
            spawn_local(fazer.ler_arquivos(nasceu, i, arquivos.unwrap_or_default()));
        };
        let falta = matches!(passo, Passo::Anexar { arquivos, .. } if arquivos.is_empty());
        let seletor = falta.then(|| {
            view! { <input type="file" multiple aria-label="Escolher o arquivo" on:change=escolher /> }
        });
        view! {
            <li>
                <label>
                    <input type="checkbox" prop:checked=marcado on:change=marcar />
                    <span>{cartao.vista.nome(passo)} ": " <span class="texto">{valor_do_passo(passo)}</span></span>
                </label>
                {seletor}
            </li>
        }
    };
    let linhas = cartao.passos.iter().enumerate().map(linha).collect_view();
    view! {
        <Moldura fazer cartao=cartao.clone() titulo="Confira antes de preencher" aceitar="Preencher">
            <ul>{linhas}</ul>
        </Moldura>
    }
}

/// Um clique que pede o sim.
#[component]
fn Permitir(fazer: Fazer, cartao: Cartao) -> impl IntoView {
    let passo = cartao.passos.first();
    let nome = passo.map(|p| cartao.vista.nome(p));
    let destino = passo
        .and_then(|p| cartao.vista.controle(p.selo()))
        .map(|c| c.destino.clone())
        .filter(|d| !d.is_empty())
        .map(|d| view! { <p class="texto">"Vai para " {d}</p> });
    view! {
        <Moldura fazer cartao=cartao.clone() titulo="Posso clicar?" aceitar="Sim, clicar">
            <p class="texto"><strong>{nome}</strong></p>
            {destino}
            <p class="texto">"Pergunto porque " {cartao.motivo.clone()} "."</p>
        </Moldura>
    }
}

/// O que os dois cartões têm em comum: o site, o resumo do zylos e os botões.
#[component]
fn Moldura(
    fazer: Fazer,
    cartao: Cartao,
    titulo: &'static str,
    aceitar: &'static str,
    children: Children,
) -> impl IntoView {
    let trava = RwSignal::new(true);
    let no_titulo = NodeRef::<H2>::new();
    // O foco vai para o título, nunca para o botão: Enter à toa não aceita nada.
    Effect::new(move || {
        if let Some(titulo) = no_titulo.get() {
            let _ = titulo.focus();
        }
    });
    spawn_local(async move {
        gloo_timers::future::TimeoutFuture::new(TRAVA_MS).await;
        trava.try_set(false);
    });
    let resumo = cartao.resumo.into_iter();
    let resumo = resumo
        .map(|linha| view! { <p class="texto">{linha}</p> })
        .collect_view();
    view! {
        <div class="cartao" role="group" aria-label=titulo>
            <h2 tabindex="-1" node_ref=no_titulo>{titulo}</h2>
            <p class="miudo">{host_da_url(&cartao.vista.tela.url)}</p>
            {children()}
            {resumo}
            <div class="botoes">
                <button
                    disabled=move || trava.get()
                    on:click=move |ev| fazer.aceitar(ev.is_trusted())
                >{aceitar}</button>
                <button on:click=move |_| fazer.recusar()>"Não"</button>
            </div>
        </div>
    }
}
