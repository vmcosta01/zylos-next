//! Telas ao vivo no chat (F85.8): o agente escreve a tela na linguagem openui, numa cerca
//! ```openui da resposta, e ela aparece enquanto o texto chega.
//!
//! O leitor e o estado moram em `zylos-telas`. Aqui a tela é desenhada, e os pedidos dela viram
//! chamadas a `POST /api/v1/bots/:nome/tela`, que só alcança as ferramentas do bot e pergunta
//! antes de alterar algo.
//!
//! Isto roda no módulo extras; a conversa, no principal, só guarda o lugar (`telas_do_chat`).

use std::collections::BTreeSet;
use std::time::Duration;

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use zylos_telas::avaliar::CAMPO_FALTOU;
use zylos_telas::catalogo::biblioteca;
use zylos_telas::regras::primeira_falha;
use zylos_telas::sessao::{Efeito, Sessao};
use zylos_telas::tipos::{Acao, Componente, Erro, Expr, Valor};
use zylos_telas::valor::para_texto;

use super::telas_do_chat::{FALAR, MUDOU};

/// Quanto esperar a pessoa parar de digitar antes de repetir as consultas.
const PAUSA_DA_DIGITACAO: Duration = Duration::from_millis(400);

/// Intervalo mínimo entre as atualizações que a tela faz sozinha, em segundos.
const INTERVALO_MINIMO: u64 = 30;

/// Uma tela aberta. Os sinais não têm dono, para durar mais que o desenho dela.
#[derive(Clone)]
struct Viva {
    sessao: ArcRwSignal<Sessao>,
    /// Formulários em que a pessoa já tentou enviar: a partir daí o erro aparece no campo.
    tentados: ArcRwSignal<BTreeSet<String>>,
    /// Conta as teclas, para só a última da pausa pedir a consulta.
    tecla: ArcStoredValue<u32>,
    bot: String,
    /// O elemento que a conversa guarda para esta tela.
    lugar: StoredValue<web_sys::HtmlElement, LocalStorage>,
}

/// A tela do elemento `lugar`, que traz o programa e o bot nos atributos.
pub fn tela_do_lugar(lugar: web_sys::HtmlElement) -> AnyView {
    let viva = Viva {
        sessao: ArcRwSignal::new(Sessao::nova(biblioteca())),
        tentados: ArcRwSignal::default(),
        tecla: ArcStoredValue::new(0),
        bot: lugar.get_attribute("data-bot").unwrap_or_default(),
        lugar: StoredValue::new_local(lugar.clone()),
    };
    viva.ler();
    let ouvinte = {
        let viva = viva.clone();
        Closure::<dyn FnMut()>::new(move || viva.ler())
    };
    let _ = lugar.add_event_listener_with_callback(MUDOU, ouvinte.as_ref().unchecked_ref());
    let ouvinte = StoredValue::new_local(Some((lugar, ouvinte)));
    on_cleanup(move || {
        if let Some((lugar, f)) = ouvinte.try_update_value(Option::take).flatten() {
            let _ = lugar.remove_event_listener_with_callback(MUDOU, f.as_ref().unchecked_ref());
        }
    });
    view! { <TelaViva viva /> }.into_any()
}

impl Viva {
    /// Lê o texto da tela, que cresce enquanto o bot escreve.
    fn ler(&self) {
        let atributo = |nome: &str| self.lugar.try_with_value(|l| l.get_attribute(nome))?;
        let programa = atributo("data-programa").unwrap_or_default();
        let terminou = atributo("data-terminou").is_some_and(|t| !t.is_empty());
        self.fazer(|s| s.texto(&programa, terminou));
    }

    /// Se a tela está à vista na conversa. Fora dela (a pessoa abriu outra conversa), a tela
    /// não consulta sozinha nem fala com o bot.
    fn na_pagina(&self) -> bool {
        self.lugar.try_with_value(|l| l.is_connected()) == Some(true)
    }

