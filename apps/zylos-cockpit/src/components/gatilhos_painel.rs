//! Seção "Gatilhos" das Preferências (F34.12): as regras que fazem um bot agir sozinho, por
//! pasta aprovada. Grava no `.zylos/gatilhos.toml` da pasta por `/api/v1/gatilhos`.
//!
//! Mora no módulo extras (`bin/extras.rs`): o módulo principal tem limite de tamanho.

use std::time::Duration;

use leptos::prelude::*;
use serde_json::{json, Value};

use super::projeto_agendadas::repete_em_palavras;
use super::projetos_panel::data_no_fuso;
use crate::gateway_http::{delete_json_detalhado, get_json_detalhado, put_json_detalhado};

const ROTA: &str = "/api/v1/gatilhos";
/// De quanto em quanto tempo a lista se atualiza (próxima hora e última vez).
const PERIODO: Duration = Duration::from_secs(30);
/// O que o servidor aceita entre duas rodadas do tipo "de tempos em tempos".
const MINUTOS: std::ops::RangeInclusive<u64> = 5..=1440;

/// O gatilho como a pessoa preenche. Cada tipo usa só parte dos campos.
#[derive(Clone, Debug, PartialEq)]
struct Formulario {
    /// O id que o gatilho tinha; `None` = gatilho novo.
    antigo: Option<String>,
    id: String,
    tipo: String,
    /// Arquivo, evento do GitHub, outro bot, comando, minutos ou servidor MCP.
    alvo: String,
    /// O texto que o comando escreve, ou o aviso do servidor MCP.
    texto: String,
    contem: String,
    max_por_minuto: String,
    dias: String,
    hora: String,
    /// Horário que não cabe em "dias e hora", no formato cron.
    cron: String,
    bot: String,
    prompt: String,
    ligado: bool,
    fuso: Option<String>,
}

impl Default for Formulario {
    fn default() -> Self {
        Formulario {
            antigo: None,
            id: String::new(),
            tipo: "arquivo".into(),
            alvo: String::new(),
            texto: String::new(),
            contem: String::new(),
            max_por_minuto: "2".into(),
            dias: "1-5".into(),
            hora: "09:00".into(),
            cron: String::new(),
            bot: String::new(),
            prompt: String::new(),
            ligado: true,
            fuso: None,
        }
    }
}

impl Formulario {
    fn de(g: &Value) -> Self {
        let mut f = Formulario {
            antigo: g["id"].as_str().map(str::to_string),
            id: texto(&g["id"]),
            bot: texto(&g["bot"]),
            prompt: texto(&g["prompt"]),
            ligado: g["ligado"].as_bool().unwrap_or(true),
            fuso: g["fuso"].as_str().map(str::to_string),
            ..Default::default()
        };
        let Some((tipo, v)) = tipo_do_gatilho(g) else {
            return f;
        };
        f.tipo = tipo.to_string();
        match tipo {
            "horario" => match ler_cron(&texto(v)) {
                Some((dias, hora)) => (f.dias, f.hora) = (dias, hora),
                None => (f.dias, f.cron) = (AVANCADO.into(), texto(v)),
            },
            "processo_escreveu" => (f.alvo, f.texto) = (texto(&v["comando"]), texto(&v["texto"])),
            "mcp" => {
                (f.alvo, f.texto) = (texto(&v["servidor"]), texto(&v["evento"]));
                f.contem = texto(&v["contem"]);
                f.max_por_minuto = texto(&v["max_por_minuto"]);
            }
            _ => f.alvo = texto(v),
        }
        f
    }

    /// O corpo que o servidor grava, ou o que falta preencher.
    fn gatilho(&self) -> Result<Value, String> {
        let id = cheio(&self.id, crate::t!("o nome", "the name"))?;
        let bot = cheio(&self.bot, crate::t!("o bot", "the bot"))?;
        let prompt = cheio(&self.prompt, crate::t!("o pedido", "the request"))?;
        let mut g = json!({
            "id": id,
            "quando": { self.tipo.as_str(): self.condicao()? },
            "bot": bot,
            "prompt": prompt,
            "ligado": self.ligado,
        });
        if let Some(f) = &self.fuso {
            g["fuso"] = json!(f);
        }
        Ok(g)
    }

