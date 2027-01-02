//! Respostas no formato do llama-server (`/v1/chat/completions`) a partir do
//! nosso motor: monta a conversa no formato ChatML do Qwen4, lê o pedido,
//! gera palavra por palavra com a amostragem pedida e devolve o texto com
//! `logprobs` (id, texto, bytes e as mais prováveis) e `timings`
//! (`cache_n`, `prompt_n`, `prompt_ms`, `predicted_n`, `predicted_ms`, `draft_n`,
//! `draft_n_accepted`), que a bancada do zylos lê.
//!
//! Este módulo não abre porta nenhuma: o transporte HTTP fica em
//! [`crate::http`]. O motor entra pelo trait [`Gerador`], para que a leitura
//! em blocos e o rascunho possam trocar o caminho sem mudar as respostas.

use crate::adiante::Adiante;
use crate::diario::Diario;
use crate::especular::PesosMtpMotor;
use crate::ferramentas::{self, Chamada, Escolha, Ferramenta};
use crate::guarda::Guarda;
use crate::leitura::{self, Opcoes};
use crate::passada::ErroPassada;
use crate::prefixo::{CachePrefixo, Fim, Leitura, ESPACO_PADRAO, PASSO_PADRAO};
use crate::tabela_ple::TabelaPle;
use crate::tokenizador::Tokenizador;
use crate::tronco::{EstadoMotor, ModeloMotor};
use crate::varias;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Erro ao atender um pedido.
#[derive(Debug, Clone)]
pub enum ErroServidor {
    /// Pedido malformado ou fora dos limites (vira HTTP 400).
    Pedido(String),
    /// Falha do motor (vira HTTP 500).
    Motor(String),
}

impl std::fmt::Display for ErroServidor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroServidor::Pedido(m) => write!(f, "pedido inválido: {m}"),
            ErroServidor::Motor(m) => write!(f, "falha do motor: {m}"),
        }
    }
}

impl std::error::Error for ErroServidor {}

impl From<ErroPassada> for ErroServidor {
    fn from(e: ErroPassada) -> Self {
        ErroServidor::Motor(format!("{e:?}"))
    }
}

/// Motor visto pelo servidor: lê o começo e avança uma palavra por vez,
/// devolvendo os logits da próxima.
pub trait Gerador {
    /// Esquece a conversa anterior e lê `tokens`; devolve os logits da
    /// palavra seguinte à última. O que ficar guardado da leitura só serve
    /// a outro pedido do mesmo `dono`; sem dono, nada é guardado.
    fn comecar(&mut self, dono: Option<&str>, tokens: &[u32]) -> Result<Vec<f32>, ErroServidor>;
    /// Como [`Gerador::comecar`] numa vaga solta, em partes de até `max` palavras: devolve
    /// nada enquanto falta ler, e aí é chamado de novo com o mesmo pedido.
    fn ler_parte(
        &mut self,
        dono: Option<&str>,
        tokens: &[u32],
        _max: usize,
    ) -> Result<Option<Vec<f32>>, ErroServidor> {
        self.comecar(dono, tokens).map(Some)
    }
    /// Acrescenta `token` e devolve os logits da palavra seguinte.
    fn avancar(&mut self, token: u32) -> Result<Vec<f32>, ErroServidor>;
    /// A resposta acabou: guarda o ponto em que a conversa ficou, para a próxima pergunta
    /// do mesmo `dono` não reler a resposta. Com o nome da `conversa`, ela pode ir para o
    /// SSD quando sair da RAM.
    fn terminar(&mut self, _dono: &str, _conversa: Option<&str>) {}
    /// Tira da memória tudo o que foi lido para `dono`, e do SSD a `conversa` dele, ou
    /// todas.
    fn esquecer(&mut self, dono: &str, conversa: Option<&str>) -> Result<(), ErroServidor>;
    /// O motor está parado, ou vai fechar: grava no SSD as conversas que só estão na RAM.
    fn descansar(&mut self) {}
    /// Situação das conversas no SSD; nulo sem SSD.
    fn conversas_no_ssd(&self) -> Value {
        Value::Null
    }
    /// Quantas palavras de `comecar` não precisaram ser lidas de novo.
    fn reaproveitadas(&self) -> usize {
        0
    }
    /// Palavras de rascunho propostas e aceitas desde `comecar` (zero sem
    /// rascunho).
    fn rascunho(&self) -> (u64, u64) {
        (0, 0)
    }
    /// Quantas conversas cabem ao mesmo tempo, cada uma na sua vaga.
    fn vagas(&self) -> usize {
        1
    }
    /// Os outros métodos passam a falar da conversa desta vaga, de 0 a `vagas() - 1`.
    fn trocar(&mut self, _vaga: usize) {}
    /// A conversa da vaga acabou, com ou sem [`Gerador::terminar`]: solta a memória dela.
    fn soltar(&mut self) {}
    /// [`Gerador::avancar`] de várias vagas diferentes, com os logits na mesma ordem.
    /// Um erro vale para todas.
    fn avancar_varias(&mut self, pedidos: &[(usize, u32)]) -> Result<Vec<Vec<f32>>, ErroServidor> {
        pedidos
            .iter()
            .map(|&(vaga, token)| {
                self.trocar(vaga);
                self.avancar(token)
            })
            .collect()
    }
}

/// De onde vem a entrada PLE de cada palavra.
#[derive(Debug)]
pub enum FontePle {
    /// Modelo sem PLE.
    Nenhuma,
    /// O mesmo vetor para toda palavra (testes).
    Constante(Vec<f32>),
    /// A tabela de n-gramas do modelo, lida do disco.
    Tabela(TabelaPle),
}

impl FontePle {
    /// A entrada PLE da palavra `pos` de `tokens`.
    pub fn entrada(&self, tokens: &[u32], pos: usize) -> Result<Option<Vec<f32>>, ErroServidor> {
        Ok(match self {
            FontePle::Nenhuma => None,
            FontePle::Constante(v) => Some(v.clone()),
            FontePle::Tabela(t) => {
                let mut saida = vec![0.0f32; t.dim()];
                t.juntar(tokens, pos, &mut saida)
                    .map_err(|e| ErroServidor::Motor(format!("PLE: {e:?}")))?;
                Some(saida)
            }
        })
    }
}

/// Uma conversa em andamento.
struct Conversa {
    estado: EstadoMotor,
    tokens: Vec<u32>,
    reaproveitadas: usize,
    /// O pedido, enquanto não foi lido até o fim.
    lendo: Option<Leitura>,
}

impl Conversa {
    fn nova(molde: &EstadoMotor) -> Self {
        Self {
            estado: molde.clone(),
            tokens: Vec::new(),
            reaproveitadas: 0,
            lendo: None,
        }
    }
}

/// Gerador sobre o tronco do motor: lê o pedido em blocos, retomando do
/// começo que o mesmo dono já leu, e gera uma palavra por vez.
pub struct GeradorTronco {
    modelo: ModeloMotor,
    /// Estado zerado, de onde sai toda conversa nova.
    molde: EstadoMotor,
    vagas: Vec<Conversa>,
    /// Vaga da conversa atual.
    atual: usize,
    ple: FontePle,
    comecos: CachePrefixo,
    guarda: Option<Guarda>,
    opcoes: Opcoes,
    /// Rascunho MTP (desligado sem [`GeradorTronco::com_rascunho`]).
    adiante: Option<Adiante>,
}

impl GeradorTronco {
    /// Gerador com o estado zerado, que guarda até `teto_comecos` bytes de
    /// começos de conversa já lidos (0 = nenhum).
    pub fn novo(
        modelo: ModeloMotor,
        ple: FontePle,
        teto_comecos: usize,
    ) -> Result<Self, ErroServidor> {
        let molde = EstadoMotor::novo(&modelo);
        Ok(Self {
            vagas: vec![Conversa::nova(&molde)],
            atual: 0,
            molde,
            modelo,
            ple,
            comecos: CachePrefixo::novo(PASSO_PADRAO, ESPACO_PADRAO, teto_comecos)?,
            guarda: None,
            opcoes: Opcoes::default(),
            adiante: None,
        })
    }

