//! F100: o agente que cuida do próprio zylos (AIOps). [`ligar`] confere a saúde de tempos em
//! tempos e abre um incidente quando acha um problema grave; o playbook `soar-zylos-doente`
//! usa [`diagnosticar`] para dizer a causa e avisa. O que travou ele reinicia sozinho
//! ([`reiniciar_travado`]), com limite e aviso depois; quando reiniciar só talvez ajude, pede o
//! sim antes de [`reiniciar_em_seguida`]. Gateway que parou de responder é com o daemon.
//!
//! A causa sai sem modelo de IA: [`hipoteses`] e [`laudo`] são puras. A ordem é a da importância: disco cheio explica banco com erro, e
//! não o contrário.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::avisos::{Aviso, Grupo};
use crate::execucoes_api::ExecucoesState;

/// Uma causa possível, com a prova e o que fazer, em português para quem não programa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hipotese {
    pub causa: String,
    pub evidencia: String,
    pub o_que_fazer: String,
    /// Reiniciar o zylos costuma resolver?
    pub reiniciar_ajuda: bool,
    /// Há algo travado agora? Só isso reinicia sem perguntar.
    pub travou: bool,
}

/// Quantas vezes o sinal tem de aparecer para valer como travado: um tropeço passa sozinho.
const VEZES_TRAVADO: u64 = 3;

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

/// O que reiniciar faz por uma causa.
#[derive(Clone, Copy, PartialEq)]
enum Reinicio {
    NaoAjuda,
    Ajuda,
    Travou,
}

