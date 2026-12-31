//! Logins dos bots (F32.14): a pessoa entra num site, com a própria mão, numa janela do Chrome
//! que só um bot usa. Depois só aquele bot, e só naquele site, navega com esse login.
//!
//! Cada login é uma pasta própria, por (tenant, bot, site): apagar o login é apagar a pasta, e
//! nada de um site se mistura com outro. O Chrome não deixa outro programa ler os logins do
//! perfil da pessoa, por isso o bot tem o perfil dele. A pessoa também pode mandar pela extensão
//! a cópia do login de um site ([`Logins::receber`]); o valor dos cookies nunca vai para log.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use url::Url;
use zylos_browser::cdp::{Aba, ErroCdp, Navegador, OpcoesNavegador};
use zylos_browser::janela::{manter_login, Janela};
use zylos_extensao_nucleo::cookies::{do_site, Cookie};
use zylos_extensao_nucleo::sites::{avaliar, normalizar, Site, Veredito};

use super::falha;
use crate::ErroFerramenta;

const REGISTRO: &str = "login.json";

/// O login de um bot num site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub id: String,
    pub tenant: String,
    pub bot: String,
    /// Vale neste endereço e nos subdomínios dele.
    pub site: String,
    /// RFC 3339, em UTC.
    pub criado_em: String,
}

impl Login {
    /// O endereço fica dentro do site deste login?
    pub fn cobre(&self, url: &Url) -> bool {
        let site = Site {
            host: self.site.clone(),
            com_subdominios: true,
        };
        avaliar(url.as_str(), &[site]) == Veredito::Liberado
    }
}

/// O site de um login, como `exemplo.com`, a partir do que a pessoa escreveu. Recusa endereço
/// numérico, banco, cofre de senhas, provedor de login e tribunal.
pub fn validar_site(entrada: &str) -> Result<String, String> {
    let host = normalizar(entrada)?.host;
    let site = match host.strip_prefix("www.") {
        Some(resto) => normalizar(resto)?.host,
        None => host,
    };
    if site == "localhost" || site.parse::<std::net::IpAddr>().is_ok() || site.starts_with('[') {
        return Err("escreva o nome do site, como exemplo.com".into());
    }
    if site.ends_with(".jus.br") {
        return Err(
            "processo da Justiça tem caminho próprio no zylos, que esconde o que é \
             sigiloso; o login de bot não serve para sites .jus.br"
                .into(),
        );
    }
    if let Veredito::Bloqueado { .. } = avaliar(&format!("https://{site}/"), &[]) {
        return Err(format!(
            "{site} não pode: banco, cofre de senhas e página de login de outros serviços ficam \
             sempre fora"
        ));
    }
    Ok(site)
}

/// Quem está com a pasta do perfil aberta: a janela da pessoa ou o navegador do bot.
enum Dono {
    Janela(Janela),
    Bot {
        navegador: Navegador,
        abas: HashSet<u64>,
    },
}

/// Uma pasta de perfil, um dono, no programa inteiro. Fica travado enquanto abre e fecha, para a
/// janela e o bot nunca abrirem a mesma pasta juntos.
static EM_USO: Mutex<BTreeMap<PathBuf, Dono>> = Mutex::const_new(BTreeMap::new());

static PROXIMA_ABA: AtomicU64 = AtomicU64::new(1);

/// Uma aba de bot aberta num login.
#[derive(Debug, Clone)]
pub(super) struct Uso {
    perfil: PathBuf,
    numero: u64,
}

/// Os logins guardados numa pasta.
#[derive(Clone)]
pub struct Logins {
    raiz: PathBuf,
    executavel: Option<PathBuf>,
    argumentos_da_janela: Vec<String>,
}

