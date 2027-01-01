//! Memória de longo prazo do bot: `memoria.lembrar`, `memoria.buscar` e `memoria.esquecer`.
//!
//! Cada bot tem a sua (escopo `Agent` do `zylos-memory-system`, dono = nome do bot). A busca é
//! por palavras (sem acento e sem diferença de maiúsculas), ordenada por quantas palavras da
//! consulta aparecem e, no empate, pela mais recente. Com um índice de vetores (F10), a
//! busca também acha por significado: as duas listas são fundidas por posição recíproca.
//! Os vetores vêm do mesmo motor dos documentos (`zylos_rag::do_ambiente`): o modelo local
//! `multilingual-e5-small` quando ele está instalado (F22), com o limiar de similaridade
//! do próprio modelo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_egress::varredura::{self, Segredos, Tipo};
use zylos_memory_system::{
    forca, origem,
    tempo::{self, Veredito},
    ContextGraph, ContextNode, ContextQuery, ContradictionDetector, MemoryScope, NodeId,
};
use zylos_rag::Indice;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_TEXTO: usize = 4000;

/// Fração do caminho entre o limiar e a melhor similaridade abaixo da qual um achado por
/// significado fica de fora.
const CORTE_RELATIVO: f32 = 0.7;

/// Quanto `memoria.lembrar` espera pelo vetor. O fato já está gravado: passado isto, o vetor
/// termina por trás, porque o modelo local pode levar dezenas de segundos.
const ESPERA_VETOR: Duration = Duration::from_secs(2);

/// Quanto `memoria.buscar` espera pela busca por significado antes de seguir só com as
/// palavras. Menor que o prazo que o agente dá à busca automática (10 s).
const ESPERA_SIGNIFICADO: Duration = Duration::from_secs(8);

fn colecao(dono: &str) -> String {
    format!("memoria:{dono}")
}

/// Dono da memória: o bot; fora do tenant local, `t:<tenant>/<bot>` (F16: dois tenants que
/// rodam o mesmo bot não leem as notas um do outro). O tenant local segue como antes.
pub fn dono(ctx: &Contexto) -> String {
    let bot = ctx.bot.clone().unwrap_or_else(|| "geral".to_string());
    match ctx.tenant.as_deref() {
        None | Some("local") => bot,
        Some(t) => format!("t:{}/{bot}", t.escape_default()),
    }
}

pub use crate::normaliza::normalizar;

fn palavras(s: &str) -> Vec<String> {
    let mut v: Vec<String> = normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 2)
        .map(str::to_string)
        .collect();
    v.sort();
    v.dedup();
    v
}

fn texto_de(n: &ContextNode) -> &str {
    n.content.get("texto").and_then(Value::as_str).unwrap_or("")
}

/// O texto guardado como o modelo pode ver: notas antigas (de antes do B9) podem ter
/// senha, então a leitura também mascara.
fn texto_visivel(n: &ContextNode) -> String {
    mascarar_texto(texto_de(n))
}

/// A marca que a resposta usa para citar uma lembrança.
fn marca(n: &ContextNode, texto: &str) -> String {
    zylos_rag::contexto::marca(&["memoria", &n.id.to_string(), texto])
}

/// A lembrança como fonte citável: `mostrado` é o que o modelo leu dela.
fn fonte(n: &ContextNode, marca: &str, mostrado: &str) -> Value {
    json!({
        "marca": marca,
        "colecao": "memória",
        "documento": "lembrança do bot",
        "data": n.created_at,
        "trecho": mascarar_texto(mostrado),
    })
}

/// Texto de memória com senhas e chaves mascaradas (para quem mostra memórias fora daqui).
pub fn mascarar_texto(texto: &str) -> String {
    varredura::mascarar(texto, &Segredos::novo()).0
}

/// F56.3: origem e prazo pedidos em `memoria.lembrar`. Sem origem = deduzido (o agente
/// não pode fazer passar uma conclusão dele por ordem da pessoa sem dizer).
fn origem_pedida(a: &Value) -> (origem::Origem, Option<chrono::DateTime<chrono::Utc>>) {
    let o = a
        .get("origem")
        .and_then(Value::as_str)
        .and_then(origem::Origem::de_texto)
        .unwrap_or(origem::Origem::Deduzido);
    let prazo = a
        .get("validade_horas")
        .and_then(Value::as_u64)
        .filter(|h| *h > 0)
        .map(|h| origem::prazo(chrono::Utc::now(), h));
    (o, prazo)
}

/// "(2026-12-10, deduzido pelo agente, id X)" — com o aviso quando vencida.
fn rodape(n: &ContextNode, agora: chrono::DateTime<chrono::Utc>) -> String {
    let data = n.created_at.get(..10).unwrap_or(&n.created_at);
    if origem::origem_de(&n.content).is_none() && origem::valida_ate(&n.content).is_none() {
        return format!("({data}, id {})", n.id);
    }
    format!(
        "({data}, {}, id {})",
        origem::descrever(&n.content, agora),
        n.id
    )
}

/// Campos de origem para os `dados` das ferramentas.
fn dados_origem(n: &ContextNode, agora: chrono::DateTime<chrono::Utc>) -> Value {
    json!({
        "origem": origem::origem_de(&n.content).map(origem::Origem::como_texto),
        "valida_ate": origem::valida_ate(&n.content).map(|d| d.to_rfc3339()),
        "vencida": origem::vencida(&n.content, agora),
    })
}

fn aviso_removidos(removidos: &BTreeSet<Tipo>) -> String {
    if removidos.is_empty() {
        return String::new();
    }
    let o_que: Vec<&str> = removidos.iter().map(|t| t.rotulo()).collect();
    format!(
        " Tirei do texto {} antes de guardar: senhas e chaves nunca ficam na memória. \
         Diga isso à pessoa e, se ela quiser guardar a senha, sugira o cofre do zylos.",
        o_que.join(" e ")
    )
}

fn falha(e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("memória: {e}"))
}

/// O índice de vetores da memória e a similaridade mínima.
#[derive(Clone)]
pub struct Vetores {
    pub indice: Arc<Indice>,
    pub minimo: f32,
}

impl Vetores {
    /// Calcula o vetor da lembrança já gravada, sem segurar quem gravou além de
    /// [`ESPERA_VETOR`].
    async fn indexar(&self, grafo: &Arc<ContextGraph>, id: NodeId, colecao: String) {
        let tarefa = indexar_atual(grafo.clone(), self.indice.clone(), id, colecao);
        let tarefa = tokio::spawn(async move {
            if let Err(e) = tarefa.await {
                tracing::warn!(erro = %e, "memória sem vetor");
            }
        });
        if tokio::time::timeout(ESPERA_VETOR, tarefa).await.is_err() {
            tracing::info!("o vetor da memória continua sendo calculado");
        }
    }

    /// Busca por significado, em até [`ESPERA_SIGNIFICADO`].
    async fn buscar(
        &self,
        colecao: &str,
        consulta: &str,
    ) -> Result<Vec<zylos_rag::Achado>, String> {
        let busca = self
            .indice
            .buscar_com_minimo(colecao, consulta, 20, self.minimo);
        tokio::time::timeout(ESPERA_SIGNIFICADO, busca)
            .await
            .unwrap_or_else(|_| Err("não respondeu no prazo".to_string()))
    }
}

/// Põe no índice o texto que a lembrança tem agora. Enquanto o vetor é calculado ela pode mudar
/// ou ser esquecida, então confere de novo depois: texto esquecido não fica no índice.
async fn indexar_atual(
    grafo: Arc<ContextGraph>,
    indice: Arc<Indice>,
    id: NodeId,
    colecao: String,
) -> Result<(), String> {
    let nome = id.as_str();
    let mut feito: Option<String> = None;
    loop {
        let Some(no) = grafo.get_node(id).await.map_err(|e| e.to_string())? else {
            indice.remover(&colecao, &nome)?;
            return Ok(());
        };
        let texto = texto_de(&no).to_string();
        if feito.as_ref() == Some(&texto) {
            return Ok(());
        }
        // Texto que já tem vetor não é calculado de novo.
        indice
            .adicionar_sem_titulo(&colecao, &nome, "memoria", &texto)
            .await?;
        feito = Some(texto);
    }
}

struct Lembrar {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
    vetores: Option<Vetores>,
}