    fn condicao(&self) -> Result<Value, String> {
        let alvo = || cheio(&self.alvo, &rotulo_do_alvo(&self.tipo));
        Ok(match self.tipo.as_str() {
            "webhook" => json!(true),
            "horario" if self.dias == AVANCADO => {
                json!(cheio(&self.cron, crate::t!("o horário", "the schedule"))?)
            }
            "horario" => json!(montar_cron(&self.dias, &self.hora)
                .ok_or_else(|| { crate::t!("Escolha a hora.", "Choose the time.").to_string() })?),
            "batimento" => json!(numero(&self.alvo, MINUTOS)?),
            "processo_escreveu" => json!({
                "comando": alvo()?,
                "texto": cheio(&self.texto, crate::t!("o texto procurado", "the text to look for"))?,
            }),
            "mcp" => json!({
                "servidor": alvo()?,
                "evento": cheio(&self.texto, crate::t!("o aviso", "the notification"))?,
                "contem": Some(self.contem.trim()).filter(|c| !c.is_empty()),
                "max_por_minuto": numero(&self.max_por_minuto, 1..=60)?,
            }),
            _ => json!(alvo()?),
        })
    }
}

/// Texto ou número do JSON, como a pessoa lê.
fn texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn cheio<'a>(valor: &'a str, nome: &str) -> Result<&'a str, String> {
    match valor.trim() {
        "" => Err(crate::tf!("Preencha {}.", "Fill in {}.", nome)),
        v => Ok(v),
    }
}

fn numero(valor: &str, faixa: std::ops::RangeInclusive<u64>) -> Result<u64, String> {
    let n = valor.trim().parse().ok().filter(|n| faixa.contains(n));
    n.ok_or_else(|| {
        crate::tf!(
            "Use um número de {} a {}.",
            "Use a number from {} to {}.",
            faixa.start(),
            faixa.end()
        )
    })
}

fn tipo_do_gatilho(g: &Value) -> Option<(&str, &Value)> {
    let (tipo, v) = g["quando"].as_object()?.iter().next()?;
    Some((tipo, v))
}

const AVANCADO: &str = "avancado";

/// Os dias da tela, no formato do cron.
fn dias() -> [(&'static str, &'static str); 10] {
    [
        ("1-5", crate::t!("Dias úteis", "Weekdays")),
        ("*", crate::t!("Todo dia", "Every day")),
        ("1", crate::t!("Segunda", "Monday")),
        ("2", crate::t!("Terça", "Tuesday")),
        ("3", crate::t!("Quarta", "Wednesday")),
        ("4", crate::t!("Quinta", "Thursday")),
        ("5", crate::t!("Sexta", "Friday")),
        ("6", crate::t!("Sábado", "Saturday")),
        ("0", crate::t!("Domingo", "Sunday")),
        (
            AVANCADO,
            crate::t!("Outro (formato cron)", "Other (cron format)"),
        ),
    ]
}

fn montar_cron(dias: &str, hora: &str) -> Option<String> {
    let (h, m) = hora.split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    Some(format!("{m} {h} * * {dias}"))
}

/// Dias e hora de um cron simples; `None` se ele não cabe nos campos da tela.
fn ler_cron(cron: &str) -> Option<(String, String)> {
    let partes: Vec<&str> = cron.split_whitespace().collect();
    let [m, h, "*", "*", dia] = partes[..] else {
        return None;
    };
    let (m, h): (u32, u32) = (m.parse().ok()?, h.parse().ok()?);
    let dia = if dia == "7" { "0" } else { dia };
    let conhecido = dias().iter().any(|(d, _)| *d == dia);
    conhecido.then(|| (dia.to_string(), format!("{h:02}:{m:02}")))
}