    /// Mexe na tela e cumpre o que ela pedir.
    fn fazer(&self, mexer: impl FnOnce(&mut Sessao) -> Vec<Efeito>) {
        let efeitos = self.sessao.try_update(mexer).unwrap_or_default();
        for e in efeitos {
            match e {
                Efeito::Chamar {
                    pedido,
                    ferramenta,
                    args,
                    muda,
                    ..
                } => self.chamar(pedido, ferramenta, args, muda),
                Efeito::Evento(e) => self.evento(&e),
            }
        }
    }

    fn chamar(&self, pedido: u64, ferramenta: String, args: Value, muda: bool) {
        let viva = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/bots/{}/tela", crate::auth::url_encode(&viva.bot));
            let corpo = json!({ "ferramenta": ferramenta, "argumentos": args, "muda": muda });
            let resposta =
                crate::gateway_http::post_json_detalhado::<Value, Value>(&caminho, &corpo).await;
            let resposta = resposta.map(|mut v| v["dados"].take());
            viva.fazer(|s| s.chegou(pedido, resposta));
        });
    }

    fn evento(&self, e: &Value) {
        match e["type"].as_str() {
            Some("open_url") => abrir_endereco(e["params"]["url"].as_str().unwrap_or_default()),
            // A resposta de um botão pode chegar com a conversa já fechada.
            Some("continue_conversation") if self.na_pagina() => self.falar(&mensagem_do_evento(e)),
            _ => {}
        }
    }

    fn falar(&self, mensagem: &str) {
        let dados = web_sys::CustomEventInit::new();
        dados.set_detail(&JsValue::from_str(mensagem));
        if let Ok(ev) = web_sys::CustomEvent::new_with_event_init_dict(FALAR, &dados) {
            self.lugar.try_with_value(|l| l.dispatch_event(&ev));
        }
    }

    fn escrever(&self, form: Option<&str>, c: &Componente, valor: Valor) {
        let nome = texto(c, "nome");
        self.sessao
            .update(|s| s.escrever(form, &nome, ligacao(c), valor, &c.tipo));
        self.tecla.update_value(|t| *t = t.wrapping_add(1));
        let (viva, minha) = (self.clone(), self.tecla.get_value());
        set_timeout(
            move || {
                if viva.tecla.get_value() == minha {
                    viva.fazer(Sessao::consultar);
                }
            },
            PAUSA_DA_DIGITACAO,
        );
    }

    /// O clique. Num formulário, só depois de todos os campos passarem nas regras.
    fn clicar(&self, form: Option<&Formulario>, acoes: &[Acao]) {
        if let Some(f) = form {
            let certo = self.sessao.with_untracked(|s| {
                f.campos
                    .iter()
                    .all(|c| falha(s, Some(&f.nome), c).is_none())
            });
            self.tentados.update(|t| {
                if certo {
                    t.remove(&f.nome);
                } else {
                    t.insert(f.nome.clone());
                }
            });
            if !certo {
                return;
            }
        }
        self.fazer(|s| s.acionar(form.map(|f| f.nome.as_str()), acoes));
    }
}

/// Só endereço da web, e sem dar à página nova acesso a esta.
pub(crate) fn abrir_endereco(url: &str) {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

/// O que a pessoa manda ao bot: o texto do botão e, se houver, o que ela preencheu.
fn mensagem_do_evento(e: &Value) -> String {
    // Barra no começo seria um comando do chat, e quem escreveu o texto foi o bot.
    let texto = e["humanFriendlyMessage"].as_str().unwrap_or_default();
    let mut m = texto.trim_start_matches(['/', ' ']).to_string();
    let contexto = &e["params"]["context"];
    if !contexto.is_null() {
        m += &format!("\n\n{}: {contexto}", crate::t!("Contexto", "Context"));
    }
    let preenchido = &e["formState"];
    if preenchido.as_object().is_some_and(|o| !o.is_empty()) {
        m += &format!(
            "\n\n{}: {preenchido}",
            crate::t!("Dados da tela", "Screen data")
        );
    }
    m
}

struct Formulario {
    nome: String,
    campos: Vec<Componente>,
}

fn texto(c: &Componente, nome: &str) -> String {
    c.prop(nome).map(para_texto).unwrap_or_default()
}

fn itens<'a>(c: &'a Componente, nome: &str) -> &'a [Valor] {
    match c.prop(nome) {
        Some(Valor::Lista(l)) => l,
        _ => &[],
    }
}

