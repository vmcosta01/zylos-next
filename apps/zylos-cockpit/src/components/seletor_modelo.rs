//! Seletor de modelo e de raciocínio no chat (F37.23 e F37.24), como no app do Claude.
//!
//! - Uma lista só com os modelos de todos os provedores configurados (`GET /api/v1/modelos`),
//!   com o preço quando o operador tem a tabela.
//! - O nível de raciocínio: padrão do bot, baixo, médio, alto, muito alto ou máximo.
//! - Comandos no chat: `/modelo` (lista), `/modelo nome` (troca), `/modelo padrao` (volta ao do
//!   bot), `/esforco nivel` (ou `/raciocinio nivel`), `/rapido` (liga, desliga ou volta ao do
//!   bot o modo rápido/prioridade do provedor, F37.25, com aviso de custo), `/web`,
//!   `/pesquisa` e `/conectores` (interruptores da conversa, F37.27), `/estilo` (estilo das
//!   respostas, F37.22).
//! - Aviso de custo quando o escolhido é mais caro que o do bot, quando não há preço e quando o
//!   raciocínio é muito alto ou máximo.
//!
//! A escolha vale por bot e fica guardada neste navegador. Vai em cada mensagem como `modelo` e
//! `raciocinio` no corpo de `POST /api/v1/bots/:nome/executar`.
//!
//! Os comandos `/plano` e `/modo` são do F37.4 (modos de permissão); aqui só `/modelo`,
//! `/esforco` e `/raciocinio`.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;

/// Um modelo da lista do gateway.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Modelo {
    pub alvo: String,
    pub provedor: String,
    pub modelo: String,
    #[serde(default)]
    pub entrada_por_milhao_usd: Option<f64>,
    #[serde(default)]
    pub saida_por_milhao_usd: Option<f64>,
    #[serde(default)]
    pub do_bot: bool,
    #[serde(default)]
    pub reserva: bool,
}

/// Um comando com barra que mexe no modelo ou no raciocínio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    /// `/modelo` sem nada: mostra a lista e o atual.
    ListarModelos,
    /// `/modelo x`; `None` = voltar ao do bot.
    Modelo(Option<String>),
    /// `/esforco` sem nada: mostra os níveis.
    ListarNiveis,
    /// `/esforco x`; `None` = voltar ao do bot.
    Raciocinio(Option<String>),
    /// `/rapido [sim|nao|padrao]` (F37.25); sem nada liga. `None` = voltar ao do bot.
    Rapido(Option<bool>),
    /// `/web`, `/pesquisa` ou `/conectores` com `sim|nao|padrao` (F37.27): a chave do
    /// interruptor (`web`, `pesquisa_profunda`, `conectores`) e o valor; sem valor, mostra.
    Interruptor(&'static str, Option<Option<bool>>),
    /// `/estilo conciso|explicativo|padrao` (F37.22); sem nada mostra. `Some(None)` = padrão.
    Estilo(Option<Option<String>>),
}

/// Estilos de resposta que vêm com o zylos: (chave, descrição). Os dos mods vão pelo nome.
pub const ESTILOS: [(&str, &str); 2] = [
    ("conciso", "respostas curtas e diretas"),
    ("explicativo", "explica o porquê e os passos"),
];

/// Os interruptores da conversa: (chave no gateway, comando, rótulo).
pub const INTERRUPTORES: [(&str, &str, &str); 3] = [
    ("web", "/web", "busca na web"),
    ("pesquisa_profunda", "/pesquisa", "pesquisa profunda"),
    ("conectores", "/conectores", "conectores"),
];

/// O que veio depois de `/rapido`: `Some(Some(true))` liga, `Some(Some(false))` desliga,
/// `Some(None)` volta ao do bot; `None` = não entendi.
pub fn ler_rapido(resto: &str) -> Option<Option<bool>> {
    match resto.trim().to_lowercase().as_str() {
        "" | "sim" | "ligar" | "liga" | "on" => Some(Some(true)),
        "nao" | "não" | "desligar" | "desliga" | "off" => Some(Some(false)),
        t if eh_padrao(t) => Some(None),
        _ => None,
    }
}

/// O aviso de custo do modo rápido.
pub const AVISO_RAPIDO: &str = "Modo rápido ligado: onde o provedor oferece (Anthropic e OpenAI), cada token custa mais, em geral o dobro ou mais. Nos outros provedores a mensagem sai no normal.";

fn eh_padrao(t: &str) -> bool {
    matches!(
        t.to_lowercase().as_str(),
        "padrao" | "padrão" | "do bot" | "default"
    )
}

