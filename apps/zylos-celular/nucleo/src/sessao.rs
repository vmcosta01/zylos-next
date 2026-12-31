//! O app do celular sem o Tauri e sem o Android (29.E1 a 29.E4, 53.1, 35.12): pareamento,
//! PIN, controle e rascunho. A casca só traduz cada comando da tela numa chamada daqui.
//!
//! Um vínculo tem uma tarefa só (`Celular::acompanhar`), que espera o PC confirmar e mantém
//! o canal e o vigia. Só o "não conheço este aparelho" do próprio PC apaga o vínculo.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio_util::sync::CancellationToken;

use crate::canal::{manter_canal, Executor};
use crate::cofre::{self, Cofre};
use crate::espera::Espera;
use crate::notificar::{vigiar, Avisador};
use crate::pareamento::{self, Convite, EstadoSituacao, ForaDoPc, Situacao, TelaAberta, Vinculo};
use crate::pin::{Conferencia, Liberacao, Pin};
use crate::proxy::{self, EstadoProxy, Proxy};
use crate::travas::{Proibido, Travas};
use crate::ErroNucleo;
use zylos_celular_tunel::Chave;

const MAX_RASCUNHO: usize = 20_000;
const VALIDADE_CONVITE: Duration = Duration::from_secs(600);
/// A tela relê o estado a cada poucos segundos; o PC só é perguntado de novo depois disto.
const SITUACAO_FRESCA: Duration = Duration::from_secs(5);
/// PC fora do alcance não pode deixar a tela em "Carregando".
const ESPERA_DA_TELA: Duration = Duration::from_secs(2);
const ESPERA_CONFIRMAR: Duration = Duration::from_secs(2);

