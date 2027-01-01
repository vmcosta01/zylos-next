//! Navegador real como ferramentas: `navegador.abrir`, `.ler`, `.retrato`, `.clicar`, `.digitar`,
//! `.tecla`, `.captura`, `.preencher_codigo` (`codigo`) e `.fechar`.
//!
//! Um Chrome (ou Edge, ou Chromium) sem janela é aberto na primeira chamada e reaproveitado;
//! cada execução tem a sua aba. Use quando `web.ler` não basta: página que depende de
//! JavaScript, login ou formulário.
//!
//! - Endereços internos são bloqueados (proteção contra SSRF), como em `web.ler`, na URL
//!   pedida e na URL final depois de carregar.
//! - `digitar` é escrita externa e pede aprovação (equivalência pelo seletor).
//! - `clicar` e `tecla` contam como rede: podem enviar formulário já preenchido, mas o
//!   preenchimento já passou por aprovação.
//! - Login que a pessoa deu ao bot (F32.14, [`logins`]): o site abre no navegador só daquele
//!   login, e a página não sai do site escolhido. Clicar em algo que não é link e apertar Enter
//!   pedem aprovação ali.
//! - Perfil persistente (logins guardados): `ZYLOS_NAVEGADOR_PERFIL`. Executável:
//!   `ZYLOS_CHROME`. Com janela: `ZYLOS_NAVEGADOR_JANELA=1`.

mod codigo;
mod desenhar;
mod explorar;
mod furtivo;
mod leve;
pub mod logins;
mod observar;
mod segredo_na_tela;
mod site;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use url::Url;
use zylos_browser::cdp::{Aba, ErroCdp, Navegador, OpcoesNavegador};
use zylos_pensar::conversa::Parte;

pub use desenhar::{Desenho, Papel};
pub use observar::{Observacao, PedidoNaPagina};
pub use site::ferramentas as roteiros_de_site;

use crate::furtivo::Uso;
use crate::roteiro::{validar_acoes, AcaoPagina, CookieSimples, Roteiro};
use crate::trava_navegador::TravaNavegador;
use crate::web::{html_para_markdown, resolver_seguro, OpcoesWeb};
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Abas abertas ao mesmo tempo; a mais antiga fecha quando passa disto.
const MAX_ABAS: usize = 4;
const MAX_TEXTO: usize = 30_000;

fn falha(e: ErroCdp) -> ErroFerramenta {
    match e {
        ErroCdp::SemNavegador | ErroCdp::NaoAbriu(_) | ErroCdp::Caiu => {
            ErroFerramenta::falhou(e.to_string())
        }
        ErroCdp::TempoEsgotado(m) => {
            ErroFerramenta::falhou(format!("o navegador demorou demais ({m})"))
        }
        ErroCdp::Protocolo(m) => ErroFerramenta::falhou(m),
    }
}

/// Registro global de instâncias vivas para inspeção e limpeza (F34.13).
static TODAS: std::sync::Mutex<Vec<std::sync::Weak<Sessoes>>> = std::sync::Mutex::new(Vec::new());

/// Devolve as sessões ainda vivas e remove as que já foram liberadas (F34.13).
pub fn todas() -> Vec<Arc<Sessoes>> {
    let mut guarda = TODAS.lock().expect("mutex global envenenado");
    let vivas: Vec<Arc<Sessoes>> = guarda.iter().filter_map(std::sync::Weak::upgrade).collect();
    *guarda = vivas.iter().map(Arc::downgrade).collect();
    vivas
}

/// Fecha os navegadores abertos, para um programa que vai terminar.
pub async fn encerrar_todos() {
    for s in todas() {
        s.fechar_navegador_se(|| true).await;
        let perfis = std::mem::take(&mut *s.perfis.lock().await);
        for nav in perfis.into_values().filter_map(Arc::into_inner) {
            nav.encerrar().await;
        }
    }
    logins::encerrar_robos().await;
}

/// Testes com navegador de verdade, um por vez: vários abrindo juntos numa máquina fria (CI do
/// Windows) passam do tempo-limite dos comandos.
#[cfg(test)]
pub(crate) static UM_CHROME: Mutex<()> = Mutex::const_new(());

/// A página aberta de uma execução.
struct AbaAberta {
    aba: Arc<Aba>,
    usada: Instant,
    /// Aberta com um login que a pessoa deu ao bot.
    login: Option<(logins::Login, logins::Uso)>,
}

impl AbaAberta {
    async fn fechar(self) {
        if let Some((_, uso)) = &self.login {
            // O navegador do login já fechou: pedir algo a ele só esperaria o tempo-limite.
            if !logins::vale(uso).await {
                return;
            }
        }
        // Ignora erro de fechamento: a aba já pode ter sido encerrada.
        let _ = self.aba.fechar().await;
        if let Some((_, uso)) = &self.login {
            logins::soltar(uso).await;
        }
    }
}

/// O navegador compartilhado e as abas por execução.
pub struct Sessoes {
    opcoes: OpcoesNavegador,
    web: OpcoesWeb,
    navegador: Mutex<Option<Navegador>>,
    abas: Mutex<HashMap<String, AbaAberta>>,
    /// Um navegador por pasta de perfil (login guardado), aberto quando preciso.
    perfis: Mutex<HashMap<PathBuf, Arc<Navegador>>>,
    /// Refs `@eN` do último retrato de cada execução (F34.24): duráveis entre retratos.
    refs: Mutex<HashMap<String, zylos_browser::snapshot::Refs>>,
    /// Códigos de verificação preenchidos em cada execução (F79.14), para nenhuma leitura da
    /// página os devolver ao modelo.
    codigos: Mutex<HashMap<String, Vec<String>>>,
    /// O que cada execução fez no site aberto, para virar roteiro (F93.7).
    passos: Mutex<HashMap<String, site::Gravacao>>,
    /// Os motivos mostrados na última pergunta de cada chamada (execução e chamada): a ação só
    /// sai se nada novo apareceu na página desde então.
    perguntados: Mutex<HashMap<(String, String), Vec<String>>>,
    /// Toda conexão do navegador passa por uma trava que confere e fixa o IP (F69.1).
    travado: bool,
    trava: Mutex<Option<TravaNavegador>>,
    /// O motor leve (F34.24), se a pessoa ligou.
    leve: Option<leve::Leve>,
    /// Os logins que a pessoa deu aos bots (F32.14).
    logins: Option<logins::Logins>,
}

/// O que [`Sessoes::foto_da_pagina`] traz.
pub struct FotoPagina {
    /// A página inteira, em PNG, até [`ALTURA_MAXIMA_FOTO`].
    pub png: Vec<u8>,
    /// A página era mais alta que a foto?
    pub cortada: bool,
    /// O conteúdo ainda mudava sozinho, ou havia busca em aberto, quando a espera acabou?
    pub mudando: bool,
    /// O que o script pedido devolveu.
    pub dados: Value,
    /// O HTML já desenhado pelo JavaScript da página.
    pub html: String,
    /// Endereço final.
    pub url: String,
}

/// Altura máxima, em pixels, da foto da página inteira.
pub const ALTURA_MAXIMA_FOTO: u32 = 8000;

/// Desce a página aos poucos, para acordar imagem que só carrega ao aparecer, e volta ao topo.
const ROLAR_TUDO: &str = "(async () => { const dorme = (ms) => new Promise((r) => setTimeout(r, ms)); \
    for (let i = 0; i < 40 && scrollY + innerHeight < document.documentElement.scrollHeight - 1; i++) { \
    scrollBy({top: innerHeight, behavior: 'instant'}); await dorme(80); } \
    scrollTo({top: 0, behavior: 'instant'}); })()";
/// Conta o que muda no conteúdo da página, para [`esperar_montar`] saber quando ela parou.
const CONTAR_MUDANCAS: &str = "(() => { window.__zylosMudou = 0; \
    new MutationObserver((l) => { window.__zylosMudou += l.length; }) \
    .observe(document, {childList: true, characterData: true, subtree: true}); })()";
/// Página que se monta depois de carregar: o mínimo que se olha (ela pode parecer pronta e
/// completar por temporizador), quanto tempo parada conta como pronta, e o máximo.
const MONTAR_NO_MINIMO: Duration = Duration::from_secs(8);
const PARADA: Duration = Duration::from_millis(2500);
const PARADA_DEPOIS_DE_ROLAR: Duration = Duration::from_millis(800);
const MONTAR_NO_MAXIMO: Duration = Duration::from_secs(15);
/// Espera imagens e fontes (até 5 s) e o próximo desenho da tela.
const ESPERAR_DESENHO: &str = "(async () => { const dorme = (ms) => new Promise((r) => setTimeout(r, ms)); \
    const fim = Date.now() + 5000; \
    while (Date.now() < fim && (document.fonts.status !== 'loaded' || \
    [...document.images].some((i) => !i.complete))) await dorme(100); \
    await Promise.race([dorme(500), new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))]); })()";

/// Navegadores de perfil abertos ao mesmo tempo; o mais antigo fecha quando passa disto.
const MAX_PERFIS: usize = 3;

impl Sessoes {
    pub fn nova(opcoes: OpcoesNavegador, web: OpcoesWeb) -> Arc<Self> {
        Self::montar(opcoes, web, false, None, None)
    }

