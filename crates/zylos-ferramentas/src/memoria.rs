//! Memória de longo prazo do bot: `memoria.lembrar`, `memoria.buscar` e `memoria.esquecer`.
//!
//! Cada bot tem a sua (escopo `Agent` do `zylos-memory-system`, dono = nome do bot). A busca é
//! por palavras (sem acento e sem diferença de maiúsculas), ordenada por quantas palavras da
//! consulta aparecem e, no empate, pela mais recente. Com um índice de vetores (F10), a
//! busca também acha por significado: as duas listas são fundidas por posição recíproca.
//! Os vetores vêm do mesmo motor dos documentos (`zylos_rag::do_ambiente`): o modelo local
//! `multilingual-e5-small` quando ele está instalado (F22), com o limiar de similaridade
//! do próprio modelo.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_egress::varredura::{self, Segredos, Tipo};
use zylos_memory_system::{origem, ContextGraph, ContextNode, ContextQuery, MemoryScope, NodeId};
use zylos_rag::Indice;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_TEXTO: usize = 4000;

/// Fração do caminho entre o limiar e a melhor similaridade abaixo da qual um achado por
/// significado fica de fora.
const CORTE_RELATIVO: f32 = 0.7;

fn colecao(dono: &str) -> String {
    format!("memoria:{dono}")
}

/// Dono da memória: o bot; fora do tenant local, `t:<tenant>/<bot>` (F16: dois tenants que
/// rodam o mesmo bot não leem as notas um do outro). O tenant local segue como antes.
fn dono(ctx: &Contexto) -> String {
    let bot = ctx.bot.clone().unwrap_or_else(|| "geral".to_string());
    match ctx.tenant.as_deref() {
        None | Some("local") => bot,
        Some(t) => format!("t:{}/{bot}", t.escape_default()),
    }
}

/// Minúsculas e sem acento, para comparar palavras.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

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
        let dono = dono(ctx);
        // Mesmo texto já guardado: não duplica.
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
        if let Some(n) = existentes.iter().find(|n| texto_de(n) == texto) {
            return Ok(
                Saida::texto(format!("Já estava guardado (id {}).{aviso}", n.id))
                    .com_dados(json!({"id": n.id.as_str(), "novo": false, "removidos": removidos})),
            );
        }
        let mut conteudo = json!({"texto": texto, "execucao": ctx.id_execucao});
        let (o, prazo) = origem_pedida(&a);
        origem::marcar(&mut conteudo, o, prazo);
        let mut no = ContextNode::new(conteudo, MemoryScope::Agent, dono);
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
        let id = self.grafo.add_node(no).await.map_err(falha)?;
        if let Some(v) = &self.vetores {
            if let Err(e) = v
                .indice
                .adicionar_sem_titulo(&colecao(&self::dono(ctx)), &id.as_str(), "memoria", &texto)
                .await
            {
                tracing::warn!(erro = %e, "memória sem vetor");
            }
        }
        Ok(Saida::texto(format!("Guardado (id {id}).{aviso}"))
            .com_dados(json!({"id": id.as_str(), "novo": true, "removidos": removidos})))
    }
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
        let mut por_palavras: Vec<(usize, usize)> = todos
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                let p = palavras(texto_de(n));
                let pontos = consulta
                    .iter()
                    .filter(|q| p.iter().any(|w| w.starts_with(q.as_str())))
                    .count();
                (consulta.is_empty() || pontos > 0).then_some((pontos, i))
            })
            .collect();
        por_palavras.sort_by(|(pa, a), (pb, b)| {
            pb.cmp(pa)
                .then(todos[*b].created_at.cmp(&todos[*a].created_at))
        });
        let lista_palavras: Vec<usize> = por_palavras.iter().map(|x| x.1).collect();
        // Por significado: só quando há consulta e índice.
        let texto_consulta = a["consulta"].as_str().unwrap_or_default();
        let mut lista_vetor: Vec<usize> = Vec::new();
        if let (Some(v), false) = (&self.vetores, texto_consulta.trim().is_empty()) {
            match v
                .indice
                .buscar_com_minimo(&colecao(&dono(ctx)), texto_consulta, 20, v.minimo)
                .await
            {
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
        let achados: Vec<(usize, &ContextNode)> = ordem
            .into_iter()
            .take(limite)
            .map(|i| (i, &todos[i]))
            .collect();
        if achados.is_empty() {
            return Ok(Saida::texto("Nada guardado sobre isso.").com_dados(json!({"itens": []})));
        }
        let agora = chrono::Utc::now();
        let linhas: Vec<String> = achados
            .iter()
            .map(|(_, n)| format!("- {} {}", texto_visivel(n), rodape(n, agora)))
            .collect();
        let itens: Vec<Value> = achados
            .iter()
            .map(|(_, n)| {
                let mut v = json!({"id": n.id.as_str(), "texto": texto_visivel(n), "criada_em": n.created_at, "etiquetas": n.tags});
                if let (Some(o), Value::Object(d)) = (v.as_object_mut(), dados_origem(n, agora)) {
                    o.extend(d);
                }
                v
            })
            .collect();
        Ok(Saida::texto(linhas.join("\n")).com_dados(json!({ "itens": itens })))
    }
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
                self.grafo.remove_node(id).await.map_err(falha)?;
                if let Some(v) = &self.vetores {
                    let _ = v.indice.remover(&colecao(&dono(ctx)), id_txt);
                }
                Ok(Saida::texto("Esquecido."))
            }
            _ => Err(ErroFerramenta::falhou(format!("não há memória {id_txt}"))),
        }
    }
}

