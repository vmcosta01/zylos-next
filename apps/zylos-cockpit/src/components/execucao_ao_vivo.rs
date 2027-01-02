//! Execução do agente ao vivo no chat (fase F3): texto, cartões de ferramenta, aprovação,
//! pergunta, gasto e botão parar.
//!
//! Lê o fluxo AG-UI de `GET /api/v1/execucoes/:id/eventos` (EventSource, que reconecta
//! sozinho com `Last-Event-ID`; se o navegador desistir, reabrimos com `?desde=`, F39.78). [`AoVivo::aplicar`] é a parte pura (testada fora do
//! navegador); [`acompanhar`] liga o EventSource; [`PainelAoVivo`] desenha.

use leptos::prelude::*;
use serde_json::Value;

/// Uma chamada de ferramenta como aparece no cartão.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cartao {
    pub id: String,
    pub nome: String,
    /// JSON dos argumentos (acumulado de `TOOL_CALL_ARGS`).
    pub argumentos: String,
    pub resultado: Option<String>,
    pub erro: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fim {
    Resposta(Option<String>),
    Erro { codigo: String, mensagem: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pergunta {
    pub texto: String,
    pub opcoes: Vec<String>,
    /// Campos de formulário; vazio = resposta livre.
    pub campos: Vec<Value>,
}

/// O cartão de um pedido tipado (F35.3), pronto para a tela.
#[derive(Debug, Clone, PartialEq)]
pub struct CartaoPedido {
    /// `perguntar`, `aprovar`, `segredo`, `login_mcp`, `tomar_controle`, `gasto` ou
    /// `acesso_computador`.
    pub tipo: String,
    /// Ícone Phosphor.
    pub icone: &'static str,
    pub titulo: String,
    pub detalhe: String,
    /// Página de login (`login_mcp`).
    pub url: Option<String>,
    /// Quanto aprovar (`gasto`): o que falta para esta volta.
    pub valor_usd: Option<f64>,
    /// Botão que segue (primeiro) e botão que recusa (segundo).
    pub opcoes: Vec<String>,
}

/// Lê o pedido que veio no evento. `None` sem pedido ou com tipo desconhecido.
pub fn cartao_do_pedido(p: &Value) -> Option<CartaoPedido> {
    let tipo = p["tipo"].as_str()?.to_string();
    let icone = match tipo.as_str() {
        "perguntar" => "ph ph-chat-circle-dots",
        "aprovar" => "ph ph-check-circle",
        "segredo" => "ph ph-key",
        "login_mcp" => "ph ph-sign-in",
        "tomar_controle" => "ph ph-hand-pointing",
        "gasto" => "ph ph-currency-dollar",
        "acesso_computador" => "ph ph-desktop",
        _ => return None,
    };
    Some(CartaoPedido {
        icone,
        titulo: s(p, "titulo"),
        detalhe: s(p, "detalhe"),
        url: p["dados"]["url"]
            .as_str()
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            .map(str::to_string),
        valor_usd: p["dados"]["falta_usd"].as_f64(),
        opcoes: p["opcoes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|o| o.as_str().map(str::to_string))
            .collect(),
        tipo,
    })
}

/// Tudo o que a tela mostra de uma execução.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AoVivo {
    pub execucao_id: String,
    pub texto: String,
    /// O raciocínio que o modelo mostrou (F37.24), dobrado na tela.
    pub raciocinio: String,
    pub ferramentas: Vec<Cartao>,
    /// Chamadas à espera de aprovação (nome e argumentos).
    /// Chamadas à espera de aprovação: nome, argumentos e o diff da edição (F25.1l).
    pub aprovacao: Option<Vec<(String, String, Option<String>)>>,
    pub pergunta: Option<Pergunta>,
    /// O pedido tipado da pausa (F35.3): `tipo`, `titulo`, `detalhe`, `dados`, `opcoes`.
    pub pedido: Option<Value>,
    pub passo: Option<String>,
    pub custo_usd: Option<f64>,
    pub fim: Option<Fim>,
    /// Plano do agente: (descrição, estado).
    pub plano: Vec<(String, String)>,
    /// Subagentes criados: (perfil, id da execução filha).
    pub subagentes: Vec<(String, String)>,
    /// Selo da execução no fim (F58.2): "verde" ou "contaminado: ...".
    pub selo: Option<String>,
    /// Tabelas e gráficos que o agente mandou desenhar (`zylos.interface`).
    pub componentes: Vec<Value>,
    /// Trechos de documento que a resposta usou (`zylos.fontes`, F22.7), sem repetição.
    pub fontes: Vec<Value>,
    /// Cartão único "esperando o provedor até HH:MM" (F34.10); some quando o modelo volta.
    pub espera: Option<String>,
    /// Quantos eventos já chegaram (para não aplicar duas vezes depois de reconectar).
    pub vistos: usize,
    /// O último TEXT_MESSAGE_START pôs o separador "\n\n" (F39.6: o descarte o tira junto).
    separou: bool,
    /// Número da mensagem que está sendo escrita e onde ela começa em `texto`, para a conversa
    /// por voz (F102) falar só o que é novo.
    pub mensagem: (usize, usize),
}

/// O texto do cartão de espera para um `zylos.esperando_provedor`.
pub fn texto_espera(v: &Value) -> String {
    let ate = s(v, "ate");
    let motivo = v["motivo"].as_str().unwrap_or_default();
    if motivo == "sem_saldo" {
        return format!(
            "Esperando saldo no provedor desde {}. Recarregue o crédito; a próxima resposta \
             do provedor limpa este aviso.",
            s(v, "desde")
        );
    }
    let por = match motivo {
        "sobrecarga" => "o provedor está sobrecarregado".to_string(),
        "cota_esgotada" => "a cota do provedor acabou".to_string(),
        "limite_de_taxa" => "o provedor pediu para ir mais devagar".to_string(),
        "rede" => "a rede falhou".to_string(),
        "" => "motivo não informado".to_string(),
        outro => format!("motivo desconhecido \"{outro}\""),
    };
    format!("Esperando o provedor até {ate}: {por}. O pedido continua sozinho.")
}

fn plano_de(v: &Value) -> Vec<(String, String)> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|i| (s(i, "descricao"), s(i, "estado")))
        .collect()
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

impl AoVivo {
    pub fn novo(execucao_id: impl Into<String>) -> Self {
        AoVivo {
            execucao_id: execucao_id.into(),
            ..Default::default()
        }
    }

    /// Aplica um evento AG-UI. `id` é o `id:` do SSE; evento repetido é ignorado.
    pub fn aplicar(&mut self, id: Option<usize>, ev: &Value) {
        if let Some(n) = id {
            if n <= self.vistos {
                return;
            }
            self.vistos = n;
        }
        let tipo = ev["type"].as_str().unwrap_or_default();
        if matches!(
            tipo,
            "TEXT_MESSAGE_START"
                | "TOOL_CALL_START"
                | "STEP_STARTED"
                | "STATE_DELTA"
                | "RUN_FINISHED"
                | "RUN_ERROR"
        ) {
            self.espera = None;
        }
        match tipo {
            "TEXT_MESSAGE_START" => {
                self.separou = !self.texto.is_empty();
                if self.separou {
                    self.texto.push_str("\n\n");
                }
                self.mensagem = (self.mensagem.0 + 1, self.texto.len());
            }
            "TEXT_MESSAGE_CONTENT" => self
                .texto
                .push_str(ev["delta"].as_str().unwrap_or_default()),
            "REASONING_MESSAGE_START" => {
                if !self.raciocinio.is_empty() {
                    self.raciocinio.push_str("\n\n");
                }
            }
            "REASONING_MESSAGE_CONTENT" => self
                .raciocinio
                .push_str(ev["delta"].as_str().unwrap_or_default()),
            "TOOL_CALL_START" => self.ferramentas.push(Cartao {
                id: s(ev, "toolCallId"),
                nome: s(ev, "toolCallName"),
                ..Default::default()
            }),
            "TOOL_CALL_ARGS" => {
                let id = s(ev, "toolCallId");
                if let Some(c) = self.ferramentas.iter_mut().find(|c| c.id == id) {
                    c.argumentos
                        .push_str(ev["delta"].as_str().unwrap_or_default());
                }
            }
            "TOOL_CALL_RESULT" => {
                let id = s(ev, "toolCallId");
                if let Some(c) = self.ferramentas.iter_mut().find(|c| c.id == id) {
                    c.resultado = Some(s(ev, "content"));
                }
            }
            "STEP_STARTED" => self.passo = Some(s(ev, "stepName")),
            "STATE_SNAPSHOT" => {
                self.custo_usd = ev["snapshot"]["gasto"]["custo_usd"]
                    .as_f64()
                    .or(self.custo_usd);
                if ev["snapshot"]["plano"].is_array() {
                    self.plano = plano_de(&ev["snapshot"]["plano"]);
                }
            }
            "STATE_DELTA" => {
                for op in ev["delta"].as_array().into_iter().flatten() {
                    if op["path"] == "/gasto" {
                        self.custo_usd = op["value"]["custo_usd"].as_f64().or(self.custo_usd);
                    }
                    if op["path"] == "/plano" {
                        self.plano = plano_de(&op["value"]);
                    }
                }
            }
            "CUSTOM" => {
                let v = &ev["value"];
                match ev["name"].as_str().unwrap_or_default() {
                    // F39.6: a resposta mostrada foi recusada; some da tela, junto com o
                    // separador que o TEXT_MESSAGE_START pôs antes dela.
                    "zylos.texto_descartado" => {
                        let n = v["caracteres"].as_u64().unwrap_or(0) as usize;
                        let fica = self.texto.chars().count().saturating_sub(n);
                        let corte = self
                            .texto
                            .char_indices()
                            .nth(fica)
                            .map_or(self.texto.len(), |(i, _)| i);
                        self.texto.truncate(corte);
                        if self.separou {
                            if let Some(sem) = self.texto.strip_suffix("\n\n") {
                                self.texto.truncate(sem.len());
                            }
                            self.separou = false;
                        }
                    }
                    "zylos.resultado_ferramenta" => {
                        let id = s(v, "toolCallId");
                        if let Some(c) = self.ferramentas.iter_mut().find(|c| c.id == id) {
                            c.erro = v["erro"].as_bool().unwrap_or(false);
                        }
                    }
                    "zylos.aprovacao_pendente" => {
                        self.pedido = v["pedido"].is_object().then(|| v["pedido"].clone());
                        self.aprovacao = Some(
                            v["chamadas"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .map(|c| {
                                    let diff = v["previas"][s(c, "id")]
                                        .as_str()
                                        .filter(|d| !d.is_empty())
                                        .map(str::to_string);
                                    (s(c, "nome"), c["argumentos"].to_string(), diff)
                                })
                                .collect(),
                        )
                    }
                    "zylos.pergunta" => {
                        self.pedido = v["pedido"].is_object().then(|| v["pedido"].clone());
                        self.pergunta = Some(Pergunta {
                            texto: s(v, "pergunta"),
                            opcoes: v["opcoes"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|o| o.as_str().map(str::to_string))
                                .collect(),
                            campos: v["campos"].as_array().cloned().unwrap_or_default(),
                        })
                    }
                    "zylos.interface" => {
                        if v["componente"].is_object() {
                            self.componentes.push(v["componente"].clone());
                        }
                    }
                    "zylos.fontes" => {
                        for f in v["fontes"].as_array().into_iter().flatten() {
                            let mesma = |g: &Value| {
                                ["documento", "secao", "pagina", "trecho"]
                                    .iter()
                                    .all(|k| g[*k] == f[*k])
                            };
                            // Trecho com marca (F89.5) já vem na lista da resposta, se foi usado.
                            if f.is_object()
                                && f["marca"].is_null()
                                && !self.fontes.iter().any(mesma)
                            {
                                self.fontes.push(f.clone());
                            }
                        }
                    }
                    "zylos.delegou" => self.subagentes.push((s(v, "perfil"), s(v, "execucaoId"))),
                    "zylos.esperando_provedor" => self.espera = Some(texto_espera(v)),
                    // Um subagente parou esperando a pessoa (B7): o pedido aparece aqui, e
                    // decidir/responder nesta execução chega a ele.
                    "zylos.subagente_aguardando" => {
                        let pendentes = v["pendentes"].as_array().cloned().unwrap_or_default();
                        let pergunta = pendentes.iter().find(|c| c["nome"] == "humano.perguntar");
                        match (s(v, "estado").as_str(), pergunta) {
                            ("aguardando_resposta", Some(c)) => {
                                let a = &c["argumentos"];
                                self.pergunta = Some(Pergunta {
                                    texto: format!("({}) {}", s(v, "bot"), s(a, "pergunta")),
                                    opcoes: a["opcoes"]
                                        .as_array()
                                        .into_iter()
                                        .flatten()
                                        .filter_map(|o| o.as_str().map(str::to_string))
                                        .collect(),
                                    campos: a["campos"].as_array().cloned().unwrap_or_default(),
                                })
                            }
                            _ => {
                                let bot = s(v, "bot");
                                self.aprovacao = Some(
                                    pendentes
                                        .iter()
                                        .map(|c| {
                                            (
                                                format!("{bot}: {}", s(c, "nome")),
                                                c["argumentos"].to_string(),
                                                None,
                                            )
                                        })
                                        .collect(),
                                )
                            }
                        }
                    }
                    "zylos.subagente_retomou" => {
                        self.aprovacao = None;
                        self.pergunta = None;
                    }
                    "zylos.decidido" => {
                        self.aprovacao = None;
                        self.pergunta = None;
                        self.pedido = None;
                    }
                    _ => {}
                }
            }
            "RUN_FINISHED" => {
                self.aprovacao = None;
                self.pergunta = None;
                self.pedido = None;
                self.selo = ev["result"]["selo"].as_str().map(str::to_string);
                self.fim = Some(Fim::Resposta(
                    ev["result"]["resposta"].as_str().map(str::to_string),
                ));
            }
            "RUN_ERROR" => {
                self.aprovacao = None;
                self.pergunta = None;
                self.pedido = None;
                self.fim = Some(Fim::Erro {
                    codigo: s(ev, "code"),
                    mensagem: s(ev, "message"),
                });
            }
            _ => {}
        }
    }

    /// O texto final para guardar na conversa.
    pub fn texto_final(&self) -> String {
        let mut t = match &self.fim {
            Some(Fim::Resposta(Some(r))) if !r.trim().is_empty() => r.clone(),
            Some(Fim::Erro { mensagem, codigo }) => {
                if codigo == "cancelada" {
                    crate::t!("Execução parada.", "Run stopped.").to_string()
                } else {
                    crate::tf!(
                        "A execução falhou: {mensagem}",
                        "The run failed: {mensagem}"
                    )
                }
            }
            _ => self.texto.clone(),
        };
        // F58.2: o selo contaminado fica guardado na conversa; o verde não enche cada resposta.
        if let Some(selo) = self.selo.as_deref().filter(|s| *s != "verde") {
            t = format!("{t}\n\n{}", crate::tf!("⚠ Selo: {selo}", "⚠ Seal: {selo}"));
        }
        if self.fontes.is_empty() || matches!(self.fim, Some(Fim::Erro { .. })) {
            return t;
        }
        // As fontes ficam na conversa guardada, depois que o painel ao vivo some.
        let lista: Vec<String> = self
            .fontes
            .iter()
            .enumerate()
            .map(|(i, f)| format!("[{}] {}", i + 1, super::documentos_panel::citacao(f)))
            .collect();
        format!("{t}\n\nFontes:\n{}", lista.join("\n"))
    }
}

/// JSON compacto em várias linhas, para ler no cartão.
pub fn bonito(json: &str) -> String {
    let texto = serde_json::from_str::<Value>(json)
        .ok()
        .and_then(|v| serde_json::to_string_pretty(&v).ok());
    a_mostra(texto.as_deref().unwrap_or(json))
}

/// O texto com os caracteres que escondem ou trocam a ordem das letras à vista, como `\u202e`
/// (F58.5). Os argumentos já vêm assim do gateway, mas ler o JSON desfaz a marca. A lista é a de
/// `zylos_egress::tela`, que não cabe no WASM.
pub fn a_mostra(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    let mut anterior = None;
    for c in texto.chars() {
        let escondido = match c {
            // Depois de emoji ou de escrita que os usa (persa, hindi), são legítimos.
            '\u{200C}' | '\u{200D}' => anterior.is_none_or(|a| a < '\u{0590}'),
            '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{180E}'
            | '\u{200B}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E0FFF}' => true,
            _ => false,
        };
        if escondido {
            out.extend(c.escape_unicode().filter(|c| !matches!(c, '{' | '}')));
        } else {
            out.push(c);
        }
        anterior = Some(c);
    }
    out
}

/// F39.78: espera antes de reabrir o fluxo que o navegador largou (1 s, 2 s, 4 s, 8 s, 16 s,
/// depois 30 s).
pub fn atraso_reconexao_ms(tentativa: u32) -> u32 {
    if tentativa >= 5 {
        30_000
    } else {
        1_000 << tentativa
    }
}

/// Caminho do fluxo da execução, continuando depois do evento `desde` (0 = do começo).
pub fn caminho_eventos(id_codificado: &str, desde: usize) -> String {
    if desde > 0 {
        format!("/api/v1/execucoes/{id_codificado}/eventos?desde={desde}")
    } else {
        format!("/api/v1/execucoes/{id_codificado}/eventos")
    }
}

#[cfg(target_arch = "wasm32")]
mod navegador {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;

    /// Abre o EventSource continuando do último evento visto. O navegador reconecta sozinho
    /// quando a conexão cai, mas desiste (CLOSED) se a reconexão volta com erro, como no
    /// gateway reiniciando: aí reabrimos com espera crescente (F39.78).
    fn abrir(
        estado: RwSignal<Option<AoVivo>>,
        ao_terminar: Rc<dyn Fn(AoVivo)>,
        terminou: Rc<Cell<bool>>,
        tentativa: Rc<Cell<u32>>,
    ) -> Result<(), String> {
        let (id, desde) = estado
            .try_get_untracked()
            .flatten()
            .map(|e| (e.execucao_id, e.vistos))
            .ok_or("sem execução")?;
        let base = crate::gateway_config::gateway_base().ok_or("gateway não configurado")?;
        let caminho = caminho_eventos(&crate::auth::url_encode(&id), desde);
        let url = crate::auth::authed_url(&crate::gateway_config::join_url(&base, &caminho));
        let es = web_sys::EventSource::new(&url).map_err(|e| format!("{e:?}"))?;

        let (es2, t2, fim2, tent2) = (
            es.clone(),
            terminou.clone(),
            ao_terminar.clone(),
            tentativa.clone(),
        );
        let on_message = Closure::wrap(Box::new(move |ev: web_sys::MessageEvent| {
            tent2.set(0);
            // A pessoa saiu da tela: a resposta é retomada quando ela voltar.
            if estado.is_disposed() {
                es2.close();
                return;
            }
            let Some(dados) = ev.data().as_string() else {
                return;
            };
            let Ok(v) = serde_json::from_str::<Value>(&dados) else {
                return;
            };
            let n = ev.last_event_id().parse::<usize>().ok();
            estado.update(|e| {
                if let Some(e) = e.as_mut() {
                    e.aplicar(n, &v);
                }
            });
            let atual = estado.get_untracked();
            if let Some(e) = atual.filter(|e| e.fim.is_some()) {
                if !t2.replace(true) {
                    es2.close();
                    fim2(e);
                }
            }
        }) as Box<dyn FnMut(web_sys::MessageEvent)>);
        es.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();

        let es3 = es.clone();
        let on_error = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
            if es3.ready_state() != web_sys::EventSource::CLOSED || terminou.get() {
                return;
            }
            // Painel fechado ou outra execução na tela: não reabre (vale também na hora do
            // timer, porque a tela pode mudar durante a espera).
            let id = id.clone();
            let mesma = move || {
                estado
                    .try_get_untracked()
                    .flatten()
                    .is_some_and(|e| e.execucao_id == id && e.fim.is_none())
            };
            if !mesma() {
                return;
            }
            let t = tentativa.get();
            tentativa.set(t.saturating_add(1));
            let (fim3, t3, tent3) = (ao_terminar.clone(), terminou.clone(), tentativa.clone());
            gloo_timers::callback::Timeout::new(atraso_reconexao_ms(t), move || {
                if !t3.get() && mesma() {
                    let _ = abrir(estado, fim3, t3, tent3);
                }
            })
            .forget();
        }) as Box<dyn FnMut(web_sys::Event)>);
        es.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();
        Ok(())
    }

    /// Abre o EventSource da execução e aplica cada evento em `estado`. Fecha no fim e chama
    /// `ao_terminar` uma vez.
    pub fn acompanhar(
        estado: RwSignal<Option<AoVivo>>,
        ao_terminar: impl Fn(AoVivo) + 'static,
    ) -> Result<(), String> {
        abrir(
            estado,
            Rc::new(ao_terminar),
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
        )
    }
}