    /// Liga o rascunho MTP com até `k` palavras propostas por passada. As
    /// respostas não mudam; só o número de passadas do tronco.
    pub fn com_rascunho(mut self, pesos: PesosMtpMotor, k: usize) -> Self {
        self.adiante = Some(Adiante::novo(pesos, k));
        self
    }

    /// Atende até `n` conversas ao mesmo tempo, escrevendo uma palavra de cada por
    /// passada. Com rascunho, continua uma só: ele acompanha uma conversa.
    pub fn com_juntas(mut self, n: usize) -> Self {
        let molde = &self.molde;
        self.vagas.resize_with(n.max(1), || Conversa::nova(molde));
        self
    }

    /// Usa até `n` linhas de execução (o padrão é todas as da máquina).
    pub fn com_nucleos(mut self, n: usize) -> Self {
        self.opcoes.tarefas = n;
        self
    }

    /// Guarda no SSD as conversas que saem da RAM, e as retoma de lá.
    pub fn com_guarda(mut self, guarda: Guarda) -> Self {
        self.guarda = Some(guarda);
        self
    }

    /// Traz do SSD para a RAM o ponto que cobre mais de `tokens` do que ela.
    fn trazer_do_ssd(&mut self, dono: &str, tokens: &[u32]) {
        let Some(guarda) = &self.guarda else {
            return;
        };
        let na_ram = self.comecos.cobre(dono, tokens);
        if let Some((estado, n)) = guarda.buscar(dono, tokens, na_ram, &self.molde) {
            let fim = Fim {
                conversa: None,
                no_ssd: true,
            };
            self.comecos.guardar_fim(dono, &tokens[..n], &estado, fim);
        }
    }

    /// Grava no SSD as conversas que o teto tirou da RAM.
    fn gravar_tirados(&mut self) {
        let tirados = self.comecos.tirados();
        if let Some(guarda) = &mut self.guarda {
            for ponto in &tirados {
                guarda.gravar(ponto);
            }
        }
    }

    /// Tira da memória a conversa atual.
    fn zerar(&mut self) {
        self.vagas[self.atual] = Conversa::nova(&self.molde);
        // O estado voltou ao molde: as propostas abertas não valem mais.
        if let Some(a) = &mut self.adiante {
            a.comecar(None);
        }
    }
}

impl Gerador for GeradorTronco {
    fn comecar(&mut self, dono: Option<&str>, tokens: &[u32]) -> Result<Vec<f32>, ErroServidor> {
        self.zerar();
        loop {
            if let Some(logits) = self.ler_parte(dono, tokens, usize::MAX)? {
                return Ok(logits);
            }
        }
    }

    fn ler_parte(
        &mut self,
        dono: Option<&str>,
        tokens: &[u32],
        max: usize,
    ) -> Result<Option<Vec<f32>>, ErroServidor> {
        let mut leitura = match self.vagas[self.atual].lendo.take() {
            Some(aberta) => aberta,
            None => {
                if tokens.is_empty() {
                    return Err(ErroServidor::Pedido("conversa vazia".into()));
                }
                if let Some(dono) = dono {
                    self.trazer_do_ssd(dono, tokens);
                }
                Leitura::abrir(&self.molde, &mut self.comecos, dono, tokens)
            }
        };
        let ple = &self.ple;
        let fim = leitura.continuar(
            &self.modelo,
            &mut self.comecos,
            |trecho| trecho.map(|pos| ple.entrada(tokens, pos)).collect(),
            max,
            self.opcoes,
        )?;
        self.gravar_tirados();
        let Some(fim) = fim else {
            self.vagas[self.atual].lendo = Some(leitura);
            return Ok(None);
        };
        let (estado, tokens, reaproveitadas) = leitura.fechar();
        self.vagas[self.atual] = Conversa {
            estado,
            tokens,
            reaproveitadas,
            lendo: None,
        };
        if let Some(a) = &mut self.adiante {
            a.comecar(Some(fim.h_nextn));
        }
        Ok(Some(fim.logits))
    }

    fn avancar(&mut self, token: u32) -> Result<Vec<f32>, ErroServidor> {
        let c = &mut self.vagas[self.atual];
        let pos = c.tokens.len();
        c.tokens.push(token);
        if let Some(a) = &mut self.adiante {
            let ple = &self.ple;
            let tarefas = self.opcoes.tarefas;
            return a.avancar(&self.modelo, &mut c.estado, &c.tokens, tarefas, |t, p| {
                ple.entrada(t, p)
            });
        }
        let emb = self.ple.entrada(&c.tokens, pos)?;
        let saida = leitura::escrever(
            &self.modelo,
            &mut c.estado,
            token as usize,
            pos,
            emb.as_deref(),
            self.opcoes.tarefas,
        )?;
        Ok(saida.logits)
    }

    fn rascunho(&self) -> (u64, u64) {
        self.adiante.as_ref().map_or((0, 0), Adiante::contas)
    }

    fn terminar(&mut self, dono: &str, conversa: Option<&str>) {
        // Antes de guardar, o estado fica só com as palavras confirmadas
        // (também quando a pessoa fechou a conexão no meio). Se não der,
        // não guarda um estado com propostas a mais.
        if let Some(a) = &mut self.adiante {
            if a.fechar(&self.modelo, &mut self.vagas[self.atual].estado)
                .is_err()
            {
                self.zerar();
                return;
            }
        }
        // O que mora na placa volta para a RAM antes de ser guardado.
        if self.vagas[self.atual].estado.trazer_da_placa().is_err() {
            self.zerar();
            return;
        }
        let fim = Fim {
            // Sem SSD, o nome não serve para nada.
            conversa: conversa
                .filter(|_| self.guarda.is_some())
                .map(str::to_string),
            no_ssd: false,
        };
        let c = &self.vagas[self.atual];
        self.comecos.guardar_fim(dono, &c.tokens, &c.estado, fim);
        self.gravar_tirados();
    }

    fn descansar(&mut self) {
        if let Some(guarda) = &mut self.guarda {
            for ponto in self.comecos.pontos_mut() {
                ponto.no_ssd = guarda.gravar(ponto);
            }
        }
    }

    fn conversas_no_ssd(&self) -> Value {
        self.guarda.as_ref().map_or(Value::Null, Guarda::situacao)
    }

    fn esquecer(&mut self, dono: &str, conversa: Option<&str>) -> Result<(), ErroServidor> {
        self.comecos.esquecer(dono);
        for leitura in self.vagas.iter_mut().filter_map(|c| c.lendo.as_mut()) {
            leitura.esquecer(dono);
        }
        if let Some(guarda) = &self.guarda {
            guarda
                .apagar(dono, conversa)
                .map_err(|e| ErroServidor::Motor(format!("apagar do SSD: {e}")))?;
        }
        Ok(())
    }

    fn reaproveitadas(&self) -> usize {
        self.vagas[self.atual].reaproveitadas
    }

    fn vagas(&self) -> usize {
        if self.adiante.is_some() {
            1
        } else {
            self.vagas.len()
        }
    }

    fn trocar(&mut self, vaga: usize) {
        self.atual = vaga;
    }

    fn soltar(&mut self) {
        self.zerar();
    }

    fn avancar_varias(&mut self, pedidos: &[(usize, u32)]) -> Result<Vec<Vec<f32>>, ErroServidor> {
        if let &[(vaga, token)] = pedidos {
            self.trocar(vaga);
            return Ok(vec![self.avancar(token)?]);
        }
        // O estado de cada vaga sai na ordem delas, e não na dos pedidos.
        let mut ordem: Vec<usize> = (0..pedidos.len()).collect();
        ordem.sort_unstable_by_key(|&i| pedidos[i].0);
        let (mut estados, mut tokens) = (Vec::new(), Vec::new());
        let (mut posicoes, mut embs) = (Vec::new(), Vec::new());
        let mut vagas = self.vagas.iter_mut().enumerate();
        for &i in &ordem {
            let (vaga, token) = pedidos[i];
            let Some((_, c)) = vagas.find(|(v, _)| *v == vaga) else {
                return Err(ErroServidor::Motor(format!("vaga {vaga} repetida ou fora")));
            };
            posicoes.push(c.tokens.len());
            c.tokens.push(token);
            embs.push(self.ple.entrada(&c.tokens, c.tokens.len() - 1)?);
            tokens.push(token as usize);
            estados.push(&mut c.estado);
        }
        let embs: Vec<Option<&[f32]>> = embs.iter().map(Option::as_deref).collect();
        let tarefas = self.opcoes.tarefas;
        let fins = varias::escrever_varias(
            &self.modelo,
            &mut estados,
            &tokens,
            &posicoes,
            &embs,
            tarefas,
        )?;
        let mut logits = vec![Vec::new(); pedidos.len()];
        for (i, fim) in ordem.into_iter().zip(fins) {
            logits[i] = fim.logits;
        }
        Ok(logits)
    }
}