fn pecas(c: &Componente, nome: &str) -> Vec<Componente> {
    let pecas = itens(c, nome).iter().filter_map(|v| match v {
        Valor::Componente(c) => Some(c.clone()),
        _ => None,
    });
    pecas.collect()
}

fn ligacao(c: &Componente) -> Option<&str> {
    match c.prop("valor") {
        Some(Valor::Ligacao(n)) => Some(n),
        _ => None,
    }
}

fn falha(s: &Sessao, form: Option<&str>, c: &Componente) -> Option<&'static str> {
    let valor = s.valor_do_campo(form, &texto(c, "nome"), ligacao(c));
    let regras = c.prop("regras").unwrap_or(&Valor::Nulo);
    let conta = |v: &Valor| matches!(v, Valor::Numero(_) | Valor::Nulo);
    if texto(c, "tipo") == "numero" && !conta(&valor) && !para_texto(&valor).is_empty() {
        return Some(crate::t!("escreva um número", "enter a number"));
    }
    Some(match primeira_falha(regras, &valor)? {
        "required" => crate::t!("preencha este campo", "fill in this field"),
        "email" => crate::t!("escreva um e-mail válido", "enter a valid email"),
        "url" => crate::t!("escreva um endereço válido", "enter a valid address"),
        "numeric" => crate::t!("escreva um número", "enter a number"),
        "minLength" => crate::t!("texto curto demais", "text is too short"),
        "maxLength" => crate::t!("texto longo demais", "text is too long"),
        "min" => crate::t!("valor baixo demais", "value is too low"),
        "max" => crate::t!("valor alto demais", "value is too high"),
        _ => crate::t!("fora do formato pedido", "not in the expected format"),
    })
}

/// Número como se escreve no Brasil: `1.234,5` e `1.234` são mil e tantos; `90.5` também vale.
fn numero_digitado(t: &str) -> Option<f64> {
    let t = t.trim();
    let grupo = |g: &str| g.len() == 3 && g.bytes().all(|b| b.is_ascii_digit());
    let brasileiro = t.contains(',') || (t.contains('.') && t.split('.').skip(1).all(grupo));
    let t = if brasileiro {
        t.replace('.', "").replace(',', ".")
    } else {
        t.to_string()
    };
    t.parse().ok().filter(|n: &f64| n.is_finite())
}

fn numero_na_tela(n: f64) -> String {
    n.to_string().replace('.', ",")
}

fn valor_na_tela(v: &Valor) -> String {
    match v {
        Valor::Numero(n) => numero_na_tela(*n),
        v => para_texto(v),
    }
}

#[component]
fn TelaViva(viva: Viva) -> impl IntoView {
    // O programa ainda pode estar chegando: quem se atualiza sozinho muda junto com ele.
    let sessao = viva.sessao.clone();
    let intervalos = Memo::new(move |_| sessao.with(Sessao::intervalos));
    let sozinha = viva.clone();
    Effect::new(move |_| {
        for (linha, segundos) in intervalos.get() {
            let viva = sozinha.clone();
            let repetir = move || {
                if viva.na_pagina() {
                    viva.fazer(|s| s.atualizar(&linha));
                }
            };
            let pausa = Duration::from_secs(segundos.max(INTERVALO_MINIMO));
            if let Ok(h) = set_interval_with_handle(repetir, pausa) {
                on_cleanup(move || h.clear());
            }
        }
    });
    move || {
        viva.sessao.with(|s| {
            let tela = s.tela();
            let raiz = tela.raiz.as_ref().map(|c| desenhar(&viva, s, None, c));
            let falhas = s.falhas().values().map(|e| {
                view! { <p class="error-banner" role="status">{crate::tf!("Não deu para atualizar: {e}", "Could not update: {e}")}</p> }
            });
            let (faltas, erros): (Vec<&Erro>, Vec<&Erro>) =
                tela.erros.iter().partition(|e| e.codigo == CAMPO_FALTOU);
            let quantos = erros.len();
            let erros = erros.iter().map(|e| view! { <li>{e.mensagem.clone()}</li> });
            view! {
                <section class="gen-ui tela-viva" data-teste="tela-viva" aria-label=crate::t!("Tela do agente", "Agent screen")>
                    {(!faltas.is_empty()).then(|| faltou(&viva, &faltas))}
                    {raiz}
                    {falhas.collect_view()}
                    {(quantos > 0).then(|| view! {
                        <details class="muted">
                            <summary>{crate::tf!("Partes que não deu para mostrar: {}", "Parts that could not be shown: {}", quantos)}</summary>
                            <ul>{erros.collect_view()}</ul>
                        </details>
                    })}
                </section>
            }
        })
    }
}