    fn montar(
        opcoes: OpcoesNavegador,
        web: OpcoesWeb,
        travado: bool,
        leve: Option<leve::Leve>,
        logins: Option<logins::Logins>,
    ) -> Arc<Self> {
        let sessao = Arc::new(Sessoes {
            opcoes,
            web,
            navegador: Mutex::new(None),
            abas: Mutex::new(HashMap::new()),
            perfis: Mutex::new(HashMap::new()),
            refs: Mutex::new(HashMap::new()),
            codigos: Mutex::default(),
            passos: Mutex::default(),
            perguntados: Mutex::default(),
            travado,
            trava: Mutex::default(),
            leve,
            logins,
        });
        if let Ok(mut guarda) = TODAS.lock() {
            guarda.push(Arc::downgrade(&sessao));
        }
        sessao
    }

    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Arc<Self> {
        Self::do_ambiente_com(ambiente, OpcoesWeb::do_ambiente(ambiente))
    }

    /// Como [`Self::do_ambiente`], com os logins que a pessoa deu aos bots: é o navegador das
    /// ferramentas deles.
    pub fn dos_bots(ambiente: &dyn Fn(&str) -> Option<String>) -> Arc<Self> {
        let web = OpcoesWeb::do_ambiente(ambiente);
        let logins = logins::Logins::do_ambiente(ambiente);
        Self::montar(
            Self::opcoes_do_ambiente(ambiente),
            web,
            false,
            None,
            Some(logins),
        )
    }

    /// Navegador do ambiente com outras regras de rede (por exemplo, rede local liberada).
    pub fn do_ambiente_com(ambiente: &dyn Fn(&str) -> Option<String>, web: OpcoesWeb) -> Arc<Self> {
        Self::nova(Self::opcoes_do_ambiente(ambiente), web)
    }

    /// Como [`Self::do_ambiente_com`], com a rede inteira do navegador (imagens, scripts,
    /// redirecionamentos) presa às regras de `web`, sem troca de DNS no meio.
    pub fn travadas_do_ambiente(
        ambiente: &dyn Fn(&str) -> Option<String>,
        web: OpcoesWeb,
    ) -> Arc<Self> {
        let leve = leve::Leve::do_ambiente(ambiente);
        Self::montar(Self::opcoes_do_ambiente(ambiente), web, true, leve, None)
    }

    fn opcoes_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> OpcoesNavegador {
        let v = |n: &str| ambiente(n).filter(|s| !s.trim().is_empty());
        OpcoesNavegador {
            executavel: v("ZYLOS_CHROME").map(Into::into),
            perfil: v("ZYLOS_NAVEGADOR_PERFIL").map(Into::into),
            sem_janela: v("ZYLOS_NAVEGADOR_JANELA").as_deref() != Some("1"),
            ..Default::default()
        }
    }

    async fn abrir(&self, mut op: OpcoesNavegador) -> Result<Navegador, ErroFerramenta> {
        if self.travado {
            let mut trava = self.trava.lock().await;
            if trava.is_none() {
                *trava = Some(
                    TravaNavegador::iniciar(self.web.clone(), None)
                        .await
                        .map_err(|e| ErroFerramenta::falhou(format!("trava de rede: {e}")))?,
                );
            }
            op.argumentos = trava.iter().flat_map(TravaNavegador::argumentos).collect();
        }
        Navegador::abrir(&op).await.map_err(falha)
    }

    /// Fecha o navegador compartilhado se `ocioso` ainda valer com ele travado.
    pub(crate) async fn fechar_navegador_se(&self, ocioso: impl Fn() -> bool) {
        let mut nav = self.navegador.lock().await;
        if ocioso() {
            if let Some(n) = nav.take() {
                n.encerrar().await;
            }
            if let Some(leve) = &self.leve {
                leve.fechar().await;
            }
        }
    }

    async fn aba(&self, id: &str) -> Result<Arc<Aba>, ErroFerramenta> {
        self.aba_com(id, None).await
    }

    /// A aba da execução, no navegador compartilhado ou no do login pedido. Trocar de um para o
    /// outro fecha a página de antes.
    async fn aba_com(
        &self,
        id: &str,
        login: Option<logins::Login>,
    ) -> Result<Arc<Aba>, ErroFerramenta> {
        let mut abas = self.abas.lock().await;
        if let Some(a) = abas.get_mut(id) {
            let serve = match (&a.login, &login) {
                (None, None) => true,
                (Some((atual, uso)), Some(l)) => {
                    atual == l && logins::vale(uso).await && a.aba.url().await.is_ok()
                }
                _ => false,
            };
            if serve {
                a.usada = Instant::now();
                return Ok(a.aba.clone());
            }
        }
        if let Some(a) = abas.remove(id) {
            a.fechar().await;
            self.refs.lock().await.remove(id);
        }
        if abas.len() >= MAX_ABAS {
            let velha = abas.iter().min_by_key(|(_, a)| a.usada);
            if let Some(a) = velha.map(|(k, _)| k.clone()).and_then(|k| abas.remove(&k)) {
                a.fechar().await;
            }
        }
        let (aba, login) = match login.zip(self.logins.as_ref()) {
            Some((l, logins)) => {
                let (aba, uso) = logins.abrir_aba(&l, self.opcoes.clone()).await?;
                (aba, Some((l, uso)))
            }
            None => {
                let mut nav = self.navegador.lock().await;
                // Navegador que caiu (ou foi fechado) é aberto de novo.
                let vivo = match nav.as_ref() {
                    Some(n) => n.versao().await.is_ok(),
                    None => false,
                };
                if !vivo {
                    abas.retain(|_, a| a.login.is_some());
                    *nav = Some(self.abrir(self.opcoes.clone()).await?);
                }
                let n = nav.as_ref().expect("acabou de abrir");
                (n.nova_aba().await.map_err(falha)?, None)
            }
        };
        let aba = Arc::new(aba);
        let aberta = AbaAberta {
            aba: aba.clone(),
            usada: Instant::now(),
            login,
        };
        abas.insert(id.to_string(), aberta);
        Ok(aba)
    }

    async fn aba_existente(&self, id: &str) -> Result<Arc<Aba>, ErroFerramenta> {
        let aba = self
            .abas
            .lock()
            .await
            .get_mut(id)
            .map(|a| {
                a.usada = Instant::now();
                a.aba.clone()
            })
            .ok_or_else(|| {
                ErroFerramenta::falhou("nenhuma página aberta; use navegador.abrir antes")
            })?;
        self.conferir_login(id).await?;
        Ok(aba)
    }

    /// O site do login em que a página da execução está aberta, se for o caso.
    async fn site_do_login(&self, id: &str) -> Option<String> {
        let abas = self.abas.lock().await;
        abas.get(id)?.login.as_ref().map(|(l, _)| l.site.clone())
    }

    /// Página aberta com login não sai do site escolhido, e para quando a pessoa pega o login de
    /// volta.
    async fn conferir_login(&self, id: &str) -> Result<(), ErroFerramenta> {
        let (aba, (login, uso)) = match self.abas.lock().await.get(id) {
            Some(AbaAberta {
                aba,
                login: Some(l),
                ..
            }) => (aba.clone(), l.clone()),
            _ => return Ok(()),
        };
        let site = &login.site;
        if !logins::vale(&uso).await {
            return Err(ErroFerramenta::falhou(format!(
                "a pessoa abriu ou apagou o login de {site}, e esta página fechou; use \
                 navegador.abrir de novo quando ela terminar"
            )));
        }
        let url = aba.url().await.map_err(falha)?;
        let fora = Url::parse(&url).is_ok_and(|u| u.has_host() && !login.cobre(&u));
        if fora {
            let _ = aba.navegar("about:blank").await;
            return Err(ErroFerramenta::Negada(format!(
                "este login só vale em {site}, e a página saiu dele. Se o site pediu para entrar \
                 de novo, peça à pessoa para abrir a janela de login em Preferências"
            )));
        }
        Ok(())
    }