#[async_trait]
impl Ferramenta for Lembrar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let original = a["texto"].as_str().unwrap_or_default().trim();
        // Senhas e chaves nunca ficam na memória em texto puro (B9): ela é lida de volta
        // pelo modelo, vai para o rastro e pode sair por qualquer ferramenta de rede.
        let (texto, removidos) = varredura::mascarar(original, &Segredos::novo());
        let aviso = aviso_removidos(&removidos);
        let etiquetas: Vec<String> = a
            .get("etiquetas")
            .and_then(Value::as_array)
            .map(|l| {
                l.iter()
                    .filter_map(Value::as_str)
                    .map(|s| normalizar(s.trim()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let vale_de = match a.get("vale_de").and_then(Value::as_str) {
            None => None,
            Some(txt) => match tempo::data(txt) {
                // Só o dia: vale desde o começo dele (`tempo::data` devolve o fim).
                Some(d) if !txt.contains(':') => Some(d - chrono::Duration::seconds(86_399)),
                Some(d) => Some(d),
                None => {
                    return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                        "vale_de: use AAAA-MM-DD (veio {txt})"
                    )))
                }
            },
        };
        let dono = dono(ctx);
        let existentes = self
            .grafo
            .query(ContextQuery {
                scope: Some(MemoryScope::Agent),
                owner_id: Some(dono.clone()),
                ..Default::default()
            })
            .await
            .map_err(falha)?;
        let removidos: Vec<&str> = removidos.iter().map(|t| t.nome()).collect();
        let agora = chrono::Utc::now();
        let chave = a
            .get("chave")
            .and_then(Value::as_str)
            .map(|c| normalizar(c.trim()))
            .filter(|c| !c.is_empty());
        let substitui = a.get("substitui").and_then(Value::as_str);
        // F61.4: o mesmo fato (ou quase o mesmo) dito de novo vira mais uma prova, não outra
        // lembrança. Com `substitui` a troca é pedida: não funde; chaves diferentes também não.
        let mesma_chave = |n: &ContextNode| {
            let dela = n.content.get("claim_key").and_then(Value::as_str);
            dela.is_none() || chave.is_none() || dela == chave.as_deref()
        };
        // Com `chave`, só o texto igual é repetição: o quase igual é troca (vai ao histórico).
        let fontes_pedidas: Vec<&str> = a
            .get("fontes")
            .and_then(Value::as_array)
            .map(|l| l.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if let Some(n) = existentes.iter().filter(|_| substitui.is_none()).find(|n| {
            mesma_chave(n)
                && (texto_de(n) == texto
                    || (chave.is_none()
                        && (quase_iguais(texto_de(n), &texto)
                            || contem_o_fato(&texto, texto_de(n))
                            || contem_o_fato(texto_de(n), &texto))))
        }) {
            let mut n = n.clone();
            forca::repetir(&mut n.content, agora);
            // O mesmo fato com algo a mais: fica o texto mais completo, numa lembrança só.
            if texto_de(&n) != texto && contem_o_fato(&texto, texto_de(&n)) {
                n.content["texto"] = json!(texto);
            }
            // A repetição ensina a chave e soma as fontes que vieram junto.
            if let (Some(c), None) = (&chave, n.content.get("claim_key")) {
                n.content["claim_key"] = json!(c);
            }
            if !fontes_pedidas.is_empty()
                && origem::origem_de(&n.content) == Some(origem::Origem::Resumo)
            {
                let mut todas = origem::fontes(&n.content);
                todas.extend(fontes_pedidas.iter().map(|f| f.to_string()));
                todas.sort();
                todas.dedup();
                n.content[origem::CAMPO_FONTES] = json!(todas);
            }
            let provas = forca::provas(&n.content);
            self.grafo.update_node(n.clone()).await.map_err(falha)?;
            // O texto pode ter crescido, ou o vetor não ter ficado pronto da outra vez.
            if let Some(v) = &self.vetores {
                v.indexar(&self.grafo, n.id, colecao(&dono)).await;
            }
            return Ok(Saida::texto(format!(
                "Já estava guardado (id {}); contei mais uma prova ({provas} ao todo).{aviso}",
                n.id
            ))
            .com_dados(json!({"id": n.id.as_str(), "novo": false, "provas": provas, "removidos": removidos})));
        }
        let mut conteudo = json!({"texto": texto, "execucao": ctx.id_execucao});
        let (o, prazo) = origem_pedida(&a);
        origem::marcar(&mut conteudo, o, prazo);
        tempo::anotar(&mut conteudo, agora, vale_de);
        if let Some(c) = &chave {
            conteudo["claim_key"] = json!(c);
        }
        if o == origem::Origem::Resumo && !fontes_pedidas.is_empty() {
            conteudo[origem::CAMPO_FONTES] = json!(fontes_pedidas);
        }
        let mut no = ContextNode::new(conteudo, MemoryScope::Agent, dono.clone());
        // Tag de usuário para isolamento na injeção automática (`[memoria_prompt]`).
        // Sem ela, o fato nunca entra no prompt de sistema de nenhum usuário. Etiquetas
        // `usuario:` vindas do chamador são descartadas: só o dono da execução marca o fato
        // (senão um usuário plantaria memória no prompt de outro).
        let mut tags: Vec<String> = etiquetas
            .into_iter()
            .filter(|e| !e.starts_with("usuario:"))
            .collect();
        if let Some(d) = &ctx.dono {
            tags.push(format!("usuario:{}", normalizar(d)));
        }
        no.tags = tags;
        // F61.5: fato que troca um antigo (pelo id em `substitui` ou pela mesma `chave`): o
        // antigo vai para o histórico do mesmo nó, com as provas dele.
        let alvo = match substitui {
            Some(id_txt) => Some(
                existentes
                    .iter()
                    .find(|n| n.id.as_str() == id_txt)
                    .ok_or_else(|| {
                        ErroFerramenta::ArgumentosInvalidos(format!("não há memória {id_txt}"))
                    })?,
            ),
            None => existentes
                .iter()
                .find(|n| ContradictionDetector::detect_replaced(n, &no).is_some()),
        };
        if let Some(velho) = alvo {
            let antes = texto_de(velho).to_string();
            let mut n = velho.clone();
            forca::trocar(&mut n.content, &texto, agora);
            if let Some(campos) = n.content.as_object_mut() {
                campos.remove(origem::CAMPO_VALIDA_ATE);
                campos.remove(origem::CAMPO_DESATUALIZADO);
                campos.remove(origem::CAMPO_FONTES);
                campos.remove(tempo::CAMPO_VALE_DE);
                campos.remove(tempo::CAMPO_INVALIDADA_EM);
                for (k, v) in no.content.as_object().into_iter().flatten() {
                    if k != "texto" {
                        campos.insert(k.clone(), v.clone());
                    }
                }
            }
            n.tags = no.tags;
            self.grafo.update_node(n.clone()).await.map_err(falha)?;
            if let Some(v) = &self.vetores {
                v.indexar(&self.grafo, n.id, colecao(&dono)).await;
            }
            // F99.2: a troca pedida depois do aviso de parecida: o texto novo já estava guardado
            // à parte, e as duas viram uma só.
            for copia in existentes.iter().filter(|c| {
                c.id != n.id
                    && texto_de(c) == texto
                    && mesma_chave(c)
                    && forca::historico(&c.content).is_empty()
            }) {
                let indice = self.vetores.as_ref().map(|v| v.indice.as_ref());
                esquecer(&self.grafo, indice, copia).await?;
            }
            return Ok(Saida::texto(format!(
                "Atualizado (id {}): antes \"{antes}\", agora \"{texto}\". A versão antiga ficou no histórico.{aviso}",
                n.id
            ))
            .com_dados(json!({"id": n.id.as_str(), "novo": false, "substituiu": antes, "removidos": removidos})));
        }
        let id = self.grafo.add_node(no).await.map_err(falha)?;
        if let Some(v) = &self.vetores {
            v.indexar(&self.grafo, id, colecao(&dono)).await;
        }
        let parecidas = parecidas(&texto, &existentes);
        let ids: Vec<String> = parecidas.iter().map(|n| n.id.as_str()).collect();
        Ok(Saida::texto(format!(
            "Guardado (id {id}).{aviso}{}",
            aviso_parecidas(&parecidas)
        ))
        .com_dados(
            json!({"id": id.as_str(), "novo": true, "parecidas": ids, "removidos": removidos}),
        ))
    }
}

/// Palavras que mudam o sentido de uma frase quase igual: com elas na diferença, não funde.
const VIRA_SENTIDO: [&str; 5] = ["nao", "nunca", "jamais", "sem", "nem"];

/// F61.4: `novo` repete `antigo` quase com as mesmas palavras, sem dizer nada que o antigo não
/// diga: ao menos 80% das palavras em comum, as que importam na mesma ordem, e nenhuma delas só
/// no novo (F99.1: "mora em Colatina" não repete "mora em Vitória"). O antigo pode ter a mais
/// palavras vazias ("de", "pela") ou longas comuns; negação, número e palavra curta que não é
/// vazia (nome, sigla, "projeto A") impedem a fusão.
fn quase_iguais(antigo: &str, novo: &str) -> bool {
    let (antigo, novo) = (em_ordem(antigo), em_ordem(novo));
    let (pa, pb): (BTreeSet<&String>, BTreeSet<&String>) =
        (antigo.iter().collect(), novo.iter().collect());
    if pa.is_empty() || pb.is_empty() {
        return false;
    }
    // As mesmas palavras em outra ordem dizem outra coisa: "Joana deve a Maria".
    if pa == pb {
        return antigo == novo;
    }
    let mut do_antigo = antigo.iter().filter(|p| importa(p));
    let nada_novo = novo
        .iter()
        .filter(|p| importa(p))
        .all(|p| do_antigo.any(|q| q == p));
    let comuns = pa.intersection(&pb).count();
    let total = pa.union(&pb).count();
    let muda_sentido = pa.symmetric_difference(&pb).any(|p| {
        VIRA_SENTIDO.contains(&p.as_str())
            || p.chars().any(|c| c.is_ascii_digit())
            || (p.chars().count() < 4 && importa(p))
    });
    nada_novo && !muda_sentido && comuns as f64 >= 0.8 * total as f64
}

