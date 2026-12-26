//! Processos em segundo plano (F37.14).
//!
//! Um comando longo (hoje, `testes.rodar`) que passa do tempo de espera não prende o agente:
//! continua rodando aqui, ligado à execução que o abriu. Cada linha de saída fica guardada
//! (as últimas [`MAX_LINHAS`]); antes de cada volta, o laço do agente entrega ao modelo as
//! linhas novas e o fim de cada processo ([`novidades`]). O agente também lê, espera e para
//! com `processo.ler`, `processo.parar` e `processo.listar`, e a pessoa vê e para pela API.
//!
//! O processo morre quando passa do tempo-limite dele, quando a execução é cancelada ou
//! quando ela termina ([`parar_todos`]).

use std::collections::{HashMap, VecDeque};
use std::process::Stdio;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::{mpsc::UnboundedSender, Notify};
use tokio_util::sync::CancellationToken;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Linhas guardadas por processo (as mais velhas saem).
pub const MAX_LINHAS: usize = 5000;
/// Maior linha guardada, em caracteres.
pub const MAX_LINHA: usize = 2000;
/// Processos rodando ao mesmo tempo numa execução.
pub const MAX_RODANDO: usize = 4;
/// Linhas novas entregues ao modelo por processo, a cada volta.
pub const LINHAS_POR_VOLTA: usize = 40;
/// Quanto tempo um processo que terminou fica na lista.
const GUARDA_TERMINADO: chrono::TimeDelta = chrono::TimeDelta::hours(1);

/// Um processo em segundo plano.
pub struct Processo {
    pub id: String,
    pub execucao: String,
    pub tenant: Option<String>,
    /// O bot que abriu.
    pub bot: Option<String>,
    /// O que roda, para mostrar (`cargo test`).
    pub comando: String,
    pub inicio: DateTime<Utc>,
    /// A porta em 127.0.0.1, se for um serviço (F80.5).
    pub porta: Option<u16>,
    /// Continua depois do fim da execução, porque a pessoa aprovou assim.
    pub manter: bool,
    estado: Mutex<Estado>,
    mudou: Notify,
    parar: CancellationToken,
}

#[derive(Default)]
struct Estado {
    linhas: VecDeque<String>,
    /// Número (desde o começo) da primeira linha guardada.
    primeira: u64,
    /// Até onde o agente já viu.
    vistas: u64,
    fim: Option<Fim>,
    /// O fim já foi contado ao agente.
    fim_avisado: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fim {
    pub codigo: Option<i32>,
    /// `terminou`, `tempo` (passou do limite), `parado` ou `erro`.
    pub como: &'static str,
    pub em: DateTime<Utc>,
}

/// Resumo para listas e para a API.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resumo {
    pub id: String,
    pub execucao: String,
    pub comando: String,
    pub inicio: DateTime<Utc>,
    pub rodando: bool,
    pub linhas: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fim: Option<Fim>,
    /// As últimas linhas (até 5).
    pub ultimas: Vec<String>,
}

/// O que um processo fez, para quem está de fora da execução (os gatilhos, F78.13).
#[derive(Clone)]
pub struct Aviso {
    pub processo: Arc<Processo>,
    pub fato: Fato,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fato {
    Escreveu(String),
    Terminou(Fim),
}

static OUVINTE: OnceLock<UnboundedSender<Aviso>> = OnceLock::new();

/// Liga o único ouvinte dos avisos; sem ouvinte nada é guardado. `false` = já havia um.
pub fn ouvir(tx: UnboundedSender<Aviso>) -> bool {
    OUVINTE.set(tx).is_ok()
}

static REGISTRO: LazyLock<Mutex<HashMap<String, Arc<Processo>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn registro() -> std::sync::MutexGuard<'static, HashMap<String, Arc<Processo>>> {
    REGISTRO.lock().unwrap_or_else(|e| e.into_inner())
}

impl Processo {
    fn estado(&self) -> std::sync::MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn avisar(self: &Arc<Self>, fato: Fato) {
        if let Some(tx) = OUVINTE.get() {
            // Só falha se o ouvinte acabou, e aí não há a quem avisar.
            let _ = tx.send(Aviso {
                processo: self.clone(),
                fato,
            });
        }
    }