    async fn checar_url(&self, texto: &str) -> Result<Url, ErroFerramenta> {
        let u = Url::parse(texto)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("URL inválida: {e}")))?;
        if !matches!(u.scheme(), "http" | "https") {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "só http e https".into(),
            ));
        }
        resolver_seguro(&u, &self.web).await?;
        Ok(u)
    }

    /// Abre `url` numa aba própria do rastreador e devolve o HTML já desenhado pelo
    /// JavaScript (para o crawler, quando a página precisa de JS).
    pub async fn html_renderizado(&self, url: &str) -> Result<String, ErroFerramenta> {
        let u = self.checar_url(url).await?;
        let aba = self.aba("rastreador").await?;
        aba.navegar(u.as_str()).await.map_err(falha)?;
        let final_ = aba.url().await.map_err(falha)?;
        if final_.starts_with("http") {
            if let Err(e) = self.checar_url(&final_).await {
                let _ = aba.navegar("about:blank").await;
                return Err(e);
            }
        }
        aba.html().await.map_err(falha)
    }

    /// O navegador de um perfil (abre na primeira vez; reabre se caiu).
    async fn do_perfil(&self, perfil: &Path) -> Result<Arc<Navegador>, ErroFerramenta> {
        let mut m = self.perfis.lock().await;
        if let Some(n) = m.get(perfil) {
            if n.versao().await.is_ok() {
                return Ok(n.clone());
            }
            m.remove(perfil);
        }
        if m.len() >= MAX_PERFIS {
            if let Some(k) = m.keys().next().cloned() {
                m.remove(&k);
            }
        }
        let op = OpcoesNavegador {
            perfil: Some(perfil.to_path_buf()),
            ..self.opcoes.clone()
        };
        let n = Arc::new(self.abrir(op).await?);
        m.insert(perfil.to_path_buf(), n.clone());
        Ok(n)
    }

    /// Uma aba isolada no navegador compartilhado.
    async fn aba_isolada(&self) -> Result<Aba, ErroFerramenta> {
        let mut nav = self.navegador.lock().await;
        let vivo = match nav.as_ref() {
            Some(n) => n.versao().await.is_ok(),
            None => false,
        };
        if !vivo {
            self.abas.lock().await.clear();
            *nav = Some(self.abrir(self.opcoes.clone()).await?);
        }
        nav.as_ref()
            .expect("acabou de abrir")
            .nova_aba_isolada()
            .await
            .map_err(falha)
    }

    /// Abre `url` com o roteiro: no perfil pedido (login guardado) ou numa aba isolada com
    /// os cookies dados; faz as ações (rolar, clicar, digitar...) e devolve o HTML final. A
    /// URL pedida e a final passam pela mesma proteção contra endereços internos.
    pub async fn html_com_roteiro(&self, url: &str, r: &Roteiro) -> Result<String, ErroFerramenta> {
        let u = self.checar_url(url).await?;
        let mut motivo_leve = None;
        // Nunca com login (perfil ou cookies) nem com ações na página.
        if r.vazio() {
            let uso =
                Uso::para(self.web.casa_furtivo.as_deref(), &u).map_err(ErroFerramenta::falhou)?;
            if let Some(uso) = uso {
                uso.registrar(&u, "navegador");
                return furtivo::html_furtivo(&self.opcoes, &self.web, &uso.rodizio, &u).await;
            }
            if let Some(leve) = &self.leve {
                match leve.html(self, &u).await {
                    Ok(html) => return Ok(html),
                    Err(motivo) => {
                        tracing::info!(%motivo, "motor leve não serviu; abrindo o Chrome");
                        motivo_leve = Some(motivo);
                    }
                }
            }
        }
        let aba = match &r.perfil {
            Some(p) => self.do_perfil(p).await?.nova_aba().await.map_err(falha)?,
            None => self.aba_isolada().await.map_err(|e| match &motivo_leve {
                Some(m) => ErroFerramenta::falhou(format!("{e} (antes, o motor leve: {m})")),
                None => e,
            })?,
        };
        let resultado = async {
            aba.definir_cookies(cookies_cdp(&r.cookies, &u))
                .await
                .map_err(falha)?;
            aba.navegar(u.as_str()).await.map_err(falha)?;
            self.conferir_final(&aba).await?;
            fazer_acoes(&aba, &r.acoes).await?;
            assentar(&aba).await;
            self.conferir_final(&aba).await?;
            aba.html().await.map_err(falha)
        }
        .await;
        let _ = aba.fechar().await;
        resultado
    }

    /// Faz login no perfil: abre `url`, faz as ações (digitar usuário e senha, clicar em
    /// entrar), confere que `verificar` (um seletor que só existe logado) apareceu e devolve
    /// a URL final e os cookies do perfil. O próprio perfil guarda a sessão para depois.
    pub async fn entrar(
        &self,
        perfil: &Path,
        url: &str,
        acoes: &[AcaoPagina],
        verificar: Option<&str>,
    ) -> Result<(String, Vec<CookieSimples>), ErroFerramenta> {
        let u = self.checar_url(url).await?;
        let nav = self.do_perfil(perfil).await?;
        let aba = nav.nova_aba().await.map_err(falha)?;
        let resultado = async {
            aba.navegar(u.as_str()).await.map_err(falha)?;
            self.conferir_final(&aba).await?;
            fazer_acoes(&aba, acoes).await?;
            if let Some(sel) = verificar {
                if !esperar_seletor(&aba, sel, Duration::from_secs(15)).await? {
                    return Err(ErroFerramenta::falhou(format!(
                        "o login não se confirmou: {sel} não apareceu"
                    )));
                }
            }
            let final_ = self.conferir_final(&aba).await?;
            let cookies = nav.cookies().await.map_err(falha)?;
            Ok((final_, cookies_simples(&cookies)))
        }
        .await;
        let _ = aba.fechar().await;
        resultado
    }

    /// Os cookies guardados num perfil (para mandar também nas buscas sem navegador).
    pub async fn cookies_do_perfil(
        &self,
        perfil: &Path,
    ) -> Result<Vec<CookieSimples>, ErroFerramenta> {
        let nav = self.do_perfil(perfil).await?;
        Ok(cookies_simples(&nav.cookies().await.map_err(falha)?))
    }

    /// Fecha o navegador do perfil (antes de apagar a pasta, por exemplo).
    pub async fn fechar_perfil(&self, perfil: &Path) {
        self.perfis.lock().await.remove(perfil);
    }

    async fn conferir_final(&self, aba: &Aba) -> Result<String, ErroFerramenta> {
        let final_ = aba.url().await.map_err(falha)?;
        if final_.starts_with("http") {
            if let Err(e) = self.checar_url(&final_).await {
                let _ = aba.navegar("about:blank").await;
                return Err(e);
            }
        }
        Ok(final_)
    }

    /// Foto da página inteira na largura pedida e o valor de `script`, avaliado na mesma
    /// página depois de `preparar`. `local` é a única origem do próprio computador aceita (a
    /// prévia do clone, `http://127.0.0.1:PORTA`), e com ela a página não pode ir para outro
    /// lugar; sem ela vale a proteção contra endereços internos.
    pub async fn foto_da_pagina(
        &self,
        url: &str,
        local: Option<&str>,
        largura: u32,
        preparar: &str,
        script: &str,
    ) -> Result<FotoPagina, ErroFerramenta> {
        let origem = |t: &str| Url::parse(t).ok().map(|u| u.origin());
        let conferir = |u: String| async move {
            match local {
                Some(l) if origem(l).is_some() && origem(l) == origem(&u) => Ok(()),
                Some(_) => Err(ErroFerramenta::falhou("a página saiu da prévia local")),
                None => self.checar_url(&u).await.map(|_| ()),
            }
        };
        conferir(url.to_string()).await?;
        let aba = self.aba_isolada().await?;
        let resultado = async {
            aba.comando(
                "Emulation.setDeviceMetricsOverride",
                json!({"width": largura, "height": 900, "deviceScaleFactor": 1, "mobile": false}),
            )
            .await
            .map_err(falha)?;
            // A prévia não roda script: o que ela mostra já veio pronto.
            let mut rede = None;
            if local.is_none() {
                rede = Some(aba.eventos());
                aba.comando("Network.enable", json!({}))
                    .await
                    .map_err(falha)?;
            }
            conferir(aba.navegar(url).await.map_err(falha)?).await?;
            let mut mudando = false;
            if let Some(rede) = &mut rede {
                aba.avaliar(CONTAR_MUDANCAS).await.map_err(falha)?;
                mudando = !esperar_montar(&aba, rede, MONTAR_NO_MINIMO, PARADA).await?;
            }
            aba.avaliar(ROLAR_TUDO).await.map_err(falha)?;
            if let Some(rede) = &mut rede {
                mudando |=
                    !esperar_montar(&aba, rede, Duration::ZERO, PARADA_DEPOIS_DE_ROLAR).await?;
            }
            aba.avaliar(preparar).await.map_err(falha)?;
            aba.avaliar(ESPERAR_DESENHO).await.map_err(falha)?;
            // De novo: a página pode ter ido a outro endereço enquanto rolava.
            let final_ = aba.url().await.map_err(falha)?;
            conferir(final_.clone()).await?;
            if local.is_none() && self.segredo_na_tela(&aba).await? {
                return Err(ErroFerramenta::Negada(
                    "a página mostra uma senha ou chave; a foto não foi tirada. Leia com navegador.retrato ou esconda o campo".into(),
                ));
            }
            let html = aba.html().await.map_err(falha)?;
            let dados = aba.avaliar(script).await.map_err(falha)?;
            let inteira = aba.altura().await.map_err(falha)?.max(1.0);
            let altura = inteira.min(f64::from(ALTURA_MAXIMA_FOTO));
            let r = aba
                .comando(
                    "Page.captureScreenshot",
                    json!({
                        "format": "png",
                        "captureBeyondViewport": true,
                        "clip": {"x": 0, "y": 0, "width": largura, "height": altura, "scale": 1}
                    }),
                )
                .await
                .map_err(falha)?;
            let png = base64::engine::general_purpose::STANDARD
                .decode(r["data"].as_str().unwrap_or_default())
                .ok()
                .filter(|b| !b.is_empty())
                .ok_or_else(|| ErroFerramenta::falhou("o navegador não devolveu a foto"))?;
            Ok(FotoPagina {
                png,
                cortada: inteira > altura,
                mudando,
                dados,
                html,
                url: final_,
            })
        }
        .await;
        let _ = aba.fechar().await;
        resultado
    }

    /// Título e Markdown da página atual, conferindo a URL final.
    async fn ler(&self, aba: &Aba) -> Result<Saida, ErroFerramenta> {
        let url = aba.url().await.map_err(falha)?;
        if url.starts_with("http") {
            if let Err(e) = self.checar_url(&url).await {
                let _ = aba.navegar("about:blank").await;
                return Err(e);
            }
        }
        let html = aba.html().await.map_err(falha)?;
        let titulo_dom = aba.titulo().await.unwrap_or_default();
        let (titulo, mut md) = html_para_markdown(&html, &url);
        let titulo = if titulo.is_empty() {
            titulo_dom
        } else {
            titulo
        };
        if crate::corte::truncar_bytes(&mut md, MAX_TEXTO) {
            md.push_str("\n\n[página cortada]");
        }
        Ok(Saida::texto(format!("# {titulo}\n{url}\n\n{md}"))
            .com_dados(json!({"url": url, "titulo": titulo})))
    }
}

