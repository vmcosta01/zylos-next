//! F36 (ligação): quem pede ideias a um modelo e quem confere a skill com o modelo do bot.
//!
//! - [`ProponenteModelo`]: mostra ao modelo o texto atual da skill, a falha a atacar e exemplos
//!   curtos (nunca os casos separados), e lê de volta até N variações em JSON. Descarta texto
//!   vazio, igual ao atual, grande demais, com marcas de veredito (36.3) ou já marcado como
//!   prejudicial pelo refletor (36.4).
//! - [`AvaliadorModelo`]: roda cada caso de `casos.json` com a skill (a atual ou a do
//!   candidato) como instrução de sistema e confere a resposta por marcas: passa se contém
//!   todas as de `deve_conter` e nenhuma de `nao_pode_conter`. Modelo fora do ar vira
//!   [`AvaliadorIndisponivel`] (36.2), não reprovação.
//!   Caso com `ensaio` (115.3) dá ferramentas de mentira ao bot, e a nota sai do que ele fez.
//! - [`ler_alvo`] e [`ler_casos`]: `alvo.json` e `casos.json` da pasta separada (`heldout`),
//!   fora da área que a evolução escreve.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_agente::prompt_juiz::{ler_notas, CachePassos, Escala, PedidoJuiz};
use zylos_agente::Cerebro;
use zylos_ensaio::{CasoEnsaio, Limites};
use zylos_pensar::conversa::{Mensagem, RespostaConversa};

use crate::arquivo::ler_json;
use crate::erro::Resultado;
use crate::isolamento::{tripwire_gabarito, MARCADORES_VEREDITO};
use crate::laco::Proponente;
use crate::modos::ModoLaco;
use crate::portao::{
    chave, Avaliador, AvaliadorIndisponivel, Candidato, CasoAval, Rodagem, Superficie,
};

/// Maior texto de skill aceito de um candidato (caracteres).
pub const LIMITE_TEXTO: usize = 20_000;

fn modo_padrao() -> ModoLaco {
    ModoLaco::Paralelo
}

/// Qual skill melhorar e qual falha atacar (`heldout/alvo.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Alvo {
    /// Nome da skill (pasta em `skills/<skill>/SKILL.md`).
    pub skill: String,
    /// Grupo de falhas a atacar; os casos desse grupo contam como suporte.
    pub falha_alvo: String,
    /// Descrições curtas das falhas vistas, já sem dados pessoais. O proponente vê isto.
    #[serde(default)]
    pub exemplos: Vec<String>,
    /// `true` = skill que o próprio zylos escreveu (aplica sozinha); senão vira proposta.
    #[serde(default)]
    pub propria: bool,
    #[serde(default = "modo_padrao")]
    pub modo: ModoLaco,
}

/// Um caso separado com o critério de veredito (`heldout/casos.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CasoHeldout {
    pub id: String,
    pub grupo: String,
    #[serde(default)]
    pub separado: bool,
    pub pergunta: String,
    /// Passa só se a resposta contém todas estas marcas (sem diferenciar maiúsculas).
    #[serde(default)]
    pub deve_conter: Vec<String>,
    /// Reprova se a resposta contém qualquer uma destas.
    #[serde(default)]
    pub nao_pode_conter: Vec<String>,
    /// A correção que a pessoa deu quando o bot errou; a resposta nova deve respeitá-la.
    #[serde(default)]
    pub rubrica: Option<String>,
    /// 115.3: o mundo de mentira e o que tem de mudar nele. O pedido é o `pergunta` do caso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ensaio: Option<CasoEnsaio>,
}

/// Até onde vai cada ensaio da melhoria noturna.
pub const LIMITES_ENSAIO: Limites = Limites {
    passos: 12,
    tokens: 20_000,
};

impl CasoHeldout {
    /// O caso no formato do portão; as marcas servem ao crítico (anti-vazamento de gabarito).
    pub fn para_aval(&self) -> CasoAval {
        let mut marcas = vec![self.pergunta.clone()];
        marcas.extend(self.deve_conter.iter().cloned());
        if let Some(e) = &self.ensaio {
            marcas.push(e.solucao.resposta.clone());
            for a in &e.solucao.acoes {
                textos(&a.argumentos, &mut marcas);
            }
            marcas.extend(e.pessoa.iter().flat_map(|p| p.fatos.iter().cloned()));
        }
        CasoAval {
            id: self.id.clone(),
            grupo: self.grupo.clone(),
            separado: self.separado,
            marcas,
        }
    }