    fn empurrar(self: &Arc<Self>, linha: String) {
        let linha = if linha.chars().count() > MAX_LINHA {
            let mut l: String = linha.chars().take(MAX_LINHA).collect();
            l.push_str(" [linha cortada]");
            l
        } else {
            linha
        };
        self.avisar(Fato::Escreveu(linha.clone()));
        let mut s = self.estado();
        s.linhas.push_back(linha);
        if s.linhas.len() > MAX_LINHAS {
            s.linhas.pop_front();
            s.primeira += 1;
        }
        drop(s);
        self.mudou.notify_waiters();
    }

    /// Guarda uma linha de saída (de uma barra de progresso, só o último quadro).
    #[cfg(feature = "codigo")]
    pub(crate) fn linha(self: &Arc<Self>, linha: &str) {
        self.empurrar(ultimo_quadro(linha).to_string());
    }

    #[cfg(feature = "codigo")]
    pub(crate) async fn pediram_para_parar(&self) {
        self.parar.cancelled().await;
    }

    pub(crate) fn terminar(self: &Arc<Self>, codigo: Option<i32>, como: &'static str) {
        let mut s = self.estado();
        if s.fim.is_none() {
            let fim = Fim {
                codigo,
                como,
                em: Utc::now(),
            };
            s.fim = Some(fim.clone());
            self.avisar(Fato::Terminou(fim));
        }
        drop(s);
        self.mudou.notify_waiters();
    }

    pub fn rodando(&self) -> bool {
        self.estado().fim.is_none()
    }

    pub fn fim(&self) -> Option<Fim> {
        self.estado().fim.clone()
    }

    /// Pede para parar (o processo morre logo depois).
    pub fn parar(&self) {
        self.parar.cancel();
    }

    /// Espera o fim por até `limite`. `true` = terminou.
    pub async fn esperar(&self, limite: Duration) -> bool {
        let prazo = tokio::time::Instant::now() + limite;
        loop {
            let avisado = self.mudou.notified();
            tokio::pin!(avisado);
            avisado.as_mut().enable();
            if !self.rodando() {
                return true;
            }
            if tokio::time::timeout_at(prazo, avisado).await.is_err() {
                return !self.rodando();
            }
        }
    }

    /// Toda a saída guardada (para o resultado de quem esperou até o fim).
    pub fn saida(&self) -> String {
        let s = self.estado();
        let mut t = String::new();
        if s.primeira > 0 {
            t.push_str(&format!("[{} linhas antigas descartadas]\n", s.primeira));
        }
        for l in &s.linhas {
            t.push_str(l);
            t.push('\n');
        }
        t
    }

    /// Marca tudo como visto pelo agente (quem esperou até o fim já recebeu a saída).
    pub fn marcar_visto(&self) {
        let mut s = self.estado();
        s.vistas = s.primeira + s.linhas.len() as u64;
        s.fim_avisado = s.fim.is_some();
    }

    /// As linhas que o agente ainda não viu (até `max`, as últimas) e quantas ficaram de fora.
    pub fn novas(&self, max: usize) -> (Vec<String>, u64) {
        let mut s = self.estado();
        let total = s.primeira + s.linhas.len() as u64;
        let desde = s.vistas.max(s.primeira);
        let n = (total - desde) as usize;
        let pular = n.saturating_sub(max);
        let inicio = (desde - s.primeira) as usize + pular;
        let v: Vec<String> = s.linhas.iter().skip(inicio).cloned().collect();
        let perdidas = (desde - s.vistas.min(desde)) + pular as u64;
        s.vistas = total;
        (v, perdidas)
    }

    pub fn resumo(&self) -> Resumo {
        let s = self.estado();
        Resumo {
            id: self.id.clone(),
            execucao: self.execucao.clone(),
            comando: self.comando.clone(),
            inicio: self.inicio,
            rodando: s.fim.is_none(),
            linhas: s.primeira + s.linhas.len() as u64,
            fim: s.fim.clone(),
            ultimas: s
                .linhas
                .iter()
                .skip(s.linhas.len().saturating_sub(5))
                .cloned()
                .collect(),
        }
    }
}

/// O que sobra na tela de uma linha redesenhada com `\r` (barra de progresso).
fn ultimo_quadro(linha: &str) -> &str {
    linha
        .split('\r')
        .rfind(|quadro| !quadro.trim().is_empty())
        .unwrap_or("")
}