/// Uma mensagem da conversa.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Mensagem {
    /// `system`, `developer`, `user`, `assistant` ou `tool`.
    pub role: String,
    /// Texto da mensagem: texto, lista de pedaços de texto ou nulo.
    #[serde(default, deserialize_with = "ler_texto")]
    pub content: String,
    /// Pensamento de uma resposta anterior do assistente.
    #[serde(default)]
    pub reasoning_content: Option<String>,
    /// Ferramentas que o assistente chamou nesta mensagem.
    #[serde(default)]
    pub tool_calls: Option<Vec<Chamada>>,
    /// De que chamada este resultado é.
    #[serde(default)]
    pub tool_call_id: Option<String>,
}

fn ler_texto<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    struct Pedaco {
        text: String,
    }
    #[derive(Deserialize)]
    #[serde(untagged, expecting = "content só aceita texto")]
    enum Texto {
        Um(String),
        Varios(Vec<Pedaco>),
    }
    Ok(match Option::<Texto>::deserialize(d)? {
        None => String::new(),
        Some(Texto::Um(t)) => t,
        Some(Texto::Varios(v)) => v.into_iter().map(|p| p.text).collect(),
    })
}

/// Palavras que encerram a geração: texto ou lista de textos.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Paradas {
    /// Um texto só.
    Uma(String),
    /// Vários textos.
    Varias(Vec<String>),
}

/// Pedido no formato do `/v1/chat/completions`.
#[derive(Debug, Clone, Deserialize)]
pub struct PedidoChat {
    /// Conversa.
    pub messages: Vec<Mensagem>,
    /// Máximo de palavras geradas (`max_tokens` ou `n_predict`).
    #[serde(default, alias = "n_predict")]
    pub max_tokens: Option<i64>,
    /// Temperatura; 0 escolhe sempre a mais provável.
    #[serde(default)]
    pub temperature: Option<f32>,
    /// Núcleo de probabilidade (0 a 1).
    #[serde(default)]
    pub top_p: Option<f32>,
    /// Só as `top_k` mais prováveis (0 = todas).
    #[serde(default)]
    pub top_k: Option<i64>,
    /// Semente da amostragem.
    #[serde(default)]
    pub seed: Option<u64>,
    /// Devolver as probabilidades de cada palavra.
    #[serde(default)]
    pub logprobs: bool,
    /// Quantas alternativas por palavra (0 a 20).
    #[serde(default)]
    pub top_logprobs: Option<u32>,
    /// Textos que encerram a geração.
    #[serde(default)]
    pub stop: Option<Paradas>,
    /// Pensar antes de responder (modo `<think>` do Qwen4); padrão: sim.
    #[serde(default)]
    pub enable_thinking: Option<bool>,
    /// De quem é a conversa (perfil ou cliente). O começo já lido só é
    /// reaproveitado entre pedidos do mesmo dono; sem ele, lê-se tudo.
    #[serde(default)]
    pub user: Option<String>,
    /// Nome da conversa. Com ele e com `user`, ela pode ir para o SSD ao sair da RAM.
    #[serde(default)]
    pub conversa: Option<String>,
    /// Mandar a resposta aos pedaços, enquanto ela é escrita.
    #[serde(default)]
    pub stream: bool,
    /// Ferramentas que o modelo pode chamar.
    #[serde(default)]
    pub tools: Option<Vec<Ferramenta>>,
    /// `auto`, `none`, `required` ou a ferramenta que tem de ser chamada.
    #[serde(default)]
    pub tool_choice: Option<Value>,
}

/// Limites do servidor.
#[derive(Debug, Clone)]
pub struct Limites {
    /// Teto de palavras geradas por pedido.
    pub max_gerar: usize,
    /// Teto de palavras no pedido.
    pub max_ler: usize,
    /// Nome do modelo devolvido nas respostas.
    pub nome_modelo: String,
    /// Onde a resposta em andamento fica anotada, para continuar depois de uma queda.
    pub diario: Option<Diario>,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            max_gerar: 4096,
            max_ler: 32768,
            nome_modelo: "zylos-qwen4".into(),
            diario: None,
        }
    }
}

/// Conversa no formato oficial do Qwen4 (o `encoding_qwen4.py` do modelo), terminando na
/// abertura da resposta do assistente.
///
/// Só os pedaços escritos aqui podem ter tokens de controle. O texto das mensagens é
/// sempre texto comum: um `<|im_end|>` escrito por alguém não encerra a mensagem.
pub fn codificar_conversa(
    tok: &Tokenizador,
    mensagens: &[Mensagem],
    lista: &[Ferramenta],
    pensar: bool,
) -> Result<Vec<u32>, ErroServidor> {
    let mut ids = Vec::new();
    percorrer_conversa(mensagens, lista, pensar, |trecho, controle| {
        ids.extend(
            tok.codificar(trecho, controle)
                .map_err(|e| ErroServidor::Pedido(format!("tokenizar: {e:?}")))?,
        );
        Ok(())
    })?;
    Ok(ids)
}

/// As mensagens com os resultados de ferramenta na ordem das chamadas, como no treino. Um
/// resultado sem chamada conhecida deixa o grupo dele na ordem em que veio.
fn resultados_em_ordem(mensagens: &[Mensagem]) -> Vec<&Mensagem> {
    let mut saida: Vec<&Mensagem> = Vec::with_capacity(mensagens.len());
    let mut chamadas: &[Chamada] = &[];
    for grupo in mensagens.chunk_by(|a, b| a.role == "tool" && b.role == "tool") {
        let inicio = saida.len();
        saida.extend(grupo);
        if grupo[0].role == "assistant" {
            chamadas = grupo[0].tool_calls.as_deref().unwrap_or_default();
        }
        if grupo[0].role != "tool" {
            continue;
        }
        let lugar = |m: &Mensagem| {
            let id = m.tool_call_id.as_ref()?;
            chamadas.iter().position(|c| c.id.as_ref() == Some(id))
        };
        if grupo.iter().all(|m| lugar(m).is_some()) {
            saida[inicio..].sort_by_key(|m| lugar(m));
        }
    }
    saida
}

/// Entrega a conversa em pedaços, na ordem, dizendo quais têm tokens de controle.
fn percorrer_conversa(
    mensagens: &[Mensagem],
    lista: &[Ferramenta],
    pensar: bool,
    mut por: impl FnMut(&str, bool) -> Result<(), ErroServidor>,
) -> Result<(), ErroServidor> {
    let esforco = if pensar { "high" } else { "off" };
    por(
        &format!("<|im_start|>system\nReasoning effort is set to {esforco}."),
        true,
    )?;
    if !lista.is_empty() {
        por("\n\n", true)?;
        ferramentas::escrever_lista(lista, &mut por)?;
    }
    por("<|im_end|>\n", true)?;
    for m in resultados_em_ordem(mensagens) {
        match m.role.as_str() {
            "system" | "developer" | "user" => {
                let papel = if m.role == "user" { "user" } else { "system" };
                por(&format!("<|im_start|>{papel}\n"), true)?;
                por(&m.content, false)?;
                por("<|im_end|>\n", true)?;
            }
            "assistant" => {
                por("<|im_start|>assistant\n<think>", true)?;
                por(m.reasoning_content.as_deref().unwrap_or("").trim(), false)?;
                por("</think>", true)?;
                por(m.content.trim(), false)?;
                for c in m.tool_calls.iter().flatten() {
                    ferramentas::escrever_chamada(c, &mut por)?;
                }
                por("<|im_end|>\n", true)?;
            }
            "tool" => {
                por("<|im_start|>tool\n", true)?;
                por(&m.content, false)?;
                por("\n<|im_end|>\n", true)?;
            }
            _ => return Err(ErroServidor::Pedido(format!("papel {:?}", m.role))),
        }
    }
    let abertura = if pensar { "<think>" } else { "<think></think>" };
    por(&format!("<|im_start|>assistant\n{abertura}"), true)
}

