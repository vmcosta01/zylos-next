//! F100: o agente que cuida do próprio zylos (AIOps). [`ligar`] confere a saúde de tempos em
//! tempos e abre um incidente quando acha um problema grave; o playbook `soar-zylos-doente`
//! usa [`diagnosticar`] para dizer a causa, avisa e, se reiniciar ajuda, pede o sim antes de
//! [`reiniciar_em_seguida`]. Gateway travado quem reinicia é o supervisor do daemon.
//!
//! A causa sai sem modelo de IA: [`hipoteses`] e [`laudo`] são puras. A ordem é a da importância: disco cheio explica banco com erro, e
//! não o contrário.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

use crate::avisos::Grupo;
use crate::execucoes_api::ExecucoesState;

/// Uma causa possível, com a prova e o que fazer, em português para quem não programa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hipotese {
    pub causa: String,
    pub evidencia: String,
    pub o_que_fazer: String,
    /// Reiniciar o zylos costuma resolver?
    pub reiniciar_ajuda: bool,
}

const SEM_CAUSA: &str = "Causa ainda não identificada";

impl Hipotese {
    /// Merece aviso sozinha? O que passa por si (limite de uso, internet, computador ocupado)
    /// só entra no laudo de um incidente que já existe.
    fn grave(&self) -> bool {
        ![
            SEM_CAUSA,
            LIMITE_DE_USO,
            SEM_RESPOSTA,
            SEM_FOLEGO,
            POUCA_MEMORIA,
        ]
        .contains(&self.causa.as_str())
    }
}

const LIMITE_DE_USO: &str = "O limite de uso de um serviço acabou por agora";
const SEM_RESPOSTA: &str = "A internet ou um serviço não respondeu";
/// Passar de 95% em uso já é alerta do Sentinel.
const POUCA_MEMORIA: &str = "Falta memória no computador";
const SEM_FOLEGO: &str = "O computador inteiro ficou sem fôlego";

fn por(v: &mut Vec<Hipotese>, causa: &str, evidencia: String, o_que_fazer: &str, reiniciar: bool) {
    if v.iter().all(|h| h.causa != causa) {
        v.push(Hipotese {
            causa: causa.into(),
            evidencia,
            o_que_fazer: o_que_fazer.into(),
            reiniciar_ajuda: reiniciar,
        });
    }
}

const DISCO_CHEIO: (&str, &str) = (
    "Falta espaço em disco",
    "Liberar espaço no disco. Enquanto isso, o trabalho pesado espera.",
);

/// Trechos que aparecem nos erros (em minúsculas), a causa, o que fazer e se reiniciar ajuda.
/// Número só casa inteiro: `401` não casa em `14013`.
const PADROES: [(&[&str], &str, &str, bool); 5] = [
    (
        &["database is locked"],
        "Um arquivo de dados do zylos está ocupado",
        "Reiniciar o zylos. Se voltar, ver se há outro zylos aberto na mesma pasta.",
        true,
    ),
    (
        &["no space left", "os error 112", "os error 28"],
        DISCO_CHEIO.0,
        DISCO_CHEIO.1,
        false,
    ),
    (
        &["401", "unauthorized", "invalid api key"],
        "A chave de um modelo ou serviço foi recusada",
        "Conferir e trocar a chave desse serviço nas preferências.",
        false,
    ),
    (
        &["429", "rate limit"],
        LIMITE_DE_USO,
        "Esperar ou usar outro modelo.",
        false,
    ),
    (
        &["connection refused", "dns error", "timed out", "timeout"],
        SEM_RESPOSTA,
        "Conferir a internet e se o serviço está no ar.",
        false,
    ),
];

fn contem(texto: &str, trecho: &str) -> bool {
    let digito = |b: Option<&u8>| b.is_some_and(u8::is_ascii_digit);
    let bytes = texto.as_bytes();
    texto.match_indices(trecho).any(|(i, _)| {
        let fim = i + trecho.len();
        let numero = trecho.ends_with(|c: char| c.is_ascii_digit());
        !numero || !(digito(bytes.get(fim)) || digito(i.checked_sub(1).and_then(|a| bytes.get(a))))
    })
}