async fn ler_linhas(p: Arc<Processo>, r: impl AsyncRead + Unpin) {
    let mut l = BufReader::new(r).lines();
    while let Ok(Some(linha)) = l.next_line().await {
        p.empurrar(ultimo_quadro(&linha).to_string());
    }
}

fn limpar_velhos(r: &mut HashMap<String, Arc<Processo>>) {
    let agora = Utc::now();
    r.retain(|_, p| p.fim().is_none_or(|f| agora - f.em < GUARDA_TERMINADO));
}

/// Quanto as linhas que faltam esperam depois de o processo principal sair (F65.1).
const FECHO_ORFAOS: Duration = Duration::from_millis(150);

/// Abre `c` em segundo plano, ligado à execução de `ctx`. Morre no `limite`, no cancelamento
/// da execução ou em [`parar_todos`].
pub fn iniciar(
    c: Command,
    comando: impl Into<String>,
    ctx: &Contexto,
    limite: Duration,
) -> Result<Arc<Processo>, ErroFerramenta> {
    iniciar_segurando(c, comando, ctx, limite, None)
}

/// Uma vaga de processo pesado (F65.2): fica com o processo até ele terminar.
pub type Guarda = Box<dyn Send>;

/// Espera uma vaga de processo pesado da máquina (F65.2), desistindo se a execução for
/// cancelada. Sem a feature `codigo` não há limite.
pub async fn vaga_pesada(rotulo: String, ctx: &Contexto) -> Result<Option<Guarda>, ErroFerramenta> {
    #[cfg(feature = "codigo")]
    {
        use zylos_sandbox::pesados::ErroVaga;
        use zylos_sandbox::recursos::{falta, ler, Limites};
        let faltas = falta(&ler(), &Limites::do_ambiente());
        if !faltas.is_empty() {
            ctx.avisar(format!(
                "trabalho pesado vai esperar: {}",
                faltas.join("; ")
            ));
        }
        tokio::select! {
        v = zylos_sandbox::pesados::vaga(rotulo) => match v {
        Ok(v) => Ok(Some(Box::new(v) as Guarda)),
        Err(ErroVaga::Pasta(e)) => {
        // Pasta das vagas inacessível: não trava o trabalho por isso.
         tracing::warn!("sem vaga de processo pesado: {e}");
        Ok(None)
        }
        Err(ErroVaga::SemRecurso(m)) => {
          Err(ErroFerramenta::falhou(m))
         }
         },
        _ = ctx.cancelar.cancelled() => Err(ErroFerramenta::falhou("execução cancelada")),
        }
    }
    #[cfg(not(feature = "codigo"))]
    {
        let _ = (rotulo, ctx);
        Ok(None)
    }
}

/// Recusa mais um processo quando a execução já tem [`MAX_RODANDO`].
fn conferir_vaga(
    r: &mut HashMap<String, Arc<Processo>>,
    ctx: &Contexto,
) -> Result<(), ErroFerramenta> {
    limpar_velhos(r);
    let rodando = r
        .values()
        .filter(|p| p.execucao == ctx.id_execucao && p.rodando())
        .count();
    if rodando >= MAX_RODANDO {
        return Err(ErroFerramenta::falhou(format!(
            "já há {rodando} processos em segundo plano nesta execução; pare um (processo.parar) ou espere"
        )));
    }
    Ok(())
}

fn guardar(
    r: &mut HashMap<String, Arc<Processo>>,
    comando: String,
    porta: Option<u16>,
    manter: bool,
    ctx: &Contexto,
) -> Arc<Processo> {
    let n = r.values().filter(|p| p.execucao == ctx.id_execucao).count() + 1;
    let mut id = format!("p{n}");
    while r.contains_key(&chave(&ctx.id_execucao, &id)) {
        id.push('b');
    }
    let p = Arc::new(Processo {
        id: id.clone(),
        execucao: ctx.id_execucao.clone(),
        tenant: ctx.tenant.clone(),
        bot: ctx.bot.clone(),
        comando,
        inicio: Utc::now(),
        porta,
        manter,
        estado: Mutex::new(Estado::default()),
        mudou: Notify::new(),
        parar: ctx.cancelar.child_token(),
    });
    r.insert(chave(&ctx.id_execucao, &id), p.clone());
    p
}

