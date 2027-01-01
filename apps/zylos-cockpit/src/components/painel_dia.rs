//! Painel do dia do advogado (F85.6): prazos conferidos, prazos sugeridos, o que chegou e os
//! processos parados, na ordem que o gateway manda. Prazo sugerido fica em bloco próprio, com o
//! selo "sugestão, confira", e só vira conferido quando a pessoa grava a data.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::auth::url_encode;
use crate::components::protocolos_arquivo::copiar;
use crate::gateway_http::{
    baixar, get_json_detalhado, post_json_detalhado, put_json_detalhado, texto_do_problema,
};
use crate::ui_error::user_message;

const CAMINHO: &str = "/api/v1/painel-dia";
const ESPERA_ATUALIZACAO: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Urgencia {
    Critica,
    Alta,
    Media,
    Baixa,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Conferido {
    vencimento: String,
    por: String,
    em: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Conta {
    vencimento: String,
    como: String,
    base: String,
    terceiro: Option<String>,
    #[serde(default)]
    frase: Option<String>,
    #[serde(default)]
    mais_cedo: Option<MaisCedo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct MaisCedo {
    vencimento: String,
    dias: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Audiencia {
    data: String,
    hora: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Sugestao {
    contas: Vec<Conta>,
    audiencias: Vec<Audiencia>,
    sem_sugestao: Option<String>,
    calendario: String,
    sem_prazo: Vec<String>,
    avisos: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Republicacao {
    data: String,
    vencimento: Option<String>,
    conferido: Option<String>,
    cancelada: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Item {
    id: String,
    origem: String,
    processo: String,
    tribunal: String,
    orgao: String,
    titulo: String,
    link: Option<String>,
    data: String,
    cancelada: bool,
    sugestao: Sugestao,
    conferido: Option<Conferido>,
    tem_certidao: bool,
    pode_certidao: bool,
    #[serde(default)]
    oab: Option<String>,
    teor: Option<String>,
    #[serde(default)]
    vias: Vec<String>,
    #[serde(default)]
    republicacoes: Vec<Republicacao>,
    #[serde(default)]
    aviso: Option<Aviso>,
    #[serde(default)]
    pode_aviso: bool,
}

#[derive(Deserialize)]
struct Bots {
    bots: Vec<Bot>,
}

#[derive(Deserialize)]
struct Bot {
    nome: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Aviso {
    data: String,
    texto: String,
    por: String,
    em: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(super) struct Linha {
    urgencia: Urgencia,
    motivo: String,
    data: Option<String>,
    item: Item,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct ProcessoVisto {
    processo: String,
    tribunal: String,
    ultima: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Parado {
    urgencia: Urgencia,
    motivo: String,
    processo: ProcessoVisto,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Fonte {
    nome: String,
    respondeu: bool,
    situacao: String,
    ultima_boa: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct NaoConsultado {
    processo: String,
    motivo: String,
    ultima_boa: Option<String>,
}

/// Renovação, aviso prévio ou obrigação de um contrato já assinado.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct AvisoContrato {
    contrato: u64,
    chave: String,
    titulo: String,
    urgencia: Urgencia,
    motivo: String,
    trecho: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Painel {
    hoje: String,
    conferidos: Vec<Linha>,
    sugeridos: Vec<Linha>,
    #[serde(default)]
    vencidos: Vec<Linha>,
    chegou: Vec<Linha>,
    parados: Vec<Parado>,
    concluidos: Vec<Linha>,
    fontes: Vec<Fonte>,
    #[serde(default)]
    nao_consultados: Vec<NaoConsultado>,
    #[serde(default)]
    contratos: Vec<AvisoContrato>,
    #[serde(default)]
    aviso_dias: i64,
    nada_a_fazer: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Config {
    oab: String,
    uf: String,
    sufixos: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Resposta {
    painel: Painel,
    atualizando: bool,
    config: Option<Config>,
    oab_da_instalacao: bool,
}

/// Em que bloco da tela o item está: decide os botões e o que aparece da sugestão.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Bloco {
    Conferido,
    Sugerido,
    Chegou,
    Concluido,
}

fn texto_urgencia(urgencia: Urgencia) -> &'static str {
    match urgencia {
        Urgencia::Critica => crate::t!("Crítica", "Critical"),
        Urgencia::Alta => crate::t!("Alta", "High"),
        Urgencia::Media => crate::t!("Média", "Medium"),
        Urgencia::Baixa => crate::t!("Baixa", "Low"),
    }
}

fn classe_urgencia(urgencia: Urgencia) -> &'static str {
    match urgencia {
        Urgencia::Critica => "painel-dia__urgencia painel-dia__urgencia--critica",
        Urgencia::Alta => "painel-dia__urgencia painel-dia__urgencia--alta",
        Urgencia::Media | Urgencia::Baixa => "painel-dia__urgencia",
    }
}

/// `2026-03-10` para `10/03/2026`; o que não é data volta como veio.
fn dia(data: &str) -> String {
    match data.split('-').collect::<Vec<_>>()[..] {
        [a, m, d] if a.len() == 4 && m.len() == 2 && d.len() == 2 => format!("{d}/{m}/{a}"),
        _ => data.to_string(),
    }
}

/// O instante (UTC) no fuso do navegador, com dia e hora; fora do navegador, em UTC.
fn dia_e_hora(iso: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(iso));
        if !d.get_time().is_nan() {
            return format!(
                "{:02}/{:02}/{} {:02}:{:02}",
                d.get_date(),
                d.get_month() + 1,
                d.get_full_year(),
                d.get_hours(),
                d.get_minutes()
            );
        }
    }
    match (iso.get(..10), iso.get(11..16)) {
        (Some(data), Some(hora)) => format!("{} {hora}", dia(data)),
        _ => iso.to_string(),
    }
}

/// A data que já vem no campo de conferir: a do primeiro prazo sugerido para o advogado.
fn data_sugerida(sugestao: &Sugestao) -> String {
    sugestao
        .contas
        .iter()
        .find(|c| c.terceiro.is_none())
        .map(|c| c.vencimento.clone())
        .unwrap_or_default()
}

/// O aviso de tela vazia. Só diz "nada a fazer" quando o gateway diz que toda fonte respondeu.
fn frase_vazio(p: &Painel) -> Option<&'static str> {
    if p.nada_a_fazer {
        return Some(crate::t!(
            "Nada a fazer hoje. Todas as fontes responderam.",
            "Nothing to do today. All sources responded."
        ));
    }
    let vazio = p.conferidos.is_empty()
        && p.sugeridos.is_empty()
        && p.vencidos.is_empty()
        && p.chegou.is_empty()
        && p.contratos.is_empty()
        && p.parados.is_empty();
    vazio.then_some(crate::t!(
        "A lista está vazia, mas nem todas as fontes responderam hoje. Não dá para dizer que não há nada a fazer.",
        "The list is empty, but not all sources responded today. It may be incomplete."
    ))
}

fn caminho_item(id: &str) -> String {
    format!("{CAMINHO}/itens/{}", url_encode(id))
}

/// O que as linhas usam para mandar uma ação e recarregar a tela.
#[derive(Clone, Copy)]
pub(super) struct Tela {
    dados: RwSignal<Option<Resposta>>,
    falha: RwSignal<Option<String>>,
    ocupado: RwSignal<bool>,
    bots: RwSignal<Vec<String>>,
}

impl Tela {
    async fn ler(self) {
        match get_json_detalhado::<Resposta>(CAMINHO).await {
            // Igual ao que já está: não redesenha, para não apagar uma data sendo digitada.
            // `None`: a pessoa já saiu da tela.
            Ok(nova) => {
                let mudou = |d: &Option<Resposta>| d.as_ref() != Some(&nova);
                if self.dados.try_with_untracked(mudou) == Some(true) {
                    self.dados.set(Some(nova));
                }
            }
            Err(e) => self.falha.set(Some(user_message(&e))),
        }
    }

    /// Faz `pedido` e relê o painel. Uma ação de cada vez.
    fn fazer(self, pedido: impl std::future::Future<Output = Result<(), String>> + 'static) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        self.falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match pedido.await {
                Ok(()) => self.ler().await,
                Err(e) => self.falha.set(Some(user_message(&e))),
            }
            self.ocupado.set(false);
        });
    }

    fn mandar(self, caminho: String, corpo: Value) {
        self.fazer(async move {
            post_json_detalhado::<_, Value>(&caminho, &corpo)
                .await
                .map(|_| ())
        });
    }
}

#[component]
pub fn PainelDia() -> impl IntoView {
    let tela = Tela {
        dados: RwSignal::new(None),
        falha: RwSignal::new(None),
        ocupado: RwSignal::new(false),
        bots: RwSignal::new(Vec::new()),
    };
    wasm_bindgen_futures::spawn_local(async move {
        match get_json_detalhado::<Bots>("/api/v1/bots").await {
            Ok(r) => {
                let nomes = r.bots.into_iter().map(|b| b.nome).collect();
                let _ = tela.bots.try_set(nomes);
            }
            Err(e) => {
                let _ = tela.falha.try_set(Some(user_message(&e)));
            }
        }
    });
    let atualizando = Memo::new(move |_| {
        tela.dados
            .with(|d| d.as_ref().is_some_and(|d| d.atualizando))
    });
    wasm_bindgen_futures::spawn_local(tela.ler());

    Effect::new(move |_| {
        if !atualizando.get() {
            return;
        }
        let reler = move || wasm_bindgen_futures::spawn_local(tela.ler());
        if let Ok(relogio) = set_interval_with_handle(reler, ESPERA_ATUALIZACAO) {
            on_cleanup(move || relogio.clear());
        }
    });

    view! {
        <section class="painel-dia">
            <header class="painel-dia__cabecalho">
                <div>
                    <h2>{crate::t!("Painel do dia", "Today's panel")}</h2>
                    <p class="painel-dia__apoio">
                        {move || tela.dados.with(|d| d.as_ref().map(|d| dia(&d.painel.hoje)))}
                    </p>
                </div>
                <button
                    class="btn btn-sm btn-primary"
                    type="button"
                    disabled=move || tela.ocupado.get() || atualizando.get()
                    on:click=move |_| tela.mandar(format!("{CAMINHO}/atualizar"), json!({}))
                >
                    {move || {
                        if atualizando.get() {
                            crate::t!("Consultando o Diário...", "Checking the Gazette...")
                        } else {
                            crate::t!("Atualizar agora", "Update now")
                        }
                    }}
                </button>
            </header>
            {move || {
                tela.falha
                    .get()
                    .map(|f| view! { <p class="error-banner" role="alert">{f}</p> })
            }}
            {move || tela.dados.get().map(|d| corpo(d, tela))}
        </section>
    }
}

fn corpo(d: Resposta, tela: Tela) -> impl IntoView {
    let p = d.painel;
    let vazio = frase_vazio(&p);
    let sem_oab = d.config.is_none();
    view! {
        <section class="painel-dia__secao">
            <h3>{crate::t!("Fontes consultadas", "Sources checked")}</h3>
            <ul class="painel-dia__fontes">{p.fontes.into_iter().map(fonte).collect_view()}</ul>
            {nao_consultados(p.nao_consultados)}
        </section>
        {vazio.map(|t| view! { <p class="painel-dia__vazio" role="status">{t}</p> })}
        {bloco(
            crate::t!("Prazos conferidos", "Checked deadlines"),
            p.conferidos,
            Bloco::Conferido,
            tela,
        )}
        {bloco(
            crate::t!(
                "Prazos sugeridos, ainda não conferidos",
                "Suggested deadlines, not checked yet"
            ),
            p.sugeridos,
            Bloco::Sugerido,
            tela,
        )}
        {bloco(
            crate::t!(
                "Já vencidos quando chegaram, para conferir se o ato foi cumprido",
                "Already past due on arrival: check whether they were handled"
            ),
            p.vencidos,
            Bloco::Sugerido,
            tela,
        )}
        {bloco(crate::t!("Chegou", "Arrived"), p.chegou, Bloco::Chegou, tela)}
        {(!p.contratos.is_empty())
            .then(|| {
                view! {
                    <section class="painel-dia__secao" data-teste="contratos-assinados">
                        <h3>{crate::t!("Contratos assinados", "Signed contracts")}</h3>
                        <ul class="painel-dia__lista">
                            {p.contratos.into_iter().map(|x| contrato(x, tela)).collect_view()}
                        </ul>
                    </section>
                }
            })}
        {(!p.parados.is_empty())
            .then(|| {
                view! {
                    <section class="painel-dia__secao">
                        <h3>{crate::t!("Processos parados", "Stalled cases")}</h3>
                        <ul class="painel-dia__lista">
                            {p.parados.into_iter().map(|x| parado(x, tela)).collect_view()}
                        </ul>
                    </section>
                }
            })}
        {(!p.concluidos.is_empty())
            .then(|| {
                view! {
                    <details class="painel-dia__secao">
                        <summary>{crate::t!("Concluídos", "Completed")}</summary>
                        {lista(p.concluidos, Bloco::Concluido, tela)}
                    </details>
                }
            })}
        <details class="painel-dia__secao" open=sem_oab>
            <summary>{crate::t!("OAB consultada no Diário", "Bar number to search")}</summary>
            <Configuracao config=d.config da_instalacao=d.oab_da_instalacao tela=tela />
        </details>
    }
}

fn ultima_consulta(ultima_boa: Option<&str>) -> String {
    match ultima_boa {
        Some(u) => crate::tf!(
            "última consulta boa: {quando}",
            "last good check: {quando}",
            quando = dia_e_hora(u)
        ),
        None => crate::t!("nenhuma consulta boa ainda", "no good check yet").to_string(),
    }
}

/// Os processos que não foram consultados: ficam à vista, para ninguém ler como "sem novidade".
fn nao_consultados(processos: Vec<NaoConsultado>) -> impl IntoView {
    (!processos.is_empty()).then(|| {
        let titulo = crate::tf!(
            "Processos não consultados pelo número: {n}",
            "Cases not checked by number: {n}",
            n = processos.len()
        );
        let linhas = processos
            .into_iter()
            .map(|p| {
                let motivo = crate::tf!(
                    "não consultado: {motivo}",
                    "not checked: {motivo}",
                    motivo = p.motivo
                );
                let ultima = ultima_consulta(p.ultima_boa.as_deref());
                view! {
                    <li class="painel-dia__fonte painel-dia__fonte--aviso">
                        <strong>{p.processo}</strong>
                        <span>{motivo}</span>
                        <span class="painel-dia__apoio">{ultima}</span>
                    </li>
                }
            })
            .collect_view();
        view! {
            <details open>
                <summary>{titulo}</summary>
                <ul class="painel-dia__fontes">{linhas}</ul>
            </details>
        }
    })
}

fn fonte(f: Fonte) -> impl IntoView {
    let ultima = ultima_consulta(f.ultima_boa.as_deref());
    view! {
        <li class="painel-dia__fonte" class:painel-dia__fonte--aviso=!f.respondeu>
            <strong>{f.nome}</strong>
            <span>{f.situacao}</span>
            <span class="painel-dia__apoio">{ultima}</span>
        </li>
    }
}

fn bloco(titulo: &'static str, linhas: Vec<Linha>, bloco: Bloco, tela: Tela) -> impl IntoView {
    (!linhas.is_empty()).then(|| {
        let sugerido = bloco == Bloco::Sugerido;
        view! {
            <section class="painel-dia__secao" class:painel-dia__secao--sugeridos=sugerido>
                <h3>{titulo}</h3>
                {lista(linhas, bloco, tela)}
            </section>
        }
    })
}

fn lista(linhas: Vec<Linha>, bloco: Bloco, tela: Tela) -> impl IntoView {
    view! {
        <ul class="painel-dia__lista">
            {linhas.into_iter().map(|l| linha(l, bloco, Some(tela))).collect_view()}
        </ul>
    }
}

fn topo(urgencia: Urgencia, motivo: String) -> impl IntoView {
    view! {
        <p>
            <span class=classe_urgencia(urgencia)>{texto_urgencia(urgencia)}</span>
            " "
            {motivo}
        </p>
    }
}

/// O gateway grava "origem:nome" ("local:dono"); a pessoa só precisa do nome.
fn pessoa(por: &str) -> &str {
    por.rsplit_once(':').map_or(por, |(_, nome)| nome)
}

/// Por quais consultas a publicação veio; a versão antiga do gateway só manda a OAB.
fn achada_por(item: &Item) -> String {
    if item.vias.is_empty() {
        let oab = item.oab.as_ref().map(|o| format!("OAB {o}"));
        return oab.unwrap_or_default();
    }
    let vias = item.vias.join(crate::t!(" e ", " and "));
    crate::tf!("achada por: {vias}", "found by: {vias}", vias = vias)
}

/// O outro dia em que o mesmo texto saiu, com o prazo que ele tem.
fn republicacao_texto(r: &Republicacao) -> String {
    let prazo = match (&r.conferido, &r.vencimento) {
        _ if r.cancelada => {
            crate::t!("cancelada pelo tribunal", "cancelled by the court").to_string()
        }
        (Some(c), _) => crate::tf!(
            "vence em {data}, prazo conferido",
            "due on {data}, deadline checked",
            data = dia(c)
        ),
        (None, Some(v)) => crate::tf!(
            "pode vencer em {data}",
            "may be due on {data}",
            data = dia(v)
        ),
        (None, None) => crate::t!("sem prazo sugerido", "no suggested deadline").to_string(),
    };
    crate::tf!(
        "publicada em {data}: {prazo}",
        "published on {data}: {prazo}",
        data = dia(&r.data),
        prazo = prazo
    )
}

/// `tela`: por onde os botões agem; `None` mostra o item só para ler.
pub(super) fn linha(l: Linha, bloco: Bloco, tela: Option<Tela>) -> impl IntoView {
    let item = l.item;
    let origem = match item.origem.as_str() {
        "pje" => "PJe",
        _ => crate::t!("Diário", "Gazette"),
    };
    let lugar = [
        item.tribunal.clone(),
        item.orgao.clone(),
        origem.to_string(),
        achada_por(&item),
    ]
    .into_iter()
    .filter(|t| !t.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    let vencimento = (bloco == Bloco::Conferido).then_some(l.data).flatten();
    let conferido = item.conferido.as_ref().map(|c| {
        crate::tf!(
            "Prazo de {data}, conferido por {por} em {em}",
            "Deadline {data}, checked by {por} on {em}",
            data = dia(&c.vencimento),
            por = pessoa(&c.por),
            em = dia_e_hora(&c.em)
        )
    });
    let publicada = crate::tf!("de {data}", "from {data}", data = dia(&item.data));
    let link = item.link.clone().filter(|l| l.starts_with("https://"));
    let mostra_sugestao = matches!(bloco, Bloco::Sugerido | Bloco::Chegou);
    view! {
        <li class="painel-dia__item">
            {(bloco == Bloco::Sugerido)
                .then(|| {
                    view! {
                        <p class="painel-dia__selo">
                            {crate::t!("Sugestão, confira", "Suggestion, check it")}
                        </p>
                    }
                })}
            {vencimento.map(|v| view! { <p class="painel-dia__vencimento">{dia(&v)}</p> })}
            {topo(l.urgencia, l.motivo)}
            <p>
                <strong>{item.titulo.clone()}</strong>
                " "
                {publicada}
            </p>
            <p>{item.processo.clone()}</p>
            <p class="painel-dia__apoio">{lugar}</p>
            {item
                .cancelada
                .then(|| {
                    view! {
                        <p class="painel-dia__alerta">
                            {crate::t!("Cancelada pelo tribunal", "Cancelled by the court")}
                        </p>
                    }
                })}
            {(!item.republicacoes.is_empty())
                .then(|| {
                    let linhas = item
                        .republicacoes
                        .iter()
                        .map(|r| view! { <li>{republicacao_texto(r)}</li> })
                        .collect_view();
                    view! {
                        <p class="painel-dia__alerta">
                            {crate::t!(
                                "O mesmo texto saiu também em outro dia: o prazo pode ter reaberto. Confira qual vale.",
                                "The same text also appeared on another day: the deadline may have reopened. Check which one applies."
                            )}
                        </p>
                        <ul>{linhas}</ul>
                    }
                })}
            {conferido.map(|c| view! { <p>{c}</p> })}
            {mostra_sugestao.then(|| sugestao(item.sugestao.clone()))}
            {item
                .teor
                .clone()
                .map(|t| {
                    view! {
                        <details>
                            <summary>{crate::t!("Texto publicado", "Published text")}</summary>
                            <p class="painel-dia__teor">{t}</p>
                        </details>
                    }
                })}
            {link
                .map(|l| {
                    view! {
                        <p>
                            <a href=l target="_blank" rel="noopener noreferrer">
                                {crate::t!("Abrir no tribunal", "Open at the court")}
                            </a>
                        </p>
                    }
                })}
            {tela.map(|t| aviso_ao_cliente(&item, t))}
            {tela.map(|t| botoes(item, bloco, t))}
        </li>
    }
}

fn aviso_ao_cliente(item: &Item, tela: Tela) -> impl IntoView {
    let dias = tela
        .dados
        .with_untracked(|d| d.as_ref().map_or(0, |d| d.painel.aviso_dias));
    if let Some(aviso) = &item.aviso {
        let origem = crate::tf!(
            "Sobre o andamento de {data}. Escrito a pedido de {quem}, {quando}.",
            "About the movement of {data}. Written at the request of {quem}, {quando}.",
            data = dia(&aviso.data),
            quem = aviso.por.clone(),
            quando = dia_e_hora(&aviso.em)
        );
        let texto = RwSignal::new(aviso.texto.clone());
        return view! {
            <details>
                <summary>{crate::t!("Rascunho de aviso ao cliente", "Draft notice to the client")}</summary>
                <textarea
                    class="input painel-dia__aviso"
                    aria-label=crate::t!("Texto do aviso", "Notice text")
                    prop:value=move || texto.get()
                    on:input=move |ev| texto.set(event_target_value(&ev))
                ></textarea>
                <button
                    class="btn btn-sm"
                    type="button"
                    on:click=move |_| copiar(&texto.get_untracked())
                >
                    {crate::t!("Copiar", "Copy")}
                </button>
                <p class="painel-dia__apoio">{origem}</p>
                <p class="painel-dia__apoio">
                    {crate::t!(
                        "Confira antes de mandar: o zylos não envia, e o que você mudar aqui não fica guardado. Troque [nome do cliente] pelo nome.",
                        "Check before sending: zylos does not send it, and changes you make here are not saved. Replace [nome do cliente] with the name."
                    )}
                </p>
            </details>
        }
        .into_any();
    }
    if !item.pode_aviso {
        return ().into_any();
    }
    let item_id = item.id.clone();
    let bot = RwSignal::new(String::new());
    view! {
        <div class="painel-dia__acoes">
            <select
                class="input"
                aria-label=crate::t!("Bot que escreve o rascunho", "Bot that writes the draft")
                prop:value=move || bot.get()
                on:change=move |ev| bot.set(event_target_value(&ev))
            >
                <option value="">{crate::t!("Escolha o bot", "Choose the bot")}</option>
                {move || tela.bots.get().into_iter().map(|nome| {
                    let valor = nome.clone();
                    view! { <option value=valor>{nome}</option> }
                }).collect::<Vec<_>>()}
            </select>
            <button
                class="btn btn-sm"
                type="button"
                disabled=move || tela.ocupado.get() || bot.get().is_empty()
                on:click=move |_| {
                    tela.mandar(
                        format!("{}/aviso", caminho_item(&item_id)),
                        json!({ "bot": bot.get_untracked() }),
                    );
                }
            >
                {crate::t!("Escrever rascunho para o cliente", "Write a draft for the client")}
            </button>
            <span class="painel-dia__apoio">
                {crate::tf!(
                    "Só para andamentos de até {dias} dias.",
                    "Only for movements up to {dias} days old.",
                    dias = dias
                )}
            </span>
        </div>
    }
    .into_any()
}

fn sugestao(s: Sugestao) -> impl IntoView {
    let mostra_calendario = !s.contas.is_empty() && !s.calendario.is_empty();
    let contas = s
        .contas
        .into_iter()
        .map(|c| {
            // A conta pelo tipo já traz o artigo no texto.
            let base = (!c.como.contains(&c.base)).then(|| format!(" ({})", c.base));
            let de_quem = c.terceiro.map(|t| {
                crate::tf!(
                    "prazo de outra pessoa: {t}",
                    "someone else's deadline: {t}",
                    t = t
                )
            });
            view! {
                <li>
                    <strong>{dia(&c.vencimento)}</strong>
                    " "
                    {c.como}
                    {base}
                    {de_quem.map(|t| view! { <span class="painel-dia__apoio">" " {t}</span> })}
                    {c
                        .frase
                        .map(|f| {
                            view! {
                                <p class="painel-dia__apoio">
                                    {crate::t!("No texto: ", "In the text: ")} "«" {f} "»"
                                </p>
                            }
                        })}
                    {c.mais_cedo.map(|m| {
                        view! {
                            <p class="painel-dia__apoio">
                                {crate::tf!(
                                    "Data mais segura: {data}, se o ponto facultativo contar como dia útil ({dias})",
                                    "Safer date: {data}, if the optional holiday counts as a business day ({dias})",
                                    data = dia(&m.vencimento),
                                    dias = m.dias.join(", ")
                                )}
                            </p>
                        }
                    })}
                </li>
            }
        })
        .collect_view();
    let audiencias = s
        .audiencias
        .into_iter()
        .map(|a| {
            let quando = match a.hora {
                Some(hora) => format!("{} {hora}", dia(&a.data)),
                None => dia(&a.data),
            };
            view! { <li>{crate::t!("Audiência: ", "Hearing: ")} <strong>{quando}</strong></li> }
        })
        .collect_view();
    let avisos = s
        .avisos
        .into_iter()
        .map(|a| view! { <li>{a}</li> })
        .collect_view();
    view! {
        <ul class="painel-dia__contas">{audiencias} {contas}</ul>
        {s.sem_sugestao
            .map(|m| view! { <p>{crate::t!("Sem sugestão: ", "No suggestion: ")} {m}</p> })}
        <ul class="painel-dia__avisos">{avisos}</ul>
        {mostra_calendario
            .then(|| {
                view! {
                    <p class="painel-dia__apoio">
                        {crate::t!("Calendário usado: ", "Calendar used: ")} {s.calendario}
                    </p>
                }
            })}
        {(!s.sem_prazo.is_empty())
            .then(|| {
                let dias = s.sem_prazo.into_iter().map(|d| view! { <li>{d}</li> }).collect_view();
                view! {
                    <details>
                        <summary>
                            {crate::t!("Dias que não contaram", "Days that did not count")}
                        </summary>
                        <ul>{dias}</ul>
                    </details>
                }
            })}
    }
}

fn botoes(item: Item, bloco: Bloco, tela: Tela) -> impl IntoView {
    let caminho = caminho_item(&item.id);
    let acao = |rotulo: &'static str, nome: &'static str| {
        let caminho = caminho.clone();
        view! {
            <button
                class="btn btn-sm"
                type="button"
                disabled=tela.ocupado
                on:click=move |_| tela.mandar(caminho.clone(), json!({ "acao": nome }))
            >
                {rotulo}
            </button>
        }
        .into_any()
    };
    let concluir = || acao(crate::t!("Concluir", "Complete"), "concluir");
    let da_vez = match bloco {
        Bloco::Conferido => vec![
            concluir(),
            acao(
                crate::t!("Desfazer a conferência", "Undo the check"),
                "desfazer",
            ),
        ],
        Bloco::Sugerido => vec![concluir()],
        Bloco::Chegou => vec![acao(
            crate::t!("Marcar como vista", "Mark as seen"),
            "visto",
        )],
        Bloco::Concluido => vec![acao(crate::t!("Reabrir", "Reopen"), "reabrir")],
    };
    let certidao = item.pode_certidao.then(|| {
        let caminho = format!("{caminho}/certidao");
        let guardada = item.tem_certidao;
        let rotulo = if guardada {
            crate::t!("Baixar a certidão", "Download the certificate")
        } else {
            crate::t!("Guardar a certidão", "Save the certificate")
        };
        let clicar = move |_| {
            let caminho = caminho.clone();
            if guardada {
                tela.fazer(async move {
                    let acao = crate::t!("baixar a certidão", "download the certificate");
                    baixar(&caminho, "certidao-djen.pdf", acao, texto_do_problema).await
                });
            } else {
                tela.mandar(caminho, json!({}));
            }
        };
        view! {
            <button class="btn btn-sm" type="button" disabled=tela.ocupado on:click=clicar>
                {rotulo}
            </button>
        }
    });
    let conferir = (matches!(bloco, Bloco::Sugerido | Bloco::Chegou) && !item.cancelada).then(|| {
        let data = RwSignal::new(data_sugerida(&item.sugestao));
        let caminho = caminho.clone();
        view! {
            <label class="painel-dia__data">
                {crate::t!("Vence em", "Due on")}
                <input
                    class="input"
                    type="date"
                    prop:value=data
                    on:input=move |ev| data.set(event_target_value(&ev))
                />
            </label>
            <button
                class="btn btn-sm btn-primary"
                type="button"
                disabled=move || tela.ocupado.get() || data.with(String::is_empty)
                on:click=move |_| {
                    let corpo = json!({ "acao": "conferir", "vencimento": data.get_untracked() });
                    tela.mandar(caminho.clone(), corpo)
                }
            >
                {crate::t!("Conferi, gravar este prazo", "I checked it, save this deadline")}
            </button>
        }
    });
    view! { <div class="painel-dia__acoes">{conferir} {da_vez} {certidao}</div> }
}

fn contrato(x: AvisoContrato, tela: Tela) -> impl IntoView {
    let resolver = move |_| {
        let corpo = json!({ "contrato": x.contrato, "chave": x.chave });
        tela.mandar(format!("{CAMINHO}/contratos/resolver"), corpo);
    };
    view! {
        <li class="painel-dia__item">
            {topo(x.urgencia, x.motivo)}
            <p>{x.titulo}</p>
            <p class="painel-dia__apoio">
                {crate::t!("No contrato: ", "In the contract: ")} "“" {x.trecho} "”"
            </p>
            <div class="painel-dia__acoes">
                <button class="btn btn-sm" type="button" disabled=tela.ocupado on:click=resolver>
                    {crate::t!("Já resolvi", "Done")}
                </button>
            </div>
        </li>
    }
}

fn parado(x: Parado, tela: Tela) -> impl IntoView {
    let p = x.processo;
    let numero = p.processo.clone();
    let ultima = crate::tf!(
        "{tribunal} · última movimentação em {data}",
        "{tribunal} · last update on {data}",
        tribunal = p.tribunal,
        data = dia(&p.ultima)
    );
    let ignorar = move |_| {
        let corpo = json!({ "processo": numero, "ignorar": true });
        tela.mandar(format!("{CAMINHO}/processos/ignorar"), corpo);
    };
    view! {
        <li class="painel-dia__item">
            {topo(x.urgencia, x.motivo)}
            <p>{p.processo}</p>
            <p class="painel-dia__apoio">{ultima}</p>
            <div class="painel-dia__acoes">
                <button class="btn btn-sm" type="button" disabled=tela.ocupado on:click=ignorar>
                    {crate::t!("Não avisar deste processo", "Stop warning about this case")}
                </button>
            </div>
        </li>
    }
}

#[component]
fn Configuracao(config: Option<Config>, da_instalacao: bool, tela: Tela) -> impl IntoView {
    let (oab, uf, sufixos) = config
        .map(|c| (c.oab, c.uf, c.sufixos.join(", ")))
        .unwrap_or_default();
    let oab = RwSignal::new(oab);
    let uf = RwSignal::new(uf);
    let sufixos = RwSignal::new(sufixos);
    let campo = |rotulo: &'static str, valor: RwSignal<String>| {
        view! {
            <label class="painel-dia__data">
                {rotulo}
                <input
                    class="input"
                    type="text"
                    prop:value=valor
                    on:input=move |ev| valor.set(event_target_value(&ev))
                />
            </label>
        }
    };
    let gravar = move |_| {
        let nova = Config {
            oab: oab.get_untracked(),
            uf: uf.get_untracked(),
            sufixos: sufixos
                .get_untracked()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        };
        tela.fazer(async move {
            put_json_detalhado::<_, Value>(&format!("{CAMINHO}/config"), &nova)
                .await
                .map(|_| ())
        });
    };
    view! {
        {da_instalacao
            .then(|| {
                view! {
                    <p class="painel-dia__apoio">
                        {crate::t!(
                            "Hoje vale a OAB configurada na instalação. O que você gravar aqui passa a valer no lugar dela.",
                            "The installation's bar number is in use. What you save here replaces it."
                        )}
                    </p>
                }
            })}
        <div class="painel-dia__acoes">
            {campo(crate::t!("Número da OAB", "Bar number"), oab)}
            {campo(crate::t!("UF", "State"), uf)}
            {campo(
                crate::t!("Letras depois do número (se houver)", "Letters after the number (if any)"),
                sufixos,
            )}
            <button
                class="btn btn-sm btn-primary"
                type="button"
                disabled=tela.ocupado
                on:click=gravar
            >
                {crate::t!("Guardar", "Save")}
            </button>
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn painel(nada_a_fazer: bool) -> Painel {
        Painel {
            hoje: "2026-03-10".into(),
            conferidos: vec![],
            sugeridos: vec![],
            vencidos: vec![],
            chegou: vec![],
            parados: vec![],
            concluidos: vec![],
            fontes: vec![],
            nao_consultados: vec![],
            contratos: vec![],
            aviso_dias: 15,
            nada_a_fazer,
        }
    }

    fn item(vias: Vec<String>, republicacoes: Vec<Republicacao>) -> Item {
        Item {
            id: "1".into(),
            origem: "pje".into(),
            processo: "exemplo".into(),
            tribunal: "TJES".into(),
            orgao: "1ª Vara".into(),
            titulo: "Despacho".into(),
            link: None,
            data: "2026-03-10".into(),
            cancelada: false,
            sugestao: Sugestao {
                contas: vec![],
                audiencias: vec![],
                sem_sugestao: None,
                calendario: String::new(),
                sem_prazo: vec![],
                avisos: vec![],
            },
            conferido: None,
            tem_certidao: false,
            pode_certidao: false,
            oab: Some("ES 12345".into()),
            teor: None,
            vias,
            republicacoes,
            aviso: None,
            pode_aviso: false,
        }
    }

    #[test]
    fn achada_por_junta_vias_com_e() {
        let i = item(
            vec!["OAB ES 12345".into(), "número do processo".into()],
            vec![],
        );
        assert_eq!(
            achada_por(&i),
            "achada por: OAB ES 12345 e número do processo"
        );
        let i = item(vec![], vec![]);
        assert_eq!(achada_por(&i), "OAB ES 12345");
    }

    #[test]
    fn republicacao_texto_cobre_os_quatro_casos() {
        let r = |data: &str, vencimento: Option<&str>, conferido: Option<&str>, cancelada: bool| {
            Republicacao {
                data: data.into(),
                vencimento: vencimento.map(Into::into),
                conferido: conferido.map(Into::into),
                cancelada,
            }
        };
        let texto = |v, c, x| republicacao_texto(&r("2026-03-10", v, c, x));
        let (vence, conferido) = (Some("2026-03-31"), Some("2026-04-01"));
        assert_eq!(
            texto(vence, None, false),
            "publicada em 10/03/2026: pode vencer em 31/03/2026"
        );
        assert_eq!(
            texto(vence, conferido, false),
            "publicada em 10/03/2026: vence em 01/04/2026, prazo conferido"
        );
        assert_eq!(
            texto(None, conferido, true),
            "publicada em 10/03/2026: cancelada pelo tribunal"
        );
        assert_eq!(
            texto(None, None, false),
            "publicada em 10/03/2026: sem prazo sugerido"
        );
    }

    #[test]
    fn datas_em_dia_mes_e_ano() {
        assert_eq!(dia("2026-03-10"), "10/03/2026");
        assert_eq!(dia("sem data"), "sem data");
        assert_eq!(dia_e_hora("2026-03-10T14:30:00Z"), "10/03/2026 14:30");
    }

    #[test]
    fn campo_de_conferir_ignora_prazo_de_terceiro() {
        let conta = |vencimento: &str, terceiro: Option<&str>| Conta {
            vencimento: vencimento.into(),
            como: "5 dias úteis".into(),
            base: "CPC, art. 1.023".into(),
            terceiro: terceiro.map(Into::into),
            frase: None,
            mais_cedo: None,
        };
        let mut s = Sugestao {
            contas: vec![
                conta("2026-03-10", Some("perito")),
                conta("2026-03-12", None),
            ],
            audiencias: vec![],
            sem_sugestao: None,
            calendario: String::new(),
            sem_prazo: vec![],
            avisos: vec![],
        };
        assert_eq!(data_sugerida(&s), "2026-03-12");
        s.contas.pop();
        assert_eq!(data_sugerida(&s), "");
    }

    #[test]
    fn nada_a_fazer_so_com_todas_as_fontes() {
        let texto = |p: &Painel| frase_vazio(p).unwrap_or_default();
        assert!(texto(&painel(true)).starts_with("Nada a fazer"));
        assert!(texto(&painel(false)).contains("nem todas as fontes responderam"));
        let mut p = painel(false);
        p.parados.push(Parado {
            urgencia: Urgencia::Baixa,
            motivo: "sem movimentação".into(),
            processo: ProcessoVisto {
                processo: "exemplo".into(),
                tribunal: "TJES".into(),
                ultima: "2026-01-10".into(),
            },
        });
        assert_eq!(frase_vazio(&p), None);
    }
}