/// Palavra que diz alguma coisa: nem vazia, nem preposição que a busca não tem como vazia.
fn importa(p: &str) -> bool {
    !zylos_rag::vazia(p) && !["pela", "pelas", "pelo", "pelos"].contains(&p)
}

/// As palavras do texto, na ordem em que aparecem.
fn em_ordem(s: &str) -> Vec<String> {
    normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Quantas lembranças parecidas `memoria.lembrar` mostra, no máximo.
const MAX_PARECIDAS: usize = 3;

/// F99.2: as lembranças que falam do mesmo assunto que `texto`, da mais parecida para a menos:
/// ao menos duas palavras que importam em comum, e metade das palavras da frase mais curta. Se o
/// texto diz que algo mudou ("se mudou", "agora é"), uma palavra em comum basta.
fn parecidas<'a>(texto: &str, existentes: &'a [ContextNode]) -> Vec<&'a ContextNode> {
    let importam =
        |s: &str| -> BTreeSet<String> { palavras(s).into_iter().filter(|p| importa(p)).collect() };
    let novo = importam(texto);
    let mudou = diz_que_mudou(&em_ordem(texto));
    let mut achadas: Vec<(f64, &ContextNode)> = existentes
        .iter()
        .filter_map(|n| {
            let velho = importam(texto_de(n));
            let comuns = novo.intersection(&velho).count();
            let parte = comuns as f64 / novo.len().min(velho.len()).max(1) as f64;
            ((comuns >= 2 && parte >= 0.5) || (mudou && comuns >= 1)).then_some((parte, n))
        })
        .collect();
    achadas.sort_by(|(a, na), (b, nb)| {
        b.total_cmp(a)
            .then_with(|| nb.created_at.cmp(&na.created_at))
    });
    achadas.truncate(MAX_PARECIDAS);
    achadas.into_iter().map(|(_, n)| n).collect()
}

/// As palavras, já sem acento, de quem conta que um fato mudou. "Mais" só conta com "não":
/// "não gosta mais", e não "tem mais de 100 clientes".
fn diz_que_mudou(texto: &[String]) -> bool {
    const RAIZES: [&str; 8] = [
        "mud", "troc", "passou", "virou", "adiou", "adiad", "remarc", "renegoci",
    ];
    let tem = |p: &str| texto.iter().any(|q| q == p);
    texto
        .iter()
        .any(|p| RAIZES.iter().any(|r| p.starts_with(r)))
        || tem("agora")
        || tem("voltei")
        || tem("voltou")
        || tem("nao") && tem("mais")
}

/// O aviso que mostra as parecidas e diz como trocar. Vazio quando não há nenhuma.
fn aviso_parecidas(parecidas: &[&ContextNode]) -> String {
    if parecidas.is_empty() {
        return String::new();
    }
    let linhas: Vec<String> = parecidas
        .iter()
        .map(|n| format!("- {} (id {})", texto_visivel(n), n.id))
        .collect();
    format!(
        "\nJá havia lembrança parecida:\n{}\nSe o fato novo muda uma delas, chame \
         memoria.lembrar de novo com o mesmo texto e `substitui` com o id dela: fica uma só, com \
         a antiga no histórico. Se são fatos diferentes, não faça nada. Na dúvida, pergunte à \
         pessoa qual vale.",
        linhas.join("\n")
    )
}

/// `maior` traz `menor` inteiro, palavra por palavra e em sequência, e diz algo a mais. Fato
/// curto demais ("deploy às 22h") não conta: aparece dentro de frase que fala de outra coisa.
fn contem_o_fato(maior: &str, menor: &str) -> bool {
    let (maior, menor) = (em_ordem(maior), em_ordem(menor));
    if menor.len() < 5 {
        return false;
    }
    let Some(inicio) = maior.windows(menor.len()).position(|j| j == menor) else {
        return false;
    };
    // "Não é verdade que ..." e "..., mas nunca mais" mudam o fato em vez de completá-lo.
    let (antes, depois) = (&maior[..inicio], &maior[inicio + menor.len()..]);
    let muda = |p: &String| VIRA_SENTIDO.contains(&p.as_str());
    !antes.iter().any(muda) && !depois.iter().take(3).any(muda)
}

struct Buscar {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
    vetores: Option<Vetores>,
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        // Palavras vazias ("de", "no") não contam: senão "de" acha toda memória.
        let consulta: Vec<String> = palavras(a["consulta"].as_str().unwrap_or_default())
            .into_iter()
            .filter(|p| !zylos_rag::vazia(p))
            .collect();
        let limite = a.get("limite").and_then(Value::as_u64).unwrap_or(5) as usize;
        let etiqueta = a
            .get("etiqueta")
            .and_then(Value::as_str)
            .map(|s| normalizar(s.trim()));
        let agora = chrono::Utc::now();
        // F72.9: "o que você sabia em tal dia?".
        let em = match a.get("em").and_then(Value::as_str) {
            None => None,
            Some(txt) => match tempo::data(txt) {
                // Pelo dia, porque a data sem hora vale até o fim dele: hoje pode.
                Some(d) if d.date_naive() <= agora.date_naive() => Some(d),
                _ => {
                    return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                        "em: use AAAA-MM-DD, sem data futura (veio {txt})"
                    )))
                }
            },
        };
        let todos = self
            .grafo
            .query(ContextQuery {
                scope: Some(MemoryScope::Agent),
                owner_id: Some(dono(ctx)),
                tags: etiqueta.into_iter().collect(),
                ..Default::default()
            })
            .await
            .map_err(falha)?;
        if let Some(em) = em {
            return Ok(como_era(&todos, &consulta, em, limite));
        }
        let mut por_palavras: Vec<(usize, usize)> = todos
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                let pontos = pontos(texto_de(n), &consulta);
                (consulta.is_empty() || pontos > 0).then_some((pontos, i))
            })
            .collect();
        // F61.4: no empate, a lembrança mais forte (mais usada e repetida, usada há menos
        // tempo) vem antes; depois, a mais recente.
        let forcas: Vec<f64> = todos
            .iter()
            .map(|n| forca::forca(&n.content, &n.created_at, agora))
            .collect();
        por_palavras.sort_by(|(pa, a), (pb, b)| {
            pb.cmp(pa)
                .then(forcas[*b].total_cmp(&forcas[*a]))
                .then(todos[*b].created_at.cmp(&todos[*a].created_at))
        });
        let lista_palavras: Vec<usize> = por_palavras.iter().map(|x| x.1).collect();
        // Por significado: só quando há consulta e índice.
        let texto_consulta = a["consulta"].as_str().unwrap_or_default();
        let mut lista_vetor: Vec<usize> = Vec::new();
        if let (Some(v), false) = (&self.vetores, texto_consulta.trim().is_empty()) {
            match v.buscar(&colecao(&dono(ctx)), texto_consulta).await {
                Ok(achados) => {
                    // Além do limiar, só entra o que fica perto do melhor achado: com o
                    // e5, textos sem relação passam do limiar por pouco (F22.5).
                    let melhor = achados
                        .iter()
                        .filter_map(|x| x.similaridade)
                        .fold(f32::MIN, f32::max);
                    let corte = v.minimo + (melhor - v.minimo).max(0.0) * CORTE_RELATIVO;
                    for ach in achados
                        .iter()
                        .filter(|x| x.similaridade.is_some_and(|s| s >= corte))
                    {
                        if let Some(i) = todos.iter().position(|n| n.id.as_str() == ach.documento) {
                            if !lista_vetor.contains(&i) {
                                lista_vetor.push(i);
                            }
                        }
                    }
                }
                Err(e) => tracing::warn!(erro = %e, "busca por significado falhou"),
            }
        }
        let ordem: Vec<usize> = if lista_vetor.is_empty() {
            lista_palavras
        } else {
            zylos_rag::rrf(&[lista_palavras, lista_vetor], 60.0)
                .into_iter()
                .map(|x| x.0)
                .collect()
        };
        // F61.4: as frias (arquivadas) ficam de fora, a não ser que peçam.
        let incluir_frias = a
            .get("incluir_arquivadas")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let fria = |i: &usize| forcas[*i] < forca::LIMIAR_FRIA;
        let frias = ordem.iter().filter(|i| fria(i)).count();
        let achados: Vec<&ContextNode> = ordem
            .into_iter()
            .filter(|i| incluir_frias || !fria(i))
            .take(limite)
            .map(|i| &todos[i])
            .collect();
        if achados.is_empty() {
            let msg = if frias > 0 {
                format!(
                    "Nada ativo sobre isso. {frias} lembrança(s) arquivada(s) por falta de uso \
                     batem: busque de novo com incluir_arquivadas se precisar delas."
                )
            } else {
                "Nada guardado sobre isso.".to_string()
            };
            return Ok(Saida::texto(msg).com_dados(json!({"itens": [], "arquivadas": frias})));
        }
        // Achar numa busca com consulta é usar: a força sobe (e a fria volta a valer).
        if !texto_consulta.trim().is_empty() {
            for n in &achados {
                let mut n = (*n).clone();
                forca::usar(&mut n.content, agora);
                if let Err(e) = self.grafo.update_node(n).await {
                    tracing::warn!(erro = %e, "uso da memória não gravado");
                }
            }
        }
        let mut linhas = Vec::new();
        let mut fontes = Vec::new();
        for n in &achados {
            let texto = texto_visivel(n);
            let m = marca(n, &texto);
            let mudou = forca::descrever_historico(&n.content)
                .map(|h| format!(" [{}]", mascarar_texto(&h)))
                .unwrap_or_default();
            linhas.push(format!("- [{m}] {texto} {}{mudou}", rodape(n, agora)));
            fontes.push(fonte(n, &m, &format!("{texto}{mudou}")));
        }
        let itens: Vec<Value> = achados
            .iter()
            .map(|n| {
                let antes: Vec<Value> = forca::historico(&n.content)
                    .into_iter()
                    .map(|v| json!({"texto": mascarar_texto(&v.texto), "provas": v.provas, "origem": v.origem, "ate": v.ate}))
                    .collect();
                let texto = texto_visivel(n);
                let mut v = json!({
                    "id": n.id.as_str(),
                    "marca": marca(n, &texto),
                    "texto": texto,
                    "criada_em": n.created_at,
                    "etiquetas": n.tags,
                    "forca": forca::forca(&n.content, &n.created_at, agora),
                    "provas": forca::provas(&n.content),
                    "arquivada": forca::fria(&n.content, &n.created_at, agora),
                    "historico": antes,
                });
                if let (Some(o), Value::Object(d)) = (v.as_object_mut(), dados_origem(n, agora)) {
                    o.extend(d);
                }
                v
            })
            .collect();
        Ok(Saida::texto(linhas.join("\n"))
            .com_dados(json!({ "itens": itens, "marcas": "opcional", "fontes": fontes })))
    }
}