/// Registra um serviço (F80.5); quem chama roda o programa, guarda as linhas e conta o fim.
#[cfg(feature = "codigo")]
pub(crate) fn registrar_servico(
    comando: String,
    porta: u16,
    manter: bool,
    ctx: &Contexto,
) -> Result<Arc<Processo>, ErroFerramenta> {
    let mut r = registro();
    conferir_vaga(&mut r, ctx)?;
    Ok(guardar(&mut r, comando, Some(porta), manter, ctx))
}

/// [`iniciar`] segurando `guarda` (uma vaga de processo pesado) até o processo terminar.
pub fn iniciar_segurando(
    mut c: Command,
    comando: impl Into<String>,
    ctx: &Contexto,
    limite: Duration,
    guarda: Option<Guarda>,
) -> Result<Arc<Processo>, ErroFerramenta> {
    let mut r = registro();
    conferir_vaga(&mut r, ctx)?;
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // F65.1: filhos e netos ficam presos numa árvore que morre junto (Job Object no Windows).
    #[cfg(feature = "codigo")]
    zylos_sandbox::arvore::preparar(&mut c);
    let mut filho = c
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("não deu para rodar o comando: {e}")))?;
    #[cfg(feature = "codigo")]
    let arvore = zylos_sandbox::arvore::Arvore::prender(&filho)
        .map_err(|e| tracing::warn!("processo em segundo plano sem árvore: {e}"))
        .ok();
    let p = guardar(&mut r, comando.into(), None, false, ctx);
    drop(r);

    let out = filho.stdout.take();
    let err = filho.stderr.take();
    let pp = p.clone();
    tokio::spawn(async move {
        let la = out.map(|o| tokio::spawn(ler_linhas(pp.clone(), o)));
        let lb = err.map(|e| tokio::spawn(ler_linhas(pp.clone(), e)));
        let espera = async {
            let st = filho.wait().await;
            // Um neto pode segurar a saída aberta: as linhas que faltam têm 150 ms para chegar
            // (F65.1; antes eram 2 s, e no Windows a leitura chegava a esperar 25-60 s).
            let _ = tokio::time::timeout(FECHO_ORFAOS, async {
                if let Some(h) = la {
                    let _ = h.await;
                }
                if let Some(h) = lb {
                    let _ = h.await;
                }
            })
            .await;
            st
        };
        tokio::select! {
            r = tokio::time::timeout(limite, espera) => match r {
                Ok(Ok(st)) => pp.terminar(st.code(), "terminou"),
                Ok(Err(e)) => {
                    pp.empurrar(format!("[erro esperando o processo: {e}]"));
                    pp.terminar(None, "erro");
                }
                Err(_) => {
                    pp.empurrar(format!("[passou do tempo-limite de {} s; parado]", limite.as_secs()));
                    pp.terminar(None, "tempo");
                }
            },
            _ = pp.parar.cancelled() => pp.terminar(None, "parado"),
        }
        // Sair daqui solta o filho: `kill_on_drop` mata o que ainda roda, e a árvore, os netos.
        #[cfg(feature = "codigo")]
        drop(arvore);
        drop(guarda);
    });
    Ok(p)
}

fn chave(execucao: &str, id: &str) -> String {
    format!("{execucao}\u{1f}{id}")
}

/// Um processo de uma execução.
pub fn achar(execucao: &str, id: &str) -> Option<Arc<Processo>> {
    registro().get(&chave(execucao, id)).cloned()
}

/// Os processos de uma execução, do mais velho ao mais novo.
pub fn da_execucao(execucao: &str) -> Vec<Arc<Processo>> {
    let mut v: Vec<_> = registro()
        .values()
        .filter(|p| p.execucao == execucao)
        .cloned()
        .collect();
    v.sort_by_key(|p| p.inicio);
    v
}

/// Todos os processos de um tenant (`None` = local), para a API.
pub fn do_tenant(tenant: Option<&str>) -> Vec<Resumo> {
    let mut r = registro();
    limpar_velhos(&mut r);
    let mut v: Vec<Resumo> = r
        .values()
        .filter(|p| p.tenant.as_deref() == tenant)
        .map(|p| p.resumo())
        .collect();
    v.sort_by_key(|p| p.inicio);
    v
}