/// Espera a página ficar `parada` tempo sem mudar o conteúdo e sem pedido de rede em aberto,
/// por pelo menos `minimo` e até [`MONTAR_NO_MAXIMO`]: site que busca os dados depois de
/// carregar ainda está vazio no `load`. `false` = o tempo acabou e ela ainda mudava.
async fn esperar_montar(
    aba: &Aba,
    rede: &mut tokio::sync::broadcast::Receiver<zylos_browser::cdp::Evento>,
    minimo: Duration,
    parada: Duration,
) -> Result<bool, ErroFerramenta> {
    use tokio::sync::broadcast::error::TryRecvError;
    let inicio = Instant::now();
    let mut desde = inicio;
    let mut antes = Value::Null;
    let mut abertos = std::collections::HashSet::new();
    while inicio.elapsed() < MONTAR_NO_MAXIMO {
        loop {
            let (sessao, metodo, p) = match rede.try_recv() {
                Ok(e) => e,
                // Perdeu eventos: a conta de pedidos em aberto não vale mais.
                Err(TryRecvError::Lagged(_)) => {
                    abertos.clear();
                    desde = Instant::now();
                    continue;
                }
                Err(_) => break,
            };
            if sessao.as_deref() != Some(aba.sessao()) {
                continue;
            }
            let id = p["requestId"].as_str().unwrap_or_default().to_string();
            match metodo.as_str() {
                // Só o que traz conteúdo: conexão que fica aberta de propósito não conta.
                "Network.requestWillBeSent"
                    if matches!(p["type"].as_str(), Some("Fetch" | "XHR" | "Script")) =>
                {
                    abertos.insert(id);
                }
                "Network.loadingFinished" | "Network.loadingFailed" => {
                    abertos.remove(&id);
                }
                _ => {}
            }
        }
        let agora = aba.avaliar("window.__zylosMudou").await.map_err(falha)?;
        if agora != antes || !abertos.is_empty() {
            antes = agora;
            desde = Instant::now();
        } else if desde.elapsed() >= parada && inicio.elapsed() >= minimo {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Ok(false)
}

/// Cookies simples no formato do `Network.setCookies`.
fn cookies_cdp(cs: &[CookieSimples], u: &Url) -> Vec<Value> {
    cs.iter()
        .map(|c| {
            let mut v = json!({"name": c.nome, "value": c.valor, "path": c.caminho});
            match &c.dominio {
                Some(d) => v["domain"] = json!(d),
                None => {
                    v["url"] = json!(format!("{}{}", u.origin().ascii_serialization(), c.caminho))
                }
            }
            v
        })
        .collect()
}

fn cookies_simples(cs: &[Value]) -> Vec<CookieSimples> {
    cs.iter()
        .filter_map(|c| {
            Some(CookieSimples {
                nome: c["name"].as_str()?.to_string(),
                valor: c["value"].as_str().unwrap_or_default().to_string(),
                dominio: c["domain"].as_str().map(str::to_string),
                caminho: c["path"].as_str().unwrap_or("/").to_string(),
            })
        })
        .collect()
}

/// Espera a página parar de se montar: depois do `load`, muito site ainda busca os dados.
/// Pronta = texto e pedidos de rede parados por 1 s (3 s se quase não há texto), até 10 s.
async fn assentar(aba: &Aba) {
    const OLHAR: &str = "[document.body ? document.body.innerText.length : 0, \
                         performance.getEntriesByType('resource').length]";
    let inicio = Instant::now();
    let mut ultima = (Value::Null, Instant::now());
    while inicio.elapsed() < Duration::from_secs(10) {
        // Página que trocou de endereço no meio só não responde a este olhar.
        let agora = aba.avaliar(OLHAR).await.unwrap_or_default();
        let parada = if agora[0].as_u64() >= Some(300) { 1 } else { 3 };
        if agora != ultima.0 {
            ultima = (agora, Instant::now());
        } else if ultima.1.elapsed() >= Duration::from_secs(parada) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

async fn esperar_seletor(aba: &Aba, sel: &str, limite: Duration) -> Result<bool, ErroFerramenta> {
    let inicio = Instant::now();
    loop {
        if aba.existe(sel).await.map_err(falha)? {
            return Ok(true);
        }
        if inicio.elapsed() >= limite {
            return Ok(false);
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

/// Faz as ações na ordem. Erro numa ação obrigatória para tudo.
async fn fazer_acoes(aba: &Aba, acoes: &[AcaoPagina]) -> Result<(), ErroFerramenta> {
    validar_acoes(acoes).map_err(ErroFerramenta::falhou)?;
    for (i, a) in acoes.iter().enumerate() {
        let n = i + 1;
        match a {
            AcaoPagina::Rolar { vezes, espera_ms } => {
                let mut paradas = 0;
                for _ in 0..(*vezes).min(50) {
                    let (antes, _) = aba.rolar_ate_o_fim().await.map_err(falha)?;
                    tokio::time::sleep(Duration::from_millis((*espera_ms).min(10_000))).await;
                    // Duas rolagens seguidas sem a página crescer: acabou o conteúdo.
                    if aba.altura().await.map_err(falha)? <= antes {
                        paradas += 1;
                        if paradas >= 2 {
                            break;
                        }
                    } else {
                        paradas = 0;
                    }
                }
            }
            AcaoPagina::Clicar {
                seletor,
                texto_visivel,
                vezes,
                espera_ms,
                opcional,
            } => {
                let (sel, txt) = crate::roteiro::alvo(seletor, texto_visivel);
                for k in 0..(*vezes).clamp(1, 100) {
                    match aba.localizar(sel, txt).await {
                        Ok(el) => aba.clicar(&el).await.map_err(falha)?,
                        Err(_) if k > 0 || *opcional => break,
                        Err(e) => {
                            return Err(ErroFerramenta::falhou(format!(
                                "ação {n} (clicar {}): {e}",
                                crate::roteiro::descrever_alvo(seletor, texto_visivel)
                            )))
                        }
                    }
                    tokio::time::sleep(Duration::from_millis((*espera_ms).min(10_000))).await;
                }
            }
            AcaoPagina::Digitar {
                seletor,
                texto_visivel,
                texto,
            } => {
                let (sel, txt) = crate::roteiro::alvo(seletor, texto_visivel);
                let el = aba.localizar(sel, txt).await.map_err(|e| {
                    ErroFerramenta::falhou(format!(
                        "ação {n} (digitar em {}): {e}",
                        crate::roteiro::descrever_alvo(seletor, texto_visivel)
                    ))
                })?;
                if let Some(aviso) = aba.digitar_conferindo(&el, texto).await.map_err(falha)? {
                    tracing::warn!("ação {n} (digitar): {aviso}");
                }
            }
            AcaoPagina::Tecla { tecla } => aba.tecla(tecla).await.map_err(falha)?,
            AcaoPagina::Esperar { seletor, ms } => {
                if let Some(sel) = seletor {
                    if !esperar_seletor(aba, sel, Duration::from_secs(15)).await? {
                        return Err(ErroFerramenta::falhou(format!(
                            "ação {n}: {sel} não apareceu em 15 s"
                        )));
                    }
                }
                if let Some(ms) = ms {
                    tokio::time::sleep(Duration::from_millis((*ms).min(30_000))).await;
                }
            }
            AcaoPagina::Js { codigo } => {
                aba.avaliar(codigo)
                    .await
                    .map_err(|e| ErroFerramenta::falhou(format!("ação {n} (js): {e}")))?;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Acao {
    Abrir,
    Ler,
    Retrato,
    Clicar,
    Digitar,
    Tecla,
    Captura,
    PreencherCodigo,
    Fechar,
}

struct FerramentaNavegador {
    perfil: Perfil,
    sessoes: Arc<Sessoes>,
    acao: Acao,
}

impl Sessoes {
    /// Retrato da página como árvore de acessibilidade, com refs `@eN` nos elementos em que
    /// dá para clicar ou digitar (F34.24). Bem menor que o HTML.
    async fn retrato(
        &self,
        id: &str,
        aba: &Aba,
        so_interativos: bool,
    ) -> Result<Saida, ErroFerramenta> {
        let url = aba.url().await.map_err(falha)?;
        if url.starts_with("http") {
            self.checar_url(&url).await?;
        }
        let arvore = aba.arvore_acessibilidade().await.map_err(falha)?;
        let mut todas = self.refs.lock().await;
        let refs = todas.entry(id.to_string()).or_default();
        let op = zylos_browser::snapshot::Opcoes {
            so_interativos,
            ..Default::default()
        };
        let texto = zylos_browser::snapshot::montar(&arvore, refs, &op);
        Ok(Saida::texto(format!(
            "{url}\n\n{texto}\n\nUse ref=\"@eN\" em navegador.clicar e navegador.digitar."
        ))
        .com_dados(json!({"url": url, "refs": refs.len()})))
    }

    /// O elemento pedido: por ref do retrato, seletor CSS ou texto visível.
    async fn elemento(
        &self,
        id: &str,
        aba: &Aba,
        a: &Value,
    ) -> Result<zylos_browser::cdp::Elemento, ErroFerramenta> {
        if let Some(r) = a.get("ref").and_then(Value::as_str) {
            let no = self
                .refs
                .lock()
                .await
                .get(id)
                .and_then(|m| m.no_da_ref(r))
                .ok_or_else(|| {
                    ErroFerramenta::falhou(format!(
                        "a ref {r} não existe; use navegador.retrato para ver as refs da página"
                    ))
                })?;
            let mut el = aba.localizar_no(no).await.map_err(falha)?;
            el.descricao = format!("@{}", r.trim_start_matches('@'));
            return Ok(el);
        }
        let (sel, txt) = alvo(a);
        aba.localizar(sel, txt).await.map_err(falha)
    }
}

/// `(el) => bool`: dá para digitar nele? Digitar em outra coisa é só um clique.
macro_rules! campo_js {
    () => {
        r#"(x) => x.isContentEditable || (!!x.matches && x.matches('textarea,select,iframe,input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=file],[type=range],[type=color])'))"#
    };
}
const CAMPO_JS: &str = campo_js!();

/// F65.14: o elemento pede confirmação pelo que ele é na página, não pelo nome da ação.
/// `modo` é "clicar", "digitar" ou "enter". Devolve o motivo ou `null`.
const RISCO_JS: &str = concat!(
    "(el, modo) => {\n  if (!el) return null;\n  const campo = ",
    campo_js!(),
    r#";
  const tira = (s) => (s || '').normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
  const texto = (x) => ((x.innerText || x.textContent || x.value || '') + ' ' + (x.getAttribute('aria-label') || '') + ' ' + (x.getAttribute('title') || '')).replace(/\s+/g, ' ').trim();
  // Botão só com ícone: id, data-testid e classe também dizem o que ele faz.
  const nomes = (x) => [x.id, x.getAttribute('name'), x.getAttribute('data-testid'), typeof x.className === 'string' ? x.className : ''].filter(Boolean).join(' ');
  const sensivel = (x) => {
    if (!x || !x.matches || !x.matches('input,textarea,select')) return null;
    if ((x.type || '').toLowerCase() === 'password') return 'campo de senha';
    const ac = (x.getAttribute('autocomplete') || '').toLowerCase();
    if (ac.startsWith('cc-')) return 'campo de cartão';
    const rotulo = (x.labels && x.labels[0] ? x.labels[0].innerText : '') || (x.closest && x.closest('label') ? x.closest('label').innerText : '');
    const r = tira([rotulo, x.name, x.id, x.placeholder,
      x.getAttribute('aria-label'), ac].filter(Boolean).join(' '));
    if (/cartao|\bcard\b|cardnumber|\bcc[-_ ]?(num|number|no|cvv|cvc|csc|exp)|card.number|cvv|cvc|codigo de seguranca|security code|validade|vencimento|expira|expiry|valid thru|mm\s*\/\s*[ay]{2}/.test(r)) return 'campo de cartão';
    if (ac === 'one-time-code' || /\botp\b|2fa|codigo de verificacao|verification code|one.time/.test(r)) return 'campo de código de verificação';
    if (/senha|password|passcode|\bpin\b/.test(r)) return 'campo de senha';
    return null;
  };
  // Marcar, pedir ou contratar (F93.7). Link que só leva a outra página não conta: o menu
  // "Agendar consulta" abre o formulário, quem marca é o botão dele.
  const compromisso = (x) => !(x.matches('a[href]') && /^https?:/.test(x.href) && !x.getAttribute('href').startsWith('#') && !x.onclick && x.getAttribute('role') !== 'button')
    && /\b(agendar|agende|reservar|reserve|marcar (a |o )?(consulta|horario|exame|sessao|visita|retorno)|confirmar|confirme|confirm|fazer pedido|enviar pedido|pedir|peca (agora|ja)|encomendar|solicitar|solicite|chamar|chame|contratar|contrate|protocolar|autorizar|autorizo|assine|assinatura|sign(?! (in|up|out|on)\b)|order now|book now|book (an )?appointment|request (a )?ride)\b/.test(tira(texto(x)));
  if (modo === 'digitar' && (campo(el) || sensivel(el))) return sensivel(el);
  const alvo = (el.closest && el.closest('button,a,input,[role=button],[role=link]')) || el;
  // Enter aciona o botão ou link em foco, e digitar fora de um campo começa por um clique.
  if (modo !== 'enter' || (el.matches && el.matches('button,a[href],summary,[role=button],[role=link],input[type=submit],input[type=button],input[type=image]'))) {
    const t = tira(texto(alvo) + ' ' + nomes(alvo));
    if (/\b(pagar|pague|pagamento|pay|payment|comprar|compre|buy|checkout|finalizar compra|finalizar pedido|completar compra|confirmar compra|confirmar pedido|confirmar pagamento|place (your )?order|assinar|subscribe|excluir|exclua|deletar|delete|apagar|apague|remover|remova|remove|publicar|publique|publish|postar|poste|post|transferir|transfer|enviar pix|doar|donate)\b/.test(t))
      return 'botão "' + texto(alvo).slice(0, 40) + '"';
    if (compromisso(alvo)) return 'botão "' + texto(alvo).slice(0, 40) + '"';
  }
  // Qualquer botão dentro de formulário com cartão ou senha (checkout com botão JS também).
  // Fora de campo, clique dentro de formulário sensível também conta (div com onclick).
  const envia = modo === 'enter' || (alvo.matches && (alvo.matches('button:not([type=reset]),input[type=submit],input[type=image],input[type=button],[role=button]') || !alvo.matches('input,textarea,select,option,label')));
  const form = (modo === 'enter' ? el.form : alvo.form) || (el.closest && el.closest('form'));
  if (form && envia) {
    if (modo === 'enter') {
      const b = form.querySelector('button:not([type=button]):not([type=reset]),input[type=submit]');
      if (b && compromisso(b)) return 'botão "' + texto(b).slice(0, 40) + '"';
    }
    for (const c of form.querySelectorAll('input,textarea,select')) {
      const s = sensivel(c);
      if (s) return 'envio de formulário com ' + s;
    }
  }
  return null;
}"#
);

/// O elemento é só um link comum para outra página? Link com botão dentro, com ação própria ou
/// para a mesma página (`#`) costuma agir em vez de abrir.
const SO_LINK_JS: &str = r#"(el) => {
  const a = el && el.closest && el.closest('a[href]');
  const age = 'button,input,select,textarea,label,[role=button],[onclick]';
  const sem_ancora = (u) => u.split('#')[0];
  return !!a && /^https?:$/.test(a.protocol) && sem_ancora(a.href) !== sem_ancora(location.href)
    && !el.closest(age) && !a.querySelector(age);
}"#;

/// `(el, modo) => {x, y, riscos, so_link, campo}`: onde clicar e o que pede confirmação, na mesma
/// avaliação. Conta também o que está por cima, que é o que recebe o clique. `com_enter`: a
/// digitação termina com Enter no campo.
fn guarda_js(com_enter: bool) -> String {
    format!(
        r#"(el, modo) => {{
  if (!el) return null;
  const RISCO = {RISCO_JS};
  const riscos = [RISCO(el, modo)];
  let x = 0, y = 0;
  if (modo !== 'enter') {{
    el.scrollIntoView({{block: 'center', inline: 'center', behavior: 'instant'}});
    const r = el.getBoundingClientRect();
    x = r.left + r.width / 2;
    y = r.top + r.height / 2;
    const topo = document.elementFromPoint(x, y);
    const recebe = topo && topo.closest('button,a,input,select,textarea,summary,[role=button],[role=link],[onclick]');
    if (recebe && recebe !== el && !recebe.contains(el)) riscos.push(RISCO(recebe, modo));
    if ({com_enter}) riscos.push(RISCO(el, 'enter'));
  }}
  return {{x, y, riscos: riscos.filter(Boolean), so_link: ({SO_LINK_JS})(el), campo: ({CAMPO_JS})(el)}};
}}"#
    )
}

/// O que a página mostrou do elemento de uma ação, logo antes dela.
struct Olhada {
    x: f64,
    y: f64,
    /// A própria página pede confirmação, com ou sem login.
    risco: bool,
    /// Tudo o que precisa do sim da pessoa, no texto que ela vê.
    motivos: Vec<String>,
}

fn motivo_do_login(o_que: &str, site: &str) -> String {
    format!("{o_que} em {site}, com o login que você deu ao bot")
}

impl Sessoes {
    /// Por que esta ação na página pede confirmação (F65.14), olhando o elemento de verdade.
    /// Com o login da pessoa aberto (F32.14), só abrir link corre solto: o resto age em nome
    /// dela. `None` quando não deu para olhar: isso não quer dizer "sem risco".
    async fn olhar_alvo(&self, id: &str, acao: Acao, a: &Value) -> Option<Olhada> {
        let aba = self.aba_existente(id).await.ok()?;
        let enter = aperta_enter(a) || a["enter"] == true;
        let modo = match acao {
            Acao::Clicar => "clicar",
            Acao::Digitar => "digitar",
            Acao::Tecla if enter => "enter",
            _ => return None,
        };
        let v = self.no_alvo(id, &aba, a, &guarda_js(enter), modo).await?;
        let mut motivos: Vec<String> = v["riscos"]
            .as_array()?
            .iter()
            .filter_map(Value::as_str)
            .map(|m| format!("{}{m}", crate::PAGINA_PEDE))
            .collect();
        motivos.dedup();
        let risco = !motivos.is_empty();
        if let Some(site) = self.site_do_login(id).await {
            let clica = match acao {
                Acao::Clicar => v["so_link"] != true,
                Acao::Digitar => v["campo"] != true,
                _ => false,
            };
            if clica {
                motivos.push(motivo_do_login("clicar", &site));
            }
            if enter {
                motivos.push(motivo_do_login("apertar Enter", &site));
            }
        }
        Some(Olhada {
            x: v["x"].as_f64()?,
            y: v["y"].as_f64()?,
            risco,
            motivos,
        })
    }

    /// Abre o endereço na aba da execução, com o login que a pessoa deu ao bot, se houver.
    async fn abrir_pagina(
        &self,
        id: &str,
        u: &Url,
        ctx: &Contexto,
    ) -> Result<Arc<Aba>, ErroFerramenta> {
        let login = self.logins.as_ref().zip(ctx.bot.as_deref());
        let tenant = ctx.tenant.as_deref().unwrap_or("local");
        let login = login.and_then(|(l, bot)| l.para(tenant, bot, u));
        let aba = self.aba_com(id, login).await?;
        aba.navegar(u.as_str()).await.map_err(falha)?;
        Ok(aba)
    }

    /// Chama a função JS `(el, modo) => valor` com o elemento da chamada; no modo "enter", com
    /// o que está em foco.
    async fn no_alvo(
        &self,
        id: &str,
        aba: &Aba,
        a: &Value,
        funcao: &str,
        modo: &str,
    ) -> Option<Value> {
        let js = |v: &str| serde_json::to_string(v).unwrap_or_else(|_| "\"\"".into());
        let ref_no = a
            .get("ref")
            .and_then(Value::as_str)
            .filter(|_| modo != "enter");
        if let Some(r) = ref_no {
            let no = self
                .refs
                .lock()
                .await
                .get(id)
                .and_then(|m| m.no_da_ref(r))?;
            let obj = aba
                .comando("DOM.resolveNode", json!({"backendNodeId": no}))
                .await
                .ok()?;
            let objeto = obj["object"]["objectId"].as_str()?.to_string();
            let r = aba
                .comando(
                    "Runtime.callFunctionOn",
                    json!({
                        "objectId": objeto,
                        "functionDeclaration": format!("function() {{ return ({funcao})(this, {}); }}", js(modo)),
                        "returnByValue": true
                    }),
                )
                .await
                .ok()?;
            return Some(r["result"]["value"].clone()).filter(|v| !v.is_null());
        }
        let (sel, txt) = alvo(a);
        let achar = if modo == "enter" {
            "document.activeElement".to_string()
        } else {
            format!(
                r#"(() => {{
  const sel = {sel}, txt = {txt};
  if (sel) return document.querySelector(sel);
  if (!txt) return null;
  const alvo = txt.trim().toLowerCase();
  const cands = [...document.querySelectorAll('a,button,input,textarea,select,label,[role=button],[role=link],summary,[onclick]')];
  const de = (e) => (e.innerText || e.value || e.getAttribute('aria-label') || e.placeholder || '').trim().toLowerCase();
  let el = cands.find(e => de(e) === alvo) || cands.find(e => de(e).includes(alvo));
  if (el && el.tagName === 'LABEL' && el.control) el = el.control;
  return el || null;
}})()"#,
                sel = sel.map(js).unwrap_or_else(|| "null".into()),
                txt = txt.map(js).unwrap_or_else(|| "null".into()),
            )
        };
        aba.avaliar(&format!("({funcao})({achar}, {})", js(modo)))
            .await
            .ok()
            .filter(|v| !v.is_null())
    }

    async fn anotar(&self, id: &str, f: impl FnOnce(&mut site::Gravacao)) {
        if let Some(g) = self.passos.lock().await.get_mut(id) {
            f(g);
        }
    }

    /// O passo que a chamada vai dar, para anotar se ela der certo. Vem antes da ação porque
    /// depois dela o elemento pode ter saído da página.
    async fn passo_do_alvo(&self, id: &str, aba: &Aba, a: &Value, modo: &str) -> site::PassoLido {
        let marca = self
            .no_alvo(id, aba, a, site::MARCA_JS, modo)
            .await
            .unwrap_or_default();
        let risco = self
            .no_alvo(id, aba, a, RISCO_JS, modo)
            .await
            .unwrap_or_default();
        site::PassoLido::novo(marca, !risco.is_null())
    }
}

fn aperta_enter(a: &Value) -> bool {
    a["tecla"]
        .as_str()
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("enter"))
}

fn alvo(a: &Value) -> (Option<&str>, Option<&str>) {
    (
        a.get("seletor").and_then(Value::as_str),
        a.get("texto_visivel").and_then(Value::as_str),
    )
}

#[async_trait]
impl Ferramenta for FerramentaNavegador {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo_na_execucao(
        &self,
        execucao: &str,
        a: &Value,
        _cancelar: &Cancelamento,
    ) -> Option<String> {
        let id = if execucao.is_empty() {
            "sem-execucao"
        } else {
            execucao
        };
        if !self.confere(a) {
            return None;
        }
        let s = &self.sessoes;
        let motivos = match s.olhar_alvo(id, self.acao, a).await {
            Some(o) => o.motivos,
            // Não achou: com o login da pessoa, pede assim mesmo. Sem ele não incomoda à toa; se
            // o elemento aparecer depois e tiver risco, a execução recusa.
            None => {
                let o_que = match self.acao {
                    Acao::Clicar => Some("clicar"),
                    Acao::Tecla => Some("apertar Enter"),
                    _ => None,
                };
                let site = s.site_do_login(id).await;
                o_que
                    .zip(site)
                    .map(|(o, site)| motivo_do_login(o, &site))
                    .into_iter()
                    .collect()
            }
        };
        let pedido = (!motivos.is_empty()).then(|| motivos.join("; "));
        let mut perguntados = s.perguntados.lock().await;
        if perguntados.len() >= MAX_PERGUNTADOS {
            perguntados.clear();
        }
        perguntados.insert((id.to_string(), self.chamada(a)), motivos);
        pedido
    }

    async fn valor_secreto(&self, execucao: &str, a: &Value) -> Option<String> {
        if !matches!(self.acao, Acao::Digitar) {
            return None;
        }
        let id = if execucao.is_empty() {
            "sem-execucao"
        } else {
            execucao
        };
        // Num campo, o único risco que a página aponta é ele ser de senha, cartão ou código.
        let aba = self.sessoes.aba_existente(id).await.ok()?;
        let funcao =
            format!("(el, modo) => el && ({CAMPO_JS})(el) ? ({RISCO_JS})(el, modo) : null");
        self.sessoes
            .no_alvo(id, &aba, a, &funcao, "digitar")
            .await?;
        a["texto"].as_str().map(str::to_string)
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = &self.sessoes;
        let id = if ctx.id_execucao.is_empty() {
            "sem-execucao"
        } else {
            ctx.id_execucao.as_str()
        };
        let mut r = self.agir(id, a, ctx).await;
        // De novo no fim: a página pode ter saído do site do login durante a ação.
        if r.is_ok() {
            r = s.conferir_login(id).await.and(r);
        }
        s.sem_codigos(id, r).await
    }
}

/// Perguntas guardadas ao mesmo tempo. Passou disso, esquece todas: o que tiver risco é
/// perguntado de novo.
const MAX_PERGUNTADOS: usize = 1000;

impl FerramentaNavegador {
    /// Esta ação passa pela conferência do alvo?
    fn confere(&self, a: &Value) -> bool {
        match self.acao {
            Acao::Clicar | Acao::Digitar => true,
            Acao::Tecla => aperta_enter(a),
            _ => false,
        }
    }

    fn chamada(&self, a: &Value) -> String {
        format!("{} {a}", self.perfil.nome)
    }

    /// Olha de novo o elemento, na hora de agir, e recusa o que a pessoa não viu: entre a
    /// pergunta e a ação a página pode ter carregado ou mudado, e numa resposta com várias
    /// chamadas todas são perguntadas antes de a primeira rodar.
    async fn conferir_na_hora(
        &self,
        id: &str,
        acao: Acao,
        a: &Value,
        vistos: &[String],
        ctx: &Contexto,
    ) -> Result<Olhada, ErroFerramenta> {
        let o = self.sessoes.olhar_alvo(id, acao, a).await.ok_or_else(|| {
            ErroFerramenta::falhou("a página mudou nesta hora; leia a página e tente de novo")
        })?;
        let dispensa = ctx
            .sem_confirmar_alvo
            .iter()
            .any(|p| crate::casa_padrao(p, &self.perfil.nome));
        match o.motivos.iter().find(|m| !vistos.contains(m)) {
            Some(m) if !dispensa => Err(ErroFerramenta::Negada(format!(
                "precisa do sim da pessoa, que ainda não foi pedido ({m}). Leia a página e chame {} de novo, direto, para ela decidir",
                self.perfil.nome
            ))),
            _ => Ok(o),
        }
    }

    /// Aperta a tecla e anota se, com ela, a página pedia confirmação.
    async fn apertar(
        &self,
        id: &str,
        aba: &Aba,
        tecla: &str,
        vistos: &[String],
        ctx: &Contexto,
    ) -> Result<(), ErroFerramenta> {
        let origem = aba.avaliar("location.origin").await.unwrap_or_default();
        let origem = origem.as_str().unwrap_or_default().to_string();
        let a = json!({"tecla": tecla});
        let para = aperta_enter(&a)
            && self
                .conferir_na_hora(id, Acao::Tecla, &a, vistos, ctx)
                .await?
                .risco;
        aba.tecla(tecla).await.map_err(falha)?;
        self.sessoes
            .anotar(id, |g| g.apertou(tecla, origem, para))
            .await;
        Ok(())
    }

    async fn agir(&self, id: &str, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = &self.sessoes;
        // Cada pergunta vale para uma ação só.
        let chave = (id.to_string(), self.chamada(&a));
        let vistos = s
            .perguntados
            .lock()
            .await
            .remove(&chave)
            .unwrap_or_default();
        match self.acao {
            Acao::Abrir => {
                let u = s.checar_url(a["url"].as_str().unwrap_or_default()).await?;
                let aba = s.abrir_pagina(id, &u, ctx).await?;
                let lida = s.ler(&aba).await?;
                s.passos
                    .lock()
                    .await
                    .insert(id.to_string(), site::Gravacao::nova(u.as_str()));
                Ok(lida)
            }
            Acao::Ler => {
                let aba = s.aba_existente(id).await?;
                s.ler(&aba).await
            }
            Acao::Retrato => {
                let aba = s.aba_existente(id).await?;
                let so = a
                    .get("so_interativos")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                s.retrato(id, &aba, so).await
            }
            Acao::Clicar => {
                let aba = s.aba_existente(id).await?;
                let mut el = s.elemento(id, &aba, &a).await?;
                let passo = s.passo_do_alvo(id, &aba, &a, "clicar").await;
                let o = self
                    .conferir_na_hora(id, self.acao, &a, &vistos, ctx)
                    .await?;
                (el.x, el.y) = (o.x, o.y);
                aba.clicar(&el).await.map_err(falha)?;
                s.anotar(id, |g| g.clicou(passo)).await;
                let url = aba.url().await.map_err(falha)?;
                Ok(Saida::texto(format!(
                    "Cliquei em {}. Agora em {url}. Use navegador.ler para ver a página.",
                    el.descricao
                )))
            }
            Acao::Digitar => {
                let aba = s.aba_existente(id).await?;
                let mut el = s.elemento(id, &aba, &a).await?;
                let texto = a["texto"].as_str().unwrap_or_default();
                if texto.contains(crate::VALOR_ESCONDIDO) {
                    return Err(ErroFerramenta::falhou(
                        "o valor deste campo foi escondido e não está mais disponível; peça de novo à pessoa",
                    ));
                }
                let passo = s.passo_do_alvo(id, &aba, &a, "digitar").await;
                let o = self
                    .conferir_na_hora(id, self.acao, &a, &vistos, ctx)
                    .await?;
                (el.x, el.y) = (o.x, o.y);
                let limpar = a.get("limpar").and_then(Value::as_bool).unwrap_or(true);
                let aviso = if limpar {
                    aba.digitar_conferindo(&el, texto).await.map_err(falha)?
                } else {
                    aba.digitar(&el, texto, false).await.map_err(falha)?;
                    None
                };
                s.anotar(id, |g| g.digitou(passo)).await;
                if a.get("enter").and_then(Value::as_bool).unwrap_or(false) {
                    self.apertar(id, &aba, "Enter", &vistos, ctx)
                        .await
                        .map_err(|e| {
                            let m =
                                format!("o texto foi digitado, mas o Enter não foi apertado: {e}");
                            match e {
                                ErroFerramenta::Negada(_) => ErroFerramenta::Negada(m),
                                _ => ErroFerramenta::falhou(m),
                            }
                        })?;
                }
                Ok(Saida::texto(format!(
                    "Digitei {} caracteres em {}. {}",
                    texto.chars().count(),
                    el.descricao,
                    aviso.unwrap_or_default()
                )))
            }
            Acao::Tecla => {
                let aba = s.aba_existente(id).await?;
                let tecla = a["tecla"].as_str().unwrap_or_default();
                self.apertar(id, &aba, tecla, &vistos, ctx).await?;
                Ok(Saida::texto("Feito."))
            }
            Acao::Captura => {
                let aba = s.aba_existente(id).await?;
                if s.codigo_na_tela(id, &aba).await? {
                    return Err(ErroFerramenta::Negada(
                        "a página mostra o código de verificação; use navegador.retrato".into(),
                    ));
                }
                if s.segredo_na_tela(&aba).await? {
                    return Err(ErroFerramenta::Negada(
                        "a página mostra uma senha ou chave; a foto não foi tirada. Leia com navegador.retrato ou esconda o campo".into(),
                    ));
                }
                let png = aba.captura().await.map_err(falha)?;
                Ok(Saida {
                    partes: vec![Parte::Imagem {
                        mime: "image/png".into(),
                        base64: png,
                    }],
                    dados: None,
                    completa: None,
                })
            }
            Acao::PreencherCodigo => s.preencher_codigo(id, &a, ctx).await,
            Acao::Fechar => {
                let aberta = s.abas.lock().await.remove(id);
                if let Some(a) = aberta {
                    a.fechar().await;
                }
                s.refs.lock().await.remove(id);
                s.codigos.lock().await.remove(id);
                s.passos.lock().await.remove(id);
                s.perguntados.lock().await.retain(|(e, _), _| e != id);
                Ok(Saida::texto("Página fechada."))
            }
        }
    }
}

fn esquema_alvo(extra: Value, obrigatorios: &[&str]) -> Value {
    let mut props = json!({
        "seletor": {"type": "string", "maxLength": 500, "description": "seletor CSS"},
        "texto_visivel": {"type": "string", "maxLength": 200, "description": "texto do botão, link ou rótulo, quando não souber o seletor"},
        "ref": {"type": "string", "pattern": "^@?e[0-9]{1,6}$", "description": "ref @eN do navegador.retrato (o jeito mais certo)"}
    });
    if let (Some(p), Some(e)) = (props.as_object_mut(), extra.as_object()) {
        p.extend(e.clone());
    }
    json!({
        "type": "object",
        "properties": props,
        "required": obrigatorios,
        "anyOf": [{"required": ["seletor"]}, {"required": ["texto_visivel"]}, {"required": ["ref"]}],
        "additionalProperties": false
    })
}

/// As ferramentas do navegador sobre um conjunto de sessões.
pub fn ferramentas(sessoes: Arc<Sessoes>) -> Vec<Arc<dyn Ferramenta>> {
    let vazio = json!({"type": "object", "additionalProperties": false});
    let f = |nome: &str,
             desc: &str,
             esquema: Value,
             efeito: Efeito,
             acao: Acao|
     -> Arc<dyn Ferramenta> {
        let mut perfil = Perfil::novo(nome, desc, esquema, efeito);
        perfil.tempo_limite = std::time::Duration::from_secs(60);
        Arc::new(FerramentaNavegador {
            perfil,
            sessoes: sessoes.clone(),
            acao,
        })
    };
    vec![
        f(
            "navegador.abrir",
            "Abre a URL num navegador de verdade (executa JavaScript) e devolve o texto da página em Markdown. Prefira web.ler para páginas simples. Se a pessoa deu ao bot o login do site, a página já abre com ele.",
            json!({
                "type": "object",
                "properties": {"url": {"type": "string", "minLength": 1, "maxLength": 4000}},
                "required": ["url"],
                "additionalProperties": false
            }),
            Efeito::Rede,
            Acao::Abrir,
        ),
        f(
            "navegador.ler",
            "Lê de novo a página aberta (depois de clicar ou digitar).",
            vazio.clone(),
            Efeito::Rede,
            Acao::Ler,
        ),
        f(
            "navegador.retrato",
            "Retrato da página aberta como árvore de acessibilidade: cada botão, link e campo ganha uma ref @eN para clicar ou digitar. Gasta bem menos que navegador.ler; so_interativos=true encolhe mais.",
            json!({
                "type": "object",
                "properties": {"so_interativos": {"type": "boolean"}},
                "additionalProperties": false
            }),
            Efeito::Rede,
            Acao::Retrato,
        ),
        f(
            "navegador.clicar",
            "Clica num elemento da página aberta, pela ref @eN do retrato, por seletor CSS ou pelo texto visível.",
            esquema_alvo(json!({}), &[]),
            Efeito::Rede,
            Acao::Clicar,
        ),
        {
            let mut p = Perfil::novo(
                "navegador.digitar",
                "Digita num campo da página aberta. Pede aprovação. enter=true aperta Enter no fim.",
                esquema_alvo(
                    json!({
                        "texto": {"type": "string", "maxLength": 5000},
                        "limpar": {"type": "boolean"},
                        "enter": {"type": "boolean"}
                    }),
                    &["texto"],
                ),
                Efeito::EscritaExterna,
            )
            .com_equivalencia(&["seletor", "texto_visivel", "ref"]);
            p.tempo_limite = std::time::Duration::from_secs(60);
            Arc::new(FerramentaNavegador {
                perfil: p,
                sessoes: sessoes.clone(),
                acao: Acao::Digitar,
            })
        },
        f(
            "navegador.tecla",
            "Aperta uma tecla na página aberta.",
            json!({
                "type": "object",
                "properties": {"tecla": {"enum": ["Enter", "Tab", "Escape", "Backspace"]}},
                "required": ["tecla"],
                "additionalProperties": false
            }),
            Efeito::Rede,
            Acao::Tecla,
        ),
        f(
            "navegador.captura",
            "Tira uma captura de tela da página aberta.",
            vazio.clone(),
            Efeito::Leitura,
            Acao::Captura,
        ),
        {
            let mut p = Perfil::novo(
                "navegador.preencher_codigo",
                "Preenche um campo com o código de verificação que o site acabou de mandar por e-mail. Procura no e-mail autorizado e pergunta à pessoa antes; você não vê o código. Use no lugar de ler o código no e-mail.",
                esquema_alvo(json!({}), &[]),
                Efeito::Rede,
            );
            // A pergunta à pessoa tem prazo próprio.
            p.tempo_limite = crate::mcp::TEMPO_PERGUNTA + std::time::Duration::from_secs(120);
            Arc::new(FerramentaNavegador {
                perfil: p,
                sessoes: sessoes.clone(),
                acao: Acao::PreencherCodigo,
            })
        },
        f(
            "navegador.fechar",
            "Fecha a página aberta desta execução.",
            vazio,
            Efeito::Leitura,
            Acao::Fechar,
        ),
        explorar::ferramenta(sessoes.clone()),
    ]
}

impl Sessoes {
    /// Lista abas abertas com id da execução e segundos desde o último uso,
    /// ordenadas por id (F34.13).
    pub async fn abas(&self) -> Vec<(String, u64)> {
        let agora = Instant::now();
        let guarda = self.abas.lock().await;
        let mut lista: Vec<(String, u64)> = guarda
            .iter()
            .map(|(id, a)| {
                let secs = agora.saturating_duration_since(a.usada).as_secs();
                (id.clone(), secs)
            })
            .collect();
        lista.sort_by(|a, b| a.0.cmp(&b.0));
        lista
    }

    /// Remove a aba do mapa e a fecha; referências da execução permanecem e
    /// a próxima chamada recria a aba. Retorna true se havia aba (F34.13).
    pub async fn hibernar(&self, id: &str) -> bool {
        let opt = {
            let mut guarda = self.abas.lock().await;
            guarda.remove(id)
        };
        if let Some(a) = opt {
            a.fechar().await;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        }
    }

    #[tokio::test]
    async fn bloqueia_endereco_interno() {
        let fs = ferramentas(Sessoes::nova(Default::default(), OpcoesWeb::default()));
        let r = fs[0]
            .executar(json!({"url": "http://127.0.0.1:9/"}), &Contexto::default())
            .await;
        assert!(matches!(r, Err(ErroFerramenta::Negada(_))), "{r:?}");
        let r = fs[0]
            .executar(json!({"url": "file:///etc/passwd"}), &Contexto::default())
            .await;
        assert!(matches!(r, Err(ErroFerramenta::ArgumentosInvalidos(_))));
        // Sem página aberta.
        assert!(fs[1]
            .executar(json!({}), &Contexto::default())
            .await
            .is_err());
    }

    /// Navegador de verdade contra um servidor local. Pula sem Chrome.
    #[tokio::test]
    async fn abre_preenche_e_le() {
        if zylos_browser::cdp::achar_executavel().is_none() {
            eprintln!("sem navegador; pulando");
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        use axum::routing::get;
        let app = axum::Router::new()
            .route(
                "/",
                get(|| async {
                    axum::response::Html(
                        r#"<html><head><title>Busca</title></head><body><main>
<p>Escreva e envie.</p>
<input id="q" placeholder="Pesquisar">
<button onclick="document.getElementById('r').innerText = 'Resultado para ' + document.getElementById('q').value">Ir</button>
<p id="r"></p>
<script>document.querySelector('main').insertAdjacentHTML('beforeend', '<p>feito por JavaScript</p>')</script>
</main></body></html>"#,
                    )
                }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}/", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

        let web = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let fs = ferramentas(Sessoes::nova(Default::default(), web));
        let ctx = Contexto {
            id_execucao: "e1".into(),
            ..Default::default()
        };
        let f = |n: &str| {
            fs.iter()
                .find(|f| f.perfil().nome == n)
                .unwrap_or_else(|| panic!("falta {n}"))
                .clone()
        };
        let s = f("navegador.abrir")
            .executar(json!({"url": end}), &ctx)
            .await
            .unwrap();
        assert!(texto(&s).contains("feito por JavaScript"), "{}", texto(&s));
        // F34.24: o retrato dá refs e o clique pela ref funciona.
        let r = texto(
            &f("navegador.retrato")
                .executar(json!({}), &ctx)
                .await
                .unwrap(),
        );
        let linha_q = r
            .lines()
            .find(|l| l.contains("textbox"))
            .unwrap_or_else(|| panic!("sem campo no retrato: {r}"));
        let ref_q = linha_q
            .split("[ref=")
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap()
            .to_string();
        let ref_ir = r
            .lines()
            .find(|l| l.contains("button") && l.contains("Ir"))
            .and_then(|l| l.split("[ref=").nth(1))
            .and_then(|x| x.split(']').next())
            .unwrap_or_else(|| panic!("sem botão no retrato: {r}"))
            .to_string();
        f("navegador.digitar")
            .executar(json!({"ref": format!("@{ref_q}"), "texto": "tokio"}), &ctx)
            .await
            .unwrap();
        f("navegador.clicar")
            .executar(json!({"ref": ref_ir}), &ctx)
            .await
            .unwrap();
        let s = f("navegador.ler").executar(json!({}), &ctx).await.unwrap();
        assert!(texto(&s).contains("Resultado para tokio"), "{}", texto(&s));
        // E o jeito antigo continua valendo.
        f("navegador.digitar")
            .executar(json!({"seletor": "#q", "texto": "axum"}), &ctx)
            .await
            .unwrap();
        f("navegador.clicar")
            .executar(json!({"texto_visivel": "Ir"}), &ctx)
            .await
            .unwrap();
        let s = f("navegador.ler").executar(json!({}), &ctx).await.unwrap();
        assert!(texto(&s).contains("Resultado para axum"), "{}", texto(&s));
        assert!(f("navegador.clicar")
            .executar(json!({"ref": "@e999"}), &ctx)
            .await
            .is_err());
        let s = f("navegador.captura")
            .executar(json!({}), &ctx)
            .await
            .unwrap();
        assert!(matches!(&s.partes[0], Parte::Imagem { mime, .. } if mime == "image/png"));
        f("navegador.fechar")
            .executar(json!({}), &ctx)
            .await
            .unwrap();
        assert!(f("navegador.ler").executar(json!({}), &ctx).await.is_err());
    }
}

#[cfg(test)]
mod testes_hibernacao {
    use super::*;
    use crate::web::OpcoesWeb;
    use zylos_browser::cdp::OpcoesNavegador;

    #[tokio::test]
    async fn hibernar_inexistente_e_abas_vazias() {
        let sessao = Sessoes::nova(OpcoesNavegador::default(), OpcoesWeb::default());
        assert!(!sessao.hibernar("nao-existe").await);
        assert!(sessao.abas().await.is_empty());
    }

    #[tokio::test]
    async fn todas_contem_instancia_e_some_apos_drop() {
        let sessao = Sessoes::nova(OpcoesNavegador::default(), OpcoesWeb::default());
        let durante = todas();
        assert!(durante.iter().any(|s| Arc::ptr_eq(s, &sessao)));
        let ptr = Arc::as_ptr(&sessao);
        drop(durante);
        drop(sessao);
        assert!(todas().iter().all(|s| !std::ptr::eq(Arc::as_ptr(s), ptr)));
    }
}