fn prova(g: &Grupo) -> String {
    let vezes = if g.vezes == 1 { "vez" } else { "vezes" };
    format!("{} ({} {vezes})", cortar(&g.texto, 300), g.vezes)
}

/// As causas possíveis, da mais para a menos importante. `saude` é o corpo de
/// `GET /health/detalhada`; `recursos`, as frases de `zylos_sandbox::recursos::falta`.
pub fn hipoteses(saude: &Value, grupos: &[Grupo], recursos: &[String]) -> Vec<Hipotese> {
    let mut v = Vec::new();
    for frase in recursos {
        let (causa, fazer) = if frase.starts_with("disco") {
            DISCO_CHEIO
        } else {
            (
                POUCA_MEMORIA,
                "Fechar os programas pesados que estiverem abertos.",
            )
        };
        por(&mut v, causa, frase.clone(), fazer, false);
    }
    for (nome, estado) in saude["bancos"].as_object().into_iter().flatten() {
        if let Some(erro) = estado.as_str().filter(|e| *e != "ok") {
            por(
                &mut v,
                &format!("O arquivo de dados {nome} não abre"),
                erro.to_string(),
                "Restaurar o último backup, com o seu sim.",
                false,
            );
        }
    }
    let conta = |campo: &str| saude["vigia"][campo].as_u64().unwrap_or(0);
    if conta("travamentos") > 0 {
        let pior = conta("pior_atraso_ms") as f64 / 1000.0;
        por(
            &mut v,
            "O zylos ficou travado por alguns instantes",
            format!(
                "Travamentos desde que o zylos abriu: {}; o pior durou {pior:.1} s",
                conta("travamentos")
            ),
            "Reiniciar o zylos se ele continuar lento.",
            true,
        );
    }
    if conta("sem_folego") > 0 {
        por(
            &mut v,
            SEM_FOLEGO,
            format!("Atrasos do computador: {}", conta("sem_folego")),
            "Fechar os programas pesados que estiverem abertos.",
            false,
        );
    }
    for c in saude["componentes"].as_array().into_iter().flatten() {
        let (nome, estado) = (
            c["nome"].as_str().unwrap_or(""),
            c["estado"].as_str().unwrap_or(""),
        );
        if !matches!(estado, "falhou" | "degradado")
            || nome.starts_with("banco")
            || nome == "vigia"
            || saude["verificacoes"].get(nome).is_some()
        {
            continue;
        }
        por(
            &mut v,
            &format!("A parte \"{nome}\" do zylos está com problema"),
            c["detalhe"].as_str().unwrap_or(estado).to_string(),
            "Ver essa parte na tela de saúde do zylos.",
            nome.starts_with("cerebro:"),
        );
    }
    for (trechos, causa, fazer, reiniciar) in PADROES {
        let achado = grupos.iter().find(|g| {
            let t = g.texto.to_lowercase();
            trechos.iter().any(|p| contem(&t, p))
        });
        if let Some(g) = achado {
            por(&mut v, causa, prova(g), fazer, reiniciar);
        }
    }
    // Verificação que nunca rodou é instalação nova, não defeito; a que parou é.
    for (nome, c) in saude["verificacoes"].as_object().into_iter().flatten() {
        if c["severity"] == "Critical" && c["reason"] != "marcador_ausente" {
            por(
                &mut v,
                &format!("A rotina \"{nome}\" do zylos parou de rodar ou falhou"),
                c["detail"].as_str().unwrap_or("").to_string(),
                "Reiniciar o zylos. Se continuar, ver essa rotina na tela de saúde.",
                true,
            );
        }
    }
    if let (true, Some(g)) = (v.is_empty(), grupos.iter().find(|g| g.nivel == "ERROR")) {
        por(&mut v, SEM_CAUSA, prova(g), "Investigar esse erro.", false);
    }
    v
}

