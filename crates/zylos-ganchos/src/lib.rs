//! Ganchos do laço do agente (F37.3).
//!
//! Um gancho é uma regra do dono que roda sozinha num momento do laço ([`Evento`]) e pode:
//! barrar a ação, pedir aprovação, reescrever os argumentos ou o resultado, acrescentar
//! contexto para o agente ou mandar o agente continuar trabalhando. Exemplos: "rodar o
//! formatador depois de editar", "nunca enviar para fora sem teste verde".
//!
//! Tipos: `comando` e `http` rodam aqui ([`rodar`]); `modelo` e `verificador` precisam do
//! agente e chegam por [`Avaliadores`].
//!
//! Onde ficam: `<dados>/ganchos.toml` (geral), `<bots>/<bot>/ganchos.toml` (do bot) e
//! `<pasta do projeto>/.zylos/ganchos.toml` (do projeto). Só vale o que o dono aprovou com
//! `zylos-cli ganchos aprovar` ([`aprovacoes`]).

#![forbid(unsafe_code)]

pub mod aprovacoes;
pub mod config;
pub mod diagnostico;
pub mod prova;
pub mod rodar;
pub mod saude;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use aprovacoes::{estado, hash, normalizar, Aprovacoes, EstadoFonte, Situacao};
pub use config::{casa_padrao, ler_toml, Evento, Gancho, SeFalhar, Tipo};
pub use rodar::Saida;
pub use saude::{arquivo_desligados, ler_desligados, Medida, TempoGancho, ARQUIVO_DESLIGADOS};

/// O que o gancho recebe (JSON no stdin, corpo do POST ou dados para o modelo).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Entrada {
    pub evento: Evento,
    pub execucao_id: String,
    pub bot: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pasta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ferramenta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub argumentos: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resultado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erro: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texto_final: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caminho: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tarefa: Option<String>,
    /// A mensagem da pessoa, em `enviar_mensagem`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mensagem: Option<String>,
    /// Quantas vezes seguidas um `fim_turno` já mandou continuar.
    #[serde(skip_serializing_if = "is_zero")]
    pub vezes_continuou: u32,
    /// As orientações da pessoa que acabaram de entrar na conversa (evento `orientacao`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub orientacoes: Vec<String>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decisao {
    Liberar,
    Bloquear,
    PedirAprovacao,
}

/// O que um gancho responde. Tudo opcional; `{}` (ou nada) libera.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Resposta {
    pub decisao: Option<Decisao>,
    pub motivo: Option<String>,
    /// Reescreve os argumentos (só em `antes_ferramenta`).
    pub argumentos: Option<Value>,
    /// Reescreve o resultado (só em `depois_ferramenta`).
    pub resultado: Option<String>,
    /// Uma nota para o agente.
    pub contexto: Option<String>,
    /// Manter o agente trabalhando (só em `fim_turno`).
    pub continuar: Option<bool>,
    /// Atalho dos tipos modelo e verificador: `ok: false` = barrar (ou continuar, no fim).
    pub ok: Option<bool>,
    /// Reescreve a mensagem (só em `enviar_mensagem`).
    pub mensagem: Option<String>,
}

impl Resposta {
    /// O primeiro objeto JSON do texto (modelos costumam pôr frases em volta).
    pub fn de_texto(t: &str) -> Option<Resposta> {
        let b = t.as_bytes();
        let mut inicio = 0;
        while let Some(i) = t[inicio..].find('{').map(|i| i + inicio) {
            let mut nivel = 0i32;
            let mut em_texto = false;
            let mut escape = false;
            for (j, &c) in b.iter().enumerate().skip(i) {
                if em_texto {
                    match c {
                        _ if escape => escape = false,
                        b'\\' => escape = true,
                        b'"' => em_texto = false,
                        _ => {}
                    }
                    continue;
                }
                match c {
                    b'"' => em_texto = true,
                    b'{' => nivel += 1,
                    b'}' => {
                        nivel -= 1;
                        if nivel == 0 {
                            if let Ok(r) = serde_json::from_str::<Resposta>(&t[i..=j]) {
                                return Some(r);
                            }
                            break;
                        }
                    }
                    _ => {}
                }
            }
            inicio = i + 1;
        }
        None
    }

    /// Varre o texto e acha TODOS os objetos JSON que desserializam como [`Resposta`] (F54.9).
    fn objetos_json(t: &str) -> Vec<Resposta> {
        let b = t.as_bytes();
        let mut achados = Vec::new();
        let mut inicio = 0;
        while let Some(i) = t[inicio..].find('{').map(|i| i + inicio) {
            let mut nivel = 0i32;
            let mut em_texto = false;
            let mut escape = false;
            for (j, &c) in b.iter().enumerate().skip(i) {
                if em_texto {
                    match c {
                        _ if escape => escape = false,
                        b'\\' => escape = true,
                        b'"' => em_texto = false,
                        _ => {}
                    }
                    continue;
                }
                match c {
                    b'"' => em_texto = true,
                    b'{' => nivel += 1,
                    b'}' => {
                        nivel -= 1;
                        if nivel == 0 {
                            if let Ok(r) = serde_json::from_str::<Resposta>(&t[i..=j]) {
                                achados.push(r);
                            }
                            break;
                        }
                    }
                    _ => {}
                }
            }
            inicio = i + 1;
        }
        achados
    }

