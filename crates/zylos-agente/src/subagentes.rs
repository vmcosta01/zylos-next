//! Subagentes (fase F6): `agente.delegar` cria uma execução filha com a conversa limpa.
//!
//! O laço não sabe carregar bots; quem sabe é o [`Delegador`] (o gateway implementa). O
//! laço calcula o orçamento da filha a partir do que sobra no pai, dividido pelas delegações
//! da mesma volta, e soma o custo da filha no gasto do pai: pai + filhos nunca passam do
//! limite do pai.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

use crate::{EstadoExecucao, Gasto, LimitesPedidos, MotivoFim};

/// Onde o projeto guarda as regras para quem trabalha nele (54.17), na ordem de preferência.
pub const ARQUIVOS_WORKER: &[&str] = &[".zylos/worker.md", "worker.md", "WORKER.md"];

/// Teto do `worker.md` levado à filha.
pub const MAX_WORKER: usize = 8_000;

/// 54.17: regras que só carregam por comando não chegam ao subagente; então a tarefa da filha
/// começa com o `worker.md` do projeto (o primeiro que existir na pasta de trabalho).
pub fn com_regras_do_projeto(pasta: Option<&std::path::Path>, tarefa: String) -> String {
    let Some(regras) = pasta.and_then(|p| {
        ARQUIVOS_WORKER
            .iter()
            .find_map(|a| std::fs::read_to_string(p.join(a)).ok())
            .filter(|t| !t.trim().is_empty())
    }) else {
        return tarefa;
    };
    let regras: String = regras.chars().take(MAX_WORKER).collect();
    format!(
        "Regras do projeto (worker.md). Leia antes de começar e siga durante todo o trabalho:\n\n{}\n\n---\n\nSua tarefa:\n{tarefa}",
        regras.trim()
    )
}

/// Profundidade máxima: o pai, a filha e a neta.
pub const MAX_PROFUNDIDADE: u32 = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoDelegacao {
    pub pai_id: String,
    /// Bot do pai (usado quando não vem `perfil`).
    pub bot_pai: String,
    pub perfil: Option<String>,
    pub tarefa: String,
    /// Já apertados pelo orçamento que sobra no pai.
    pub limites: LimitesPedidos,
    /// 1 para filha, 2 para neta.
    pub profundidade: u32,
    /// Skill que a filha segue (F37.12, `context: fork`): o papel vem dela, não de um bot.
    #[serde(default)]
    pub skill: Option<String>,
    /// Worktree própria (F37.15, `isolar`): a filha trabalha nela, não na pasta do pai.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<crate::worktree::Worktree>,
    /// A filha confere o trabalho do pai (F40.5): lê a pasta em que ele trabalhou, sem ferramenta
    /// que escreva.
    #[serde(default)]
    pub confere_o_pai: bool,
    /// F71.20: arquivos do pai que vão para o espaço da filha; a tarefa só tem as fichas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub material: Vec<crate::material_delegado::Material>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Delegado {
    pub execucao_id: String,
    pub estado: EstadoExecucao,
    pub resposta: Option<String>,
    pub erro: Option<String>,
    pub gasto: Gasto,
    /// URLs que a filha (e as netas) leram com `web.ler`, normalizadas (F25.1d): o pai pode
    /// citá-las no relatório.
    #[serde(default)]
    pub fontes_lidas: Vec<String>,
    /// Quanto a filha (ou uma neta) ficou parada esperando uma pessoa: o pai desconta isso
    /// do próprio limite de tempo.
    #[serde(default)]
    pub segundos_parado: f64,
    /// A filha mudou arquivos e o papel dela não deixa rodar testes: quem chamou testa.
    #[serde(default)]
    pub sem_testar: bool,
}

/// Mais caracteres da resposta da filha que voltam ao pai. O contexto da filha (as buscas, as
/// páginas lidas, as tentativas) nunca volta; só a resposta, e cortada aqui se for enorme.
pub const MAX_RESPOSTA_FILHA: usize = 12_000;

#[async_trait]
pub trait Delegador: Send + Sync {
    /// Cria e põe para rodar a execução filha; devolve o id.
    async fn iniciar(&self, pedido: PedidoDelegacao) -> Result<String, String>;
    /// Espera a filha terminar (cancelando-a se `cancelar` disparar).
    async fn esperar(&self, execucao_id: &str, cancelar: CancellationToken) -> Delegado;
    /// Cancela a filha sem esperar (F39.14): chamado quando o pai larga a espera no meio.
    fn cancelar(&self, _execucao_id: &str) {}
}

/// A ferramenta que fala com agentes ACP (27.25).
pub const DELEGAR_ACP: &str = "codigo.delegar_acp";