impl Logins {
    pub fn novo(raiz: PathBuf, executavel: Option<PathBuf>) -> Self {
        Logins {
            raiz,
            executavel,
            argumentos_da_janela: Vec::new(),
        }
    }

    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let raiz = zylos_pensar::casa_zylos(ambiente).join("navegador-bots");
        let executavel = ambiente("ZYLOS_CHROME").filter(|s| !s.trim().is_empty());
        Self::novo(raiz, executavel.map(Into::into))
    }

    /// Os logins do tenant, por bot e site.
    pub fn listar(&self, tenant: &str) -> Vec<Login> {
        let pastas = std::fs::read_dir(&self.raiz).into_iter().flatten();
        let mut v: Vec<Login> = pastas
            .flatten()
            .filter_map(|e| self.achar(tenant, e.file_name().to_str()?))
            .collect();
        v.sort_by(|a, b| (&a.bot, &a.site).cmp(&(&b.bot, &b.site)));
        v
    }

    /// O login `id`, se for do tenant.
    pub fn achar(&self, tenant: &str, id: &str) -> Option<Login> {
        // Só o formato do id, para nunca sair da pasta.
        if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let texto = std::fs::read(self.raiz.join(id).join(REGISTRO)).ok()?;
        let l: Login = serde_json::from_slice(&texto).ok()?;
        (l.id == id && l.tenant == tenant).then_some(l)
    }

    /// O login do bot que vale para `url`; havendo mais de um, o do site mais específico.
    pub fn para(&self, tenant: &str, bot: &str, url: &Url) -> Option<Login> {
        self.listar(tenant)
            .into_iter()
            .filter(|l| l.bot == bot && l.cobre(url))
            .max_by_key(|l| l.site.len())
    }

    /// Cria o login (ou devolve o que já existe). A pessoa entra depois, na janela.
    pub fn criar(&self, tenant: &str, bot: &str, site: &str) -> Result<Login, ErroFerramenta> {
        let site = validar_site(site).map_err(ErroFerramenta::ArgumentosInvalidos)?;
        if tenant.is_empty() || bot.is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos("falta o bot".into()));
        }
        self.gravar(tenant, bot, &site)
    }

    pub(super) fn gravar(
        &self,
        tenant: &str,
        bot: &str,
        site: &str,
    ) -> Result<Login, ErroFerramenta> {
        let resumo = Sha256::digest(format!("{tenant}\0{bot}\0{site}"));
        let id = hex::encode(resumo)[..32].to_string();
        if let Some(l) = self.achar(tenant, &id) {
            return Ok(l);
        }
        let l = Login {
            id,
            tenant: tenant.to_string(),
            bot: bot.to_string(),
            site: site.to_string(),
            criado_em: chrono::Utc::now().to_rfc3339(),
        };
        let guardar = || -> std::io::Result<()> {
            let pasta = self.raiz.join(&l.id);
            criar_pasta(&pasta)?;
            let novo = pasta.join("login.json.novo");
            std::fs::write(&novo, serde_json::to_vec(&l)?)?;
            std::fs::rename(novo, pasta.join(REGISTRO))
        };
        guardar().map_err(|e| ErroFerramenta::falhou(format!("não guardei o login: {e}")))?;
        Ok(l)
    }

    fn perfil(&self, l: &Login) -> PathBuf {
        self.raiz.join(&l.id).join("chrome")
    }

    /// Abre a janela para a pessoa entrar no site. Se o bot estiver usando o login, ele para.
    pub async fn abrir_janela(&self, l: &Login) -> Result<(), ErroFerramenta> {
        self.abrir_janela_em(l, &format!("https://{}/", l.site))
            .await
    }

    pub(super) async fn abrir_janela_em(&self, l: &Login, url: &str) -> Result<(), ErroFerramenta> {
        let perfil = self.perfil(l);
        let mut em_uso = EM_USO.lock().await;
        if !tirar_o_bot(&mut em_uso, &perfil).await {
            return Err(ErroFerramenta::falhou(
                "a janela deste login já está aberta",
            ));
        }
        self.preparar(l).await?;
        let mut janela = Janela::abrir(
            self.executavel.clone(),
            &perfil,
            url,
            &self.argumentos_da_janela,
        )
        .await
        .map_err(falha)?;
        // Sem tela, ou com a pasta já aberta por outro Chrome, a janela some na mesma hora.
        tokio::time::sleep(Duration::from_secs(1)).await;
        if !janela.aberta() {
            return Err(ErroFerramenta::falhou(
                "a janela abriu e fechou na mesma hora; feche outra janela de login deste site, se \
                 houver, e confira se o zylos está rodando num computador com tela",
            ));
        }
        em_uso.insert(perfil, Dono::Janela(janela));
        Ok(())
    }

    /// Recebe a cópia do login que a pessoa mandou do navegador dela, no lugar do que o bot tinha.
    /// Confere aqui de novo o que é do site.
    pub async fn receber(&self, l: &Login, cookies: Vec<Cookie>) -> Result<(), ErroFerramenta> {
        let agora = chrono::Utc::now().timestamp() as f64;
        let cookies =
            do_site(&l.site, cookies, agora).map_err(ErroFerramenta::ArgumentosInvalidos)?;
        let perfil = self.perfil(l);
        let mut em_uso = EM_USO.lock().await;
        if !tirar_o_bot(&mut em_uso, &perfil).await {
            return Err(ErroFerramenta::falhou(
                "feche a janela deste login antes de copiar",
            ));
        }
        let op = self.preparar(l).await?;
        let navegador = Navegador::abrir(&op).await.map_err(falha)?;
        let r = navegador
            .trocar_cookies(cookies.iter().map(para_o_cdp).collect())
            .await;
        navegador.encerrar().await;
        // Os cookies antigos saem antes de os novos entrarem.
        r.map_err(|e| {
            ErroFerramenta::falhou(format!(
                "a cópia do login de {} não entrou, e o bot pode ter ficado sem o login antigo; \
                 copie de novo ou abra a janela para entrar ({e})",
                l.site
            ))
        })
    }

    /// Com a trava na mão e a pasta livre: deixa o perfil pronto para guardar um login.
    async fn preparar(&self, l: &Login) -> Result<OpcoesNavegador, ErroFerramenta> {
        self.conferir_que_existe(l)?;
        let op = OpcoesNavegador {
            executavel: self.executavel.clone(),
            perfil: Some(self.perfil(l)),
            ..Default::default()
        };
        // Navegador sem esta opção ainda serve para site que lembra a pessoa.
        if let Err(e) = manter_login(&op).await {
            tracing::warn!(site = %l.site, "o login pode não durar depois de fechar: {e}");
        }
        Ok(op)
    }

    /// Com a trava na mão: quem achou o login um instante antes não recria a pasta apagada.
    fn conferir_que_existe(&self, l: &Login) -> Result<(), ErroFerramenta> {
        match self.achar(&l.tenant, &l.id) {
            Some(_) => Ok(()),
            None => Err(ErroFerramenta::falhou("este login foi apagado")),
        }
    }

    pub async fn janela_aberta(&self, l: &Login) -> bool {
        match EM_USO.lock().await.get_mut(&self.perfil(l)) {
            Some(Dono::Janela(j)) => j.aberta(),
            _ => false,
        }
    }

    /// Apaga o login: fecha o navegador do bot e remove a pasta inteira.
    pub async fn apagar(&self, l: &Login) -> Result<(), ErroFerramenta> {
        let perfil = self.perfil(l);
        let mut em_uso = EM_USO.lock().await;
        if !tirar_o_bot(&mut em_uso, &perfil).await {
            return Err(ErroFerramenta::falhou(
                "feche a janela deste login antes de apagar",
            ));
        }
        // O registro sai por último: se o perfil não sair, o login continua na lista.
        for pasta in [perfil, self.raiz.join(&l.id)] {
            apagar_pasta(&pasta).await.map_err(|e| {
                ErroFerramenta::falhou(format!("o login de {} NÃO foi apagado: {e}", l.site))
            })?;
        }
        Ok(())
    }

    /// Uma aba do bot neste login; abre o navegador dele se preciso.
    pub(super) async fn abrir_aba(
        &self,
        l: &Login,
        mut op: OpcoesNavegador,
    ) -> Result<(Aba, Uso), ErroFerramenta> {
        let perfil = self.perfil(l);
        let uso = Uso {
            perfil: perfil.clone(),
            numero: PROXIMA_ABA.fetch_add(1, Ordering::Relaxed),
        };
        let mut em_uso = EM_USO.lock().await;
        self.conferir_que_existe(l)?;
        if let Some(Dono::Bot { navegador, abas }) = em_uso.get_mut(&perfil) {
            if navegador.versao().await.is_ok() {
                let aba = navegador.nova_aba().await.map_err(falha)?;
                abas.insert(uso.numero);
                return Ok((aba, uso));
            }
        }
        if !tirar_o_bot(&mut em_uso, &perfil).await {
            return Err(ErroFerramenta::falhou(format!(
                "a janela de login de {} está aberta; peça à pessoa para terminar de entrar e \
                 fechar a janela",
                l.site
            )));
        }
        op.perfil = Some(perfil.clone());
        let navegador = Navegador::abrir(&op).await.map_err(|e| match e {
            // O Chrome entrega o pedido à janela que já usa a pasta e sai na hora.
            ErroCdp::NaoAbriu(m) => ErroFerramenta::falhou(format!(
                "o navegador deste login não abriu; se a janela de login de {} ainda estiver \
                 aberta, feche e tente de novo ({m})",
                l.site
            )),
            e => falha(e),
        })?;
        let aba = match navegador.nova_aba_unica().await {
            Ok(aba) => aba,
            Err(e) => {
                navegador.encerrar().await;
                return Err(falha(e));
            }
        };
        let abas = HashSet::from([uso.numero]);
        em_uso.insert(perfil, Dono::Bot { navegador, abas });
        Ok((aba, uso))
    }
}