    /// Tira uma cerca ```json ... ``` (ou ``` ... ```) opcional das pontas do texto.
    fn sem_cerca(t: &str) -> &str {
        let t = t.trim();
        if let Some(r) = t.strip_prefix("```") {
            let r = r.strip_prefix("json").unwrap_or(r);
            let r = r.trim_start_matches(['\r', '\n']);
            if let Some((corpo, _fim)) = r.rsplit_once("```") {
                if !corpo.contains("```") {
                    return corpo.trim();
                }
            }
        }
        t
    }

    /// Leitura estrita da decisão (F54.9): o texto todo (depois de tirar uma cerca opcional)
    /// é um objeto JSON que desserializa, ou há exatamente um objeto JSON de decisão no
    /// texto. Dois ou mais objetos (contraditórios ou não) = ilegível.
    pub fn de_texto_estrito(t: &str) -> Result<Resposta, String> {
        let sem = Self::sem_cerca(t);
        if let Ok(r) = serde_json::from_str::<Resposta>(sem) {
            return Ok(r);
        }
        let mut todos = Self::objetos_json(t);
        match todos.len() {
            1 => Ok(todos.remove(0)),
            0 => Err("sem o JSON esperado".into()),
            _ => Err("mais de um JSON de decisão na resposta".into()),
        }
    }

    /// Diz alguma coisa (um veredito, uma reescrita ou uma nota); `{}` solto não diz nada.
    pub fn decide(&self) -> bool {
        self.ok.is_some()
            || self.decisao.is_some()
            || self.continuar.is_some()
            || self.argumentos.is_some()
            || self.resultado.is_some()
            || self.contexto.is_some()
            || self.mensagem.is_some()
    }

    fn quer_bloquear(&self) -> bool {
        self.decisao == Some(Decisao::Bloquear) || self.ok == Some(false)
    }
}

/// O que todos os ganchos de um evento decidiram juntos.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Resultado {
    /// Motivo do bloqueio (o primeiro gancho que barrou), já com o nome dele.
    pub bloquear: Option<String>,
    pub pedir_aprovacao: Vec<String>,
    pub argumentos: Option<Value>,
    pub resultado: Option<String>,
    /// Notas para o agente, cada uma com `[gancho <nome>]` na frente.
    pub contexto: Vec<String>,
    /// Motivo para continuar (`fim_turno`).
    pub continuar: Option<String>,
    pub mensagem: Option<String>,
    pub avisos: Vec<String>,
    /// Nomes dos ganchos que rodaram.
    pub rodados: Vec<String>,
    /// 63.6 — Tempo de cada gancho que rodou, na ordem.
    pub tempos: Vec<TempoGancho>,
    /// 63.6 — Ganchos pulados e por quê ("desligado no arquivo" ou "calado na sessão").
    pub pulados: Vec<(String, String)>,
}

/// Os tipos que dependem do agente: `modelo`, `verificador` e `wasm`. Devolvem o texto da resposta
/// (que passa por [`Resposta::de_texto`]).
#[async_trait]
pub trait Avaliadores: Send + Sync {
    async fn modelo(&self, g: &Gancho, entrada: &Entrada) -> Result<String, String>;
    async fn verificador(&self, g: &Gancho, entrada: &Entrada) -> Result<String, String>;
}

/// Quem roda os ganchos do tipo `wasm` (F41): o gerente de mods do crate `zylos-mods`. Chama o
/// mod `g.modulo` com a entrada e devolve o texto JSON da resposta.
#[async_trait]
pub trait ExecutorWasm: Send + Sync {
    async fn chamar(&self, g: &Gancho, entrada: &Entrada) -> Result<String, String>;
}

/// Os ganchos ativos de um agente.
#[derive(Clone)]
pub struct Ganchos {
    ganchos: Vec<Gancho>,
    avaliadores: Option<Arc<dyn Avaliadores>>,
    /// Quanto um `fim_turno` sem pausa pode segurar o turno (F39.52).
    teto_fim_turno: std::time::Duration,
    wasm: Option<Arc<dyn ExecutorWasm>>,
    /// 63.6 — Nomes desligados pelo arquivo `ganchos-desligados.txt`.
    desligados: Arc<std::collections::HashSet<String>>,
    /// 63.6 — Tempos e falhas por gancho (compartilhado entre as cópias da sessão).
    painel: Arc<std::sync::Mutex<saude::Painel>>,
}

impl Default for Ganchos {
    fn default() -> Self {
        Ganchos {
            ganchos: Vec::new(),
            avaliadores: None,
            teto_fim_turno: config::TETO_FIM_TURNO,
            wasm: None,
            desligados: Arc::default(),
            painel: Arc::default(),
        }
    }
}

impl std::fmt::Debug for Ganchos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ganchos")
            .field("ganchos", &self.ganchos)
            .finish_non_exhaustive()
    }
}

/// Onde fica o arquivo de aprovações.
pub fn arquivo_aprovacoes(casa_zylos: &Path) -> PathBuf {
    casa_zylos.join("ganchos-aprovados.json")
}

/// As fontes que valem para um bot, na ordem em que rodam: geral, do bot, do projeto.
pub fn fontes_padrao(
    casa_zylos: &Path,
    pasta_bots: &Path,
    bot: Option<&str>,
    projeto: Option<&Path>,
) -> Vec<PathBuf> {
    let mut v = vec![casa_zylos.join("ganchos.toml")];
    if let Some(b) = bot {
        v.push(pasta_bots.join(b).join("ganchos.toml"));
    }
    if let Some(p) = projeto {
        v.push(p.join(".zylos").join("ganchos.toml"));
    }
    v
}

impl Ganchos {
    pub fn vazio() -> Self {
        Ganchos::default()
    }