/// O que o app precisa do Android além de ler e agir na tela (o plugin implementa).
#[async_trait::async_trait]
pub trait Aparelho: Executor {
    /// `atual`, `ligado` ou `desligado`.
    async fn teclado(&self) -> &'static str;
    async fn primeiro_plano(&self, ligar: bool) -> Result<(), String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fase {
    SemPar,
    EsperandoPc,
    SemPin,
    Pronto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoVinculo {
    pub fase: Fase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conferencia: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome_pc: Option<String>,
    /// A impressão do PC inteira: a mesma se o aparelho for pareado de novo com ele.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc: Option<String>,
    pub travado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConviteLido {
    pub nome_pc: String,
    pub enderecos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sondagem {
    pub impressao_curta: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pareado {
    pub conferencia: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PinConferido {
    pub certo: bool,
    pub restam: u8,
    pub travado: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstadoControle {
    pub no_pc: bool,
    pub ligado: bool,
    pub parado: bool,
    pub servico: bool,
    pub teclado: &'static str,
    pub nome_pc: String,
    pub proibidos: Vec<Proibido>,
    /// `desligado`, `pronto` ou `em_uso`: o acesso pela internet (32.12).
    pub fora: &'static str,
}

struct Ligacao {
    vinculo: Arc<Vinculo>,
    parar: CancellationToken,
    /// Última resposta do PC; `None` na partida a frio, que conta como confirmado para o
    /// cockpit abrir mesmo com o PC fora do alcance.
    situacao: Option<Situacao>,
    perguntado: Option<Instant>,
}

#[derive(Default)]
struct Interno {
    ligacao: Option<Ligacao>,
    qr: Option<(Convite, Instant)>,
    sondagem: Option<(SocketAddr, String, Instant)>,
    rascunho: Option<String>,
    /// Quando a trava do PIN chegou ao PC: resposta pedida antes disso não destrava.
    trava_avisada: Option<Instant>,
}

pub struct Celular {
    cofre: Arc<dyn Cofre>,
    aparelho: Arc<dyn Aparelho>,
    avisador: Arc<dyn Avisador>,
    travas: Arc<Travas>,
    liberacao: Arc<Liberacao>,
    no_proxy: Arc<tokio::sync::RwLock<Option<Arc<Vinculo>>>>,
    interno: Mutex<Interno>,
    /// `Pin` é criado a cada uso; esta trava é a que vale entre duas conferências.
    pin: Mutex<()>,
    /// `perguntar` pode rodar em duas tarefas: só uma mexe no `fora` por vez.
    fora: tokio::sync::Mutex<()>,
    avisando_trava: AtomicBool,
}

/// Aqui dentro só há atribuições: um pânico com a trava na mão não deixa nada pela metade.
fn abrir_trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Celular {
    /// Abre cofre, travas e vínculo guardado. Não toca na rede nem cria tarefa.
    pub fn abrir(
        cofre: Arc<dyn Cofre>,
        aparelho: Arc<dyn Aparelho>,
        avisador: Arc<dyn Avisador>,
    ) -> Result<Arc<Self>, ErroNucleo> {
        let travas = Arc::new(Travas::nova(Arc::clone(&cofre))?);
        let vinculo = cofre
            .ler(cofre::VINCULO)?
            .map(|t| serde_json::from_str::<Vinculo>(&t))
            .transpose()
            .map_err(|e| ErroNucleo::Cofre(format!("vínculo guardado inválido: {e}")))?
            .map(Arc::new);
        let interno = Interno {
            ligacao: vinculo.clone().map(|v| nova_ligacao(v, None)),
            ..Interno::default()
        };
        Ok(Arc::new(Self {
            cofre,
            aparelho,
            avisador,
            travas,
            liberacao: Arc::default(),
            no_proxy: Arc::new(tokio::sync::RwLock::new(vinculo)),
            interno: Mutex::new(interno),
            pin: Mutex::new(()),
            fora: tokio::sync::Mutex::new(()),
            avisando_trava: AtomicBool::new(false),
        }))
    }

    /// Sobe o proxy local e, se há vínculo, a tarefa dele. Chamado uma vez, dentro do tokio.
    pub async fn iniciar(self: &Arc<Self>) -> Result<Proxy, ErroNucleo> {
        let fraco = Arc::downgrade(self);
        let estado = EstadoProxy {
            vinculo: Arc::clone(&self.no_proxy),
            liberacao: Arc::clone(&self.liberacao),
            ao_desconectar: Arc::new(move || {
                if let Some(eu) = fraco.upgrade() {
                    // Pergunta de novo ao PC: um 401 de uma rota só não apaga o pareamento.
                    tokio::spawn(async move { eu.perguntar().await });
                }
            }),
        };
        let proxy = proxy::subir(estado, CancellationToken::new()).await?;
        self.acompanhar_atual();
        if self.travas.ligado() {
            // Sem esperar: na partida o Android ainda pode não responder.
            let eu = Arc::clone(self);
            tokio::spawn(async move { eu.mostrar_controle(true).await });
        }
        Ok(proxy)
    }

    // ── Pareamento ──────────────────────────────────────────────────────────────

    pub async fn vinculo_estado(self: &Arc<Self>) -> Result<EstadoVinculo, ErroNucleo> {
        self.atualizar().await;
        let pin = Pin::novo(self.cofre.as_ref());
        let (tem_pin, pin_travado) = (pin.existe()?, pin.travado()?);
        let i = abrir_trava(&self.interno);
        let Some(l) = &i.ligacao else {
            return Ok(EstadoVinculo {
                fase: Fase::SemPar,
                conferencia: None,
                nome_pc: None,
                pc: None,
                travado: false,
            });
        };
        let conferencia = match l.situacao.as_ref().map(|s| &s.estado) {
            Some(EstadoSituacao::Pendente { conferencia }) => Some(conferencia.clone()),
            _ => None,
        };
        Ok(EstadoVinculo {
            fase: match (&conferencia, tem_pin) {
                (Some(_), _) => Fase::EsperandoPc,
                (None, false) => Fase::SemPin,
                (None, true) => Fase::Pronto,
            },
            conferencia,
            nome_pc: Some(l.vinculo.nome_pc.clone()).filter(|n| !n.is_empty()),
            pc: Some(l.vinculo.impressao.clone()),
            travado: pin_travado || l.situacao.as_ref().is_some_and(|s| s.travado),
        })
    }

    /// Lê o QR do PC; ele fica só em memória até [`Celular::parear`].
    pub fn convite_ler(&self, texto: &str) -> Result<ConviteLido, ErroNucleo> {
        let convite = pareamento::ler_convite(texto)?;
        let lido = ConviteLido {
            nome_pc: convite.nome_pc.clone(),
            enderecos: convite.enderecos.iter().map(ToString::to_string).collect(),
        };
        abrir_trava(&self.interno).qr = Some((convite, Instant::now()));
        Ok(lido)
    }

    /// Caminho digitado: a impressão que a pessoa compara com a do PC antes do código sair.
    pub async fn convite_sondar(&self, endereco: &str) -> Result<Sondagem, ErroNucleo> {
        let endereco = pareamento::endereco_digitado(endereco)?;
        let impressao = crate::tls::sondar_impressao(endereco).await?;
        let impressao_curta = pareamento::impressao_curta(&impressao);
        abrir_trava(&self.interno).sondagem = Some((endereco, impressao, Instant::now()));
        Ok(Sondagem { impressao_curta })
    }

    /// Com `codigo`, usa o PC sondado; sem ele, o QR lido.
    pub async fn parear(
        self: &Arc<Self>,
        nome: &str,
        codigo: Option<&str>,
    ) -> Result<Pareado, ErroNucleo> {
        let convite = self.convite_atual(codigo)?;
        let r = pareamento::parear(&convite, nome.trim()).await;
        if codigo.is_none() && matches!(r, Err(ErroNucleo::Codigo)) {
            abrir_trava(&self.interno).qr = None;
        }
        let (vinculo, conferencia) = r?;
        let texto =
            serde_json::to_string(&vinculo).map_err(|e| ErroNucleo::Cofre(e.to_string()))?;
        {
            let mut i = abrir_trava(&self.interno);
            if i.ligacao.is_some() {
                return Err(ja_pareado());
            }
            self.cofre.guardar(cofre::VINCULO, &texto)?;
            let situacao = Situacao {
                id: vinculo.aparelho.clone(),
                estado: EstadoSituacao::Pendente {
                    conferencia: conferencia.clone(),
                },
                nome: nome.trim().to_string(),
                papel: String::new(),
                pode_aprovar: false,
                pode_executar: false,
                travado: false,
                controle_permitido: false,
                fora: None,
            };
            i.ligacao = Some(nova_ligacao(Arc::new(vinculo), Some(situacao)));
            i.qr = None;
            i.sondagem = None;
        }
        self.acertar_proxy().await;
        self.acompanhar_atual();
        Ok(Pareado { conferencia })
    }

    fn convite_atual(&self, codigo: Option<&str>) -> Result<Convite, ErroNucleo> {
        let i = abrir_trava(&self.interno);
        if i.ligacao.is_some() {
            return Err(ja_pareado());
        }
        let venceu = || ErroNucleo::Convite("o convite venceu; gere outro no PC".into());
        let Some(codigo) = codigo else {
            return match &i.qr {
                Some((c, quando)) if quando.elapsed() < VALIDADE_CONVITE => Ok(c.clone()),
                _ => Err(venceu()),
            };
        };
        match &i.sondagem {
            Some((endereco, impressao, quando)) if quando.elapsed() < VALIDADE_CONVITE => {
                let (_, codigo) = pareamento::convite_digitado(&endereco.to_string(), codigo)?;
                Ok(Convite {
                    codigo,
                    enderecos: vec![*endereco],
                    impressao: impressao.clone(),
                    nome_pc: String::new(),
                })
            }
            _ => Err(venceu()),
        }
    }

    /// Avisa o PC se der; o celular esquece o pareamento de qualquer jeito.
    pub async fn desparear(self: &Arc<Self>) -> Result<(), ErroNucleo> {
        let Some(v) = self.vinculo() else {
            return Ok(());
        };
        if let Err(erro) = pareamento::desparear(&v).await {
            tracing::warn!(%erro, "despareado só no celular: o PC não foi avisado");
        }
        self.esquecer(&v).await
    }

    fn vinculo(&self) -> Option<Arc<Vinculo>> {
        let i = abrir_trava(&self.interno);
        i.ligacao.as_ref().map(|l| Arc::clone(&l.vinculo))
    }

    /// Apaga vínculo e PIN e desliga o controle, se `v` ainda é o vínculo atual.
    async fn esquecer(&self, v: &Arc<Vinculo>) -> Result<(), ErroNucleo> {
        let apagado = {
            // O cofre muda com a trava na mão: um pareamento novo não pode ser apagado aqui.
            let mut i = abrir_trava(&self.interno);
            let Some(l) = i.ligacao.take_if(|l| Arc::ptr_eq(&l.vinculo, v)) else {
                return Ok(());
            };
            l.parar.cancel();
            i.trava_avisada = None;
            let vinculo = self.cofre.apagar(cofre::VINCULO);
            vinculo.and(self.cofre.apagar(cofre::PIN))
        };
        self.liberacao.cancelar();
        let desligado = self.travas.ligar(false);
        self.acertar_proxy().await;
        self.mostrar_controle(false).await;
        apagado.and(desligado)
    }

    async fn acertar_proxy(&self) {
        let mut no_proxy = self.no_proxy.write().await;
        *no_proxy = self.vinculo();
    }

    // ── Conversa com o PC ───────────────────────────────────────────────────────

    /// Pergunta ao PC se a última resposta já é velha, sem segurar a tela por muito tempo.
    async fn atualizar(self: &Arc<Self>) {
        {
            let mut i = abrir_trava(&self.interno);
            let Some(l) = &mut i.ligacao else { return };
            if l.perguntado.is_some_and(|q| q.elapsed() < SITUACAO_FRESCA) {
                return;
            }
            l.perguntado = Some(Instant::now());
        }
        let eu = Arc::clone(self);
        let pergunta = tokio::spawn(async move { eu.perguntar().await });
        let _ = tokio::time::timeout(ESPERA_DA_TELA, pergunta).await;
    }

    /// `Some(true)` = confirmado, `Some(false)` = esperando o PC, `None` = sem resposta ou
    /// despareado (então já esquecido).
    async fn perguntar(&self) -> Option<bool> {
        let v = self.vinculo()?;
        let pedido_em = Instant::now();
        let mut s = match pareamento::situacao(&v).await {
            Ok(s) => s,
            Err(ErroNucleo::Desconectado) => {
                if let Err(erro) = self.esquecer(&v).await {
                    tracing::error!(%erro, "o PC desconectou o celular, mas o cofre não apagou tudo");
                }
                return None;
            }
            Err(erro) => {
                tracing::debug!(%erro, "o PC não respondeu");
                return None;
            }
        };
        let ativo = s.estado == EstadoSituacao::Ativo;
        let fora_do_pc = s.fora.take();
        let travado = s.travado;
        let depois_da_trava = {
            let mut i = abrir_trava(&self.interno);
            let l = i.ligacao.as_mut().filter(|l| Arc::ptr_eq(&l.vinculo, &v))?;
            l.perguntado = Some(Instant::now());
            l.situacao = Some(s);
            i.trava_avisada.is_none_or(|t| pedido_em > t)
        };
        if !travado && depois_da_trava {
            let _um_por_vez = abrir_trava(&self.pin);
            match Pin::novo(self.cofre.as_ref()).destravar() {
                Ok(_) | Err(ErroNucleo::SemPin) => {}
                Err(erro) => tracing::error!(%erro, "não destravou o PIN"),
            }
        }
        if ativo {
            self.acertar_fora(&v, fora_do_pc).await;
        }
        Some(ativo)
    }

    /// Deixa o acesso pela internet igual ao que o PC oferece; a chave só se registra em casa.
    async fn acertar_fora(&self, v: &Arc<Vinculo>, do_pc: Option<ForaDoPc>) {
        let _um_por_vez = self.fora.lock().await;
        if v.pelo_tunel() {
            return;
        }
        let guardado = v.fora();
        let Some(do_pc) = do_pc else {
            if guardado.is_some() {
                v.definir_fora(None).await;
                self.guardar_vinculo(v);
            }
            return;
        };
        if do_pc.registrada
            && guardado
                .as_ref()
                .is_some_and(|g| g.destino == do_pc.destino)
        {
            return;
        }
        let chave = guardado
            .and_then(|g| Chave::de_hex(&g.chave).ok())
            .unwrap_or_else(Chave::nova);
        match pareamento::registrar_fora(v, &chave.id()).await {
            Ok(destino) => {
                v.definir_fora(Some(pareamento::Fora {
                    chave: chave.para_hex(),
                    destino,
                }))
                .await;
                self.guardar_vinculo(v);
            }
            Err(erro) => tracing::debug!(%erro, "fora de casa: tenta na próxima pergunta"),
        }
    }

    /// Grava o vínculo atual no cofre; um vínculo já esquecido não volta.
    fn guardar_vinculo(&self, v: &Arc<Vinculo>) {
        let Ok(texto) = serde_json::to_string(&**v) else {
            return;
        };
        let i = abrir_trava(&self.interno);
        if i.ligacao
            .as_ref()
            .is_some_and(|l| Arc::ptr_eq(&l.vinculo, v))
        {
            if let Err(erro) = self.cofre.guardar(cofre::VINCULO, &texto) {
                tracing::error!(%erro, "não guardou o vínculo com o fora de casa");
            }
        }
    }

    fn acompanhar_atual(self: &Arc<Self>) {
        let parar = match &abrir_trava(&self.interno).ligacao {
            Some(l) => l.parar.clone(),
            None => return,
        };
        let eu = Arc::clone(self);
        tokio::spawn(async move {
            tokio::select! {
                _ = parar.cancelled() => {}
                _ = eu.acompanhar() => {}
            }
        });
        self.avisar_trava();
    }

    /// Espera o PC confirmar e mantém canal e vigia. Vive até o vínculo acabar.
    async fn acompanhar(&self) {
        let mut espera = Espera::nova();
        while let Some(v) = self.vinculo() {
            match self.perguntar().await {
                Some(false) => {
                    tokio::time::sleep(ESPERA_CONFIRMAR).await;
                    continue;
                }
                Some(true) => {
                    let nunca = CancellationToken::new();
                    let exec: Arc<dyn Executor> = Arc::clone(&self.aparelho) as _;
                    // Terminar aqui é o PC dizendo 401: a próxima volta confirma com ele.
                    tokio::select! {
                        _ = manter_canal(Arc::clone(&v), exec, Arc::clone(&self.travas), nunca.clone()) => {}
                        _ = vigiar(v, Arc::clone(&self.avisador), nunca.clone()) => {}
                    }
                }
                None => {}
            }
            tokio::time::sleep(espera.proxima()).await;
        }
    }

    /// Leva a trava do PIN ao PC, insistindo até ele receber.
    fn avisar_trava(self: &Arc<Self>) {
        let falta = Pin::novo(self.cofre.as_ref()).falta_avisar();
        if !falta.unwrap_or(false) || self.avisando_trava.swap(true, Ordering::SeqCst) {
            return;
        }
        let eu = Arc::clone(self);
        tokio::spawn(async move {
            let mut espera = Espera::nova();
            while let Some(v) = eu.vinculo() {
                if pareamento::travar_aprovacoes(&v).await.is_ok() {
                    let _um_por_vez = abrir_trava(&eu.pin);
                    abrir_trava(&eu.interno).trava_avisada = Some(Instant::now());
                    if let Err(erro) = Pin::novo(eu.cofre.as_ref()).marcar_avisado() {
                        tracing::error!(%erro, "o PC recebeu a trava do PIN, mas o cofre não guardou");
                    }
                    break;
                }
                tokio::time::sleep(espera.proxima()).await;
            }
            eu.avisando_trava.store(false, Ordering::SeqCst);
        });
    }

    // ── PIN ─────────────────────────────────────────────────────────────────────

    pub fn pin_criar(&self, pin: &str) -> Result<(), ErroNucleo> {
        let _um_por_vez = abrir_trava(&self.pin);
        if self.vinculo().is_none() {
            return Err(ErroNucleo::Recusado("pareie o celular primeiro".into()));
        }
        let p = Pin::novo(self.cofre.as_ref());
        if p.existe()? {
            return Err(ErroNucleo::Recusado("este celular já tem um PIN".into()));
        }
        p.criar(pin)
    }

    /// Certo = libera uma aprovação. Precisa estar dentro do tokio (a trava avisa o PC).
    pub fn pin_conferir(self: &Arc<Self>, pin: &str) -> Result<PinConferido, ErroNucleo> {
        let r = {
            let _um_por_vez = abrir_trava(&self.pin);
            Pin::novo(self.cofre.as_ref()).conferir(pin)?
        };
        Ok(match r {
            Conferencia::Certo => {
                self.liberacao.liberar();
                PinConferido {
                    certo: true,
                    restam: 0,
                    travado: false,
                }
            }
            Conferencia::Errado { restam } => PinConferido {
                certo: false,
                restam,
                travado: false,
            },
            Conferencia::Travado => {
                self.liberacao.cancelar();
                self.avisar_trava();
                PinConferido {
                    certo: false,
                    restam: 0,
                    travado: true,
                }
            }
        })
    }

    /// Abre a tela do PC. Só com PIN ou biometria liberados; a liberação vale uma vez.
    pub async fn tela_abrir(self: &Arc<Self>, modo: &str) -> Result<TelaAberta, ErroNucleo> {
        if modo != "ver" && modo != "mexer" {
            return Err(ErroNucleo::Recusado(format!("modo desconhecido: {modo}")));
        }
        let v = self.liberado()?;
        pareamento::abrir_tela(&v, modo).await
    }

    /// Baixa um arquivo da pasta liberada no PC para `destino`, na pasta privada do app. Cada
    /// arquivo gasta uma liberação do PIN ou da biometria.
    pub async fn arquivo_baixar(
        self: &Arc<Self>,
        arquivo: &str,
        destino: &std::path::Path,
        andou: impl Fn(u64, u64),
    ) -> Result<(), ErroNucleo> {
        let v = self.liberado()?;
        crate::arquivos::baixar(&v, arquivo, destino, andou).await
    }

    /// O vínculo, se o PIN ou a biometria acabou de liberar; a liberação vale uma vez.
    fn liberado(&self) -> Result<Arc<Vinculo>, ErroNucleo> {
        let Some(v) = self.vinculo() else {
            return Err(ErroNucleo::Recusado("pareie o celular primeiro".into()));
        };
        if !self.liberacao.consumir() {
            return Err(ErroNucleo::Recusado(
                "confirme com o PIN ou a digital".into(),
            ));
        }
        Ok(v)
    }

    /// A casca já passou pela biometria do Android. Ela não contorna um PIN travado.
    pub fn biometria_certa(&self) -> Result<bool, ErroNucleo> {
        let pin = Pin::novo(self.cofre.as_ref());
        if !pin.existe()? || pin.travado()? {
            return Ok(false);
        }
        self.liberacao.liberar();
        Ok(true)
    }

    // ── Controle ────────────────────────────────────────────────────────────────

    pub async fn controle_estado(self: &Arc<Self>) -> Result<EstadoControle, ErroNucleo> {
        self.atualizar().await;
        let teclado = self.aparelho.teclado().await;
        let i = abrir_trava(&self.interno);
        let l = i.ligacao.as_ref();
        let fora = match l {
            Some(l) if l.vinculo.pelo_tunel() => "em_uso",
            Some(l) if l.vinculo.fora().is_some() => "pronto",
            _ => "desligado",
        };
        Ok(EstadoControle {
            no_pc: l
                .and_then(|l| l.situacao.as_ref())
                .is_some_and(|s| s.controle_permitido),
            ligado: self.travas.ligado(),
            parado: self.travas.parado(),
            servico: self.aparelho.servico_ligado(),
            teclado,
            nome_pc: l.map(|l| l.vinculo.nome_pc.clone()).unwrap_or_default(),
            proibidos: self.travas.lista(),
            fora,
        })
    }

    /// Ligar vale mesmo sem o serviço de acessibilidade: a tela mostra o que falta, e nenhuma
    /// ação passa sem ele.
    pub async fn controle_ligar(
        self: &Arc<Self>,
        ligar: bool,
    ) -> Result<EstadoControle, ErroNucleo> {
        if ligar {
            if self.vinculo().is_none() {
                return Err(ErroNucleo::Recusado("pareie o celular primeiro".into()));
            }
            // Sem a notificação com o Parar, o controle não liga.
            self.aparelho
                .primeiro_plano(true)
                .await
                .map_err(ErroNucleo::Recusado)?;
            if let Err(e) = self.travas.ligar(true) {
                self.mostrar_controle(false).await;
                return Err(e);
            }
        } else {
            let desligado = self.travas.ligar(false);
            self.mostrar_controle(false).await;
            desligado?;
        }
        self.controle_estado().await
    }

    /// Vale na hora, antes de qualquer espera; chamado também pelo Parar da notificação.
    pub fn parar(&self) {
        self.travas.parar();
    }

    pub async fn controle_parar(self: &Arc<Self>) -> Result<EstadoControle, ErroNucleo> {
        self.parar();
        self.mostrar_controle(false).await;
        self.controle_estado().await
    }

    pub async fn proibidos_mudar(
        self: &Arc<Self>,
        pacote: &str,
        proibir: bool,
    ) -> Result<EstadoControle, ErroNucleo> {
        if proibir {
            self.travas.proibir(pacote)?;
        } else {
            self.travas.permitir(pacote)?;
        }
        self.controle_estado().await
    }

    async fn mostrar_controle(&self, ligar: bool) {
        if let Err(erro) = self.aparelho.primeiro_plano(ligar).await {
            tracing::warn!(%erro, ligar, "serviço em primeiro plano");
        }
    }

    // ── Rascunho (35.12) ────────────────────────────────────────────────────────

    /// Texto compartilhado com o app; vira rascunho da conversa e nunca é enviado sozinho.
    pub fn rascunho_guardar(&self, texto: &str) {
        let texto = texto.chars().take(MAX_RASCUNHO).collect();
        abrir_trava(&self.interno).rascunho = Some(texto);
    }

    /// Entrega o rascunho uma vez.
    pub fn rascunho_pegar(&self) -> Option<String> {
        abrir_trava(&self.interno).rascunho.take()
    }
}

fn nova_ligacao(vinculo: Arc<Vinculo>, situacao: Option<Situacao>) -> Ligacao {
    Ligacao {
        vinculo,
        parar: CancellationToken::new(),
        perguntado: situacao.is_some().then(Instant::now),
        situacao,
    }
}

fn ja_pareado() -> ErroNucleo {
    ErroNucleo::Recusado("este celular já está pareado; despareie primeiro".into())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cofre::CofreMemoria;
    use crate::teste::pc_tls;
    use axum::http::StatusCode;
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use serde_json::{json, Value};
    use zylos_celular_canal::Acao;
    use zylos_celular_tunel::Destino;

    #[derive(Default)]
    struct Falso {
        primeiro_plano: Mutex<Vec<bool>>,
        recusa: AtomicBool,
    }

    #[async_trait::async_trait]
    impl Executor for Falso {
        fn servico_ligado(&self) -> bool {
            true
        }
        async fn janelas(&self) -> Result<Vec<crate::travas::Janela>, String> {
            Ok(vec![])
        }
        async fn titulo_ativo(&self) -> Option<String> {
            None
        }
        async fn executar(&self, _: &Acao) -> Result<Value, String> {
            Ok(Value::Null)
        }
    }

    #[async_trait::async_trait]
    impl Aparelho for Falso {
        async fn teclado(&self) -> &'static str {
            "desligado"
        }
        async fn primeiro_plano(&self, ligar: bool) -> Result<(), String> {
            if self.recusa.load(Ordering::SeqCst) {
                return Err("abra o app".into());
            }
            abrir_trava(&self.primeiro_plano).push(ligar);
            Ok(())
        }
    }

    impl Avisador for Falso {
        fn aprovacao(&self, _: &str, _: &str) {}
        fn retirar(&self, _: &str) {}
        fn fora_do_alcance(&self) {}
    }

    /// O que `GET /celular/eu` responde; `None` = 401.
    type Eu = Arc<Mutex<Option<Value>>>;

    fn eu(estado: &str, travado: bool) -> Value {
        json!({
            "id": "dev-1", "estado": estado, "conferencia": "4821", "nome": "Meu celular",
            "travado": travado, "controle_permitido": true
        })
    }

    /// Manda `0123456789` caindo no meio na primeira vez; depois só o que falta.
    async fn baixar_aos_pedacos(
        axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
        h: axum::http::HeaderMap,
    ) -> axum::response::Response {
        let r = axum::response::Response::builder().header("etag", "\"v1\"");
        let feito = if q["arquivo"] != "a/b ç.txt" {
            r.status(404).body(axum::body::Body::from(
                r#"{"error":"não achei isso no PC"}"#,
            ))
        } else if h.get("range").is_none() {
            let comeco = async { Ok(bytes::Bytes::from_static(b"0123")) };
            let queda = async {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                Err(std::io::Error::other("caiu"))
            };
            let partes = futures_util::StreamExt::chain(
                futures_util::stream::once(comeco),
                futures_util::stream::once(queda),
            );
            r.header("content-length", "10")
                .body(axum::body::Body::from_stream(partes))
        } else {
            assert_eq!(
                (&h["range"], &h["if-range"]),
                (
                    &axum::http::HeaderValue::from_static("bytes=4-"),
                    &axum::http::HeaderValue::from_static("\"v1\"")
                )
            );
            r.status(206)
                .header("content-range", "bytes 4-9/10")
                .body(axum::body::Body::from("456789"))
        };
        feito.unwrap()
    }

    async fn pc(eu_atual: Eu) -> (SocketAddr, String) {
        let ler = Arc::clone(&eu_atual);
        let travar = Arc::clone(&eu_atual);
        let app = Router::new()
            .route(
                "/api/v1/celular/parear",
                post(|Json(c): Json<Value>| async move {
                    if c["code"] != "ABCDEFGH" {
                        return Err(StatusCode::BAD_REQUEST);
                    }
                    Ok(Json(json!({
                        "device": { "id": "dev-1" }, "token": "tok",
                        "conferencia": "4821", "pendente_ate": 0
                    })))
                }),
            )
            .route(
                "/api/v1/celular/eu",
                get(move || async move {
                    let eu = abrir_trava(&ler).clone();
                    eu.map(Json).ok_or((
                        StatusCode::UNAUTHORIZED,
                        Json(json!({ "erro": "aparelho" })),
                    ))
                }),
            )
            .route(
                "/api/v1/celular/eu/travar",
                post(move || async move {
                    if let Some(eu) = abrir_trava(&travar).as_mut() {
                        eu["travado"] = json!(true);
                    }
                    Json(json!({}))
                }),
            )
            .route(
                "/api/v1/celular/tela/abrir",
                post(|Json(c): Json<Value>| async move {
                    if c["modo"] == "mexer" {
                        let erro = json!({ "erro": "permissao", "error": "mude no PC" });
                        return Err((StatusCode::FORBIDDEN, Json(erro)));
                    }
                    Ok(Json(
                        json!({ "sessao": "s1", "modo": "ver", "segundos": 900 }),
                    ))
                }),
            )
            .route("/api/v1/celular/arquivos/baixar", get(baixar_aos_pedacos));
        pc_tls(app).await
    }

    fn abrir(cofre: Arc<dyn Cofre>) -> (Arc<Celular>, Arc<Falso>) {
        let falso = Arc::new(Falso::default());
        let c = Celular::abrir(cofre, falso.clone(), falso.clone()).unwrap();
        (c, falso)
    }

    /// Já pareado e com PIN 294751 guardados de uma partida anterior.
    async fn guardado(eu: &Eu) -> Arc<dyn Cofre> {
        let (endereco, impressao) = pc(Arc::clone(eu)).await;
        let cofre: Arc<dyn Cofre> = Arc::new(CofreMemoria::default());
        let v = Vinculo::de_teste(endereco, impressao);
        cofre
            .guardar(cofre::VINCULO, &serde_json::to_string(&v).unwrap())
            .unwrap();
        Pin::novo(cofre.as_ref()).criar("294751").unwrap();
        cofre
    }

    async fn ate(c: &Arc<Celular>, quer: impl Fn(&EstadoVinculo) -> bool) -> EstadoVinculo {
        for _ in 0..200 {
            if let Some(l) = &mut abrir_trava(&c.interno).ligacao {
                l.perguntado = None;
            }
            let e = c.vinculo_estado().await.unwrap();
            if quer(&e) {
                return e;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("não chegou: {:?}", c.vinculo_estado().await);
    }

    #[tokio::test]
    async fn do_codigo_digitado_ao_pronto_e_de_volta() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("pendente", false))));
        let (endereco, impressao) = pc(Arc::clone(&eu_pc)).await;
        let cofre: Arc<dyn Cofre> = Arc::new(CofreMemoria::default());
        let (c, falso) = abrir(Arc::clone(&cofre));
        c.iniciar().await.unwrap();
        assert_eq!(c.vinculo_estado().await.unwrap().fase, Fase::SemPar);
        assert!(
            c.parear("Cel", Some("ABCDEFGH")).await.is_err(),
            "sem sondar"
        );
        assert!(c.pin_criar("294751").is_err(), "sem parear");
        assert!(c.controle_ligar(true).await.is_err(), "sem parear");

        let s = c.convite_sondar(&endereco.to_string()).await.unwrap();
        assert_eq!(s.impressao_curta, pareamento::impressao_curta(&impressao));
        let erro = c.parear("Cel", Some("HGFEDCBA")).await.unwrap_err();
        assert!(matches!(erro, ErroNucleo::Codigo), "{erro:?}");
        // Errar o código não obriga a digitar o endereço de novo.
        let p = c.parear("Cel", Some("abcd-efgh")).await.unwrap();
        assert_eq!(p.conferencia, "4821");
        let e = c.vinculo_estado().await.unwrap();
        assert_eq!(e.fase, Fase::EsperandoPc);
        assert_eq!(e.conferencia.as_deref(), Some("4821"));
        assert!(
            c.parear("Cel", Some("ABCDEFGH")).await.is_err(),
            "já pareado"
        );

        *abrir_trava(&eu_pc) = Some(eu("ativo", false));
        ate(&c, |e| e.fase == Fase::SemPin).await;
        c.pin_criar("294751").unwrap();
        assert!(c.pin_criar("294752").is_err(), "não troca o PIN por aqui");
        let e = c.vinculo_estado().await.unwrap();
        assert_eq!(e.fase, Fase::Pronto);
        assert!(e.pc.is_some_and(|p| !p.is_empty()));
        let e = c.controle_ligar(true).await.unwrap();
        assert!(e.ligado && e.no_pc && !e.parado);

        // O PC revogou: some tudo, inclusive o controle.
        *abrir_trava(&eu_pc) = None;
        ate(&c, |e| e.fase == Fase::SemPar).await;
        for nome in [cofre::VINCULO, cofre::PIN] {
            assert_eq!(cofre.ler(nome).unwrap(), None, "{nome}");
        }
        assert!(!c.travas.ligado());
        assert!(c.no_proxy.read().await.is_none());
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(abrir_trava(&falso.primeiro_plano).last(), Some(&false));
    }

    #[tokio::test]
    async fn partida_a_frio_sem_pc_abre_o_cockpit() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let cofre = guardado(&eu_pc).await;
        let mut v: Value =
            serde_json::from_str(&cofre.ler(cofre::VINCULO).unwrap().unwrap()).unwrap();
        v["enderecos"] = json!(["127.0.0.1:1"]);
        cofre.guardar(cofre::VINCULO, &v.to_string()).unwrap();
        let (c, _) = abrir(cofre);
        c.iniciar().await.unwrap();
        assert_eq!(c.vinculo_estado().await.unwrap().fase, Fase::Pronto);
        assert!(
            !c.controle_estado().await.unwrap().no_pc,
            "sem resposta = não"
        );
        // Desparear não depende do PC.
        c.desparear().await.unwrap();
        assert_eq!(c.vinculo_estado().await.unwrap().fase, Fase::SemPar);
    }

    #[tokio::test]
    async fn pin_errado_trava_avisa_o_pc_e_so_ele_destrava() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let (c, _) = abrir(guardado(&eu_pc).await);
        c.iniciar().await.unwrap();
        assert!(c.pin_conferir("294751").unwrap().certo);
        assert!(c.liberacao.consumir());
        assert!(c.biometria_certa().unwrap());
        for _ in 0..5 {
            assert!(!c.pin_conferir("000000").unwrap().certo);
        }
        assert!(
            c.pin_conferir("294751").unwrap().travado,
            "certo já não vale"
        );
        assert!(!c.biometria_certa().unwrap(), "a biometria não contorna");
        assert!(!c.liberacao.consumir(), "a liberação de antes caiu");
        let chegou = || abrir_trava(&eu_pc).as_ref().unwrap()["travado"] == json!(true);
        for _ in 0..100 {
            if chegou() && !c.avisando_trava.load(Ordering::SeqCst) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(chegou());
        assert!(ate(&c, |_| true).await.travado);

        *abrir_trava(&eu_pc) = Some(eu("ativo", false));
        ate(&c, |e| !e.travado).await;
        assert!(c.pin_conferir("294751").unwrap().certo);
    }

    /// A resposta que saiu do PC antes de ele saber da trava não pode destravar.
    #[tokio::test]
    async fn resposta_velha_nao_destrava() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let (c, _) = abrir(guardado(&eu_pc).await);
        for _ in 0..5 {
            Pin::novo(c.cofre.as_ref()).conferir("000000").unwrap();
        }
        Pin::novo(c.cofre.as_ref()).marcar_avisado().unwrap();
        abrir_trava(&c.interno).trava_avisada = Some(Instant::now() + Duration::from_secs(60));
        assert_eq!(c.perguntar().await, Some(true));
        assert!(Pin::novo(c.cofre.as_ref()).travado().unwrap());
    }

    #[tokio::test]
    async fn esquecer_o_vinculo_antigo_nao_apaga_o_novo() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let cofre = guardado(&eu_pc).await;
        let (c, _) = abrir(Arc::clone(&cofre));
        let antigo = Arc::new(Vinculo::de_teste(
            ([127, 0, 0, 1], 1).into(),
            "00".repeat(32),
        ));
        c.esquecer(&antigo).await.unwrap();
        assert!(c.vinculo().is_some());
        assert!(cofre.ler(cofre::VINCULO).unwrap().is_some());
    }

    #[tokio::test]
    async fn sem_o_parar_na_notificacao_o_controle_nao_liga() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let (c, falso) = abrir(guardado(&eu_pc).await);
        falso.recusa.store(true, Ordering::SeqCst);
        assert!(c.controle_ligar(true).await.is_err());
        assert!(!c.travas.ligado());
        falso.recusa.store(false, Ordering::SeqCst);
        c.controle_ligar(true).await.unwrap();
        let e = c.controle_parar().await.unwrap();
        assert!(e.parado && !e.ligado);
        assert_eq!(*abrir_trava(&falso.primeiro_plano), [true, false]);
        assert!(c.controle_ligar(true).await.unwrap().ligado, "retomar");
    }