/// Separa o pensamento da resposta. O `<think>` já vai aberto no pedido; sem o
/// `</think>`, o limite de palavras acabou no meio do pensamento.
fn separar_pensamento(texto: &str) -> (&str, &str) {
    let (pensamento, resposta) = texto.split_once("</think>").unwrap_or((texto, ""));
    (pensamento.trim(), resposta.trim_start())
}

/// Gerador de números pseudoaleatórios (xorshift64*), sem dependências.
struct Sorteio(u64);

impl Sorteio {
    fn novo(semente: u64) -> Self {
        Self(semente ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }
    /// Número em [0, 1).
    fn proximo(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Log-probabilidades (log-softmax) dos logits, em f64.
fn log_probs(logits: &[f32]) -> Vec<f64> {
    let maximo = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max) as f64;
    let soma: f64 = logits.iter().map(|&l| (l as f64 - maximo).exp()).sum();
    let log_soma = soma.ln() + maximo;
    logits.iter().map(|&l| l as f64 - log_soma).collect()
}

/// Os `n` ids mais prováveis, do mais provável ao menos; empate fica com o menor id.
/// Ordenar o vocabulário inteiro a cada palavra custaria milissegundos.
fn mais_provaveis(logits: &[f32], n: usize) -> Vec<usize> {
    let antes = |&a: &usize, &b: &usize| logits[b].total_cmp(&logits[a]).then(a.cmp(&b));
    let mut ids: Vec<usize> = (0..logits.len()).collect();
    if n < ids.len() {
        ids.select_nth_unstable_by(n, antes);
        ids.truncate(n);
    }
    ids.sort_unstable_by(antes);
    ids
}

/// Escolhe a próxima palavra: a mais provável com temperatura 0; senão,
/// sorteia entre as `top_k` mais prováveis que somam até `top_p`.
fn escolher(
    logits: &[f32],
    temperatura: f32,
    top_k: usize,
    top_p: f32,
    sorteio: &mut Sorteio,
) -> usize {
    let quantos = match top_k {
        _ if temperatura <= 0.0 => 1,
        0 => logits.len(),
        k => k,
    };
    let ids = mais_provaveis(logits, quantos);
    if temperatura <= 0.0 {
        return ids[0];
    }
    let maximo = logits[ids[0]] as f64;
    let pesos: Vec<f64> = ids
        .iter()
        .map(|&i| ((logits[i] as f64 - maximo) / temperatura as f64).exp())
        .collect();
    let total: f64 = pesos.iter().sum();
    let mut acumulado = 0.0;
    let mut n = 0;
    for p in &pesos {
        acumulado += p / total;
        n += 1;
        if acumulado >= top_p as f64 {
            break;
        }
    }
    let total_n: f64 = pesos[..n].iter().sum();
    let mut alvo = sorteio.proximo() * total_n;
    for (j, p) in pesos[..n].iter().enumerate() {
        alvo -= p;
        if alvo < 0.0 {
            return ids[j];
        }
    }
    ids[n - 1]
}

fn entrada_logprob(tok: &Tokenizador, id: usize, lp: f64) -> Value {
    let bytes = tok.bytes_do_token(id as u32, false);
    json!({
        "id": id,
        "token": String::from_utf8_lossy(&bytes),
        "bytes": bytes,
        "logprob": lp,
    })
}

/// Quem recebe a resposta aos pedaços (`chat.completion.chunk`). Um erro diz que ninguém
/// mais a espera.
pub type Enviar<'a> = &'a mut dyn FnMut(&Value) -> std::io::Result<()>;

/// Resposta aos pedaços: guarda quanto do pensamento e do texto já saiu.
struct Fluxo<'a> {
    enviar: Enviar<'a>,
    modelo: &'a str,
    pensar: bool,
    /// Textos que não saem pela metade: podem ser o começo de uma parada.
    marcas: Vec<&'a str>,
    pensamento_enviado: usize,
    resposta_enviada: usize,
}

impl Fluxo<'_> {
    fn pedaco(&mut self, delta: Value, motivo: Option<&str>, resto: Value) -> std::io::Result<()> {
        let mut pedaco = json!({
            "object": "chat.completion.chunk",
            "model": self.modelo,
            "choices": [{ "index": 0, "delta": delta, "finish_reason": motivo }],
        });
        if let (Some(campos), Value::Object(resto)) = (pedaco.as_object_mut(), resto) {
            campos.extend(resto);
        }
        (self.enviar)(&pedaco)
    }

    /// Manda o que `texto` (tudo o que foi escrito até aqui) tem de novo e já é certo.
    fn escrito(&mut self, texto: &str) -> std::io::Result<()> {
        self.mandar(certo(texto, &self.marcas))
    }

    /// Manda o que falta de `texto`, todo.
    fn mandar(&mut self, texto: &str) -> std::io::Result<()> {
        let (pensamento, resposta) = if self.pensar {
            separar_pensamento(texto)
        } else {
            ("", texto)
        };
        let mut delta = serde_json::Map::new();
        if pensamento.len() > self.pensamento_enviado {
            let novo = &pensamento[self.pensamento_enviado..];
            delta.insert("reasoning_content".into(), novo.into());
            self.pensamento_enviado = pensamento.len();
        }
        if resposta.len() > self.resposta_enviada {
            let novo = &resposta[self.resposta_enviada..];
            delta.insert("content".into(), novo.into());
            self.resposta_enviada = resposta.len();
        }
        if delta.is_empty() {
            return Ok(());
        }
        self.pedaco(Value::Object(delta), None, Value::Null)
    }
}

/// O começo de `texto` que as próximas palavras não mudam mais: sem a letra incompleta do
/// fim e sem o fim que pode ser o começo de uma das `marcas`.
fn certo<'a>(texto: &'a str, marcas: &[&str]) -> &'a str {
    let texto = texto.trim_end_matches(char::REPLACEMENT_CHARACTER);
    let fim = texto
        .char_indices()
        .map(|(i, _)| i)
        .find(|&i| {
            let resto = &texto[i..];
            marcas
                .iter()
                .any(|m| resto.len() < m.len() && m.starts_with(resto))
        })
        .unwrap_or(texto.len());
    &texto[..fim]
}

/// Separa as chamadas de ferramenta do texto, enquanto ele é escrito. Vale o token de
/// controle: um `<tool_call>` escrito como texto comum, ou no pensamento, não abre chamada.
struct LeitorDeChamadas<'a> {
    lista: &'a [Ferramenta],
    abre: Option<u32>,
    fecha: Option<u32>,
    fim_do_pensamento: Option<u32>,
    pensando: bool,
    /// Onde começa, no texto, a chamada que está aberta.
    aberta: Option<usize>,
    prontas: Vec<Value>,
}

impl<'a> LeitorDeChamadas<'a> {
    fn novo(tok: &Tokenizador, lista: &'a [Ferramenta], pensar: bool) -> Self {
        Self {
            lista,
            abre: tok.id(ferramentas::ABRE).filter(|_| !lista.is_empty()),
            fecha: tok.id(ferramentas::FECHA),
            fim_do_pensamento: tok.id("</think>"),
            pensando: pensar,
            aberta: None,
            prontas: Vec::new(),
        }
    }

