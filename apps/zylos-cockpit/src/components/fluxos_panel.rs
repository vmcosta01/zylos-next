//! Editor visual de fluxos (fase F8): blocos arrastáveis, ligações entre portas, painel de
//! propriedades, versões, execução com o estado de cada bloco ao vivo, importar e exportar.
//!
//! Fala com `/api/v1/fluxos`. [`Rascunho`] é a parte pura (testada fora do navegador).

use std::collections::HashMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// Largura e altura de um bloco no desenho.
pub const LARGURA: f64 = 168.0;
pub const ALTURA: f64 = 56.0;

/// Os tipos de bloco, com o nome que aparece no botão.
pub const TIPOS: [(&str, &str); 10] = [
    ("entrada", "Entrada"),
    ("agente", "Agente"),
    ("ferramenta", "Ferramenta"),
    ("condicao", "Condição"),
    ("laco", "Laço"),
    ("juntar", "Juntar"),
    ("humano", "Humano"),
    ("saida", "Saída"),
    ("chamar", "Chamar fluxo"),
    ("encaixe", "Encaixe"),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Pos {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bloco {
    pub id: String,
    pub tipo: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rotulo: String,
    #[serde(default = "objeto")]
    pub config: Value,
    #[serde(default)]
    pub posicao: Pos,
}

fn objeto() -> Value {
    json!({})
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ligacao {
    pub de: String,
    pub para: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub porta: Option<String>,
}

/// O fluxo que está no editor. Campos que o editor não mexe (agenda, webhook, esquemas)
/// passam intactos em `resto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rascunho {
    pub id: String,
    pub nome: String,
    #[serde(default)]
    pub nos: Vec<Bloco>,
    #[serde(default)]
    pub arestas: Vec<Ligacao>,
    #[serde(flatten)]
    pub resto: Map<String, Value>,
}

/// A config inicial de cada tipo: os campos que o bloco precisa, vazios.
pub fn config_inicial(tipo: &str) -> Value {
    match tipo {
        "agente" => json!({"bot": "", "tarefa": ""}),
        "ferramenta" => json!({"ferramenta": "", "argumentos": {}}),
        "condicao" => json!({"valor": "", "contem": ""}),
        "laco" => {
            json!({"lista": "{{entrada.lista}}", "fazer": {"tipo": "agente", "config": {"bot": "", "tarefa": "{{item}}"}}})
        }
        "juntar" => json!({"modelo": ""}),
        "humano" => json!({"mensagem": "Posso continuar?"}),
        "chamar" => json!({"fluxo": "", "entradas": {}}),
        "encaixe" => json!({"nome": ""}),
        _ => json!({}),
    }
}

/// Os campos de texto que o painel de propriedades mostra para cada tipo.
pub fn campos(tipo: &str) -> &'static [(&'static str, &'static str)] {
    match tipo {
        "entrada" => &[("padrao", "Valor padrão")],
        "agente" => &[("bot", "Bot"), ("tarefa", "Tarefa")],
        "ferramenta" => &[("ferramenta", "Ferramenta")],
        "condicao" => &[
            ("valor", "Valor"),
            ("contem", "Contém"),
            ("igual", "Igual a"),
        ],
        "laco" => &[("lista", "Lista")],
        "juntar" => &[("modelo", "Modelo de texto")],
        "humano" => &[("mensagem", "Mensagem")],
        "saida" => &[("valor", "Valor")],
        "chamar" => &[("fluxo", "Fluxo")],
        "encaixe" => &[("nome", "Nome do encaixe")],
        _ => &[],
    }
}

/// As portas de saída de um tipo (`None` = a porta única).
pub fn portas(tipo: &str) -> Vec<Option<&'static str>> {
    match tipo {
        "condicao" => vec![Some("verdadeiro"), Some("falso")],
        "saida" => vec![],
        _ => vec![None],
    }
}

/// Largura do desenho em unidades dele (a do `viewBox`).
const TELA_L: f64 = 1200.0;

/// Quantas unidades do desenho valem um pixel da tela, para o bloco seguir o mouse.
fn escala_do_desenho(largura_px: f64) -> f64 {
    if largura_px > 0.0 {
        TELA_L / largura_px
    } else {
        1.0
    }
}

fn largura_na_tela() -> f64 {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(".fluxo-tela").ok().flatten())
        .map_or(0.0, |el| el.get_bounding_client_rect().width())
}

/// Onde fica a porta de saída `i` de `n` de um bloco.
pub fn ponto_saida(p: Pos, i: usize, n: usize) -> (f64, f64) {
    let passo = ALTURA / (n as f64 + 1.0);
    (p.x + LARGURA, p.y + passo * (i as f64 + 1.0))
}

pub fn ponto_entrada(p: Pos) -> (f64, f64) {
    (p.x, p.y + ALTURA / 2.0)
}