    /// O PC ligou o acesso pela internet: o app registra a chave uma vez e guarda; desligou,
    /// o app esquece; recusou, o pareamento fica como estava.
    #[tokio::test]
    async fn fora_de_casa_segue_o_que_o_pc_oferece() {
        let destino = Destino {
            id: Chave::nova().id(),
            pontes: vec!["https://ponte.exemplo".into()],
        };
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let registros = Arc::new(Mutex::new(Vec::<String>::new()));
        let recusar = Arc::new(AtomicBool::new(true));
        let (ler, anotar, negar) = (eu_pc.clone(), registros.clone(), recusar.clone());
        let oferta = destino.clone();
        let app = Router::new()
            .route(
                "/api/v1/celular/eu",
                get(move || async move { Json(abrir_trava(&ler).clone()) }),
            )
            .route(
                "/api/v1/celular/eu/fora",
                post(move |Json(c): Json<Value>| async move {
                    if negar.load(Ordering::SeqCst) {
                        return Err(StatusCode::CONFLICT);
                    }
                    abrir_trava(&anotar).push(c["chave"].as_str().unwrap().into());
                    Ok(Json(oferta))
                }),
            );
        let (endereco, impressao) = pc_tls(app).await;
        let cofre: Arc<dyn Cofre> = Arc::new(CofreMemoria::default());
        let v = Vinculo::de_teste(endereco, impressao);
        cofre
            .guardar(cofre::VINCULO, &serde_json::to_string(&v).unwrap())
            .unwrap();
        let (c, _) = abrir(Arc::clone(&cofre));
        let no_cofre = || {
            let texto = cofre.ler(cofre::VINCULO).unwrap().unwrap();
            serde_json::from_str::<Vinculo>(&texto).unwrap().fora()
        };
        let oferecer = |registrada: bool| {
            let mut e = eu("ativo", false);
            e["fora"] = json!({
                "id": destino.id, "pontes": destino.pontes, "registrada": registrada
            });
            *abrir_trava(&eu_pc) = Some(e);
        };

        oferecer(false);
        assert_eq!(c.perguntar().await, Some(true));
        assert_eq!(no_cofre(), None);

        recusar.store(false, Ordering::SeqCst);
        assert_eq!(c.perguntar().await, Some(true));
        oferecer(true);
        assert_eq!(c.perguntar().await, Some(true));
        let guardado = no_cofre().unwrap();
        assert_eq!(guardado.destino, destino);
        let chave = Chave::de_hex(&guardado.chave).unwrap().id();
        assert_eq!(*abrir_trava(&registros), [chave]);
        assert_eq!(c.controle_estado().await.unwrap().fora, "pronto");

        *abrir_trava(&eu_pc) = Some(eu("ativo", false));
        assert_eq!(c.perguntar().await, Some(true));
        assert_eq!(no_cofre(), None);
        assert_eq!(c.controle_estado().await.unwrap().fora, "desligado");
    }