fn para_o_cdp(c: &Cookie) -> Value {
    let esquema = if c.secure { "https" } else { "http" };
    let host = c.domain.trim_start_matches('.');
    let mut v = json!({
        "name": c.name,
        "value": c.value,
        "url": format!("{esquema}://{host}{}", c.path),
        "path": c.path,
        "secure": c.secure,
        "httpOnly": c.http_only,
    });
    // Sem `domain`, o cookie vale só no host exato.
    if !c.host_only {
        v["domain"] = json!(c.domain);
    }
    let mesmo_site = match c.same_site.as_str() {
        "strict" => Some("Strict"),
        "lax" => Some("Lax"),
        "no_restriction" => Some("None"),
        _ => None,
    };
    if let Some(m) = mesmo_site {
        v["sameSite"] = json!(m);
    }
    if let Some(fim) = c.expiration_date {
        v["expires"] = json!(fim);
    }
    v
}

/// Deixa a pasta livre, fechando o navegador do bot. `false` se a janela da pessoa está aberta.
async fn tirar_o_bot(em_uso: &mut BTreeMap<PathBuf, Dono>, perfil: &Path) -> bool {
    if let Some(Dono::Janela(j)) = em_uso.get_mut(perfil) {
        if j.aberta() {
            return false;
        }
    }
    if let Some(Dono::Bot { navegador, .. }) = em_uso.remove(perfil) {
        navegador.encerrar().await;
    }
    true
}