/// Lê `/modelo`, `/esforco` e `/raciocinio` no começo da mensagem. Outro texto = `None` (vai
/// como mensagem normal; `/plano` e `/modo` seguem para o F37.4).
pub fn comando(texto: &str) -> Option<Comando> {
    let t = texto.trim();
    let (cabeca, resto) = match t.split_once(char::is_whitespace) {
        Some((c, r)) => (c, r.trim()),
        None => (t, ""),
    };
    match cabeca.to_lowercase().as_str() {
        "/modelo" | "/model" => Some(if resto.is_empty() {
            Comando::ListarModelos
        } else if eh_padrao(resto) {
            Comando::Modelo(None)
        } else {
            Comando::Modelo(Some(resto.to_string()))
        }),
        "/esforco" | "/esforço" | "/raciocinio" | "/raciocínio" | "/effort" => {
            Some(if resto.is_empty() {
                Comando::ListarNiveis
            } else if eh_padrao(resto) {
                Comando::Raciocinio(None)
            } else {
                Comando::Raciocinio(Some(resto.to_string()))
            })
        }
        "/rapido" | "/rápido" | "/fast" => ler_rapido(resto).map(Comando::Rapido),
        "/estilo" | "/style" => Some(Comando::Estilo(if resto.is_empty() {
            None
        } else if eh_padrao(resto) {
            Some(None)
        } else {
            // Pode ser o estilo de um mod: quem confere o nome é o gateway.
            Some(Some(resto.to_lowercase()))
        })),
        "/web" | "/pesquisa" | "/conectores" => {
            let chave = INTERRUPTORES
                .iter()
                .find(|(_, c, _)| *c == cabeca.to_lowercase())
                .map(|(k, _, _)| *k)?;
            if resto.is_empty() {
                Some(Comando::Interruptor(chave, None))
            } else {
                ler_rapido(resto).map(|v| Comando::Interruptor(chave, Some(v)))
            }
        }
        _ => None,
    }
}

/// O nível pelo nome que a pessoa digitou (`alto`, `Máximo`, `muito alto`, `xhigh`).
pub fn achar_nivel(pedido: &str) -> Option<&'static str> {
    let p = pedido.trim().to_lowercase().replace([' ', '-'], "_");
    let chave = match p.as_str() {
        "baixo" | "low" | "minimo" | "mínimo" => "baixo",
        "medio" | "médio" | "medium" => "medio",
        "alto" | "high" => "alto",
        "muito_alto" | "xhigh" | "extra" => "muito_alto",
        "maximo" | "máximo" | "max" => "maximo",
        _ => return None,
    };
    Some(chave)
}

/// O rótulo de um nível, pela lista do gateway; fora da lista, a própria chave.
pub fn rotulo_nivel(niveis: &[crate::contrato::Nivel], chave: &str) -> String {
    niveis
        .iter()
        .find(|n| n.chave == chave)
        .map(|n| n.rotulo.clone())
        .unwrap_or_else(|| chave.to_string())
}

/// "baixo, médio, alto, muito alto e máximo", pela lista do gateway.
fn lista_de_niveis(niveis: &[crate::contrato::Nivel]) -> String {
    let r: Vec<&str> = niveis.iter().map(|n| n.rotulo.as_str()).collect();
    match r.split_last() {
        Some((u, [])) => u.to_string(),
        Some((u, resto)) => format!("{} e {u}", resto.join(", ")),
        None => String::new(),
    }
}