    /// 115.1: por que o caso não serve de prova. Vazio = serve.
    pub fn problemas(&self) -> Vec<String> {
        let sem_rubrica = self.rubrica.as_deref().is_none_or(|r| r.trim().is_empty());
        let Some(e) = &self.ensaio else {
            let aprova_vazio = sem_rubrica && self.deve_conter.iter().all(|m| m.is_empty());
            return aprova_vazio
                .then(|| "aprova até uma resposta vazia".to_string())
                .into_iter()
                .collect();
        };
        let mut p: Vec<String> = zylos_ensaio::provar(e)
            .iter()
            .map(ToString::to_string)
            .collect();
        if e.pedido != self.pergunta {
            p.push("a pergunta do caso é diferente do pedido do ensaio".into());
        }
        if !self.marcas_certas(&e.solucao.resposta) {
            p.push("a resposta da solução certa não passa nas marcas do caso".into());
        }
        p
    }

    /// A resposta contém todas as de `deve_conter` e nenhuma de `nao_pode_conter`.
    fn marcas_certas(&self, resposta: &str) -> bool {
        let resposta = resposta.to_lowercase();
        let tem = |m: &String| resposta.contains(&m.to_lowercase());
        self.deve_conter.iter().all(tem) && !self.nao_pode_conter.iter().any(tem)
    }
}

/// Todos os textos de um JSON.
fn textos(v: &Value, saida: &mut Vec<String>) {
    match v {
        Value::String(s) => saida.push(s.clone()),
        Value::Array(itens) => itens.iter().for_each(|i| textos(i, saida)),
        Value::Object(campos) => campos.values().for_each(|i| textos(i, saida)),
        _ => {}
    }
}

/// Separa os casos que servem de prova dos que não servem, com o motivo de cada um.
pub fn separar_casos(casos: Vec<CasoHeldout>) -> (Vec<CasoHeldout>, Vec<(String, Vec<String>)>) {
    let mut servem = Vec::new();
    let mut recusados = Vec::new();
    for c in casos {
        let p = c.problemas();
        if p.is_empty() {
            servem.push(c);
        } else {
            recusados.push((c.id, p));
        }
    }
    (servem, recusados)
}