#[cfg(target_arch = "wasm32")]
pub use navegador::acompanhar;

/// Sem navegador (testes nativos): não faz nada.
#[cfg(not(target_arch = "wasm32"))]
pub fn acompanhar(
    _estado: RwSignal<Option<AoVivo>>,
    _ao_terminar: impl Fn(AoVivo) + 'static,
) -> Result<(), String> {
    Err("só no navegador".into())
}

pub(crate) async fn acao(id: &str, acao: &str, corpo: Value) -> Result<(), String> {
    let caminho = format!("/api/v1/execucoes/{}/{acao}", crate::auth::url_encode(id));
    crate::gateway_http::post_json::<Value, Value>(&caminho, &corpo)
        .await
        .map(|_| ())
}

/// Barra, cartões, aprovação e pergunta da execução em andamento.
/// O raciocínio do modelo, fechado por padrão (como no app do Claude): abre com um clique.
#[component]
pub fn RaciocinioDobrado(texto: String) -> impl IntoView {
    view! {
        <details class="reasoning-card">
            <summary>
                <i class="ph ph-brain" aria-hidden="true"></i>
                " " {crate::t!("Raciocínio do modelo", "Model reasoning")}
            </summary>
            <div class="reasoning-text">{texto}</div>
        </details>
    }
}