/// Acha o modelo pelo que a pessoa digitou: o alvo exato (`anthropic/claude-opus-5-5`), o nome
/// do modelo exato (`claude-opus-5-5`) ou, se só um modelo contém o texto, esse.
pub fn achar_modelo<'a>(lista: &'a [Modelo], pedido: &str) -> Result<&'a Modelo, String> {
    let p = pedido.trim().to_lowercase();
    if let Some(m) = lista.iter().find(|m| m.alvo.to_lowercase() == p) {
        return Ok(m);
    }
    let exatos: Vec<&Modelo> = lista
        .iter()
        .filter(|m| m.modelo.to_lowercase() == p)
        .collect();
    if exatos.len() == 1 {
        return Ok(exatos[0]);
    }
    let parecidos: Vec<&Modelo> = if exatos.is_empty() {
        lista
            .iter()
            .filter(|m| m.alvo.to_lowercase().contains(&p))
            .collect()
    } else {
        exatos
    };
    match parecidos.as_slice() {
        [um] => Ok(um),
        [] => Err(format!(
            "Não achei o modelo \"{pedido}\". Digite /modelo para ver a lista."
        )),
        varios => Err(format!(
            "\"{pedido}\" combina com {} modelos ({}). Escreva o nome inteiro.",
            varios.len(),
            varios
                .iter()
                .take(5)
                .map(|m| m.alvo.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Custo de referência de um modelo: entrada + saída por milhão (o que pesa numa conversa).
fn custo_ref(m: &Modelo) -> Option<f64> {
    Some(m.entrada_por_milhao_usd? + m.saida_por_milhao_usd?)
}

/// O aviso que aparece embaixo do seletor. `None` = nada a dizer (é o do bot, sem raciocínio
/// pesado).
pub fn aviso_de_custo(
    lista: &[Modelo],
    escolhido: Option<&str>,
    raciocinio: Option<&str>,
) -> Option<String> {
    let mut avisos = Vec::new();
    let do_bot = lista.iter().find(|m| m.do_bot);
    let escolhido = escolhido.filter(|a| do_bot.is_none_or(|d| d.alvo != *a));
    if let Some(alvo) = escolhido {
        let novo = lista.iter().find(|m| m.alvo == alvo);
        match (do_bot.and_then(custo_ref), novo.and_then(custo_ref)) {
            (Some(a), Some(b)) if a > 0.0 && b > a * 1.05 => avisos.push(format!(
                "Este modelo custa cerca de {:.1} vezes o do bot por mensagem.",
                b / a
            )),
            (Some(a), Some(b)) if a > 0.0 && b < a * 0.95 => avisos.push(format!(
                "Este modelo é mais barato que o do bot (cerca de {:.0}% do preço), mas pode errar mais.",
                b / a * 100.0
            )),
            (_, None) => avisos.push(
                "O zylos não sabe o preço deste modelo (falta na tabela de preços): confira no provedor antes de usar muito."
                    .to_string(),
            ),
            _ => {}
        }
        avisos.push(
            "Trocar de modelo no meio da conversa perde o cache do provedor: a próxima mensagem sai a preço cheio."
                .to_string(),
        );
    }
    if matches!(raciocinio, Some("muito_alto" | "maximo")) {
        avisos.push(
            "Raciocínio muito alto ou máximo gasta bem mais tokens e demora mais. Use para problemas difíceis."
                .to_string(),
        );
    }
    (!avisos.is_empty()).then(|| avisos.join(" "))
}

fn rotulo_interruptor(chave: &str) -> &'static str {
    INTERRUPTORES
        .iter()
        .find(|(k, _, _)| *k == chave)
        .map(|(_, _, r)| *r)
        .unwrap_or("o interruptor")
}

/// O estado dos interruptores (de um só, ou de todos), em texto para o chat.
pub fn texto_interruptores(m: &serde_json::Map<String, Value>, so: Option<&str>) -> String {
    INTERRUPTORES
        .iter()
        .filter(|(k, _, _)| so.is_none_or(|s| s == *k))
        .map(|(k, c, r)| {
            let estado = match m.get(*k).and_then(Value::as_bool) {
                Some(true) => "sim",
                Some(false) => "não",
                None => "como o bot",
            };
            format!("{r}: {estado} ({c} sim, {c} nao, {c} padrao)")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Texto da resposta a `/modelo` sem nada: o atual e a lista por provedor.
pub fn texto_da_lista(lista: &[Modelo], escolhido: Option<&str>) -> String {
    if lista.is_empty() {
        return "Nenhum modelo disponível: configure um provedor com chave em Configurações."
            .into();
    }
    let atual = escolhido
        .map(str::to_string)
        .or_else(|| {
            lista
                .iter()
                .find(|m| m.do_bot)
                .map(|m| format!("{} (do bot)", m.alvo))
        })
        .unwrap_or_else(|| "o do bot".into());
    let mut s = format!("Modelo atual: {atual}.\nModelos disponíveis:");
    let mut provedor = "";
    for m in lista {
        if m.provedor != provedor {
            provedor = &m.provedor;
            s.push_str(&format!("\n• {provedor}:"));
        }
        let preco = match (m.entrada_por_milhao_usd, m.saida_por_milhao_usd) {
            (Some(e), Some(o)) => format!(" (US$ {e}/{o} por milhão)"),
            _ => String::new(),
        };
        s.push_str(&format!(" {}{preco};", m.modelo));
    }
    s.push_str("\nPara trocar: /modelo nome. Para voltar: /modelo padrao.");
    s
}

/// A escolha atual do chat (por bot) e a lista do gateway.
#[derive(Clone, Copy)]
pub struct Escolha {
    pub bot: RwSignal<Option<String>>,
    pub modelo: RwSignal<Option<String>>,
    pub raciocinio: RwSignal<Option<String>>,
    pub lista: RwSignal<Vec<Modelo>>,
    /// Nível padrão do bot (`[modelos] raciocinio`), para mostrar.
    pub raciocinio_do_bot: RwSignal<Option<String>>,
    /// Modo rápido (F37.25); `None` = o do bot.
    pub rapido: RwSignal<Option<bool>>,
    /// Interruptores da conversa (F37.27): chave -> ligado; ausente = o do bot.
    pub interruptores: RwSignal<serde_json::Map<String, Value>>,
    /// Estilo das respostas (F37.22); `None` = o do bot.
    pub estilo: RwSignal<Option<String>>,
}

fn ler_local_estilo(bot: &str) -> Option<String> {
    let st = web_sys::window().and_then(|w| w.local_storage().ok().flatten())?;
    let t = st.get_item(&format!("{CHAVE_LOCAL}{bot}")).ok().flatten()?;
    serde_json::from_str::<Value>(&t).ok()?["estilo"]
        .as_str()
        .map(str::to_string)
}

fn ler_local_interruptores(bot: &str) -> serde_json::Map<String, Value> {
    let Some(st) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return Default::default();
    };
    st.get_item(&format!("{CHAVE_LOCAL}{bot}"))
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["interruptores"].as_object().cloned())
        .unwrap_or_default()
}

fn ler_local_rapido(bot: &str) -> Option<bool> {
    let st = web_sys::window().and_then(|w| w.local_storage().ok().flatten())?;
    let t = st.get_item(&format!("{CHAVE_LOCAL}{bot}")).ok().flatten()?;
    serde_json::from_str::<Value>(&t).ok()?["rapido"].as_bool()
}

const CHAVE_LOCAL: &str = "zylos.chat.escolha.";

fn ler_local(bot: &str) -> (Option<String>, Option<String>) {
    let Some(st) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return (None, None);
    };
    let Some(v) = st
        .get_item(&format!("{CHAVE_LOCAL}{bot}"))
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return (None, None);
    };
    let s = |k: &str| v[k].as_str().map(str::to_string);
    (s("modelo"), s("raciocinio"))
}

fn gravar_local(
    bot: &str,
    modelo: Option<&str>,
    raciocinio: Option<&str>,
    rapido: Option<bool>,
    interruptores: &serde_json::Map<String, Value>,
    estilo: Option<&str>,
) {
    if let Some(st) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let v = serde_json::json!({"modelo": modelo, "raciocinio": raciocinio, "rapido": rapido, "interruptores": interruptores, "estilo": estilo});
        let _ = st.set_item(&format!("{CHAVE_LOCAL}{bot}"), &v.to_string());
    }
}

/// A escolha guardada no envio de uma mensagem ([`Escolha::agora`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EscolhaFixa {
    pub modelo: Option<String>,
    pub raciocinio: Option<String>,
    pub rapido: Option<bool>,
    pub interruptores: serde_json::Map<String, Value>,
    pub estilo: Option<String>,
    /// O modelo que responde (o escolhido ou o do bot), para mostrar na resposta.
    pub nome: Option<String>,
}

