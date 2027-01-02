//! Projetos com coordenador (fase F31, item 31.7; barra de conversas da F32 32.10).
//!
//! Cada projeto tem um chat principal com o coordenador, conversas paralelas com estado
//! (trabalhando, precisa de você, pronta para revisão, concluída, falhou, parada, arquivada) e
//! cartões de decisão com uma opção recomendada. A biblioteca (31.10), as agendadas (31.11) e o
//! formulário de projeto novo (31.13) vêm do módulo `extras`. Ao abrir um projeto o painel avisa o gateway que a
//! pessoa voltou (`/presenca`) e mostra o resumo do que aconteceu enquanto ela estava fora.
//!
//! Fala com `/api/v1/projetos`. As funções puras ([`ordenar_conversas`], [`progresso`],
//! [`nome_do_autor`], [`botoes_do_cartao`], [`selo_do_projeto`]) são testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

/// De quanto em quanto tempo o painel aberto se atualiza.
const PERIODO_SEGUNDOS: u64 = 3;

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn posicao_do_estado(ordem: &[String], e: &str) -> usize {
    ordem.iter().position(|x| x == e).unwrap_or(ordem.len())
}

/// As conversas na ordem da barra: por estado, na ordem que o gateway manda no contrato
/// (primeiro o que espera a pessoa, por último o que acabou) e, dentro dele, a mais recente
/// primeiro.
pub fn ordenar_conversas(ordem: &[String], cs: &[Value]) -> Vec<Value> {
    let mut v = cs.to_vec();
    v.sort_by(|a, b| {
        posicao_do_estado(ordem, a["estado"].as_str().unwrap_or_default())
            .cmp(&posicao_do_estado(
                ordem,
                b["estado"].as_str().unwrap_or_default(),
            ))
            .then_with(|| txt(&b["atualizada_em"]).cmp(&txt(&a["atualizada_em"])))
    });
    v
}

/// Estados oferecidos no filtro da barra de conversas (42.15): `(valor, rótulo)`.
pub const FILTROS_DE_ESTADO: [(&str, &str); 8] = [
    ("", "Todos os estados"),
    ("precisa_de_voce", "Precisa de você"),
    ("trabalhando", "Trabalhando"),
    ("na_fila", "Na fila"),
    ("pronta_para_revisao", "Pronta para revisão"),
    ("parada", "Parada"),
    ("falhou", "Falhou"),
    ("arquivada", "Arquivada"),
];

/// As conversas que a barra mostra (42.15): só as do estado escolhido (vazio = todos) e,
/// a menos que a pessoa peça, sem as concluídas nem as arquivadas (31.12). Escolher o estado
/// "arquivada" já é pedir por elas. A conversa aberta sempre aparece.
pub fn filtrar_conversas(
    cs: Vec<Value>,
    estado: &str,
    mostrar_concluidas: bool,
    mostrar_arquivadas: bool,
    aberta: Option<u64>,
) -> Vec<Value> {
    cs.into_iter()
        .filter(|c| {
            if aberta.is_some() && c["id"].as_u64() == aberta {
                return true;
            }
            let e = c["estado"].as_str().unwrap_or_default();
            if e == "concluida" && !mostrar_concluidas {
                return false;
            }
            if e == "arquivada" && !mostrar_arquivadas && estado != "arquivada" {
                return false;
            }
            estado.is_empty() || e == estado
        })
        .collect()
}

/// Classe CSS do selo de estado.
pub fn classe_do_estado(e: &str) -> &'static str {
    match e {
        "precisa_de_voce" => "projeto-estado projeto-estado-voce",
        "pronta_para_revisao" => "projeto-estado projeto-estado-revisao",
        "trabalhando" => "projeto-estado projeto-estado-trabalhando",
        "falhou" => "projeto-estado projeto-estado-falhou",
        "concluida" => "projeto-estado projeto-estado-concluida",
        "arquivada" => "projeto-estado projeto-estado-arquivada",
        _ => "projeto-estado",
    }
}

/// (feitos, total) do checklist de uma conversa.
pub fn progresso(checklist: &Value) -> (usize, usize) {
    let itens = checklist.as_array().map(Vec::as_slice).unwrap_or_default();
    let feitos = itens.iter().filter(|i| i["passo"] == "feito").count();
    (feitos, itens.len())
}

/// O checklist em linhas com ✓ feito, ✱ fazendo e ○ pendente.
pub fn linhas_do_checklist(checklist: &Value) -> Vec<String> {
    checklist
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|i| {
            let marca = match i["passo"].as_str() {
                Some("feito") => '✓',
                Some("fazendo") => '✱',
                _ => '○',
            };
            format!("{marca} {}", txt(&i["texto"]))
        })
        .collect()
}

/// Reações rápidas oferecidas como atalho no chat.
pub const REACOES_RAPIDAS: [&str; 3] = ["👍", "✅", "👀"];

/// Agrupa as reações de uma mensagem por emoji, na ordem da primeira aparição.
/// Devolve `(emoji, quantidade_de_autores, a_pessoa_reagiu)`.
pub fn reacoes_agrupadas(m: &Value) -> Vec<(String, usize, bool)> {
    let mut grupos: Vec<(String, usize, bool)> = Vec::new();
    for r in m["reacoes"].as_array().unwrap_or(&Vec::new()) {
        let emoji = txt(&r["emoji"]);
        let pessoa = r["autor"]["tipo"] == "pessoa";
        if let Some(g) = grupos.iter_mut().find(|(e, _, _)| *e == emoji) {
            g.1 += 1;
            g.2 = g.2 || pessoa;
        } else {
            grupos.push((emoji, 1, pessoa));
        }
    }
    grupos
}

/// Marca "editada" quando a mensagem tem `editada_em` não vazio.
pub fn marca_de_editada(m: &Value) -> Option<String> {
    let em = m["editada_em"].as_str().unwrap_or_default();
    if em.is_empty() {
        None
    } else {
        Some(crate::t!("editada", "edited").to_string())
    }
}