/// A tela leu um campo que a ferramenta não devolveu: a parte vazia não quer dizer "não há nada".
fn faltou(viva: &Viva, faltas: &[&Erro]) -> impl IntoView {
    let itens = faltas
        .iter()
        .map(|e| view! { <p class="muted">{e.mensagem.clone()}</p> })
        .collect_view();
    // Só os nomes que o próprio bot escreveu: os que vieram da ferramenta podem ser de terceiros,
    // e esta mensagem sai como se fosse da pessoa. Vão numa linha citada: o roteador de fluxo
    // (`rota_fluxo`) lê o resto, e um campo `execucao` ali viraria pedido de execução.
    let nomes = faltas.iter().map(|e| {
        let campo = e.caminho.as_deref().unwrap_or_default();
        let consulta = e.componente.as_deref().unwrap_or_default();
        format!("`{campo}` ({consulta})")
    });
    let nomes = nomes.collect::<Vec<_>>().join(", ");
    let pedido = crate::tf!(
        "A tela leu campos que a ferramenta não devolveu:\n\n> {nomes}\n\nChame a ferramenta de novo, veja os campos certos e corrija a tela.",
        "The screen read fields the tool did not return:\n\n> {nomes}\n\nCall the tool again, check the right fields and fix the screen."
    );
    let viva = viva.clone();
    view! {
        <div class="error-banner" role="status" data-teste="tela-faltou">
            <p>{crate::t!("Parte desta tela está vazia porque pediu um dado que a ferramenta não devolveu.", "Part of this screen is empty because it asked for data the tool did not return.")}</p>
            {itens}
            <button type="button" class="btn" on:click=move |_| viva.falar(&pedido)>
                {crate::t!("Pedir ao bot para corrigir", "Ask the bot to fix it")}
            </button>
        </div>
    }
}

fn desenhar(viva: &Viva, s: &Sessao, form: Option<&Formulario>, c: &Componente) -> AnyView {
    let filhos = |nome: &str| {
        let pecas = pecas(c, nome);
        pecas
            .iter()
            .map(|f| desenhar(viva, s, form, f))
            .collect_view()
    };
    match c.tipo.as_str() {
        "Tela" => {
            let titulo = c.prop("titulo").map(|t| view! { <h3>{para_texto(t)}</h3> });
            view! { <div class="tela-coluna">{titulo}{filhos("itens")}</div> }.into_any()
        }
        "Linha" => view! { <div class="tela-linha">{filhos("itens")}</div> }.into_any(),
        "Cartao" => view! {
            <div class="tela-cartao"><h4>{texto(c, "titulo")}</h4>{filhos("itens")}</div>
        }
        .into_any(),
        "Texto" => {
            let classe = format!("tela-texto {}", texto(c, "estilo"));
            view! { <p class=classe>{texto(c, "texto")}</p> }.into_any()
        }
        "Numero" => {
            let detalhe = c
                .prop("detalhe")
                .map(|d| view! { <small>{para_texto(d)}</small> });
            let valor = c.prop("valor").map(valor_na_tela);
            view! {
                <div class="tela-numero"><span>{texto(c, "rotulo")}</span><strong>{valor}</strong>{detalhe}</div>
            }
            .into_any()
        }
        "Etiqueta" => {
            let classe = format!("badge tela-tom-{}", texto(c, "tom"));
            view! { <span class=classe>{texto(c, "texto")}</span> }.into_any()
        }
        "Tabela" => tabela(&pecas(c, "colunas")),
        "Grafico" => {
            let componente = json!({ "tipo": "grafico", "vega_lite": vega(c) });
            view! { <super::interface_gerada::ComponenteGerado componente /> }.into_any()
        }
        "Botao" => botao(viva, s, form, c),
        "Formulario" => {
            let f = Formulario {
                nome: texto(c, "nome"),
                campos: pecas(c, "campos"),
            };
            let campos = f.campos.iter().map(|c| campo(viva, s, Some(&f.nome), c));
            let botoes = pecas(c, "botoes");
            let botoes = botoes.iter().map(|b| desenhar(viva, s, Some(&f), b));
            view! {
                <div class="gen-formulario" role="group" aria-label=f.nome.clone()>
                    {campos.collect_view()}
                    <div class="tela-linha">{botoes.collect_view()}</div>
                </div>
            }
            .into_any()
        }
        "Campo" | "Escolha" => campo(viva, s, form.map(|f| f.nome.as_str()), c),
        _ => ().into_any(),
    }
}