/// Nome da ferramenta que libera lembranças retidas pela barreira entre escopos (F35.6).
pub const LIBERAR: &str = "memoria.liberar";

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
        for id_txt in ids {
            let Ok(id) = id_txt.parse::<NodeId>() else {
                continue;
            };
            // Só memória do próprio bot (e tenant).
            if let Some(n) = self.grafo.get_node(id).await.map_err(falha)? {
                if n.scope == MemoryScope::Agent && n.owner_id == dono(ctx) {
                    linhas.push(format!("- {} (id {})", texto_de(&n), n.id));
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
        .com_dados(json!({ "itens": itens, "liberado": true })))
    }
}

/// As três ferramentas sobre um grafo já aberto (busca só por palavras).
pub fn ferramentas(grafo: Arc<ContextGraph>) -> Vec<Arc<dyn Ferramenta>> {
    ferramentas_com(grafo, None)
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
                "Guarda um fato para lembrar em conversas futuras (preferências, decisões, nomes). Uma frase curta e autossuficiente por chamada. `origem` diz de onde veio: pessoa (a pessoa disse), fonte (documento, site, ferramenta), deduzido (você concluiu; é o padrão) ou resumo. Se o fato perde a validade, `validade_horas`: depois disso a busca o devolve com aviso de vencido.",
                json!({
                    "type": "object",
                    "properties": {
                        "texto": {"type": "string", "minLength": 1, "maxLength": MAX_TEXTO},
                        "etiquetas": {"type": "array", "items": {"type": "string", "maxLength": 50}, "maxItems": 10},
                        "origem": {"enum": origem::Origem::TODAS},
                        "validade_horas": {"type": "integer", "minimum": 1, "maximum": origem::MAX_VALIDADE_HORAS}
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
            perfil: Perfil::novo(
                "memoria.buscar",
                "Procura nos fatos guardados com memoria.lembrar, por palavras e por significado. Consulta vazia lista os mais recentes.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "maxLength": 500},
                        "etiqueta": {"type": "string"},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 20}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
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

/// Abre (ou cria) `memoria.db` e `vetores.db` em `pasta` e devolve as ferramentas.
/// `emb` escolhe os embeddings (veja `zylos_rag::do_ambiente`); `None` = só palavras.
pub fn do_arquivo_com(
    pasta: &std::path::Path,
    emb: Option<Arc<dyn zylos_rag::Embeddings>>,
    minimo: Option<f32>,
) -> Result<Vec<Arc<dyn Ferramenta>>, String> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let g = ContextGraph::open(pasta.join("memoria.db")).map_err(|e| e.to_string())?;
    let vetores = match emb {
        Some(e) => {
            // Cada modelo tem a sua escala de similaridade (veja `Embeddings::limiar`).
            let minimo = minimo.unwrap_or_else(|| e.limiar());
            Some(Vetores {
                indice: Arc::new(Indice::abrir(&pasta.join("vetores.db"), e)?),
                minimo,
            })
        }
        None => None,
    };
    Ok(ferramentas_com(Arc::new(g), vetores))
}

/// Como [`do_arquivo_com`] com os embeddings locais.
pub fn do_arquivo(pasta: &std::path::Path) -> Result<Vec<Arc<dyn Ferramenta>>, String> {
    do_arquivo_com(pasta, Some(Arc::new(zylos_rag::Hash::default())), None)
}

#[cfg(test)]
mod tests {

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
        let fs = do_arquivo_com(d.path(), Some(emb), minimo).unwrap();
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
            respostas.push(
                t.lines()
                    .map(|l| l.split(" (").next().unwrap_or("").to_string())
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
}