    #[test]
    fn rascunho_corta_por_caractere_e_sai_uma_vez() {
        let (c, _) = abrir(Arc::new(CofreMemoria::default()));
        c.rascunho_guardar(&"é".repeat(MAX_RASCUNHO + 1));
        assert_eq!(c.rascunho_pegar().unwrap().chars().count(), MAX_RASCUNHO);
        assert_eq!(c.rascunho_pegar(), None);
    }

    #[tokio::test]
    async fn tela_do_pc_pede_o_pin_a_cada_abertura() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let (c, _) = abrir(guardado(&eu_pc).await);
        c.iniciar().await.unwrap();
        ate(&c, |e| e.fase == Fase::Pronto).await;

        let sem_pin = c.tela_abrir("ver").await.unwrap_err();
        assert_eq!(sem_pin.to_string(), "confirme com o PIN ou a digital");

        assert!(c.pin_conferir("294751").unwrap().certo);
        assert!(c.tela_abrir("tudo").await.is_err(), "modo inventado");
        assert_eq!(c.tela_abrir("ver").await.unwrap().segundos, 900);
        assert!(c.tela_abrir("ver").await.is_err(), "o PIN vale uma vez");

        assert!(c.pin_conferir("294751").unwrap().certo);
        let recusa = c.tela_abrir("mexer").await.unwrap_err();
        assert_eq!(recusa.to_string(), "mude no PC");
    }

    #[tokio::test]
    async fn arquivo_continua_de_onde_a_rede_caiu() {
        let eu_pc: Eu = Arc::new(Mutex::new(Some(eu("ativo", false))));
        let (c, _) = abrir(guardado(&eu_pc).await);
        c.iniciar().await.unwrap();
        ate(&c, |e| e.fase == Fase::Pronto).await;
        let pasta = tempfile::tempdir().unwrap();
        let destino = pasta.path().join("x");

        let sem_pin = c.arquivo_baixar("a/b ç.txt", &destino, |_, _| {}).await;
        assert!(sem_pin.is_err() && !destino.exists());

        assert!(c.pin_conferir("294751").unwrap().certo);
        let ultimo = Mutex::new((0, 0));
        c.arquivo_baixar("a/b ç.txt", &destino, |f, t| {
            *abrir_trava(&ultimo) = (f, t);
        })
        .await
        .unwrap();
        assert_eq!(std::fs::read(&destino).unwrap(), b"0123456789");
        assert_eq!(*abrir_trava(&ultimo), (10, 10));

        assert!(c.pin_conferir("294751").unwrap().certo);
        let nada = c.arquivo_baixar("z", &destino, |_, _| {}).await;
        assert_eq!(nada.unwrap_err().to_string(), "não achei isso no PC");
    }
}