/// Anexos de uma mensagem (42.7): `(nome do arquivo, caminho na API da biblioteca)`.
pub fn anexos_da_mensagem(m: &Value, base: &str) -> Vec<(String, String)> {
    m["anexos"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|c| c.as_str())
                .map(|c| {
                    let nome = c.rsplit('/').next().unwrap_or(c).to_string();
                    let partes: Vec<String> = c.split('/').map(crate::auth::url_encode).collect();
                    (nome, format!("{base}/biblioteca/{}", partes.join("/")))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Um instante RFC 3339 no fuso do projeto (42.16): `deslocamento_min` vem do gateway. Texto que
/// não é data dá vazio.
fn no_fuso(em: &str, deslocamento_min: i64, formato: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(em)
        .map(|t| {
            (t.with_timezone(&chrono::Utc) + chrono::Duration::minutes(deslocamento_min))
                .format(formato)
                .to_string()
        })
        .unwrap_or_default()
}

/// "HH:MM" no fuso do projeto.
pub fn hora_no_fuso(em: &str, deslocamento_min: i64) -> String {
    no_fuso(em, deslocamento_min, "%H:%M")
}

/// "DD/MM/AAAA HH:MM" no fuso do projeto.
pub fn data_no_fuso(em: &str, deslocamento_min: i64) -> String {
    no_fuso(em, deslocamento_min, "%d/%m/%Y %H:%M")
}

/// Quem escreveu a mensagem, como aparece no chat.
pub fn nome_do_autor(autor: &Value) -> String {
    match autor["tipo"].as_str() {
        Some("pessoa") => {
            let n = txt(&autor["nome"]);
            if n.is_empty() {
                crate::t!("Você", "You").into()
            } else {
                n
            }
        }
        Some("coordenador") => crate::t!("Coordenador", "Coordinator").into(),
        Some("conversa") => crate::tf!(
            "Conversa #{}",
            "Conversation #{}",
            autor["tarefa"].as_u64().unwrap_or(0)
        ),
        Some("fora") => crate::tf!("De fora ({})", "External ({})", txt(&autor["origem"])),
        _ => "zylos".into(),
    }
}

/// O selo do PR da conversa: texto e classe (a cor segue o que pede ação).
pub fn selo_do_pr(pr: &Value) -> Option<(String, &'static str)> {
    let n = pr["numero"].as_u64()?;
    let (extra, classe) = match (
        pr["estado"].as_str().unwrap_or_default(),
        pr["ci"].as_str().unwrap_or_default(),
        pr["revisao"].as_str().unwrap_or_default(),
    ) {
        ("fundido", _, _) => (
            crate::t!("fundido", "merged"),
            "projeto-estado projeto-estado-concluida",
        ),
        ("fechado", _, _) => (crate::t!("fechado", "closed"), "projeto-estado"),
        (_, "vermelho", _) => (
            crate::t!("CI vermelho", "CI red"),
            "projeto-estado projeto-estado-falhou",
        ),
        (_, _, "mudancas") => (
            crate::t!("pediram mudanças", "changes requested"),
            "projeto-estado projeto-estado-voce",
        ),
        (_, "rodando", _) => (
            crate::t!("CI rodando", "CI running"),
            "projeto-estado projeto-estado-trabalhando",
        ),
        (_, "verde", "aprovado") => (
            crate::t!("aprovado", "approved"),
            "projeto-estado projeto-estado-concluida",
        ),
        (_, "verde", _) => (
            crate::t!("CI verde", "CI green"),
            "projeto-estado projeto-estado-revisao",
        ),
        _ => ("", "projeto-estado"),
    };
    Some(if extra.is_empty() {
        (format!("PR #{n}"), classe)
    } else {
        (format!("PR #{n} · {extra}"), classe)
    })
}

/// A conversa já parou e pode ser resolvida pela pessoa?
pub fn pode_concluir(estado: &str) -> bool {
    matches!(estado, "pronta_para_revisao" | "falhou" | "parada")
}

/// A conversa já parou e pode sair da vista (31.12)? O gateway confere de novo.
pub fn pode_arquivar(estado: &str) -> bool {
    pode_concluir(estado) || estado == "concluida"
}

/// Um botão de opção do cartão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Botao {
    pub indice: usize,
    pub rotulo: String,
    pub consequencia: String,
    pub recomendada: bool,
}

/// O nome que a pessoa deu ao projeto; sem ele (projeto antigo), o da pasta.
pub(crate) fn titulo_do_projeto(p: &Value) -> String {
    let titulo = txt(&p["titulo"]);
    if titulo.is_empty() {
        txt(&p["nome"])
    } else {
        titulo
    }
}

/// Os botões do cartão; a recomendada leva ★ no rótulo.
pub fn botoes_do_cartao(c: &Value) -> Vec<Botao> {
    let rec = c["recomendada"].as_u64().unwrap_or(0) as usize;
    c["opcoes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let r = txt(&o["rotulo"]);
            Botao {
                indice: i,
                rotulo: if i == rec { format!("★ {r}") } else { r },
                consequencia: txt(&o["consequencia"]),
                recomendada: i == rec,
            }
        })
        .collect()
}

/// Selo do projeto na lista: quantas conversas precisam da pessoa e cartões abertos.
pub fn selo_do_projeto(p: &Value) -> Option<String> {
    let voce = p["conversas"]["precisa_de_voce"].as_u64().unwrap_or(0);
    let cartoes = p["cartoes_abertos"].as_u64().unwrap_or(0);
    let mut partes = Vec::new();
    if voce > 0 {
        partes.push(crate::tf!(
            "{voce} precisa(m) de você",
            "{voce} need(s) you"
        ));
    }
    if cartoes > 0 {
        partes.push(crate::tf!("{cartoes} cartão(ões)", "{cartoes} card(s)"));
    }
    (!partes.is_empty()).then(|| partes.join(" · "))
}

/// O filtro do chat no formato que o gateway espera.
/// Uma lista do "o que precisa de você" (43.11, dados do F44.11), pronta para a tela.
#[derive(Debug, Clone, PartialEq)]
pub struct ListaPrecisa {
    pub titulo: &'static str,
    /// (título, fonte, conversa da fonte quando é uma conversa deste projeto).
    pub itens: Vec<(String, String, Option<u64>)>,
    pub a_mais: usize,
}

/// As três listas de `GET .../precisa-de-mim` (`listas`); vazio quando nada espera a pessoa.
pub fn listas_do_precisa(listas: &Value) -> Vec<ListaPrecisa> {
    let titulos = [
        (
            "resposta",
            crate::t!("A quem você deve resposta", "Who is waiting for your reply"),
        ),
        (
            "decisao",
            crate::t!("O que espera sua decisão", "What waits for your decision"),
        ),
        ("mudanca", crate::t!("O que mudou", "What changed")),
    ];
    let r: Vec<ListaPrecisa> = titulos
        .iter()
        .enumerate()
        .map(|(k, &(chave, titulo))| ListaPrecisa {
            titulo,
            itens: listas[chave]
                .as_array()
                .map(|v| {
                    v.iter()
                        .map(|i| {
                            let fonte = txt(&i["fonte"]);
                            let conversa = fonte
                                .rsplit_once("/conversas/")
                                .and_then(|(_, n)| n.parse().ok());
                            (txt(&i["titulo"]), fonte, conversa)
                        })
                        .collect()
                })
                .unwrap_or_default(),
            a_mais: listas["a_mais"][k].as_u64().unwrap_or(0) as usize,
        })
        .collect();
    if r.iter().all(|l| l.itens.is_empty()) {
        return Vec::new();
    }
    r
}

/// O que abrir em `projeto`: `<nome>`, `<nome>/<conversa>` ou `<nome>/<conversa>/<mensagem>`
/// (79.9), com a conversa vazia no chat principal.
fn ler_destino(id: &str) -> (String, Option<u64>, Option<u64>) {
    let mut partes = id.split('/');
    let nome = partes.next().unwrap_or_default().to_string();
    let conversa = partes.next().and_then(|n| n.parse().ok());
    let mensagem = partes.next().and_then(|n| n.parse().ok());
    (nome, conversa, mensagem)
}

fn filtro_do_chat(f: Option<u64>) -> String {
    f.map(|n| n.to_string())
        .unwrap_or_else(|| "principal".into())
}

/// Quantas mensagens a conversa pede de cada vez (F39.43).
const MENSAGENS_POR_PAGINA: usize = 200;

/// `antigas` seguidas das `novas`; a mensagem que está nas duas fica só uma vez, na versão nova.
fn juntar(mut antigas: Vec<Value>, novas: Vec<Value>) -> Vec<Value> {
    let repetidas: std::collections::HashSet<u64> =
        novas.iter().filter_map(|m| m["id"].as_u64()).collect();
    antigas.retain(|m| m["id"].as_u64().is_none_or(|id| !repetidas.contains(&id)));
    antigas.extend(novas);
    antigas
}

#[component]
pub fn PainelProjetos() -> impl IntoView {
    let lista = RwSignal::new(Vec::<Value>::new());
    let aberto = RwSignal::new(None::<String>);
    let detalhe = RwSignal::new(None::<Value>);
    let mensagens = RwSignal::new(Vec::<Value>::new());
    // F39.43: páginas anteriores à última, na ordem; ficam enquanto a conversa estiver aberta.
    let antigas = RwSignal::new(Vec::<Value>::new());
    let ha_mais = RwSignal::new(false);
    let conversa = RwSignal::new(None::<u64>);
    // 31.10 e 31.11: `""` são as conversas; as outras abas são blocos do módulo `extras`.
    let aba = RwSignal::new("");
    let filtro_estado = RwSignal::new(String::new());
    let artefatos = RwSignal::new(Vec::<Value>::new());
    let precisa = RwSignal::new(Vec::<ListaPrecisa>::new());
    let comentario = RwSignal::new(String::new());
    // F79.7: `None` enquanto a pessoa não pede para ver.
    let pendencias = RwSignal::new(None::<Vec<Value>>);
    let mostrar_concluidas = RwSignal::new(false);
    let mostrar_arquivadas = RwSignal::new(false);
    let novo_aberto = RwSignal::new(false);
    // Uma vez montado, o formulário só se esconde: fechar sem querer não apaga o que foi escrito.
    let novo_montado = Memo::new(move |antes: Option<&bool>| {
        let agora = novo_aberto.get();
        agora || antes == Some(&true)
    });
    let texto = RwSignal::new(String::new());
    let novo_titulo = RwSignal::new(String::new());
    let passo = RwSignal::new(String::new());
    // `None`: a pessoa não mexeu no campo (não vai no pedido).
    let modelo = RwSignal::new(None::<String>);
    let esforco = RwSignal::new(None::<String>);
    let msg_voltar = RwSignal::new(String::new());
    let resumo = RwSignal::new(None::<String>);
    let falha = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);

    let msg = |e: String| crate::ui_error::user_message(&e);
    // `try_`: também roda depois de um pedido, quando a pessoa já pode ter saído da tela.
    let base = move || {
        aberto
            .try_get_untracked()
            .flatten()
            .map(|n| format!("/api/v1/projetos/{}", crate::auth::url_encode(&n)))
    };

    let carregar_lista = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/projetos").await {
                Ok(v) => lista.set(v["projetos"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };

    let carregar_projeto = move || {
        let Some(b) = base() else { return };
        let f = filtro_do_chat(conversa.get_untracked());
        wasm_bindgen_futures::spawn_local(async move {
            // A pessoa pode ter trocado de projeto ou de conversa enquanto o pedido ia: a
            // resposta velha não cobre a tela nova.
            let ainda = |b: &str, f: &String| {
                base().as_deref() == Some(b)
                    && conversa.try_get_untracked().map(filtro_do_chat).as_ref() == Some(f)
            };
            match crate::gateway_http::get_json::<Value>(&b).await {
                Ok(v) if ainda(&b, &f) => detalhe.set(Some(v)),
                Ok(_) => return,
                Err(e) => falha.set(Some(msg(e))),
            }
            if let Ok(v) = crate::gateway_http::get_json::<Value>(&format!("{b}/artefatos")).await {
                if ainda(&b, &f) {
                    artefatos.set(v["artefatos"].as_array().cloned().unwrap_or_default());
                }
            }
            if let Ok(v) =
                crate::gateway_http::get_json::<Value>(&format!("{b}/precisa-de-mim")).await
            {
                if ainda(&b, &f) {
                    precisa.set(listas_do_precisa(&v["listas"]));
                }
            }
            match crate::gateway_http::get_json::<Value>(&format!(
                "{b}/chat?conversa={f}&limite={MENSAGENS_POR_PAGINA}"
            ))
            .await
            {
                Ok(v) if ainda(&b, &f) => {
                    mensagens.set(v["mensagens"].as_array().cloned().unwrap_or_default());
                    if antigas.with_untracked(Vec::is_empty) {
                        ha_mais.set(v["ha_mais"].as_bool().unwrap_or(false));
                    }
                }
                Ok(_) => {}
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };

    carregar_lista();
    super::vivo::repetir(
        std::time::Duration::from_secs(PERIODO_SEGUNDOS),
        move || async move {
            carregar_lista();
            if aberto.get_untracked().is_some() {
                carregar_projeto();
            }
        },
    );

    let abrir = move |nome: String| {
        aberto.set(Some(nome.clone()));
        novo_aberto.set(false);
        aba.set("");
        conversa.set(None);
        resumo.set(None);
        detalhe.set(None);
        mensagens.set(Vec::new());
        antigas.set(Vec::new());
        ha_mais.set(false);
        artefatos.set(Vec::new());
        pendencias.set(None);
        falha.set(None);
        let b = format!("/api/v1/projetos/{}", crate::auth::url_encode(&nome));
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(v) =
                crate::gateway_http::post_json::<Value, Value>(&format!("{b}/presenca"), &json!({}))
                    .await
            {
                if let Some(r) = v["resumo"].as_str() {
                    if aberto.try_get_untracked().flatten().as_ref() == Some(&nome) {
                        resumo.set(Some(r.to_string()));
                    }
                }
            }
        });
        carregar_projeto();
    };

    // Desktop: `zylos://projeto/<nome>`, a bandeja e a notificação abrem o projeto.
    Effect::new(move |_| {
        let pedido = crate::nativo::pedido_abrir();
        if let Some((destino, id)) = pedido.get() {
            if destino == "projeto" && !id.is_empty() {
                pedido.set(None);
                let (nome, c, mensagem) = ler_destino(&id);
                abrir(nome);
                if c.is_some() {
                    conversa.set(c);
                    carregar_projeto();
                }
                if let Some(m) = mensagem {
                    crate::rolar_ate::rolar_ate(format!("projeto-msg-{m}"));
                }
            }
        }
    });

    // Ações que mudam o projeto: recarregam no fim.
    let acao = move |resto: String, corpo: Value| {
        let Some(b) = base() else { return };
        ocupado.set(true);
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) =
                crate::gateway_http::post_json::<Value, Value>(&format!("{b}{resto}"), &corpo).await
            {
                falha.set(Some(msg(e)));
            }
            ocupado.set(false);
            carregar_projeto();
            carregar_lista();
        });
    };

    let enviar = move || {
        let t = texto.get_untracked();
        if t.trim().is_empty() {
            return;
        }
        let mut corpo = json!({"texto": t});
        if let Some(n) = conversa.get_untracked() {
            corpo["conversa"] = json!(n);
        }
        let Some(b) = base() else { return };
        texto.set(String::new());
        ocupado.set(true);
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) =
                crate::gateway_http::post_json::<Value, Value>(&format!("{b}/chat"), &corpo).await
            {
                falha.set(Some(msg(e)));
                // A mensagem não chegou: volta para o campo para não ter de digitar de novo.
                if texto.try_get_untracked().is_some_and(|t| t.is_empty()) {
                    texto.set(t);
                }
            }
            ocupado.set(false);
            carregar_projeto();
            carregar_lista();
        });
    };

    let escolher_conversa = move |c: Option<u64>| {
        conversa.set(c);
        mensagens.set(Vec::new());
        antigas.set(Vec::new());
        ha_mais.set(false);
        carregar_projeto();
    };

    // F79.7: o que só a pessoa pode fazer; só aparece quando ela pede.
    let carregar_pendencias = move || {
        let Some(b) = base() else { return };
        wasm_bindgen_futures::spawn_local(async move {
            let r = crate::gateway_http::get_json::<Value>(&format!("{b}/pendencias")).await;
            if base().as_deref() != Some(b.as_str()) {
                return;
            }
            match r {
                Ok(v) => pendencias.set(v["pendencias"].as_array().cloned()),
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };
    let concluir_pendencia = move |id: u64| {
        let Some(b) = base() else { return };
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("{b}/pendencias/{id}/concluir");
            match crate::gateway_http::post_json::<Value, Value>(&caminho, &json!({})).await {
                Ok(_) => carregar_pendencias(),
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };
    let painel_pendencias = move || {
        let abertas: Vec<Value> = pendencias
            .get()?
            .into_iter()
            .filter(|p| p["feito_em"].is_null())
            .collect();
        let vazio = abertas.is_empty();
        let itens = abertas
            .into_iter()
            .map(|p| {
                let id = p["id"].as_u64().unwrap_or(0);
                view! {
                    <li>
                        <strong>{txt(&p["pedido"])}</strong>
                        <p class="muted">{crate::tf!("Destrava: {}", "Unblocks: {}", txt(&p["destrava"]))}</p>
                        <p class="muted">{nome_do_autor(&p["autor"])}</p>
                        <button class="btn btn-sm" on:click=move |_| concluir_pendencia(id)>{crate::t!("Feito", "Done")}</button>
                    </li>
                }
            })
            .collect_view();
        Some(view! {
            <section class="projeto-precisa" aria-label={crate::t!("Só eu posso fazer", "Only I can do")}>
                {vazio.then(|| view! { <p class="muted">{crate::t!("Nada esperando você.", "Nothing waiting for you.")}</p> })}
                <ul>{itens}</ul>
            </section>
        })
    };

    // 43.11: o que espera a pessoa neste projeto, em três listas, cada item com a fonte.
    let painel_precisa = move || {
        let ls = precisa.get();
        if ls.is_empty() {
            return None;
        }
        let blocos = ls
            .into_iter()
            .map(|l| {
                let sem_itens = l.itens.is_empty();
                let itens = l
                    .itens
                    .into_iter()
                    .map(|(titulo, fonte, conversa)| match conversa {
                        Some(id) => view! {
                            <li><button class="btn btn-link" title=fonte
                                on:click=move |_| escolher_conversa(Some(id))>{titulo}</button></li>
                        }
                        .into_any(),
                        None => view! { <li title=fonte>{titulo}</li> }.into_any(),
                    })
                    .collect_view();
                let vazio = crate::t!(
                    "nada nas fontes conferidas",
                    "nothing in the checked sources"
                );
                view! {
                    <div>
                        <h4>{l.titulo}</h4>
                        <ul>{itens}</ul>
                        {(l.a_mais > 0).then(|| view! {
                            <p class="muted">{crate::tf!("e mais {}", "and {} more", l.a_mais)}</p>
                        })}
                        {sem_itens.then(|| view! { <p class="muted">{vazio}</p> })}
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <section class="projeto-precisa" aria-label={crate::t!("O que precisa de você", "What needs you")}>
                <h3>{crate::t!("O que precisa de você", "What needs you")}</h3>
                {blocos}
            </section>
        })
    };

    let barra = move || {
        let d = detalhe.get()?;
        let todas = ordenar_conversas(
            &crate::contrato::atual().estados_conversa,
            d["conversas"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default(),
        );
        let quantas = |estado: &str| todas.iter().filter(|c| c["estado"] == estado).count();
        let concluidas = quantas("concluida");
        let arquivadas = quantas("arquivada");
        let cs = filtrar_conversas(
            todas,
            &filtro_estado.get(),
            mostrar_concluidas.get(),
            mostrar_arquivadas.get(),
            conversa.get(),
        );
        let itens = cs
            .into_iter()
            .map(|c| {
                let id = c["id"].as_u64().unwrap_or(0);
                let estado = txt(&c["estado"]);
                let (feitos, total) = progresso(&c["checklist"]);
                let parada = estado == "parada";
                let terminou = matches!(estado.as_str(), "concluida" | "falhou" | "arquivada");
                view! {
                    <div class="projeto-conversa" class:selecionada=move || conversa.get() == Some(id)>
                        <button class="run-item" on:click=move |_| escolher_conversa(Some(id))>
                            <strong>{format!("#{id} {}", txt(&c["titulo"]))}</strong>
                            <span class=classe_do_estado(&estado)>{txt(&c["rotulo"])}</span>
                            {c["estagio_rotulo"].as_str().filter(|e| !e.is_empty() && c["rotulo"] != *e).map(|e| view! { <span class="muted">{format!("· {e}")}</span> })}
                            {(total > 0).then(|| view! { <span class="muted">{format!("{feitos}/{total}")}</span> })}
                            {selo_do_pr(&c["pr"]).map(|(t, classe)| view! { <span class=classe>{t}</span> })}
                        </button>
                        {(!terminou).then(|| if parada {
                            view! {
                                <button class="btn btn-sm" prop:disabled=move || ocupado.get()
                                    on:click=move |_| acao(format!("/conversas/{id}/retomar"), json!({}))>
                                    {crate::t!("Retomar", "Resume")}
                                </button>
                            }.into_any()
                        } else {
                            view! {
                                <button class="btn btn-sm" prop:disabled=move || ocupado.get()
                                    title={crate::t!("Parar e lembrar daqui a 1 hora", "Stop and remind me in 1 hour")}
                                    on:click=move |_| {
                                        let em = (chrono::Utc::now() + chrono::Duration::hours(1)).to_rfc3339();
                                        acao(format!("/conversas/{id}/parar"), json!({"lembrar_em": em}));
                                    }>
                                    {crate::t!("Parar", "Stop")}
                                </button>
                            }.into_any()
                        })}
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <nav class="projeto-barra" aria-label={crate::t!("Conversas", "Conversations")}>
                <button class="run-item" class:selecionada=move || conversa.get().is_none()
                    on:click=move |_| escolher_conversa(None)>
                    <strong>{crate::t!("Chat do projeto", "Project chat")}</strong>
                    <span class="muted">{d["coordenador"].as_str().map(|c| crate::tf!("coordenador: {c}", "coordinator: {c}"))}</span>
                </button>
                <div class="projeto-filtro">
                    <select aria-label={crate::t!("Filtrar por estado", "Filter by state")}
                        on:change=move |ev| filtro_estado.set(event_target_value(&ev))>
                        {FILTROS_DE_ESTADO.iter().map(|(v, r)| view! {
                            <option value=*v selected=move || filtro_estado.get() == *v>{*r}</option>
                        }).collect_view()}
                    </select>
                    {[
                        (concluidas, mostrar_concluidas, crate::tf!(" Concluídas ({})", " Resolved ({})", concluidas)),
                        (arquivadas, mostrar_arquivadas, crate::tf!(" Arquivadas ({})", " Archived ({})", arquivadas)),
                    ].into_iter().filter(|(n, _, _)| *n > 0).map(|(_, mostrar, rotulo)| view! {
                        <label class="muted">
                            <input type="checkbox" prop:checked=move || mostrar.get()
                                on:change=move |ev| mostrar.set(event_target_checked(&ev))/>
                            {rotulo}
                        </label>
                    }).collect_view()}
                </div>
                {itens}
            </nav>
        })
    };

    let detalhe_da_conversa = move || {
        let id = conversa.get()?;
        let d = detalhe.get()?;
        let c = d["conversas"]
            .as_array()?
            .iter()
            .find(|c| c["id"].as_u64() == Some(id))?
            .clone();
        let linhas = linhas_do_checklist(&c["checklist"]);
        let estado = c["estado"].as_str().unwrap_or_default();
        let concluir = pode_concluir(estado);
        // 31.12: `(rota, rótulo, dica)` do botão que tira a conversa da vista ou a devolve.
        let arquivo = if estado == "arquivada" {
            Some((
                "desarquivar",
                crate::t!("Desarquivar", "Unarchive"),
                crate::t!(
                    "Volta para a lista como estava",
                    "Goes back to the list as it was"
                ),
            ))
        } else {
            pode_arquivar(estado).then(|| {
                (
                    "arquivar",
                    crate::t!("Arquivar", "Archive"),
                    crate::t!(
                        "Tira a conversa da lista sem apagar nada",
                        "Takes the conversation off the list without deleting anything"
                    ),
                )
            })
        };
        Some(view! {
            <div class="projeto-conversa-topo">
                <div class="projeto-conversa-acoes">
                    {concluir.then(|| view! {
                        <button class="btn btn-sm" prop:disabled=move || ocupado.get()
                            title={crate::t!("O trabalho acabou: tira a conversa da lista de pendentes", "The work is done: take the conversation off the pending list")}
                            on:click=move |_| acao(format!("/conversas/{id}/concluir"), json!({}))>
                            {crate::t!("Concluir", "Resolve")}
                        </button>
                    })}
                    {arquivo.map(|(rota, rotulo, dica)| view! {
                        <button class="btn btn-sm" prop:disabled=move || ocupado.get() title=dica
                            on:click=move |_| acao(format!("/conversas/{id}/{rota}"), json!({}))>
                            {rotulo}
                        </button>
                    })}
                </div>
                <h3>{format!("#{id} {}", txt(&c["titulo"]))} " " <span class=classe_do_estado(&txt(&c["estado"]))>{txt(&c["rotulo"])}</span></h3>
                <p class="muted">{crate::tf!("{} · US$ {:.4}", "{} · US$ {:.4}", txt(&c["cargo"]), c["custo_usd"].as_f64().unwrap_or(0.0))}</p>
                {(!linhas.is_empty()).then(|| view! {
                    <ul class="projeto-checklist">{linhas.into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul>
                })}
                {selo_do_pr(&c["pr"]).map(|(t, classe)| view! {
                    <p><a href=txt(&c["pr"]["url"]) target="_blank" rel="noopener noreferrer"><span class=classe>{t}</span></a></p>
                })}
                {c["worktree"]["ramo"].as_str().map(|r| view! {
                    <p class="muted" title=txt(&c["worktree"]["pasta"])>{crate::tf!("Cópia git própria, ramo {}", "Own git copy, branch {}", r)}</p>
                })}
                {(c["modelo"].is_string() || c["esforco"].is_string()).then(|| view! {
                    <p class="muted">{crate::tf!(
                        "Modelo {} · esforço {}", "Model {} · effort {}",
                        c["modelo"].as_str().unwrap_or("do bot"),
                        c["esforco"].as_str().unwrap_or("do bot")
                    )}</p>
                })}
                {c["aparelho"].as_str().map(|a| view! {
                    <p class="muted">{crate::tf!("Age no Android {}", "Acts on Android {}", a)}</p>
                })}
                {c["erro"].as_str().map(|e| view! { <p class="error-text">{e.to_string()}</p> })}
                {c["resultado"].as_str().map(|r| view! {
                    <details><summary>{crate::t!("Resultado", "Result")}</summary><pre class="tool-result">{r.to_string()}</pre></details>
                })}
            </div>
        })
    };

    // 42.14: as páginas publicadas pelas conversas, com campo de comentário.
    let lista_de_artefatos = move || {
        // O sinal vem antes do `?`: sem projeto aberto a lista sairia sem ler nada, e não se
        // desenharia mais quando as páginas chegassem.
        let v = artefatos.get();
        let b = base()?;
        if v.is_empty() {
            return None;
        }
        let itens = v
            .into_iter()
            .map(|a| {
                let slug = txt(&a["slug"]);
                let caminho = format!("{b}/artefatos/{}", crate::auth::url_encode(&slug));
                let href = crate::gateway_http::api_url(&caminho).unwrap_or(caminho);
                let n = a["comentarios"].as_array().map_or(0, Vec::len);
                let rota = format!("/artefatos/{}/comentarios", crate::auth::url_encode(&slug));
                // F47.9: no desktop, a página vira app com janela própria.
                let instalar = crate::nativo::no_desktop().then(|| {
                    let (projeto, slug, titulo) = (aberto.get_untracked().unwrap_or_default(), slug.clone(), txt(&a["titulo"]));
                    view! {
                        <button class="btn btn-sm" prop:disabled=move || ocupado.get()
                            on:click=move |_| {
                                let args = json!({"projeto": projeto, "slug": slug, "titulo": titulo, "abrirNoInicio": false});
                                wasm_bindgen_futures::spawn_local(async move {
                                    let r: Result<Value, String> = crate::nativo::invocar("instalar_app_artefato", args).await;
                                    match r {
                                        Ok(app) => {
                                            let id = app["id"].as_str().unwrap_or_default().to_string();
                                            let _: Result<(), String> = crate::nativo::invocar("abrir_app_artefato", json!({"id": id})).await;
                                            resumo.set(Some(crate::t!("Instalado como app.", "Installed as an app.").to_string()));
                                        }
                                        Err(e) => falha.set(Some(e)),
                                    }
                                });
                            }>
                            {crate::t!("Instalar como app", "Install as app")}
                        </button>
                    }
                });
                view! {
                    <li>
                        <a href=href target="_blank" rel="noopener noreferrer">{txt(&a["titulo"])}</a>
                        <span class="muted">{crate::tf!(" · versão {} · {} comentário(s)", " · version {} · {} comment(s)", a["versao"].as_u64().unwrap_or(1), n)}</span>
                        <button class="btn btn-sm" prop:disabled=move || ocupado.get() || comentario.get().trim().is_empty()
                            on:click=move |_| {
                                let texto = comentario.get_untracked();
                                comentario.set(String::new());
                                acao(rota.clone(), json!({"texto": texto}));
                            }>
                            {crate::t!("Comentar", "Comment")}
                        </button>
                        {instalar}
                    </li>
                }
            })
            .collect_view();
        Some(view! {
            <section class="projeto-artefatos" aria-label={crate::t!("Artefatos", "Artifacts")}>
                <h3>{crate::t!("Artefatos", "Artifacts")}</h3>
                <input class="input" placeholder={crate::t!("Comentário para quem publicou", "Comment for whoever published it")}
                    prop:value=move || comentario.get()
                    on:input=move |ev| comentario.set(event_target_value(&ev))/>
                <ul>{itens}</ul>
            </section>
        })
    };

    let cartoes = move || {
        let d = detalhe.get()?;
        let abertos = d["cartoes_abertos"].as_array()?.clone();
        if abertos.is_empty() {
            return None;
        }
        let vistos = abertos
            .into_iter()
            .map(|c| {
                let id = c["id"].as_u64().unwrap_or(0);
                let botoes = botoes_do_cartao(&c)
                    .into_iter()
                    .map(|b| {
                        let classe = if b.recomendada { "btn btn-sm btn-primary" } else { "btn btn-sm" };
                        let i = b.indice;
                        view! {
                            <li>
                                <button class=classe prop:disabled=move || ocupado.get()
                                    on:click=move |_| acao(format!("/cartoes/{id}/escolher"), json!({"opcao": i}))>
                                    {b.rotulo}
                                </button>
                                <span class="muted">{b.consequencia}</span>
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="kanban-cartao projeto-cartao">
                        <strong>{txt(&c["pergunta"])}</strong>
                        {c["tarefa"].as_u64().map(|t| view! { <span class="muted">{crate::tf!("conversa #{t}", "conversation #{t}")}</span> })}
                        {c["sem_volta"].as_bool().unwrap_or(false).then(|| view! {
                            <span class="badge">{crate::t!("sem volta: o agente espera", "cannot be undone: the agent waits")}</span>
                        })}
                        {(!txt(&c["motivo"]).is_empty()).then(|| view! { <span class="muted">{txt(&c["motivo"])}</span> })}
                        <ul class="projeto-opcoes">{botoes}</ul>
                        <div class="timeline-row">
                            <button class="btn btn-sm btn-ghost" prop:disabled=move || ocupado.get()
                                title={crate::t!("A pergunta deixou de importar", "The question no longer matters")}
                                on:click=move |_| acao(format!("/cartoes/{id}/fechar"), json!({}))>
                                {crate::t!("Retirar", "Withdraw")}
                            </button>
                        </div>
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <section class="projeto-cartoes" aria-label={crate::t!("Decisões", "Decisions")}>
                <h3>{crate::t!("Decisões esperando você", "Decisions waiting for you")}</h3>
                {vistos}
            </section>
        })
    };

    let carregar_mais_antigas = move || {
        let Some(b) = base() else { return };
        let f = filtro_do_chat(conversa.get_untracked());
        let vistas = juntar(antigas.get_untracked(), mensagens.get_untracked());
        let Some(id) = vistas.first().and_then(|m| m["id"].as_u64()) else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            let pagina = crate::gateway_http::get_json::<Value>(&format!(
                "{b}/chat?conversa={f}&limite={MENSAGENS_POR_PAGINA}&antes={id}"
            ))
            .await;
            // A conversa pode ter mudado enquanto a página vinha.
            if base().as_deref() != Some(b.as_str())
                || filtro_do_chat(conversa.get_untracked()) != f
            {
                return;
            }
            match pagina {
                Ok(v) => {
                    ha_mais.set(v["ha_mais"].as_bool().unwrap_or(false));
                    let pagina = v["mensagens"].as_array().cloned().unwrap_or_default();
                    // A lista de agora entra junto: o que sair da última página não some.
                    let vistas = juntar(antigas.get_untracked(), mensagens.get_untracked());
                    antigas.set(juntar(pagina, vistas));
                }
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };

    let chat = move || {
        juntar(antigas.get(), mensagens.get())
            .into_iter()
            .map(|m| {
                let classe = if m["autor"]["tipo"] == "pessoa" {
                    "projeto-msg projeto-msg-pessoa"
                } else {
                    "projeto-msg"
                };
                view! {
                    <div class=classe id=format!("projeto-msg-{}", m["id"])>
                        <span class="projeto-msg-autor">{nome_do_autor(&m["autor"])}</span>
                        <span class="muted">{hora_no_fuso(
                            &txt(&m["em"]),
                            detalhe.get_untracked().and_then(|d| d["deslocamento_min"].as_i64()).unwrap_or(0),
                        )}</span>
                        <p>{txt(&m["texto"])}</p>
                        {
                            let anexos = base()
                                .map(|b| anexos_da_mensagem(&m, &b))
                                .unwrap_or_default()
                                .into_iter()
                                .map(|(nome, caminho)| {
                                    let href = crate::gateway_http::api_url(&caminho).unwrap_or(caminho);
                                    view! { <a class="projeto-anexo" href=href target="_blank" rel="noopener">{format!("📎 {nome}")}</a> }
                                })
                                .collect_view();
                            view! { <div class="projeto-anexos">{anexos}</div> }
                        }
                        {
                            let id = m["id"].as_u64().unwrap_or(0);
                            let grupos = reacoes_agrupadas(&m);
                            let mut botoes: Vec<(String, String, bool, &'static str)> = grupos
                                .iter()
                                .map(|(e, n, minha)| {
                                    let classe = if *minha {
                                        "projeto-reacao projeto-reacao-minha"
                                    } else {
                                        "projeto-reacao"
                                    };
                                    (e.clone(), format!("{e} {n}"), *minha, classe)
                                })
                                .collect();
                            for e in REACOES_RAPIDAS {
                                if !grupos.iter().any(|(g, _, _)| g == e) {
                                    botoes.push((e.to_string(), e.to_string(), false, "projeto-reacao projeto-reacao-nova"));
                                }
                            }
                            let botoes = botoes
                                .into_iter()
                                .map(|(emoji, rotulo, tirar, classe)| view! {
                                    <button class=classe title=crate::t!("Reagir", "React")
                                        on:click=move |_| acao(format!("/chat/{id}/reagir"), json!({"emoji": emoji.clone(), "tirar": tirar}))>
                                        {rotulo}
                                    </button>
                                })
                                .collect_view();
                            view! {
                                {marca_de_editada(&m).map(|t| view! { <span class="muted projeto-msg-editada">{t}</span> })}
                                <div class="projeto-reacoes">{botoes}</div>
                            }
                        }
                    </div>
                }
            })
            .collect_view()
    };

    view! {
        <div class="runs-panel projetos-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Projetos", "Projects")}</h2>
                    <button class="btn btn-sm" on:click=move |_| { carregar_lista(); carregar_projeto(); }>
                        {crate::t!("Atualizar", "Refresh")}
                    </button>
                    <button class="btn btn-sm" aria-expanded=move || novo_aberto.get().to_string()
                        on:click=move |_| novo_aberto.update(|a| *a = !*a)>
                        {crate::t!("Novo projeto", "New project")}
                    </button>
                </div>
                <div class="projeto-novo" hidden=move || !novo_aberto.get()>
                    {move || novo_montado.get().then(|| view! {
                        <crate::components::extra_host::ExtraPorChave chave="projeto-novo" />
                    })}
                </div>
                {move || {
                    let l = lista.get();
                    if l.is_empty() {
                        return view! {
                            <p class="muted">{crate::t!(
                                "Nenhum projeto ainda. Clique em Novo projeto para criar o primeiro.",
                                "No projects yet. Click New project to create the first one."
                            )}</p>
                        }.into_any();
                    }
                    l.into_iter().map(|p| {
                        let nome = txt(&p["nome"]);
                        let n2 = nome.clone();
                        view! {
                            <button class="run-item" class:selecionada=move || aberto.get().as_deref() == Some(n2.as_str())
                                on:click=move |_| abrir(nome.clone())>
                                <strong>{titulo_do_projeto(&p)}</strong>
                                <span class="muted">{txt(&p["missao"])}</span>
                                {selo_do_projeto(&p).map(|s| view! { <span class="badge projeto-estado-voce">{s}</span> })}
                            </button>
                        }
                    }).collect_view().into_any()
                }}
                {barra}
            </div>
            <div class="runs-timeline">
                {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
                {move || resumo.get().map(|r| view! {
                    <div class="success-banner projeto-resumo" role="status">
                        <strong>{crate::t!("Enquanto você estava fora", "While you were away")}</strong>
                        <pre>{r}</pre>
                        <button class="btn btn-sm" on:click=move |_| resumo.set(None)>{crate::t!("Ok", "Ok")}</button>
                    </div>
                })}
                {move || aberto.get().map(|n| view! {
                    <h2>{move || lista.with(|l| {
                        l.iter().find(|p| txt(&p["nome"]) == n).map_or_else(|| n.clone(), titulo_do_projeto)
                    })}</h2>
                    <div class="projeto-abas" role="group" aria-label={crate::t!("Partes do projeto", "Project sections")}>
                        {[
                            ("", crate::t!("Conversas", "Conversations")),
                            ("biblioteca", crate::t!("Biblioteca", "Library")),
                            ("agendadas", crate::t!("Agendadas", "Scheduled")),
                        ].into_iter().map(|(chave, rotulo)| view! {
                            <button class="btn btn-sm" aria-pressed=move || (aba.get() == chave).to_string()
                                on:click=move |_| aba.set(chave)>{rotulo}</button>
                        }).collect_view()}
                    </div>
                })}
                {move || {
                    let (projeto, aba) = (aberto.get()?, aba.get());
                    (!aba.is_empty()).then(|| view! {
                        <crate::components::extra_host::ExtraPorChave chave=format!("{aba}:{projeto}") />
                    })
                }}
                <div class="projeto-aba-conversas" hidden=move || !aba.get().is_empty()>
                {move || aberto.get().map(|_| view! {
                    <button class="btn btn-sm" aria-expanded=move || pendencias.get().is_some().to_string()
                        on:click=move |_| if pendencias.get_untracked().is_some() {
                            pendencias.set(None);
                        } else {
                            carregar_pendencias();
                        }>{crate::t!("Só eu posso fazer", "Only I can do")}</button>
                })}
                {painel_pendencias}
                {painel_precisa}
                {cartoes}
                {lista_de_artefatos}
                {move || aberto.get().map(|p| view! { <crate::components::extra_host::ExtraPorChave chave=format!("planilhas:{p}") /> })}
                {detalhe_da_conversa}
                {move || conversa.get().map(|id| view! {
                    <details class="projeto-renomear">
                        <summary>{crate::t!("Renomear", "Rename")}</summary>
                        <div class="timeline-row">
                            <input class="input" maxlength="80" aria-label={crate::t!("Novo título", "New title")}
                                prop:value=move || novo_titulo.get()
                                on:input=move |ev| novo_titulo.set(event_target_value(&ev)) />
                            <button class="btn btn-sm" prop:disabled=move || ocupado.get() on:click=move |_| {
                                let t = novo_titulo.get_untracked();
                                if !t.trim().is_empty() {
                                    novo_titulo.set(String::new());
                                    acao(format!("/conversas/{id}/renomear"), json!({"titulo": t.trim()}));
                                }
                            }>{crate::t!("Salvar", "Save")}</button>
                        </div>
                    </details>
                    <details class="projeto-ajustar">
                        <summary>{crate::t!("Modelo e esforço", "Model and effort")}</summary>
                        <p class="muted">{crate::t!(
                            "Vale a partir da próxima execução da conversa. Modelo vazio volta ao do bot.",
                            "Applies from the conversation's next run. Empty model goes back to the bot's."
                        )}</p>
                        <div class="timeline-row">
                            <input class="input" maxlength="100" aria-label={crate::t!("Modelo", "Model")}
                                placeholder={crate::t!("Modelo (ex.: claude-opus-5-5)", "Model (e.g. claude-opus-5-5)")}
                                prop:value=move || modelo.get().unwrap_or_default()
                                on:input=move |ev| modelo.set(Some(event_target_value(&ev))) />
                            <select class="input" aria-label={crate::t!("Esforço", "Effort")}
                                prop:value=move || esforco.get().unwrap_or_default()
                                on:change=move |ev| esforco.set(Some(event_target_value(&ev)))>
                                <option value="">{crate::t!("Esforço do bot", "Bot's effort")}</option>
                                <option value="baixo">{crate::t!("Baixo (8 voltas, 3 min)", "Low (8 turns, 3 min)")}</option>
                                <option value="medio">{crate::t!("Médio (15 voltas)", "Medium (15 turns)")}</option>
                                <option value="alto">{crate::t!("Alto (limites do bot)", "High (bot's limits)")}</option>
                            </select>
                            <button class="btn btn-sm" prop:disabled=move || ocupado.get() on:click=move |_| {
                                let mut corpo = json!({});
                                if let Some(m) = modelo.get_untracked() {
                                    corpo["modelo"] = json!(m.trim());
                                }
                                if let Some(e) = esforco.get_untracked() {
                                    corpo["esforco"] = json!(e);
                                }
                                modelo.set(None);
                                esforco.set(None);
                                acao(format!("/conversas/{id}/ajustar"), corpo);
                            }>{crate::t!("Salvar", "Save")}</button>
                        </div>
                    </details>
                    <details class="projeto-voltar">
                        <summary>{crate::t!("Voltar a um passo", "Rewind to a step")}</summary>
                        <p class="muted">{crate::t!(
                            "A conversa continua do passo escolhido, com a mensagem nova se houver. Os arquivos não voltam.",
                            "The conversation continues from the chosen step, with the new message if any. Files are not rewound."
                        )}</p>
                        <div class="timeline-row">
                            <input class="input" type="number" min="0" style="max-width: 6rem"
                                aria-label={crate::t!("Passo", "Step")}
                                prop:value=move || passo.get()
                                on:input=move |ev| passo.set(event_target_value(&ev)) />
                            <input class="input" aria-label={crate::t!("Mensagem nova (opcional)", "New message (optional)")}
                                placeholder={crate::t!("Mensagem nova (opcional)", "New message (optional)")}
                                prop:value=move || msg_voltar.get()
                                on:input=move |ev| msg_voltar.set(event_target_value(&ev)) />
                            <button class="btn btn-sm" prop:disabled=move || ocupado.get() on:click=move |_| {
                                if let Ok(n) = passo.get_untracked().trim().parse::<u32>() {
                                    let m = msg_voltar.get_untracked();
                                    passo.set(String::new());
                                    msg_voltar.set(String::new());
                                    let mut corpo = json!({"passo": n});
                                    if !m.trim().is_empty() {
                                        corpo["mensagem"] = json!(m.trim());
                                    }
                                    acao(format!("/conversas/{id}/voltar"), corpo);
                                }
                            }>{crate::t!("Voltar", "Rewind")}</button>
                        </div>
                    </details>
                })}
                {move || aberto.get().is_some().then(|| view! {
                    {move || ha_mais.get().then(|| view! {
                        <button class="btn btn-sm btn-ghost" on:click=move |_| carregar_mais_antigas()>
                            {crate::t!("Ver mensagens mais antigas", "Show older messages")}
                        </button>
                    })}
                    <div class="projeto-chat" aria-live="polite">{chat}</div>
                    <div class="timeline-row">
                        <textarea class="input" rows="2"
                            placeholder=move || if conversa.get().is_some() {
                                crate::t!("Escreva para esta conversa", "Write to this conversation")
                            } else {
                                crate::t!("Peça algo ao coordenador", "Ask the coordinator")
                            }
                            aria-label={crate::t!("Mensagem", "Message")}
                            prop:value=move || texto.get()
                            on:input=move |ev| texto.set(event_target_value(&ev))
                            on:keydown=move |ev: web_sys::KeyboardEvent| {
                                if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
                                    ev.prevent_default();
                                    enviar();
                                }
                            } />
                        <button class="btn btn-primary" prop:disabled=move || ocupado.get() on:click=move |_| enviar()>
                            {crate::t!("Enviar", "Send")}
                        </button>
                    </div>
                })}
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn juntar_poe_as_antigas_na_frente_e_fica_com_a_versao_nova() {
        let juntas = juntar(
            vec![json!({"id": 1}), json!({"id": 2, "texto": "velha"})],
            vec![json!({"id": 2, "texto": "nova"}), json!({"id": 3})],
        );
        assert_eq!(
            juntas,
            [
                json!({"id": 1}),
                json!({"id": 2, "texto": "nova"}),
                json!({"id": 3})
            ]
        );
    }

    #[test]
    fn precisa_de_voce_em_tres_listas_com_a_conversa_da_fonte() {
        let listas = json!({
            "resposta": [],
            "decisao": [{"titulo": "Aprovar o PR", "fonte": "/projetos/p/conversas/7"}],
            "mudanca": [{"titulo": "Pedido não atendido", "fonte": "/projetos/p"}],
            "a_mais": [0, 2, 0]
        });
        let ls = listas_do_precisa(&listas);
        assert_eq!(ls.len(), 3);
        assert!(ls[0].itens.is_empty());
        assert_eq!(
            ls[1].itens,
            vec![(
                "Aprovar o PR".to_string(),
                "/projetos/p/conversas/7".to_string(),
                Some(7)
            )]
        );
        assert_eq!(ls[1].a_mais, 2);
        assert_eq!(ls[2].itens[0].2, None);
        // Nada esperando: o quadro não aparece.
        assert!(
            listas_do_precisa(&json!({"resposta": [], "decisao": [], "mudanca": []})).is_empty()
        );
    }

    #[test]
    fn conversas_ficam_na_ordem_da_barra() {
        let cs = vec![
            json!({"id": 1, "estado": "concluida", "atualizada_em": "2026-12-02T10:00:00Z"}),
            json!({"id": 2, "estado": "trabalhando", "atualizada_em": "2026-12-02T09:00:00Z"}),
            json!({"id": 3, "estado": "precisa_de_voce", "atualizada_em": "2026-12-02T08:00:00Z"}),
            json!({"id": 4, "estado": "trabalhando", "atualizada_em": "2026-12-02T11:00:00Z"}),
        ];
        let ids: Vec<u64> = ordenar_conversas(&crate::contrato::exemplo().estados_conversa, &cs)
            .iter()
            .map(|c| c["id"].as_u64().unwrap())
            .collect();
        assert_eq!(ids, vec![3, 4, 2, 1]);
        assert!(classe_do_estado("precisa_de_voce").contains("voce"));
        assert_eq!(classe_do_estado("parada"), "projeto-estado");
    }

    #[test]
    fn hora_do_chat_no_fuso_do_projeto() {
        assert_eq!(hora_no_fuso("2026-12-08T15:30:00Z", -180), "12:30");
        assert_eq!(hora_no_fuso("2026-12-08T01:10:00+00:00", -180), "22:10");
        assert_eq!(hora_no_fuso("2026-12-08T15:30:00Z", 0), "15:30");
        assert_eq!(hora_no_fuso("x", 0), "");
    }

    #[test]
    fn filtro_esconde_concluidas_e_arquivadas_mas_nao_a_aberta() {
        let cs = vec![
            json!({"id": 1, "estado": "trabalhando"}),
            json!({"id": 2, "estado": "concluida"}),
            json!({"id": 3, "estado": "parada"}),
            json!({"id": 4, "estado": "arquivada"}),
        ];
        let ids = |estado, concluidas, arquivadas, aberta| {
            filtrar_conversas(cs.clone(), estado, concluidas, arquivadas, aberta)
                .iter()
                .map(|c| c["id"].as_u64().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("", false, false, None), [1, 3]);
        assert_eq!(ids("", true, false, None), [1, 2, 3]);
        assert_eq!(ids("", false, true, None), [1, 3, 4]);
        assert_eq!(ids("parada", false, false, None), [3]);
        assert_eq!(ids("parada", false, false, Some(2)), [2, 3]);
        // Escolher o estado mostra as arquivadas sem marcar a caixa.
        assert_eq!(ids("arquivada", false, false, None), [4]);
        assert_eq!(ids("", false, false, Some(4)), [1, 3, 4]);
    }

    #[test]
    fn data_no_fuso_do_projeto() {
        assert_eq!(
            data_no_fuso("2026-12-25T01:00:00Z", -180),
            "24/12/2026 22:00"
        );
        assert_eq!(data_no_fuso("x", -180), "");
    }

    #[test]
    fn destino_com_projeto_conversa_e_mensagem() {
        let p = || "p".to_string();
        assert_eq!(ler_destino("p"), (p(), None, None));
        assert_eq!(ler_destino("p/7"), (p(), Some(7), None));
        assert_eq!(ler_destino("p//9"), (p(), None, Some(9)));
        assert_eq!(ler_destino("p/7/9"), (p(), Some(7), Some(9)));
    }

    #[test]
    fn anexos_viram_links_da_biblioteca() {
        let m = json!({"anexos": ["relatorios/fim do mes.md"]});
        assert_eq!(
            anexos_da_mensagem(&m, "/api/v1/projetos/site"),
            vec![(
                "fim do mes.md".to_string(),
                "/api/v1/projetos/site/biblioteca/relatorios/fim%20do%20mes.md".to_string()
            )]
        );
        assert!(anexos_da_mensagem(&json!({}), "/x").is_empty());
    }

    #[test]
    fn reacoes_e_marca_de_editada() {
        let m = json!({
            "reacoes": [
                {"emoji": "👍", "autor": {"tipo": "pessoa", "nome": "Ana"}},
                {"emoji": "👍", "autor": {"tipo": "coordenador", "nome": "Bia"}},
                {"emoji": "👀", "autor": {"tipo": "coordenador", "nome": "Bia"}}
            ],
            "editada_em": "2026-02-01T10:00:00Z"
        });
        assert_eq!(
            reacoes_agrupadas(&m),
            vec![("👍".to_string(), 2, true), ("👀".to_string(), 1, false)]
        );
        assert_eq!(reacoes_agrupadas(&json!({})), vec![]);
        assert_eq!(marca_de_editada(&m), Some("editada".to_string()));
        assert_eq!(marca_de_editada(&json!({})), None);
    }

    #[test]
    fn checklist_e_autor() {
        let c = json!([
            {"texto": "ler", "passo": "feito"},
            {"texto": "escrever", "passo": "fazendo"},
            {"texto": "revisar", "passo": "pendente"}
        ]);
        assert_eq!(progresso(&c), (1, 3));
        assert_eq!(progresso(&Value::Null), (0, 0));
        assert_eq!(
            linhas_do_checklist(&c),
            vec!["✓ ler", "✱ escrever", "○ revisar"]
        );
        assert_eq!(
            nome_do_autor(&json!({"tipo": "pessoa", "nome": "Ana"})),
            "Ana"
        );
        assert_eq!(
            nome_do_autor(&json!({"tipo": "coordenador"})),
            "Coordenador"
        );
        assert_eq!(
            nome_do_autor(&json!({"tipo": "conversa", "tarefa": 7})),
            "Conversa #7"
        );
        assert_eq!(nome_do_autor(&json!({"tipo": "sistema"})), "zylos");
        assert_eq!(
            nome_do_autor(&json!({"tipo": "fora", "origem": "github"})),
            "De fora (github)"
        );
    }

    #[test]
    fn cartao_marca_a_recomendada_e_o_selo_conta() {
        let c = json!({
            "id": 1, "pergunta": "Qual banco?", "recomendada": 1,
            "opcoes": [
                {"rotulo": "SQLite", "consequencia": "Arquivo local."},
                {"rotulo": "Postgres", "consequencia": "Servidor à parte."}
            ]
        });
        let b = botoes_do_cartao(&c);
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].rotulo, "SQLite");
        assert!(!b[0].recomendada);
        assert_eq!(b[1].rotulo, "★ Postgres");
        assert_eq!(b[1].consequencia, "Servidor à parte.");
        assert!(b[1].recomendada);

        assert_eq!(
            selo_do_projeto(&json!({"conversas": {}, "cartoes_abertos": 0})),
            None
        );
        let s =
            selo_do_projeto(&json!({"conversas": {"precisa_de_voce": 2}, "cartoes_abertos": 1}))
                .unwrap();
        assert!(s.contains('2') && s.contains('1'), "{s}");
        assert_eq!(filtro_do_chat(None), "principal");
        assert!(pode_concluir("pronta_para_revisao") && pode_concluir("falhou"));
        assert!(!pode_concluir("trabalhando") && !pode_concluir("concluida"));
        assert_eq!(selo_do_pr(&Value::Null), None);
        assert_eq!(
            selo_do_pr(&json!({"numero": 7, "estado": "aberto", "ci": "vermelho"}))
                .unwrap()
                .0,
            "PR #7 · CI vermelho"
        );
        assert_eq!(
            selo_do_pr(&json!({"numero": 7, "estado": "fundido", "ci": "vermelho"}))
                .unwrap()
                .0,
            "PR #7 · fundido"
        );
        assert_eq!(selo_do_pr(&json!({"numero": 8})).unwrap().0, "PR #8");
        assert_eq!(filtro_do_chat(Some(4)), "4");
    }

    #[test]
    fn titulo_do_projeto_cai_no_nome_da_pasta() {
        let novo = json!({"nome": "acao-de-cobranca", "titulo": "Ação de Cobrança"});
        assert_eq!(titulo_do_projeto(&novo), "Ação de Cobrança");
        assert_eq!(
            titulo_do_projeto(&json!({"nome": "acme", "titulo": ""})),
            "acme"
        );
        assert_eq!(titulo_do_projeto(&json!({"nome": "acme"})), "acme");
    }
}
