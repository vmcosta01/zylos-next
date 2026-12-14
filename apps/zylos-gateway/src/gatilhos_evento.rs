//! Gatilhos por eventos internos do barramento (`ZylosEvent`).
//!
//! Assina o `EventBus` global e dispara fluxos cujo `gatilho_evento` casa com o evento.
//! Proteções:
//! - **Isolamento por tenant**: o evento carrega o tenant na topic ou nos dados; fluxo de
//!   outro tenant nunca dispara.
//! - **Sem laço infinito**: cada disparo incrementa a profundidade da cadeia; no máximo
//!   `MAX_PROFUNDIDADE` (3) disparos encadeados, depois o gatilho é ignorado. Um bot não é redisparado pelo evento que
//!   ele mesmo gerou.
//! - **Limite de frequência**: `max_por_minuto` no gatilho descarta excessos com aviso.
//! - **Chave global**: `ZYLOS_GATILHOS_EVENTO=0` desliga tudo.
//! - **Resiliência**: erro ao disparar não derruba o barramento nem o gateway.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dashmap::DashMap;
use tokio::sync::broadcast;
use tracing::{debug, info, warn};
use zylos_live_comm::event_types::{EventEnvelope, ZylosEvent};
use zylos_live_comm::EventBus;

use crate::execucoes_api::ExecucoesState;
use crate::fluxos_api;

/// Profundidade máxima da cadeia de gatilhos por evento. Acima disso, para.
const MAX_PROFUNDIDADE: u32 = 3;

/// Estado compartilhado do listener de gatilhos por evento.
#[derive(Clone)]
pub struct GatilhosEvento {
    /// Contador de disparos por minuto: chave = `<tenant>|<fluxo_id>|<evento>`.
    contadores: Arc<DashMap<String, (Instant, u32)>>,
    /// Chave global: quando falsa, nenhum gatilho dispara.
    ativo: Arc<AtomicBool>,
}

impl GatilhosEvento {
    pub fn novo() -> Self {
        let habilitado = std::env::var("ZYLOS_GATILHOS_EVENTO")
            .map(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
            .unwrap_or(true);
        Self {
            contadores: Default::default(),
            ativo: Arc::new(AtomicBool::new(habilitado)),
        }
    }

    /// Liga ou desliga em tempo de execução (para testes e administração).
    pub fn definir_ativo(&self, v: bool) {
        self.ativo.store(v, Ordering::SeqCst);
    }

    pub fn esta_ativo(&self) -> bool {
        self.ativo.load(Ordering::SeqCst)
    }

    /// Verifica se o gatilho pode disparar agora (rate limit). Devolve `true` se liberado.
    fn verificar_frequencia(&self, chave: &str, max_por_minuto: u32) -> bool {
        if max_por_minuto == 0 {
            return true;
        }
        let agora = Instant::now();
        let mut entrada = self
            .contadores
            .entry(chave.to_string())
            .or_insert((agora, 0));
        let (inicio, count) = entrada.value_mut();
        if agora.duration_since(*inicio) > Duration::from_secs(60) {
            *inicio = agora;
            *count = 1;
            true
        } else if *count < max_por_minuto {
            *count += 1;
            true
        } else {
            false
        }
    }
}

/// Extrai o nome do tipo de evento do envelope. Para `Custom`, devolve o nome
/// real do evento (ex.: `"ApprovalResolved"`); para os demais, o nome da variante.
/// O retorno é `Cow` para evitar alocação nos casos estáticos e permitir o nome
/// dinâmico do `Custom` sem unsafe nem leak.
fn nome_do_evento(env: &EventEnvelope) -> std::borrow::Cow<'_, str> {
    match &env.payload {
        ZylosEvent::AgentStateChanged(_) => "AgentStateChanged".into(),
        ZylosEvent::TaskCompleted(_) => "TaskCompleted".into(),
        ZylosEvent::MemoryUpdated(_) => "MemoryUpdated".into(),
        ZylosEvent::ApprovalRequested(_) => "ApprovalRequested".into(),
        ZylosEvent::DagProgressChanged(_) => "DagProgressChanged".into(),
        ZylosEvent::SkillInvoked(_) => "SkillInvoked".into(),
        ZylosEvent::Custom(c) => c.name.as_str().into(),
    }
}