/// A aba ainda é do bot, ou a pessoa pegou o login de volta?
pub(super) async fn vale(uso: &Uso) -> bool {
    matches!(
        EM_USO.lock().await.get(&uso.perfil),
        Some(Dono::Bot { abas, .. }) if abas.contains(&uso.numero)
    )
}

/// A aba fechou; com a última, fecha o navegador do login, que assim grava os cookies.
pub(super) async fn soltar(uso: &Uso) {
    let mut em_uso = EM_USO.lock().await;
    let Some(Dono::Bot { abas, .. }) = em_uso.get_mut(&uso.perfil) else {
        return;
    };
    if abas.remove(&uso.numero) && abas.is_empty() {
        if let Some(Dono::Bot { navegador, .. }) = em_uso.remove(&uso.perfil) {
            navegador.encerrar().await;
        }
    }
}

/// Fecha os navegadores dos bots; as janelas são da pessoa e ficam.
pub(super) async fn encerrar_robos() {
    let mut em_uso = EM_USO.lock().await;
    for (perfil, dono) in std::mem::take(&mut *em_uso) {
        match dono {
            Dono::Bot { navegador, .. } => navegador.encerrar().await,
            janela => {
                em_uso.insert(perfil, janela);
            }
        }
    }
}

/// Só o dono da conta entra na pasta: ela guarda sessões abertas.
fn criar_pasta(pasta: &Path) -> std::io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(pasta)
}