fn tabela(colunas: &[Componente]) -> AnyView {
    const MAXIMO: usize = 200;
    let dados: Vec<&[Valor]> = colunas.iter().map(|c| itens(c, "dados")).collect();
    let total = dados.iter().map(|d| d.len()).max().unwrap_or(0);
    let titulos = colunas
        .iter()
        .map(|c| view! { <th scope="col">{texto(c, "titulo")}</th> });
    let linhas = (0..total.min(MAXIMO)).map(|i| {
        let casas = dados
            .iter()
            .map(|d| view! { <td>{d.get(i).map(valor_na_tela)}</td> });
        view! { <tr>{casas.collect_view()}</tr> }
    });
    let mais = total.saturating_sub(MAXIMO);
    view! {
        <div class="gen-tabela">
            <table class="data-table">
                <thead><tr>{titulos.collect_view()}</tr></thead>
                <tbody>{linhas.collect_view()}</tbody>
            </table>
            {(mais > 0).then(|| view! { <p class="muted">{crate::tf!("e mais {mais} linhas", "and {mais} more lines")}</p> })}
        </div>
    }
    .into_any()
}

/// O gráfico no formato que o cockpit já desenha.
fn vega(c: &Componente) -> Value {
    let series = pecas(c, "series");
    let rotulos = itens(c, "rotulos");
    let linhas = series.iter().flat_map(|s| {
        let pontos = rotulos.iter().zip(itens(s, "valores"));
        pontos
            .map(|(x, y)| json!({ "x": x.para_json(), "y": y.para_json(), "s": texto(s, "nome") }))
    });
    let (marca, cor) = match texto(c, "tipo").as_str() {
        "pizza" => ("arc", Some("x")),
        "linha" => ("line", (series.len() > 1).then_some("s")),
        "area" => ("area", (series.len() > 1).then_some("s")),
        _ => ("bar", (series.len() > 1).then_some("s")),
    };
    json!({
        "data": { "values": linhas.collect::<Vec<_>>() },
        "mark": { "type": marca },
        "title": texto(c, "titulo"),
        "encoding": {
            "x": { "field": "x", "type": "nominal" },
            "y": { "field": "y", "type": "quantitative" },
            "theta": { "field": "y" },
            "color": cor.map(|c| json!({ "field": c })),
        },
    })
}

fn botao(viva: &Viva, s: &Sessao, form: Option<&Formulario>, c: &Componente) -> AnyView {
    let acoes = match c.prop("acao") {
        Some(Valor::Acoes(a)) => a.clone(),
        _ => Vec::new(),
    };
    let esperando = acoes.iter().any(|a| match a.args.first() {
        Some(Expr::Ref(linha)) => a.nome == "Run" && s.esperando(linha),
        _ => false,
    });
    let classe = if texto(c, "estilo") == "principal" {
        "btn btn-primary"
    } else {
        "btn"
    };
    let viva = viva.clone();
    let form = form.map(|f| Formulario {
        nome: f.nome.clone(),
        campos: f.campos.clone(),
    });
    let clicar = move |_| viva.clicar(form.as_ref(), &acoes);
    view! {
        <button type="button" class=classe disabled=esperando aria-busy=esperando.to_string() on:click=clicar>
            {texto(c, "rotulo")}
        </button>
    }
    .into_any()
}