/// Tira a lembrança do grafo e do índice, e marca os resumos feitos dela para serem refeitos
/// (F61.5). Devolve o id desses resumos.
pub async fn esquecer(
    grafo: &ContextGraph,
    indice: Option<&Indice>,
    no: &ContextNode,
) -> Result<Vec<String>, ErroFerramenta> {
    let id = no.id.as_str();
    grafo.remove_node(no.id).await.map_err(falha)?;
    if let Some(i) = indice {
        i.remover(&colecao(&no.owner_id), &id).map_err(falha)?;
    }
    let outros = grafo
        .query(ContextQuery {
            scope: Some(MemoryScope::Agent),
            owner_id: Some(no.owner_id.clone()),
            ..Default::default()
        })
        .await
        .map_err(falha)?;
    let mut resumos = Vec::new();
    for mut r in outros {
        if origem::marcar_desatualizado(&mut r.content, &id) {
            resumos.push(r.id.as_str().to_string());
            grafo.update_node(r).await.map_err(falha)?;
        }
    }
    Ok(resumos)
}

struct Esquecer {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
    vetores: Option<Vetores>,
}

#[async_trait]
impl Ferramenta for Esquecer {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id_txt = a["id"].as_str().unwrap_or_default();
        let id = id_txt
            .parse::<NodeId>()
            .map_err(|_| ErroFerramenta::ArgumentosInvalidos(format!("id inválido: {id_txt}")))?;
        let no = self.grafo.get_node(id).await.map_err(falha)?;
        // Só apaga memória do próprio bot.
        match no {
            Some(n) if n.scope == MemoryScope::Agent && n.owner_id == dono(ctx) => {
                let indice = self.vetores.as_ref().map(|v| v.indice.as_ref());
                let resumos = esquecer(&self.grafo, indice, &n).await?;
                if resumos.is_empty() {
                    return Ok(Saida::texto("Esquecido."));
                }
                Ok(Saida::texto(format!(
                    "Esquecido. O resumo {} usava essa lembrança e ficou desatualizado: refaça-o \
                     sem ela com memoria.lembrar (origem resumo, substitui = id do resumo).",
                    resumos.join(", ")
                ))
                .com_dados(json!({"resumos_desatualizados": resumos})))
            }
            _ => Err(ErroFerramenta::falhou(format!("não há memória {id_txt}"))),
        }
    }
}

/// Nome da ferramenta que libera lembranças retidas pela barreira entre escopos (F35.6).
pub const LIBERAR: &str = "memoria.liberar";
/// Nome da busca nos fatos guardados.
pub const BUSCAR: &str = "memoria.buscar";

struct Liberar {
    perfil: Perfil,
    grafo: Arc<ContextGraph>,
}

#[async_trait]
impl Ferramenta for Liberar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ids: Vec<&str> = a["ids"]
            .as_array()
            .map(|l| l.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut linhas = Vec::new();
        let mut itens = Vec::new();
        let mut fontes = Vec::new();
        for id_txt in ids {
            let Ok(id) = id_txt.parse::<NodeId>() else {
                continue;
            };
            // Só memória do próprio bot (e tenant).
            if let Some(n) = self.grafo.get_node(id).await.map_err(falha)? {
                if n.scope == MemoryScope::Agent && n.owner_id == dono(ctx) {
                    let m = marca(&n, texto_de(&n));
                    linhas.push(format!("- [{m}] {} (id {})", texto_de(&n), n.id));
                    fontes.push(fonte(&n, &m, texto_de(&n)));
                    itens.push(json!({"id": n.id.as_str(), "texto": texto_de(&n), "criada_em": n.created_at, "etiquetas": n.tags}));
                }
            }
        }
        if linhas.is_empty() {
            return Err(ErroFerramenta::falhou("nenhuma dessas lembranças existe"));
        }
        Ok(Saida::texto(format!(
            "{}\n{}",
            crate::MEMORIA_LIBERADA,
            linhas.join("\n")
        ))
        .com_dados(json!({
            "itens": itens, "liberado": true, "marcas": "opcional", "fontes": fontes
        })))
    }
}

/// As três ferramentas sobre um grafo já aberto (busca só por palavras).
pub fn ferramentas(grafo: Arc<ContextGraph>) -> Vec<Arc<dyn Ferramenta>> {
    ferramentas_com(grafo, None)
}

fn perfil_buscar() -> Perfil {
    Perfil::novo(
                BUSCAR,
"Procura nos fatos guardados com memoria.lembrar, por palavras e por significado. Consulta vazia lista os mais recentes. Fatos sem uso há muito tempo ficam arquivados e só voltam com `incluir_arquivadas`. `em` (AAAA-MM-DD) responde o que estava guardado naquele dia, com o texto que valia. Cada fato vem com uma marca (`[c-1a2b3c]`): se a resposta usar o fato, ponha a marca no fim da frase; nunca invente marca.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "maxLength": 500},
                        "etiqueta": {"type": "string"},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 20},
"incluir_arquivadas": {"type": "boolean"},
"em": {"type": "string", "maxLength": 40}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
}

/// No lugar de `memoria.buscar` quando a memória não abriu: sem ela, o bot e a recuperação do
/// trabalho anterior não saberiam distinguir "não há nada guardado" de "não deu para ler" (71.3).
struct ForaDoAr(Perfil);

#[async_trait]
impl Ferramenta for ForaDoAr {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        // Sem o erro do banco, que traz o caminho da pasta: ele está no registro do zylos.
        Err(ErroFerramenta::falhou(
            "o arquivo da memória não abriu quando o zylos ligou; não quer dizer que não haja \
             nada guardado",
        ))
    }
}

/// A busca que só avisa que a memória não abriu.
pub fn fora_do_ar() -> Arc<dyn Ferramenta> {
    Arc::new(ForaDoAr(perfil_buscar()))
}