/// No Windows, o Chrome ainda segura arquivos por um instante depois de fechar.
async fn apagar_pasta(pasta: &Path) -> std::io::Result<()> {
    let mut tentativas = 20;
    loop {
        match std::fs::remove_dir_all(pasta) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) if tentativas > 0 => tentativas -= 1,
            r => return r,
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(t: &str) -> Url {
        Url::parse(t).unwrap()
    }

    #[test]
    fn site_e_so_o_que_pode() {
        for (entrada, site) in [
            ("https://www.exemplo.com/entrar?x=1", "exemplo.com"),
            ("Loja.Exemplo.com.br", "loja.exemplo.com.br"),
            ("*.exemplo.com", "exemplo.com"),
        ] {
            assert_eq!(validar_site(entrada).as_deref(), Ok(site));
        }
        for ruim in [
            "",
            "com.br",
            "www.com.br",
            "127.0.0.1",
            "http://[::1]/",
            "localhost",
            "www.itau.com.br",
            "accounts.google.com",
            "pje.tjes.jus.br",
            "../x",
        ] {
            assert!(validar_site(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn login_so_vale_no_site_dele() {
        let dir = tempfile::tempdir().unwrap();
        let l = Logins::novo(dir.path().into(), None)
            .criar("local", "vendas", "exemplo.com")
            .unwrap();
        for dentro in ["https://exemplo.com/", "http://app.exemplo.com:81/x"] {
            assert!(l.cobre(&url(dentro)), "{dentro}");
        }
        for fora in [
            "https://exemploruim.com/",
            "https://exemplo.com.outro.net/",
            "https://exemplo.com@outro.net/",
            "ftp://exemplo.com/",
            "about:blank",
        ] {
            assert!(!l.cobre(&url(fora)), "{fora}");
        }
    }

    #[tokio::test]
    async fn cada_login_e_de_um_bot_e_de_um_tenant() {
        let dir = tempfile::tempdir().unwrap();
        let g = Logins::novo(dir.path().into(), None);
        let a = g.criar("local", "vendas", "exemplo.com").unwrap();
        let app = g.criar("local", "vendas", "app.exemplo.com").unwrap();
        g.criar("outra", "vendas", "exemplo.com").unwrap();
        assert_eq!(g.criar("local", "vendas", "www.exemplo.com").unwrap(), a);

        assert_eq!(g.listar("local"), [app.clone(), a.clone()]);
        assert_eq!(g.achar("outra", &a.id), None);
        assert_eq!(g.achar("local", "../x"), None);
        let u = url("https://app.exemplo.com/x");
        assert_eq!(g.para("local", "vendas", &u), Some(app.clone()));
        assert_eq!(g.para("local", "suporte", &u), None);

        g.apagar(&app).await.unwrap();
        assert_eq!(g.para("local", "vendas", &u), Some(a));
        assert!(!dir.path().join(&app.id).exists());
    }

    /// O site de mentira: `/entrar` faz o login (um cookie que dura e um que só vale até fechar
    /// o navegador); `/` diz quem entrou.
    async fn site_falso() -> u16 {
        use axum::http::{header::COOKIE, HeaderMap};
        use axum::response::{AppendHeaders, Html};
        use axum::routing::get;
        const PAGINA: &str = "<a href='/outra'>Pedidos</a> <button>Comprar tudo</button>\
            <a id='age' href='/pagar'><button>Pagar já</button></a> <a id='ancora' href='#'>Mais</a>\
            <a id='fora' href='http://localhost:PORTA/'>Parceiro</a>";
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        let inicio = move |h: HeaderMap| async move {
            let c = h.get(COOKIE).and_then(|v| v.to_str().ok()).unwrap_or("");
            let quem = match (c.contains("sessao=falsa1"), c.contains("lembrar=falsa2")) {
                (true, true) => "Olá, Maria",
                (false, false) => "Faça login",
                _ => "login pela metade",
            };
            Html(format!("<p>{quem}</p>{PAGINA}").replace("PORTA", &porta.to_string()))
        };
        let entrar = || async {
            let c = [
                ("set-cookie", "sessao=falsa1; Path=/; HttpOnly"),
                ("set-cookie", "lembrar=falsa2; Path=/; Max-Age=99999"),
            ];
            (AppendHeaders(c), Html("<p>Entrou</p>"))
        };
        let app = axum::Router::new()
            .route("/", get(inicio))
            .route("/outra", get(|| async { Html("<p>Seus pedidos</p>") }))
            .route("/entrar", get(entrar));
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        porta
    }

    /// Faz o papel da pessoa: espera a página abrir na janela e fecha.
    async fn pessoa_fecha(g: &Logins, l: &Login) {
        let porta = g.perfil(l).join("DevToolsActivePort");
        let limite = Duration::from_secs(30);
        let nav = tokio::time::timeout(limite, async {
            loop {
                if let Ok(t) = std::fs::read_to_string(&porta) {
                    if let Some((p, caminho)) = t.split_once('\n') {
                        let ws = format!("ws://127.0.0.1:{p}{}", caminho.trim());
                        if let Ok(n) = Navegador::conectar(&ws, limite).await {
                            return n;
                        }
                    }
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .unwrap();
        tokio::time::timeout(limite, async {
            while nav.cookies().await.unwrap().len() < 2 {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .unwrap();
        nav.encerrar().await;
        tokio::time::timeout(limite, async {
            while g.janela_aberta(l).await {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .unwrap();
    }

    /// Os navegadores desta máquina: o que o zylos usaria e, no Windows, também o Edge, que
    /// demora mais a soltar a pasta depois de fechar.
    fn navegadores() -> Vec<PathBuf> {
        let mut v: Vec<_> = zylos_browser::cdp::achar_executavel().into_iter().collect();
        let edge = zylos_browser::cdp::candidatos()
            .into_iter()
            .find(|p| p.ends_with("msedge.exe") && p.is_file());
        v.extend(edge.filter(|e| !v.contains(e)));
        if v.is_empty() {
            eprintln!("sem navegador; pulando");
        }
        v
    }

    /// A cópia mandada pela extensão entra no login do bot, sem o que é de outro site.
    #[tokio::test]
    async fn copia_do_login_entra_e_dura() {
        for exe in navegadores() {
            println!("com {}", exe.display());
            copia_entra_e_dura(exe).await;
        }
    }

    async fn copia_entra_e_dura(exe: PathBuf) {
        let _um = crate::navegador::UM_CHROME.lock().await;
        let porta = site_falso().await;
        let dir = tempfile::tempdir().unwrap();
        let g = Logins::novo(dir.path().into(), Some(exe.clone()));
        let l = g.gravar("local", "vendas", "127.0.0.1").unwrap();
        let cookie = |name: &str, value: &str, domain: &str, fim: Option<f64>| Cookie {
            name: name.into(),
            value: value.into(),
            domain: domain.into(),
            path: "/".into(),
            host_only: true,
            secure: false,
            http_only: true,
            same_site: "unspecified".into(),
            expiration_date: fim,
        };
        let copia = |sessao: &str| {
            vec![
                cookie("sessao", sessao, "127.0.0.1", None),
                cookie("lembrar", "falsa2", "127.0.0.1", Some(4e9)),
                cookie("alheio", "falsa3", "outro.net", None),
            ]
        };
        let so_alheio = copia("x").split_off(2);
        assert!(g.receber(&l, so_alheio).await.is_err());

        // A segunda cópia fica no lugar da primeira.
        g.receber(&l, copia("vencida")).await.unwrap();
        g.receber(&l, copia("falsa1")).await.unwrap();
        for _ in 0..2 {
            let op = OpcoesNavegador {
                executavel: Some(exe.clone()),
                ..Default::default()
            };
            let (aba, uso) = g.abrir_aba(&l, op).await.unwrap();
            aba.navegar(&format!("http://127.0.0.1:{porta}/"))
                .await
                .unwrap();
            let texto = aba.avaliar("document.body.innerText").await.unwrap();
            assert!(texto.to_string().contains("Olá, Maria"), "{texto}");
            {
                let em_uso = EM_USO.lock().await;
                let Some(Dono::Bot { navegador, .. }) = em_uso.get(&g.perfil(&l)) else {
                    panic!("sem navegador");
                };
                let guardados = navegador.cookies().await.unwrap();
                assert_eq!(guardados.len(), 2, "{guardados:?}");
                let teto = chrono::Utc::now().timestamp() as f64 + 31.0 * 86400.0;
                assert!(guardados.iter().all(|c| c["expires"].as_f64() < Some(teto)));
            }
            aba.fechar().await.unwrap();
            soltar(&uso).await;
        }
        g.apagar(&l).await.unwrap();
        assert!(g.receber(&l, copia("falsa1")).await.is_err());
    }

    /// O caminho inteiro num Chrome de verdade, com um site e um login de mentira.
    #[tokio::test]
    async fn bot_usa_o_login_da_janela_so_no_site_dele() {
        for exe in navegadores() {
            println!("com {}", exe.display());
            bot_usa_so_no_site_dele(exe).await;
        }
    }

    async fn bot_usa_so_no_site_dele(exe: PathBuf) {
        use crate::navegador::{ferramentas, Sessoes, UM_CHROME};
        use crate::web::OpcoesWeb;
        use crate::{Cancelamento, Contexto, Saida};
        use serde_json::{json, Value};
        let _um = UM_CHROME.lock().await;
        let porta = site_falso().await;
        let dir = tempfile::tempdir().unwrap();
        let mut g = Logins::novo(dir.path().into(), Some(exe.clone()));
        // Sem tela no teste, e com a porta que `pessoa_fecha` usa.
        g.argumentos_da_janela = vec!["--headless=new".into(), "--remote-debugging-port=0".into()];
        let l = g.gravar("local", "vendas", "127.0.0.1").unwrap();
        let web = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let op = OpcoesNavegador {
            executavel: Some(exe),
            ..Default::default()
        };
        let s = Sessoes::montar(op, web, false, None, Some(g.clone()));
        let mut fs = ferramentas(s.clone());
        fs.extend(crate::navegador::site::ferramentas(
            s,
            dir.path().join("sites"),
        ));
        let usar = |nome: &'static str, bot: &'static str, a: Value| {
            let f = fs.iter().find(|f| f.perfil().nome == nome).unwrap().clone();
            async move {
                let ctx = Contexto {
                    id_execucao: bot.into(),
                    bot: Some(bot.into()),
                    tenant: Some("local".into()),
                    ..Default::default()
                };
                let r: Result<Saida, _> = f.executar(a, &ctx).await;
                r.map(|s| format!("{:?} {}", s.partes, s.dados.unwrap_or_default()))
                    .map_err(|e| e.to_string())
            }
        };
        let raiz = format!("http://127.0.0.1:{porta}/");
        let abrir = || json!({"url": raiz});

        // A pessoa entra na janela; enquanto ela está aberta, o bot espera.
        let entrar = format!("{raiz}entrar");
        g.abrir_janela_em(&l, &entrar).await.unwrap();
        let e = usar("navegador.abrir", "vendas", abrir())
            .await
            .unwrap_err();
        assert!(e.contains("está aberta"), "{e}");
        assert!(g.abrir_janela_em(&l, &entrar).await.is_err());
        assert!(g.apagar(&l).await.is_err());
        pessoa_fecha(&g, &l).await;

        // O bot dono do login entra logado; outro bot, não.
        let t = usar("navegador.abrir", "vendas", abrir()).await.unwrap();
        assert!(t.contains("Olá, Maria"), "{t}");
        let t = usar("navegador.abrir", "suporte", abrir()).await.unwrap();
        assert!(t.contains("Faça login"), "{t}");

        // Link corre solto; botão e Enter pedem o sim da pessoa.
        let pede = |nome: &'static str, bot: &'static str, a: Value| {
            let f = fs.iter().find(|f| f.perfil().nome == nome).unwrap().clone();
            async move {
                f.aprovacao_pelo_alvo_na_execucao(bot, &a, &Cancelamento::default())
                    .await
            }
        };
        let link = json!({"texto_visivel": "Pedidos"});
        let botao = json!({"seletor": "button"});
        assert_eq!(pede("navegador.clicar", "vendas", link.clone()).await, None);
        for (nome, a) in [
            ("navegador.clicar", botao.clone()),
            ("navegador.clicar", json!({"seletor": "#age"})),
            ("navegador.clicar", json!({"seletor": "#ancora"})),
            ("navegador.clicar", json!({"seletor": "#nao-existe"})),
            ("navegador.tecla", json!({"tecla": "Enter"})),
        ] {
            assert!(
                pede(nome, "vendas", a.clone()).await.is_some(),
                "{nome} {a}"
            );
        }
        // No roteiro guardado também: com o login, para antes do que age e segue pelo link.
        for a in [json!({"seletor": "#ancora"}), link.clone()] {
            usar("navegador.clicar", "vendas", a).await.unwrap();
        }
        let r = json!({"nome": "pedidos", "descricao": "Ver os pedidos"});
        usar("navegador.guardar_roteiro", "vendas", r)
            .await
            .unwrap();
        let seguir = "navegador.seguir_roteiro";
        let r = json!({"nome": "pedidos", "campos": {}});
        // O sim lembrado não vale para outros valores.
        let p = fs.iter().find(|f| f.perfil().nome == seguir).unwrap();
        let outro = json!({"nome": "pedidos", "campos": {"rua": "B"}});
        let adiante = json!({"nome": "pedidos", "campos": {}, "a_partir_de": 2});
        for a in [&outro, &adiante] {
            assert_ne!(p.perfil().assinatura(&r), p.perfil().assinatura(a));
        }
        let t = usar(seguir, "vendas", r.clone()).await.unwrap();
        assert!(t.contains("\"parou_em\":1"), "{t}");
        assert!(t.contains("com o login da pessoa"), "{t}");
        let t = usar("navegador.ler", "vendas", json!({})).await.unwrap();
        assert!(t.contains("Olá, Maria"), "{t}");
        let resto = json!({"nome": "pedidos", "campos": {}, "a_partir_de": 2});
        let t = usar(seguir, "vendas", resto).await.unwrap();
        assert!(t.contains("\"concluido\":true"), "{t}");
        // Sem login, nada muda.
        let t = usar(seguir, "suporte", r).await.unwrap();
        assert!(t.contains("\"concluido\":true"), "{t}");
        // E o que sai do site do login não segue.
        usar("navegador.abrir", "vendas", abrir()).await.unwrap();

        // Fechar e abrir de novo mantém o login, e a página não sai do site.
        usar("navegador.fechar", "vendas", json!({})).await.unwrap();
        let t = usar("navegador.abrir", "vendas", abrir()).await.unwrap();
        assert!(t.contains("Olá, Maria"), "{t}");
        let _ = usar("navegador.clicar", "vendas", json!({"seletor": "#fora"})).await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        let e = usar("navegador.ler", "vendas", json!({})).await;
        assert!(!format!("{e:?}").contains("Faça login"), "{e:?}");

        // A pessoa pega o login de volta no meio do trabalho do bot.
        usar("navegador.abrir", "vendas", abrir()).await.unwrap();
        g.abrir_janela_em(&l, &raiz).await.unwrap();
        let e = usar("navegador.ler", "vendas", json!({}))
            .await
            .unwrap_err();
        assert!(e.contains("a pessoa abriu ou apagou"), "{e}");
        pessoa_fecha(&g, &l).await;

        // Apagado, o bot volta a ser um visitante qualquer.
        let t = usar("navegador.abrir", "vendas", abrir()).await.unwrap();
        assert!(t.contains("Olá, Maria"), "{t}");
        g.apagar(&l).await.unwrap();
        assert!(g.abrir_janela(&l).await.is_err());
        assert!(!dir.path().join(&l.id).exists());
        let t = usar("navegador.abrir", "vendas", abrir()).await.unwrap();
        assert!(t.contains("Faça login"), "{t}");
    }
}