impl EscolhaFixa {
    /// Põe `modelo` e `raciocinio` no corpo do `executar` (só o que foi escolhido).
    pub fn aplicar(&self, corpo: &mut Value) {
        if let Some(m) = &self.modelo {
            corpo["modelo"] = Value::String(m.clone());
        }
        if let Some(r) = &self.raciocinio {
            corpo["raciocinio"] = Value::String(r.clone());
        }
        if let Some(r) = self.rapido {
            corpo["rapido"] = Value::Bool(r);
        }
        if !self.interruptores.is_empty() {
            corpo["interruptores"] = Value::Object(self.interruptores.clone());
        }
        if let Some(e) = &self.estilo {
            corpo["estilo"] = Value::String(e.clone());
        }
    }
}

impl Escolha {
    pub fn nova() -> Self {
        Escolha {
            bot: RwSignal::new(None),
            modelo: RwSignal::new(None),
            raciocinio: RwSignal::new(None),
            lista: RwSignal::new(Vec::new()),
            raciocinio_do_bot: RwSignal::new(None),
            rapido: RwSignal::new(None),
            interruptores: RwSignal::new(Default::default()),
            estilo: RwSignal::new(None),
        }
    }

    /// Troca de bot: lê a escolha guardada dele e pede a lista ao gateway.
    pub fn trocar_bot(self, bot: Option<String>) {
        if self.bot.get_untracked() == bot {
            return;
        }
        self.bot.set(bot.clone());
        self.lista.set(Vec::new());
        self.raciocinio_do_bot.set(None);
        let Some(b) = bot else {
            self.modelo.set(None);
            self.raciocinio.set(None);
            self.rapido.set(None);
            self.interruptores.set(Default::default());
            self.estilo.set(None);
            return;
        };
        let (m, r) = ler_local(&b);
        self.modelo.set(m);
        self.raciocinio.set(r);
        self.rapido.set(ler_local_rapido(&b));
        self.interruptores.set(ler_local_interruptores(&b));
        self.estilo.set(ler_local_estilo(&b));
        self.recarregar();
    }