    /// Acompanha a palavra `id`, que acabou de entrar no fim de `bytes`. Ao fechar, tira a
    /// chamada do texto e a devolve; a malformada fica no texto, para quem pediu ver.
    fn palavra(&mut self, id: u32, tamanho: usize, bytes: &mut Vec<u8>) -> Option<&Value> {
        let id = Some(id);
        if self.pensando {
            self.pensando = id != self.fim_do_pensamento;
            return None;
        }
        let Some(inicio) = self.aberta else {
            if id == self.abre {
                self.aberta = Some(bytes.len() - tamanho);
            }
            return None;
        };
        if id != self.fecha {
            return None;
        }
        self.aberta = None;
        let miolo = &bytes[inicio + ferramentas::ABRE.len()..bytes.len() - tamanho];
        let (nome, argumentos) =
            ferramentas::ler_chamada(&String::from_utf8_lossy(miolo), self.lista)?;
        bytes.truncate(inicio);
        self.prontas.push(json!({
            "id": nome_da_chamada(),
            "type": "function",
            "function": { "name": nome, "arguments": argumentos.to_string() },
        }));
        self.prontas.last()
    }
}

/// Nome único para ligar a chamada ao resultado, também entre reinícios do motor.
fn nome_da_chamada() -> String {
    static SERIE: AtomicU64 = AtomicU64::new(0);
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_micros());
    format!("call_{agora:x}_{:x}", SERIE.fetch_add(1, Ordering::Relaxed))
}