/// Quantos ainda rodam na execução.
pub fn rodando(execucao: &str) -> usize {
    da_execucao(execucao).iter().filter(|p| p.rodando()).count()
}

/// Para todos os processos da execução (ela terminou), menos o servidor de uma prévia do
/// app (F37.22), que segue até `previa.fechar`, o cockpit ou o limite de tempo dele, e o
/// serviço que a pessoa aprovou manter (F80.5).
pub fn parar_todos(execucao: &str) {
    for p in da_execucao(execucao) {
        if !p.manter && !crate::previa::eh_processo_de_previa(execucao, &p.id) {
            p.parar();
        }
    }
}

/// O que mudou nos processos da execução desde a última volta, em texto para o modelo.
/// `None` = nada novo.
pub fn novidades(execucao: &str) -> Option<String> {
    let mut partes = Vec::new();
    for p in da_execucao(execucao) {
        let (linhas, perdidas) = p.novas(LINHAS_POR_VOLTA);
        let fim = {
            let mut s = p.estado();
            let f = s.fim.clone().filter(|_| !s.fim_avisado);
            if f.is_some() {
                s.fim_avisado = true;
            }
            f
        };
        if linhas.is_empty() && fim.is_none() {
            continue;
        }
        let mut t = format!("[processo {} em segundo plano: {}]", p.id, p.comando);
        if perdidas > 0 {
            t.push_str(&format!(
                "\n({perdidas} linhas puladas; processo.ler mostra mais)"
            ));
        }
        for l in &linhas {
            t.push('\n');
            t.push_str(l);
        }
        if let Some(f) = fim {
            t.push('\n');
            t.push_str(&texto_fim(&f));
        }
        partes.push(t);
    }
    (!partes.is_empty()).then(|| partes.join("\n\n"))
}

fn texto_fim(f: &Fim) -> String {
    match f.como {
        "terminou" => format!(
            "[terminou, código {}]",
            f.codigo.map_or("?".into(), |c| c.to_string())
        ),
        "tempo" => "[parado: passou do tempo-limite]".into(),
        "parado" => "[parado a pedido]".into(),
        _ => "[terminou com erro]".into(),
    }
}

/// Texto curto de quem segue rodando, para lembrar o agente antes de ele concluir.
pub fn lembrete(execucao: &str) -> Option<String> {
    let v: Vec<String> = da_execucao(execucao)
        .iter()
        .filter(|p| p.rodando() && !p.manter)
        .map(|p| format!("{} ({})", p.id, p.comando))
        .collect();
    (!v.is_empty()).then(|| {
        format!(
            "Ainda rodam em segundo plano: {}. Se precisa do resultado, espere com processo.ler \
             (esperar_s); se não precisa, pare com processo.parar. Ao terminar a execução, eles \
             são parados.",
            v.join(", ")
        )
    })
}

macro_rules! ferramenta {
    ($tipo:ident, $nome:expr, $desc:expr, $esquema:expr, $efeito:expr) => {
        pub struct $tipo {
            perfil: Perfil,
        }
        impl Default for $tipo {
            fn default() -> Self {
                $tipo {
                    perfil: Perfil::novo($nome, $desc, $esquema, $efeito),
                }
            }
        }
    };
}

/// As ferramentas de processos.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Ler::default()),
        Arc::new(Parar::default()),
        Arc::new(Listar::default()),
    ]
}

ferramenta!(
    Ler,
    "processo.ler",
    "Lê a saída de um processo em segundo plano desta execução (as linhas novas, ou as \
     últimas). Com esperar_s, espera o processo terminar por até esse tempo.",
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "string", "description": "Id do processo (p1, p2...)."},
            "esperar_s": {"type": "integer", "minimum": 0, "maximum": 600},
            "ultimas": {"type": "integer", "minimum": 1, "maximum": 500, "description": "Mostra as últimas N linhas em vez das novas."}
        },
        "required": ["id"],
        "additionalProperties": false
    }),
    Efeito::Leitura
);

