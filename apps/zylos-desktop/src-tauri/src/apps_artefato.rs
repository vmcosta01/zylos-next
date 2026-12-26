//! Artefato instalável como app (F47.9).
//!
//! Uma página publicada num projeto (42.14) vira um "app" do desktop: janela própria com título,
//! lista guardada em `apps-artefato.json` e, se a pessoa quiser, aberta na partida do Zylos.
//! A página continua isolada como no navegador: roda num `iframe` com `sandbox="allow-scripts"`
//! (origem opaca, sem cookies, sem gateway, sem IPC do Tauri). O que ela pode pedir ao desktop
//! chega por `postMessage` à moldura do cockpit, que repassa a `pedido_app_artefato`. O app é
//! sempre o da janela que chamou (rótulo `app-...`), nunca um id vindo da página.
//!
//! Hoje há um pedido só, mandar uma notificação, e ele passa por uma permissão por app:
//! na primeira vez a moldura pergunta (Permitir/Negar) e a resposta fica guardada.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Nome do arquivo da lista, dentro da pasta de dados do desktop.
pub const ARQUIVO: &str = "apps-artefato.json";
/// Começo do rótulo das janelas de app (as capabilities usam `app-*`).
pub const PREFIXO_JANELA: &str = "app-";

const MAX_ID: usize = 60;
const MAX_TITULO: usize = 80;
const MAX_ICONE: usize = 8;
const MAX_TEXTO: usize = 300;

/// O que um app pode pedir ao desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permissao {
    Notificacoes,
}