fn cortar(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// O texto para a pessoa: causa, prova, o que fazer e os erros mais repetidos.
pub fn laudo(hipoteses: &[Hipotese], grupos: &[Grupo], minutos: i64) -> String {
    let mut s = match hipoteses.split_first() {
        None => format!("Não achei a causa nos registros dos últimos {minutos} minutos.\n"),
        Some((h, outras)) => {
            let mut s = format!(
                "Causa provável: {}\nComo sei: {}\nO que fazer: {}\n",
                h.causa, h.evidencia, h.o_que_fazer
            );
            for o in outras.iter().take(2) {
                s.push_str(&format!("Também vi: {}\n", o.causa));
            }
            s
        }
    };
    if !grupos.is_empty() {
        s.push_str("Registros recentes:\n");
    }
    for g in grupos.iter().take(5) {
        s.push_str(&format!(
            "- [{}] {}: {} ({}x)\n",
            g.nivel,
            g.alvo,
            cortar(&g.texto, 200),
            g.vezes
        ));
    }
    cortar(s.trim_end(), 3000)
}

/// A saúde, os registros recentes e o computador, juntos.
async fn examinar(st: &ExecucoesState, minutos: i64) -> (Value, Vec<Grupo>, Vec<String>) {
    let saude = match st.seguranca.caixa.as_ref() {
        Some(c) => crate::saude::retrato(&c.store).await,
        None => Value::Null,
    };
    let desde = chrono::Utc::now() - chrono::Duration::minutes(minutos);
    let grupos = crate::avisos::agrupar(&crate::avisos::globais().desde(desde));
    let recursos = tokio::task::spawn_blocking(|| {
        use zylos_sandbox::recursos::{falta, ler, Limites};
        falta(&ler(), &Limites::do_ambiente())
    })
    .await
    .unwrap_or_default();
    (saude, grupos, recursos)
}

/// `soar.diagnosticar`: só lê. A resposta é o que o playbook usa nos blocos seguintes.
pub async fn diagnosticar(st: &ExecucoesState, minutos: i64) -> Value {
    let (saude, grupos, recursos) = examinar(st, minutos).await;
    let h = hipoteses(&saude, &grupos, &recursos);
    json!({
        "laudo": laudo(&h, &grupos, minutos),
        "causa": h.first().map(|x| x.causa.as_str()),
        "identificada": h.first().is_some_and(|x| x.causa != SEM_CAUSA),
        "reiniciar_ajuda": h.first().is_some_and(|x| x.reiniciar_ajuda),
        "hipoteses": h,
    })
}

/// Um reinício só vale depois deste tempo no ar: sem isso, o fluxo retomado depois do
/// reinício reiniciaria de novo, sem parar.
const MINIMO_NO_AR: Duration = Duration::from_secs(120);

/// `soar.reiniciar_zylos`: responde e só depois reinicia, para o fluxo terminar e ficar
/// registrado. Quem confere o sim da pessoa é o `soar_api::rodar_acao`.
pub fn reiniciar_em_seguida() -> Result<Value, String> {
    if crate::saude::no_ar_ha() < MINIMO_NO_AR {
        return Err("o zylos acabou de reiniciar; não vou reiniciar de novo agora".into());
    }
    crate::encerramento::pode_reiniciar()?;
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if let Err(e) = crate::encerramento::reiniciar() {
            tracing::error!(erro = %e, "o reinício aprovado não aconteceu");
        }
    });
    Ok(json!({"reiniciando": true}))
}

/// De quanto em quanto tempo a saúde é conferida, e quanto espera para repetir um aviso.
const RONDA: Duration = Duration::from_secs(10 * 60);
const REPETIR: Duration = Duration::from_secs(24 * 3600);
const PLAYBOOK: &str = "soar-zylos-doente";

/// A memória da ronda: o que já foi avisado e as contagens que a saúde só soma.
#[derive(Default)]
struct Ronda {
    avisadas: HashMap<String, Instant>,
    vigia: HashMap<&'static str, u64>,
}