ferramenta!(
    Parar,
    "processo.parar",
    "Para um processo em segundo plano desta execução.",
    json!({
        "type": "object",
        "properties": {"id": {"type": "string"}},
        "required": ["id"],
        "additionalProperties": false
    }),
    Efeito::Leitura
);

ferramenta!(
    Listar,
    "processo.listar",
    "Lista os processos em segundo plano desta execução, com estado e últimas linhas.",
    json!({"type": "object", "properties": {}, "additionalProperties": false}),
    Efeito::Leitura
);

fn do_ctx(a: &Value, ctx: &Contexto) -> Result<Arc<Processo>, ErroFerramenta> {
    let id = a
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta id".into()))?;
    achar(&ctx.id_execucao, id).ok_or_else(|| {
        ErroFerramenta::falhou(format!(
            "não há processo {id:?} nesta execução (veja processo.listar)"
        ))
    })
}

fn estado_texto(p: &Processo) -> String {
    match p.fim() {
        None => "ainda roda".into(),
        Some(f) => texto_fim(&f),
    }
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let p = do_ctx(&a, ctx)?;
        if let Some(s) = a.get("esperar_s").and_then(Value::as_u64) {
            let limite = Duration::from_secs(s.min(600));
            tokio::select! {
                _ = p.esperar(limite) => {}
                _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
        let linhas: Vec<String> = match a.get("ultimas").and_then(Value::as_u64) {
            Some(n) => {
                let s = p.estado();
                s.linhas
                    .iter()
                    .skip(s.linhas.len().saturating_sub(n.min(500) as usize))
                    .cloned()
                    .collect()
            }
            None => {
                let (v, perdidas) = p.novas(200);
                let mut v = v;
                if perdidas > 0 {
                    v.insert(0, format!("({perdidas} linhas puladas)"));
                }
                v
            }
        };
        if !p.rodando() {
            p.estado().fim_avisado = true;
        }
        let r = p.resumo();
        let texto = format!(
            "Processo {} ({}): {}.\n{}",
            p.id,
            p.comando,
            estado_texto(&p),
            if linhas.is_empty() {
                "(sem linhas novas)".to_string()
            } else {
                linhas.join("\n")
            }
        );
        Ok(Saida::texto(texto).com_dados(serde_json::to_value(r).unwrap_or(Value::Null)))
    }
}

#[async_trait]
impl Ferramenta for Parar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let p = do_ctx(&a, ctx)?;
        if !p.rodando() {
            return Ok(Saida::texto(format!(
                "O processo {} já tinha parado: {}.",
                p.id,
                estado_texto(&p)
            )));
        }
        p.parar();
        p.esperar(Duration::from_secs(5)).await;
        p.estado().fim_avisado = true;
        Ok(Saida::texto(format!("Processo {} parado.", p.id)))
    }
}