/// A curva de uma ligação.
pub fn curva((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> String {
    let d = ((x2 - x1).abs() / 2.0).max(40.0);
    format!(
        "M{x1:.1},{y1:.1} C{:.1},{y1:.1} {:.1},{y2:.1} {x2:.1},{y2:.1}",
        x1 + d,
        x2 - d
    )
}

impl Rascunho {
    pub fn novo(id: &str, nome: &str) -> Self {
        let mut r = Rascunho {
            id: id.into(),
            nome: nome.into(),
            nos: vec![],
            arestas: vec![],
            resto: Map::new(),
        };
        r.adicionar("entrada", 40.0, 120.0);
        r.adicionar("saida", 440.0, 120.0);
        r
    }

    /// Lê o que o gateway devolve (tira os campos só de leitura).
    pub fn de_json(v: &Value) -> Result<Self, String> {
        let mut r: Rascunho = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
        for k in ["resumo", "webhook_caminho", "versao"] {
            r.resto.remove(k);
        }
        Ok(r)
    }

    pub fn para_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or_default()
    }

    pub fn bloco(&self, id: &str) -> Option<&Bloco> {
        self.nos.iter().find(|n| n.id == id)
    }

    fn bloco_mut(&mut self, id: &str) -> Option<&mut Bloco> {
        self.nos.iter_mut().find(|n| n.id == id)
    }

    /// Um id livre: `agente`, `agente_2`, ...
    pub fn id_livre(&self, base: &str) -> String {
        let mut n = 1;
        loop {
            let c = if n == 1 {
                base.to_string()
            } else {
                format!("{base}_{n}")
            };
            if self.bloco(&c).is_none() && !matches!(c.as_str(), "item" | "indice") {
                return c;
            }
            n += 1;
        }
    }

    pub fn adicionar(&mut self, tipo: &str, x: f64, y: f64) -> String {
        let base = if tipo == "entrada" && self.bloco("entrada").is_none() {
            // `entrada` é reservado para os valores da execução.
            "inicio"
        } else {
            tipo
        };
        let id = self.id_livre(base);
        self.nos.push(Bloco {
            id: id.clone(),
            tipo: tipo.into(),
            rotulo: String::new(),
            config: config_inicial(tipo),
            posicao: Pos { x, y },
        });
        id
    }

    pub fn mover(&mut self, id: &str, x: f64, y: f64) {
        if let Some(b) = self.bloco_mut(id) {
            b.posicao = Pos {
                x: x.max(0.0).round(),
                y: y.max(0.0).round(),
            };
        }
    }

    pub fn remover(&mut self, id: &str) {
        self.nos.retain(|n| n.id != id);
        self.arestas.retain(|a| a.de != id && a.para != id);
    }

    /// `para` alcança `alvo` seguindo as ligações?
    fn alcanca(&self, de: &str, alvo: &str) -> bool {
        let mut pilha = vec![de.to_string()];
        let mut vistos = std::collections::HashSet::new();
        while let Some(x) = pilha.pop() {
            if x == alvo {
                return true;
            }
            if vistos.insert(x.clone()) {
                pilha.extend(
                    self.arestas
                        .iter()
                        .filter(|a| a.de == x)
                        .map(|a| a.para.clone()),
                );
            }
        }
        false
    }

    /// Liga a porta de saída de `de` à entrada de `para`.
    pub fn ligar(&mut self, de: &str, para: &str, porta: Option<&str>) -> Result<(), String> {
        let (Some(a), Some(b)) = (self.bloco(de), self.bloco(para)) else {
            return Err(crate::t!("bloco não existe", "block does not exist").into());
        };
        if de == para {
            return Err(crate::t!(
                "um bloco não se liga a ele mesmo",
                "a block cannot link to itself"
            )
            .into());
        }
        if b.tipo == "entrada" {
            return Err(crate::t!(
                "nada entra num bloco de entrada",
                "nothing goes into an input block"
            )
            .into());
        }
        if !portas(&a.tipo).contains(&porta) {
            return Err(crate::t!("essa porta não existe", "this port does not exist").into());
        }
        if self.arestas.iter().any(|x| x.de == de && x.para == para) {
            return Err(crate::t!("já estão ligados", "already linked").into());
        }
        if self.alcanca(para, de) {
            return Err(crate::t!(
                "essa ligação faria um ciclo",
                "this link would create a cycle"
            )
            .into());
        }
        self.arestas.push(Ligacao {
            de: de.into(),
            para: para.into(),
            porta: porta.map(str::to_string),
        });
        Ok(())
    }

    pub fn desligar(&mut self, i: usize) {
        if i < self.arestas.len() {
            self.arestas.remove(i);
        }
    }

    pub fn definir_campo(&mut self, id: &str, campo: &str, valor: &str) {
        if let Some(b) = self.bloco_mut(id) {
            if !b.config.is_object() {
                b.config = json!({});
            }
            if valor.is_empty() && !matches!(campo, "bot" | "tarefa" | "ferramenta" | "valor") {
                b.config.as_object_mut().map(|o| o.remove(campo));
            } else {
                b.config[campo] = json!(valor);
            }
        }
    }

    pub fn definir_config(&mut self, id: &str, texto: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(texto).map_err(|e| e.to_string())?;
        if !v.is_object() {
            return Err(crate::t!(
                "a config precisa ser um objeto JSON",
                "the config must be a JSON object"
            )
            .into());
        }
        if let Some(b) = self.bloco_mut(id) {
            b.config = v;
        }
        Ok(())
    }

    pub fn definir_rotulo(&mut self, id: &str, r: &str) {
        if let Some(b) = self.bloco_mut(id) {
            b.rotulo = r.trim().to_string();
        }
    }
}

/// Anota o estado de um bloco. O que parou porque a pessoa cancelou não é falha.
fn por_estado(estados: &mut HashMap<String, String>, no: &str, v: &Value) {
    if let Some(e) = v["estado"].as_str() {
        let e = if e == "falhou" && v["erro"] == "cancelado" {
            "cancelado"
        } else {
            e
        };
        estados.insert(no.to_string(), e.to_string());
    }
}

/// Aplica um evento da execução (`no`, `fim`, `estado`) ao estado de cada bloco.
/// Devolve `true` quando a execução acabou.
pub fn aplicar_evento(estados: &mut HashMap<String, String>, v: &Value) -> bool {
    match v["tipo"].as_str() {
        Some("no") => {
            if let Some(n) = v["no"].as_str() {
                por_estado(estados, n, v);
            }
            false
        }
        Some("fim") => true,
        _ => {
            // O registro inteiro (evento `estado` ou o GET da execução).
            if let Some(m) = v["nos"].as_object() {
                for (n, x) in m {
                    por_estado(estados, n, x);
                }
            }
            v["situacao"].as_str().is_some_and(|s| s != "rodando")
        }
    }
}

/// Algum bloco está parado até alguém decidir em Aprovações?
fn espera_pessoa(estados: &HashMap<String, String>) -> bool {
    estados.values().any(|e| e == "esperando_pessoa")
}

/// Mostrar "Próximo passo"? No passo humano quem anda é a resposta em Aprovações.
fn mostra_proximo(estados: &HashMap<String, String>, passo: bool) -> bool {
    !espera_pessoa(estados) && (passo || estados.values().any(|e| e == "esperando"))
}

/// O erro a mostrar. Cancelar é escolha da pessoa, não erro.
fn erro_da_execucao(v: &Value) -> Option<String> {
    if v["situacao"] == "cancelado" {
        return None;
    }
    v["erro"].as_str().map(str::to_string)
}

/// A execução mais nova que ainda roda (a lista vem da mais nova para a mais velha).
fn que_ainda_roda(execucoes: &[Value]) -> Option<String> {
    execucoes
        .iter()
        .find(|e| e["situacao"] == "rodando")
        .and_then(|e| e["id"].as_str().map(str::to_string))
}

const ULTIMO_FLUXO: &str = "zylos_fluxo_aberto";

fn sessao() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// Lembra o fluxo aberto nesta aba, para a pessoa achá-lo ao voltar de outra tela.
fn lembrar_fluxo(id: Option<&str>) {
    if let Some(s) = sessao() {
        let _ = match id {
            Some(id) => s.set_item(ULTIMO_FLUXO, id),
            None => s.remove_item(ULTIMO_FLUXO),
        };
    }
}

fn fluxo_lembrado() -> Option<String> {
    sessao()?.get_item(ULTIMO_FLUXO).ok().flatten()
}

/// O que dizer à pessoa quando a execução termina: (aviso, erro).
fn fim_da_execucao(eid: &str, v: &Value) -> (String, Option<String>) {
    let aviso = match v["situacao"].as_str() {
        Some("ok") => crate::tf!("Execução terminada ({eid}).", "Run finished ({eid})."),
        Some("falhou") => crate::tf!("A execução falhou ({eid}).", "The run failed ({eid})."),
        Some("cancelado") => crate::tf!("Execução cancelada ({eid}).", "Run cancelled ({eid})."),
        _ => crate::tf!("A execução parou ({eid}).", "The run stopped ({eid})."),
    };
    (aviso, erro_da_execucao(v))
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[cfg(target_arch = "wasm32")]
mod navegador {
    use super::*;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;

    thread_local! {
        /// A execução que a tela acompanha: uma por vez.
        static ABERTO: std::cell::RefCell<Option<web_sys::EventSource>> = const { std::cell::RefCell::new(None) };
    }

    /// Para de ouvir a execução acompanhada, se houver.
    pub fn parar_de_acompanhar() {
        if let Some(es) = ABERTO.with(|a| a.borrow_mut().take()) {
            es.close();
        }
    }

    /// Escuta os eventos da execução e pinta os blocos; no fim chama `terminou`
    /// com o evento que encerrou. Deixa de ouvir a execução anterior.
    pub fn acompanhar(
        fluxo: &str,
        eid: &str,
        estados: RwSignal<HashMap<String, String>>,
        terminou: impl Fn(&Value) + 'static,
    ) -> Result<(), String> {
        parar_de_acompanhar();
        let base = crate::gateway_config::gateway_base().ok_or("gateway não configurado")?;
        let url = crate::auth::authed_url(&crate::gateway_config::join_url(
            &base,
            &format!(
                "/api/v1/fluxos/{}/execucoes/{}/eventos",
                crate::auth::url_encode(fluxo),
                crate::auth::url_encode(eid)
            ),
        ));
        let es = web_sys::EventSource::new(&url).map_err(|e| format!("{e:?}"))?;
        let es2 = es.clone();
        let terminou = std::rc::Rc::new(terminou);
        let ouvir = Closure::wrap(Box::new(move |ev: web_sys::MessageEvent| {
            let Some(d) = ev.data().as_string() else {
                return;
            };
            let Ok(v) = serde_json::from_str::<Value>(&d) else {
                return;
            };
            let mut fim = false;
            estados.update(|m| fim = aplicar_evento(m, &v));
            if fim {
                es2.close();
                terminou(&v);
            }
        }) as Box<dyn FnMut(web_sys::MessageEvent)>);
        for nome in ["estado", "inicio", "no", "fim"] {
            let _ = es.add_event_listener_with_callback(nome, ouvir.as_ref().unchecked_ref());
        }
        ouvir.forget();
        ABERTO.with(|a| *a.borrow_mut() = Some(es));
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
use navegador::{acompanhar, parar_de_acompanhar};

#[cfg(not(target_arch = "wasm32"))]
fn parar_de_acompanhar() {}

#[cfg(not(target_arch = "wasm32"))]
fn acompanhar(
    _fluxo: &str,
    _eid: &str,
    _estados: RwSignal<HashMap<String, String>>,
    _terminou: impl Fn(&Value) + 'static,
) -> Result<(), String> {
    Err("só no navegador".into())
}

fn caminho(id: &str, resto: &str) -> String {
    format!("/api/v1/fluxos/{}{resto}", crate::auth::url_encode(id))
}

/// Junta os problemas de uma resposta de erro num texto.
fn problemas(v: &Value) -> String {
    v["problemas"]
        .as_array()
        .map(|l| {
            l.iter()
                .map(|p| match p["no"].as_str() {
                    Some(n) => format!("{n}: {}", txt(&p["mensagem"])),
                    None => txt(&p["mensagem"]),
                })
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .unwrap_or_default()
}

#[component]
pub fn PainelFluxos() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let rascunho = RwSignal::new(Rascunho::novo("meu-fluxo", "Meu fluxo"));
    // Já existe no gateway? (decide entre POST e PUT)
    let gravado = RwSignal::new(false);
    let versao = RwSignal::new(0u64);
    let selecionado = RwSignal::new(None::<String>);
    let aresta_sel = RwSignal::new(None::<usize>);
    let ligando = RwSignal::new(None::<(String, Option<&'static str>)>);
    // (id, início do mouse, posição original)
    let arrastando = RwSignal::new(None::<(String, (f64, f64), Pos)>);
    let estados = RwSignal::new(HashMap::<String, String>::new());
    let falha = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);
    let entradas = RwSignal::new("{}".to_string());
    // Passo a passo (F25.1b): a execução para antes de cada nó até "Próximo passo".
    let passo = RwSignal::new(false);
    // (fluxo, execução) em andamento.
    let exec_atual = RwSignal::new(None::<(String, String)>);
    // A execução em andamento é do fluxo aberto? (a pessoa pode ter aberto outro no meio)
    let rodando_aqui = Memo::new(move |_| {
        exec_atual.with(|e| rascunho.with(|r| e.as_ref().is_some_and(|(f, _)| *f == r.id)))
    });
    let config_txt = RwSignal::new(String::new());
    let importar_txt = RwSignal::new(String::new());
    let exportado = RwSignal::new(None::<String>);
    let execucoes = RwSignal::new(Vec::<Value>::new());
    let versoes = RwSignal::new(Vec::<Value>::new());

    let carregar_lista = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/fluxos").await {
                Ok(v) => lista.set(v["fluxos"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };
    carregar_lista();
    on_cleanup(parar_de_acompanhar);

    // O fluxo `id` é o aberto? Falso também se a pessoa já saiu da tela.
    let aberto = move |id: &str| {
        rascunho
            .try_with_untracked(|r| r.id == id)
            .unwrap_or_default()
    };
    let carregar_execucoes = move |id: String| async move {
        if let Ok(v) = crate::gateway_http::get_json::<Value>(&caminho(&id, "/execucoes")).await {
            // A pessoa pode ter aberto outro fluxo enquanto a resposta vinha.
            if aberto(&id) {
                execucoes.set(v["execucoes"].as_array().cloned().unwrap_or_default());
            }
        }
    };
    let carregar_extras = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            carregar_execucoes(id.clone()).await;
            if let Ok(v) = crate::gateway_http::get_json::<Value>(&caminho(&id, "/versoes")).await {
                versoes.set(v["versoes"].as_array().cloned().unwrap_or_default());
            }
        });
    };

    // Mostra uma execução em andamento: pinta os blocos e traz o botão de cancelar e o aviso.
    let seguir = move |id: String, eid: String| {
        estados.set(HashMap::new());
        falha.set(None);
        exec_atual.set(Some((id.clone(), eid.clone())));
        let executando = crate::tf!("Executando ({eid})…", "Running ({eid})…");
        aviso.set(Some(executando.clone()));
        let (id2, eid2) = (id.clone(), eid.clone());
        let terminou = move |v: &Value| {
            // Se a pessoa já abriu outra coisa, o aviso dela fica.
            if aviso.get_untracked().as_ref() == Some(&executando) {
                let (texto, erro) = fim_da_execucao(&eid2, v);
                aviso.set(Some(texto));
                if erro.is_some() {
                    falha.set(erro);
                }
            }
            if exec_atual.get_untracked() == Some((id2.clone(), eid2.clone())) {
                exec_atual.set(None);
            }
            carregar_extras(id2.clone());
        };
        if let Err(e) = acompanhar(&id, &eid, estados, terminou) {
            falha.set(Some(e));
        }
    };
    let deixar_de_seguir = move || {
        parar_de_acompanhar();
        exec_atual.set(None);
    };

    // Conta as aberturas: se a resposta de uma chega depois de a pessoa pedir outra, não vale.
    let pedido_n = RwSignal::new(0u32);
    let abrir = move |id: String, v: Option<u64>| {
        pedido_n.update(|n| *n += 1);
        let meu = pedido_n.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            let q = v.map(|n| format!("?versao={n}")).unwrap_or_default();
            let resposta = crate::gateway_http::get_json::<Value>(&caminho(&id, &q)).await;
            if pedido_n.try_get_untracked() != Some(meu) {
                return;
            }
            match resposta {
                Ok(f) => match Rascunho::de_json(&f) {
                    Ok(r) => {
                        deixar_de_seguir();
                        lembrar_fluxo(Some(&id));
                        versao.set(f["versao"].as_u64().unwrap_or(0));
                        rascunho.set(r);
                        gravado.set(true);
                        selecionado.set(None);
                        estados.set(HashMap::new());
                        falha.set(None);
                        aviso.set(
                            f["webhook_caminho"]
                                .as_str()
                                .map(|w| format!("Webhook: POST {w}")),
                        );
                        carregar_execucoes(id.clone()).await;
                        // Ainda roda, e a pessoa não mandou executar nem abriu outro: retoma.
                        if exec_atual.try_get_untracked() == Some(None) && aberto(&id) {
                            if let Some(eid) = execucoes.with_untracked(|l| que_ainda_roda(l)) {
                                seguir(id.clone(), eid);
                            }
                        }
                        carregar_extras(id);
                    }
                    Err(e) => falha.set(Some(e)),
                },
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    // Desktop: `zylos://fluxo/<id>` abre o fluxo.
    Effect::new(move |_| {
        let pedido = crate::nativo::pedido_abrir();
        if let Some((destino, id)) = pedido.get() {
            if destino == "fluxo" && !id.is_empty() {
                pedido.set(None);
                abrir(id, None);
            }
        }
    });
    // Voltou de outra tela (ou recarregou a página): reabre o fluxo que estava aberto.
    if let Some(id) = fluxo_lembrado() {
        abrir(id, None);
    }

    let salvar = move |_| {
        let r = rascunho.get_untracked();
        let corpo = r.para_json();
        let ja = gravado.get_untracked();
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let res = if ja {
                crate::gateway_http::put_json::<Value, Value>(&caminho(&r.id, ""), &corpo).await
            } else {
                crate::gateway_http::post_json::<Value, Value>("/api/v1/fluxos", &corpo).await
            };
            match res {
                Ok(v) => {
                    lembrar_fluxo(Some(&r.id));
                    gravado.set(true);
                    versao.set(v["versao"].as_u64().unwrap_or(0));
                    aviso.set(Some(crate::tf!(
                        "Gravado: versão {}",
                        "Saved: version {}",
                        v["versao"]
                    )));
                    carregar_lista();
                    carregar_extras(r.id.clone());
                }
                Err(e) => {
                    // O motivo exato vem do validar (o erro HTTP não traz o corpo).
                    let v = crate::gateway_http::post_json::<Value, Value>(
                        "/api/v1/fluxos/validar",
                        &corpo,
                    )
                    .await
                    .unwrap_or_default();
                    let p = problemas(&v);
                    falha.set(Some(if p.is_empty() {
                        crate::ui_error::user_message(&e)
                    } else {
                        p
                    }));
                }
            }
        });
    };

    let validar = move |_| {
        let corpo = rascunho.get_untracked().para_json();
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/fluxos/validar", &corpo)
                .await
            {
                Ok(v) if v["valido"] == true => {
                    falha.set(None);
                    aviso.set(Some(
                        crate::t!("O fluxo está válido.", "The flow is valid.").into(),
                    ));
                }
                Ok(v) => falha.set(Some(problemas(&v))),
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    let executar = move |_| {
        let id = rascunho.get_untracked().id;
        let ent: Value = match serde_json::from_str(&entradas.get_untracked()) {
            Ok(v) => v,
            Err(e) => {
                falha.set(Some(crate::tf!(
                    "Entradas não são JSON: {e}",
                    "Inputs are not JSON: {e}"
                )));
                return;
            }
        };
        if !gravado.get_untracked() {
            falha.set(Some(
                crate::t!(
                    "Salve o fluxo antes de executar.",
                    "Save the flow before running it."
                )
                .into(),
            ));
            return;
        }
        estados.set(HashMap::new());
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let c = caminho(&id, "/executar");
            let corpo = json!({"entradas": ent, "passo_a_passo": passo.get_untracked()});
            match crate::gateway_http::post_json::<Value, Value>(&c, &corpo).await {
                Ok(v) => {
                    let eid = txt(&v["execucao_id"]);
                    if !aberto(&id) {
                        return;
                    }
                    seguir(id.clone(), eid);
                    // A anterior, se ainda roda, continua ao alcance na lista de execuções.
                    carregar_extras(id);
                }
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    let proximo = move |_| {
        let Some((id, eid)) = exec_atual.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let c = caminho(
                &id,
                &format!("/execucoes/{}/continuar", crate::auth::url_encode(&eid)),
            );
            if let Err(e) = crate::gateway_http::post_json::<Value, Value>(&c, &json!({})).await {
                falha.set(Some(crate::ui_error::user_message(&e)));
            }
        });
    };

    let cancelar = move |_| {
        let Some((id, eid)) = exec_atual.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let c = caminho(
                &id,
                &format!("/execucoes/{}/cancelar", crate::auth::url_encode(&eid)),
            );
            // O fim chega pelos eventos, com o aviso de cancelada. Se ela acabou antes do
            // clique, a recusa não interessa mais.
            let r = crate::gateway_http::post_json::<Value, Value>(&c, &json!({})).await;
            if let (Err(e), true) = (r, exec_atual.get_untracked() == Some((id, eid))) {
                falha.set(Some(crate::ui_error::user_message(&e)));
            }
        });
    };

    let ver_execucao = move |eid: String| {
        let id = rascunho.get_untracked().id;
        wasm_bindgen_futures::spawn_local(async move {
            let c = caminho(
                &id,
                &format!("/execucoes/{}", crate::auth::url_encode(&eid)),
            );
            if let Ok(v) = crate::gateway_http::get_json::<Value>(&c).await {
                if !aberto(&id) {
                    return;
                }
                if v["situacao"] == "rodando" {
                    seguir(id, eid);
                    return;
                }
                deixar_de_seguir();
                let mut m = HashMap::new();
                aplicar_evento(&mut m, &v);
                estados.set(m);
                aviso.set(Some(format!(
                    "{} · {} · {}",
                    txt(&v["situacao"]),
                    txt(&v["origem"]),
                    v.get("saidas").map(|s| s.to_string()).unwrap_or_default()
                )));
                falha.set(erro_da_execucao(&v));
            }
        });
    };

    let exportar = move |_| {
        let id = rascunho.get_untracked().id;
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_text(&caminho(&id, "/exportar?formato=toml")).await {
                Ok(t) => exportado.set(Some(t)),
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    let importar = move |_| {
        let t = importar_txt.get_untracked();
        let conteudo = serde_json::from_str::<Value>(&t).unwrap_or(Value::String(t));
        wasm_bindgen_futures::spawn_local(async move {
            let corpo = json!({"conteudo": conteudo, "gravar": false});
            match crate::gateway_http::post_json::<Value, Value>("/api/v1/fluxos/importar", &corpo)
                .await
            {
                Ok(v) => match Rascunho::de_json(&v["fluxo"]) {
                    Ok(r) => {
                        rascunho.set(r);
                        gravado.set(false);
                        let av: Vec<String> = v["avisos"]
                            .as_array()
                            .map(|a| a.iter().map(txt).collect())
                            .unwrap_or_default();
                        aviso.set(Some(if av.is_empty() {
                            crate::t!("Importado. Revise e salve.", "Imported. Review and save.")
                                .into()
                        } else {
                            crate::tf!(
                                "Importado com avisos: {}",
                                "Imported with warnings: {}",
                                av.join(" · ")
                            )
                        }));
                    }
                    Err(e) => falha.set(Some(e)),
                },
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    let novo = move |_| {
        let mut n = 1;
        let ids: Vec<String> = lista
            .get_untracked()
            .iter()
            .map(|f| txt(&f["id"]))
            .collect();
        while ids.contains(&format!("fluxo-{n}")) {
            n += 1;
        }
        rascunho.set(Rascunho::novo(
            &format!("fluxo-{n}"),
            &crate::tf!("Fluxo {n}", "Flow {n}"),
        ));
        pedido_n.update(|n| *n += 1);
        deixar_de_seguir();
        lembrar_fluxo(None);
        gravado.set(false);
        selecionado.set(None);
        estados.set(HashMap::new());
        execucoes.set(vec![]);
        versoes.set(vec![]);
        aviso.set(None);
    };

    let apagar = move |_| {
        let id = rascunho.get_untracked().id;
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::delete_json::<Value, Value>(&caminho(&id, ""), &json!({}))
                .await
            {
                Ok(_) => {
                    lembrar_fluxo(None);
                    gravado.set(false);
                    aviso.set(Some(crate::tf!(
                        "Fluxo {id} apagado (fica em .apagados no gateway).",
                        "Flow {id} deleted (kept in .apagados on the gateway)."
                    )));
                    carregar_lista();
                }
                Err(e) => falha.set(Some(crate::ui_error::user_message(&e))),
            }
        });
    };

    // Seleciona um bloco e prepara o texto da config.
    let selecionar = move |id: String| {
        if let Some(b) = rascunho.get_untracked().bloco(&id) {
            config_txt.set(serde_json::to_string_pretty(&b.config).unwrap_or_default());
        }
        aresta_sel.set(None);
        selecionado.set(Some(id));
    };

    let soltar = move || arrastando.set(None);
    let mover = move |ev: web_sys::MouseEvent| {
        if let Some((id, (x0, y0), p)) = arrastando.get_untracked() {
            let e = escala_do_desenho(largura_na_tela());
            let (dx, dy) = (
                (ev.client_x() as f64 - x0) * e,
                (ev.client_y() as f64 - y0) * e,
            );
            rascunho.update(|r| r.mover(&id, p.x + dx, p.y + dy));
        }
    };

    let ligacoes = move || {
        let r = rascunho.get();
        r.arestas
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let de = r.bloco(&a.de)?;
                let para = r.bloco(&a.para)?;
                let ps = portas(&de.tipo);
                let k = ps.iter().position(|p| *p == a.porta.as_deref()).unwrap_or(0);
                let d = curva(ponto_saida(de.posicao, k, ps.len().max(1)), ponto_entrada(para.posicao));
                let classe = move || {
                    let mut c = "fluxo-ligacao".to_string();
                    if aresta_sel.get() == Some(i) {
                        c.push_str(" selecionada");
                    }
                    c
                };
                let rotulo = a.porta.clone().map(|p| {
                    let (x, y) = ponto_saida(de.posicao, k, ps.len());
                    view! { <text class="fluxo-porta-rotulo" x=format!("{:.0}", x + 6.0) y=format!("{:.0}", y - 4.0)>{p}</text> }
                });
                Some(view! {
                    <path d=d class=classe on:mousedown=move |ev: web_sys::MouseEvent| {
                        ev.stop_propagation();
                        selecionado.set(None);
                        aresta_sel.set(Some(i));
                    } />
                    {rotulo}
                })
            })
            .collect_view()
    };

    let blocos = move || {
        rascunho
            .get()
            .nos
            .into_iter()
            .map(|b| {
                let Pos { x, y } = b.posicao;
                let id = b.id.clone();
                let id_click = id.clone();
                let id_classe = id.clone();
                let id_entrada = id.clone();
                let tipo = b.tipo.clone();
                let nome_tipo = TIPOS.iter().find(|t| t.0 == tipo).map(|t| t.1).unwrap_or("?");
                let titulo = if b.rotulo.is_empty() { b.id.clone() } else { b.rotulo.clone() };
                let classe = move || {
                    let mut c = format!("fluxo-bloco tipo-{tipo}");
                    if selecionado.get().as_deref() == Some(id_classe.as_str()) {
                        c.push_str(" selecionado");
                    }
                    if let Some(e) = estados.get().get(&id_classe) {
                        c.push_str(&format!(" estado-{e}"));
                    }
                    c
                };
                let ps = portas(&b.tipo);
                let n = ps.len();
                let saidas = ps
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let (cx, cy) = ponto_saida(Pos { x, y }, i, n);
                        let de = id.clone();
                        view! {
                            <circle class="fluxo-porta saida" cx=format!("{cx:.0}") cy=format!("{cy:.0}") r="7"
                                on:mousedown=move |ev: web_sys::MouseEvent| {
                                    ev.stop_propagation();
                                    ligando.set(Some((de.clone(), p)));
                                    aviso.set(Some("Clique no bloco de destino para ligar (Esc cancela).".into()));
                                }>
                                <title>{p.unwrap_or("saída")}</title>
                            </circle>
                        }
                    })
                    .collect_view();
                let (ex, ey) = ponto_entrada(Pos { x, y });
                let tem_entrada = b.tipo != "entrada";
                view! {
                    <g on:mousedown=move |ev: web_sys::MouseEvent| {
                        ev.stop_propagation();
                        if let Some((de, porta)) = ligando.get_untracked() {
                            let mut erro = None;
                            rascunho.update(|r| erro = r.ligar(&de, &id_click, porta).err());
                            ligando.set(None);
                            match erro {
                                Some(e) => falha.set(Some(e)),
                                None => { falha.set(None); aviso.set(None); }
                            }
                            return;
                        }
                        selecionar(id_click.clone());
                        arrastando.set(Some((id_click.clone(), (ev.client_x() as f64, ev.client_y() as f64), Pos { x, y })));
                    }>
                        <rect class=classe x=format!("{x:.0}") y=format!("{y:.0}") rx="10"
                            width=format!("{LARGURA}") height=format!("{ALTURA}") />
                        <text class="fluxo-bloco-tipo" x=format!("{:.0}", x + 12.0) y=format!("{:.0}", y + 20.0)>{nome_tipo}</text>
                        <text class="fluxo-bloco-nome" x=format!("{:.0}", x + 12.0) y=format!("{:.0}", y + 40.0)>{titulo}</text>
                        {tem_entrada.then(|| view! {
                            <circle class="fluxo-porta entrada" cx=format!("{ex:.0}") cy=format!("{ey:.0}") r="6">
                                <title>{crate::tf!("entrada de {id_entrada}", "input of {id_entrada}")}</title>
                            </circle>
                        })}
                        {saidas}
                    </g>
                }
            })
            .collect_view()
    };

    let propriedades = move || {
        if let Some(i) = aresta_sel.get() {
            return view! {
                <div class="fluxo-props">
                    <h3>{crate::t!("Ligação", "Link")}</h3>
                    <button class="btn btn-sm" on:click=move |_| {
                        rascunho.update(|r| r.desligar(i));
                        aresta_sel.set(None);
                    }>{crate::t!("Remover ligação", "Remove link")}</button>
                </div>
            }
            .into_any();
        }
        let Some(id) = selecionado.get() else {
            return view! {
                <div class="fluxo-props">
                    <h3>{crate::t!("Propriedades", "Properties")}</h3>
                    <p class="muted">{crate::t!("Clique num bloco para editar. Arraste para mover; ligue pela bolinha da direita.", "Click a block to edit. Drag to move; link from the dot on the right.")}</p>
                </div>
            }
            .into_any();
        };
        let Some(b) = rascunho.with(|r| r.bloco(&id).cloned()) else {
            return ().into_any();
        };
        let id_r = id.clone();
        let id_c = id.clone();
        let id_x = id.clone();
        let campos_v = campos(&b.tipo)
            .iter()
            .map(|(k, rot)| {
                let atual = b
                    .config
                    .get(*k)
                    .map(|v| {
                        v.as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .unwrap_or_default();
                let id_k = id.clone();
                let k = *k;
                let longo = matches!(k, "tarefa" | "modelo" | "mensagem");
                let ao_mudar = move |ev: leptos::ev::Event| {
                    let v = event_target_value(&ev);
                    rascunho.update(|r| r.definir_campo(&id_k, k, &v));
                    if let Some(b) = rascunho.get_untracked().bloco(&id_k) {
                        config_txt.set(serde_json::to_string_pretty(&b.config).unwrap_or_default());
                    }
                };
                if longo {
                    view! {
                        <label class="fluxo-campo">{*rot}
                            <textarea class="input" rows="3" prop:value=atual on:change=ao_mudar />
                        </label>
                    }
                    .into_any()
                } else {
                    view! {
                        <label class="fluxo-campo">{*rot}
                            <input class="input" prop:value=atual on:change=ao_mudar />
                        </label>
                    }
                    .into_any()
                }
            })
            .collect_view();
        view! {
            <div class="fluxo-props">
                <h3>{crate::tf!("Bloco {}", "Block {}", b.id)}</h3>
                <label class="fluxo-campo">{crate::t!("Rótulo", "Label")}
                    <input class="input" prop:value=b.rotulo.clone()
                        on:change=move |ev| { let v = event_target_value(&ev); rascunho.update(|r| r.definir_rotulo(&id_r, &v)); } />
                </label>
                {campos_v}
                <label class="fluxo-campo">{crate::t!("Config (JSON)", "Config (JSON)")}
                    <textarea class="input mono" rows="8" prop:value=move || config_txt.get()
                        on:input=move |ev| config_txt.set(event_target_value(&ev)) />
                </label>
                <div class="timeline-row">
                    <button class="btn btn-sm" on:click=move |_| {
                        let mut erro = None;
                        let t = config_txt.get_untracked();
                        rascunho.update(|r| erro = r.definir_config(&id_c, &t).err());
                        falha.set(erro);
                    }>{crate::t!("Aplicar config", "Apply config")}</button>
                    <button class="btn btn-sm" on:click=move |_| {
                        rascunho.update(|r| r.remover(&id_x));
                        selecionado.set(None);
                    }>{crate::t!("Remover bloco", "Remove block")}</button>
                </div>
                <p class="muted">{crate::t!("Use {{bloco.campo}} para ler a saída de outro bloco e {{entrada.x}} para as entradas.", "Use {{bloco.campo}} to read another block's output and {{entrada.x}} for the inputs.")}</p>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="runs-panel fluxos-panel"
            on:keydown=move |ev: web_sys::KeyboardEvent| if ev.key() == "Escape" { ligando.set(None); aviso.set(None); }>
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Fluxos", "Flows")}</h2>
                    <button class="btn btn-sm" on:click=novo>{crate::t!("Novo", "New")}</button>
                </div>
                {move || lista.get().into_iter().map(|f| {
                    let id = txt(&f["id"]);
                    view! {
                        <button class="run-item" on:click=move |_| abrir(id.clone(), None)>
                            <strong>{txt(&f["nome"])}</strong>
                            <span class="muted">{crate::tf!("v{} · {} blocos{}", "v{} · {} blocks{}", f["versao"], f["blocos"],
                                f["agenda"].as_str().map(|a| crate::tf!(" · agenda {a}", " · schedule {a}")).unwrap_or_default())}</span>
                        </button>
                    }
                }).collect_view()}
                <h3>{crate::t!("Versões", "Versions")}</h3>
                {move || versoes.get().into_iter().map(|v| {
                    let n = v["versao"].as_u64().unwrap_or(0);
                    view! {
                        <button class="run-item" on:click=move |_| abrir(rascunho.get_untracked().id, Some(n))>
                            {format!("v{n}")} " " <span class="muted">{txt(&v["gravado_em"])}</span>
                        </button>
                    }
                }).collect_view()}
                <h3>{crate::t!("Execuções", "Runs")}</h3>
                {move || execucoes.get().into_iter().map(|e| {
                    let eid = txt(&e["id"]);
                    view! {
                        <button class="run-item" on:click=move |_| ver_execucao(eid.clone())>
                            <span class={format!("run-state run-{}", txt(&e["situacao"]))}>{txt(&e["situacao"])}</span>
                            " " <span class="muted">{format!("{} · {}", txt(&e["origem"]), txt(&e["inicio"]))}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="fluxo-centro">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {move || aviso.get().map(|f| view! { <p class="muted" role="status">{f}</p> })}
                {move || (rodando_aqui.get() && estados.with(espera_pessoa)).then(|| view! {
                    <div class="timeline-row fluxo-espera" role="status">
                        <span>{crate::t!("O fluxo está parado, esperando a sua resposta.", "The flow is paused, waiting for your answer.")}</span>
                        <button class="btn btn-primary btn-sm" on:click=move |_| crate::nativo::pedir_abertura("aprovacoes", "")>
                            {crate::t!("Responder em Aprovações", "Answer in Approvals")}
                        </button>
                    </div>
                })}
                <div class="timeline-row">
                    <input class="input input-sm" aria-label={crate::t!("Id do fluxo", "Flow id")} title={crate::t!("Id (a-z, 0-9, - e _)", "Id (a-z, 0-9, - and _)")}
                        prop:value=move || rascunho.get().id
                        prop:disabled=move || gravado.get()
                        on:change=move |ev| { let v = event_target_value(&ev); rascunho.update(|r| r.id = v.trim().to_string()); } />
                    <input class="input" aria-label={crate::t!("Nome do fluxo", "Flow name")} prop:value=move || rascunho.get().nome
                        on:change=move |ev| { let v = event_target_value(&ev); rascunho.update(|r| r.nome = v); } />
                    <span class="muted">{move || if gravado.get() { format!("v{}", versao.get()) } else { "não salvo".into() }}</span>
                    <button class="btn btn-sm" on:click=validar>{crate::t!("Validar", "Validate")}</button>
                    <button class="btn btn-primary btn-sm" on:click=salvar>{crate::t!("Salvar", "Save")}</button>
                    <button class="btn btn-sm" on:click=exportar>{crate::t!("Exportar TOML", "Export TOML")}</button>
                    <button class="btn btn-sm" on:click=apagar>{crate::t!("Apagar", "Delete")}</button>
                </div>
                <div class="timeline-row fluxo-paleta">
                    {TIPOS.iter().map(|(t, nome)| {
                        let t = *t;
                        view! {
                            <button class={format!("btn btn-sm tipo-{t}")} on:click=move |_| {
                                let n = rascunho.get_untracked().nos.len() as f64;
                                let id = rascunho.try_update(|r| r.adicionar(t, 220.0 + (n % 4.0) * 30.0, 40.0 + (n % 6.0) * 70.0));
                                if let Some(id) = id { selecionar(id); }
                            }>{format!("+ {nome}")}</button>
                        }
                    }).collect_view()}
                </div>
                // Em tela estreita o desenho rola de lado, em vez de encolher até sumir.
                <div class="fluxo-rolagem">
                <svg class="fluxo-tela" viewBox="0 0 1200 640" role="img" aria-label={crate::t!("Desenho do fluxo", "Flow drawing")}
                    on:mousemove=mover on:mouseup=move |_| soltar() on:mouseleave=move |_| soltar()
                    on:mousedown=move |_| { selecionado.set(None); aresta_sel.set(None); ligando.set(None); }>
                    {ligacoes}
                    {blocos}
                </svg>
                </div>
                <div class="timeline-row">
                    <textarea class="input mono" rows="2" aria-label={crate::t!("Entradas da execução (JSON)", "Run inputs (JSON)")}
                        prop:value=move || entradas.get() on:input=move |ev| entradas.set(event_target_value(&ev)) />
                    <button class="btn btn-primary" on:click=executar>{crate::t!("Executar", "Run")}</button>
                    {move || rodando_aqui.get().then(|| view! {
                        <button class="btn" on:click=cancelar>{crate::t!("Cancelar execução", "Cancel run")}</button>
                    })}
                    <label class="muted">
                        <input type="checkbox" prop:checked=move || passo.get()
                            on:change=move |ev| passo.set(event_target_checked(&ev)) />
                        {crate::t!(" Passo a passo", " Step by step")}
                    </label>
                    {move || (rodando_aqui.get() && estados.with(|m| mostra_proximo(m, passo.get()))).then(|| view! {
                        <button class="btn btn-sm" on:click=proximo>{crate::t!("Próximo passo", "Next step")}</button>
                    })}
                </div>
                <details>
                    <summary>{crate::t!("Importar (TOML, JSON do zylos ou do langflow)", "Import (TOML, zylos JSON or langflow JSON)")}</summary>
                    <textarea class="input mono" rows="6" aria-label={crate::t!("Fluxo para importar", "Flow to import")}
                        prop:value=move || importar_txt.get() on:input=move |ev| importar_txt.set(event_target_value(&ev)) />
                    <button class="btn btn-sm" on:click=importar>{crate::t!("Importar", "Import")}</button>
                </details>
                {move || exportado.get().map(|t| view! {
                    <details open=true><summary>"TOML"</summary><pre class="tool-result">{t}</pre></details>
                })}
            </div>
            {propriedades}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adiciona_liga_e_recusa_ciclo() {
        let mut r = Rascunho::novo("f", "F");
        assert_eq!(r.nos[0].id, "inicio");
        assert_eq!(r.nos[1].id, "saida");
        let a = r.adicionar("agente", 200.0, 100.0);
        let c = r.adicionar("condicao", 300.0, 100.0);
        assert_eq!(a, "agente");
        assert_eq!(r.adicionar("agente", 0.0, 0.0), "agente_2");
        r.ligar("inicio", &a, None).unwrap();
        r.ligar(&a, &c, None).unwrap();
        assert!(r.ligar(&c, "saida", None).is_err(), "condição pede a porta");
        r.ligar(&c, "saida", Some("verdadeiro")).unwrap();
        assert!(r.ligar(&c, &a, Some("falso")).is_err(), "ciclo");
        assert!(
            r.ligar(&a, "inicio", None).is_err(),
            "nada entra na entrada"
        );
        assert!(r.ligar(&a, &c, None).is_err(), "repetida");
        r.remover(&a);
        assert_eq!(r.arestas.len(), 1);
        r.desligar(0);
        assert!(r.arestas.is_empty());
    }

    #[test]
    fn campos_config_e_json_de_ida_e_volta() {
        let mut r = Rascunho::novo("f", "F");
        let a = r.adicionar("agente", 10.0, 10.0);
        r.definir_campo(&a, "bot", "redator");
        r.definir_campo(&a, "tarefa", "Resuma {{inicio}}");
        assert_eq!(r.bloco(&a).unwrap().config["bot"], "redator");
        assert!(r.definir_config(&a, "[1]").is_err());
        r.definir_config(&a, r#"{"bot":"b","tarefa":"t","limites":{"max_passos":3}}"#)
            .unwrap();
        r.mover(&a, -5.0, 33.4);
        assert_eq!(r.bloco(&a).unwrap().posicao, Pos { x: 0.0, y: 33.0 });
        let mut v = r.para_json();
        v["agenda"] = json!("0 8 * * *");
        v["versao"] = json!(4);
        v["resumo"] = json!({});
        let r2 = Rascunho::de_json(&v).unwrap();
        assert_eq!(r2.nos, r.nos);
        assert_eq!(r2.resto.get("agenda"), Some(&json!("0 8 * * *")));
        assert!(r2.resto.get("versao").is_none());
        assert!(r2.resto.get("resumo").is_none());
    }

    #[test]
    fn fim_da_execucao_troca_o_executando() {
        let (aviso, erro) = fim_da_execucao("e1", &json!({"tipo": "fim", "situacao": "ok"}));
        assert!(
            aviso.contains("e1") && aviso.contains("terminada"),
            "{aviso}"
        );
        assert_eq!(erro, None);
        let (aviso, erro) = fim_da_execucao(
            "e1",
            &json!({"tipo": "fim", "situacao": "falhou", "erro": "o bot não existe"}),
        );
        assert!(aviso.contains("falhou"), "{aviso}");
        assert_eq!(erro.as_deref(), Some("o bot não existe"));
    }

    #[test]
    fn cancelar_nao_vira_falha() {
        let (aviso, erro) = fim_da_execucao(
            "e1",
            &json!({"tipo": "fim", "situacao": "cancelado", "erro": "pessoa: cancelado"}),
        );
        assert!(aviso.contains("cancelada"), "{aviso}");
        assert_eq!(erro, None);
        let mut m = HashMap::new();
        aplicar_evento(
            &mut m,
            &json!({"tipo": "no", "no": "pessoa", "estado": "falhou", "erro": "cancelado"}),
        );
        aplicar_evento(
            &mut m,
            &json!({"tipo": "no", "no": "bot", "estado": "falhou", "erro": "sem chave"}),
        );
        assert_eq!(
            (m["pessoa"].as_str(), m["bot"].as_str()),
            ("cancelado", "falhou")
        );
    }

    #[test]
    fn retoma_a_execucao_mais_nova_que_ainda_roda() {
        let l = [
            json!({"id": "e3", "situacao": "ok"}),
            json!({"id": "e2", "situacao": "rodando"}),
            json!({"id": "e1", "situacao": "rodando"}),
        ];
        assert_eq!(que_ainda_roda(&l).as_deref(), Some("e2"));
        assert_eq!(que_ainda_roda(&l[..1]), None);
    }

    #[test]
    fn proximo_passo_some_no_passo_humano() {
        let m = |e: &str| HashMap::from([("a".to_string(), e.to_string())]);
        assert!(mostra_proximo(&m("ok"), true));
        assert!(
            mostra_proximo(&m("esperando"), false),
            "retomada sem a caixa marcada"
        );
        assert!(!mostra_proximo(&m("ok"), false));
        assert!(!mostra_proximo(&m("esperando_pessoa"), true));
    }

    #[test]
    fn so_o_passo_humano_pede_resposta() {
        let mut m = HashMap::new();
        let mut no = |e: &str| {
            aplicar_evento(&mut m, &json!({"tipo": "no", "no": "aprovar", "estado": e}));
            espera_pessoa(&m)
        };
        assert!(!no("esperando"), "passo a passo não é Aprovações");
        assert!(no("esperando_pessoa"));
        assert!(!no("ok"));
    }

    #[test]
    fn bloco_segue_o_mouse_em_qualquer_largura() {
        assert_eq!(escala_do_desenho(1200.0), 1.0);
        assert_eq!(escala_do_desenho(600.0), 2.0);
        assert_eq!(escala_do_desenho(0.0), 1.0, "sem medida, um para um");
    }

    #[test]
    fn eventos_pintam_os_blocos() {
        let mut m = HashMap::new();
        assert!(!aplicar_evento(
            &mut m,
            &json!({"tipo": "no", "no": "a", "estado": "rodando"})
        ));
        assert!(!aplicar_evento(
            &mut m,
            &json!({"tipo": "no", "no": "a", "estado": "ok"})
        ));
        assert_eq!(m["a"], "ok");
        assert!(aplicar_evento(
            &mut m,
            &json!({"tipo": "fim", "situacao": "ok"})
        ));
        let mut m = HashMap::new();
        let fim = aplicar_evento(
            &mut m,
            &json!({"situacao": "falhou", "nos": {"b": {"estado": "falhou"}, "c": {"estado": "pulado"}}}),
        );
        assert!(fim);
        assert_eq!((m["b"].as_str(), m["c"].as_str()), ("falhou", "pulado"));
        assert!(curva((0.0, 0.0), (100.0, 50.0)).starts_with("M0.0,0.0 C"));
        assert_eq!(portas("condicao").len(), 2);
        assert!(portas("saida").is_empty());
    }
}