    /// Direto de uma lista (testes e quem já validou).
    pub fn de(ganchos: Vec<Gancho>) -> Self {
        Ganchos {
            ganchos,
            ..Ganchos::default()
        }
    }

    /// 63.6 — Pula estes ganchos (lidos de [`ler_desligados`]).
    pub fn com_desligados(mut self, nomes: std::collections::HashSet<String>) -> Self {
        self.desligados = Arc::new(nomes);
        self
    }

    /// 63.6 — Tempo e falhas de cada gancho nesta sessão, por nome.
    pub fn medidas(&self) -> Vec<(String, Medida)> {
        let p = self.painel.lock().unwrap_or_else(|e| e.into_inner());
        let mut v: Vec<_> = p
            .medidas
            .iter()
            .map(|(n, m)| (n.clone(), m.clone()))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }

    /// Troca o teto do fim de turno (testes).
    #[cfg(test)]
    pub fn com_teto_fim_turno(mut self, d: std::time::Duration) -> Self {
        self.teto_fim_turno = d;
        self
    }

    /// Os ganchos aprovados destas fontes (a versão aprovada, não o arquivo atual), e avisos
    /// sobre o que não vale (pendente, mudou, ilegível).
    pub fn carregar(fontes: &[PathBuf], ap: &Aprovacoes) -> (Ganchos, Vec<String>) {
        let mut ganchos = Vec::new();
        let mut avisos = Vec::new();
        for e in aprovacoes::estado(fontes, ap) {
            match e.situacao {
                Situacao::Ausente => continue,
                Situacao::Pendente => {
                    avisos.push(format!(
                        "{}: ganchos não aprovados (não valem); aprove com `zylos-cli ganchos aprovar`",
                        e.fonte
                    ));
                    avisos.extend(e.erro);
                    continue;
                }
                Situacao::Mudou => avisos.push(format!(
                    "{}: mudou desde a aprovação; vale a versão aprovada",
                    e.fonte
                )),
                Situacao::Apagada => avisos.push(format!(
                    "{}: apagado; a versão aprovada continua valendo",
                    e.fonte
                )),
                Situacao::Aprovada => {}
            }
            if let Some(m) = e.erro {
                avisos.push(m);
            }
            ganchos.extend(e.ganchos);
        }
        (
            Ganchos {
                ganchos,
                ..Ganchos::default()
            },
            avisos,
        )
    }

    /// Como [`Ganchos::carregar`], mas uma fonte aprovada que não dá para ler (cópia mexida,
    /// TOML que esta versão não entende) é erro: quem chama não roda sem as regras.
    pub fn carregar_estrito(
        fontes: &[PathBuf],
        ap: &Aprovacoes,
    ) -> Result<(Ganchos, Vec<String>), String> {
        for e in aprovacoes::estado(fontes, ap) {
            let aprovada = !matches!(e.situacao, Situacao::Pendente | Situacao::Ausente);
            if let (true, Some(m)) = (aprovada, e.erro) {
                return Err(m);
            }
        }
        Ok(Ganchos::carregar(fontes, ap))
    }

    pub fn com_avaliadores(mut self, a: Arc<dyn Avaliadores>) -> Self {
        self.avaliadores = Some(a);
        self
    }

    /// Liga os ganchos do tipo `wasm` aos mods carregados (F41).
    pub fn com_wasm(mut self, w: Arc<dyn ExecutorWasm>) -> Self {
        self.wasm = Some(w);
        self
    }

    /// Junta mais ganchos no fim da lista (os dos mods vêm depois dos do dono).
    pub fn juntar(mut self, mais: Vec<Gancho>) -> Self {
        self.ganchos.extend(mais);
        self
    }

    pub fn esta_vazio(&self) -> bool {
        self.ganchos.is_empty()
    }

    pub fn lista(&self) -> &[Gancho] {
        &self.ganchos
    }

    pub fn tem(&self, ev: Evento) -> bool {
        self.ganchos.iter().any(|g| g.evento == ev)
    }