#[async_trait]
impl Ferramenta for Listar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let v: Vec<Resumo> = da_execucao(&ctx.id_execucao)
            .iter()
            .map(|p| p.resumo())
            .collect();
        if v.is_empty() {
            return Ok(Saida::texto(
                "Nenhum processo em segundo plano nesta execução.",
            ));
        }
        let texto = v
            .iter()
            .map(|r| {
                format!(
                    "- {} ({}): {}, {} linhas",
                    r.id,
                    r.comando,
                    if r.rodando {
                        "ainda roda".to_string()
                    } else {
                        r.fim.as_ref().map(texto_fim).unwrap_or_default()
                    },
                    r.linhas
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Saida::texto(texto).com_dados(json!({ "processos": v })))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn ultimo_quadro_sem_retorno() {
        assert_eq!(ultimo_quadro("linha comum"), "linha comum");
    }

    #[test]
    fn ultimo_quadro_pega_o_ultimo_nao_vazio() {
        assert_eq!(ultimo_quadro("10%\r20%\r30%\r \r"), "30%");
        assert_eq!(ultimo_quadro("\r \r"), "");
    }

    fn ctx(id: &str) -> Contexto {
        Contexto {
            id_execucao: id.into(),
            ..Default::default()
        }
    }

    fn sh(s: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", s]);
        c
    }

    #[tokio::test]
    async fn guarda_linhas_avisa_o_fim_e_para() {
        let c = ctx("fundo-t1");
        let p = iniciar(
            sh("echo um; echo dois >&2; exit 3"),
            "sh",
            &c,
            Duration::from_secs(20),
        )
        .unwrap();
        assert!(p.esperar(Duration::from_secs(10)).await);
        let n = novidades("fundo-t1").unwrap();
        assert!(n.contains("um") && n.contains("dois"), "{n}");
        assert!(n.contains("código 3"), "{n}");
        assert_eq!(novidades("fundo-t1"), None, "nada novo na segunda volta");

        let longo = iniciar(
            sh("echo comecei; sleep 30"),
            "sh longo",
            &c,
            Duration::from_secs(60),
        )
        .unwrap();
        assert!(!longo.esperar(Duration::from_millis(500)).await);
        assert_eq!(rodando("fundo-t1"), 1);
        assert!(lembrete("fundo-t1").unwrap().contains(&longo.id));
        parar_todos("fundo-t1");
        assert!(longo.esperar(Duration::from_secs(5)).await);
        assert_eq!(longo.fim().unwrap().como, "parado");
        assert_eq!(rodando("fundo-t1"), 0);
    }

    /// F78.13: quem está de fora fica sabendo de cada linha e do fim, uma vez só.
    #[tokio::test]
    async fn ouvinte_recebe_as_linhas_e_um_fim() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        assert!(ouvir(tx));
        let c = ctx("fundo-ouvinte");
        let p = iniciar(sh("echo pronto"), "sh", &c, Duration::from_secs(20)).unwrap();
        assert!(p.esperar(Duration::from_secs(10)).await);
        p.parar();
        let mut fatos = Vec::new();
        // Os outros testes deste arquivo usam o mesmo ouvinte.
        while let Ok(a) = rx.try_recv() {
            if a.processo.execucao == "fundo-ouvinte" {
                fatos.push(a.fato);
            }
        }
        assert_eq!(fatos.len(), 2, "{fatos:?}");
        assert_eq!(fatos[0], Fato::Escreveu("pronto".into()));
        assert!(matches!(&fatos[1], Fato::Terminou(f) if f.codigo == Some(0)));
    }

    #[tokio::test]
    async fn tempo_limite_e_ferramentas() {
        let c = ctx("fundo-t2");
        let p = iniciar(
            sh("for i in 1 2 3; do echo l$i; done; sleep 30"),
            "sh",
            &c,
            Duration::from_secs(1),
        )
        .unwrap();
        assert!(p.esperar(Duration::from_secs(10)).await);
        assert_eq!(p.fim().unwrap().como, "tempo");

        let ler = Ler::default();
        let s = ler
            .executar(json!({"id": p.id, "ultimas": 2}), &c)
            .await
            .unwrap();
        let t = match &s.partes[0] {
            crate::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        };
        assert!(t.contains("tempo-limite"), "{t}");
        let l = Listar::default().executar(json!({}), &c).await.unwrap();
        assert!(l.dados.unwrap()["processos"].as_array().unwrap().len() == 1);
        assert!(ler.executar(json!({"id": "p99"}), &c).await.is_err());
        // Outra execução não vê.
        assert!(ler
            .executar(json!({"id": p.id}), &ctx("outra"))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn cancelar_a_execucao_mata_o_processo() {
        let c = ctx("fundo-t3");
        let p = iniciar(sh("sleep 30"), "sh", &c, Duration::from_secs(60)).unwrap();
        c.cancelar.cancel();
        assert!(p.esperar(Duration::from_secs(5)).await);
        assert_eq!(p.fim().unwrap().como, "parado");
    }

    #[test]
    fn novas_pula_quando_passa_do_maximo() {
        let p = Arc::new(Processo {
            id: "p1".into(),
            execucao: "x".into(),
            tenant: None,
            bot: None,
            comando: "c".into(),
            inicio: Utc::now(),
            porta: None,
            manter: false,
            estado: Mutex::new(Estado::default()),
            mudou: Notify::new(),
            parar: CancellationToken::new(),
        });
        for i in 0..10 {
            p.empurrar(format!("l{i}"));
        }
        let (v, perdidas) = p.novas(3);
        assert_eq!(v, vec!["l7", "l8", "l9"]);
        assert_eq!(perdidas, 7);
        p.empurrar("l10".into());
        assert_eq!(p.novas(3), (vec!["l10".to_string()], 0));
    }
}