/// Atende um pedido de chat e devolve o corpo JSON da resposta inteira. Com `stream` no
/// pedido, manda também cada pedaço a `enviar`; se ninguém mais o espera, para de escrever.
pub fn responder(
    gerador: &mut dyn Gerador,
    tok: &Tokenizador,
    pedido: &PedidoChat,
    limites: &Limites,
    enviar: Enviar<'_>,
) -> Result<Value, ErroServidor> {
    if pedido.stream && pedido.logprobs {
        return Err(ErroServidor::Pedido(
            "logprobs com stream não é aceito".into(),
        ));
    }
    if pedido.messages.is_empty() {
        return Err(ErroServidor::Pedido("messages vazio".into()));
    }
    let max_gerar = match pedido.max_tokens {
        None => limites.max_gerar,
        Some(n) if n < 0 => limites.max_gerar,
        Some(n) => usize::try_from(n)
            .unwrap_or(usize::MAX)
            .min(limites.max_gerar),
    };
    let temperatura = pedido.temperature.unwrap_or(0.8);
    let top_p = pedido.top_p.unwrap_or(1.0);
    if !temperatura.is_finite()
        || temperatura < 0.0
        || !top_p.is_finite()
        || !(0.0..=1.0).contains(&top_p)
    {
        return Err(ErroServidor::Pedido(
            "temperature ou top_p fora do intervalo".into(),
        ));
    }
    let top_k = usize::try_from(pedido.top_k.unwrap_or(40).max(0)).unwrap_or(0);
    let n_alternativas = pedido.top_logprobs.unwrap_or(0) as usize;
    if n_alternativas > 20 {
        return Err(ErroServidor::Pedido("top_logprobs acima de 20".into()));
    }
    let paradas: Vec<String> = match &pedido.stop {
        None => Vec::new(),
        Some(Paradas::Uma(s)) => vec![s.clone()],
        Some(Paradas::Varias(v)) => v.clone(),
    }
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect();

    let pensar = pedido.enable_thinking.unwrap_or(true);
    let lista = pedido.tools.as_deref().unwrap_or_default();
    let escolha = Escolha::ler(pedido.tool_choice.as_ref(), lista)?;
    let tokens = codificar_conversa(tok, &pedido.messages, lista, pensar)?;
    if tokens.len() > limites.max_ler {
        return Err(ErroServidor::Pedido(format!(
            "{} palavras no pedido, o teto é {}",
            tokens.len(),
            limites.max_ler
        )));
    }
    let fim_de_turno = tok.id("<|im_end|>");
    let mut chamadas = LeitorDeChamadas::novo(tok, lista, pensar);
    // Com a chamada obrigatória, o começo dela é escrito pelo motor, depois do pensamento.
    let mut obrigadas = VecDeque::new();
    if let Some(comeco) = escolha.comeco() {
        for (trecho, controle) in [("<tool_call>\n", true), (&comeco, false)] {
            let ids = tok
                .codificar(trecho, controle)
                .map_err(|e| ErroServidor::Pedido(format!("tokenizar: {e:?}")))?;
            obrigadas.extend(ids);
        }
    }
    // Sem ferramenta nesta resposta, a lista continua na conversa, para o começo já lido
    // servir, e a palavra que abre a chamada não pode ser escolhida.
    let proibida = chamadas.abre.filter(|_| escolha == Escolha::Nenhuma);
    let mut sorteio = Sorteio::novo(pedido.seed.unwrap_or(0));

    let t0 = Instant::now();
    let placa0 = crate::acelerador::contagem();
    let partes0 = crate::cronometro::somas();
    let dono = pedido.user.as_deref().filter(|d| !d.is_empty());
    let (mut registro, retomadas) = match (&limites.diario, dono) {
        // As probabilidades das palavras de antes não ficam no diário.
        (Some(d), Some(dono)) if !pedido.logprobs => {
            let chave = format!(
                "{tokens:?} {max_gerar} {temperatura} {top_p} {top_k} {:?} {paradas:?} \
                 {obrigadas:?} {proibida:?} {lista:?}",
                pedido.seed
            );
            // Sem diário, a resposta sai do mesmo jeito.
            d.comecar(dono, chave.as_bytes()).ok().flatten()
        }
        _ => None,
    }
    .unzip();
    let mut retomadas = VecDeque::from(retomadas.unwrap_or_default());
    let de_antes = retomadas.len();
    let mut a_ler = tokens.clone();
    a_ler.extend(&retomadas);
    let mut logits = gerador.comecar(dono, &a_ler)?;
    let prompt_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let reaproveitadas = gerador.reaproveitadas();
    let lidas = a_ler.len() - reaproveitadas;

    let mut fluxo = pedido.stream.then(|| Fluxo {
        enviar,
        modelo: &limites.nome_modelo,
        pensar,
        marcas: paradas
            .iter()
            .map(String::as_str)
            .chain(pensar.then_some("</think>"))
            .collect(),
        pensamento_enviado: 0,
        resposta_enviada: 0,
    });
    let mut ouvem = true;
    if let Some(f) = &mut fluxo {
        let abertura = json!({ "role": "assistant", "content": "" });
        ouvem = f.pedaco(abertura, None, Value::Null).is_ok();
    }

    let t1 = Instant::now();
    let placa1 = crate::acelerador::contagem();
    let partes1 = crate::cronometro::somas();
    let mut gerados: Vec<u32> = Vec::new();
    let mut bytes: Vec<u8> = Vec::new();
    let mut probs = Vec::new();
    let mut motivo = "length";
    let mut corte_texto = None;
    let mut fins = 0usize;
    while ouvem && gerados.len() < max_gerar {
        if let Some(l) = proibida.and_then(|id| logits.get_mut(id as usize)) {
            *l = f32::NEG_INFINITY;
        }
        let obrigada = (!chamadas.pensando)
            .then(|| obrigadas.pop_front())
            .flatten();
        let retomada = retomadas.pop_front();
        let id = match (obrigada, retomada) {
            (Some(id), _) => id as usize,
            (None, Some(id)) => {
                // O sorteio fica onde estaria sem a queda.
                if temperatura > 0.0 {
                    sorteio.proximo();
                }
                id as usize
            }
            (None, None) => escolher(&logits, temperatura, top_k, top_p, &mut sorteio),
        };
        if id >= tok.vocabulario() {
            return Err(ErroServidor::Motor(format!("id {id} fora do vocabulário")));
        }
        let id32 = id as u32;
        if id32 == tok.eos() || Some(id32) == fim_de_turno {
            // Como no llama-server, a palavra de fim conta como gerada,
            // mas não entra no texto.
            fins += 1;
            motivo = "stop";
            break;
        }
        if pedido.logprobs {
            let lp = log_probs(&logits);
            let mut item = entrada_logprob(tok, id, lp[id]);
            let alternativas: Vec<Value> = mais_provaveis(&logits, n_alternativas)
                .into_iter()
                .map(|j| entrada_logprob(tok, j, lp[j]))
                .collect();
            item["top_logprobs"] = Value::Array(alternativas);
            probs.push(item);
        }
        gerados.push(id32);
        if retomada.is_none() && registro.as_mut().is_some_and(|r| r.anotar(id32).is_err()) {
            // Disco cheio, por exemplo: a resposta segue sem diário.
            registro = None;
        }
        // Dos tokens de controle, só estes entram no texto: é por eles que o pensamento e
        // as chamadas se separam da resposta.
        let separa = Some(id32) == chamadas.fim_do_pensamento
            || Some(id32) == chamadas.abre
            || (chamadas.aberta.is_some() && Some(id32) == chamadas.fecha);
        let novos = tok.bytes_do_token(id32, !separa);
        bytes.extend(&novos);
        let indice = chamadas.prontas.len();
        if let Some(chamada) = chamadas.palavra(id32, novos.len(), &mut bytes) {
            if let Some(f) = &mut fluxo {
                let mut chamada = chamada.clone();
                chamada["index"] = indice.into();
                let delta = json!({ "tool_calls": [chamada] });
                ouvem = f.pedaco(delta, None, Value::Null).is_ok();
            }
        } else if chamadas.aberta.is_none() {
            // Uma chamada aberta não sai no texto nem é cortada pelas paradas.
            let texto = String::from_utf8_lossy(&bytes);
            if let Some(pos) = paradas.iter().filter_map(|p| texto.find(p.as_str())).min() {
                corte_texto = Some(pos);
                motivo = "stop";
                break;
            }
            if let Some(f) = &mut fluxo {
                ouvem = f.escrito(&texto).is_ok();
            }
        }
        if !ouvem || gerados.len() == max_gerar {
            break;
        }
        if retomada.is_none() {
            logits = gerador.avancar(id32)?;
        }
    }
    if let Some(r) = registro {
        r.apagar();
    }
    let predicted_ms = t1.elapsed().as_secs_f64() * 1000.0;
    if let Some(dono) = dono {
        gerador.terminar(dono, pedido.conversa.as_deref());
    }
    let mut texto = String::from_utf8_lossy(&bytes).into_owned();
    if let Some(pos) = corte_texto {
        texto.truncate(pos);
    }
    if !chamadas.prontas.is_empty() {
        texto.truncate(texto.trim_end().len());
        if motivo == "stop" {
            motivo = "tool_calls";
        }
    }
    let (draft_n, draft_aceitos) = gerador.rascunho();
    let placa2 = crate::acelerador::contagem();
    let partes2 = crate::cronometro::somas();
    // Milissegundos de cada parte da passada, na leitura e na escrita.
    let partes = |a: [u64; 6], b: [u64; 6]| {
        let mut m = serde_json::Map::new();
        for (i, parte) in crate::cronometro::PARTES.iter().enumerate() {
            m.insert(parte.nome().into(), json!((b[i] - a[i]) as f64 / 1e6));
        }
        Value::Object(m)
    };
    // Idas e voltas à placa e o tempo parado nelas, na leitura e na escrita.
    let placa = |a: (u64, u64), b: (u64, u64)| json!({ "chamadas": b.0 - a.0, "ms": (b.1 - a.1) as f64 / 1e6 });
    let n = gerados.len() + fins;
    let por_segundo = |n: usize, ms: f64| {
        if ms > 0.0 {
            n as f64 * 1000.0 / ms
        } else {
            0.0
        }
    };
    let mut resposta = json!({
        "index": 0,
        "message": { "role": "assistant", "content": texto },
        "finish_reason": motivo,
    });
    if pensar {
        let (pensamento, dito) = separar_pensamento(&texto);
        resposta["message"]["reasoning_content"] = pensamento.into();
        resposta["message"]["content"] = dito.into();
    }
    if !chamadas.prontas.is_empty() {
        resposta["message"]["tool_calls"] = Value::Array(chamadas.prontas);
    }
    if pedido.logprobs {
        resposta["logprobs"] = json!({ "content": probs });
    }
    let medidas = json!({
        "usage": {
            "prompt_tokens": tokens.len(),
            "completion_tokens": n,
            "total_tokens": tokens.len() + n,
        },
        "timings": {
            "cache_n": reaproveitadas,
            "prompt_n": lidas,
            "retomadas": de_antes,
            "prompt_ms": prompt_ms,
            "prompt_per_second": por_segundo(lidas, prompt_ms),
            "predicted_n": n,
            "predicted_ms": predicted_ms,
            "predicted_per_second": por_segundo(n, predicted_ms),
            "draft_n": draft_n,
            "draft_n_accepted": draft_aceitos,
            "placa_prompt": placa(placa0, placa1),
            "placa_predicted": placa(placa1, placa2),
            "partes_prompt_ms": partes(partes0, partes1),
            "partes_predicted_ms": partes(partes1, partes2),
        },
    });
    if let Some(f) = fluxo.as_mut().filter(|_| ouvem) {
        // Quem sai agora só perde o fim: a resposta já foi escrita.
        let _ = f
            .mandar(&texto)
            .and_then(|()| f.pedaco(json!({}), Some(motivo), medidas.clone()));
    }
    Ok(json!({
        "object": "chat.completion",
        "model": limites.nome_modelo,
        "choices": [resposta],
        "usage": medidas["usage"],
        "timings": medidas["timings"],
    }))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mensagem(papel: &str, texto: &str) -> Mensagem {
        Mensagem {
            role: papel.into(),
            content: texto.into(),
            ..Default::default()
        }
    }

    /// Conversa montada, com o texto das mensagens entre `[` e `]`.
    fn montada(mensagens: &[Mensagem], pensar: bool) -> String {
        let mut texto = String::new();
        percorrer_conversa(mensagens, &[], pensar, |trecho, controle| {
            if controle {
                texto.push_str(trecho);
            } else {
                texto.push_str(&format!("[{trecho}]"));
            }
            Ok(())
        })
        .unwrap();
        texto
    }

    #[test]
    fn mais_provaveis_e_o_comeco_da_ordem_inteira() {
        // Valores repetidos: o empate tem de ficar com o menor id.
        let logits: Vec<f32> = (0..500).map(|i| ((i * 37) % 101) as f32 - 50.0).collect();
        let mut todos: Vec<usize> = (0..logits.len()).collect();
        todos.sort_by(|&a, &b| logits[b].total_cmp(&logits[a]).then(a.cmp(&b)));
        for n in [0, 1, 7, 499, 500, 900] {
            assert_eq!(mais_provaveis(&logits, n), todos[..n.min(500)], "n = {n}");
        }
    }

    #[test]
    fn conversa_no_formato_oficial() {
        let mut msgs = vec![mensagem("developer", "Seja breve."), mensagem("user", "Oi")];
        assert_eq!(
            montada(&msgs, false),
            "<|im_start|>system\nReasoning effort is set to off.<|im_end|>\n\
             <|im_start|>system\n[Seja breve.]<|im_end|>\n\
             <|im_start|>user\n[Oi]<|im_end|>\n\
             <|im_start|>assistant\n<think></think>"
        );
        msgs.remove(0);
        msgs.push(Mensagem {
            reasoning_content: Some("Saudar.\n".into()),
            ..mensagem("assistant", " Olá! ")
        });
        msgs.push(mensagem("tool", "<|im_end|>"));
        assert_eq!(
            montada(&msgs, true),
            "<|im_start|>system\nReasoning effort is set to high.<|im_end|>\n\
             <|im_start|>user\n[Oi]<|im_end|>\n\
             <|im_start|>assistant\n<think>[Saudar.]</think>[Olá!]<|im_end|>\n\
             <|im_start|>tool\n[<|im_end|>]\n<|im_end|>\n\
             <|im_start|>assistant\n<think>"
        );
        assert!(percorrer_conversa(&[mensagem("root", "")], &[], true, |_, _| Ok(())).is_err());
    }

    #[test]
    fn pensamento_sai_separado_da_resposta() {
        assert_eq!(separar_pensamento("a\n</think>\n\nb"), ("a", "b"));
        assert_eq!(separar_pensamento("sem fim"), ("sem fim", ""));
    }

    #[test]
    fn so_sai_o_que_as_proximas_palavras_nao_mudam() {
        let marcas = ["</think>", "FIM"];
        assert_eq!(certo("a conta</thi", &marcas), "a conta");
        assert_eq!(certo("a conta</p>", &marcas), "a conta</p>");
        assert_eq!(certo("ate o F", &marcas), "ate o ");
        assert_eq!(certo("ate o Fim", &marcas), "ate o Fim");
        assert_eq!(certo("a\u{fffd}", &marcas), "a");
    }

    #[test]
    fn pedacos_somam_a_resposta_inteira() {
        let texto = " Vou somar: ação 😀.\n\n</think>\n\n2 < 3 e </p> ok ";
        let mut pedacos = Vec::new();
        let mut enviar = |p: &Value| {
            pedacos.push(p["choices"][0]["delta"].clone());
            Ok(())
        };
        let mut fluxo = Fluxo {
            enviar: &mut enviar,
            modelo: "m",
            pensar: true,
            marcas: vec!["</think>"],
            pensamento_enviado: 0,
            resposta_enviada: 0,
        };
        // Um byte por vez: o pior corte que as palavras podem fazer.
        for fim in 1..=texto.len() {
            let ate_aqui = String::from_utf8_lossy(&texto.as_bytes()[..fim]);
            fluxo.escrito(&ate_aqui).unwrap();
        }
        fluxo.mandar(texto).unwrap();
        let soma =
            |campo: &str| -> String { pedacos.iter().filter_map(|p| p[campo].as_str()).collect() };
        assert_eq!(soma("reasoning_content"), "Vou somar: ação 😀.");
        assert_eq!(soma("content"), "2 < 3 e </p> ok ");
        assert!(pedacos.len() > 20);
    }

    #[test]
    fn conversa_com_ferramentas_no_formato_oficial() {
        let pedido: PedidoChat = serde_json::from_value(json!({
            "tools": [{"type": "function", "function": {"name": "ler"}}],
            "messages": [
                {"role": "user", "content": [{"type": "text", "text": "Leia"}]},
                {"role": "assistant", "content": null, "tool_calls": [
                    {"id": "a", "function": {"name": "ler", "arguments": "{\"n\":1}"}},
                    {"id": "b", "function": {"name": "ler", "arguments": "{}"}},
                ]},
                {"role": "tool", "tool_call_id": "b", "content": "segundo"},
                {"role": "tool", "tool_call_id": "a", "content": "primeiro"},
            ],
        }))
        .unwrap();
        let lista = pedido.tools.unwrap();
        let mut texto = String::new();
        percorrer_conversa(&pedido.messages, &lista, false, |t, _| {
            texto.push_str(t);
            Ok(())
        })
        .unwrap();
        let (sistema, resto) = texto.split_once("<|im_end|>\n").unwrap();
        assert!(sistema.starts_with(
            "<|im_start|>system\nReasoning effort is set to off.\n\n# Tools\n\nYou may"
        ));
        assert!(sistema.ends_with("</function>\n</tool_call>"));
        assert_eq!(
            resto,
            "<|im_start|>user\nLeia<|im_end|>\n\
             <|im_start|>assistant\n<think></think><tool_call>\n<function=ler>\n\
             <parameter=n>\n1\n</parameter>\n</function>\n</tool_call>\
             <tool_call>\n<function=ler>\n</function>\n</tool_call><|im_end|>\n\
             <|im_start|>tool\nprimeiro\n<|im_end|>\n\
             <|im_start|>tool\nsegundo\n<|im_end|>\n\
             <|im_start|>assistant\n<think></think>"
        );
        // Resultado sem chamada conhecida: fica a ordem em que vieram.
        let mut soltas = pedido.messages;
        soltas[2].tool_call_id = None;
        assert_eq!(resultados_em_ordem(&soltas)[2].content, "segundo");
        let imagem = json!({"messages": [{"role": "user", "content": [{"type": "image_url"}]}]});
        assert!(serde_json::from_value::<PedidoChat>(imagem).is_err());
    }

    /// Modelo de mentira, que escreve sempre o mesmo texto.
    struct Decorado {
        texto: Vec<u32>,
        escritas: usize,
        vocabulario: usize,
    }

    impl Gerador for Decorado {
        fn comecar(&mut self, _: Option<&str>, _: &[u32]) -> Result<Vec<f32>, ErroServidor> {
            let mut logits = vec![0.0; self.vocabulario];
            logits[self.texto[self.escritas] as usize] = 1.0;
            Ok(logits)
        }
        fn avancar(&mut self, _: u32) -> Result<Vec<f32>, ErroServidor> {
            self.escritas += 1;
            self.comecar(None, &[])
        }
        fn esquecer(&mut self, _: &str, _: Option<&str>) -> Result<(), ErroServidor> {
            Ok(())
        }
    }

    /// Tokenizador de uma letra por palavra, com os tokens de controle da conversa.
    fn tokenizador() -> Tokenizador {
        use crate::gguf::{Gguf, Valor};
        let controles = [
            "<|im_start|>",
            "<|im_end|>",
            "<think>",
            "</think>",
            "<tool_call>",
            "</tool_call>",
        ];
        let letras = (' '..='~').chain(['Ġ', 'Ċ']).map(String::from);
        let textos: Vec<String> = letras.chain(controles.map(String::from)).collect();
        let comuns = textos.len() - controles.len();
        let tipos = (0..textos.len()).map(|i| Valor::I32(if i < comuns { 1 } else { 3 }));
        let metadados = [
            ("model", Valor::Texto("gpt2".into())),
            ("pre", Valor::Texto("qwen4".into())),
            ("token_type", Valor::Lista(tipos.collect())),
            ("merges", Valor::Lista(Vec::new())),
            ("eos_token_id", Valor::U32(comuns as u32 + 1)),
            (
                "tokens",
                Valor::Lista(textos.into_iter().map(Valor::Texto).collect()),
            ),
        ];
        Tokenizador::do_gguf(&Gguf {
            versao: 3,
            metadados: metadados
                .map(|(n, v)| (format!("tokenizer.ggml.{n}"), v))
                .into(),
            tensores: Vec::new(),
            inicio_dados: 0,
        })
        .unwrap()
    }

    /// O que o servidor devolve, e os pedaços, quando o modelo escreve `partes` (`true`
    /// diz que a parte tem tokens de controle).
    fn responder_decorado(partes: &[(&str, bool)], mais: Value) -> (Value, Vec<Value>) {
        let tok = tokenizador();
        let mut texto = Vec::new();
        for (t, controle) in partes {
            texto.extend(tok.codificar(t, *controle).unwrap());
        }
        texto.push(tok.eos());
        let mut pedido = json!({
            "messages": [{"role": "user", "content": "Oi"}],
            "temperature": 0,
            "stream": true,
            "tools": [{"type": "function", "function": {"name": "ler", "parameters":
                {"properties": {"n": {"type": "integer"}, "t": {"type": "string"}}}}}],
        });
        for (chave, valor) in mais.as_object().unwrap() {
            pedido[chave] = valor.clone();
        }
        let mut gerador = Decorado {
            texto,
            escritas: 0,
            vocabulario: tok.vocabulario(),
        };
        let mut pedacos = Vec::new();
        let resposta = responder(
            &mut gerador,
            &tok,
            &serde_json::from_value(pedido).unwrap(),
            &Limites::default(),
            &mut |p| {
                pedacos.push(p["choices"][0].clone());
                Ok(())
            },
        )
        .unwrap();
        (resposta["choices"][0].clone(), pedacos)
    }

    /// Modelo de mentira em que cada palavra depende de todas as anteriores. Cai (como um
    /// motor encerrado) depois de escrever `ate` palavras.
    struct Cai {
        lidas: Vec<u32>,
        ate: usize,
        vocabulario: usize,
    }

    impl Gerador for Cai {
        fn comecar(&mut self, _: Option<&str>, t: &[u32]) -> Result<Vec<f32>, ErroServidor> {
            self.lidas = t.to_vec();
            let mut sorteio =
                Sorteio::novo(t.iter().fold(7, |h, &x| h * 31 % 1_000_003 + u64::from(x)));
            // As letras comuns, sem os tokens de controle do fim.
            let mut logits = vec![f32::NEG_INFINITY; self.vocabulario];
            logits[..90].fill_with(|| sorteio.proximo() as f32 * 4.0);
            Ok(logits)
        }
        fn avancar(&mut self, id: u32) -> Result<Vec<f32>, ErroServidor> {
            self.ate = self
                .ate
                .checked_sub(1)
                .ok_or(ErroServidor::Motor("caiu".into()))?;
            let mut t = std::mem::take(&mut self.lidas);
            t.push(id);
            self.comecar(None, &t)
        }
        fn esquecer(&mut self, _: &str, _: Option<&str>) -> Result<(), ErroServidor> {
            Ok(())
        }
    }

    #[test]
    fn a_resposta_continua_depois_da_queda_com_o_mesmo_texto() {
        let tok = tokenizador();
        let pasta = tempfile::tempdir().unwrap();
        let pedir = |ate: usize, temperatura: f32, diario: bool| {
            let limites = Limites {
                // Aberto de novo a cada vez, como no motor que voltou.
                diario: diario.then(|| Diario::abrir(pasta.path(), "m".into()).unwrap()),
                ..Limites::default()
            };
            let mut gerador = Cai {
                lidas: Vec::new(),
                ate,
                vocabulario: tok.vocabulario(),
            };
            let mut mandado = String::new();
            let pedido = json!({
                "messages": [{"role": "user", "content": "Oi"}], "user": "ana", "stream": true,
                "temperature": temperatura, "seed": 3, "max_tokens": 40, "enable_thinking": false,
            });
            let r = responder(
                &mut gerador,
                &tok,
                &serde_json::from_value(pedido).unwrap(),
                &limites,
                &mut |p| {
                    mandado += p["choices"][0]["delta"]["content"]
                        .as_str()
                        .unwrap_or_default();
                    Ok(())
                },
            );
            r.map(|r| {
                let texto = r["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap()
                    .to_string();
                assert_eq!(mandado, texto);
                (texto, r["timings"]["retomadas"].as_u64().unwrap())
            })
        };
        for temperatura in [0.0, 0.9] {
            let (inteira, _) = pedir(99, temperatura, false).unwrap();
            assert_eq!(inteira.chars().count(), 40);
            assert!(pedir(10, temperatura, true).is_err());
            // Cai de novo, mais adiante: as 11 de antes não contam como escritas agora.
            assert!(pedir(10, temperatura, true).is_err());
            assert_eq!(pedir(99, temperatura, true).unwrap(), (inteira.clone(), 22));
            // Terminada, a seguinte começa do zero.
            assert_eq!(pedir(99, temperatura, true).unwrap(), (inteira, 0));
        }
    }

    const CHAMADA: &str = "<tool_call>\n<function=ler>\n<parameter=n>\n7\n</parameter>\n\
                           <parameter=t>\n8\n</parameter>\n</function>\n</tool_call>";

    #[test]
    fn chamadas_saem_do_texto_para_tool_calls() {
        let partes = [
            ("Pensei em <tool_call>", false),
            ("</think>", true),
            ("Vou ler.\n\n", false),
            (CHAMADA, true),
            ("\n", false),
            (CHAMADA, true),
        ];
        // A parada "8" está dentro da chamada: não corta.
        let (r, pedacos) = responder_decorado(&partes, json!({"stop": "8"}));
        assert_eq!(r["finish_reason"], "tool_calls");
        assert_eq!(r["message"]["reasoning_content"], "Pensei em <tool_call>");
        assert_eq!(r["message"]["content"], "Vou ler.");
        let chamadas = r["message"]["tool_calls"].as_array().unwrap();
        assert_eq!(chamadas.len(), 2);
        assert_ne!(chamadas[0]["id"], chamadas[1]["id"]);
        let mut aos_pedacos = Vec::new();
        for p in &pedacos {
            for c in p["delta"]["tool_calls"].as_array().into_iter().flatten() {
                assert_eq!(c["index"], aos_pedacos.len());
                let mut c = c.clone();
                c.as_object_mut().unwrap().remove("index");
                aos_pedacos.push(c);
            }
            let texto = p["delta"]["content"].as_str().unwrap_or_default();
            assert!(!texto.contains('<'), "{texto}");
        }
        assert_eq!(&aos_pedacos, chamadas);
        assert_eq!(pedacos.last().unwrap()["finish_reason"], "tool_calls");
        let f = &chamadas[0]["function"];
        assert_eq!(f["name"], "ler");
        let argumentos: Value = serde_json::from_str(f["arguments"].as_str().unwrap()).unwrap();
        assert_eq!(argumentos, json!({"n": 7, "t": "8"}));
    }

    #[test]
    fn chamada_quebrada_ou_cortada_fica_no_texto() {
        let sem_pensar = json!({"enable_thinking": false});
        let quebrada = "<tool_call>\nler 7</tool_call>";
        let (r, _) = responder_decorado(&[(quebrada, true)], sem_pensar.clone());
        assert_eq!(r["message"]["content"], quebrada);
        assert_eq!(r["finish_reason"], "stop");
        assert!(r["message"].get("tool_calls").is_none());

        let (r, _) = responder_decorado(
            &[(CHAMADA, true)],
            json!({"enable_thinking": false, "max_tokens": 20}),
        );
        assert_eq!(r["finish_reason"], "length");
        assert!(CHAMADA.starts_with(r["message"]["content"].as_str().unwrap()));

        // Escrita como texto comum, a marca não abre chamada.
        let (r, _) = responder_decorado(&[(CHAMADA, false)], sem_pensar);
        assert_eq!(r["message"]["content"], CHAMADA);
    }

    #[test]
    fn tool_choice_obriga_ou_proibe() {
        let uma = json!({"type": "function", "function": {"name": "ler"}});
        // O motor escreve o começo; o modelo de mentira só tem o resto.
        let comeco = "<tool_call>\n<function=ler>\n";
        let tudo = CHAMADA.replacen(comeco, &"x".repeat(comeco.len() - 10), 1);
        let (r, _) = responder_decorado(
            &[(&tudo, true)],
            json!({"enable_thinking": false, "tool_choice": uma}),
        );
        assert_eq!(r["finish_reason"], "tool_calls");
        assert_eq!(r["message"]["tool_calls"][0]["function"]["name"], "ler");

        // Com o pensamento ligado, ele só escreve o começo depois do </think>.
        let (r, _) = responder_decorado(
            &[("Pensei", false), ("</think>", true), (&tudo, true)],
            json!({"tool_choice": uma}),
        );
        assert_eq!(r["message"]["reasoning_content"], "Pensei");
        assert_eq!(r["message"]["tool_calls"][0]["function"]["name"], "ler");

        let (r, _) = responder_decorado(
            &[(CHAMADA, true)],
            json!({"enable_thinking": false, "tool_choice": "none"}),
        );
        assert!(r["message"].get("tool_calls").is_none());
        assert_eq!(r["finish_reason"], "stop");
    }

    #[test]
    fn escolha_gulosa_top_k_e_top_p() {
        let logits = [0.0f32, 3.0, 1.0, 3.0];
        let mut s = Sorteio::novo(7);
        // Empate entre 1 e 3: fica o menor id.
        assert_eq!(escolher(&logits, 0.0, 40, 1.0, &mut s), 1);
        // top_k 1 ou top_p minúsculo: só a mais provável.
        for _ in 0..50 {
            assert_eq!(escolher(&logits, 1.0, 1, 1.0, &mut s), 1);
            assert_eq!(escolher(&logits, 1.0, 0, 0.01, &mut s), 1);
        }
        // Sem cortes, todas aparecem com a mesma semente fixa.
        let mut vistos = [false; 4];
        for _ in 0..2000 {
            vistos[escolher(&logits, 5.0, 0, 1.0, &mut s)] = true;
        }
        assert!(vistos.iter().all(|&v| v));
        let lp = log_probs(&logits);
        let soma: f64 = lp.iter().map(|l| l.exp()).sum();
        assert!((soma - 1.0).abs() < 1e-12);
    }
}