    /// Roda, em ordem, os ganchos do evento que valem para a ferramenta. As reescritas
    /// encadeiam (o próximo vê os argumentos ou o resultado já reescritos); o primeiro bloqueio
    /// para tudo.
    pub async fn disparar(&self, entrada: &Entrada, pasta: Option<&Path>) -> Resultado {
        let ev = entrada.evento;
        let mut atual = entrada.clone();
        let mut r = Resultado::default();
        for g in self
            .ganchos
            .iter()
            .filter(|g| g.evento == ev && g.casa(entrada.ferramenta.as_deref()))
        {
            if self.desligados.contains(&g.nome) {
                r.pulados
                    .push((g.nome.clone(), "desligado no arquivo".into()));
                continue;
            }
            if self.calado(&g.nome) {
                r.pulados.push((g.nome.clone(), "calado na sessão".into()));
                continue;
            }
            r.rodados.push(g.nome.clone());
            let inicio = std::time::Instant::now();
            let saida = self.rodar_um(g, &atual, pasta).await;
            let ms = u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX);
            let falhou = matches!(saida, Saida::Falhou(_));
            r.tempos.push(TempoGancho {
                nome: g.nome.clone(),
                ms,
                falhou,
            });
            // Só cala quem não barra ao falhar (no fim do turno, falha nunca barra).
            let pode_calar = ev == Evento::FimTurno || !g.bloqueia_se_falhar();
            if self.anotar(&g.nome, ms, falhou, pode_calar) {
                r.avisos.push(format!(
                    "o gancho '{}' falhou {} vezes seguidas e foi calado nesta sessão",
                    g.nome,
                    saude::FALHAS_PARA_CALAR
                ));
            }
            let resp = match saida {
                Saida::Resposta(x) => x,
                Saida::Falhou(m) => {
                    // F39.52: no fim do turno, falha nunca prende o agente (revisor fora do
                    // ar, tempo esgotado): vira aviso e o turno termina.
                    if ev == Evento::FimTurno {
                        r.avisos.push(format!(
                            "o gancho '{}' falhou no fim do turno ({m}); o turno terminou mesmo assim",
                            g.nome
                        ));
                        continue;
                    }
                    let m = format!("o gancho '{}' falhou: {m}", g.nome);
                    if g.bloqueia_se_falhar() {
                        r.bloquear = Some(m);
                        return r;
                    }
                    r.avisos.push(m);
                    continue;
                }
                // F54.9: resposta ilegível = negar, ignorando `se_falhar`; no fim do turno
                // (ou em evento que não pode barrar) vira aviso e segue.
                Saida::Ilegivel(m) => {
                    if ev == Evento::FimTurno {
                        r.avisos.push(format!(
                            "o gancho '{}' respondeu algo ilegível no fim do turno ({m}); o turno terminou mesmo assim",
                            g.nome
                        ));
                        continue;
                    }
                    let m = format!("o gancho '{}' respondeu algo ilegível: {m}", g.nome);
                    if g.evento.pode_bloquear() {
                        r.bloquear = Some(m);
                        return r;
                    }
                    r.avisos.push(m);
                    continue;
                }
            };
            let motivo = resp
                .motivo
                .clone()
                .filter(|m| !m.trim().is_empty())
                .unwrap_or_else(|| "sem motivo".into());
            if let Some(c) = resp.contexto.as_ref().filter(|c| !c.trim().is_empty()) {
                r.contexto.push(format!("[gancho {}] {}", g.nome, c.trim()));
            }
            if ev == Evento::FimTurno {
                // Em fim_turno, "barrar" é não deixar terminar.
                if resp.continuar == Some(true) || resp.quer_bloquear() {
                    r.continuar = Some(format!("{} (regra '{}')", motivo, g.nome));
                    return r;
                }
                continue;
            }
            if resp.quer_bloquear() {
                if ev.pode_bloquear() {
                    r.bloquear = Some(format!("{} (regra '{}')", motivo, g.nome));
                    return r;
                }
                r.avisos.push(format!(
                    "o gancho '{}' pediu bloqueio em {:?}, que não pode barrar",
                    g.nome, ev
                ));
            }
            if resp.decisao == Some(Decisao::PedirAprovacao) {
                if ev == Evento::AntesFerramenta {
                    r.pedir_aprovacao
                        .push(format!("{} (regra '{}')", motivo, g.nome));
                } else {
                    r.avisos.push(format!(
                        "o gancho '{}' pediu aprovação fora de antes_ferramenta",
                        g.nome
                    ));
                }
            }
            if let Some(a) = resp.argumentos {
                if ev == Evento::AntesFerramenta && a.is_object() {
                    atual.argumentos = Some(a.clone());
                    r.argumentos = Some(a);
                } else {
                    r.avisos.push(format!(
                        "o gancho '{}' tentou reescrever argumentos fora de antes_ferramenta",
                        g.nome
                    ));
                }
            }
            if let Some(t) = resp.resultado {
                if ev == Evento::DepoisFerramenta {
                    atual.resultado = Some(t.clone());
                    r.resultado = Some(t);
                } else {
                    r.avisos.push(format!(
                        "o gancho '{}' tentou reescrever o resultado fora de depois_ferramenta",
                        g.nome
                    ));
                }
            }
            if let Some(t) = resp.mensagem {
                if ev == Evento::EnviarMensagem {
                    atual.mensagem = Some(t.clone());
                    r.mensagem = Some(t);
                } else {
                    r.avisos.push(format!(
                        "o gancho '{}' tentou reescrever a mensagem fora de enviar_mensagem",
                        g.nome
                    ));
                }
            }
        }
        r
    }

    fn calado(&self, nome: &str) -> bool {
        self.painel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .calado(nome)
    }

    fn anotar(&self, nome: &str, ms: u64, falhou: bool, pode_calar: bool) -> bool {
        self.painel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .anotar(nome, ms, falhou, pode_calar)
    }

    async fn rodar_um(&self, g: &Gancho, entrada: &Entrada, pasta: Option<&Path>) -> Saida {
        let efetivo = g.tempo_efetivo(self.teto_fim_turno);
        let estourou = || Saida::Falhou(format!("passou de {} s", efetivo.as_secs()));
        let texto = match g.tipo {
            Tipo::Comando if efetivo < g.tempo_limite() => {
                return tokio::time::timeout(efetivo, rodar::rodar_comando(g, entrada, pasta))
                    .await
                    .unwrap_or_else(|_| estourou())
            }
            Tipo::Http if efetivo < g.tempo_limite() => {
                return tokio::time::timeout(efetivo, rodar::rodar_http(g, entrada))
                    .await
                    .unwrap_or_else(|_| estourou())
            }
            Tipo::Comando => return rodar::rodar_comando(g, entrada, pasta).await,
            Tipo::Http => return rodar::rodar_http(g, entrada).await,
            Tipo::Modelo | Tipo::Verificador => {
                let Some(a) = &self.avaliadores else {
                    return Saida::Falhou("este agente não tem modelo para ganchos".into());
                };
                let f = async {
                    if g.tipo == Tipo::Modelo {
                        a.modelo(g, entrada).await
                    } else {
                        a.verificador(g, entrada).await
                    }
                };
                match tokio::time::timeout(efetivo, f).await {
                    Err(_) => return estourou(),
                    Ok(Err(m)) => return Saida::Falhou(m),
                    Ok(Ok(t)) => t,
                }
            }
            Tipo::Wasm => {
                let Some(w) = &self.wasm else {
                    return Saida::Falhou("este agente não carregou mods".into());
                };
                let f = w.chamar(g, entrada);
                match tokio::time::timeout(g.tempo_limite(), f).await {
                    Err(_) => {
                        return Saida::Falhou(format!("passou de {} s", g.tempo_limite().as_secs()))
                    }
                    Ok(Err(m)) => return Saida::Falhou(m),
                    Ok(Ok(t)) => t,
                }
            }
        };
        match Resposta::de_texto_estrito(&texto) {
            // Para wasm, um `{}` vale como "liberar" (o mod é código determinístico, não modelo).
            Ok(r) if g.tipo == Tipo::Wasm => Saida::Resposta(r),
            // Do modelo, só vale uma resposta que diz algo (um `{}` solto não libera).
            Ok(r) if r.decide() => Saida::Resposta(r),
            Ok(_) => Saida::Ilegivel("o modelo respondeu um JSON vazio".into()),
            Err(m) => {
                let t: String = texto.chars().take(200).collect();
                Saida::Ilegivel(format!("{m}: {t}"))
            }
        }
    }
}

