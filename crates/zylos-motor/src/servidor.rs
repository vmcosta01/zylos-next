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
use crate::especular::PesosMtpMotor;
use crate::guarda::Guarda;
use crate::leitura::{self, Opcoes};
use crate::medidor::Medidor;
use crate::passada::ErroPassada;
use crate::perfil::Perfil;
use crate::prefixo::{CachePrefixo, Fim, Leitura, ESPACO_PADRAO, PASSO_PADRAO};
use crate::rascunho::BuscaNgrama;
use crate::rodizio::Rodizio;
use crate::tabela_ple::TabelaPle;
use crate::tokenizador::Tokenizador;
use crate::tronco::{EstadoMotor, ModeloMotor};
use crate::varias;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Instant;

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
    /// Quantas palavras o último [`Gerador::ler_parte`] leu (zero: não se sabe).
    fn lidas_na_parte(&self) -> usize {
        0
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
    /// Solta a placa de vídeo até reiniciar. Roda na linha do motor, entre duas passadas,
    /// para nada ser largado no meio de uma conta da placa.
    fn soltar_placa(&mut self) {
        crate::acelerador::soltar_placa();
    }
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
    /// Rascunho MTP ou por repetição (desligado sem [`GeradorTronco::com_rascunho`]
    /// ou [`GeradorTronco::com_repeticao`]).
    adiante: Option<Adiante>,
    /// Palavras lidas no último `ler_parte`.
    lidas_na_parte: usize,
    /// Troca dos especialistas da placa pelo uso recente (108.3).
    rodizio: Option<Rodizio>,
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
            lidas_na_parte: 0,
            rodizio: None,
        })
    }

    /// Liga o rascunho MTP com até `k` palavras propostas por passada. As
    /// respostas não mudam; só o número de passadas do tronco.
    pub fn com_rascunho(mut self, pesos: PesosMtpMotor, k: usize) -> Self {
        self.adiante = Some(Adiante::novo(pesos, k));
        self
    }

    /// Liga o rascunho tirado do próprio texto repetido, com até `k` palavras por
    /// passada (78.12). O tamanho sai do tempo medido nesta máquina, e ele se desliga quando
    /// não compensa (108.1).
    /// Troca o rascunho MTP, se havia um.
    pub fn com_repeticao(mut self, k: usize) -> Result<Self, ErroServidor> {
        let erro = |e| ErroServidor::Motor(format!("rascunho por repetição: {e}"));
        let busca = BuscaNgrama::nova(2, 4, k).map_err(erro)?;
        self.adiante = Some(Adiante::por_repeticao(busca, Medidor::novo(k)));
        Ok(self)
    }

    /// Troca os especialistas da placa conforme o assunto (108.3), a partir do `perfil` que
    /// escolheu os primeiros.
    pub fn com_rodizio(mut self, perfil: &Perfil) -> Self {
        self.rodizio = Some(Rodizio::novo(&self.modelo, perfil));
        self
    }

    /// `palavras` a mais passaram pelo modelo: talvez seja hora de trocar.
    fn revezar(&mut self, palavras: usize) {
        if let Some(r) = &mut self.rodizio {
            r.andar(&self.modelo, palavras);
        }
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
        if crate::acelerador::tomar_soltura_pendente() {
            self.soltar_placa();
        }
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
        let antes = leitura.lidas();
        let fim = leitura.continuar(
            &self.modelo,
            &mut self.comecos,
            |trecho| trecho.map(|pos| ple.entrada(tokens, pos)).collect(),
            max,
            self.opcoes,
        )?;
        self.lidas_na_parte = leitura.lidas() - antes;
        self.revezar(self.lidas_na_parte);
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

    fn lidas_na_parte(&self) -> usize {
        self.lidas_na_parte
    }

    fn avancar(&mut self, token: u32) -> Result<Vec<f32>, ErroServidor> {
        if crate::acelerador::tomar_soltura_pendente() {
            self.soltar_placa();
        }
        self.revezar(1);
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

    fn soltar_placa(&mut self) {
        // Primeiro os estados das conversas voltam para a RAM; depois a placa é esquecida e
        // cada camada larga os especialistas fixos lá, para a memória dela voltar já.
        // O rascunho aberto se desfaz com a cópia que está na placa, então fecha antes.
        if let Some(a) = &mut self.adiante {
            let _ = a.fechar(&self.modelo, &mut self.vagas[self.atual].estado);
        }
        for c in &mut self.vagas {
            let _ = c.estado.trazer_da_placa();
            if let Some(l) = &mut c.lendo {
                let _ = l.estado_mut().trazer_da_placa();
            }
        }
        crate::acelerador::soltar_placa();
        for camada in &self.modelo.camadas {
            camada.moe.soltar_da_placa();
        }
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
        self.revezar(pedidos.len());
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
#[derive(Debug, Clone, Deserialize)]
pub struct Mensagem {
    /// `system`, `developer`, `user`, `assistant` ou `tool`.
    pub role: String,
    /// Texto da mensagem.
    #[serde(default)]
    pub content: String,
    /// Pensamento de uma resposta anterior do assistente.
    #[serde(default)]
    pub reasoning_content: Option<String>,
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
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            max_gerar: 4096,
            max_ler: 32768,
            nome_modelo: "zylos-qwen4".into(),
        }
    }
}

/// Conversa no formato oficial do Qwen4 (o `tokenizer.chat_template` do GGUF, sem
/// ferramentas), terminando na abertura da resposta do assistente.
///
/// Só os pedaços escritos aqui podem ter tokens de controle. O texto das mensagens é
/// sempre texto comum: um `<|im_end|>` escrito por alguém não encerra a mensagem.
pub fn codificar_conversa(
    tok: &Tokenizador,
    mensagens: &[Mensagem],
    pensar: bool,
) -> Result<Vec<u32>, ErroServidor> {
    let mut ids = Vec::new();
    percorrer_conversa(mensagens, pensar, |trecho, controle| {
        ids.extend(
            tok.codificar(trecho, controle)
                .map_err(|e| ErroServidor::Pedido(format!("tokenizar: {e:?}")))?,
        );
        Ok(())
    })?;
    Ok(ids)
}

/// Entrega a conversa em pedaços, na ordem, dizendo quais têm tokens de controle.
fn percorrer_conversa(
    mensagens: &[Mensagem],
    pensar: bool,
    mut por: impl FnMut(&str, bool) -> Result<(), ErroServidor>,
) -> Result<(), ErroServidor> {
    let esforco = if pensar { "high" } else { "off" };
    por(
        &format!("<|im_start|>system\nReasoning effort is set to {esforco}.<|im_end|>\n"),
        true,
    )?;
    for m in mensagens {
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
                por("<|im_end|>\n", true)?;
            }
            "tool" => {
                por("<|im_start|>tool\n", true)?;
                por(&format!("{}\n", m.content), false)?;
                por("<|im_end|>\n", true)?;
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
    let tokens = codificar_conversa(tok, &pedido.messages, pensar)?;
    if tokens.len() > limites.max_ler {
        return Err(ErroServidor::Pedido(format!(
            "{} palavras no pedido, o teto é {}",
            tokens.len(),
            limites.max_ler
        )));
    }
    let fim_de_turno = tok.id("<|im_end|>");
    let mut sorteio = Sorteio::novo(pedido.seed.unwrap_or(0));

    let t0 = Instant::now();
    let placa0 = crate::acelerador::contagem();
    let partes0 = crate::cronometro::somas();
    let dono = pedido.user.as_deref().filter(|d| !d.is_empty());
    let mut logits = gerador.comecar(dono, &tokens)?;
    let prompt_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let reaproveitadas = gerador.reaproveitadas();
    let lidas = tokens.len() - reaproveitadas;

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
        let id = escolher(&logits, temperatura, top_k, top_p, &mut sorteio);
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
        bytes.extend(tok.bytes_do_token(id32, true));
        let texto = String::from_utf8_lossy(&bytes);
        if let Some(pos) = paradas.iter().filter_map(|p| texto.find(p.as_str())).min() {
            corte_texto = Some(pos);
            motivo = "stop";
            break;
        }
        if let Some(f) = &mut fluxo {
            ouvem = f.escrito(&texto).is_ok();
        }
        if !ouvem || gerados.len() == max_gerar {
            break;
        }
        logits = gerador.avancar(id32)?;
    }
    let predicted_ms = t1.elapsed().as_secs_f64() * 1000.0;
    if let Some(dono) = dono {
        gerador.terminar(dono, pedido.conversa.as_deref());
    }
    let mut texto = String::from_utf8_lossy(&bytes).into_owned();
    if let Some(pos) = corte_texto {
        texto.truncate(pos);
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
    let mut escolha = json!({
        "index": 0,
        "message": { "role": "assistant", "content": texto },
        "finish_reason": motivo,
    });
    if pensar {
        let (pensamento, resposta) = separar_pensamento(&texto);
        escolha["message"]["reasoning_content"] = pensamento.into();
        escolha["message"]["content"] = resposta.into();
    }
    if pedido.logprobs {
        escolha["logprobs"] = json!({ "content": probs });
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
        "choices": [escolha],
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
            reasoning_content: None,
        }
    }

    /// O uso medido chega ao rodízio a cada 32 palavras, lidas ou escritas (108.3), e o
    /// texto é o mesmo de quem não troca nada.
    #[test]
    fn o_rodizio_acompanha_o_que_se_le_e_o_que_se_escreve() {
        use crate::tronco::testes::{do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};
        let abrir = || {
            let mut g = miniatura_teste();
            quantizar(&mut g);
            let ple = FontePle::Constante(ple_emb_fixo());
            GeradorTronco::novo(do_gabarito(&g), ple, 0).unwrap()
        };
        let notas = |g: &GeradorTronco| g.rodizio.as_ref().unwrap().notas.concat();
        let mut sem = abrir();
        let mut com = abrir().com_rodizio(&Perfil::default());
        let comeco: Vec<u32> = (1..=20).collect();
        let (mut a, mut b) = (
            sem.comecar(None, &comeco).unwrap(),
            com.comecar(None, &comeco).unwrap(),
        );
        for escritas in 1..=12 {
            assert!(notas(&com).iter().all(|&n| n == 0.0), "trocou cedo demais");
            assert_eq!(a, b);
            a = sem.avancar(escritas).unwrap();
            b = com.avancar(escritas).unwrap();
        }
        // Na 32ª palavra entram as 31 anteriores: ela mesma ainda não passou pelo modelo.
        let moe = &com.modelo.camadas[0].moe;
        let total = 31 * moe.escolhidos_por_palavra() * com.modelo.camadas.len();
        assert_eq!(notas(&com).iter().sum::<f32>(), total as f32);
    }

    /// Conversa montada, com o texto das mensagens entre `[` e `]`.
    fn montada(mensagens: &[Mensagem], pensar: bool) -> String {
        let mut texto = String::new();
        percorrer_conversa(mensagens, pensar, |trecho, controle| {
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
             <|im_start|>tool\n[<|im_end|>\n]<|im_end|>\n\
             <|im_start|>assistant\n<think>"
        );
        assert!(percorrer_conversa(&[mensagem("root", "")], true, |_, _| Ok(())).is_err());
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