fn por(
    v: &mut Vec<Hipotese>,
    causa: &str,
    evidencia: String,
    o_que_fazer: &str,
    reinicio: Reinicio,
) {
    if v.iter().all(|h| h.causa != causa) {
        v.push(Hipotese {
            causa: causa.into(),
            evidencia,
            o_que_fazer: o_que_fazer.into(),
            reiniciar_ajuda: reinicio != Reinicio::NaoAjuda,
            travou: reinicio == Reinicio::Travou,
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
    use Reinicio::{Ajuda, NaoAjuda, Travou};
    let se_travou = |vezes: u64| {
        if vezes >= VEZES_TRAVADO {
            Travou
        } else {
            Ajuda
        }
    };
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
        por(&mut v, causa, frase.clone(), fazer, NaoAjuda);
    }
    for (nome, estado) in saude["bancos"].as_object().into_iter().flatten() {
        if let Some(erro) = estado.as_str().filter(|e| *e != "ok") {
            por(
                &mut v,
                &format!("O arquivo de dados {nome} não abre"),
                erro.to_string(),
                "Restaurar o último backup, com o seu sim.",
                NaoAjuda,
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
            se_travou(conta("travamentos")),
        );
    }
    if conta("sem_folego") > 0 {
        por(
            &mut v,
            SEM_FOLEGO,
            format!("Atrasos do computador: {}", conta("sem_folego")),
            "Fechar os programas pesados que estiverem abertos.",
            NaoAjuda,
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
            if nome.starts_with("cerebro:") {
                Ajuda
            } else {
                NaoAjuda
            },
        );
    }
    for (trechos, causa, fazer, reiniciar) in PADROES {
        let achado = grupos.iter().find(|g| {
            let t = g.texto.to_lowercase();
            trechos.iter().any(|p| contem(&t, p))
        });
        if let Some(g) = achado {
            let reinicio = if reiniciar {
                se_travou(g.vezes as u64)
            } else {
                NaoAjuda
            };
            por(&mut v, causa, prova(g), fazer, reinicio);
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
                if c["reason"] == "verificacao_parou" {
                    Travou
                } else {
                    Ajuda
                },
            );
        }
    }
    if let (true, Some(g)) = (v.is_empty(), grupos.iter().find(|g| g.nivel == "ERROR")) {
        por(
            &mut v,
            SEM_CAUSA,
            prova(g),
            "Investigar esse erro.",
            NaoAjuda,
        );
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
async fn examinar(st: &ExecucoesState, minutos: i64) -> (Value, Vec<Aviso>, Vec<String>) {
    let saude = match st.seguranca.caixa.as_ref() {
        Some(c) => crate::saude::retrato(&c.store).await,
        None => Value::Null,
    };
    let desde = chrono::Utc::now() - chrono::Duration::minutes(minutos);
    let avisos = crate::avisos::globais().desde(desde);
    let recursos = tokio::task::spawn_blocking(|| {
        use zylos_sandbox::recursos::{falta, ler, Limites};
        falta(&ler(), &Limites::do_ambiente())
    })
    .await
    .unwrap_or_default();
    (saude, avisos, recursos)
}

/// O que está travado agora. Registro de antes de o zylos abrir não conta: o reinício já
/// passou por cima dele.
fn travado_agora(saude: &Value, avisos: &[Aviso], recursos: &[String]) -> Option<Hipotese> {
    let abriu = chrono::Utc::now()
        - chrono::Duration::from_std(crate::saude::no_ar_ha()).unwrap_or_default();
    let desta_vez: Vec<Aviso> = avisos.iter().filter(|a| a.em >= abriu).cloned().collect();
    let h = hipoteses(saude, &crate::avisos::agrupar(&desta_vez), recursos);
    h.into_iter().next().filter(|h| h.travou)
}

/// `soar.diagnosticar`: só lê. A resposta é o que o playbook usa nos blocos seguintes.
pub async fn diagnosticar(st: &ExecucoesState, minutos: i64) -> Value {
    let (mut saude, avisos, recursos) = examinar(st, minutos).await;
    descontar(&mut saude, &vigia_antes());
    let grupos = crate::avisos::agrupar(&avisos);
    let h = hipoteses(&saude, &grupos, &recursos);
    let pode = crate::encerramento::pode_reiniciar().is_ok();
    let sozinho = pode
        && travado_agora(&saude, &avisos, &recursos).is_some()
        && Reinicios::ler(&arquivo_reinicios())
            .is_ok_and(|r| r.cabe_mais_um(chrono::Utc::now()).is_ok());
    json!({
        "laudo": laudo(&h, &grupos, minutos),
        "causa": h.first().map(|x| x.causa.as_str()),
        "identificada": h.first().is_some_and(|x| x.causa != SEM_CAUSA),
        "reiniciar_ajuda": pode && h.first().is_some_and(|x| x.reiniciar_ajuda),
        "reinicia_sozinho": sozinho,
        "hipoteses": h,
    })
}

/// Reinícios sem perguntar: no máximo 2 em 24 horas, com 1 hora entre eles. Passou disso,
/// reiniciar não está resolvendo, e o playbook volta a pedir o sim.
const MAX_POR_DIA: usize = 2;
const ENTRE_REINICIOS: chrono::Duration = chrono::Duration::hours(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReinicioFeito {
    em: DateTime<Utc>,
    causa: String,
    /// A pessoa já soube, depois que o zylos voltou?
    avisado: bool,
}

impl ReinicioFeito {
    fn falta_avisar(&self, agora: DateTime<Utc>) -> bool {
        !self.avisado && agora - self.em < chrono::Duration::hours(24)
    }
}

/// Os reinícios sem perguntar das últimas 24 horas, em arquivo: o limite vale depois deles.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Reinicios(Vec<ReinicioFeito>);

fn arquivo_reinicios() -> PathBuf {
    zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("aiops-reinicios.json")
}

impl Reinicios {
    /// Arquivo ilegível é erro: sem saber quantos já houve, não se reinicia sozinho.
    fn ler(arquivo: &Path) -> Result<Self, String> {
        match std::fs::read(arquivo) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }

    fn gravar(&self, arquivo: &Path) -> Result<(), String> {
        let novo = arquivo.with_extension("novo");
        let corpo = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::write(&novo, corpo)
            .and_then(|()| std::fs::rename(&novo, arquivo))
            .map_err(|e| format!("não deu para anotar o reinício: {e}"))
    }

    fn cabe_mais_um(&self, agora: DateTime<Utc>) -> Result<(), String> {
        let hoje = || {
            self.0
                .iter()
                .filter(move |r| agora - r.em < chrono::Duration::hours(24))
        };
        if hoje().count() >= MAX_POR_DIA || hoje().any(|r| agora - r.em < ENTRE_REINICIOS) {
            return Err("o zylos já reiniciou sozinho há pouco; agora só com o seu sim".into());
        }
        Ok(())
    }
}

/// O que ele fez sozinho nas últimas 24 horas, para o relatório diário.
pub(crate) struct Cuidados {
    /// Quando reiniciou o zylos e a causa.
    pub reinicios: Vec<(DateTime<Utc>, String)>,
    /// Quando achou um problema e a causa, fora os que já viraram reinício.
    pub problemas: Vec<(DateTime<Utc>, String)>,
}

/// `None` com ele desligado.
pub(crate) fn cuidados_do_dia(
    incidentes: &crate::soar_api::Incidentes,
    agora: DateTime<Utc>,
) -> Option<Result<Cuidados, String>> {
    ligado().then(|| {
        let feitos = Reinicios::ler(&arquivo_reinicios())?;
        let lista = incidentes.todos(zylos_agente::TENANT_LOCAL)?;
        Ok(juntar_cuidados(feitos, &lista, agora))
    })
}

fn juntar_cuidados(feitos: Reinicios, incidentes: &[Value], agora: DateTime<Utc>) -> Cuidados {
    let hoje = |em: &DateTime<Utc>| agora - *em < chrono::Duration::hours(24);
    let reinicios: Vec<_> = feitos
        .0
        .into_iter()
        .filter(|r| hoje(&r.em))
        .map(|r| (r.em, r.causa))
        .collect();
    let problemas = incidentes
        .iter()
        .filter(|i| i["categoria"] == CATEGORIA)
        .filter_map(|i| {
            let em = i["recebido_em"].as_str()?.parse().ok()?;
            Some((em, i["dados"]["causa"].as_str()?.to_string()))
        })
        // Só o reinício feito depois cobre o problema: se ele voltou, tem de aparecer.
        .filter(|(em, causa)| hoje(em) && !reinicios.iter().any(|(r, c)| c == causa && r >= em))
        .collect();
    Cuidados {
        reinicios,
        problemas,
    }
}

/// `soar.reiniciar_travado`: reinicia sem perguntar, como a pessoa escolheu, só o que travou.
/// Confere tudo de novo aqui, porque qualquer fluxo pode chamar esta ação.
pub async fn reiniciar_travado(st: &ExecucoesState) -> Result<Value, String> {
    static UM_POR_VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _vez = UM_POR_VEZ.lock().await;
    pode_agora()?;
    let (mut saude, avisos, recursos) = examinar(st, 30).await;
    descontar(&mut saude, &vigia_antes());
    let h = travado_agora(&saude, &avisos, &recursos)
        .ok_or("nada está travado agora; para reiniciar mesmo assim, só com o seu sim")?;
    let (arquivo, agora) = (arquivo_reinicios(), Utc::now());
    let mut feitos = Reinicios::ler(&arquivo)?;
    feitos.cabe_mais_um(agora)?;
    feitos
        .0
        .retain(|r| agora - r.em < chrono::Duration::hours(24));
    feitos.0.push(ReinicioFeito {
        em: agora,
        causa: h.causa,
        avisado: false,
    });
    // Anota antes: se não der para anotar, o limite não valeria depois.
    feitos.gravar(&arquivo)?;
    reiniciar_em_seguida()
}

/// Conta à pessoa, depois que o zylos voltou, o reinício que ela não aprovou na hora. Tenta por
/// 24 horas. Sem Telegram não é defeito: por isso a falha é `info`, que não entra no laudo.
async fn avisar_reinicios(st: &ExecucoesState) {
    let arquivo = arquivo_reinicios();
    let Ok(mut feitos) = Reinicios::ler(&arquivo) else {
        return;
    };
    let mut mudou = false;
    for r in feitos.0.iter_mut().filter(|r| r.falta_avisar(Utc::now())) {
        let hora = r.em.with_timezone(&chrono::Local).format("%H:%M");
        let texto = format!(
            "O zylos travou, e eu o reiniciei sozinho às {hora}. Ele já voltou.\nCausa provável: {}\nSe travar de novo, reinicio sozinho no máximo {MAX_POR_DIA} vezes em 24 horas; depois disso, pergunto antes.",
            r.causa
        );
        match crate::soar_api::avisar(st, zylos_agente::TENANT_LOCAL, &json!({"texto": texto}))
            .await
        {
            Ok(_) => (r.avisado, mudou) = (true, true),
            Err(e) => tracing::info!(erro = %e, "o aviso do reinício não saiu; tento de novo"),
        }
    }
    if mudou {
        if let Err(e) = feitos.gravar(&arquivo) {
            tracing::warn!(erro = %e, "o aviso do reinício saiu, mas não ficou anotado");
        }
    }
}

/// Um reinício só vale depois deste tempo no ar: sem isso, o fluxo retomado depois do
/// reinício reiniciaria de novo, sem parar.
const MINIMO_NO_AR: Duration = Duration::from_secs(120);

fn pode_agora() -> Result<(), String> {
    if crate::saude::no_ar_ha() < MINIMO_NO_AR {
        return Err("o zylos acabou de reiniciar; não vou reiniciar de novo agora".into());
    }
    crate::encerramento::pode_reiniciar()
}

/// `soar.reiniciar_zylos`: responde e só depois reinicia, para o fluxo terminar e ficar
/// registrado. Quem confere o sim da pessoa é o `soar_api::rodar_acao`.
pub fn reiniciar_em_seguida() -> Result<Value, String> {
    pode_agora()?;
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if let Err(e) = crate::encerramento::reiniciar() {
            tracing::error!(erro = %e, "o reinício não aconteceu");
        }
    });
    Ok(json!({"reiniciando": true}))
}

/// De quanto em quanto tempo a saúde é conferida, e quanto espera para repetir um aviso.
const RONDA: Duration = Duration::from_secs(10 * 60);
const REPETIR: Duration = Duration::from_secs(24 * 3600);
const PLAYBOOK: &str = "soar-zylos-doente";
const CATEGORIA: &str = "zylos_doente";

/// A memória da ronda: o que já foi avisado e as contagens que a saúde só soma.
#[derive(Default)]
struct Ronda {
    avisadas: HashMap<(String, bool), Instant>,
    vigia: Contagens,
}

/// O tropeço que depois vira travamento avisa de novo: aí o zylos reinicia sozinho.
fn chave(h: &Hipotese) -> (String, bool) {
    (h.causa.clone(), h.travou)
}

/// As contagens do vigia na conferência anterior à última: o que passa delas é recente.
static VIGIA_ANTES: Mutex<Contagens> = Mutex::new(Contagens::new());
type Contagens = BTreeMap<&'static str, u64>;
const CONTAGENS: [&str; 2] = ["travamentos", "sem_folego"];

fn vigia_antes() -> Contagens {
    VIGIA_ANTES
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone()
}

/// Troca as contagens do vigia, que valem desde que o zylos abriu, pelas que vieram depois.
fn descontar(saude: &mut Value, antes: &Contagens) {
    for campo in CONTAGENS {
        if let Some(total) = saude["vigia"][campo].as_u64() {
            let antes = antes.get(campo).copied().unwrap_or(0);
            saude["vigia"][campo] = json!(total.saturating_sub(antes));
        }
    }
}

impl Ronda {
    /// Deixa só o que é desta ronda e guarda as contagens para a próxima.
    fn so_o_novo(&mut self, saude: &mut Value) {
        let totais = CONTAGENS
            .into_iter()
            .filter_map(|c| Some((c, saude["vigia"][c].as_u64()?)))
            .collect();
        descontar(saude, &self.vigia);
        self.vigia = totais;
    }

    /// As causas graves que ainda não foram avisadas nas últimas 24 horas.
    fn a_avisar(&mut self, h: Vec<Hipotese>, agora: Instant) -> Vec<Hipotese> {
        self.avisadas
            .retain(|_, quando| agora.duration_since(*quando) < REPETIR);
        h.into_iter()
            .filter(|x| x.grave() && self.avisadas.insert(chave(x), agora).is_none())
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

fn ligado() -> bool {
    crate::bots_api::ambiente("ZYLOS_AIOPS").is_none_or(|v| v.trim() != "0")
}

/// Liga a ronda e instala o playbook. `ZYLOS_AIOPS=0` desliga os dois.
pub fn ligar(st: &ExecucoesState) {
    if !ligado() {
        return;
    }
    let st = st.clone();
    tokio::spawn(async move {
        let (s, pasta) = (
            st.clone(),
            zylos_pensar::casa_zylos(&crate::bots_api::ambiente),
        );
        let _ = tokio::task::spawn_blocking(move || instalar(&s, &pasta)).await;
        avisar_reinicios(&st).await;
        let mut ronda = Ronda::default();
        // Abrir o zylos pesa: o que travou na partida não conta como travado depois.
        tokio::time::sleep(MINIMO_NO_AR).await;
        ronda.so_o_novo(&mut json!({"vigia": crate::saude::vigia_json()}));
        *VIGIA_ANTES.lock().unwrap_or_else(|p| p.into_inner()) = ronda.vigia.clone();
        loop {
            tokio::time::sleep(RONDA).await;
            avisar_reinicios(&st).await;
            let (mut saude, avisos, recursos) = examinar(&st, 10).await;
            *VIGIA_ANTES.lock().unwrap_or_else(|p| p.into_inner()) = ronda.vigia.clone();
            ronda.so_o_novo(&mut saude);
            let achadas = hipoteses(&saude, &crate::avisos::agrupar(&avisos), &recursos);
            for h in ronda.a_avisar(achadas, Instant::now()) {
                if let Err(e) = abrir_incidente(&st, &h).await {
                    tracing::warn!(erro = %e, "o problema do zylos não virou incidente");
                    ronda.avisadas.remove(&chave(&h));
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
        "categoria": CATEGORIA,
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
    fn cuidados_do_dia_nao_repetem_o_que_virou_reinicio() {
        let agora = Utc::now();
        let ha = |h: i64| agora - chrono::Duration::hours(h);
        let feito = |h, causa: &str| ReinicioFeito {
            em: ha(h),
            causa: causa.into(),
            avisado: true,
        };
        let inc = |h, categoria: &str, causa: &str| json!({"categoria": categoria, "recebido_em": ha(h).to_rfc3339(), "dados": {"causa": causa}});
        let c = juntar_cuidados(
            Reinicios(vec![feito(2, "travou"), feito(30, "velho")]),
            &[
                inc(1, CATEGORIA, "travou"),
                inc(3, CATEGORIA, "travou"),
                inc(3, CATEGORIA, "disco"),
                inc(4, "falha_ci", "outro"),
                inc(30, CATEGORIA, "velho"),
            ],
            agora,
        );
        assert_eq!(c.reinicios, [(ha(2), "travou".to_string())]);
        // O "travou" de 3 h atrás virou o reinício; o de 1 h atrás é a volta dele.
        assert_eq!(
            c.problemas,
            [(ha(1), "travou".to_string()), (ha(3), "disco".to_string())]
        );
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
    fn so_reinicia_sozinho_o_que_travou() {
        let travou = |saude: Value, g: &[Grupo]| hipoteses(&saude, g, &[])[0].travou;
        let lento = |n: u64| json!({"vigia": {"travamentos": n}});
        assert!(!travou(lento(2), &[]) && travou(lento(3), &[]));
        let preso = |n| [grupo("ERROR", "database is locked", n)];
        assert!(!travou(Value::Null, &preso(1)) && travou(Value::Null, &preso(3)));
        let rotina = |razao: &str| json!({"verificacoes": {"backup": {"severity": "Critical", "reason": razao}}});
        assert!(travou(rotina("verificacao_parou"), &[]));
        assert!(
            !travou(rotina("verificacao_falhou"), &[]),
            "falhar não é travar"
        );
        assert!(!travou(Value::Null, &[grupo("ERROR", "no space left", 9)]));
    }

    #[test]
    fn registro_de_antes_de_abrir_nao_conta_como_travado() {
        let aviso = |em| Aviso {
            em,
            nivel: "ERROR".into(),
            alvo: "zylos".into(),
            texto: "database is locked".into(),
        };
        crate::saude::no_ar_ha();
        let velho = Utc::now() - chrono::Duration::days(1);
        assert!(travado_agora(&Value::Null, &vec![aviso(velho); 5], &[]).is_none());
        let depois = Utc::now() + chrono::Duration::seconds(1);
        assert!(travado_agora(&Value::Null, &vec![aviso(depois); 5], &[]).is_some());
    }

    #[test]
    fn reinicio_sozinho_tem_limite_que_sobrevive_ao_reinicio() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("r.json");
        let agora = Utc::now();
        let ha = |horas: i64| ReinicioFeito {
            em: agora - chrono::Duration::hours(horas),
            causa: "x".into(),
            avisado: true,
        };
        let cabe = |feitos: Vec<ReinicioFeito>| {
            Reinicios(feitos).gravar(&arquivo).unwrap();
            Reinicios::ler(&arquivo)
                .unwrap()
                .cabe_mais_um(agora)
                .is_ok()
        };
        assert!(Reinicios::ler(&arquivo)
            .unwrap()
            .cabe_mais_um(agora)
            .is_ok());
        assert!(!cabe(vec![ha(0)]), "1 hora entre um e outro");
        assert!(cabe(vec![ha(2)]));
        assert!(!cabe(vec![ha(5), ha(2)]), "dois por dia");
        assert!(cabe(vec![ha(30), ha(2)]));
        let sem_aviso = |horas| ReinicioFeito {
            avisado: false,
            ..ha(horas)
        };
        assert!(sem_aviso(1).falta_avisar(agora) && !ha(1).falta_avisar(agora));
        assert!(
            !sem_aviso(25).falta_avisar(agora),
            "aviso velho não serve mais"
        );
        std::fs::write(&arquivo, "lixo").unwrap();
        assert!(Reinicios::ler(&arquivo).is_err());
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
        assert_eq!(ver(5, agora), 1, "agora travou");
        let amanha = agora + REPETIR;
        assert_eq!(ver(5, amanha), 0, "nada novo travou");
        assert_eq!(ver(6, amanha), 1);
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