impl Ronda {
    /// Troca as contagens do vigia, que valem desde que o zylos abriu, pelas desta ronda.
    fn so_o_novo(&mut self, saude: &mut Value) {
        for campo in ["travamentos", "sem_folego"] {
            let Some(total) = saude["vigia"][campo].as_u64() else {
                continue;
            };
            let antes = self.vigia.insert(campo, total).unwrap_or(0);
            saude["vigia"][campo] = json!(total.saturating_sub(antes));
        }
    }

    /// As causas graves que ainda não foram avisadas nas últimas 24 horas.
    fn a_avisar(&mut self, h: Vec<Hipotese>, agora: Instant) -> Vec<Hipotese> {
        self.avisadas
            .retain(|_, quando| agora.duration_since(*quando) < REPETIR);
        h.into_iter()
            .filter(|x| x.grave() && self.avisadas.insert(x.causa.clone(), agora).is_none())
            .collect()
    }
}

/// Grava o playbook na primeira vez. Quem o apagar não o recebe de volta.
fn instalar(st: &ExecucoesState, pasta: &std::path::Path) {
    let marca = pasta.join("aiops-instalado");
    if marca.exists() {
        return;
    }
    let fluxos = st.areas.fluxos.do_tenant(zylos_agente::TENANT_LOCAL);
    if fluxos.ler(PLAYBOOK, None).is_none() {
        let Some((_, f)) = crate::soar_api::modelos()
            .into_iter()
            .find(|(id, _)| id == PLAYBOOK)
        else {
            return;
        };
        let dono = crate::identidade::Identidade::local().dono;
        if let Err((_, e)) = fluxos.gravar(f, true, &dono) {
            tracing::warn!(erro = %e, "o playbook que cuida do zylos não foi instalado");
            return;
        }
    }
    if let Err(e) = std::fs::write(&marca, "") {
        tracing::warn!(erro = %e, "a marca do playbook que cuida do zylos não foi gravada");
    }
}

/// Liga a ronda e instala o playbook. `ZYLOS_AIOPS=0` desliga os dois.
pub fn ligar(st: &ExecucoesState) {
    if crate::bots_api::ambiente("ZYLOS_AIOPS").is_some_and(|v| v.trim() == "0") {
        return;
    }
    let st = st.clone();
    tokio::spawn(async move {
        let (s, pasta) = (
            st.clone(),
            zylos_pensar::casa_zylos(&crate::bots_api::ambiente),
        );
        let _ = tokio::task::spawn_blocking(move || instalar(&s, &pasta)).await;
        let mut ronda = Ronda::default();
        loop {
            tokio::time::sleep(RONDA).await;
            let (mut saude, grupos, recursos) = examinar(&st, 10).await;
            ronda.so_o_novo(&mut saude);
            let achadas = hipoteses(&saude, &grupos, &recursos);
            for h in ronda.a_avisar(achadas, Instant::now()) {
                if let Err(e) = abrir_incidente(&st, &h).await {
                    tracing::warn!(erro = %e, "o problema do zylos não virou incidente");
                    ronda.avisadas.remove(&h.causa);
                }
            }
        }
    });
}