    pub fn recarregar(self) {
        let Some(b) = self.bot.get_untracked() else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/modelos?bot={}", crate::auth::url_encode(&b));
            let r = crate::gateway_http::get_json::<Value>(&caminho).await;
            // O componente pode ter sumido, ou o bot pode ter mudado, durante a espera.
            if self.bot.try_get_untracked().flatten().as_deref() != Some(b.as_str()) {
                return;
            }
            match r {
                Ok(v) => {
                    let lista: Vec<Modelo> =
                        serde_json::from_value(v["modelos"].clone()).unwrap_or_default();
                    // Modelo guardado que saiu da lista (provedor sem chave, modelo
                    // aposentado): volta ao do bot em vez de falhar na próxima mensagem.
                    let sumiu =
                        self.modelo.try_get_untracked().flatten().is_some_and(|m| {
                            !lista.is_empty() && !lista.iter().any(|x| x.alvo == m)
                        });
                    self.lista.try_set(lista);
                    self.raciocinio_do_bot
                        .try_set(v["bot"]["raciocinio"].as_str().map(str::to_string));
                    if sumiu {
                        self.modelo.try_set(None);
                        self.guardar();
                    }
                }
                // Gateway sem `/modelos` (antigo): o seletor só mostra o padrão.
                Err(_) => {
                    self.lista.try_set(Vec::new());
                }
            }
        });
    }

    fn guardar(self) {
        if let Some(b) = self.bot.try_get_untracked().flatten() {
            gravar_local(
                &b,
                self.modelo.try_get_untracked().flatten().as_deref(),
                self.raciocinio.try_get_untracked().flatten().as_deref(),
                self.rapido.try_get_untracked().flatten(),
                &self.interruptores.try_get_untracked().unwrap_or_default(),
                self.estilo.try_get_untracked().flatten().as_deref(),
            );
        }
    }

    /// A escolha deste momento, para a mensagem que está saindo: trocar o seletor enquanto
    /// ela roda não muda o que foi pedido nem o nome mostrado na resposta.
    pub fn agora(self) -> EscolhaFixa {
        EscolhaFixa {
            modelo: self.modelo.get_untracked(),
            raciocinio: self.raciocinio.get_untracked(),
            rapido: self.rapido.get_untracked(),
            interruptores: self.interruptores.get_untracked(),
            estilo: self.estilo.get_untracked(),
            nome: self.nome_atual(),
        }
    }

    pub fn definir_modelo(self, alvo: Option<String>) {
        self.modelo.set(alvo);
        self.guardar();
    }

    pub fn definir_raciocinio(self, nivel: Option<String>) {
        self.raciocinio.set(nivel);
        self.guardar();
    }

    /// Como [`Escolha::nome_atual`], acompanhando as mudanças (para a barra de status).
    pub fn nome_atual_reativo(self) -> Option<String> {
        self.modelo.get().or_else(|| {
            self.lista
                .with(|l| l.iter().find(|m| m.do_bot).map(|m| m.alvo.clone()))
        })
    }

    /// O nome do modelo para mostrar na mensagem (o escolhido ou o do bot).
    pub fn nome_atual(self) -> Option<String> {
        self.modelo.get_untracked().or_else(|| {
            self.lista
                .with_untracked(|l| l.iter().find(|m| m.do_bot).map(|m| m.alvo.clone()))
        })
    }

    /// Executa um comando com barra. Devolve o texto que aparece no chat.
    pub fn executar(self, c: Comando) -> String {
        match c {
            Comando::ListarModelos => self
                .lista
                .with_untracked(|l| texto_da_lista(l, self.modelo.get_untracked().as_deref())),
            Comando::Modelo(None) => {
                self.definir_modelo(None);
                "Pronto: as próximas mensagens usam o modelo do bot.".into()
            }
            Comando::Modelo(Some(pedido)) => {
                let achado = self.lista.with_untracked(|l| {
                    // Sem lista (gateway antigo ou provedor que não lista): aceita o nome
                    // inteiro `provedor/modelo` como foi digitado; o gateway confere.
                    if l.is_empty() && pedido.contains('/') {
                        return Ok(pedido.trim().to_string());
                    }
                    achar_modelo(l, &pedido).map(|m| m.alvo.clone())
                });
                match achado {
                    Ok(alvo) => {
                        self.definir_modelo(Some(alvo.clone()));
                        let aviso = self.lista.with_untracked(|l| {
                            aviso_de_custo(
                                l,
                                Some(&alvo),
                                self.raciocinio.get_untracked().as_deref(),
                            )
                        });
                        format!(
                            "Pronto: as próximas mensagens usam {alvo}.{}",
                            aviso.map(|a| format!(" {a}")).unwrap_or_default()
                        )
                    }
                    Err(e) => e,
                }
            }
            Comando::ListarNiveis => {
                let niveis = &crate::contrato::agora().niveis;
                let atual = self
                    .raciocinio
                    .get_untracked()
                    .map(|r| rotulo_nivel(niveis, &r))
                    .unwrap_or_else(|| "padrão do bot".into());
                format!(
                    "Raciocínio atual: {atual}. Níveis: {}. Para trocar: /esforco alto. Para voltar: /esforco padrao.",
                    lista_de_niveis(niveis)
                )
            }
            Comando::Raciocinio(None) => {
                self.definir_raciocinio(None);
                "Pronto: o raciocínio volta ao padrão do bot.".into()
            }
            Comando::Rapido(r) => {
                self.rapido.set(r);
                self.guardar();
                match r {
                    Some(true) => format!("Pronto. {AVISO_RAPIDO}"),
                    Some(false) => "Pronto: modo rápido desligado nas próximas mensagens.".into(),
                    None => "Pronto: o modo rápido volta ao padrão do bot.".into(),
                }
            }
            Comando::Estilo(None) => {
                let atual = self
                    .estilo
                    .get_untracked()
                    .unwrap_or_else(|| "padrão do bot".into());
                let lista = ESTILOS
                    .iter()
                    .map(|(k, d)| format!("{k} ({d})"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Estilo atual: {atual}. Estilos: {lista}. Os estilos dos mods também valem, pelo nome. Para trocar: /estilo conciso. Para voltar: /estilo padrao.")
            }
            Comando::Estilo(Some(e)) => {
                self.estilo.set(e.clone());
                self.guardar();
                match e {
                    Some(e) => format!("Pronto: respostas no estilo {e}."),
                    None => "Pronto: o estilo volta ao padrão do bot.".into(),
                }
            }
            Comando::Interruptor(chave, None) => self
                .interruptores
                .with_untracked(|m| texto_interruptores(m, Some(chave))),
            Comando::Interruptor(chave, Some(v)) => {
                let web_desligada = self
                    .interruptores
                    .with_untracked(|m| m.get("web") == Some(&Value::Bool(false)));
                if chave == "pesquisa_profunda" && v == Some(true) && web_desligada {
                    return "A pesquisa profunda precisa da busca na web. Ligue antes com /web sim."
                        .into();
                }
                let mut extra = "";
                if chave == "web" && v == Some(false) {
                    let tinha = self
                        .interruptores
                        .with_untracked(|m| m.get("pesquisa_profunda") == Some(&Value::Bool(true)));
                    if tinha {
                        extra = " A pesquisa profunda também foi desligada, porque precisa da web.";
                    }
                    self.interruptores.update(|m| {
                        m.remove("pesquisa_profunda");
                    });
                }
                self.interruptores.update(|m| match v {
                    Some(b) => {
                        m.insert(chave.to_string(), Value::Bool(b));
                    }
                    None => {
                        m.remove(chave);
                    }
                });
                self.guardar();
                let rotulo = rotulo_interruptor(chave);
                match v {
                    Some(true) => format!("Pronto: as próximas mensagens usam {rotulo}."),
                    Some(false) => {
                        format!("Pronto: as próximas mensagens ficam sem {rotulo}.{extra}")
                    }
                    None => format!("Pronto: volta ao padrão do bot ({rotulo})."),
                }
            }
            Comando::Raciocinio(Some(p)) => match achar_nivel(&p) {
                Some(n) => {
                    self.definir_raciocinio(Some(n.to_string()));
                    let aviso = matches!(n, "muito_alto" | "maximo")
                        .then_some(" Isso gasta bem mais tokens e demora mais.")
                        .unwrap_or_default();
                    format!(
                        "Pronto: raciocínio {}.{aviso}",
                        rotulo_nivel(&crate::contrato::agora().niveis, n)
                    )
                }
                None => format!(
                    "Não conheço o nível \"{p}\". Use um destes: {}.",
                    lista_de_niveis(&crate::contrato::agora().niveis)
                ),
            },
        }
    }
}

/// A barra acima da caixa de mensagem: modelo, raciocínio e o aviso de custo.
#[component]
pub fn SeletorModelo(escolha: Escolha) -> impl IntoView {
    let opcoes_modelo = move || {
        let lista = escolha.lista.get();
        let atual = escolha.modelo.get();
        let do_bot = lista
            .iter()
            .find(|m| m.do_bot)
            .map(|m| format!("Do bot ({})", m.modelo))
            .unwrap_or_else(|| "Do bot".into());
        let mut grupos: Vec<(String, Vec<Modelo>)> = Vec::new();
        for m in lista {
            match grupos.iter_mut().find(|(p, _)| *p == m.provedor) {
                Some((_, v)) => v.push(m),
                None => grupos.push((m.provedor.clone(), vec![m])),
            }
        }
        let grupos = grupos
            .into_iter()
            .map(|(p, ms)| {
                let itens = ms
                    .into_iter()
                    .map(|m| {
                        let sel = atual.as_deref() == Some(m.alvo.as_str());
                        let preco = match (m.entrada_por_milhao_usd, m.saida_por_milhao_usd) {
                            (Some(e), Some(o)) => format!(" · US$ {e}/{o}"),
                            _ => String::new(),
                        };
                        view! { <option value=m.alvo.clone() selected=sel>{format!("{}{preco}", m.modelo)}</option> }
                    })
                    .collect_view();
                view! { <optgroup label=p>{itens}</optgroup> }
            })
            .collect_view();
        view! {
            <option value="" selected=atual.is_none()>{do_bot}</option>
            {grupos}
        }
    };
    let opcoes_nivel = move || {
        let atual = escolha.raciocinio.get();
        let contrato = crate::contrato::atual();
        let do_bot = escolha
            .raciocinio_do_bot
            .get()
            .map(|r| format!("Padrão do bot ({})", rotulo_nivel(&contrato.niveis, &r)))
            .unwrap_or_else(|| "Padrão do bot".into());
        let itens = contrato
            .niveis
            .iter()
            .map(|n| {
                let sel = atual.as_deref() == Some(n.chave.as_str());
                view! { <option value=n.chave.clone() selected=sel>{n.rotulo.clone()}</option> }
            })
            .collect_view();
        view! {
            <option value="" selected=atual.is_none()>{do_bot}</option>
            {itens}
        }
    };
    let aviso = move || {
        let lista = escolha.lista.get();
        aviso_de_custo(
            &lista,
            escolha.modelo.get().as_deref(),
            escolha.raciocinio.get().as_deref(),
        )
    };
    view! {
        <div class="model-picker" role="group" aria-label={crate::t!("Modelo e raciocínio", "Model and reasoning")}>
            <label class="model-picker-item">
                <i class="ph ph-robot" aria-hidden="true"></i>
                <select
                    class="input input-sm"
                    aria-label={crate::t!("Modelo", "Model")}
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        escolha.definir_modelo((!v.is_empty()).then_some(v));
                    }
                >{opcoes_modelo}</select>
            </label>
            <label class="model-picker-item">
                <i class="ph ph-brain" aria-hidden="true"></i>
                <select
                    class="input input-sm"
                    aria-label={crate::t!("Raciocínio", "Reasoning")}
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        escolha.definir_raciocinio((!v.is_empty()).then_some(v));
                    }
                >{opcoes_nivel}</select>
            </label>
            {move || aviso().map(|a| view! { <p class="model-picker-warning" role="status"><i class="ph ph-warning" aria-hidden="true"></i> " " {a}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(alvo: &str, preco: Option<(f64, f64)>, do_bot: bool) -> Modelo {
        let (p, n) = alvo.split_once('/').unwrap();
        Modelo {
            alvo: alvo.into(),
            provedor: p.into(),
            modelo: n.into(),
            entrada_por_milhao_usd: preco.map(|x| x.0),
            saida_por_milhao_usd: preco.map(|x| x.1),
            do_bot,
            reserva: false,
        }
    }

    fn lista() -> Vec<Modelo> {
        vec![
            m("anthropic/claude-sonnet-5-5", Some((2.0, 10.0)), true),
            m("anthropic/claude-opus-5-5", Some((4.0, 20.0)), false),
            m("anthropic/claude-haiku-5-5", Some((0.1, 0.5)), false),
            m("ghostcli/claude-opus-5-5", None, false),
            m("ollama/qwen3:8b", None, false),
        ]
    }

    #[test]
    fn comandos_dos_interruptores() {
        assert_eq!(
            comando("/web nao"),
            Some(Comando::Interruptor("web", Some(Some(false))))
        );
        assert_eq!(
            comando("/pesquisa"),
            Some(Comando::Interruptor("pesquisa_profunda", None))
        );
        assert_eq!(
            comando("/conectores padrao"),
            Some(Comando::Interruptor("conectores", Some(None)))
        );
        let mut m = serde_json::Map::new();
        m.insert("web".into(), Value::Bool(false));
        let t = texto_interruptores(&m, None);
        assert!(t.contains("busca na web: não") && t.contains("conectores: como o bot"));
        let mut c = serde_json::json!({});
        EscolhaFixa {
            interruptores: m,
            ..Default::default()
        }
        .aplicar(&mut c);
        assert_eq!(c["interruptores"]["web"], false);
    }

    #[test]
    fn comando_estilo() {
        assert_eq!(comando("/estilo"), Some(Comando::Estilo(None)));
        assert_eq!(
            comando("/estilo Conciso"),
            Some(Comando::Estilo(Some(Some("conciso".into()))))
        );
        assert_eq!(comando("/estilo padrao"), Some(Comando::Estilo(Some(None))));
        // O nome que não vem com o zylos pode ser de um mod: vai ao gateway.
        assert_eq!(
            comando("/estilo Poetico"),
            Some(Comando::Estilo(Some(Some("poetico".into()))))
        );
    }

    #[test]
    fn comando_rapido() {
        assert_eq!(comando("/rapido"), Some(Comando::Rapido(Some(true))));
        assert_eq!(comando("/rápido não"), Some(Comando::Rapido(Some(false))));
        assert_eq!(comando("/fast padrao"), Some(Comando::Rapido(None)));
        assert_eq!(comando("/rapido talvez"), None);
        let mut c = serde_json::json!({});
        EscolhaFixa {
            rapido: Some(true),
            ..Default::default()
        }
        .aplicar(&mut c);
        assert_eq!(c["rapido"], true);
    }

    #[test]
    fn le_os_comandos() {
        assert_eq!(comando("/modelo"), Some(Comando::ListarModelos));
        assert_eq!(
            comando("  /MODELO   opus "),
            Some(Comando::Modelo(Some("opus".into())))
        );
        assert_eq!(comando("/modelo padrão"), Some(Comando::Modelo(None)));
        assert_eq!(comando("/esforco"), Some(Comando::ListarNiveis));
        assert_eq!(
            comando("/esforço máximo"),
            Some(Comando::Raciocinio(Some("máximo".into())))
        );
        assert_eq!(
            comando("/raciocinio padrao"),
            Some(Comando::Raciocinio(None))
        );
        // Os do F37.4 e o texto normal passam direto.
        assert_eq!(comando("/plano arrume o README"), None);
        assert_eq!(comando("/modo manual"), None);
        assert_eq!(comando("/modelos"), None);
        assert_eq!(comando("qual /modelo usar?"), None);
    }

    #[test]
    fn acha_modelo_pelo_nome() {
        let l = lista();
        assert_eq!(
            achar_modelo(&l, "anthropic/claude-opus-5-5").unwrap().alvo,
            "anthropic/claude-opus-5-5"
        );
        assert_eq!(
            achar_modelo(&l, "haiku").unwrap().alvo,
            "anthropic/claude-haiku-5-5"
        );
        assert_eq!(
            achar_modelo(&l, "qwen3:8b").unwrap().alvo,
            "ollama/qwen3:8b"
        );
        // Mesmo nome em dois provedores: pede o nome inteiro.
        let e = achar_modelo(&l, "claude-opus-5-5").unwrap_err();
        assert!(e.contains("2 modelos"), "{e}");
        assert!(achar_modelo(&l, "gpt-9").unwrap_err().contains("Não achei"));
    }

    #[test]
    fn niveis_em_portugues() {
        assert_eq!(achar_nivel("Máximo"), Some("maximo"));
        assert_eq!(achar_nivel("muito alto"), Some("muito_alto"));
        assert_eq!(achar_nivel("médio"), Some("medio"));
        assert_eq!(achar_nivel("enorme"), None);
        let niveis = crate::contrato::exemplo().niveis;
        assert_eq!(rotulo_nivel(&niveis, "muito_alto"), "muito alto");
        assert_eq!(rotulo_nivel(&niveis, "novo"), "novo");
        assert_eq!(
            lista_de_niveis(&niveis),
            "baixo, médio, alto, muito alto e máximo"
        );
    }

    #[test]
    fn aviso_de_custo_compara_com_o_do_bot() {
        let l = lista();
        assert_eq!(aviso_de_custo(&l, None, None), None);
        let a = aviso_de_custo(&l, Some("anthropic/claude-opus-5-5"), None).unwrap();
        assert!(a.contains("2.0 vezes"), "{a}");
        assert!(a.contains("cache"), "{a}");
        let a = aviso_de_custo(&l, Some("anthropic/claude-haiku-5-5"), None).unwrap();
        assert!(a.contains("mais barato"), "{a}");
        let a = aviso_de_custo(&l, Some("ollama/qwen3:8b"), None).unwrap();
        assert!(a.contains("não sabe o preço"), "{a}");
        let a = aviso_de_custo(&l, None, Some("maximo")).unwrap();
        assert!(a.contains("mais tokens"), "{a}");
        assert_eq!(aviso_de_custo(&l, None, Some("baixo")), None);
    }

    #[test]
    fn lista_em_texto() {
        let t = texto_da_lista(&lista(), None);
        assert!(
            t.starts_with("Modelo atual: anthropic/claude-sonnet-5-5 (do bot)."),
            "{t}"
        );
        assert!(t.contains("• ollama: qwen3:8b;"), "{t}");
        assert!(t.contains("claude-opus-5-5 (US$ 4/20 por milhão)"), "{t}");
        assert!(texto_da_lista(&[], None).contains("Nenhum modelo"));
    }
}