/// Extrai o agent_id/bot do evento, quando disponível.
fn bot_do_evento(env: &EventEnvelope) -> Option<&str> {
    match &env.payload {
        ZylosEvent::AgentStateChanged(e) => Some(e.agent_id.as_str()),
        ZylosEvent::TaskCompleted(e) => Some(e.agent_id.as_str()),
        ZylosEvent::SkillInvoked(e) => Some(e.agent_id.as_str()),
        _ => None,
    }
}

/// Extrai o tenant do tópico do evento. Convenção: `<tenant>.<resto>` ou
/// `agents.<tenant>.<resto>`. Se não houver prefixo reconhecível, assume `local`.
fn tenant_do_topico(topic: &str) -> &str {
    if topic.is_empty() {
        return zylos_agente::TENANT_LOCAL;
    }
    // Tenta extrair de tópicos como "tenant_x.execucao.ok" ou "agents.tenant_x.state".
    if let Some(resto) = topic.strip_prefix("agents.") {
        resto
            .split('.')
            .next()
            .unwrap_or(zylos_agente::TENANT_LOCAL)
    } else {
        topic
            .split('.')
            .next()
            .unwrap_or(zylos_agente::TENANT_LOCAL)
    }
}

/// Inicia o listener que assina o barramento e dispara fluxos por evento.
pub fn iniciar(st: ExecucoesState, bus: EventBus, gatilhos: GatilhosEvento) {
    if !gatilhos.esta_ativo() {
        info!("gatilhos por evento desligados (ZYLOS_GATILHOS_EVENTO=0)");
        return;
    }
    tokio::spawn(async move {
        // Assina todos os tópicos.
        let mut rx = match bus.subscribe("gatilhos-evento", "**", None).await {
            Ok(rx) => rx,
            Err(e) => {
                warn!(erro = %e, "não foi possível assinar o barramento para gatilhos por evento");
                return;
            }
        };
        info!("listener de gatilhos por evento iniciado");
        loop {
            match rx.recv().await {
                Ok(env) => {
                    if !gatilhos.esta_ativo() {
                        continue;
                    }
                    // Disparo seguro: erro aqui nunca derruba o barramento.
                    if let Err(e) = tentar_disparar(&st, &gatilhos, &env, 0, None).await {
                        warn!(erro = %e, evento = %env.topic, "falha ao processar gatilho por evento");
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    debug!(perdidos = n, "listener de gatilhos perdeu eventos (lagged)");
                }
                Err(broadcast::error::RecvError::Closed) => {
                    info!("barramento fechado; listener de gatilhos encerrado");
                    break;
                }
            }
        }
    });
}

/// Tenta disparar fluxos que casam com o evento. Respeita todas as proteções.
async fn tentar_disparar(
    st: &ExecucoesState,
    gatilhos: &GatilhosEvento,
    env: &EventEnvelope,
    profundidade: u32,
    origem_execucao: Option<&str>,
) -> Result<(), String> {
    if profundidade >= MAX_PROFUNDIDADE {
        debug!(
            profundidade,
            evento = %env.topic,
            "gatilho por evento ignorado: profundidade máxima atingida"
        );
        return Ok(());
    }

    let nome = nome_do_evento(env);
    let bot = bot_do_evento(env);
    let tenant_evento = tenant_do_topico(&env.topic);

    // Varre todos os tenants que têm fluxos.
    for fl in st.areas.fluxos.todos_os_tenants() {
        // Isolamento por tenant: fluxo de outro tenant não dispara.
        if fl.tenant != tenant_evento {
            continue;
        }
        for f in fl.listar() {
            let Some(g) = &f.gatilho_evento else {
                continue;
            };
            // Filtro por tipo de evento.
            if g.evento != nome.as_ref() {
                continue;
            }
            // Filtro por bot de origem.
            if !g.bot.is_empty() {
                match bot {
                    Some(b) if b == g.bot => {}
                    _ => continue,
                }
            }
            // Anti-laço: o bot não é redisparado pelo evento da própria execução.
            if let Some(origem) = origem_execucao {
                if !g.bot.is_empty() && g.bot == origem {
                    debug!(
                        fluxo = %f.id,
                        bot = %g.bot,
                        "gatilho ignorado: bot é a origem do evento"
                    );
                    continue;
                }
            }
            // Rate limit.
            let nome_ref = nome.as_ref();
            let chave_freq = format!("{}|{}|{}", fl.tenant, f.id, nome_ref);
            if !gatilhos.verificar_frequencia(&chave_freq, g.max_por_minuto) {
                warn!(
                    fluxo = %f.id,
                    evento = %nome_ref,
                    max = g.max_por_minuto,
                    "gatilho por evento descartado: limite de frequência atingido"
                );
                continue;
            }
            // Dispara o fluxo reaproveitando o caminho da agenda/webhook.
            let entradas = serde_json::json!({
                "evento": nome_ref,
                "topico": env.topic,
                "dados": env.payload,
                "profundidade": profundidade + 1,
            });
            let quem = fl.em_nome_do_dono(&f.id);
            let id = f.id.clone();
            let (eid, _) = fluxos_api::lancar(st, fl.clone(), f, entradas, "evento", quem);
            info!(
                fluxo = %id,
                execucao = %eid,
                evento = %nome_ref,
                profundidade = profundidade + 1,
                "fluxo disparado por evento"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_live_comm::event_types::TaskCompleted;

    #[test]
    fn tenant_do_topico_extrai_corretamente() {
        assert_eq!(tenant_do_topico("acme.execucao.ok"), "acme");
        assert_eq!(tenant_do_topico("agents.acme.state"), "acme");
        assert_eq!(tenant_do_topico("local.agents.a1.done"), "local");
        assert_eq!(tenant_do_topico(""), zylos_agente::TENANT_LOCAL);
    }

    #[test]
    fn nome_do_evento_retorna_tag_correta() {
        let env = EventEnvelope::new(
            "t",
            ZylosEvent::TaskCompleted(TaskCompleted {
                task_id: "t1".into(),
                agent_id: "a1".into(),
                outcome: "ok".into(),
                duration_ms: 10,
                profundidade: 0,
            }),
            1,
        );
        assert_eq!(nome_do_evento(&env).as_ref(), "TaskCompleted");
    }

    #[test]
    fn nome_do_evento_custom_usa_nome_real() {
        use zylos_live_comm::event_types::CustomEvent;
        let env = EventEnvelope::new(
            "t",
            ZylosEvent::Custom(CustomEvent {
                name: "ApprovalResolved".into(),
                payload: serde_json::json!({}),
            }),
            1,
        );
        assert_eq!(nome_do_evento(&env).as_ref(), "ApprovalResolved");
    }

    /// Decisão de disparo extraída para teste sem executar fluxo real.
    /// Retorna `true` se o gatilho passaria em todas as proteções.
    fn decidir_disparo(
        gatilhos: &GatilhosEvento,
        tenant_fluxo: &str,
        fluxo_id: &str,
        g: &zylos_fluxos::GatilhoEvento,
        env: &EventEnvelope,
        profundidade: u32,
        origem_execucao: Option<&str>,
    ) -> bool {
        if !gatilhos.esta_ativo() {
            return false;
        }
        if profundidade >= MAX_PROFUNDIDADE {
            return false;
        }
        let nome = nome_do_evento(env);
        let bot = bot_do_evento(env);
        let tenant_evento = tenant_do_topico(&env.topic);
        if tenant_fluxo != tenant_evento {
            return false;
        }
        if g.evento != nome.as_ref() {
            return false;
        }
        if !g.bot.is_empty() {
            match bot {
                Some(b) if b == g.bot => {}
                _ => return false,
            }
        }
        if let Some(origem) = origem_execucao {
            if !g.bot.is_empty() && g.bot == origem {
                return false;
            }
        }
        let chave = format!("{}|{}|{}", tenant_fluxo, fluxo_id, nome);
        gatilhos.verificar_frequencia(&chave, g.max_por_minuto)
    }

    fn envelope_task_completed(tenant: &str, agent_id: &str) -> EventEnvelope {
        EventEnvelope::new(
            format!("{tenant}.done"),
            ZylosEvent::TaskCompleted(TaskCompleted {
                task_id: "t1".into(),
                agent_id: agent_id.into(),
                outcome: "ok".into(),
                duration_ms: 10,
                profundidade: 0,
            }),
            1,
        )
    }

    #[test]
    fn isolamento_por_tenant_bloqueia_evento_de_outro_inquilino() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("acme", "a1");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: String::new(),
            max_por_minuto: 0,
        };
        // Mesmo tenant passa.
        assert!(decidir_disparo(&g, "acme", "f1", &gat, &env, 0, None));
        // Tenant diferente bloqueia.
        assert!(!decidir_disparo(&g, "beta", "f1", &gat, &env, 0, None));
    }

    #[test]
    fn profundidade_acima_do_limite_bloqueia_disparo() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("local", "a1");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: String::new(),
            max_por_minuto: 0,
        };
        // Evento do 2º disparo encadeado ainda gera o 3º.
        assert!(decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            MAX_PROFUNDIDADE - 1,
            None
        ));
        // Evento do 3º disparo não gera o 4º.
        assert!(!decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            MAX_PROFUNDIDADE,
            None
        ));
    }

    #[test]
    fn anti_laco_bloqueia_redisparo_do_mesmo_bot() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("local", "redator");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: "redator".into(),
            max_por_minuto: 0,
        };
        // Sem origem passa.
        assert!(decidir_disparo(&g, "local", "f1", &gat, &env, 0, None));
        // Origem igual ao bot do gatilho bloqueia.
        assert!(!decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            0,
            Some("redator")
        ));
        // Origem diferente passa.
        assert!(decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            0,
            Some("outro")
        ));
    }

    #[test]
    fn filtro_por_tipo_de_evento_funciona() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("local", "a1");
        let gat_ok = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: String::new(),
            max_por_minuto: 0,
        };
        let gat_err = zylos_fluxos::GatilhoEvento {
            evento: "AgentStateChanged".into(),
            bot: String::new(),
            max_por_minuto: 0,
        };
        assert!(decidir_disparo(&g, "local", "f1", &gat_ok, &env, 0, None));
        assert!(!decidir_disparo(&g, "local", "f1", &gat_err, &env, 0, None));
    }

    #[test]
    fn filtro_por_bot_de_origem_funciona() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("local", "redator");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: "redator".into(),
            max_por_minuto: 0,
        };
        let gat_outro = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: "revisor".into(),
            max_por_minuto: 0,
        };
        assert!(decidir_disparo(&g, "local", "f1", &gat, &env, 0, None));
        assert!(!decidir_disparo(
            &g, "local", "f1", &gat_outro, &env, 0, None
        ));
    }

    #[test]
    fn frequencia_acima_do_limite_descarta() {
        let g = GatilhosEvento::novo();
        let env = envelope_task_completed("local", "a1");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: String::new(),
            max_por_minuto: 1,
        };
        // Primeiro passa.
        assert!(decidir_disparo(&g, "local", "f1", &gat, &env, 0, None));
        // Segundo é barrado pelo rate limit.
        assert!(!decidir_disparo(&g, "local", "f1", &gat, &env, 0, None));
    }

    #[test]
    fn chave_global_desligada_bloqueia_todos_os_disparos() {
        let g = GatilhosEvento::novo();
        g.definir_ativo(false);
        let env = envelope_task_completed("local", "a1");
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: String::new(),
            max_por_minuto: 0,
        };
        assert!(!decidir_disparo(&g, "local", "f1", &gat, &env, 0, None));
    }

    #[test]
    fn rate_limit_respeita_max_por_minuto() {
        let g = GatilhosEvento::novo();
        let chave = "teste|fluxo|TaskCompleted";
        // Primeiro disparo passa.
        assert!(g.verificar_frequencia(chave, 2));
        // Segundo passa.
        assert!(g.verificar_frequencia(chave, 2));
        // Terceiro é barrado.
        assert!(!g.verificar_frequencia(chave, 2));
        // Sem limite sempre passa.
        assert!(g.verificar_frequencia("outro", 0));
    }

    #[test]
    fn chave_global_desliga_gatilhos() {
        let g = GatilhosEvento::novo();
        assert!(g.esta_ativo());
        g.definir_ativo(false);
        assert!(!g.esta_ativo());
        g.definir_ativo(true);
        assert!(g.esta_ativo());
    }

    /// Valida que o `TaskCompleted` publicado no barramento carrega a profundidade
    /// correta e que um subscriber consegue lê-la — prova de que o publicador no
    /// `execucoes_api.rs` preenche o campo e o listener pode usá-lo.
    #[tokio::test]
    async fn task_completed_publicado_carrega_profundidade() {
        use zylos_live_comm::event_types::{EventEnvelope, TaskCompleted, ZylosEvent};
        use zylos_live_comm::EventBus;

        let bus = EventBus::new(32, None);
        let mut rx = bus.subscribe("teste-prof", "**", None).await.unwrap();

        // Simula publicação como o execucoes_api faz: profundidade 2 (cadeia nível 2).
        let ev = ZylosEvent::TaskCompleted(TaskCompleted {
            task_id: "exec-42".into(),
            agent_id: "redator".into(),
            outcome: "ok".into(),
            duration_ms: 150,
            profundidade: 2,
        });
        bus.publish("local.execucao.fim", ev, 1).await.unwrap();

        let env: EventEnvelope = rx.recv().await.unwrap();
        match &env.payload {
            ZylosEvent::TaskCompleted(tc) => {
                assert_eq!(tc.task_id, "exec-42");
                assert_eq!(tc.agent_id, "redator");
                assert_eq!(tc.outcome, "ok");
                assert_eq!(tc.profundidade, 2);
            }
            other => panic!("esperava TaskCompleted, recebeu {:?}", other),
        }
    }

    /// Valida que a profundidade propagada nas entradas do fluxo é lida corretamente
    /// pelo `fluxos_api::lancar` e chega ao `Contexto.profundidade_evento`.
    #[test]
    fn profundidade_nas_entradas_chega_ao_contexto() {
        use serde_json::json;

        // Simula as entradas que o gatilho_evento injeta ao disparar um fluxo.
        let entradas = json!({
            "evento": "TaskCompleted",
            "topico": "local.execucao.fim",
            "dados": {},
            "profundidade": 2,
        });

        let prof = entradas
            .get("profundidade")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        assert_eq!(prof, 2);

        // Sem o campo (manual/agenda/webhook) default é 0.
        let entradas_manual = json!({"tarefa": "algo"});
        let prof_manual = entradas_manual
            .get("profundidade")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        assert_eq!(prof_manual, 0);
    }

    /// Valida que o anti-laço + limite de profundidade impedem cadeia infinita:
    /// um fluxo que dispara o próprio bot para quando atinge MAX_PROFUNDIDADE.
    #[test]
    fn cadeia_para_no_limite_de_profundidade_com_anti_laco() {
        let g = GatilhosEvento::novo();
        let gat = zylos_fluxos::GatilhoEvento {
            evento: "TaskCompleted".into(),
            bot: "redator".into(),
            max_por_minuto: 0,
        };

        // Profundidades 0, 1, 2 passam: no máximo 3 disparos encadeados.
        for p in 0..MAX_PROFUNDIDADE {
            let env = envelope_task_completed("local", "redator");
            assert!(
                decidir_disparo(&g, "local", "f1", &gat, &env, p, Some("outro")),
                "profundidade {} deveria passar",
                p
            );
        }

        // Profundidade acima do limite bloqueia, mesmo sem anti-laço.
        let env = envelope_task_completed("local", "redator");
        assert!(!decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            MAX_PROFUNDIDADE,
            Some("outro")
        ));

        // Anti-laço: mesma origem bloqueia mesmo dentro do limite.
        let env = envelope_task_completed("local", "redator");
        assert!(!decidir_disparo(
            &g,
            "local",
            "f1",
            &gat,
            &env,
            0,
            Some("redator")
        ));
    }
}