async fn abrir_incidente(st: &ExecucoesState, h: &Hipotese) -> Result<(), String> {
    let corpo = json!({
        "titulo": format!("zylos com problema: {}", h.causa),
        "descricao": h.evidencia,
        "severidade": "alta",
        "categoria": "zylos_doente",
        "ativos": ["zylos"],
        "dados": h,
    });
    let inc = crate::soar_api::normalizar("sentinela", None, &corpo)?;
    crate::soar_api::receber(st, zylos_agente::TENANT_LOCAL, inc).await?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn grupo(nivel: &str, texto: &str, vezes: usize) -> Grupo {
        let agora = chrono::Utc::now();
        Grupo {
            nivel: nivel.into(),
            alvo: "zylos".into(),
            texto: texto.into(),
            vezes,
            primeiro: agora,
            ultimo: agora,
        }
    }

    fn causas(saude: Value, grupos: &[Grupo], recursos: &[&str]) -> Vec<String> {
        let r: Vec<String> = recursos.iter().map(|s| s.to_string()).collect();
        let h = hipoteses(&saude, grupos, &r);
        h.into_iter().map(|h| h.causa).collect()
    }

    #[test]
    fn disco_cheio_vem_antes_do_banco_e_nao_se_repete() {
        let c = causas(
            json!({"bancos": {"execucoes.db": "erro: lixo", "bom.db": "ok"}}),
            &[grupo("ERROR", "No space left on device", 3)],
            &["disco C: com 3% livre"],
        );
        assert_eq!(
            c,
            [
                "Falta espaço em disco",
                "O arquivo de dados execucoes.db não abre"
            ]
        );
    }

    #[test]
    fn numero_so_casa_inteiro() {
        assert!(causas(Value::Null, &[grupo("WARN", "status 401", 1)], &[])[0].contains("chave"));
        assert_eq!(
            causas(Value::Null, &[grupo("ERROR", "id 14013", 1)], &[]),
            ["Causa ainda não identificada"]
        );
    }

    #[test]
    fn travamento_pede_reinicio() {
        let s = json!({"vigia": {"travamentos": 2, "sem_folego": 1, "pior_atraso_ms": 9300}});
        let h = hipoteses(&s, &[], &[]);
        assert_eq!(h.len(), 2);
        assert!(h[0].reiniciar_ajuda && h[0].evidencia.contains("9.3 s"));
    }

    #[test]
    fn parte_degradada_aparece_com_o_detalhe() {
        let s = json!({"componentes": [
            {"nome": "cerebro:memoria", "estado": "degradado", "detalhe": "caiu"},
            {"nome": "backup", "estado": "ok"},
        ]});
        let h = hipoteses(&s, &[], &[]);
        assert_eq!((h.len(), h[0].evidencia.as_str()), (1, "caiu"));
        assert!(h[0].reiniciar_ajuda);
    }

    #[test]
    fn rotina_que_nunca_rodou_nao_e_defeito_e_a_que_parou_e() {
        let rotina = |razao: &str| {
            json!({
                "verificacoes": {"backup": {"severity": "Critical", "reason": razao, "detail": "há 9 dias"}},
                "componentes": [{"nome": "backup", "estado": "falhou"}],
            })
        };
        assert!(hipoteses(&rotina("marcador_ausente"), &[], &[]).is_empty());
        let h = hipoteses(&rotina("verificacao_parou"), &[], &[]);
        assert_eq!((h.len(), h[0].evidencia.as_str()), (1, "há 9 dias"));
    }

    #[test]
    fn laudo_diz_quando_nao_sabe_e_tem_tamanho_certo() {
        assert!(hipoteses(&Value::Null, &[], &[]).is_empty());
        assert!(laudo(&[], &[], 30).contains("Não achei a causa"));
        let g = vec![grupo("ERROR", &"çã".repeat(5000), 1); 9];
        let t = laudo(&hipoteses(&Value::Null, &g, &[]), &g, 30);
        assert!(t.chars().count() <= 3000 && t.contains("Causa ainda não identificada"));
    }

    #[test]
    fn a_ronda_nao_repete_o_aviso_nem_conta_travamento_antigo() {
        let mut r = Ronda::default();
        let agora = Instant::now();
        let mut ver = |travamentos: u64, quando: Instant| {
            let mut s = json!({"vigia": {"travamentos": travamentos, "pior_atraso_ms": 9000}});
            r.so_o_novo(&mut s);
            r.a_avisar(hipoteses(&s, &[], &[]), quando).len()
        };
        assert_eq!(ver(1, agora), 1);
        assert_eq!(ver(2, agora), 0, "já avisou hoje");
        let amanha = agora + REPETIR;
        assert_eq!(ver(2, amanha), 0, "nada novo travou");
        assert_eq!(ver(3, amanha), 1);
    }

    #[test]
    fn o_que_passa_sozinho_nao_vira_aviso() {
        let g = [
            grupo("WARN", "status 429", 1),
            grupo("ERROR", "connection refused", 1),
        ];
        let h = hipoteses(&Value::Null, &g, &[]);
        assert_eq!(h.len(), 2);
        assert!(Ronda::default().a_avisar(h, Instant::now()).is_empty());
    }
}