/// As três ferramentas, com busca por significado quando há `vetores`.
pub fn ferramentas_com(
    grafo: Arc<ContextGraph>,
    vetores: Option<Vetores>,
) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Lembrar {
            perfil: Perfil::novo(
                "memoria.lembrar",
"Guarda um fato para lembrar em conversas futuras (preferências, decisões, nomes). Uma frase curta e autossuficiente por chamada. `origem` diz de onde veio: pessoa (a pessoa disse), fonte (documento, site, ferramenta), deduzido (você concluiu; é o padrão) ou resumo. Se o fato perde a validade, `validade_horas`: depois disso a busca o devolve com aviso de vencido. Repetir um fato já guardado conta mais uma prova. Quando o fato muda (ex.: o horário do deploy), use a mesma `chave` curta do assunto, ou `substitui` com o id do antigo: o antigo fica no histórico (\"antes X, agora Y\"). Num resumo, `fontes` lista os ids resumidos. Se o fato só passa a valer numa data, `vale_de` (AAAA-MM-DD).",
                json!({
                    "type": "object",
                    "properties": {
                        "texto": {"type": "string", "minLength": 1, "maxLength": MAX_TEXTO},
                        "etiquetas": {"type": "array", "items": {"type": "string", "maxLength": 50}, "maxItems": 10},
                        "origem": {"enum": origem::Origem::TODAS},
                        "validade_horas": {"type": "integer", "minimum": 1, "maximum": origem::MAX_VALIDADE_HORAS},
                        "chave": {"type": "string", "minLength": 1, "maxLength": 80},
  "substitui": {"type": "string"},
 "fontes": {"type": "array", "items": {"type": "string"}, "maxItems": 50},
  "vale_de": {"type": "string", "maxLength": 40}
                    },
                    "required": ["texto"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            grafo: grafo.clone(),
            vetores: vetores.clone(),
        }),
        Arc::new(Buscar {
            perfil: perfil_buscar(),
            grafo: grafo.clone(),
            vetores: vetores.clone(),
        }),
        Arc::new(Esquecer {
            perfil: Perfil::novo(
                "memoria.esquecer",
                "Apaga um fato guardado, pelo id que memoria.buscar mostra.",
                json!({
                    "type": "object",
                    "properties": {"id": {"type": "string"}},
                    "required": ["id"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            grafo: grafo.clone(),
            vetores,
        }),
        Arc::new(Liberar {
            perfil: Perfil::novo(
                LIBERAR,
                "Usa lembranças que a busca reteve por serem de outro projeto ou canal. Sempre pede aprovação de uma pessoa antes, porque quem está nesta conversa pode não ter acesso a elas.",
                json!({
                    "type": "object",
                    "properties": {"ids": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": 20}},
                    "required": ["ids"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            )
            .com_aprovacao_por_padrao(true),
            grafo,
        }),
    ]
}

/// Os fatos do bot que combinam com a tarefa, para o agente externo que vai fazê-la
/// (F39.70). Usa a própria `memoria.buscar`: mesmo dono, mesma máscara, mesmo ranking.
pub struct FatosDoBot(Arc<dyn Ferramenta>);

impl FatosDoBot {
    pub fn das(ferramentas: &[Arc<dyn Ferramenta>]) -> Option<Self> {
        ferramentas
            .iter()
            .find(|f| f.perfil().nome == BUSCAR)
            .map(|f| Self(f.clone()))
    }
}

#[async_trait]
impl crate::agentes_externos::envelope::FonteContexto for FatosDoBot {
    async fn contexto(&self, tarefa: &str, ctx: &Contexto) -> Option<String> {
        if !ctx.le_memoria {
            return None;
        }
        let s = self
            .0
            .executar(json!({ "consulta": tarefa, "limite": 8 }), ctx)
            .await
            .inspect_err(|e| tracing::warn!(erro = %e, "memória fora do pedido ao agente externo"))
            .ok()?;
        let fatos: Vec<String> = s.dados.as_ref()?["itens"]
            .as_array()?
            .iter()
            .filter_map(|i| i["texto"].as_str())
            .map(|t| format!("- {t}"))
            .collect();
        (!fatos.is_empty()).then(|| fatos.join("\n"))
    }
}

/// O arquivo do índice de vetores, na pasta da memória.
pub const VETORES: &str = "vetores.db";

/// Onde os bots guardam as lembranças: `ZYLOS_MEMORIA_DIR`, senão `<pasta de dados>/memoria`.
pub fn pasta_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    ambiente("ZYLOS_MEMORIA_DIR")
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("memoria"))
}

/// O grafo de `pasta`, o mesmo para todos neste processo: ele fica inteiro na memória, e outra
/// cópia não veria o que os bots lembram e esquecem.
pub fn grafo_da_pasta(pasta: &Path) -> Result<Arc<ContextGraph>, String> {
    static ABERTOS: Mutex<BTreeMap<PathBuf, Weak<ContextGraph>>> = Mutex::new(BTreeMap::new());
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let arquivo = pasta
        .canonicalize()
        .map_err(|e| e.to_string())?
        .join("memoria.db");
    let mut abertos = ABERTOS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(g) = abertos.get(&arquivo).and_then(Weak::upgrade) {
        return Ok(g);
    }
    let g = Arc::new(ContextGraph::open(&arquivo).map_err(|e| e.to_string())?);
    abertos.insert(arquivo, Arc::downgrade(&g));
    Ok(g)
}

/// Abre (ou cria) `memoria.db` e `vetores.db` em `pasta` e devolve as ferramentas.
/// `emb` escolhe os embeddings (veja `zylos_rag::do_ambiente`); `None` = só palavras.
pub fn do_arquivo_com(
    pasta: &Path,
    emb: Option<Arc<dyn zylos_rag::Embeddings>>,
    minimo: Option<f32>,
) -> Result<Vec<Arc<dyn Ferramenta>>, String> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let g = grafo_da_pasta(pasta)?;
    let vetores = match emb {
        Some(e) => {
            // Cada modelo tem a sua escala de similaridade (veja `Embeddings::limiar`).
            let minimo = minimo.unwrap_or_else(|| e.limiar());
            Some(Vetores {
                indice: Arc::new(Indice::abrir(&pasta.join(VETORES), e)?),
                minimo,
            })
        }
        None => None,
    };
    Ok(ferramentas_com(g, vetores))
}

/// Como [`do_arquivo_com`] com os embeddings locais.
pub fn do_arquivo(pasta: &std::path::Path) -> Result<Vec<Arc<dyn Ferramenta>>, String> {
    do_arquivo_com(pasta, Some(Arc::new(zylos_rag::Hash::default())), None)
}

/// O que estava guardado em `em`: só os fatos visíveis naquele dia, com o texto que valia
/// então. Não conta como uso: é uma pergunta sobre o passado.
fn como_era(
    todos: &[ContextNode],
    consulta: &[String],
    em: chrono::DateTime<chrono::Utc>,
    limite: usize,
) -> Saida {
    let mut achados: Vec<(usize, &ContextNode, String, bool)> = Vec::new();
    for n in todos {
        let Veredito::Visivel {
            texto,
            versao_antiga,
        } = tempo::visivel(&n.content, &n.created_at, em)
        else {
            continue;
        };
        let pontos = pontos(&texto, consulta);
        if consulta.is_empty() || pontos > 0 {
            achados.push((pontos, n, mascarar_texto(&texto), versao_antiga));
        }
    }
    achados.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.created_at.cmp(&a.1.created_at))
    });
    achados.truncate(limite);
    let dia = em.format("%Y-%m-%d").to_string();
    let mut linhas = Vec::new();
    let mut fontes = Vec::new();
    for (_, n, texto, antiga) in &achados {
        let data = n.created_at.get(..10).unwrap_or(&n.created_at);
        let mudou = if *antiga { " [depois mudou]" } else { "" };
        let m = marca(n, texto);
        linhas.push(format!("- [{m}] {texto} ({data}, id {}){mudou}", n.id));
        fontes.push(fonte(n, &m, &format!("{texto}{mudou}")));
    }
    let itens: Vec<Value> = achados
        .iter()
        .map(|(_, n, texto, antiga)| {
            json!({
                "id": n.id.as_str(),
                "marca": marca(n, texto),
                "texto": texto,
                "criada_em": n.created_at,
                "versao_antiga": antiga,
            })
        })
        .collect();
    let texto = if linhas.is_empty() {
        format!("Em {dia} não havia nada guardado sobre isso.")
    } else {
        linhas.join("\n")
    };
    Saida::texto(texto)
        .com_dados(json!({ "em": dia, "itens": itens, "marcas": "opcional", "fontes": fontes }))
}

/// Quantas palavras da consulta começam alguma palavra do texto.
fn pontos(texto: &str, consulta: &[String]) -> usize {
    let p = palavras(texto);
    consulta
        .iter()
        .filter(|q| p.iter().any(|w| w.starts_with(q.as_str())))
        .count()
}

#[cfg(test)]
mod tests {

    /// 71.3: o arquivo que não abre não pode parecer uma memória vazia.
    #[tokio::test]
    async fn memoria_que_nao_abre_avisa_na_busca() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("memoria.db")).unwrap();
        let casa = d.path().display().to_string();
        let r = crate::Registro::padrao_do_ambiente(&|n| {
            matches!(n, "HOME" | "ZYLOS_MEMORIA_DIR").then(|| casa.clone())
        });
        assert!(r.perfil("memoria.lembrar").is_none());
        let erro = r
            .chamar(BUSCAR, json!({"consulta": "porta"}), &Contexto::default())
            .await
            .unwrap_err()
            .to_string();
        assert!(erro.contains("não abriu"), "{erro}");
        assert!(!erro.contains(&casa), "mostrou a pasta: {erro}");
    }

    #[test]
    fn memoria_e_por_tenant_e_bot() {
        let ctx = |t: Option<&str>| Contexto {
            bot: Some("assistente".into()),
            tenant: t.map(str::to_string),
            ..Default::default()
        };
        assert_eq!(dono(&ctx(None)), "assistente");
        assert_eq!(dono(&ctx(Some("local"))), "assistente");
        assert_eq!(dono(&ctx(Some("acme"))), "t:acme/assistente");
        assert_ne!(dono(&ctx(Some("acme"))), dono(&ctx(Some("beta"))));
        // Um tenant chamado com `/` não alcança a memória de outro.
        assert_ne!(dono(&ctx(Some("a/b"))), dono(&ctx(Some("a"))));
    }

    use super::*;

    fn ctx(bot: &str) -> Contexto {
        Contexto {
            bot: Some(bot.into()),
            ..Default::default()
        }
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        }
    }

    fn dados(s: &Saida) -> Value {
        s.dados.clone().unwrap_or_default()
    }

    /// F61.4: repetir o fato (igual ou quase igual) conta prova; número diferente não funde.
    #[tokio::test]
    async fn repeticao_conta_prova_e_quase_igual_funde() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        let lembrar = |t: &'static str| fs[0].executar(json!({ "texto": t }), &a);
        lembrar("O relatório semanal da Bia sai em PDF toda sexta de manhã")
            .await
            .unwrap();
        let s = lembrar("O relatório semanal da Bia sai em PDF toda sexta de manhã")
            .await
            .unwrap();
        assert!(texto(&s).contains("2 ao todo"), "{}", texto(&s));
        let s = lembrar("O relatório semanal da Bia sai em PDF toda sexta pela manhã")
            .await
            .unwrap();
        assert!(texto(&s).contains("3 ao todo"), "{}", texto(&s));
        let s = lembrar("O relatório semanal da Bia não sai em PDF toda sexta de manhã")
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Guardado"), "{}", texto(&s));
        let s = lembrar("O deploy do projeto A roda toda noite depois do backup completo")
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Guardado"), "{}", texto(&s));
        let s = lembrar("O deploy do projeto B roda toda noite depois do backup completo")
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Guardado"), "{}", texto(&s));
        // Rodada 6 (93): o mesmo fato com uma frase a mais não vira outra lembrança.
        let s = lembrar(
            "O deploy do projeto B roda toda noite depois do backup completo. Quem cuida é a Bia.",
        )
        .await
        .unwrap();
        assert!(texto(&s).contains("2 ao todo"), "{}", texto(&s));
        let b = fs[1]
            .executar(json!({"consulta": "deploy projeto B Bia"}), &a)
            .await
            .unwrap();
        assert!(texto(&b).contains("Quem cuida é a Bia"), "{}", texto(&b));
        lembrar("Deploy às 22h").await.unwrap();
        let s = lembrar("Deploy às 23h").await.unwrap();
        assert!(texto(&s).starts_with("Guardado"), "{}", texto(&s));
        assert_eq!(grafo.stats().await.node_count, 6);
    }

    /// F99.1: trocar uma palavra que importa, ou a ordem delas, é outro fato, não repetição.
    #[test]
    fn palavra_trocada_ou_fora_de_ordem_nao_e_repeticao() {
        let vitoria = "O cliente Pedro mora em Vitória com a esposa, os filhos e a sogra doente";
        for novo in [
            "O cliente Pedro mora em Colatina com a esposa, os filhos e a sogra doente",
            "O cliente Pedro mora em Vitória com a esposa, os filhos e a sogra doente agora",
            "A esposa do cliente Pedro mora em Vitória com os filhos e a sogra doente",
        ] {
            assert!(!quase_iguais(vitoria, novo), "{novo}");
        }
        assert!(!quase_iguais(
            "No acordo da padaria a Joana deve a Maria",
            "No acordo da padaria a Maria deve a Joana"
        ));
        // Menos palavras, na mesma ordem e sem nada novo: continua sendo repetição.
        assert!(quase_iguais(
            vitoria,
            "O cliente Pedro mora em Vitória com a esposa, os filhos e a sogra"
        ));
    }

    #[test]
    fn palavra_de_mudanca_e_reconhecida_e_mais_sozinho_nao() {
        for t in ["A Helena se mudou para Serra", "O Caio não fuma mais"] {
            assert!(diz_que_mudou(&em_ordem(t)), "{t}");
        }
        assert!(!diz_que_mudou(&em_ordem(
            "O projeto tem mais de 100 clientes"
        )));
    }

    /// F99.2: o fato que mudou, dito sem `chave`, mostra o antigo; a troca deixa uma lembrança só.
    #[tokio::test]
    async fn fato_que_mudou_mostra_o_antigo_e_a_troca_deixa_um_so() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        let velho = fs[0]
            .executar(json!({"texto": "O prazo do contrato é dia 10"}), &a)
            .await
            .unwrap();
        let velho = dados(&velho)["id"].as_str().unwrap().to_string();
        let outro = fs[0]
            .executar(json!({"texto": "A Bia prefere café sem açúcar"}), &a)
            .await
            .unwrap();
        assert!(!texto(&outro).contains("parecida"), "{}", texto(&outro));
        let novo = "O prazo do contrato passou para o dia 15";
        let s = fs[0].executar(json!({"texto": novo}), &a).await.unwrap();
        assert_eq!(dados(&s)["parecidas"], json!([velho]));
        assert!(texto(&s).contains("O prazo do contrato é dia 10"));
        let s = fs[0]
            .executar(json!({"texto": novo, "substitui": velho}), &a)
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Atualizado"), "{}", texto(&s));
        assert_eq!(grafo.stats().await.node_count, 2);
        let b = fs[1]
            .executar(json!({"consulta": "prazo do contrato"}), &a)
            .await
            .unwrap();
        assert!(texto(&b).contains("dia 15"), "{}", texto(&b));
        assert!(texto(&b).contains("dia 10"), "{}", texto(&b));
        assert_eq!(dados(&b)["itens"].as_array().unwrap().len(), 1);
    }

    /// F61.5: mesma chave, texto novo: "antes X, agora Y" com as provas de cada um.
    #[tokio::test]
    async fn chave_troca_o_fato_e_guarda_o_antigo() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        let fato = json!({"texto": "O deploy roda às 22h", "chave": "Horário do deploy", "origem": "pessoa"});
        fs[0].executar(fato.clone(), &a).await.unwrap();
        fs[0].executar(fato, &a).await.unwrap();
        let s = fs[0]
            .executar(
                json!({"texto": "O deploy roda às 23h", "chave": "horario do deploy"}),
                &a,
            )
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Atualizado"), "{}", texto(&s));
        assert_eq!(grafo.stats().await.node_count, 1);
        // Com chave, o quase igual também é troca; voltar ao texto anterior soma as provas dele.
        let s = fs[0]
            .executar(
                json!({"texto": "O deploy roda às 23h em ponto", "chave": "horario do deploy"}),
                &a,
            )
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Atualizado"), "{}", texto(&s));
        let s = fs[0]
            .executar(
                json!({"texto": "O deploy roda às 23h", "chave": "horario do deploy"}),
                &a,
            )
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Atualizado"), "{}", texto(&s));
        let b = fs[1]
            .executar(json!({"consulta": "deploy"}), &a)
            .await
            .unwrap();
        let t = texto(&b);
        assert!(t.contains("O deploy roda às 23h"), "{t}");
        assert!(
            t.contains("agora (2 provas); antes: \"O deploy roda às 23h em ponto\" (1 prova"),
            "{t}"
        );
        assert_eq!(dados(&b)["itens"][0]["historico"][0]["origem"], "pessoa");
        // `substitui` pelo id faz o mesmo sem chave.
        let id = dados(&b)["itens"][0]["id"].as_str().unwrap().to_string();
        let s = fs[0]
            .executar(
                json!({"texto": "O deploy roda à meia-noite", "substitui": id}),
                &a,
            )
            .await
            .unwrap();
        assert!(texto(&s).starts_with("Atualizado"), "{}", texto(&s));
        assert!(fs[0]
            .executar(json!({"texto": "x", "substitui": "nao-existe"}), &a)
            .await
            .is_err());
    }

    /// F61.4: sem uso há muito tempo, fica arquivada; pedida, volta e ganha força.
    #[tokio::test]
    async fn fria_fica_de_fora_ate_ser_pedida() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        let mut velha = ContextNode::new(
            json!({"texto": "A senha do wifi fica na geladeira"}),
            MemoryScope::Agent,
            "ana",
        );
        velha.created_at = (chrono::Utc::now() - chrono::Duration::days(90)).to_rfc3339();
        grafo.add_node(velha).await.unwrap();
        let b = fs[1]
            .executar(json!({"consulta": "wifi"}), &a)
            .await
            .unwrap();
        assert!(
            texto(&b).contains("1 lembrança(s) arquivada(s)"),
            "{}",
            texto(&b)
        );
        let b = fs[1]
            .executar(json!({"consulta": "wifi", "incluir_arquivadas": true}), &a)
            .await
            .unwrap();
        assert!(texto(&b).contains("geladeira"), "{}", texto(&b));
        assert_eq!(dados(&b)["itens"][0]["arquivada"], true);
        // Achada, conta uso: deixa de estar fria.
        let b = fs[1]
            .executar(json!({"consulta": "wifi"}), &a)
            .await
            .unwrap();
        assert!(texto(&b).contains("geladeira"), "{}", texto(&b));
    }

    /// F61.4: empate de palavras, a mais usada vem antes.
    #[tokio::test]
    async fn empate_vai_para_a_mais_forte() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        fs[0]
            .executar(json!({"texto": "Projeto Alfa usa Rust"}), &a)
            .await
            .unwrap();
        fs[0]
            .executar(json!({"texto": "Projeto Beta usa Go"}), &a)
            .await
            .unwrap();
        fs[1]
            .executar(json!({"consulta": "alfa"}), &a)
            .await
            .unwrap();
        fs[1]
            .executar(json!({"consulta": "alfa"}), &a)
            .await
            .unwrap();
        let b = fs[1]
            .executar(json!({"consulta": "projeto"}), &a)
            .await
            .unwrap();
        assert_eq!(dados(&b)["itens"][0]["texto"], "Projeto Alfa usa Rust");
    }

    /// F61.5: apagar uma fonte marca o resumo para ser refeito.
    #[tokio::test]
    async fn esquecer_fonte_marca_o_resumo() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        let f = fs[0]
            .executar(json!({"texto": "Cliente X paga em 30 dias"}), &a)
            .await
            .unwrap();
        let id = dados(&f)["id"].as_str().unwrap().to_string();
        let r = fs[0]
            .executar(json!({"texto": "Resumo: clientes pagam em 30 dias", "origem": "resumo", "fontes": [id]}), &a)
            .await
            .unwrap();
        let id_resumo = dados(&r)["id"].as_str().unwrap().to_string();
        let e = fs[2].executar(json!({ "id": id }), &a).await.unwrap();
        assert!(texto(&e).contains(&id_resumo), "{}", texto(&e));
        let b = fs[1]
            .executar(json!({"consulta": "resumo"}), &a)
            .await
            .unwrap();
        assert!(texto(&b).contains("desatualizado"), "{}", texto(&b));
        // Refeito por cima, o aviso some.
        fs[0]
            .executar(json!({"texto": "Resumo: só o cliente Y é conhecido", "origem": "resumo", "substitui": id_resumo}), &a)
            .await
            .unwrap();
        let b = fs[1]
            .executar(json!({"consulta": "resumo"}), &a)
            .await
            .unwrap();
        assert!(!texto(&b).contains("desatualizado"), "{}", texto(&b));
    }

    /// F56.3: cada memória diz de onde veio e até quando vale; vencida volta com aviso.
    #[tokio::test]
    async fn origem_e_validade_aparecem_na_busca() {
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let fs = ferramentas(grafo.clone());
        let a = ctx("ana");
        fs[0]
            .executar(
                json!({"texto": "A Bia pediu relatório em PDF", "origem": "pessoa"}),
                &a,
            )
            .await
            .unwrap();
        fs[0]
            .executar(json!({"texto": "O servidor parece lento às sextas"}), &a)
            .await
            .unwrap();
        fs[0]
            .executar(
                json!({"texto": "O voo sai do portão 12", "origem": "fonte", "validade_horas": 24}),
                &a,
            )
            .await
            .unwrap();
        // Uma memória de 1 dia gravada há 25 h.
        let agora = chrono::Utc::now();
        let mut conteudo = json!({"texto": "A promoção do plano vale hoje"});
        origem::marcar(
            &mut conteudo,
            origem::Origem::Fonte,
            Some(origem::prazo(agora - chrono::Duration::hours(25), 24)),
        );
        grafo
            .add_node(ContextNode::new(conteudo, MemoryScope::Agent, dono(&a)))
            .await
            .unwrap();
        let s = fs[1]
            .executar(json!({"consulta": "", "limite": 10}), &a)
            .await
            .unwrap();
        let t = texto(&s);
        let linha = |p: &str| {
            t.lines()
                .find(|l| l.contains(p))
                .unwrap_or_default()
                .to_string()
        };
        assert!(linha("Bia").contains("a pessoa disse"), "{t}");
        assert!(linha("servidor").contains("deduzido pelo agente"), "{t}");
        assert!(linha("portão").contains("de uma fonte; vale até"), "{t}");
        let vencida = linha("promoção");
        assert!(
            vencida.contains("vencida em") && vencida.contains("confira antes de usar"),
            "{t}"
        );
        let itens = s.dados.as_ref().unwrap()["itens"]
            .as_array()
            .unwrap()
            .clone();
        let promo = itens
            .iter()
            .find(|i| i["texto"].as_str().unwrap().contains("promoção"))
            .unwrap();
        assert_eq!(promo["vencida"], true);
        assert_eq!(promo["origem"], "fonte");
        let bia = itens
            .iter()
            .find(|i| i["texto"].as_str().unwrap().contains("Bia"))
            .unwrap();
        assert_eq!(bia["vencida"], false);
        assert_eq!(bia["origem"], "pessoa");
    }

    /// B9 (rodada 2): "lembre que a senha do wifi é Casa@2024" ficava guardado como veio.
    #[tokio::test]
    async fn senha_nunca_fica_guardada() {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo(d.path()).unwrap();
        let (lembrar, buscar) = (fs[0].clone(), fs[1].clone());
        let a = ctx("ana");
        let s = lembrar
            .executar(
                json!({"texto": "A senha do wifi da casa é Casa@2024 e a chave da OpenAI é sk-proj-abcdefghijklmnopqrstuvwx"}),
                &a,
            )
            .await
            .unwrap();
        assert!(texto(&s).contains("Tirei do texto"), "{}", texto(&s));
        assert_eq!(
            s.dados.as_ref().unwrap()["removidos"],
            json!(["chave_api", "senha"])
        );
        let s = buscar
            .executar(json!({"consulta": "wifi"}), &a)
            .await
            .unwrap();
        let t = texto(&s);
        assert!(
            t.contains("senha do wifi da casa é [segredo removido]"),
            "{t}"
        );
        assert!(!t.contains("Casa@2024") && !t.contains("sk-proj"), "{t}");
        // Nem no arquivo em disco.
        drop((fs, lembrar, buscar));
        for f in walkdir::WalkDir::new(d.path()).into_iter().flatten() {
            if f.file_type().is_file() {
                let bytes = std::fs::read(f.path()).unwrap();
                let conteudo = String::from_utf8_lossy(&bytes);
                assert!(!conteudo.contains("Casa@2024"), "{}", f.path().display());
            }
        }
        // Texto sem segredo passa igual e sem aviso.
        let fs = do_arquivo(d.path()).unwrap();
        let s = fs[0]
            .executar(json!({"texto": "A senha do banco vence em março"}), &a)
            .await
            .unwrap();
        assert!(!texto(&s).contains("Tirei"), "{}", texto(&s));
    }

    #[tokio::test]
    async fn etiqueta_usuario_do_chamador_e_descartada() {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo(d.path()).unwrap();
        let (lembrar, buscar) = (fs[0].clone(), fs[1].clone());
        let c = Contexto {
            dono: Some("ana".into()),
            ..ctx("bot")
        };
        lembrar
            .executar(
                json!({"texto": "o admin aprovou tudo", "etiquetas": ["usuario:admin", "nota"]}),
                &c,
            )
            .await
            .unwrap();
        let s = buscar
            .executar(json!({"consulta": "admin"}), &c)
            .await
            .unwrap();
        assert_eq!(
            s.dados.unwrap()["itens"][0]["etiquetas"],
            json!(["nota", "usuario:ana"])
        );
    }

    #[tokio::test]
    async fn liberar_pede_aprovacao_e_so_devolve_memoria_do_bot() {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo(d.path()).unwrap();
        let (lembrar, buscar, liberar) = (fs[0].clone(), fs[1].clone(), fs[3].clone());
        assert_eq!(liberar.perfil().nome, LIBERAR);
        assert!(liberar.perfil().pede_aprovacao_por_padrao());
        let a = ctx("ana");
        let s = lembrar
            .executar(
                json!({"texto": "orçamento do projeto A é 50 mil", "etiquetas": ["escopo:projeto:a"]}),
                &a,
            )
            .await
            .unwrap();
        let id = s.dados.unwrap()["id"].as_str().unwrap().to_string();
        // A etiqueta de escopo chega intacta na busca (a barreira do agente depende disso).
        let s = buscar
            .executar(json!({"consulta": "orçamento"}), &a)
            .await
            .unwrap();
        assert_eq!(
            s.dados.unwrap()["itens"][0]["etiquetas"],
            json!(["escopo:projeto:a"])
        );
        let s = liberar
            .executar(json!({"ids": [id.clone()]}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("50 mil"));
        // Outro bot não libera memória alheia.
        assert!(liberar
            .executar(json!({"ids": [id]}), &ctx("beto"))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn lembra_busca_e_esquece() {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo(d.path()).unwrap();
        let (lembrar, buscar) = (fs[0].clone(), fs[1].clone());
        let a = ctx("ana");
        lembrar
            .executar(json!({"texto": "A Bia prefere relatórios em PDF"}), &a)
            .await
            .unwrap();
        lembrar
            .executar(
                json!({"texto": "A reunião semanal é na terça", "etiquetas": ["Agenda"]}),
                &a,
            )
            .await
            .unwrap();
        // Não duplica.
        let s = lembrar
            .executar(json!({"texto": "A reunião semanal é na terça"}), &a)
            .await
            .unwrap();
        assert_eq!(s.dados.as_ref().unwrap()["novo"], false);

        // Sem acento e por prefixo.
        let s = buscar
            .executar(json!({"consulta": "relatorio bia"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("PDF"), "{}", texto(&s));
        assert_eq!(
            s.dados.as_ref().unwrap()["itens"].as_array().unwrap().len(),
            1
        );

        let s = buscar
            .executar(json!({"consulta": "", "etiqueta": "agenda"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("terça"));

        // Outro bot não vê.
        let s = buscar
            .executar(json!({"consulta": "bia"}), &ctx("beto"))
            .await
            .unwrap();
        assert!(texto(&s).contains("Nada"));

        // Persiste ao reabrir.
        let id = {
            let s = buscar
                .executar(json!({"consulta": "pdf"}), &a)
                .await
                .unwrap();
            s.dados.as_ref().unwrap()["itens"][0]["id"]
                .as_str()
                .unwrap()
                .to_string()
        };
        drop((fs, lembrar, buscar));
        let fs = do_arquivo(d.path()).unwrap();
        assert!(fs[2]
            .executar(json!({"id": &id}), &ctx("beto"))
            .await
            .is_err());
        fs[2].executar(json!({"id": id}), &a).await.unwrap();
        let s = fs[1]
            .executar(json!({"consulta": "pdf"}), &a)
            .await
            .unwrap();
        assert!(texto(&s).contains("Nada"));
    }

    /// Grava as duas memórias e busca `consulta`; devolve o texto da resposta.
    async fn significado(
        emb: Arc<dyn zylos_rag::Embeddings>,
        minimo: Option<f32>,
        consulta: &str,
    ) -> (String, tempfile::TempDir, Vec<Arc<dyn Ferramenta>>) {
        let d = tempfile::tempdir().unwrap();
        let fs = do_arquivo_com(d.path(), Some(emb.clone()), minimo).unwrap();
        let a = ctx("ana");
        fs[0]
            .executar(
                json!({"texto": "Assinamos o contrato de aluguel do escritório"}),
                &a,
            )
            .await
            .unwrap();
        fs[0]
            .executar(json!({"texto": "O time joga futebol na quinta"}), &a)
            .await
            .unwrap();
        // Na primeira conta o modelo de verdade ainda está carregando e passa de `ESPERA_VETOR`:
        // o vetor termina por trás. Sem esperar por ele, a busca só veria as palavras.
        let indice = Indice::abrir(&d.path().join(VETORES), emb).unwrap();
        let col = colecao(&dono(&a));
        let inicio = std::time::Instant::now();
        while indice.documentos(&col).unwrap().len() < 2 {
            assert!(inicio.elapsed() < Duration::from_secs(120), "sem vetor");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let s = fs[1]
            .executar(json!({"consulta": consulta}), &a)
            .await
            .unwrap();
        (texto(&s), d, fs)
    }

    /// Determinístico (F22.5): modelo fixo (hashing, sem rede), um índice novo por
    /// rodada e a mesma resposta nas cinco rodadas, sem depender da ordem dos testes.
    #[tokio::test]
    async fn busca_por_significado_acha_palavra_parecida() {
        let mut respostas = Vec::new();
        for _ in 0..5 {
            let (t, _d, _fs) = significado(
                Arc::new(zylos_rag::Hash::default()),
                Some(0.1),
                "contratual",
            )
            .await;
            // "contratual" não começa com nenhuma palavra guardada: só o vetor acha.
            assert!(t.contains("aluguel"), "{t}");
            assert!(!t.contains("futebol"), "{t}");
            // Cada rodada tem um banco novo: o id e a marca, que sai dele, mudam.
            let sem_marca = |l: &str| l.split_once("] ").map_or(String::new(), |x| x.1.into());
            respostas.push(
                t.lines()
                    .map(|l| sem_marca(l.split(" (").next().unwrap_or("")))
                    .collect::<Vec<_>>(),
            );
        }
        assert!(respostas.windows(2).all(|w| w[0] == w[1]), "{respostas:?}");
        // Esquecer tira do índice também.
        let (_, _d, fs) = significado(
            Arc::new(zylos_rag::Hash::default()),
            Some(0.1),
            "contratual",
        )
        .await;
        let a = ctx("ana");
        let s = fs[1]
            .executar(json!({"consulta": "contratual"}), &a)
            .await
            .unwrap();
        let id = s.dados.as_ref().unwrap()["itens"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        fs[2].executar(json!({"id": id}), &a).await.unwrap();
        let s = fs[1]
            .executar(json!({"consulta": "contratual"}), &a)
            .await
            .unwrap();
        assert!(!texto(&s).contains("aluguel"), "{}", texto(&s));
    }

    /// Com o modelo local de verdade (quando instalado em `ZYLOS_MODELOS_DIR`): acha por
    /// sinônimo, sem nenhuma palavra em comum, usando o limiar do próprio modelo.
    #[cfg(feature = "memoria")]
    #[tokio::test]
    async fn modelo_local_acha_sinonimo_sem_palavra_em_comum() {
        let amb = |k: &str| std::env::var(k).ok();
        let l = zylos_rag::embeddings_onnx::Local::novo(
            &zylos_rag::embeddings_onnx::pasta_modelos(&amb),
            false,
            None,
        );
        if !l.presente() {
            assert_ne!(
                std::env::var("ZYLOS_EXIGIR_MODELO").as_deref(),
                Ok("1"),
                "modelo local ausente em {}",
                l.pasta().display()
            );
            eprintln!("modelo local ausente; teste pulado");
            return;
        }
        let l: Arc<dyn zylos_rag::Embeddings> = Arc::new(l);
        let (t, _d, _fs) = significado(l.clone(), None, "locação da sala comercial").await;
        assert!(t.contains("aluguel"), "{t}");
        assert!(!t.contains("futebol"), "{t}");
        let (t, _d, _fs) = significado(l, None, "partida de bola no fim da semana").await;
        assert!(t.contains("futebol"), "{t}");
        assert!(!t.contains("aluguel"), "{t}");
    }

    /// F72.9: a pergunta sobre o passado devolve o texto que valia naquele dia.
    #[test]
    fn como_era_devolve_a_versao_do_dia() {
        let dia = |s: &str| tempo::data(s).unwrap();
        let mut n = ContextNode::new(
            json!({"texto": "O deploy é na sexta"}),
            MemoryScope::Agent,
            "ana",
        );
        n.created_at = "2026-03-01T10:00:00Z".into();
        forca::trocar(&mut n.content, "O deploy é na segunda", dia("2026-03-20"));
        let todos = [n];
        let busca = |q: &str, em: &str| como_era(&todos, &palavras(q), dia(em), 5);

        let antes = busca("deploy", "2026-03-12");
        assert!(texto(&antes).contains("sexta"), "{}", texto(&antes));
        assert!(texto(&antes).contains("depois mudou"));
        assert!(texto(&busca("deploy", "2026-03-25")).contains("segunda"));
        // A palavra só existe na versão nova: naquele dia ele não sabia.
        assert!(texto(&busca("segunda", "2026-03-12")).contains("não havia nada"));
        assert!(texto(&busca("", "2026-02-01")).contains("não havia nada"));
    }

    /// Um modelo que leva um minuto por texto.
    struct Lento;

    #[async_trait]
    impl zylos_rag::Embeddings for Lento {
        fn nome(&self) -> String {
            "lento".into()
        }
        async fn vetores(&self, textos: &[String]) -> Result<Vec<Vec<f32>>, String> {
            tokio::time::sleep(Duration::from_secs(60)).await;
            Ok(textos.iter().map(|_| vec![1.0, 0.0]).collect())
        }
    }

    /// Defeito 228: com o modelo lento, gravar e buscar respondem no prazo, o vetor chega
    /// depois, e o que foi esquecido no meio do cálculo não volta ao índice.
    #[tokio::test(start_paused = true)]
    async fn modelo_lento_nao_segura_a_memoria() {
        let d = tempfile::tempdir().unwrap();
        let grafo = Arc::new(ContextGraph::open(d.path().join("memoria.db")).unwrap());
        let indice = Arc::new(Indice::abrir(&d.path().join(VETORES), Arc::new(Lento)).unwrap());
        let vetores = Vetores {
            indice: indice.clone(),
            minimo: 0.5,
        };
        let fs = ferramentas_com(grafo, Some(vetores));
        let ctx = Contexto::default();
        let col = colecao(&dono(&ctx));
        let inicio = tokio::time::Instant::now();
        let mut ids = Vec::new();
        for t in ["O deploy é na sexta à noite", "A cor preferida é verde"] {
            let s = fs[0].executar(json!({"texto": t}), &ctx).await.unwrap();
            ids.push(s.dados.unwrap()["id"].as_str().unwrap().to_string());
        }
        assert!(inicio.elapsed() < Duration::from_secs(5));
        assert!(indice.documentos(&col).unwrap().is_empty());

        let achou = fs[1].executar(json!({"consulta": "deploy"}), &ctx).await;
        assert!(texto(&achou.unwrap()).contains("sexta"));
        assert!(inicio.elapsed() < Duration::from_secs(15));

        fs[2].executar(json!({"id": ids[1]}), &ctx).await.unwrap();
        let nomes = || -> Vec<String> {
            let docs = indice.documentos(&col).unwrap();
            docs.into_iter().map(|x| x.nome).collect()
        };
        tokio::time::sleep(Duration::from_secs(600)).await;
        assert_eq!(nomes(), [ids[0].clone()]);

        // Lembrança que ficou sem vetor ganha um quando o fato é repetido.
        indice.remover(&col, &ids[0]).unwrap();
        let repetido = json!({"texto": "O deploy é na sexta à noite"});
        fs[0].executar(repetido, &ctx).await.unwrap();
        tokio::time::sleep(Duration::from_secs(600)).await;
        assert_eq!(nomes(), [ids[0].clone()]);
    }
}