#[component]
pub fn PainelAoVivo(
    estado: RwSignal<Option<AoVivo>>,
    /// Onde a conversa guarda as telas vivas (F85.8). Sem isso, a resposta sai como texto.
    #[prop(optional, into)]
    telas: Option<Signal<super::telas_do_chat::Lugar>>,
) -> impl IntoView {
    let resposta = RwSignal::new(String::new());
    let segredo = RwSignal::new(String::new());
    let valor = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let mandar = move |nome: &'static str, corpo: Value| {
        let Some(id) = estado.get_untracked().map(|e| e.execucao_id) else {
            return;
        };
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = acao(&id, nome, corpo).await {
                falha.set(Some(e));
            }
        });
    };
    move || {
        let Some(e) = estado.get() else {
            return ().into_any();
        };
        let cartoes = e
            .ferramentas
            .iter()
            .map(|c| {
                let status = match (&c.resultado, c.erro) {
                    (None, _) => "rodando",
                    (Some(_), true) => "erro",
                    (Some(_), false) => "ok",
                };
                let args = bonito(&c.argumentos);
                let resultado = c.resultado.clone();
                view! {
                    <details class={format!("tool-card tool-{status}")}>
                        <summary>
                            <i class="ph ph-wrench" aria-hidden="true"></i>
                            " " <code>{c.nome.clone()}</code> " · " {status}
                        </summary>
                        <pre class="tool-args">{args}</pre>
                        {resultado.map(|r| view! { <pre class="tool-result">{r}</pre> })}
                    </details>
                }
            })
            .collect_view();
        // F35.3: pedido tipado. Segredo, login, controle e gasto têm cartão próprio; aprovar e
        // acesso ao computador usam o cartão de aprovação com o título do pedido.
        let tipado = e.pedido.as_ref().and_then(cartao_do_pedido);
        let proprio = tipado.clone().filter(|c| {
            matches!(
                c.tipo.as_str(),
                "segredo" | "login_mcp" | "tomar_controle" | "gasto"
            )
        });
        let cabecalho = tipado
            .filter(|c| matches!(c.tipo.as_str(), "aprovar" | "acesso_computador"))
            .map(|c| (c.icone, c.titulo, c.detalhe));
        let cartao_proprio = proprio.clone().map(|c| {
            let topo = view! {
                <p><i class=c.icone aria-hidden="true"></i> " " <strong>{c.titulo.clone()}</strong></p>
                {(!c.detalhe.is_empty()).then(|| view! { <p class="pedido-detalhe">{c.detalhe.clone()}</p> })}
            };
            let sim = c.opcoes.first().cloned().unwrap_or_else(|| "Continuar".into());
            let nao = c.opcoes.get(1).cloned().unwrap_or_else(|| "Recusar".into());
            let corpo = match c.tipo.as_str() {
                "gasto" => {
                    if valor.get_untracked().is_empty() {
                        valor.set(format!("{:.2}", c.valor_usd.unwrap_or(0.0).max(0.01)));
                    }
                    view! {
                        <label class="pedido-campo">{crate::t!("Valor a aprovar (US$)", "Amount to approve (US$)")}
                            <input class="input" type="number" step="0.01" min="0" prop:value=move || valor.get()
                                on:input=move |ev| valor.set(event_target_value(&ev)) />
                        </label>
                        <div class="approval-actions">
                            <button class="btn btn-primary" on:click=move |_| {
                                let v: f64 = valor.get_untracked().replace(',', ".").trim().parse().unwrap_or(0.0);
                                if v > 0.0 {
                                    valor.set(String::new());
                                    mandar("decidir", serde_json::json!({"aprovar": true, "valor_usd": v}));
                                }
                            }>{crate::t!("Aprovar este valor", "Approve this amount")}</button>
                            <button class="btn" on:click=move |_| mandar("decidir", serde_json::json!({"aprovar": false, "motivo": "gasto negado no cockpit"}))>{crate::t!("Negar", "Deny")}</button>
                        </div>
                    }
                    .into_any()
                }
                "segredo" => view! {
                    <p class="pedido-aviso">{crate::t!("O valor vai direto para o cofre do zylos. O bot nunca vê o segredo.", "The value goes straight to the zylos vault. The bot never sees it.")}</p>
                    <div class="chat-input-wrapper">
                        <input class="input" type="password" autocomplete="off" aria-label={crate::t!("Segredo", "Secret")}
                            prop:value=move || segredo.get() on:input=move |ev| segredo.set(event_target_value(&ev)) />
                        <button class="btn btn-primary" on:click=move |_| {
                            let v = segredo.get_untracked();
                            if !v.trim().is_empty() {
                                segredo.set(String::new());
                                mandar("responder", serde_json::json!({"resposta": v}));
                            }
                        }>{crate::t!("Guardar no cofre", "Save to vault")}</button>
                        <button class="btn" on:click=move |_| mandar("decidir", serde_json::json!({"aprovar": false, "motivo": "a pessoa não forneceu o segredo"}))>{crate::t!("Não tenho", "I don't have it")}</button>
                    </div>
                }
                .into_any(),
                // Login e tomar o controle: os dois botões respondem com o texto da opção.
                _ => {
                    let (s1, s2) = (sim.clone(), nao.clone());
                    view! {
                        {c.url.clone().map(|u| view! { <p><a class="btn" href=u target="_blank" rel="noopener noreferrer">{crate::t!("Abrir a página de login", "Open the login page")}</a></p> })}
                        <div class="approval-actions">
                            <button class="btn btn-primary" on:click=move |_| mandar("responder", serde_json::json!({"resposta": s1.clone()}))>{sim}</button>
                            <button class="btn" on:click=move |_| mandar("responder", serde_json::json!({"resposta": s2.clone()}))>{nao}</button>
                        </div>
                    }
                    .into_any()
                }
            };
            view! {
                <div class={format!("approval-card pedido pedido-{}", c.tipo)} role="alert">
                    {topo}
                    {corpo}
                </div>
            }
        });
        let id_execucao = e.execucao_id.clone();
        let aprovacao = e.aprovacao.clone().filter(|_| proprio.is_none()).map(|chamadas| {
            let lista = chamadas
                .into_iter()
                .map(|(nome, args, diff)| match diff {
                    Some(diff) => view! { <li><code>{nome}</code><crate::components::visao_diff::VisaoDiff diff=diff /></li> }.into_any(),
                    None => view! { <li><code>{nome}</code><pre>{bonito(&args)}</pre></li> }.into_any(),
                })
                .collect_view();
            let topo = match cabecalho.clone() {
                Some((icone, titulo, detalhe)) => view! {
                    <p><i class=icone aria-hidden="true"></i> " " <strong>{titulo}</strong></p>
                    <p class="pedido-detalhe">{detalhe}</p>
                }
                .into_any(),
                None => view! {
                    <p><strong>{crate::t!("O agente quer fazer isto:", "The agent wants to do this:")}</strong></p>
                }
                .into_any(),
            };
            view! {
                <div class="approval-card" role="alert">
                    {topo}
                    <ul>{lista}</ul>
                    <div class="approval-actions">
                        <button class="btn btn-primary" on:click=move |_| mandar("decidir", serde_json::json!({"aprovar": true}))>{crate::t!("Aprovar", "Approve")}</button>
                        <button class="btn" on:click=move |_| mandar("decidir", serde_json::json!({"aprovar": false, "motivo": "recusado no cockpit"}))>{crate::t!("Recusar", "Reject")}</button>
                    </div>
                    // F37.4: com a execução parada, dá para trocar o modo antes de decidir.
                    <details class="trocar-modo">
                        <summary>{crate::t!("Trocar o modo de permissão", "Change the permission mode")}</summary>
                        <crate::components::seletor_modo::TrocarModoExecucao id=id_execucao modo_atual=None />
                    </details>
                </div>
            }
        });
        let componentes = e
            .componentes
            .iter()
            .cloned()
            .map(|c| view! { <crate::components::interface_gerada::ComponenteGerado componente=c /> })
            .collect_view();
        let pergunta = e.pergunta.clone().filter(|_| proprio.is_none()).map(|p| {
            if !p.campos.is_empty() {
                let enviar = Callback::new(move |r: String| mandar("responder", serde_json::json!({"resposta": r})));
                return view! {
                    <div class="approval-card" role="alert">
                        <p><strong>{crate::t!("O agente pede: ", "The agent asks: ")}</strong>{p.texto}</p>
                        <crate::components::interface_gerada::FormularioGerado campos=p.campos ao_enviar=enviar />
                    </div>
                }
                .into_any();
            }
            let opcoes = p
                .opcoes
                .into_iter()
                .map(|o| {
                    let o2 = o.clone();
                    view! { <button class="btn" on:click=move |_| mandar("responder", serde_json::json!({"resposta": o2.clone()}))>{o}</button> }
                })
                .collect_view();
            view! {
                <div class="approval-card" role="alert">
                    <p><strong>{crate::t!("O agente pergunta: ", "The agent asks: ")}</strong>{p.texto}</p>
                    <div class="approval-actions">{opcoes}</div>
                    <div class="chat-input-wrapper">
                        <input class="input" aria-label={crate::t!("Sua resposta", "Your answer")} prop:value=move || resposta.get()
                            on:input=move |ev| resposta.set(event_target_value(&ev)) />
                        <button class="btn btn-primary" on:click=move |_| {
                            let r = resposta.get_untracked();
                            if !r.trim().is_empty() {
                                resposta.set(String::new());
                                mandar("responder", serde_json::json!({"resposta": r}));
                            }
                        }>{crate::t!("Responder", "Answer")}</button>
                    </div>
                </div>
            }
            .into_any()
        });
        let plano = (!e.plano.is_empty()).then(|| {
            let itens = e
                .plano
                .iter()
                .map(|(d, est)| {
                    let marca = match est.as_str() {
                        "feito" => "ph ph-check-square",
                        "fazendo" => "ph ph-arrow-right",
                        "cancelado" => "ph ph-x",
                        _ => "ph ph-square",
                    };
                    view! { <li class={format!("plan-{est}")}><i class=marca aria-hidden="true"></i> " " {d.clone()}</li> }
                })
                .collect_view();
            view! { <ul class="agent-plan" aria-label={crate::t!("Plano do agente", "Agent's plan")}>{itens}</ul> }
        });
        let subagentes = (!e.subagentes.is_empty()).then(|| {
            let l = e
                .subagentes
                .iter()
                .map(|(p, id)| view! { <li><i class="ph ph-tree-structure" aria-hidden="true"></i> " " <strong>{p.clone()}</strong> " " <code>{id.chars().take(8).collect::<String>()}</code></li> })
                .collect_view();
            view! { <ul class="agent-subagents" aria-label={crate::t!("Subagentes", "Subagents")}>{l}</ul> }
        });
        let fontes = (!e.fontes.is_empty()).then(|| {
            let itens = e
                .fontes
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let onde = super::documentos_panel::citacao(f);
                    let trecho = f["trecho"].as_str().unwrap_or_default().to_string();
                    view! {
                        <li>
                            <details class="source-item">
                                <summary>{format!("[{}] ", i + 1)}<i class="ph ph-file-text" aria-hidden="true"></i> " " {onde}</summary>
                                <blockquote class="source-excerpt">{trecho}</blockquote>
                            </details>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <div class="agent-sources" aria-label={crate::t!("Fontes da resposta", "Answer sources")}>
                    <p><strong>{crate::t!("Fontes", "Sources")}</strong></p>
                    <ol>{itens}</ol>
                </div>
            }
        });
        let custo = e
            .custo_usd
            .map(|c| format!(" · US$ {c:.4}"))
            .unwrap_or_default();
        let rodando = e.fim.is_none();
        view! {
            <div class="live-run">
                <div class="live-run-bar">
                    <span>{e.passo.clone().unwrap_or_else(|| "começando".into())}{custo}</span>
                    {e.selo.clone().map(|s| {
                        let rotulo = if s == "verde" {
                            crate::t!("selo verde", "green seal")
                        } else {
                            crate::t!("contaminado", "contaminated")
                        };
                        view! { <span class="badge" title=s>{rotulo}</span> }
                    })}
                    {rodando.then(|| view! {
                        <button class="btn btn-sm" on:click=move |_| mandar("cancelar", serde_json::json!({}))>{crate::t!("Parar", "Stop")}</button>
                    })}
                </div>
                {(!e.raciocinio.is_empty()).then(|| view! { <RaciocinioDobrado texto=e.raciocinio.clone() /> })}
                {e.espera.clone().map(|t| view! { <p class="status-card" role="status"><i class="ph ph-clock-counter-clockwise" aria-hidden="true"></i> " " {t}</p> })}
                {(!e.texto.is_empty()).then(|| {
                    let texto = super::origens_resposta::sem_marcas(&e.texto);
                    let corpo = match telas {
                        Some(l) => super::telas_do_chat::partes_da_resposta(&texto, false, &l.get_untracked(), |t| t.to_string().into_any()),
                        None => texto.into_any(),
                    };
                    view! { <div class="message agent"><div class="message-bubble">{corpo}</div></div> }
                })}
                {fontes}
                {plano}
                {subagentes}
                {cartoes}
                {componentes}
                {cartao_proprio}
                {aprovacao}
                {pergunta}
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            </div>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motivo_da_espera_desconhecido_aparece_cru() {
        let t = |m: Value| texto_espera(&serde_json::json!({"ate": "10:00", "motivo": m}));
        assert!(t("sobrecarga".into()).contains("sobrecarregado"));
        assert!(t("rede".into()).contains("a rede falhou"));
        assert!(t("manutencao".into()).contains("motivo desconhecido \"manutencao\""));
        assert!(t(Value::Null).contains("motivo não informado"));
    }

    #[test]
    fn reconexao_espera_cada_vez_mais_ate_30_s() {
        let v: Vec<u32> = (0..8).map(atraso_reconexao_ms).collect();
        assert_eq!(
            v,
            [1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000, 30_000]
        );
        assert_eq!(atraso_reconexao_ms(u32::MAX), 30_000);
    }

    #[test]
    fn reconexao_continua_do_ultimo_evento() {
        assert_eq!(
            caminho_eventos("a%2Fb", 0),
            "/api/v1/execucoes/a%2Fb/eventos"
        );
        assert_eq!(
            caminho_eventos("x", 42),
            "/api/v1/execucoes/x/eventos?desde=42"
        );
    }
    use serde_json::json;

    #[test]
    fn descarta_resposta_recusada() {
        let mut e = AoVivo::novo("x");
        let longo: String = "é".repeat(200);
        let evs = [
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m1"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "x"}),
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m2"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m2", "delta": longo}),
            json!({"type": "CUSTOM", "name": "zylos.texto_descartado", "value": {"messageId": "m2", "caracteres": 200, "motivo": "juiz"}}),
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m3"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m3", "delta": "boa"}),
        ];
        for (i, v) in evs.iter().enumerate() {
            e.aplicar(Some(i + 1), v);
        }
        assert_eq!(e.texto, "x\n\nboa");
    }

    #[test]
    fn descarte_nao_come_paragrafo_do_modelo() {
        let mut e = AoVivo::novo("x");
        e.aplicar(
            None,
            &json!({"type": "TEXT_MESSAGE_START", "messageId": "m1"}),
        );
        e.aplicar(
            None,
            &json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "lista:\n\nruim"}),
        );
        e.aplicar(None, &json!({"type": "CUSTOM", "name": "zylos.texto_descartado", "value": {"caracteres": 4}}));
        assert_eq!(e.texto, "lista:\n\n");
    }

    #[test]
    fn descarta_sem_texto_anterior() {
        let mut e = AoVivo::novo("x");
        let evs = [
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m1"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "ruim"}),
            json!({"type": "CUSTOM", "name": "zylos.texto_descartado", "value": {"messageId": "m1", "caracteres": 99, "motivo": "formato"}}),
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m2"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m2", "delta": "boa"}),
        ];
        for (i, v) in evs.iter().enumerate() {
            e.aplicar(Some(i + 1), v);
        }
        assert_eq!(e.texto, "boa");
    }

    #[test]
    fn cartao_de_sem_saldo_mostra_desde_quando() {
        let v = json!({"segundos": 0, "ate": "", "motivo": "sem_saldo", "desde": "09:30"});
        let t = texto_espera(&v);
        assert!(
            t.starts_with("Esperando saldo no provedor desde 09:30"),
            "{t}"
        );
        let v = json!({"segundos": 60, "ate": "10:00", "motivo": "limite_de_taxa"});
        assert!(!texto_espera(&v).contains("saldo"));
    }

    #[test]
    fn cartao_de_espera_e_um_so_e_some_quando_volta() {
        let mut e = AoVivo::novo("x");
        let espera = |ate: &str| json!({"type": "CUSTOM", "name": "zylos.esperando_provedor", "value": {"segundos": 60, "ate": ate, "motivo": "cota_esgotada"}});
        e.aplicar(None, &espera("10:00"));
        e.aplicar(None, &espera("10:05"));
        let t = e.espera.clone().unwrap();
        assert!(t.contains("10:05") && t.contains("cota"), "{t}");
        assert!(!t.contains("10:00"), "um cartão só, trocado a cada aviso");
        e.aplicar(
            None,
            &json!({"type": "TEXT_MESSAGE_START", "messageId": "m"}),
        );
        assert!(e.espera.is_none());
    }

    #[test]
    fn aplica_o_fluxo() {
        let mut e = AoVivo::novo("x");
        let evs = [
            json!({"type": "RUN_STARTED", "runId": "x"}),
            json!({"type": "STEP_STARTED", "stepName": "passo 1"}),
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m1"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "vou ver"}),
            json!({"type": "TOOL_CALL_START", "toolCallId": "c1", "toolCallName": "web.ler"}),
            json!({"type": "TOOL_CALL_ARGS", "toolCallId": "c1", "delta": "{\"url\":\"https://a\"}"}),
            json!({"type": "TOOL_CALL_RESULT", "toolCallId": "c1", "content": "página"}),
            json!({"type": "CUSTOM", "name": "zylos.resultado_ferramenta", "value": {"toolCallId": "c1", "erro": true}}),
            json!({"type": "STATE_DELTA", "delta": [{"op": "replace", "path": "/gasto", "value": {"custo_usd": 0.01}}]}),
            json!({"type": "CUSTOM", "name": "zylos.aprovacao_pendente", "value": {"chamadas": [{"nome": "integracoes.slack.enviar", "argumentos": {"destino": "C1"}}]}}),
        ];
        for (i, v) in evs.iter().enumerate() {
            e.aplicar(Some(i + 1), v);
        }
        // Repetido depois de reconectar: ignorado.
        e.aplicar(Some(4), &evs[3]);
        assert_eq!(e.texto, "vou ver");
        assert_eq!(e.passo.as_deref(), Some("passo 1"));
        assert_eq!(e.ferramentas[0].nome, "web.ler");
        assert!(e.ferramentas[0].erro);
        assert_eq!(e.ferramentas[0].resultado.as_deref(), Some("página"));
        assert_eq!(e.custo_usd, Some(0.01));
        assert_eq!(
            e.aprovacao.as_ref().unwrap()[0].0,
            "integracoes.slack.enviar"
        );
        e.aplicar(
            Some(11),
            &json!({"type": "CUSTOM", "name": "zylos.decidido", "value": {"aprovado": true}}),
        );
        e.aplicar(
            None,
            &json!({"type": "STATE_DELTA", "delta": [{"op": "replace", "path": "/plano", "value": [{"id": "1", "descricao": "pesquisar", "estado": "fazendo"}]}]}),
        );
        e.aplicar(
            None,
            &json!({"type": "CUSTOM", "name": "zylos.delegou", "value": {"perfil": "pesquisador", "execucaoId": "f1"}}),
        );
        assert_eq!(
            e.plano,
            vec![("pesquisar".to_string(), "fazendo".to_string())]
        );
        assert_eq!(e.subagentes[0].0, "pesquisador");
        assert!(e.aprovacao.is_none());
        e.aplicar(
            Some(12),
            &json!({"type": "RUN_FINISHED", "result": {"resposta": "pronto"}}),
        );
        assert_eq!(e.texto_final(), "pronto");
    }

    #[test]
    fn os_sete_tipos_de_pedido_viram_cartao() {
        let tipos = [
            "perguntar",
            "aprovar",
            "segredo",
            "login_mcp",
            "tomar_controle",
            "gasto",
            "acesso_computador",
        ];
        let mut icones = std::collections::HashSet::new();
        for t in tipos {
            let c = cartao_do_pedido(&json!({"tipo": t, "titulo": "T", "detalhe": "D"})).unwrap();
            assert_eq!(c.tipo, t);
            assert_eq!(c.titulo, "T");
            icones.insert(c.icone);
        }
        assert_eq!(icones.len(), 7, "cada tipo tem ícone próprio");
        assert!(cartao_do_pedido(&json!({"tipo": "outro"})).is_none());
        // Login só abre http(s); gasto traz o valor que falta.
        let l = cartao_do_pedido(
            &json!({"tipo": "login_mcp", "dados": {"url": "javascript:alert(1)"}}),
        )
        .unwrap();
        assert!(l.url.is_none());
        let g = cartao_do_pedido(&json!({"tipo": "gasto", "dados": {"falta_usd": 0.05}, "opcoes": ["Aprovar US$ 0,05", "Negar"]})).unwrap();
        assert_eq!(g.valor_usd, Some(0.05));
        assert_eq!(g.opcoes.len(), 2);
        // O pedido chega no evento e some com a decisão.
        let mut e = AoVivo::novo("x");
        e.aplicar(
            None,
            &json!({"type": "CUSTOM", "name": "zylos.pergunta", "value": {"pergunta": "?", "pedido": {"tipo": "segredo", "titulo": "Segredo"}}}),
        );
        assert_eq!(e.pedido.as_ref().unwrap()["tipo"], "segredo");
        e.aplicar(
            None,
            &json!({"type": "CUSTOM", "name": "zylos.decidido", "value": {"aprovado": true}}),
        );
        assert!(e.pedido.is_none());
    }

    #[test]
    fn pedido_do_subagente_aparece_na_mae() {
        let mut e = AoVivo::novo("x");
        e.aplicar(
            Some(1),
            &json!({"type": "CUSTOM", "name": "zylos.subagente_aguardando", "value": {
                "execucaoId": "f1", "bot": "revisor", "estado": "aguardando_aprovacao",
                "pendentes": [{"id": "c1", "nome": "arquivos.escrever", "argumentos": {"caminho": "a.txt"}}]
            }}),
        );
        let a = e.aprovacao.clone().unwrap();
        assert_eq!(a[0].0, "revisor: arquivos.escrever");
        assert!(a[0].1.contains("a.txt"));
        e.aplicar(
            Some(2),
            &json!({"type": "CUSTOM", "name": "zylos.subagente_retomou", "value": {"execucaoId": "f1"}}),
        );
        assert!(e.aprovacao.is_none());
    }

    #[test]
    fn raciocinio_fica_separado_do_texto() {
        let mut e = AoVivo::novo("x");
        for ev in [
            json!({"type": "REASONING_START", "messageId": "r1"}),
            json!({"type": "REASONING_MESSAGE_START", "messageId": "r1"}),
            json!({"type": "REASONING_MESSAGE_CONTENT", "messageId": "r1", "delta": "somo"}),
            json!({"type": "REASONING_MESSAGE_START", "messageId": "r2"}),
            json!({"type": "REASONING_MESSAGE_CONTENT", "messageId": "r2", "delta": "confiro"}),
            json!({"type": "TEXT_MESSAGE_START", "messageId": "m1"}),
            json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m1", "delta": "4"}),
        ] {
            e.aplicar(None, &ev);
        }
        assert_eq!(e.raciocinio, "somo\n\nconfiro");
        assert_eq!(e.texto, "4");
    }

    #[test]
    fn erro_e_cancelamento() {
        let mut e = AoVivo::novo("x");
        e.aplicar(
            None,
            &json!({"type": "RUN_ERROR", "code": "cancelada", "message": "Cancelada"}),
        );
        assert_eq!(e.texto_final(), "Execução parada.");
        let mut e = AoVivo::novo("x");
        e.aplicar(
            None,
            &json!({"type": "RUN_ERROR", "code": "limite_passos", "message": "chegou ao limite"}),
        );
        assert_eq!(e.texto_final(), "A execução falhou: chegou ao limite");
        assert_eq!(bonito("{\"a\":1}"), "{\n  \"a\": 1\n}");
        assert_eq!(
            a_mostra("rel\u{200D}a 👩\u{200D}💻"),
            "rel\\u200da 👩\u{200D}💻"
        );
        assert_eq!(
            bonito(r#"["rela\u202etxt.exe"]"#),
            "[\n  \"rela\\u202etxt.exe\"\n]"
        );
    }

    #[test]
    fn selo_contaminado_fica_na_resposta_e_o_verde_nao() {
        let mut e = AoVivo::novo("x");
        e.aplicar(None, &json!({"type": "RUN_FINISHED", "result": {"resposta": "pronto", "selo": "contaminado: sem sandbox", "selo_verde": false}}));
        assert!(
            e.texto_final().ends_with("Selo: contaminado: sem sandbox"),
            "{}",
            e.texto_final()
        );
        let mut e = AoVivo::novo("x");
        e.aplicar(None, &json!({"type": "RUN_FINISHED", "result": {"resposta": "pronto", "selo": "verde", "selo_verde": true}}));
        assert_eq!(e.selo.as_deref(), Some("verde"));
        assert_eq!(e.texto_final(), "pronto");
    }

    #[test]
    fn fontes_aparecem_sem_repetir_e_ficam_na_resposta() {
        let mut e = AoVivo::novo("x");
        let f = json!({"documento": "manual.pdf", "secao": "Garantia", "pagina": 3, "trecho": "Dois anos."});
        for _ in 0..2 {
            e.aplicar(None, &json!({"type": "CUSTOM", "name": "zylos.fontes", "value": {"toolCallId": "c1", "fontes": [f.clone()]}}));
        }
        e.aplicar(None, &json!({"type": "RUN_FINISHED", "result": {"resposta": "A garantia é de dois anos [1]."}}));
        assert_eq!(e.fontes.len(), 1);
        assert_eq!(
            e.texto_final(),
            "A garantia é de dois anos [1].\n\nFontes:\n[1] manual.pdf › Garantia · p. 3"
        );
        // Falha não ganha lista de fontes.
        let mut e2 = e.clone();
        e2.fim = Some(Fim::Erro {
            codigo: "x".into(),
            mensagem: "caiu".into(),
        });
        assert_eq!(e2.texto_final(), "A execução falhou: caiu");
    }
}