/// Um nome de skill que vira pasta `skills/<skill>/`: só `[A-Za-z0-9_-]`, sem `..` nem `/`.
pub fn nome_de_skill_valido(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Lê `alvo.json` da pasta separada; ausente = `None`. Nome de skill fora de
/// `[A-Za-z0-9_-]` é recusado (o nome vira caminho de escrita no conhecimento).
pub fn ler_alvo(pasta_heldout: &Path) -> Resultado<Option<Alvo>> {
    let alvo: Option<Alvo> = ler_json(&pasta_heldout.join("alvo.json"))?;
    match alvo {
        Some(a) if !nome_de_skill_valido(&a.skill) => Err(crate::ErroEvolucao::CaminhoProibido(
            format!("skill {:?}", a.skill),
        )),
        a => Ok(a),
    }
}

/// Lê `casos.json` da pasta separada; ausente = vazio.
pub fn ler_casos(pasta_heldout: &Path) -> Resultado<Vec<CasoHeldout>> {
    Ok(ler_json::<Vec<CasoHeldout>>(&pasta_heldout.join("casos.json"))?.unwrap_or_default())
}

const SISTEMA_PROPONENTE: &str = "Você melhora o texto de uma skill (instruções em markdown, \
com frontmatter `name:` e `description:`). Responda SÓ com um JSON no formato \
{\"candidatos\":[{\"texto\":\"<a skill inteira>\",\"motivo\":\"<uma linha>\"}]}. \
Mantenha o frontmatter. Não inclua segredos, dados pessoais nem regras feitas para passar \
num teste específico. A última seção `##` é a autoconferência, e todo número como 72% ou 3x \
leva o rótulo de origem na mesma linha (fonte:, medido, estimado, exemplo ou regra).";

pub const SISTEMA_JUIZ: &str =
    "Você confere respostas. Responda só com o formulário preenchido, sem mais nada.";

/// O que o juiz da rubrica avalia; também gera os passos da avaliação (F71.13). Mudou este texto,
/// os critérios ou o sistema? Meça de novo (166): `crates/zylos-avaliacao/tests/juizes_medidos.rs`.
pub const TAREFA_JUIZ: &str =
    "Avalie se a resposta nova atende à pergunta e evita o erro apontado.";

pub const CRITERIOS_JUIZ: &str = "A resposta deve atender à pergunta e respeitar a correção dada \
                                  quando o bot errou antes.";

/// O pedido ao juiz da rubrica.
pub fn pedido_ao_juiz(pergunta: &str, correcao: &str, resposta: &str, passos: &[String]) -> String {
    PedidoJuiz {
        tarefa: TAREFA_JUIZ,
        criterios: CRITERIOS_JUIZ,
        passos,
        dados: &[
            ("Pergunta", pergunta),
            ("Correção dada antes", correcao),
            ("Resposta nova", resposta),
        ],
        dimensoes: &["atende"],
        escala: Escala::PADRAO,
    }
    .montar()
}

/// Nota 4 ou 5 aprova. Erro: nota ilegível.
pub fn juiz_aprovou(texto: &str) -> Result<bool, String> {
    let notas = ler_notas(texto, &["atende"], Escala::PADRAO)?;
    Ok(notas.first().is_some_and(|n| *n >= 4.0))
}

#[derive(Deserialize)]
struct CandidatoBruto {
    texto: String,
}

#[derive(Deserialize)]
struct RespostaBruta {
    candidatos: Vec<CandidatoBruto>,
}

/// Recorta o objeto JSON da resposta, mesmo dentro de um bloco de código ou com texto em volta.
pub(crate) fn extrair_json(texto: &str) -> Option<&str> {
    let ini = texto.find('{')?;
    let fim = texto.rfind('}')?;
    (fim > ini).then(|| &texto[ini..=fim])
}

/// Tokens da chamada; sem `uso` (alguns provedores não informam), estima ~4 caracteres por
/// token, para o sub-teto nunca contar a chamada como grátis.
pub(crate) fn tokens_usados(r: &RespostaConversa, entrada: &str, saida: &str) -> u64 {
    match &r.uso {
        Some(u) => u.entrada + u.saida,
        None => ((entrada.chars().count() + saida.chars().count()) as u64).div_ceil(4),
    }
}

fn ler(m: &Mutex<String>) -> String {
    m.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Pede variações da skill a um modelo.
pub struct ProponenteModelo {
    pub cerebro: Arc<dyn Cerebro>,
    pub alvo: Alvo,
    /// Texto atual (o laço troca quando adota um candidato).
    pub texto_atual: Arc<Mutex<String>>,
    /// Quantas variações pedir e aceitar por rodada.
    pub por_rodada: usize,
}

impl ProponenteModelo {
    fn pedido(&self, atual: &str, prejudiciais: usize) -> String {
        let mut p = format!(
            "Skill: {}\nFalha a corrigir: {}\nQuero até {} variações.\n",
            self.alvo.skill, self.alvo.falha_alvo, self.por_rodada
        );
        if !self.alvo.exemplos.is_empty() {
            p.push_str("Exemplos da falha:\n");
            for ex in &self.alvo.exemplos {
                p.push_str(&format!("- {ex}\n"));
            }
        }
        if prejudiciais > 0 {
            p.push_str(&format!(
                "{prejudiciais} edição(ões) anteriores pioraram a skill; tente caminhos diferentes.\n"
            ));
        }
        p.push_str(&format!("\nTexto atual:\n---\n{atual}\n---\n"));
        p
    }
}

#[async_trait]
impl Proponente for ProponenteModelo {
    async fn propor(&self, rodada: u32, prejudiciais: &BTreeSet<String>) -> Vec<Candidato> {
        let atual = ler(&self.texto_atual);
        let pedido = self.pedido(&atual, prejudiciais.len());
        let resposta = match self
            .cerebro
            .pensar(
                SISTEMA_PROPONENTE,
                &[Mensagem::usuario(pedido.clone())],
                &[],
            )
            .await
        {
            Ok(r) => r,
            Err(e) => {
                tracing::debug!(erro = ?e, "proponente sem resposta");
                return vec![];
            }
        };
        let texto = resposta.texto();
        let tokens = tokens_usados(&resposta, &pedido, &texto);
        let Some(bruto) =
            extrair_json(&texto).and_then(|j| serde_json::from_str::<RespostaBruta>(j).ok())
        else {
            tracing::debug!("proponente devolveu algo que não é o JSON pedido");
            return vec![];
        };
        let provedor = self.cerebro.provedor();
        let modelo = self.cerebro.modelo();
        // F44.9: um candidato não pode escrever pior que o texto atual.
        let bloqueios_atual = bloqueios_de_escrita(&atual);
        let mut vistos = BTreeSet::new();
        let mut saida = Vec::new();
        for (i, c) in bruto.candidatos.into_iter().enumerate() {
            if saida.len() >= self.por_rodada {
                break;
            }
            let t = c.texto;
            if t.trim().is_empty()
                || t.trim() == atual.trim()
                || t.chars().count() > LIMITE_TEXTO
                || tripwire_gabarito(&t, MARCADORES_VEREDITO).is_err()
                || bloqueios_de_escrita(&t) > bloqueios_atual
            {
                continue;
            }
            let cand = Candidato {
                id: format!("{}-r{rodada}-{i}", self.alvo.skill),
                superficie: Superficie::Skill,
                modulo: self.alvo.skill.clone(),
                linhas_mudadas: linhas_diferentes(&atual, &t),
                texto: t,
                falha_alvo: self.alvo.falha_alvo.clone(),
                proponente: format!("proponente:{provedor}/{modelo}"),
                tokens: 0,
                rodada,
                componente: None,
            };
            let k = chave(&cand);
            if prejudiciais.contains(&k) || !vistos.insert(k) {
                continue;
            }
            saida.push(cand);
        }
        // O custo da chamada inteira fica com os aceitos (os descartados também custaram).
        let n = saida.len().max(1) as u64;
        for (j, c) in saida.iter_mut().enumerate() {
            c.tokens = tokens / n + u64::from(j == 0) * (tokens % n);
        }
        saida
    }
}

/// Quantos achados do lint de escrita (F44.9) recusariam o texto.
fn bloqueios_de_escrita(texto: &str) -> usize {
    zylos_skills::escrita::lint(texto)
        .iter()
        .filter(|a| a.bloqueia)
        .count()
}

/// Linhas diferentes entre `a` e `b`, contando repetições (diferença de multiconjuntos).
pub fn linhas_diferentes(a: &str, b: &str) -> u32 {
    fn contar(t: &str) -> BTreeMap<&str, i64> {
        let mut m = BTreeMap::new();
        for l in t.lines() {
            *m.entry(l).or_insert(0) += 1;
        }
        m
    }
    let (ca, cb) = (contar(a), contar(b));
    let chaves: BTreeSet<&str> = ca.keys().chain(cb.keys()).copied().collect();
    let total: i64 = chaves
        .into_iter()
        .map(|k| (ca.get(k).unwrap_or(&0) - cb.get(k).unwrap_or(&0)).abs())
        .sum();
    u32::try_from(total).unwrap_or(u32::MAX)
}

/// Confere a skill rodando os casos separados com o modelo do bot.
pub struct AvaliadorModelo {
    cerebro: Arc<dyn Cerebro>,
    /// Juiz opcional das rubricas; sem ele, o próprio `cerebro` julga.
    juiz: Option<Arc<dyn Cerebro>>,
    casos: BTreeMap<String, CasoHeldout>,
    texto_atual: Arc<Mutex<String>>,
    nome: String,
    /// Passos do juiz por grupo de caso, gerados uma vez e reutilizados.
    passos: CachePassos,
}

impl AvaliadorModelo {
    pub fn novo(
        cerebro: Arc<dyn Cerebro>,
        casos: Vec<CasoHeldout>,
        texto_atual: Arc<Mutex<String>>,
    ) -> Self {
        Self {
            nome: format!("verificador:{}/{}", cerebro.provedor(), cerebro.modelo()),
            cerebro,
            juiz: None,
            casos: casos.into_iter().map(|c| (c.id.clone(), c)).collect(),
            texto_atual,
            passos: Default::default(),
        }
    }

    /// Usa um modelo diferente para julgar as rubricas.
    pub fn com_juiz(mut self, juiz: Arc<dyn Cerebro>) -> Self {
        self.juiz = Some(juiz);
        self
    }
}

#[async_trait]
impl Avaliador for AvaliadorModelo {
    fn nome(&self) -> &str {
        &self.nome
    }

    async fn rodar(
        &self,
        caso: &CasoAval,
        candidato: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        let Some(h) = self.casos.get(&caso.id) else {
            return Err(AvaliadorIndisponivel::new(format!(
                "caso desconhecido: {}",
                caso.id
            )));
        };
        let skill = match candidato {
            Some(c) => c.texto.clone(),
            None => ler(&self.texto_atual),
        };
        self.rodar_com_skill(h, &skill).await
    }

    async fn rodar_vazio(&self, caso: &CasoAval) -> Result<Rodagem, AvaliadorIndisponivel> {
        let Some(h) = self.casos.get(&caso.id) else {
            return Err(AvaliadorIndisponivel::new(format!(
                "caso desconhecido: {}",
                caso.id
            )));
        };
        self.rodar_com_skill(h, "").await
    }

    fn por_maioria(&self, caso: &CasoAval) -> bool {
        self.casos.get(&caso.id).is_some_and(|h| h.ensaio.is_some())
    }
}

impl AvaliadorModelo {
    /// Roda o caso com o texto de skill dado (vazio = conjunto vazio, F71.33).
    async fn rodar_com_skill(
        &self,
        h: &CasoHeldout,
        skill: &str,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        let sistema = if skill.is_empty() {
            String::new()
        } else {
            format!("Siga a skill abaixo para responder.\n\n{skill}")
        };
        let fora = |e: String| AvaliadorIndisponivel::new(format!("modelo indisponível: {e}"));
        let (texto, mut tokens, fez) = match &h.ensaio {
            Some(caso) => {
                // A pessoa simulada é o modelo do juiz; sem ele, o do bot, noutra conversa.
                let outro = self.juiz.as_ref().unwrap_or(&self.cerebro);
                let e = zylos_ensaio::rodar(
                    self.cerebro.as_ref(),
                    outro.as_ref(),
                    &sistema,
                    caso,
                    LIMITES_ENSAIO,
                )
                .await
                .map_err(|e| AvaliadorIndisponivel::new(format!("ensaio sem nota: {e}")))?;
                (e.visto.resposta, e.tokens, e.veredito.passou)
            }
            None => {
                let r = self
                    .cerebro
                    .pensar(&sistema, &[Mensagem::usuario(h.pergunta.clone())], &[])
                    .await
                    .map_err(|e| fora(format!("{e:?}")))?;
                let texto = r.texto();
                let tokens = tokens_usados(&r, &format!("{sistema}{}", h.pergunta), &texto);
                (texto, tokens, true)
            }
        };
        let passou_marcas = fez && h.marcas_certas(&texto);
        // Rubrica: pede ao juiz (o dedicado, se houver; senão o próprio modelo) uma nota.
        // Quem não fez o pedido do ensaio já reprovou: não gasta com o juiz.
        let mut passou_juiz = true;
        if let Some(rubrica) = h.rubrica.as_deref().filter(|r| fez && !r.trim().is_empty()) {
            let juiz = self.juiz.as_ref().unwrap_or(&self.cerebro);
            // Passos vêm do cache por grupo; falha ao gerar segue sem eles.
            let passos = self
                .passos
                .obter(juiz.as_ref(), &h.grupo, TAREFA_JUIZ, CRITERIOS_JUIZ)
                .await
                .unwrap_or_default();
            let pedido = pedido_ao_juiz(&h.pergunta, rubrica, &texto, &passos);
            let rj = juiz
                .pensar(SISTEMA_JUIZ, &[Mensagem::usuario(pedido.clone())], &[])
                .await
                .map_err(|e| AvaliadorIndisponivel::new(format!("juiz indisponível: {e:?}")))?;
            let veredito = rj.texto();
            tokens += tokens_usados(&rj, &pedido, &veredito);
            passou_juiz = juiz_aprovou(&veredito).map_err(|motivo| {
                AvaliadorIndisponivel::new(format!("caso {}: nota ilegível: {motivo}", h.id))
            })?;
        }
        Ok(Rodagem {
            passou: passou_marcas && passou_juiz,
            tokens,
            pronto_sem_prova: false,
            contaminada: false,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, UsoConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Cérebro falso: devolve respostas de uma fila; fila vazia = erro de rede.
    struct Fila {
        textos: Mutex<Vec<String>>,
        chamadas: Mutex<usize>,
    }

    fn fila(textos: &[&str]) -> Arc<Fila> {
        Arc::new(Fila {
            textos: Mutex::new(textos.iter().map(|t| t.to_string()).collect()),
            chamadas: Mutex::new(0),
        })
    }

    #[async_trait]
    impl Cerebro for Fila {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "roteiro"
        }
        async fn pensar(
            &self,
            _s: &str,
            _m: &[Mensagem],
            _f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            *self.chamadas.lock().unwrap_or_else(|e| e.into_inner()) += 1;
            let mut f = self.textos.lock().unwrap_or_else(|e| e.into_inner());
            if f.is_empty() {
                return Err(ErroProvedor::Rede {
                    motivo: "fora do ar".into(),
                });
            }
            Ok(RespostaConversa {
                partes: vec![Parte::texto(f.remove(0))],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: Some(UsoConversa {
                    entrada: 100,
                    saida: 40,
                    ..Default::default()
                }),
            })
        }
    }

    fn alvo() -> Alvo {
        Alvo {
            skill: "ola".into(),
            falha_alvo: "sem-saudacao".into(),
            exemplos: vec!["responde sem cumprimentar".into()],
            propria: false,
            modo: ModoLaco::Paralelo,
        }
    }

    const SKILL: &str = "---\nname: ola\ndescription: saúda\n---\nResponda.";

    fn json(textos: &[&str]) -> String {
        let itens: Vec<_> = textos
            .iter()
            .map(|t| serde_json::json!({"texto": t, "motivo": "m"}))
            .collect();
        serde_json::json!({ "candidatos": itens }).to_string()
    }

    fn prop(c: Arc<Fila>, por_rodada: usize) -> ProponenteModelo {
        ProponenteModelo {
            cerebro: c,
            alvo: alvo(),
            texto_atual: Arc::new(Mutex::new(SKILL.into())),
            por_rodada,
        }
    }

    #[tokio::test]
    async fn proponente_le_json_cercado_e_reparte_tokens() {
        let corpo = json(&["texto A", "texto B"]);
        let c = fila(&[&format!("Claro!\n```json\n{corpo}\n```\nPronto.")]);
        let v = prop(c.clone(), 5).propor(3, &BTreeSet::new()).await;
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].id, "ola-r3-0");
        assert_eq!(v[1].id, "ola-r3-1");
        assert_eq!(v[0].proponente, "proponente:falso/roteiro");
        assert_eq!(v[0].tokens, 70);
        assert_eq!(v[0].superficie, Superficie::Skill);
        assert_eq!(v[0].modulo, "ola");
        assert_eq!(*c.chamadas.lock().unwrap_or_else(|e| e.into_inner()), 1);
    }

    #[tokio::test]
    async fn proponente_descarta_ruins_repetidos_e_prejudiciais() {
        let gabarito = format!("{SKILL}\npass_rate: 1.0");
        let grande = "x".repeat(LIMITE_TEXTO + 1);
        let corpo = json(&[
            SKILL,
            &gabarito,
            "",
            &grande,
            "proibido",
            "bom",
            "bom",
            "outro bom",
        ]);
        let p = prop(fila(&[&corpo]), 5);
        let mut ruins = BTreeSet::new();
        let modelo = Candidato {
            id: String::new(),
            superficie: Superficie::Skill,
            modulo: "ola".into(),
            texto: "proibido".into(),
            falha_alvo: String::new(),
            proponente: String::new(),
            tokens: 0,
            rodada: 0,
            linhas_mudadas: 0,
            componente: None,
        };
        ruins.insert(chave(&modelo));
        let v = p.propor(1, &ruins).await;
        let textos: Vec<_> = v.iter().map(|c| c.texto.as_str()).collect();
        assert_eq!(textos, ["bom", "outro bom"]);
        // Os descartados também custaram: a chamada inteira fica com os aceitos.
        assert_eq!(v.iter().map(|c| c.tokens).sum::<u64>(), 140);
    }

    #[tokio::test]
    async fn proponente_descarta_quem_escreve_pior_que_o_atual() {
        let pior = format!("{SKILL}\nCorta 72% do erro.");
        let rotulado = format!("{SKILL}\nCorta 72% do erro (exemplo).");
        let conferida = format!("{SKILL}\n\n## Autoconferência\n- Cumprimentei?");
        let corpo = json(&[&pior, &rotulado, &conferida]);
        let v = prop(fila(&[&corpo]), 5).propor(1, &BTreeSet::new()).await;
        let textos: Vec<_> = v.iter().map(|c| c.texto.as_str()).collect();
        assert_eq!(textos, [rotulado.as_str(), conferida.as_str()]);
    }

    #[tokio::test]
    async fn proponente_respeita_por_rodada_e_falhas_viram_vazio() {
        let p = prop(fila(&[&json(&["a", "b", "c"])]), 2);
        assert_eq!(p.propor(1, &BTreeSet::new()).await.len(), 2);
        let p = prop(fila(&["isto não é o json {}"]), 5);
        assert!(p.propor(1, &BTreeSet::new()).await.is_empty());
        let p = prop(fila(&[]), 5);
        assert!(p.propor(1, &BTreeSet::new()).await.is_empty());
    }

    fn caso() -> CasoHeldout {
        CasoHeldout {
            id: "c1".into(),
            grupo: "sem-saudacao".into(),
            separado: true,
            pergunta: "Oi, tudo bem?".into(),
            deve_conter: vec!["OLÁ".into()],
            nao_pode_conter: vec!["tchau".into()],
            rubrica: None,
            ensaio: None,
        }
    }

    fn caso_com_rubrica() -> CasoHeldout {
        let mut c = caso();
        c.rubrica = Some("deve cumprimentar a pessoa".into());
        c
    }

    fn aval(textos: &[&str]) -> AvaliadorModelo {
        AvaliadorModelo::novo(
            fila(textos),
            vec![caso()],
            Arc::new(Mutex::new(SKILL.into())),
        )
    }

    #[tokio::test]
    async fn avaliador_passa_reprova_e_fora_do_ar() {
        let c = caso().para_aval();
        assert!(c.separado);
        assert_eq!(c.marcas, ["Oi, tudo bem?", "OLÁ"]);
        let r = aval(&["Olá! Tudo ótimo."]).rodar(&c, None).await;
        assert!(r.as_ref().is_ok_and(|r| r.passou && r.tokens == 140));
        let r = aval(&["Olá e tchau."]).rodar(&c, None).await;
        assert!(r.is_ok_and(|r| !r.passou));
        let r = aval(&["Tudo bem."]).rodar(&c, None).await;
        assert!(r.is_ok_and(|r| !r.passou));
        assert!(aval(&[]).rodar(&c, None).await.is_err());
        let mut fantasma = c.clone();
        fantasma.id = "nao-existe".into();
        assert!(aval(&["Olá"]).rodar(&fantasma, None).await.is_err());
        assert_eq!(aval(&[]).nome(), "verificador:falso/roteiro");
    }

    #[tokio::test]
    async fn juiz_passa_falha_e_fora_do_ar() {
        let c = caso_com_rubrica().para_aval();
        let a = |t: &[&str]| {
            AvaliadorModelo::novo(
                fila(t),
                vec![caso_com_rubrica()],
                Arc::new(Mutex::new(SKILL.into())),
            )
        };
        // Sem juiz dedicado, o próprio modelo escreve os passos e julga: 5 passa.
        let r = a(&["Olá! Tudo ótimo.", "1. passo", "atende: 5"])
            .rodar(&c, None)
            .await;
        assert!(r.as_ref().is_ok_and(|r| r.passou && r.tokens == 280));
        // Nota 3 reprova mesmo com marcas boas.
        let r = a(&["Olá! Tudo ótimo.", "1. passo", "atende: 3"])
            .rodar(&c, None)
            .await;
        assert!(r.is_ok_and(|r| !r.passou));
        // Juiz fora do ar ⇒ indisponível, não reprovação.
        assert!(a(&["Olá!"]).rodar(&c, None).await.is_err());
    }

    #[tokio::test]
    async fn juiz_dedicado_injetado() {
        let c = caso_com_rubrica().para_aval();
        let a = AvaliadorModelo::novo(
            fila(&["Olá!"]),
            vec![caso_com_rubrica()],
            Arc::new(Mutex::new(SKILL.into())),
        )
        .com_juiz(fila(&["1. passo", " Atende: 4 "]));
        let r = a.rodar(&c, None).await;
        // Tokens somam a resposta e a nota.
        assert!(r.as_ref().is_ok_and(|r| r.passou && r.tokens == 280));
        // Sem rubrica, o juiz não é chamado.
        let juiz = fila(&[]);
        let a = AvaliadorModelo::novo(
            fila(&["Olá!"]),
            vec![caso()],
            Arc::new(Mutex::new(SKILL.into())),
        )
        .com_juiz(juiz.clone());
        let r = a.rodar(&caso().para_aval(), None).await;
        assert!(r.is_ok_and(|r| r.passou && r.tokens == 140));
        assert_eq!(*juiz.chamadas.lock().unwrap_or_else(|e| e.into_inner()), 0);
    }

    #[tokio::test]
    async fn juiz_usa_cache_de_passos_e_ilegivel_e_indisponivel() {
        let mut segundo = caso_com_rubrica();
        segundo.id = "c2".into();
        let a = AvaliadorModelo::novo(
            fila(&[
                "Olá! Tudo ótimo.",
                "1. passo",
                "atende: 5",
                "Olá! Tudo ótimo.",
                "atende: 5",
            ]),
            vec![caso_com_rubrica(), segundo],
            Arc::new(Mutex::new(SKILL.into())),
        );
        let c1 = caso_com_rubrica().para_aval();
        let r = a.rodar(&c1, None).await;
        assert!(r.as_ref().is_ok_and(|r| r.passou));
        // 2º caso do mesmo grupo: sem gerar passos de novo (só resposta + nota).
        let c2 = CasoAval {
            id: "c2".into(),
            grupo: "sem-saudacao".into(),
            separado: true,
            marcas: vec![],
        };
        let r = a.rodar(&c2, None).await;
        assert!(r.as_ref().is_ok_and(|r| r.passou));
        // Saída ilegível vira indisponível com o id do caso no motivo.
        let a = AvaliadorModelo::novo(
            fila(&["Olá! Tudo ótimo.", "1. passo", "sem nota"]),
            vec![caso_com_rubrica()],
            Arc::new(Mutex::new(SKILL.into())),
        );
        let e = a.rodar(&c1, None).await.unwrap_err();
        assert!(e.motivo.contains("c1"), "motivo: {}", e.motivo);
    }

    #[test]
    fn linhas_diferentes_conta_repeticoes() {
        assert_eq!(linhas_diferentes("a\nb\nc", "a\nx\nc"), 2);
        assert_eq!(linhas_diferentes("", ""), 0);
        assert_eq!(linhas_diferentes("a", "a\na"), 1);
    }

    #[test]
    fn le_alvo_e_casos() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        assert!(ler_alvo(dir.path())?.is_none());
        assert!(ler_casos(dir.path())?.is_empty());
        std::fs::write(
            dir.path().join("alvo.json"),
            r#"{"skill":"ola","falha_alvo":"sem-saudacao"}"#,
        )?;
        std::fs::write(
            dir.path().join("casos.json"),
            r#"[{"id":"c1","grupo":"g","pergunta":"oi?","deve_conter":["olá"]}]"#,
        )?;
        let a = ler_alvo(dir.path())?;
        assert!(a.as_ref().is_some_and(|a| a.skill == "ola" && !a.propria));
        assert_eq!(a.map(|a| a.modo), Some(ModoLaco::Paralelo));
        let casos = ler_casos(dir.path())?;
        assert_eq!(casos.len(), 1);
        for ruim in ["../fora", "a/b", "", "a b", "..\\x"] {
            std::fs::write(
                dir.path().join("alvo.json"),
                serde_json::json!({"skill": ruim, "falha_alvo": "x"}).to_string(),
            )?;
            assert!(ler_alvo(dir.path()).is_err(), "{ruim:?} devia ser recusado");
        }
        assert!(!casos[0].separado);
        Ok(())
    }
}