/// `agente.delegar` com `destino = "acp:<agente>"` (27.26) vira uma chamada de
/// `codigo.delegar_acp` só leitura, com o mesmo id: passa pela lista de ferramentas do bot,
/// pela aprovação e pelo egress como qualquer outra. `None` = não é para um agente ACP.
pub fn destino_acp(c: &ChamadaFerramenta) -> Option<ChamadaFerramenta> {
    if c.nome != zylos_ferramentas::DELEGAR {
        return None;
    }
    let agente = c.argumentos["destino"]
        .as_str()?
        .trim()
        .strip_prefix("acp:")?
        .trim();
    Some(ChamadaFerramenta {
        id: c.id.clone(),
        nome: DELEGAR_ACP.into(),
        argumentos: json!({
            "agente": agente,
            "tarefa": c.argumentos["tarefa"],
            "permissoes": "so_leitura",
        }),
    })
}

fn cortar_em(texto: &str, max: usize) -> String {
    texto.chars().take(max).collect()
}

/// O último texto não vazio que o assistente escreveu, cortado em `MAX_RESPOSTA_FILHA`.
pub fn parcial_de(e: &crate::Execucao) -> Option<String> {
    if e.estado != EstadoExecucao::Falhou || e.resposta.is_some() {
        return None;
    }
    if !matches!(
        e.motivo_fim,
        Some(MotivoFim::LimitePassos | MotivoFim::LimiteTempo | MotivoFim::Orcamento)
    ) {
        return None;
    }
    e.mensagens.iter().rev().find_map(|m| {
        let Mensagem::Assistente { partes, .. } = m else {
            return None;
        };
        let texto: String = partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect();
        (!texto.trim().is_empty()).then(|| cortar_em(&texto, MAX_RESPOSTA_FILHA))
    })
}

/// O texto que volta ao pai como resultado da ferramenta.
pub fn resultado_para_o_pai(perfil: &str, d: &Delegado) -> (String, bool) {
    let custo = d
        .gasto
        .custo_usd
        .map(|c| format!(", US$ {c:.4}"))
        .unwrap_or_default();
    let cab = format!(
        "Subagente {perfil} (execução {}) terminou em {:?}{custo}.",
        d.execucao_id, d.estado
    );
    match (&d.resposta, d.estado) {
        (Some(r), EstadoExecucao::Concluida) => {
            let n = r.chars().count();
            let r = if n > MAX_RESPOSTA_FILHA {
                format!(
                    "{}\n\n[resposta cortada: {n} caracteres; a inteira está na execução {}]",
                    cortar_em(r, MAX_RESPOSTA_FILHA),
                    d.execucao_id
                )
            } else {
                r.clone()
            };
            (format!("{cab}\n\n{r}"), false)
        }
        (Some(r), _) => {
            let motivo = d.erro.clone().unwrap_or_else(|| "sem resposta".into());
            (
                format!(
                    "{cab} Não concluiu: {motivo}\n\nTrabalho parcial, NÃO VERIFICADO (a filha parou antes de terminar; confira antes de usar):\n\n{}",
                    cortar_em(r, MAX_RESPOSTA_FILHA)
                ),
                true,
            )
        }
        _ => {
            let motivo = d.erro.clone().unwrap_or_else(|| "sem resposta".into());
            (format!("{cab} Não concluiu: {motivo}"), true)
        }
    }
}

/// F71.45: com `ZYLOS_ENVELOPE_SUBAGENTE=1`, a filha termina com `{content, ready}`.
fn envelope_ligado() -> bool {
    std::env::var("ZYLOS_ENVELOPE_SUBAGENTE").as_deref() == Ok("1")
}

/// Troca a resposta da filha pelo `content` do envelope. Sem envelope pronto, ela não
/// concluiu, por mais que o texto pareça uma entrega.
fn abrir_envelope(d: &mut Delegado) {
    use crate::envelope_final::{ler, Falta};
    if d.estado != EstadoExecucao::Concluida {
        return;
    }
    match ler(d.resposta.as_deref().unwrap_or_default()) {
        Ok(content) => d.resposta = Some(content),
        Err(falta) => {
            d.estado = EstadoExecucao::Falhou;
            // O `content` de um envelope não pronto já vai no erro: sem isto o pai recebia o
            // mesmo trecho duas vezes, a segunda com o JSON cru (junção F71.45 × F75).
            if matches!(falta, Falta::NaoPronto { .. }) {
                d.resposta = None;
            }
            d.erro = Some(match &falta {
                Falta::NaoPronto { content } => format!("{falta}; o que há até agora:\n{content}"),
                _ => falta.to_string(),
            });
        }
    }
}

/// O caminho de uma delegação, usado pelo laço (`agente.delegar` direto) e pelos programas
/// (F37.15: `zylos.agente.delegar` de dentro de `programa.executar`, várias em paralelo).
/// Tem tudo o que precisa sem emprestar o agente, para rodar dentro do sandbox.
pub(crate) struct Delegacao {
    pub delegador: std::sync::Arc<dyn Delegador>,
    /// Profundidade de quem delega (0 no agente principal).
    pub profundidade: u32,
    pub ganchos: Option<std::sync::Arc<crate::ganchos::GanchosAgente>>,
    pub observadores: Vec<std::sync::Arc<dyn crate::Observador>>,
    pub pasta: Option<std::path::PathBuf>,
    /// 63.8: quem roda o juiz imutável no fechamento das cópias isoladas (`None`: desligado).
    pub juiz: Option<std::sync::Arc<dyn crate::juiz_imutavel::Rodar + Send + Sync>>,
}