/// Os tipos de gatilho, com a frase da lista e as palavras que o pedido pode usar.
fn tipos() -> [(&'static str, &'static str, &'static str); 9] {
    [
        (
            "arquivo",
            crate::t!("Quando um arquivo mudar", "When a file changes"),
            "{arquivo}",
        ),
        (
            "horario",
            crate::t!("Num horário", "At a set time"),
            "{hora}",
        ),
        (
            "batimento",
            crate::t!("De tempos em tempos", "Every so often"),
            "{hora}",
        ),
        (
            "github",
            crate::t!(
                "Quando algo acontecer no GitHub",
                "When something happens on GitHub"
            ),
            "{titulo} {autor} {url} {corpo} {evento} {acao}",
        ),
        (
            "webhook",
            crate::t!("Quando outro sistema chamar", "When another system calls"),
            "{corpo}",
        ),
        (
            "bot_terminou",
            crate::t!("Quando outro bot terminar", "When another bot finishes"),
            "{bot} {resultado}",
        ),
        (
            "processo_terminou",
            crate::t!("Quando um comando terminar", "When a command finishes"),
            "{comando} {resultado}",
        ),
        (
            "processo_escreveu",
            crate::t!(
                "Quando um comando escrever um texto",
                "When a command writes a text"
            ),
            "{comando} {linha}",
        ),
        (
            "mcp",
            crate::t!("Quando um conector avisar", "When a connector notifies"),
            "{servidor} {evento} {dados}",
        ),
    ]
}

/// O nome do campo principal de cada tipo.
fn rotulo_do_alvo(tipo: &str) -> String {
    match tipo {
        "arquivo" => crate::t!(
            "Arquivos vigiados (ex.: docs/*.md)",
            "Watched files (e.g. docs/*.md)"
        ),
        "github" => crate::t!("Evento (ex.: issues.opened)", "Event (e.g. issues.opened)"),
        "bot_terminou" => crate::t!("O outro bot", "The other bot"),
        "batimento" => crate::t!(
            "A cada quantos minutos (5 a 1440)",
            "Every how many minutes (5 to 1440)"
        ),
        "mcp" => crate::t!(
            "Conector (nome no mcp.toml)",
            "Connector (name in mcp.toml)"
        ),
        _ => crate::t!("Comando (ou parte dele)", "Command (or part of it)"),
    }
    .to_string()
}

fn eventos_do_github() -> [(&'static str, &'static str); 6] {
    [
        ("issues.opened", crate::t!("Issue aberta", "Issue opened")),
        (
            "issue_comment.created",
            crate::t!("Comentário novo", "New comment"),
        ),
        ("pull_request.opened", crate::t!("PR aberto", "PR opened")),
        (
            "workflow_run.completed",
            crate::t!("Verificação automática terminou", "Workflow finished"),
        ),
        ("push", crate::t!("Código enviado", "Code pushed")),
        (
            "release.published",
            crate::t!("Versão publicada", "Release published"),
        ),
    ]
}

fn em_palavras(g: &Value) -> String {
    let Some((tipo, v)) = tipo_do_gatilho(g) else {
        return String::new();
    };
    let frase = tipos()
        .into_iter()
        .find(|(t, _, _)| *t == tipo)
        .map_or(tipo, |(_, frase, _)| frase);
    let detalhe = match tipo {
        "webhook" => return frase.to_string(),
        "horario" => repete_em_palavras(&texto(v)),
        "batimento" => crate::tf!("a cada {} min", "every {} min", texto(v)),
        "processo_escreveu" => format!("{} → {}", texto(&v["comando"]), texto(&v["texto"])),
        "mcp" => format!("{} → {}", texto(&v["servidor"]), texto(&v["evento"])),
        _ => texto(v),
    };
    format!("{frase}: {detalhe}")
}

#[derive(Clone, Copy)]
struct Tela {
    dados: RwSignal<Option<Value>>,
    erro: RwSignal<Option<String>>,
    /// A pasta e o formulário abertos.
    editando: RwSignal<Option<String>>,
    form: RwSignal<Formulario>,
    /// O endereço ou o segredo só aparece depois do clique.
    revelado: RwSignal<Option<String>>,
}

impl Tela {
    async fn carregar(self) {
        match get_json_detalhado::<Value>(ROTA).await {
            Ok(v) => self.dados.set(Some(v)),
            Err(e) => self.erro.set(Some(e)),
        }
    }

    fn abrir(self, pasta: &str, form: Formulario) {
        self.erro.set(None);
        self.form.set(form);
        self.editando.set(Some(pasta.to_string()));
    }

    /// A versão do arquivo que a tela mostra: o servidor recusa se ele mudou desde então.
    fn versao(self, pasta: &str) -> Value {
        self.dados.with_untracked(|d| {
            d.as_ref()
                .and_then(|d| d["projetos"].as_array())
                .and_then(|ps| ps.iter().find(|p| p["pasta"] == pasta))
                .map_or(json!(""), |p| p["versao"].clone())
        })
    }

    fn salvar(self, pasta: String, f: Formulario) {
        let gatilho = match f.gatilho() {
            Ok(g) => g,
            Err(e) => return self.erro.set(Some(e)),
        };
        let corpo = json!({
            "pasta": pasta, "versao": self.versao(&pasta), "antigo": f.antigo, "gatilho": gatilho,
        });
        leptos::task::spawn_local(async move {
            let r = put_json_detalhado::<_, Value>(ROTA, &corpo).await;
            self.depois(r).await;
        });
    }

    fn apagar(self, pasta: &str, id: &str) {
        let pergunta = crate::tf!("Apagar o gatilho {}?", "Delete the trigger {}?", id);
        let certeza = web_sys::window()
            .and_then(|w| w.confirm_with_message(&pergunta).ok())
            .unwrap_or(false);
        if !certeza {
            return;
        }
        let corpo = json!({ "pasta": pasta, "versao": self.versao(pasta), "id": id });
        leptos::task::spawn_local(async move {
            let r = delete_json_detalhado::<_, Value>(ROTA, &corpo).await;
            self.depois(r).await;
        });
    }

    /// Fecha o formulário se deu certo; a lista volta do servidor nos dois casos.
    async fn depois(self, r: Result<Value, String>) {
        if r.is_ok() {
            self.editando.set(None);
        }
        self.erro.set(r.err());
        self.carregar().await;
    }
}

#[component]
pub fn ConfigGatilhos() -> impl IntoView {
    let tela = Tela {
        dados: RwSignal::new(None),
        erro: RwSignal::new(None),
        editando: RwSignal::new(None),
        form: RwSignal::new(Formulario::default()),
        revelado: RwSignal::new(None),
    };
    let bots = RwSignal::new(Vec::<String>::new());
    leptos::task::spawn_local(async move {
        tela.carregar().await;
        if let Ok(lista) = super::chat_panel::fetch_bots().await {
            bots.set(lista.into_iter().map(|b| b.name).collect());
        }
    });
    super::vivo::repetir(PERIODO, move || tela.carregar());

    view! {
        <div data-teste="config-gatilhos" style="display:flex;flex-direction:column;gap:10px">
            <p>{crate::t!(
                "Um gatilho faz um bot trabalhar sozinho quando algo acontece: um arquivo muda, chega uma hora marcada, outro sistema avisa.",
                "A trigger makes a bot work on its own when something happens: a file changes, a set time comes, another system calls."
            )}</p>
            {move || tela.erro.get().map(|e| view! {
                <p class="error-banner" role="alert" data-teste="gatilho-erro">{e}</p>
            })}
            {move || match tela.dados.get() {
                None if tela.erro.with(Option::is_some) => ().into_any(),
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(d) => lista(tela, bots, &d).into_any(),
            }}
        </div>
    }
}

fn lista(tela: Tela, bots: RwSignal<Vec<String>>, d: &Value) -> impl IntoView {
    let projetos = d["projetos"].as_array().cloned().unwrap_or_default();
    let webhook = texto(&d["webhook"]);
    let vazio = projetos.is_empty().then(|| view! {
        <p>{crate::t!(
            "Nenhuma pasta foi liberada para os bots ainda. Libere uma pasta e ela aparece aqui.",
            "No folder has been released to the bots yet. Release a folder and it shows up here."
        )}</p>
    });
    view! {
        {vazio}
        {projetos.into_iter().map(|p| pasta_com_gatilhos(tela, bots, &webhook, &p)).collect_view()}
        {ligar_o_github(tela, &d["github"])}
    }
}

fn pasta_com_gatilhos(
    tela: Tela,
    bots: RwSignal<Vec<String>>,
    webhook: &str,
    p: &Value,
) -> impl IntoView {
    let pasta = texto(&p["pasta"]);
    let problemas = p["problemas"].as_array().cloned().unwrap_or_default();
    let gatilhos = p["gatilhos"].as_array().cloned().unwrap_or_default();
    let (para_abrir, para_form) = (pasta.clone(), pasta.clone());
    let aberto = Memo::new(move |_| tela.editando.with(|e| e.as_ref() == Some(&para_form)));
    let cartoes = gatilhos
        .iter()
        .map(|g| cartao(tela, &pasta, webhook, g))
        .collect_view();
    let para_salvar = pasta.clone();
    view! {
        <section data-teste="gatilhos-pasta" style="display:flex;flex-direction:column;gap:8px">
            <h3 style="margin:0"><code>{pasta}</code></h3>
            {problemas.iter().map(|m| view! { <p class="warn-banner">{texto(m)}</p> }).collect_view()}
            {cartoes}
            {move || if aberto.get() {
                formulario(tela, bots, para_salvar.clone()).into_any()
            } else {
                let pasta = para_abrir.clone();
                view! {
                    <button class="btn btn-sm" data-teste="gatilho-novo" style="align-self:flex-start"
                        on:click=move |_| tela.abrir(&pasta, Formulario::default())>
                        {crate::t!("Novo gatilho", "New trigger")}
                    </button>
                }.into_any()
            }}
        </section>
    }
}

fn cartao(tela: Tela, pasta: &str, webhook: &str, g: &Value) -> impl IntoView {
    let f = Formulario::de(g);
    let fuso = -(js_sys::Date::new_0().get_timezone_offset() as i64);
    let quando = |campo: &str| g[campo].as_str().map(|t| data_no_fuso(t, fuso));
    let endereco = (f.tipo == "webhook").then(|| {
        escondido(
            tela,
            crate::t!(
                "Endereço para o outro sistema chamar",
                "Address for the other system to call"
            ),
            webhook.replace("<id>", &f.id),
        )
    });
    let (pasta, id, ligado) = (pasta.to_string(), f.id.clone(), f.ligado);
    let (p1, p2) = (pasta.clone(), pasta.clone());
    let (f1, f2) = (f.clone(), f.clone());
    let nome = f.id.clone();
    view! {
        <div class="card" data-teste="gatilho-cartao" style="padding:var(--space-4);display:flex;flex-direction:column;gap:4px">
            <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
                <strong>{nome}</strong>
                <label>
                    <input type="checkbox" data-teste="gatilho-ligado" prop:checked=ligado
                        on:change=move |ev| tela.salvar(
                            p1.clone(),
                            Formulario { ligado: event_target_checked(&ev), ..f1.clone() },
                        ) />
                    {crate::t!(" Ligado", " On")}
                </label>
                <button class="btn btn-sm" data-teste="gatilho-editar"
                    on:click=move |_| tela.abrir(&p2, f2.clone())>{crate::t!("Editar", "Edit")}</button>
                <button class="btn btn-sm" data-teste="gatilho-apagar"
                    on:click=move |_| tela.apagar(&pasta, &id)>{crate::t!("Apagar", "Delete")}</button>
            </div>
            <span>{em_palavras(g)}</span>
            <span>{crate::tf!("Quem trabalha: {}", "Who works: {}", f.bot)}</span>
            {quando("proxima").map(|q| view! { <span>{crate::tf!("Próxima vez: {}", "Next time: {}", q)}</span> })}
            {quando("ultimo").map(|q| view! { <span>{crate::tf!("Última vez: {}", "Last time: {}", q)}</span> })}
            {endereco}
        </div>
    }
}

/// Um valor que é também uma senha: só aparece depois do clique.
fn escondido(tela: Tela, rotulo: &'static str, valor: String) -> impl IntoView {
    let v = valor.clone();
    let visivel = Memo::new(move |_| tela.revelado.with(|r| r.as_ref() == Some(&v)));
    let mostrado = valor.clone();
    view! {
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
            <span>{rotulo}</span>
            <code style="overflow-wrap:anywhere">
                {move || if visivel.get() { mostrado.clone() } else { "••••••••".into() }}
            </code>
            <button class="btn btn-sm" on:click=move |_| {
                tela.revelado.set((!visivel.get_untracked()).then(|| valor.clone()))
            }>
                {move || if visivel.get() { crate::t!("Esconder", "Hide") } else { crate::t!("Mostrar", "Show") }}
            </button>
        </div>
    }
}

fn ligar_o_github(tela: Tela, g: &Value) -> impl IntoView {
    let caminho = texto(&g["caminho"]);
    view! {
        <details data-teste="gatilhos-github">
            <summary>{crate::t!("Ligar o GitHub", "Connect GitHub")}</summary>
            <ol>
                <li>{crate::t!("No repositório, abra Settings, Webhooks, Add webhook.", "In the repository, open Settings, Webhooks, Add webhook.")}</li>
                <li>{crate::tf!("Em Payload URL, ponha o endereço público do seu zylos seguido de {}", "In Payload URL, put your zylos public address followed by {}", caminho)}</li>
                <li>{crate::t!("Em Content type, escolha application/json.", "In Content type, choose application/json.")}</li>
                <li>{crate::t!("Em Secret, cole o segredo abaixo e escolha os eventos.", "In Secret, paste the secret below and choose the events.")}</li>
            </ol>
            {escondido(tela, crate::t!("Segredo", "Secret"), texto(&g["segredo"]))}
            <p>{crate::t!(
                "Mensagem sem a assinatura certa é recusada. O GitHub só alcança o zylos se o endereço abrir pela internet.",
                "A message without the right signature is refused. GitHub only reaches zylos if the address opens from the internet."
            )}</p>
        </details>
    }
}

/// Um campo de texto do formulário, com o nome em cima.
fn campo(
    form: RwSignal<Formulario>,
    rotulo: String,
    teste: &'static str,
    tipo: &'static str,
    campo: fn(&mut Formulario) -> &mut String,
) -> impl IntoView {
    view! {
        <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
            {rotulo}
            <input type=tipo data-teste=teste
                prop:value=move || campo(&mut form.get()).clone()
                on:input=move |ev| form.update(|f| *campo(f) = event_target_value(&ev)) />
        </label>
    }
}

fn opcoes(lista: &[(&'static str, &'static str)], atual: &str) -> impl IntoView {
    lista
        .iter()
        .map(|(v, nome)| view! { <option value=*v selected=*v == atual>{*nome}</option> })
        .collect_view()
}

fn formulario(tela: Tela, bots: RwSignal<Vec<String>>, pasta: String) -> impl IntoView {
    let form = tela.form;
    let tipo = Memo::new(move |_| form.with(|f| f.tipo.clone()));
    let palavras = move || {
        let t = tipo.get();
        let variaveis = tipos().into_iter().find(|(n, _, _)| *n == t).map(|x| x.2);
        crate::tf!(
            "No pedido, você pode usar: {}",
            "In the request, you can use: {}",
            variaveis.unwrap_or_default()
        )
    };
    let nomes = tipos().map(|(v, nome, _)| (v, nome));
    view! {
        <form class="card" data-teste="gatilho-form" style="padding:var(--space-4);display:flex;flex-direction:column;gap:8px"
            on:submit=move |ev| {
                ev.prevent_default();
                tela.salvar(pasta.clone(), form.get_untracked());
            }>
            {campo(form, crate::t!("Nome do gatilho", "Trigger name").into(), "gatilho-id", "text", |f| &mut f.id)}
            <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
                {crate::t!("Quando", "When")}
                <select data-teste="gatilho-tipo" on:change=move |ev| form.update(|f| {
                    f.tipo = event_target_value(&ev);
                    f.alvo.clear();
                })>
                    {opcoes(&nomes, &tipo.get_untracked())}
                </select>
            </label>
            {move || campos_do_tipo(form, &tipo.get())}
            <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
                {crate::t!("Quem trabalha", "Who works")}
                <select data-teste="gatilho-bot"
                    on:change=move |ev| form.update(|f| f.bot = event_target_value(&ev))>
                    {move || {
                        let atual = form.with_untracked(|f| f.bot.clone());
                        let mut nomes = bots.get();
                        if !nomes.contains(&atual) {
                            nomes.insert(0, atual.clone());
                        }
                        nomes.into_iter().map(|n| {
                            let (valor, escolhido) = (n.clone(), n == atual);
                            let nome = if n.is_empty() {
                                crate::t!("Escolha um bot", "Choose a bot").to_string()
                            } else {
                                n
                            };
                            view! { <option value=valor selected=escolhido>{nome}</option> }
                        }).collect_view()
                    }}
                </select>
            </label>
            <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
                {crate::t!("O pedido ao bot", "The request to the bot")}
                <textarea rows="4" data-teste="gatilho-prompt"
                    prop:value=move || form.with(|f| f.prompt.clone())
                    on:input=move |ev| form.update(|f| f.prompt = event_target_value(&ev))></textarea>
                <small>{palavras}</small>
            </label>
            <div style="display:flex;gap:8px">
                <button class="btn btn-sm btn-primary" type="submit" data-teste="gatilho-salvar">
                    {crate::t!("Salvar", "Save")}
                </button>
                <button class="btn btn-sm" type="button" on:click=move |_| tela.editando.set(None)>
                    {crate::t!("Cancelar", "Cancel")}
                </button>
            </div>
        </form>
    }
}

/// Os campos que só este tipo de gatilho tem.
fn campos_do_tipo(form: RwSignal<Formulario>, tipo: &str) -> AnyView {
    let alvo = |teste_tipo| {
        campo(
            form,
            rotulo_do_alvo(tipo),
            "gatilho-alvo",
            teste_tipo,
            |f| &mut f.alvo,
        )
    };
    match tipo {
        "webhook" => view! {
            <p>{crate::t!("O endereço aparece no cartão depois de salvar.", "The address shows up on the card after saving.")}</p>
        }.into_any(),
        "horario" => horario(form).into_any(),
        "batimento" => alvo("number").into_any(),
        "github" => view! {
            {alvo("text")}
            <div style="display:flex;gap:6px;flex-wrap:wrap">
                {eventos_do_github().map(|(evento, nome)| view! {
                    <button class="btn btn-sm" type="button"
                        on:click=move |_| form.update(|f| f.alvo = evento.into())>{nome}</button>
                }).collect_view()}
            </div>
        }.into_any(),
        "processo_escreveu" => view! {
            {alvo("text")}
            {campo(form, crate::t!("Texto procurado", "Text to look for").into(), "gatilho-texto", "text", |f| &mut f.texto)}
        }.into_any(),
        "mcp" => view! {
            {alvo("text")}
            {campo(form, crate::t!("Aviso (ex.: resources/updated)", "Notification (e.g. resources/updated)").into(), "gatilho-texto", "text", |f| &mut f.texto)}
            {campo(form, crate::t!("Só se contiver (opcional)", "Only if it contains (optional)").into(), "gatilho-contem", "text", |f| &mut f.contem)}
            {campo(form, crate::t!("No máximo quantas vezes por minuto", "At most how many times per minute").into(), "gatilho-max", "number", |f| &mut f.max_por_minuto)}
        }.into_any(),
        _ => alvo("text").into_any(),
    }
}

fn horario(form: RwSignal<Formulario>) -> impl IntoView {
    let avancado = Memo::new(move |_| form.with(|f| f.dias == AVANCADO));
    let atual = form.with_untracked(|f| f.dias.clone());
    view! {
        <label style="display:flex;flex-direction:column;align-items:stretch;gap:2px;max-width:520px">
            {crate::t!("Dias", "Days")}
            <select data-teste="gatilho-dias"
                on:change=move |ev| form.update(|f| f.dias = event_target_value(&ev))>
                {opcoes(&dias(), &atual)}
            </select>
        </label>
        {move || if avancado.get() {
            campo(form, crate::t!("Horário (cron)", "Schedule (cron)").into(), "gatilho-cron", "text", |f| &mut f.cron).into_any()
        } else {
            campo(form, crate::t!("Hora", "Time").into(), "gatilho-hora", "time", |f| &mut f.hora).into_any()
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abrir_e_salvar_sem_mexer_nao_muda_o_gatilho() {
        let quando = [
            json!({"arquivo": "docs/*.md"}),
            json!({"github": "issues.opened"}),
            json!({"horario": "30 8 * * 1-5"}),
            json!({"horario": "*/30 9-18 * * 1"}),
            json!({"webhook": true}),
            json!({"bot_terminou": "revisor"}),
            json!({"batimento": 30}),
            json!({"processo_terminou": "cargo build"}),
            json!({"processo_escreveu": {"comando": "servidor", "texto": "pronto"}}),
            json!({"mcp": {"servidor": "agenda", "evento": "mudou", "contem": null, "max_por_minuto": 2}}),
            json!({"mcp": {"servidor": "agenda", "evento": "mudou", "contem": "x", "max_por_minuto": 9}}),
        ];
        for q in quando {
            let g = json!({"id": "g", "quando": q, "bot": "b", "prompt": "p", "ligado": false, "fuso": "America/Sao_Paulo"});
            let f = Formulario::de(&g);
            assert_eq!(f.antigo.as_deref(), Some("g"));
            assert_eq!(f.gatilho().unwrap(), g);
        }
    }

    #[test]
    fn hora_da_tela_vira_cron() {
        let f = Formulario {
            id: "manha".into(),
            tipo: "horario".into(),
            dias: "0".into(),
            hora: "08:05".into(),
            bot: "b".into(),
            prompt: "p".into(),
            ..Default::default()
        };
        assert_eq!(
            f.gatilho().unwrap()["quando"],
            json!({"horario": "5 8 * * 0"})
        );
        assert_eq!(ler_cron("5 8 * * 7"), Some(("0".into(), "08:05".into())));
    }

    #[test]
    fn diz_o_que_falta() {
        let mut f = Formulario {
            id: "g".into(),
            tipo: "batimento".into(),
            alvo: "4".into(),
            prompt: "p".into(),
            ..Default::default()
        };
        assert_eq!(f.gatilho().unwrap_err(), "Preencha o bot.");
        f.bot = "b".into();
        assert_eq!(f.gatilho().unwrap_err(), "Use um número de 5 a 1440.");
    }

    #[test]
    fn a_lista_diz_o_gatilho_em_palavras() {
        let g = json!({"quando": {"batimento": 30}});
        assert_eq!(em_palavras(&g), "De tempos em tempos: a cada 30 min");
        let g =
            json!({"quando": {"processo_escreveu": {"comando": "servidor", "texto": "pronto"}}});
        assert_eq!(
            em_palavras(&g),
            "Quando um comando escrever um texto: servidor → pronto"
        );
    }
}