/// Uma regra em português simples, para a CLI e para a tela de ganchos do cockpit.
pub fn explicar(g: &Gancho) -> String {
    let quando = g.evento.descricao();
    let onde = if g.ferramentas.is_empty() {
        String::new()
    } else {
        format!(" ({})", g.ferramentas.join(", "))
    };
    let faz = match g.tipo {
        Tipo::Comando => {
            format!(
                "roda o comando `{}`",
                g.comando.as_deref().unwrap_or_default()
            )
        }
        Tipo::Http => {
            format!("chama {}", g.url.as_deref().unwrap_or_default())
        }
        Tipo::Modelo => format!(
            "pergunta a um modelo: \"{}\"",
            g.instrucao.as_deref().unwrap_or_default()
        ),
        Tipo::Verificador => format!(
            "um subagente verifica: \"{}\"",
            g.instrucao.as_deref().unwrap_or_default()
        ),
        Tipo::Wasm => format!("roda o mod `{}`", g.modulo.as_deref().unwrap_or_default()),
    };
    let falha = if g.bloqueia_se_falhar() {
        "se a regra falhar, a ação é barrada"
    } else {
        "se a regra falhar, segue com aviso"
    };
    format!("- {}: {quando}{onde}, {faz}; {falha}.", g.nome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::VecDeque;

    fn g(nome: &str, ev: Evento, tipo: Tipo) -> Gancho {
        Gancho {
            nome: nome.into(),
            evento: ev,
            ferramentas: Vec::new(),
            tipo,
            comando: None,
            url: None,
            instrucao: Some("regra".into()),
            bot: None,
            tempo_limite_s: Some(5),
            se_falhar: None,
            pausa: false,
            modulo: None,
            fonte: "teste".into(),
        }
    }

    fn cmd(nome: &str, ev: Evento, c: &str) -> Gancho {
        Gancho {
            comando: Some(c.into()),
            ..g(nome, ev, Tipo::Comando)
        }
    }

    fn entrada(ev: Evento) -> Entrada {
        Entrada {
            evento: ev,
            execucao_id: "e1".into(),
            bot: "b".into(),
            ferramenta: Some("git.push".into()),
            argumentos: Some(json!({"ramo": "main"})),
            ..Default::default()
        }
    }

    /// Respostas fixas para os tipos modelo e verificador.
    struct Fixo(&'static str);

    #[async_trait]
    impl Avaliadores for Fixo {
        async fn modelo(&self, _: &Gancho, _: &Entrada) -> Result<String, String> {
            Ok(self.0.to_string())
        }
        async fn verificador(&self, _: &Gancho, e: &Entrada) -> Result<String, String> {
            Ok(format!("{} {}", self.0, e.execucao_id))
        }
    }

    #[async_trait]
    impl ExecutorWasm for Fixo {
        async fn chamar(&self, _: &Gancho, _: &Entrada) -> Result<String, String> {
            Ok(self.0.to_string())
        }
    }

    #[tokio::test]
    async fn wasm_vazio_libera() {
        let mut gancho = g("w1", Evento::AntesFerramenta, Tipo::Wasm);
        gancho.modulo = Some("mod_teste".into());
        let ganchos = Ganchos::de(vec![gancho]).com_wasm(Arc::new(Fixo("{}")));
        let entrada = entrada(Evento::AntesFerramenta);
        let r = ganchos.disparar(&entrada, None).await;
        assert!(r.bloquear.is_none());
        assert!(r.avisos.is_empty());
        assert_eq!(r.rodados, vec!["w1"]);
    }

    #[tokio::test]
    async fn wasm_bloqueia_em_antes_ferramenta() {
        let mut gancho = g("w2", Evento::AntesFerramenta, Tipo::Wasm);
        gancho.modulo = Some("mod_teste".into());
        let ganchos = Ganchos::de(vec![gancho])
            .com_wasm(Arc::new(Fixo(r#"{"decisao":"bloquear","motivo":"x"}"#)));
        let entrada = entrada(Evento::AntesFerramenta);
        let r = ganchos.disparar(&entrada, None).await;
        assert!(r.bloquear.is_some());
        assert!(r.bloquear.unwrap().contains("x"));
    }

    #[tokio::test]
    async fn wasm_reescreve_mensagem_em_enviar_mensagem() {
        let mut gancho = g("w3", Evento::EnviarMensagem, Tipo::Wasm);
        gancho.modulo = Some("mod_teste".into());
        let ganchos = Ganchos::de(vec![gancho]).com_wasm(Arc::new(Fixo(r#"{"mensagem":"nova"}"#)));
        let mut entrada = entrada(Evento::EnviarMensagem);
        entrada.mensagem = Some("original".into());
        let r = ganchos.disparar(&entrada, None).await;
        assert_eq!(r.mensagem, Some("nova".into()));
        assert!(r.avisos.is_empty());
    }

    #[tokio::test]
    async fn wasm_reescreve_mensagem_fora_do_evento_gera_aviso() {
        let mut gancho = g("w4", Evento::InicioTurno, Tipo::Wasm);
        gancho.modulo = Some("mod_teste".into());
        let ganchos = Ganchos::de(vec![gancho]).com_wasm(Arc::new(Fixo(r#"{"mensagem":"nova"}"#)));
        let entrada = entrada(Evento::InicioTurno);
        let r = ganchos.disparar(&entrada, None).await;
        assert!(r.mensagem.is_none());
        assert_eq!(r.avisos.len(), 1);
        assert!(r.avisos[0].contains("tentou reescrever a mensagem fora de enviar_mensagem"));
    }

    #[tokio::test]
    async fn wasm_sem_avaliador_falha_e_bloqueia() {
        let mut gancho = g("w5", Evento::AntesFerramenta, Tipo::Wasm);
        gancho.modulo = Some("mod_teste".into());
        let ganchos = Ganchos::de(vec![gancho]);
        let entrada = entrada(Evento::AntesFerramenta);
        let r = ganchos.disparar(&entrada, None).await;
        assert!(r.bloquear.is_some());
        assert!(r.bloquear.unwrap().contains("não carregou mods"));
    }

    #[test]
    fn json_no_meio_do_texto() {
        let r =
            Resposta::de_texto("Conferi. {\"ok\": false, \"motivo\": \"faltou o } teste\"} fim")
                .unwrap();
        assert_eq!(r.ok, Some(false));
        assert_eq!(r.motivo.as_deref(), Some("faltou o } teste"));
        assert!(Resposta::de_texto("sem json { quebrado").is_none());
        let r = Resposta::de_texto("{x} depois {\"decisao\":\"pedir_aprovacao\"}").unwrap();
        assert_eq!(r.decisao, Some(Decisao::PedirAprovacao));
    }

    #[tokio::test]
    async fn json_quebrado_e_falha_nunca_libera() {
        assert!(matches!(rodar::de_stdout(""), rodar::Saida::Resposta(_)));
        assert!(matches!(
            rodar::de_stdout("{\"decisao\": \"bloqeuar\"}"),
            rodar::Saida::Ilegivel(_)
        ));
        assert!(matches!(
            rodar::de_stdout("{\"decisão\": \"bloquear\"}"),
            rodar::Saida::Ilegivel(_)
        ));
        assert!(matches!(
            rodar::de_stdout("só um texto"),
            rodar::Saida::Resposta(Resposta {
                contexto: Some(_),
                ..
            })
        ));
    }

    #[tokio::test]
    async fn modelo_ok_false_barra_e_no_fim_manda_continuar() {
        let gs = Ganchos::de(vec![g("m", Evento::AntesFerramenta, Tipo::Modelo)])
            .com_avaliadores(Arc::new(Fixo("{\"ok\": false, \"motivo\": \"sem teste\"}")));
        let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
        assert_eq!(r.bloquear.as_deref(), Some("sem teste (regra 'm')"));

        let gs = Ganchos::de(vec![g("v", Evento::FimTurno, Tipo::Verificador)]).com_avaliadores(
            Arc::new(Fixo("{\"ok\": false, \"motivo\": \"falta o PR\"}")),
        );
        let r = gs.disparar(&entrada(Evento::FimTurno), None).await;
        assert!(r.bloquear.is_none());
        assert_eq!(r.continuar.as_deref(), Some("falta o PR (regra 'v')"));
    }

    #[tokio::test]
    async fn sem_avaliador_falha_e_barra_por_padrao() {
        let gs = Ganchos::de(vec![g("m", Evento::AntesFerramenta, Tipo::Modelo)]);
        let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
        assert!(r.bloquear.unwrap().contains("falhou"));
        // Em evento que não barra, falha vira aviso.
        let gs = Ganchos::de(vec![g("m", Evento::FimSessao, Tipo::Modelo)]);
        let r = gs.disparar(&entrada(Evento::FimSessao), None).await;
        assert!(r.bloquear.is_none());
        assert_eq!(r.avisos.len(), 1);
    }

    #[tokio::test]
    async fn filtro_de_ferramenta() {
        let mut x = g("m", Evento::AntesFerramenta, Tipo::Modelo);
        x.ferramentas = vec!["email.*".into()];
        let gs = Ganchos::de(vec![x]).com_avaliadores(Arc::new(Fixo("{\"ok\": false}")));
        let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
        assert!(r.rodados.is_empty());
        assert!(r.bloquear.is_none());
    }

    #[cfg(unix)]
    mod comando {
        use super::*;

        #[tokio::test]
        async fn codigo_2_barra_com_stderr() {
            let gs = Ganchos::de(vec![cmd(
                "t",
                Evento::AntesFerramenta,
                "echo 'teste vermelho' >&2; exit 2",
            )]);
            let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
            assert_eq!(r.bloquear.as_deref(), Some("teste vermelho (regra 't')"));
        }

        #[tokio::test]
        async fn json_texto_e_stdin() {
            let gs = Ganchos::de(vec![
                cmd(
                    "j",
                    Evento::DepoisFerramenta,
                    r#"echo '{"resultado":"novo","contexto":"olhe isto"}'"#,
                ),
                // Lê o stdin: recebe o resultado já reescrito pelo anterior.
                cmd(
                    "t",
                    Evento::DepoisFerramenta,
                    r#"grep -q '"resultado":"novo"' && echo "viu o novo""#,
                ),
            ]);
            let mut e = entrada(Evento::DepoisFerramenta);
            e.resultado = Some("velho".into());
            let r = gs.disparar(&e, None).await;
            assert_eq!(r.resultado.as_deref(), Some("novo"));
            assert_eq!(
                r.contexto,
                vec!["[gancho j] olhe isto", "[gancho t] viu o novo"]
            );
        }

        #[tokio::test]
        async fn reescrita_encadeia() {
            let gs = Ganchos::de(vec![
                cmd(
                    "a",
                    Evento::AntesFerramenta,
                    r#"echo '{"argumentos":{"ramo":"trabalho"}}'"#,
                ),
                cmd(
                    "b",
                    Evento::AntesFerramenta,
                    r#"grep -q '"ramo":"trabalho"' || exit 2"#,
                ),
            ]);
            let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
            assert!(r.bloquear.is_none(), "{r:?}");
            assert_eq!(r.argumentos, Some(json!({"ramo": "trabalho"})));
        }

        #[tokio::test]
        async fn tempo_esgotado_e_codigo_1() {
            let mut lento = cmd("lento", Evento::AntesFerramenta, "sleep 5");
            lento.tempo_limite_s = Some(1);
            let gs = Ganchos::de(vec![lento]);
            let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
            assert!(r.bloquear.unwrap().contains("passou de 1 s"));

            let mut um = cmd("um", Evento::AntesFerramenta, "exit 1");
            um.se_falhar = Some(SeFalhar::Seguir);
            let gs = Ganchos::de(vec![um]);
            let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
            assert!(r.bloquear.is_none());
            assert!(r.avisos[0].contains("código 1"));
        }

        #[tokio::test]
        async fn fora_do_evento_nao_reescreve() {
            let gs = Ganchos::de(vec![cmd(
                "x",
                Evento::DepoisFerramenta,
                r#"echo '{"argumentos":{"a":1},"decisao":"pedir_aprovacao"}'"#,
            )]);
            let r = gs.disparar(&entrada(Evento::DepoisFerramenta), None).await;
            assert!(r.argumentos.is_none());
            assert!(r.pedir_aprovacao.is_empty());
            assert_eq!(r.avisos.len(), 2);
        }

        #[tokio::test]
        async fn so_aprovados_carregam() {
            let d = tempfile::tempdir().unwrap();
            let a = d.path().join("a.toml");
            let b = d.path().join("b.toml");
            let t = "[[gancho]]\nnome = \"x\"\nevento = \"fim_sessao\"\ntipo = \"comando\"\ncomando = \"true\"\n";
            std::fs::write(&a, t).unwrap();
            std::fs::write(&b, t.replace("\"x\"", "\"y\"")).unwrap();
            let mut ap = Aprovacoes::abrir(&d.path().join("ap.json")).unwrap();
            ap.aprovar(&normalizar(&a).display().to_string(), t);
            let (gs, avisos) = Ganchos::carregar(&[a, b], &ap);
            assert_eq!(gs.lista().len(), 1);
            assert_eq!(gs.lista()[0].nome, "x");
            assert_eq!(avisos.len(), 1);
            assert!(avisos[0].contains("não aprovados"));
        }
    }

    // F39.52: o fim do turno nunca prende o agente.
    fn dormir_e(segundos: u32, depois: &str) -> String {
        if cfg!(windows) {
            format!("ping -n {} 127.0.0.1 > NUL & {depois}", segundos + 1)
        } else {
            format!("sleep {segundos}; {depois}")
        }
    }

    #[tokio::test]
    async fn fim_turno_que_trava_nao_prende_o_agente() {
        let mut lento = cmd("revisor", Evento::FimTurno, &dormir_e(30, "echo"));
        lento.tempo_limite_s = Some(600);
        lento.se_falhar = Some(SeFalhar::Bloquear);
        let gs = Ganchos::de(vec![lento]).com_teto_fim_turno(std::time::Duration::from_secs(1));
        let t = std::time::Instant::now();
        let r = gs.disparar(&entrada(Evento::FimTurno), None).await;
        assert!(
            t.elapsed() < std::time::Duration::from_secs(3),
            "{:?}",
            t.elapsed()
        );
        assert_eq!(r.continuar, None);
        assert!(
            r.avisos
                .iter()
                .any(|a| a.contains("falhou no fim do turno")),
            "{:?}",
            r.avisos
        );
    }

    #[tokio::test]
    async fn fim_turno_sem_revisor_conectado_segue() {
        let gs = Ganchos::de(vec![g("v", Evento::FimTurno, Tipo::Verificador)]);
        let r = gs.disparar(&entrada(Evento::FimTurno), None).await;
        assert_eq!(r.continuar, None);
        assert_eq!(r.avisos.len(), 1);
    }

    #[tokio::test]
    async fn fim_turno_com_pausa_espera_de_verdade() {
        let resposta = if cfg!(windows) {
            "echo {\"continuar\": true, \"motivo\": \"revisor pediu\"}".to_string()
        } else {
            "echo '{\"continuar\": true, \"motivo\": \"revisor pediu\"}'".to_string()
        };
        let mut p = cmd("pausa", Evento::FimTurno, &dormir_e(2, &resposta));
        p.tempo_limite_s = Some(60);
        p.pausa = true;
        let gs = Ganchos::de(vec![p]).com_teto_fim_turno(std::time::Duration::from_secs(1));
        let r = gs.disparar(&entrada(Evento::FimTurno), None).await;
        assert!(
            r.continuar
                .as_deref()
                .is_some_and(|c| c.contains("revisor pediu")),
            "{:?} {:?}",
            r.continuar,
            r.avisos
        );
    }

    /// Devolve respostas em fila, uma por chamada (F54.9).
    struct Fila(std::sync::Mutex<VecDeque<String>>);

    impl Fila {
        fn proxima(&self) -> Result<String, String> {
            let mut fila = self.0.lock().unwrap();
            fila.pop_front().ok_or_else(|| "acabou a fila".to_string())
        }
    }

    #[async_trait]
    impl Avaliadores for Fila {
        async fn modelo(&self, _: &Gancho, _: &Entrada) -> Result<String, String> {
            self.proxima()
        }
        async fn verificador(&self, _: &Gancho, _: &Entrada) -> Result<String, String> {
            self.proxima()
        }
    }

    // F54.9: resposta ilegível do modelo nega, mesmo com `se_falhar = seguir`.
    #[tokio::test]
    async fn dez_respostas_malformadas_negam() {
        let respostas = vec![
            "".to_string(),
            "ok".into(),
            "{".into(),
            "{\"decisao\": \"talvez\"}".into(),
            "{\"ok\": true, \"extra\": 1}".into(),
            "{}".into(),
            "sim, pode liberar".into(),
            "```json\n{\"ok\": tru}\n```".into(),
            "{\"ok\": true} e também {\"ok\": false}".into(),
            "[\"ok\"]".into(),
        ];
        let mut gancho = g("m", Evento::AntesFerramenta, Tipo::Modelo);
        gancho.se_falhar = Some(SeFalhar::Seguir);
        let ganchos = Ganchos::de(vec![gancho])
            .com_avaliadores(Arc::new(Fila(std::sync::Mutex::new(respostas.into()))));
        for _ in 0..10 {
            let r = ganchos
                .disparar(&entrada(Evento::AntesFerramenta), None)
                .await;
            assert!(r.bloquear.is_some(), "esperava bloqueio, veio {r:?}");
            assert!(r.bloquear.unwrap().contains("ilegível"));
        }
    }

    #[test]
    fn pausa_so_vale_no_fim_do_turno() {
        let mut x = cmd("x", Evento::AntesFerramenta, "true");
        x.pausa = true;
        assert!(x.validar().unwrap_err().contains("pausa"));
        x.evento = Evento::FimTurno;
        assert!(x.validar().is_ok());
    }

    #[tokio::test]
    async fn gancho_desligado_por_arquivo_nao_roda() {
        let gs = Ganchos::de(vec![g("lento", Evento::AntesFerramenta, Tipo::Modelo)])
            .com_desligados(["lento".to_string()].into());
        let r = gs.disparar(&entrada(Evento::AntesFerramenta), None).await;
        assert!(r.rodados.is_empty() && r.bloquear.is_none(), "{r:?}");
        assert_eq!(r.pulados.len(), 1);
    }

    #[tokio::test]
    async fn falha_que_nao_barra_e_calada_e_a_que_barra_nunca() {
        // Sem avaliadores, o tipo modelo sempre falha.
        let solto = Gancho {
            se_falhar: Some(SeFalhar::Seguir),
            ..g("solto", Evento::AntesFerramenta, Tipo::Modelo)
        };
        let gs = Ganchos::de(vec![solto]);
        let e = entrada(Evento::AntesFerramenta);
        let mut calou = 0;
        for _ in 0..saude::FALHAS_PARA_CALAR {
            let r = gs.disparar(&e, None).await;
            assert!(r.bloquear.is_none());
            assert_eq!(r.tempos.len(), 1);
            assert!(r.tempos[0].falhou);
            calou += r.avisos.iter().filter(|a| a.contains("calado")).count();
        }
        assert_eq!(calou, 1, "um aviso só");
        let r = gs.disparar(&e, None).await;
        assert!(r.rodados.is_empty(), "calado no resto da sessão");
        assert_eq!(
            r.pulados,
            vec![("solto".to_string(), "calado na sessão".to_string())]
        );
        let m = &gs.medidas()[0].1;
        assert!(m.calado && m.vezes == u64::from(saude::FALHAS_PARA_CALAR));

        let firme = Ganchos::de(vec![g("firme", Evento::AntesFerramenta, Tipo::Modelo)]);
        for _ in 0..saude::FALHAS_PARA_CALAR + 2 {
            let r = firme.disparar(&e, None).await;
            assert!(
                r.bloquear.is_some(),
                "regra que barra ao falhar nunca é calada"
            );
        }
    }

    #[test]
    fn eventos_de_toda_mensagem_tem_tempo_padrao_curto() {
        let mut x = g("x", Evento::EnviarMensagem, Tipo::Comando);
        x.tempo_limite_s = None;
        assert_eq!(x.tempo_limite().as_secs(), config::TEMPO_PADRAO_FREQUENTE_S);
        x.evento = Evento::AntesFerramenta;
        assert_eq!(x.tempo_limite().as_secs(), config::TEMPO_PADRAO_S);
        x.evento = Evento::InicioTurno;
        x.tempo_limite_s = Some(120);
        assert_eq!(x.tempo_limite().as_secs(), 120);
    }
}