impl Delegacao {
    fn entrada(&self, pai: &crate::Execucao, ev: zylos_ganchos::Evento) -> zylos_ganchos::Entrada {
        zylos_ganchos::Entrada {
            evento: ev,
            execucao_id: pai.id.clone(),
            bot: pai.bot.clone(),
            pasta: self.pasta.as_ref().map(|p| p.display().to_string()),
            tarefa: Some(pai.tarefa.clone()),
            ..Default::default()
        }
    }

    /// F71.20: os arquivos de `material`, lidos do espaço do pai.
    async fn ler_material(
        &self,
        argumentos: &serde_json::Value,
        limites: &LimitesPedidos,
    ) -> Result<Vec<crate::material_delegado::Material>, zylos_ferramentas::ErroFerramenta> {
        use zylos_ferramentas::ErroFerramenta;
        let Some(lista) = argumentos["material"].as_array().filter(|l| !l.is_empty()) else {
            return Ok(Vec::new());
        };
        let Some(pasta) = self.pasta.clone() else {
            return Err(ErroFerramenta::falhou(
                "material precisa de uma pasta de trabalho",
            ));
        };
        if let Some(c) = crate::contrato::chamada_bloqueada(
            &limites.nao_carregar,
            &argumentos["material"],
            Some(&pasta),
        ) {
            return Err(ErroFerramenta::falhou(format!(
                "{c} está na lista do que esta etapa não carrega"
            )));
        }
        let lista: Vec<String> = lista
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        tokio::task::spawn_blocking(move || {
            let lista: Vec<&str> = lista.iter().map(String::as_str).collect();
            crate::material_delegado::ler_do_pai(&pasta, &lista)
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
        .map_err(ErroFerramenta::falhou)
    }

    /// Cria a filha, avisa (para o cockpit desenhar a árvore), espera e devolve o resultado
    /// com `dados` {execucao_id, estado, custo_usd, segundos_parado, falhou}.
    #[allow(
        clippy::too_many_arguments,
        reason = "delegar precisa de chamada, argumentos, pai, orçamento e registro"
    )]
    pub async fn delegar(
        &self,
        id_chamada: &str,
        nome: &str,
        argumentos: &serde_json::Value,
        pai: &crate::Execucao,
        orcamento: &LimitesPedidos,
        registro: &zylos_ferramentas::Registro,
        cancelar: CancellationToken,
    ) -> Result<zylos_ferramentas::Saida, zylos_ferramentas::ErroFerramenta> {
        use zylos_ferramentas::ErroFerramenta;
        if self.profundidade >= MAX_PROFUNDIDADE {
            return Err(ErroFerramenta::falhou(format!(
                "subagentes só vão até {MAX_PROFUNDIDADE} níveis; faça esta parte você mesmo"
            )));
        }
        registro.validar(nome, argumentos)?;
        if orcamento.max_custo_usd.is_some_and(|m| m <= 0.0) || orcamento.max_tokens == Some(0) {
            return Err(ErroFerramenta::falhou(
                "não sobrou orçamento para um subagente",
            ));
        }
        let texto_de = |k: &str| {
            argumentos[k]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let perfil = texto_de("perfil");
        // F65.6: com briefing (ou com `ZYLOS_BRIEFING=1`), a tarefa só começa se ele estiver
        // completo; o "pronto quando" roda de novo no fim.
        let briefing = match argumentos.get("briefing").filter(|v| !v.is_null()) {
            Some(v) => Some(
                serde_json::from_value::<crate::briefing::Briefing>(v.clone())
                    .map_err(|e| ErroFerramenta::falhou(format!("briefing inválido: {e}")))?,
            ),
            None if crate::briefing::obrigatorio() => Some(crate::briefing::Briefing::default()),
            None => None,
        };
        if let Some(b) = &briefing {
            if let Err(faltas) = crate::briefing::conferir(b) {
                return Err(ErroFerramenta::falhou(crate::briefing::texto_recusa(
                    &faltas,
                )));
            }
        }
        let mut limites = orcamento.clone();
        if let Some(n) = argumentos["max_passos"].as_u64() {
            limites.max_passos = Some(limites.max_passos.map_or(n as u32, |m| m.min(n as u32)));
        }
        // F71.44: quem delega pode apertar o teto de cada filha, nunca afrouxar.
        if let Some(c) = argumentos["max_custo_usd"].as_f64() {
            limites.max_custo_usd = Some(limites.max_custo_usd.map_or(c, |m| m.min(c)));
        }
        if let Some(n) = argumentos["max_tokens"].as_u64() {
            limites.max_tokens = Some(limites.max_tokens.map_or(n, |m| m.min(n)));
        }
        let tarefa = argumentos["tarefa"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let tarefa = if argumentos["herdar"].as_bool() == Some(true) {
            format!(
                "{}\n\n---\n\nSua tarefa:\n{}",
                resumo_para_fork(pai, MAX_RESUMO_FORK),
                tarefa
            )
        } else if let Some(dep) = argumentos["depende_de"]
            .as_array()
            .filter(|l| !l.is_empty())
        {
            // 76.8: o pedido original e o pacote do que a subtarefa depende.
            let dep: Vec<String> = dep
                .iter()
                .filter_map(|v| v.as_str().map(Into::into))
                .collect();
            let pacote = crate::pacote_papel::montar(&pecas_do_pai(pai), &dep, MAX_RESUMO_FORK);
            format!(
                "Contexto herdado da execução que delegou (resumo):\n\nPedido original:\n{}\n\n{}\n\n---\n\nSua tarefa:\n{}",
                pedido_curto(&pai.tarefa),
                pacote.texto,
                tarefa
            )
        } else {
            tarefa
        };
        let material = self.ler_material(argumentos, orcamento).await?;
        let tarefa = crate::material_delegado::tarefa_com_material(&tarefa, &material);
        let tarefa = com_regras_do_projeto(self.pasta.as_deref(), tarefa);
        let tarefa = match &briefing {
            Some(b) => format!("{tarefa}{}", crate::briefing::para_a_tarefa(b)),
            None => tarefa,
        };
        let envelope = envelope_ligado();
        let tarefa = if envelope {
            crate::envelope_final::pedir(&tarefa)
        } else {
            tarefa
        };
        let pedido = PedidoDelegacao {
            pai_id: pai.id.clone(),
            bot_pai: pai.bot.clone(),
            perfil: perfil.clone(),
            tarefa,
            limites,
            profundidade: self.profundidade + 1,
            skill: texto_de("skill"),
            worktree: None,
            confere_o_pai: false,
            material,
        };
        let g = self.ganchos.as_ref();
        if let Some(g) = g.filter(|g| g.tem(zylos_ganchos::Evento::SubagenteInicio)) {
            let entrada = zylos_ganchos::Entrada {
                ferramenta: Some(nome.to_string()),
                argumentos: Some(argumentos.clone()),
                ..self.entrada(pai, zylos_ganchos::Evento::SubagenteInicio)
            };
            if let Some(m) = g.disparar(&entrada, self.pasta.as_deref()).await.bloquear {
                return Err(ErroFerramenta::falhou(crate::ganchos::texto_bloqueio(&m)));
            }
        }
        // F37.15: `isolar` dá à filha uma cópia própria do repositório do pai (F58.4: clone separado com quarentena).
        let mut pedido = pedido;
        let raiz = self.pasta.clone();
        if argumentos["isolar"].as_bool() == Some(true) {
            let Some(raiz) = raiz.clone() else {
                return Err(ErroFerramenta::falhou(
                    "isolar precisa de uma pasta de trabalho (um repositório git)",
                ));
            };
            let nome = crate::worktree::nome_seguro(&format!(
                "{}-{}",
                pai.id,
                &uuid::Uuid::new_v4().simple().to_string()[..8]
            ));
            // F58.4: `escopo` limita as pastas que a filha pode mudar (conferido na quarentena).
            let escopo: Vec<String> = argumentos["escopo"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            // 63.8: `verificar` liga o juiz imutável no fechamento; só corredor de testes.
            let verificar = argumentos["verificar"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            if let Some(v) = &verificar {
                crate::juiz_imutavel::comando_permitido(v)
                    .map_err(ErroFerramenta::ArgumentosInvalidos)?;
            }
            let mut w = tokio::task::spawn_blocking(move || {
                crate::worktree::criar_com_escopo(&raiz, &nome, escopo)
            })
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .map_err(ErroFerramenta::falhou)?;
            w.verificar = verificar;
            pedido.worktree = Some(w);
        }
        let worktree = pedido.worktree.clone();
        // Se esta chamada for abandonada no meio (cancelada de fora), a worktree ainda fecha.
        let mut guarda = GuardaWorktree(raiz.clone().zip(worktree.clone()), self.juiz.clone());
        let tarefa_curta: String = pedido.tarefa.chars().take(60).collect();
        let fechar = |id: String| {
            let (raiz, w, juiz) = (raiz.clone(), worktree.clone(), self.juiz.clone());
            let msg = format!("subagente {id}: {tarefa_curta}");
            async move {
                let (Some(raiz), Some(w)) = (raiz, w) else {
                    return None;
                };
                let w2 = w.clone();
                let f = tokio::task::spawn_blocking(move || {
                    crate::worktree::fechar_com_juiz(
                        &raiz,
                        &w2,
                        &msg,
                        juiz.as_deref().map(|j| j as _),
                    )
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                Some((crate::worktree::texto_para_o_pai(&w, &f), w, f.is_ok()))
            }
        };
        let id = match self.delegador.iniciar(pedido).await {
            Ok(id) => id,
            Err(m) => {
                guarda.0 = None;
                fechar("que não começou".into()).await;
                return Err(ErroFerramenta::falhou(m));
            }
        };
        // F39.14: se esta espera for largada (tempo da ferramenta, programa encerrado), a
        // filha é cancelada em vez de seguir rodando sem ninguém esperar.
        let mut guarda_filha = GuardaFilha(Some((self.delegador.clone(), id.clone())));
        let quem = perfil.unwrap_or_else(|| pai.bot.clone());
        let ev = crate::EventoAgente::Delegou {
            id_chamada: id_chamada.to_string(),
            execucao_id: id.clone(),
            perfil: quem.clone(),
        };
        for o in &self.observadores {
            o.evento(&ev, pai).await;
        }
        let mut fim = self.delegador.esperar(&id, cancelar).await;
        guarda_filha.0 = None;
        if envelope {
            abrir_envelope(&mut fim);
        }
        let (mut texto, mut falhou) = resultado_para_o_pai(&quem, &fim);
        // F65.6: o supervisor confere o "pronto quando" onde o trabalho foi feito (a worktree
        // isolada, antes de fechar, ou a pasta do pai). Filha que não terminou não é conferida.
        let onde = worktree
            .as_ref()
            .map(|w| std::path::PathBuf::from(&w.pasta))
            .or_else(|| self.pasta.clone());
        // Rodar o comando é executar o que o modelo escolheu: só com o operador de acordo.
        let conferencia = match (&briefing, onde) {
            (Some(b), Some(onde)) if !falhou && crate::briefing::obrigatorio() => Some(
                crate::briefing::verificar(b, &onde, crate::briefing::LIMITE_VERIFICACAO).await,
            ),
            _ => None,
        };
        if let Some(v) = &conferencia {
            texto.push_str("\n\n");
            texto.push_str(&v.texto());
            falhou |= !v.passou;
        } else if briefing.is_some() && !falhou {
            texto.push_str(
                "\n\nPronto quando não conferido pelo supervisor (ZYLOS_BRIEFING desligado).",
            );
        }
        guarda.0 = None;
        let isolada = fechar(fim.execucao_id.clone()).await;
        if let Some((t, _, _)) = &isolada {
            texto.push_str("\n\n");
            texto.push_str(t);
        }
        if let Some(g) = g.filter(|g| g.tem(zylos_ganchos::Evento::SubagenteFim)) {
            let entrada = zylos_ganchos::Entrada {
                ferramenta: Some(nome.to_string()),
                resultado: Some(texto.chars().take(16_000).collect()),
                erro: Some(falhou),
                ..self.entrada(pai, zylos_ganchos::Evento::SubagenteFim)
            };
            for t in g.disparar(&entrada, self.pasta.as_deref()).await.contexto {
                texto.push_str("\n\n");
                texto.push_str(&t);
            }
        }
        Ok(
            zylos_ferramentas::Saida::texto(texto).com_dados(serde_json::json!({
                "execucao_id": fim.execucao_id,
                "estado": fim.estado,
                "custo_usd": fim.gasto.custo_usd.unwrap_or(0.0),
                "tokens": fim.gasto.tokens(),
                "segundos_parado": fim.segundos_parado,
                "sem_testar": fim.sem_testar,
                "fontes_lidas": fim.fontes_lidas,
                "falhou": falhou,
                "pronto_quando": conferencia,
                "worktree": isolada.map(|(_, w, ok)| serde_json::json!({
                    "pasta": w.pasta, "branch": w.branch, "base": w.base, "fechou": ok,
                })),
            })),
        )
    }
}

/// Cancela a filha quando a chamada de `delegar` é largada antes de `esperar` voltar.
struct GuardaFilha(Option<(std::sync::Arc<dyn Delegador>, String)>);

impl Drop for GuardaFilha {
    fn drop(&mut self) {
        if let Some((delegador, id)) = self.0.take() {
            tracing::info!(execucao = %id, "subagente largado pelo pai: cancelado");
            delegador.cancelar(&id);
        }
    }
}

/// Fecha a worktree quando a chamada de `delegar` é largada antes do fim (o futuro foi
/// cancelado de fora): sem isso, a worktree e a branch ficariam para trás.
/// O juiz vai junto: interromper não pode ser um jeito de a entrega entrar sem ser julgada.
struct GuardaWorktree(
    Option<(std::path::PathBuf, crate::worktree::Worktree)>,
    Option<std::sync::Arc<dyn crate::juiz_imutavel::Rodar + Send + Sync>>,
);

impl Drop for GuardaWorktree {
    fn drop(&mut self) {
        if let Some((raiz, w)) = self.0.take() {
            let juiz = self.1.take();
            std::thread::spawn(move || {
                let _ = crate::worktree::fechar_com_juiz(
                    &raiz,
                    &w,
                    "subagente interrompido",
                    juiz.as_deref().map(|j| j as _),
                );
            });
        }
    }
}

#[cfg(test)]
mod testes_54_17 {
    use super::*;

    #[test]
    fn filha_comeca_pelo_worker_md_do_projeto() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(com_regras_do_projeto(Some(dir.path()), "t".into()), "t");
        assert_eq!(com_regras_do_projeto(None, "t".into()), "t");
        std::fs::write(dir.path().join("worker.md"), "nunca use unwrap").unwrap();
        let t = com_regras_do_projeto(Some(dir.path()), "corrija o bug".into());
        assert!(t.starts_with("Regras do projeto (worker.md)"), "{t}");
        assert!(t.contains("nunca use unwrap") && t.ends_with("Sua tarefa:\ncorrija o bug"));
        // O de `.zylos/` tem preferência.
        std::fs::create_dir_all(dir.path().join(".zylos")).unwrap();
        std::fs::write(dir.path().join(".zylos/worker.md"), "regra zylos").unwrap();
        let t = com_regras_do_projeto(Some(dir.path()), "x".into());
        assert!(t.contains("regra zylos") && !t.contains("unwrap"));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Anota(Mutex<Vec<String>>);

    #[async_trait]
    impl Delegador for Anota {
        async fn iniciar(&self, _p: PedidoDelegacao) -> Result<String, String> {
            Ok("f".into())
        }
        async fn esperar(&self, id: &str, _c: CancellationToken) -> Delegado {
            std::future::pending::<()>().await;
            unreachable!("{id}")
        }
        fn cancelar(&self, id: &str) {
            self.0.lock().unwrap().push(id.to_string());
        }
    }

    #[test]
    fn filha_largada_e_cancelada_e_a_esperada_nao() {
        let d = Arc::new(Anota::default());
        drop(GuardaFilha(Some((d.clone(), "filha-1".into()))));
        let mut desarmada = GuardaFilha(Some((d.clone(), "filha-2".into())));
        desarmada.0 = None;
        drop(desarmada);
        assert_eq!(*d.0.lock().unwrap(), vec!["filha-1".to_string()]);
    }

    #[tokio::test]
    async fn espera_largada_no_meio_cancela_a_filha() {
        let d = Arc::new(Anota::default());
        let dd: Arc<dyn Delegador> = d.clone();
        let espera = async move {
            let mut g = GuardaFilha(Some((dd.clone(), "filha-3".into())));
            let fim = dd.esperar("filha-3", CancellationToken::new()).await;
            g.0 = None;
            fim
        };
        let r = tokio::time::timeout(std::time::Duration::from_millis(100), espera).await;
        assert!(r.is_err());
        assert_eq!(*d.0.lock().unwrap(), vec!["filha-3".to_string()]);
    }
}

/// 42.11: limite de caracteres do resumo herdado por um subagente em modo fork.
pub const MAX_RESUMO_FORK: usize = 12_000;

/// 76.8: as peças do pai para o pacote de um papel: um resultado de ferramenta por recibo
/// curto (`r-xxxxxxxx`) ou, sem recibo, `#n` (a ordem dos resultados).
fn pecas_do_pai(pai: &crate::Execucao) -> Vec<crate::pacote_papel::Peca> {
    use zylos_pensar::conversa::{Mensagem, Parte};
    let mut nomes = std::collections::HashMap::new();
    let mut pecas = Vec::new();
    for m in &pai.mensagens {
        match m {
            Mensagem::Assistente { chamadas, .. } => {
                nomes.extend(chamadas.iter().map(|c| (c.id.as_str(), c.nome.as_str())));
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                let mut id = format!("#{}", pecas.len() + 1);
                let mut textos = Vec::new();
                for p in partes {
                    let Parte::Texto { texto } = p else { continue };
                    match texto.strip_prefix(crate::recibos::MARCA) {
                        Some(recibo) => id = recibo.trim().to_string(),
                        None => textos.push(texto.as_str()),
                    }
                }
                let texto = textos.join("\n");
                pecas.push(crate::pacote_papel::Peca {
                    id,
                    titulo: nomes
                        .get(id_chamada.as_str())
                        .unwrap_or(&"ferramenta")
                        .to_string(),
                    parcial: crate::pacote_papel::eh_parcial(&texto),
                    texto,
                    erro: *erro,
                });
            }
            _ => {}
        }
    }
    pecas
}

/// 42.11: monta um resumo do contexto da execução que delega, para um subagente
/// em modo fork começar com o histórico (cortado) em vez da conversa limpa.
pub fn resumo_para_fork(pai: &crate::Execucao, max: usize) -> String {
    resumo_de(&pai.tarefa, &pai.mensagens, max)
}

/// O pedido original entra até este tamanho (o resto do resumo precisa caber em `max`).
const MAX_PEDIDO_FORK: usize = 4_000;

fn pedido_curto(tarefa: &str) -> std::borrow::Cow<'_, str> {
    match tarefa.char_indices().nth(MAX_PEDIDO_FORK) {
        Some((i, _)) => format!("{}…", &tarefa[..i]).into(),
        None => tarefa.into(),
    }
}

/// 42.11: monta o resumo puro a partir do pedido original e das mensagens.
pub fn resumo_de(
    tarefa: &str,
    mensagens: &[zylos_pensar::conversa::Mensagem],
    max: usize,
) -> String {
    fn texto_curto(texto: &str) -> String {
        let mut t = texto.replace(['\n', '\r'], " ");
        if t.chars().count() > 300 {
            t = t.chars().take(300).collect();
            t.push('…');
        }
        t
    }
    fn texto_das_partes(partes: &[zylos_pensar::conversa::Parte]) -> String {
        partes
            .iter()
            .filter_map(|p| match p {
                zylos_pensar::conversa::Parte::Texto { texto } => Some(texto_curto(texto)),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn montar(tarefa: &str, linhas: &[String]) -> String {
        let mut s = format!(
            "Contexto herdado da execução que delegou (resumo):\n\nPedido original:\n{}\n\nO que já aconteceu:\n",
            tarefa
        );
        s.push_str(&linhas.join("\n"));
        s
    }

    let tarefa = pedido_curto(tarefa);
    let tarefa = tarefa.as_ref();
    let mut linhas = Vec::new();
    for m in mensagens {
        match m {
            zylos_pensar::conversa::Mensagem::Usuario { partes } => {
                let t = texto_das_partes(partes);
                if !t.is_empty() {
                    linhas.push(format!("- Pessoa: {}", t));
                }
            }
            zylos_pensar::conversa::Mensagem::Assistente { partes, chamadas } => {
                let t = texto_das_partes(partes);
                if !t.is_empty() {
                    linhas.push(format!("- Agente: {}", t));
                }
                for c in chamadas {
                    linhas.push(format!("- Agente chamou {}", c.nome));
                }
            }
            zylos_pensar::conversa::Mensagem::ResultadoFerramenta { partes, erro, .. } => {
                let t = texto_das_partes(partes);
                if !t.is_empty() {
                    if *erro {
                        linhas.push(format!("- Resultado (erro): {}", t));
                    } else {
                        linhas.push(format!("- Resultado: {}", t));
                    }
                }
            }
        }
    }

    if montar(tarefa, &linhas).chars().count() <= max {
        return montar(tarefa, &linhas);
    }
    let corte = "- (… mais antigas cortadas)";
    // Busca binária pelo menor corte que cabe (montar o texto inteiro a cada linha seria
    // quadrático em históricos longos).
    let com_corte = |n: usize| {
        let mut v = Vec::with_capacity(linhas.len() - n + 1);
        if n > 0 {
            v.push(corte.to_string());
        }
        v.extend(linhas[n..].iter().cloned());
        montar(tarefa, &v)
    };
    let (mut lo, mut hi) = (0usize, linhas.len());
    while lo < hi {
        let meio = (lo + hi) / 2;
        if com_corte(meio).chars().count() <= max {
            hi = meio;
        } else {
            lo = meio + 1;
        }
    }
    com_corte(lo)
}

#[cfg(test)]
mod tests {
    #[test]
    fn filha_que_falhou_devolve_o_parcial_sem_verificar() {
        use super::*;
        let d = Delegado {
            execucao_id: "filha-1".into(),
            estado: EstadoExecucao::Falhou,
            resposta: Some("achei A".into()),
            erro: Some("limite de passos".into()),
            gasto: Gasto::default(),
            fontes_lidas: vec![],
            segundos_parado: 0.0,
            sem_testar: false,
        };
        let (texto, erro) = resultado_para_o_pai("pesquisadora", &d);
        assert!(texto.contains("NÃO VERIFICADO"));
        assert!(texto.contains("achei A"));
        assert!(erro);
    }

    #[test]
    fn parcial_so_de_quem_parou_no_limite() {
        use super::*;
        let mut e = crate::Execucao::nova(
            serde_json::from_value(json!({"bot": "b", "sistema": "", "tarefa": "t"})).unwrap(),
        );
        e.estado = EstadoExecucao::Falhou;
        e.motivo_fim = Some(MotivoFim::LimitePassos);
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![Parte::texto("achei B")],
            chamadas: vec![],
        });
        assert_eq!(parcial_de(&e).as_deref(), Some("achei B"));
        e.estado = EstadoExecucao::Cancelada;
        assert_eq!(parcial_de(&e), None);
    }

    #[test]
    fn fork_trunca_textos_longos_e_marca_erro() {
        use super::*;
        use zylos_pensar::conversa::{Mensagem, Parte};
        let mensagens = vec![
            Mensagem::usuario("x".repeat(400)),
            Mensagem::ResultadoFerramenta {
                id_chamada: "1".into(),
                partes: vec![Parte::Texto {
                    texto: "falhou".into(),
                }],
                erro: true,
            },
        ];
        let r = resumo_de(&"p".repeat(5000), &mensagens, MAX_RESUMO_FORK);
        assert!(r.contains(&format!("- Pessoa: {}…", "x".repeat(300))));
        assert!(r.contains("- Resultado (erro): falhou"));
        assert!(!r.contains(&"p".repeat(4001)));
    }

    #[test]
    fn fork_leva_o_resumo_e_corta_o_mais_antigo() {
        use zylos_pensar::conversa::{Mensagem, Parte};

        let mensagens = vec![
            Mensagem::usuario("oi"),
            Mensagem::Assistente {
                partes: vec![Parte::Texto {
                    texto: "vou ler".into(),
                }],
                chamadas: vec![ChamadaFerramenta {
                    id: "1".into(),
                    nome: "arquivos.ler".into(),
                    argumentos: json!({}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "1".into(),
                partes: vec![Parte::Texto {
                    texto: "conteúdo".into(),
                }],
                erro: false,
            },
        ];
        let resumo = resumo_de("faça X", &mensagens, MAX_RESUMO_FORK);
        assert!(resumo.contains("Pedido original:\nfaça X"));
        assert!(resumo.contains("- Pessoa: oi"));
        assert!(resumo.contains("- Agente: vou ler"));
        assert!(resumo.contains("- Agente chamou arquivos.ler"));
        assert!(resumo.contains("- Resultado: conteúdo"));

        let muitas: Vec<Mensagem> = (0..200)
            .map(|i| Mensagem::usuario(format!("m{}", i)))
            .collect();
        let cortado = resumo_de("faça X", &muitas, 2000);
        assert!(cortado.contains("mais antigas cortadas"));
        assert!(cortado.contains("- Pessoa: m199"));
        assert!(!cortado.contains("- Pessoa: m0\n"));
        assert!(cortado.chars().count() <= 2000);
    }

    use super::*;

    #[test]
    fn so_o_envelope_pronto_conta_como_concluido() {
        let abrir = |resposta: &str| {
            let mut d = Delegado {
                execucao_id: "f".into(),
                estado: EstadoExecucao::Concluida,
                resposta: Some(resposta.into()),
                erro: None,
                gasto: Gasto::default(),
                fontes_lidas: vec![],
                segundos_parado: 0.0,
                sem_testar: false,
            };
            abrir_envelope(&mut d);
            resultado_para_o_pai("x", &d)
        };
        let (t, erro) = abrir("Meu plano: 1. ler; 2. escrever.");
        assert!(erro && t.contains("envelope final não encontrado"), "{t}");
        let (t, erro) = abrir(r#"{"content": "só metade", "ready": false}"#);
        assert!(erro && t.contains("só metade"), "{t}");
        assert_eq!(t.matches("só metade").count(), 1, "{t}");
        let longo = "linha \"com aspas\"\n".repeat(200);
        let (t, erro) = abrir(&format!(
            "pronto:\n{}",
            json!({"content": longo, "ready": true})
        ));
        assert!(!erro && t.ends_with(&longo), "{t}");
    }

    #[test]
    fn destino_acp_vira_delegacao_acp_so_leitura() {
        let c = |a: serde_json::Value| ChamadaFerramenta {
            id: "c1".into(),
            nome: zylos_ferramentas::DELEGAR.into(),
            argumentos: a,
        };
        let n = destino_acp(&c(json!({"tarefa": "revise", "destino": "acp:gemini"}))).unwrap();
        assert_eq!(n.id, "c1");
        assert_eq!(n.nome, DELEGAR_ACP);
        assert_eq!(
            n.argumentos,
            json!({"agente": "gemini", "tarefa": "revise", "permissoes": "so_leitura"})
        );
        assert!(destino_acp(&c(json!({"tarefa": "x", "perfil": "revisor"}))).is_none());
        assert!(destino_acp(&c(json!({"tarefa": "x", "destino": "bot"}))).is_none());
    }

    #[test]
    fn resposta_enorme_da_filha_volta_cortada() {
        let d = Delegado {
            execucao_id: "f1".into(),
            estado: EstadoExecucao::Concluida,
            resposta: Some("x".repeat(MAX_RESPOSTA_FILHA + 500)),
            erro: None,
            gasto: Gasto::default(),
            fontes_lidas: vec![],
            segundos_parado: 0.0,
            sem_testar: false,
        };
        let (t, falhou) = resultado_para_o_pai("pesquisador", &d);
        assert!(!falhou);
        assert!(t.chars().count() < MAX_RESPOSTA_FILHA + 300, "{}", t.len());
        assert!(t.contains("resposta cortada") && t.contains("execução f1"));
    }
}