impl Permissao {
    /// Frase da pergunta mostrada à pessoa.
    pub fn texto(self) -> &'static str {
        match self {
            Permissao::Notificacoes => "mostrar notificações no computador",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Concessao {
    Permitida,
    Negada,
}

/// Resposta para um pedido: fazer, recusar calado ou perguntar à pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decisao {
    Permitida,
    Bloqueada,
    Perguntar,
}

fn sim() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppArtefato {
    pub id: String,
    pub projeto: String,
    pub slug: String,
    pub titulo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icone: Option<String>,
    #[serde(default = "sim")]
    pub abrir_no_inicio: bool,
    #[serde(default)]
    pub concessoes: BTreeMap<Permissao, Concessao>,
}

/// Pedaço seguro para id: letras e dígitos ASCII minúsculos, o resto vira `-`.
fn pedaco(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Id estável do app (também o fim do rótulo da janela): `<projeto>-<slug>`, até 60 caracteres.
pub fn id_do_app(projeto: &str, slug: &str) -> Result<String, String> {
    let (p, s) = (pedaco(projeto), pedaco(slug));
    if p.is_empty() || s.is_empty() {
        return Err("projeto e artefato precisam de um nome com letras ou números".into());
    }
    let mut id = format!("{p}-{s}");
    id.truncate(MAX_ID);
    Ok(id.trim_end_matches('-').to_string())
}

/// Rótulo da janela do app.
pub fn rotulo(id: &str) -> String {
    format!("{PREFIXO_JANELA}{id}")
}

/// Id do app a partir do rótulo da janela que chamou.
pub fn id_da_janela(rotulo: &str) -> Option<&str> {
    rotulo
        .strip_prefix(PREFIXO_JANELA)
        .filter(|s| !s.is_empty())
}

/// Tira caracteres de controle (menos a quebra de linha) e corta em `max` caracteres com "…".
fn limpo(s: &str, max: usize) -> String {
    let t: String = s
        .trim()
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect();
    if t.chars().count() <= max {
        return t;
    }
    let mut c: String = t.chars().take(max.saturating_sub(1)).collect();
    c.push('…');
    c
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Apps {
    #[serde(default)]
    pub apps: Vec<AppArtefato>,
}

impl Apps {
    /// Lê a lista; arquivo ausente ou estragado = lista vazia (com aviso no log).
    pub fn carregar(caminho: &Path) -> Self {
        match std::fs::read(caminho) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                tracing::warn!("lista de apps ilegível, começando vazia: {e}");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Grava em arquivo temporário e troca, para não deixar a lista pela metade.
    pub fn salvar(&self, caminho: &Path) -> Result<(), String> {
        let tmp: PathBuf = caminho.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, bytes).map_err(|e| format!("gravar lista de apps: {e}"))?;
        std::fs::rename(&tmp, caminho).map_err(|e| format!("gravar lista de apps: {e}"))
    }

    pub fn achar(&self, id: &str) -> Option<&AppArtefato> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// Instala ou atualiza (mesmo projeto e artefato). Atualizar guarda as permissões já dadas.
    pub fn instalar(
        &mut self,
        projeto: &str,
        slug: &str,
        titulo: &str,
        icone: Option<&str>,
        abrir_no_inicio: bool,
    ) -> Result<AppArtefato, String> {
        let id = id_do_app(projeto, slug)?;
        // Título de janela: uma linha só.
        let titulo = limpo(titulo, MAX_TITULO).replace('\n', " ");
        if titulo.is_empty() {
            return Err("o app precisa de um título".into());
        }
        let icone = icone.map(|i| i.trim()).filter(|i| !i.is_empty());
        if icone.is_some_and(|i| i.chars().count() > MAX_ICONE || i.chars().any(char::is_control)) {
            return Err(format!("ícone tem que ter até {MAX_ICONE} caracteres"));
        }
        let concessoes = self
            .achar(&id)
            .map(|a| a.concessoes.clone())
            .unwrap_or_default();
        let app = AppArtefato {
            id: id.clone(),
            projeto: projeto.to_string(),
            slug: slug.to_string(),
            titulo,
            icone: icone.map(str::to_string),
            abrir_no_inicio,
            concessoes,
        };
        match self.apps.iter_mut().find(|a| a.id == id) {
            Some(a) => *a = app.clone(),
            None => self.apps.push(app.clone()),
        }
        Ok(app)
    }

    /// Tira da lista. `false` se não estava lá.
    pub fn desinstalar(&mut self, id: &str) -> bool {
        let antes = self.apps.len();
        self.apps.retain(|a| a.id != id);
        self.apps.len() != antes
    }

    /// App desconhecido nunca recebe nada; sem resposta guardada, pergunta.
    pub fn decidir(&self, id: &str, p: Permissao) -> Decisao {
        match self.achar(id) {
            None => Decisao::Bloqueada,
            Some(a) => match a.concessoes.get(&p) {
                Some(Concessao::Permitida) => Decisao::Permitida,
                Some(Concessao::Negada) => Decisao::Bloqueada,
                None => Decisao::Perguntar,
            },
        }
    }

    /// Guarda a resposta da pessoa. Erro se o app não existe.
    pub fn responder(&mut self, id: &str, p: Permissao, permitir: bool) -> Result<(), String> {
        let a = self
            .apps
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or("app não instalado")?;
        let c = if permitir {
            Concessao::Permitida
        } else {
            Concessao::Negada
        };
        a.concessoes.insert(p, c);
        Ok(())
    }
}

/// Pedido que a página manda pela moldura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedido {
    Notificar { titulo: String, texto: String },
}

impl Pedido {
    pub fn permissao(&self) -> Permissao {
        match self {
            Pedido::Notificar { .. } => Permissao::Notificacoes,
        }
    }
}

/// Lê `{"zylos":"notificar","titulo":"...","texto":"..."}`. Título 1-80, texto até 300
/// (cortado com "…"); caracteres de controle saem, menos a quebra de linha.
pub fn ler_pedido(v: &Value) -> Result<Pedido, String> {
    match v.get("zylos").and_then(Value::as_str) {
        Some("notificar") => {
            let titulo = limpo(
                v.get("titulo").and_then(Value::as_str).unwrap_or_default(),
                MAX_TITULO,
            )
            .replace('\n', " ");
            if titulo.is_empty() {
                return Err("notificação sem título".into());
            }
            let texto = limpo(
                v.get("texto").and_then(Value::as_str).unwrap_or_default(),
                MAX_TEXTO,
            );
            Ok(Pedido::Notificar { titulo, texto })
        }
        Some(outro) => Err(format!("pedido desconhecido: {outro}")),
        None => Err("pedido sem o campo \"zylos\"".into()),
    }
}

// ---- Comandos do Tauri ----

use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;

use crate::estado::AppState;

/// Trava única para ler-mudar-gravar a lista (dois cliques seguidos não perdem nada).
#[derive(Default)]
pub struct Trava(pub Mutex<()>);

fn caminho(st: &AppState) -> PathBuf {
    st.caminhos.dados.join(ARQUIVO)
}

fn mudar<T>(
    st: &AppState,
    trava: &Trava,
    f: impl FnOnce(&mut Apps) -> Result<T, String>,
) -> Result<T, String> {
    let _g = trava.0.lock().map_err(|_| "lista de apps travada")?;
    let c = caminho(st);
    let mut apps = Apps::carregar(&c);
    let r = f(&mut apps)?;
    apps.salvar(&c)?;
    Ok(r)
}

#[tauri::command]
pub fn apps_artefato(st: State<'_, AppState>) -> Vec<AppArtefato> {
    Apps::carregar(&caminho(&st)).apps
}

#[tauri::command]
pub fn instalar_app_artefato(
    st: State<'_, AppState>,
    trava: State<'_, Trava>,
    projeto: String,
    slug: String,
    titulo: String,
    icone: Option<String>,
    abrir_no_inicio: Option<bool>,
) -> Result<AppArtefato, String> {
    mudar(&st, &trava, |a| {
        a.instalar(
            &projeto,
            &slug,
            &titulo,
            icone.as_deref(),
            abrir_no_inicio.unwrap_or(true),
        )
    })
}

#[tauri::command]
pub fn desinstalar_app_artefato<R: Runtime>(
    app: AppHandle<R>,
    st: State<'_, AppState>,
    trava: State<'_, Trava>,
    id: String,
) -> Result<bool, String> {
    let saiu = mudar(&st, &trava, |a| Ok(a.desinstalar(&id)))?;
    if let Some(j) = app.get_webview_window(&rotulo(&id)) {
        let _ = j.close();
    }
    Ok(saiu)
}

/// Assíncrono porque cria janela: num comando síncrono, no Windows, isso trava a thread
/// principal e o app inteiro para de responder (158).
#[tauri::command]
pub async fn abrir_app_artefato<R: Runtime>(
    app: AppHandle<R>,
    st: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let a = Apps::carregar(&caminho(&st))
        .achar(&id)
        .cloned()
        .ok_or("app não instalado")?;
    abrir(&app, &a).map_err(|e| e.to_string())
}

/// Dados que a moldura precisa para buscar a página (da janela que pergunta).
#[tauri::command]
pub fn meu_app_artefato<R: Runtime>(
    janela: WebviewWindow<R>,
    st: State<'_, AppState>,
) -> Result<AppArtefato, String> {
    let id = id_da_janela(janela.label()).ok_or("esta janela não é de um app")?;
    Apps::carregar(&caminho(&st))
        .achar(id)
        .cloned()
        .ok_or_else(|| "app não instalado".into())
}

/// `"feito"`, `"bloqueado"` ou `"perguntar"` (a moldura mostra Permitir/Negar e chama
/// `responder_permissao_app`, depois repete o pedido).
#[tauri::command]
pub fn pedido_app_artefato<R: Runtime>(
    app: AppHandle<R>,
    janela: WebviewWindow<R>,
    st: State<'_, AppState>,
    pedido: Value,
) -> Result<&'static str, String> {
    let id = id_da_janela(janela.label()).ok_or("esta janela não é de um app")?;
    let p = ler_pedido(&pedido)?;
    let apps = Apps::carregar(&caminho(&st));
    match apps.decidir(id, p.permissao()) {
        Decisao::Bloqueada => Ok("bloqueado"),
        Decisao::Perguntar => Ok("perguntar"),
        Decisao::Permitida => {
            let Pedido::Notificar { titulo, texto } = p;
            let nome = apps.achar(id).map(|a| a.titulo.clone()).unwrap_or_default();
            app.notification()
                .builder()
                .title(format!("{nome}: {titulo}"))
                .body(texto)
                .show()
                .map_err(|e| e.to_string())?;
            Ok("feito")
        }
    }
}

#[tauri::command]
pub fn responder_permissao_app<R: Runtime>(
    janela: WebviewWindow<R>,
    st: State<'_, AppState>,
    trava: State<'_, Trava>,
    permissao: Permissao,
    permitir: bool,
) -> Result<(), String> {
    let id = id_da_janela(janela.label()).ok_or("esta janela não é de um app")?;
    mudar(&st, &trava, |a| a.responder(id, permissao, permitir))
}

/// Abre (ou traz para a frente) a janela do app.
pub fn abrir<R: Runtime>(app: &AppHandle<R>, a: &AppArtefato) -> tauri::Result<()> {
    let r = rotulo(&a.id);
    if let Some(j) = app.get_webview_window(&r) {
        let _ = j.show();
        let _ = j.set_focus();
        return Ok(());
    }
    let script = app
        .try_state::<crate::atalhos::ScriptInicial>()
        .map(|s| s.0.clone())
        .unwrap_or_default();
    let mut b = WebviewWindowBuilder::new(
        app,
        &r,
        WebviewUrl::App(format!("index.html?app={}", a.id).into()),
    );
    // Mesmos argumentos da janela principal: todas dividem a pasta da WebView2.
    if let Some(args) = crate::depuracao::do_ambiente() {
        b = b.additional_browser_args(&args);
    }
    let titulo = match &a.icone {
        Some(i) => format!("{i} {}", a.titulo),
        None => a.titulo.clone(),
    };
    b.title(titulo)
        .inner_size(960.0, 720.0)
        .min_inner_size(360.0, 240.0)
        .disable_drag_drop_handler()
        .center()
        .initialization_script(&script)
        .build()?;
    Ok(())
}

/// Na partida: abre os apps marcados para abrir no início.
pub fn abrir_os_do_inicio<R: Runtime>(app: &AppHandle<R>, dados: &Path) {
    for a in Apps::carregar(&dados.join(ARQUIVO))
        .apps
        .iter()
        .filter(|a| a.abrir_no_inicio)
    {
        if let Err(e) = abrir(app, a) {
            tracing::warn!("app {} não abriu: {e}", a.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn id_e_rotulo_sao_seguros_e_estaveis() {
        assert_eq!(
            id_do_app("Meu Projeto", "Painel/Vendas!").unwrap(),
            "meu-projeto-painel-vendas"
        );
        assert!(id_do_app("...", "x").is_err());
        let longo = "a".repeat(100);
        assert!(id_do_app(&longo, "b").unwrap().len() <= MAX_ID);
        assert_eq!(id_da_janela(&rotulo("p-s")), Some("p-s"));
        assert_eq!(id_da_janela("principal"), None);
        assert_eq!(id_da_janela("app-"), None);
    }

    #[test]
    fn instalar_atualiza_e_guarda_permissoes() {
        let mut a = Apps::default();
        let app = a
            .instalar("proj", "graf", "Gráfico", Some("📊"), true)
            .unwrap();
        assert_eq!(
            a.decidir(&app.id, Permissao::Notificacoes),
            Decisao::Perguntar
        );
        a.responder(&app.id, Permissao::Notificacoes, true).unwrap();
        assert_eq!(
            a.decidir(&app.id, Permissao::Notificacoes),
            Decisao::Permitida
        );
        a.instalar("proj", "graf", "Gráfico novo", None, false)
            .unwrap();
        assert_eq!(a.apps.len(), 1);
        assert_eq!(a.apps[0].titulo, "Gráfico novo");
        assert_eq!(
            a.decidir(&app.id, Permissao::Notificacoes),
            Decisao::Permitida
        );
        a.responder(&app.id, Permissao::Notificacoes, false)
            .unwrap();
        assert_eq!(
            a.decidir(&app.id, Permissao::Notificacoes),
            Decisao::Bloqueada
        );
        assert_eq!(
            a.decidir("outro", Permissao::Notificacoes),
            Decisao::Bloqueada
        );
        assert!(a.responder("outro", Permissao::Notificacoes, true).is_err());
        assert!(a.instalar("proj", "x", "  ", None, true).is_err());
        assert!(a
            .instalar("proj", "x", "T", Some("123456789"), true)
            .is_err());
        assert!(a.desinstalar(&app.id));
        assert!(!a.desinstalar(&app.id));
    }

    #[test]
    fn lista_grava_e_le_de_volta() {
        let dir = tempfile::tempdir().unwrap();
        let c = dir.path().join(ARQUIVO);
        assert_eq!(Apps::carregar(&c), Apps::default());
        let mut a = Apps::default();
        a.instalar("p", "s", "T", None, true).unwrap();
        a.salvar(&c).unwrap();
        assert_eq!(Apps::carregar(&c), a);
        std::fs::write(&c, b"{estragado").unwrap();
        assert_eq!(Apps::carregar(&c), Apps::default());
    }

    #[test]
    fn pedido_de_notificacao_e_limpo() {
        let p =
            ler_pedido(&json!({"zylos":"notificar","titulo":"Oi\u{7}\nlá","texto":"a\nb\u{1b}"}))
                .unwrap();
        assert_eq!(
            p,
            Pedido::Notificar {
                titulo: "Oi lá".into(),
                texto: "a\nb".into()
            }
        );
        let Pedido::Notificar { texto, .. } =
            ler_pedido(&json!({"zylos":"notificar","titulo":"t","texto":"x".repeat(500)})).unwrap();
        assert_eq!(texto.chars().count(), MAX_TEXTO);
        assert!(texto.ends_with('…'));
        assert!(ler_pedido(&json!({"zylos":"notificar","titulo":" "})).is_err());
        assert!(ler_pedido(&json!({"zylos":"apagar_tudo"})).is_err());
        assert!(ler_pedido(&json!({"titulo":"t"})).is_err());
    }
}