fn campo(viva: &Viva, s: &Sessao, form: Option<&str>, c: &Componente) -> AnyView {
    let guardado = s.valor_do_campo(form, &texto(c, "nome"), ligacao(c));
    let valor = valor_na_tela(&guardado);
    let tentou = form.is_some_and(|f| viva.tentados.with(|t| t.contains(f)));
    let erro = tentou.then(|| falha(s, form, c)).flatten();
    let numero = texto(c, "tipo") == "numero";
    let escrever = {
        let (viva, form, c) = (viva.clone(), form.map(str::to_string), c.clone());
        move |t: String| {
            // `90,` ainda vai virar `90,5`: só é número o que se escreve de volta igual.
            let n = numero_digitado(&t).filter(|n| numero && numero_na_tela(*n) == t);
            let valor = n.map_or(Valor::Texto(t), Valor::Numero);
            viva.escrever(form.as_deref(), &c, valor);
        }
    };
    let ao_sair = {
        let (viva, form, c) = (viva.clone(), form.map(str::to_string), c.clone());
        move |ev| {
            if let Some(n) = numero_digitado(&event_target_value(&ev)).filter(|_| numero) {
                viva.escrever(form.as_deref(), &c, Valor::Numero(n));
            }
        }
    };
    let invalido = erro.is_some().to_string();
    let entrada = match (c.tipo.as_str(), texto(c, "tipo").as_str()) {
        ("Escolha", _) => {
            let opcoes = itens(c, "opcoes").iter().map(para_texto).map(|o| {
                let marcada = o == valor;
                view! { <option value=o.clone() selected=marcada>{o.clone()}</option> }
            });
            let vazia = guardado == Valor::Nulo;
            view! {
                <select class="input" aria-invalid=invalido prop:value=valor.clone() on:change=move |ev| escrever(event_target_value(&ev))>
                    {vazia.then(|| view! { <option value="" selected=true>"—"</option> })}
                    {opcoes.collect_view()}
                </select>
            }
            .into_any()
        }
        (_, "longo") => view! {
            <textarea class="input" rows="3" aria-invalid=invalido prop:value=valor on:input=move |ev| escrever(event_target_value(&ev)) />
        }
        .into_any(),
        (_, tipo) => {
            let tipo = if tipo == "data" { "date" } else { "text" };
            let teclado = if numero { "decimal" } else { "text" };
            view! {
                <input class="input" type=tipo inputmode=teclado aria-invalid=invalido prop:value=valor
                    on:input=move |ev| escrever(event_target_value(&ev)) on:change=ao_sair />
            }
            .into_any()
        }
    };
    view! {
        <label class="gen-campo">
            <span>{texto(c, "rotulo")}</span>
            {entrada}
            {erro.map(|e| view! { <small class="tela-erro" role="alert">{e}</small> })}
        </label>
    }
    .into_any()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numero_do_jeito_brasileiro() {
        let casos = [
            ("1.234,5", Some(1234.5)),
            ("1.234", Some(1234.0)),
            ("90.5", Some(90.5)),
            ("90,", Some(90.0)),
            ("-3", Some(-3.0)),
            ("doze", None),
            ("", None),
        ];
        for (t, n) in casos {
            assert_eq!(numero_digitado(t), n, "{t}");
        }
    }

    #[test]
    fn a_mensagem_do_botao_leva_o_que_foi_preenchido_e_nao_vira_comando() {
        let e = json!({
            "humanFriendlyMessage": "/nova Prepare a peça",
            "params": {},
            "formState": {"$tipo": "fatal"},
        });
        let certo = "nova Prepare a peça\n\nDados da tela: {\"$tipo\":\"fatal\"}";
        assert_eq!(mensagem_do_evento(&e), certo);
    }
}
