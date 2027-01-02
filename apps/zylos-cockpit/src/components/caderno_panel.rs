//! O caderno (F89.3): as notas da pessoa, ligadas umas às outras.
//!
//! Fala com `/api/v1/cerebro`. Nenhuma letra se perde: cada tecla guarda um rascunho no
//! navegador, e o texto vai ao servidor 800 ms depois da última. O [`Editor`] vive fora da
//! tela, então trocar de aba no meio de uma gravação não a interrompe.

use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_caixa::Anotar;
use super::caderno_dados::GuardarEEsquecer;
use super::caderno_ficha::{Ficha, Processos};
use super::caderno_perguntas::PerguntasPerdidas;
use super::caderno_reservado::SoNesteComputador;
use super::caderno_respostas::RespostasAntigas;
use super::caderno_texto::{self as conta, Acao, Edicao};
use super::caderno_vistas::{BuscaEmTudo, Fatos, Juntar, MapaDasNotas, Mudancas, Vista};
use crate::gateway_http as http;

pub(super) const BASE: &str = "/api/v1/cerebro";
const PAGINA: usize = 50;
const PREFIXO_RASCUNHO: &str = "zylos.caderno.";

pub(super) fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

pub(super) fn itens(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

pub(super) fn url(texto: &str) -> String {
    crate::auth::url_encode(texto)
}

/// `2026-12-25T19:40:00Z` → `25/12/2026 16:40`, na hora do aparelho. Só o dia: `25/12/2026`.
pub(super) fn data_hora(quando: &str) -> String {
    match chrono::DateTime::parse_from_rfc3339(quando) {
        Ok(d) => d
            .with_timezone(&chrono::Local)
            .format("%d/%m/%Y %H:%M")
            .to_string(),
        Err(_) => match quando.parse::<chrono::NaiveDate>() {
            Ok(d) => d.format("%d/%m/%Y").to_string(),
            Err(_) => quando.to_string(),
        },
    }
}

fn local() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Os ids das notas com texto que não chegou ao servidor.
fn rascunhos() -> Vec<String> {
    let Some(s) = local() else { return Vec::new() };
    (0..s.length().unwrap_or(0))
        .filter_map(|i| s.key(i).ok().flatten())
        .filter_map(|k| k.strip_prefix(PREFIXO_RASCUNHO).map(str::to_string))
        .collect()
}

fn apagar_rascunho(id: &str) {
    if let Some(s) = local() {
        let _ = s.remove_item(&format!("{PREFIXO_RASCUNHO}{id}"));
    }
}

/// Manda um texto ao servidor. `Err` da segunda camada: a nota tinha mudado em outro lugar, e
/// o texto está na nota devolvida em `guardada`.
async fn gravar(id: &str, corpo: &Value) -> Result<Result<Value, Value>, http::ErroHttp> {
    let caminho = format!("{BASE}/paginas/{id}");
    match http::put_json_ou_conflito(&caminho, corpo).await {
        // Apagada em outro lugar enquanto a pessoa escrevia aqui: volta, com o texto novo.
        Err(e) if e.status == Some(404) => {
            http::post_json_detalhado_http::<_, Value>(&format!("{caminho}/restaurar"), &json!({}))
                .await?;
            http::put_json_ou_conflito(&caminho, corpo).await
        }
        outro => outro,
    }
}

/// Manda o rascunho que ficou de outra vez.
async fn recuperar(id: &str) -> Result<(), http::ErroHttp> {
    let chave = format!("{PREFIXO_RASCUNHO}{id}");
    let guardado = local().and_then(|s| s.get_item(&chave).ok().flatten());
    let Some(corpo) = guardado.and_then(|r| serde_json::from_str::<Value>(&r).ok()) else {
        return Ok(());
    };
    gravar(id, &corpo).await?.ok();
    apagar_rascunho(id);
    Ok(())
}

fn frase(e: &http::ErroHttp) -> String {
    match e.status {
        Some(s) if s < 500 => crate::tf!(
            "{} O texto está guardado neste aparelho.",
            "{} The text is kept on this device.",
            e.texto
        ),
        _ => crate::t!(
            "Sem conexão com o zylos. O texto está guardado neste aparelho.",
            "No connection to zylos. The text is kept on this device."
        )
        .to_string(),
    }
}

#[derive(Clone, PartialEq)]
enum Estado {
    Salvo,
    Salvando,
    Falhou(String),
}

/// Como voltar atrás depois de juntar ou separar.
#[derive(Clone)]
struct Volta {
    frase: String,
    /// A nota que fica aberta depois de desfazer.
    nota: String,
    /// Pedidos na ordem. Sem corpo, é uma exclusão.
    passos: Vec<(String, Option<Value>)>,
}

/// A nota aberta.
#[derive(Clone, Copy)]
pub struct Editor {
    /// A página como o servidor devolveu, sem o corpo. `None`: nenhuma nota aberta.
    nota: RwSignal<Option<Value>>,
    texto: RwSignal<String>,
    /// O último texto que o servidor confirmou.
    gravado: StoredValue<String>,
    /// Um pedido por vez: cada um leva a versão que o anterior devolveu.
    ocupado: StoredValue<bool>,
    /// Conta as teclas, para a espera de 800 ms saber se é a da última.
    toque: StoredValue<u32>,
    estado: RwSignal<Estado>,
    pub(super) aviso: RwSignal<Option<String>>,
    /// A nota que mudou em outro lugar, para a pessoa poder ir a ela.
    outra: RwSignal<Option<String>>,
    /// A última nota apagada: `{id, titulo}`.
    apagada: RwSignal<Option<Value>>,
    volta: RwSignal<Option<Volta>>,
    /// A nota acabou de ser criada: o cursor vai para o título.
    nova: RwSignal<bool>,
    citada_por: RwSignal<Vec<Value>>,
    cita: RwSignal<Vec<Value>>,
}

/// O editor é um só e nunca é desfeito.
fn editor() -> Editor {
    thread_local! {
        static EDITOR: (Owner, Editor) = {
            // `new_root` vira o dono corrente; a tela precisa do dela de volta.
            let da_tela = Owner::current();
            let dono = Owner::new_root(None);
            let editor = dono.with(|| Editor {
                nota: RwSignal::new(None),
                texto: RwSignal::new(String::new()),
                gravado: StoredValue::new(String::new()),
                ocupado: StoredValue::new(false),
                toque: StoredValue::new(0),
                estado: RwSignal::new(Estado::Salvo),
                aviso: RwSignal::new(None),
                outra: RwSignal::new(None),
                apagada: RwSignal::new(None),
                volta: RwSignal::new(None),
                nova: RwSignal::new(false),
                citada_por: RwSignal::new(Vec::new()),
                cita: RwSignal::new(Vec::new()),
            });
            if let Some(d) = da_tela {
                d.set();
            }
            (dono, editor)
        };
    }
    EDITOR.with(|(_, e)| *e)
}

impl Editor {
    pub(super) fn campo(self, nome: &str) -> Value {
        self.nota
            .with(|n| n.as_ref().map_or(Value::Null, |n| n[nome].clone()))
    }

    pub(super) fn id(self) -> String {
        untrack(|| txt(&self.campo("id")))
    }

    fn sujo(self) -> bool {
        self.texto
            .with_untracked(|t| self.gravado.with_value(|g| t != g))
    }

    /// O rascunho existe enquanto a tela tem texto que o servidor não confirmou.
    fn rascunhar(self) {
        let id = self.id();
        if !self.sujo() {
            return apagar_rascunho(&id);
        }
        let versao = untrack(|| self.campo("versao"));
        let r = json!({"versao": versao, "corpo": self.texto.get_untracked()});
        if let Some(s) = local() {
            let _ = s.set_item(&format!("{PREFIXO_RASCUNHO}{id}"), &r.to_string());
        }
    }

    /// Passa a mostrar `pagina`. O texto da tela só troca se a pessoa não mexeu nele.
    fn adotar(self, mut pagina: Value) {
        let corpo = txt(&pagina["corpo"].take());
        let limpo = !self.sujo();
        self.gravado.set_value(corpo.clone());
        if limpo && self.texto.with_untracked(|t| *t != corpo) {
            self.texto.set(corpo);
        }
        self.nota.set(Some(pagina));
        self.rascunhar();
    }

    /// Depois de cada tecla.
    fn digitou(self, texto: String) {
        self.texto.set(texto);
        self.rascunhar();
        self.estado.set(Estado::Salvando);
        self.toque.update_value(|t| *t += 1);
        self.salvar_em(800);
    }

    /// Grava daqui a `ms`, se até lá ninguém digitar; se falhar, tenta de novo a cada 5 s.
    fn salvar_em(self, ms: u32) {
        let toque = self.toque.get_value();
        gloo_timers::callback::Timeout::new(ms, move || {
            spawn_local(async move {
                if self.toque.get_value() == toque && !self.descarregar().await {
                    self.salvar_em(5_000);
                }
            });
        })
        .forget();
    }

    /// Espera o pedido que estiver indo e grava o que falta. `false`: não deu, e o texto
    /// continua na tela e no rascunho.
    async fn descarregar(self) -> bool {
        loop {
            if self.ocupado.get_value() {
                gloo_timers::future::TimeoutFuture::new(30).await;
                continue;
            }
            if self.nota.with_untracked(Option::is_none) || !self.sujo() {
                return true;
            }
            self.estado.set(Estado::Salvando);
            let enviado = self.texto.get_untracked();
            let corpo = json!({"versao": untrack(|| self.campo("versao")), "corpo": enviado});
            self.ocupado.set_value(true);
            let resposta = gravar(&self.id(), &corpo).await;
            self.ocupado.set_value(false);
            let mut pagina = match resposta {
                Ok(Ok(pagina)) => pagina,
                Ok(Err(mut conflito)) => {
                    apagar_rascunho(&self.id());
                    self.outra.set(Some(self.id()));
                    conflito["guardada"].take()
                }
                Err(e) => {
                    self.estado.set(Estado::Falhou(frase(&e)));
                    return false;
                }
            };
            pagina["corpo"] = Value::Null;
            self.gravado.set_value(enviado);
            self.nota.set(Some(pagina));
            self.rascunhar();
            if !self.sujo() {
                self.estado.set(Estado::Salvo);
            }
        }
    }

    /// A versão atual de `id`, que pode não ser mais a nota aberta: outra pode ter entrado
    /// enquanto a ação esperava a gravação.
    async fn versao_de(self, id: &str) -> Result<Value, String> {
        if self.id() == id {
            return Ok(untrack(|| self.campo("versao")));
        }
        let achada: Value = http::get_json_detalhado(&format!("{BASE}/paginas/{id}")).await?;
        Ok(achada["pagina"]["versao"].clone())
    }

    /// Uma ação sobre a nota aberta (renomear, mover, marcar, voltar).
    async fn pedir(self, acao: &str, mut corpo: Value) {
        let id = self.id();
        if !self.descarregar().await {
            return;
        }
        self.ocupado.set_value(true);
        let r = match self.versao_de(&id).await {
            Ok(versao) => {
                corpo["versao"] = versao;
                let caminho = format!("{BASE}/paginas/{id}/{acao}");
                http::post_json_detalhado::<_, Value>(&caminho, &corpo).await
            }
            Err(e) => Err(e),
        };
        self.ocupado.set_value(false);
        match r {
            Ok(pagina) if self.id() == id => self.adotar(pagina),
            Ok(_) => {}
            Err(e) => {
                self.aviso.set(Some(e));
                // Os campos voltam ao que o servidor tem.
                self.nota.notify();
            }
        }
    }

    pub(super) async fn abrir(self, id: String) {
        loop {
            if !self.descarregar().await {
                return;
            }
            self.ocupado.set_value(true);
            let mut r = recuperar(&id).await.map_err(|e| e.texto);
            let mut achada = Value::Null;
            if r.is_ok() {
                let caminho = format!("{BASE}/paginas/{id}");
                match http::get_json_detalhado::<Value>(&caminho).await {
                    Ok(v) => achada = v,
                    Err(e) => r = Err(e),
                }
            }
            self.ocupado.set_value(false);
            if let Err(e) = r {
                return self.aviso.set(Some(e));
            }
            // A pessoa digitou na nota de antes enquanto esta vinha.
            if self.sujo() {
                continue;
            }
            self.outra.set(None);
            self.estado.set(Estado::Salvo);
            return self.adotar(achada["pagina"].take());
        }
    }

    /// O servidor mudou a nota aberta: mostra o texto novo, se a pessoa não mexeu no dela.
    pub(super) async fn reler(self, id: String) {
        let caminho = format!("{BASE}/paginas/{id}");
        match http::get_json_detalhado::<Value>(&caminho).await {
            Ok(mut v) if self.id() == id && !self.sujo() => self.adotar(v["pagina"].take()),
            Ok(_) => {}
            // Desfazer a primeira mudança de uma página apaga a página.
            Err(_) if self.id() == id && !self.sujo() => self.largar(),
            Err(e) => self.aviso.set(Some(e)),
        }
    }

    /// Um pedido que muda a nota aberta e outra junto. Devolve a resposta.
    async fn arrumar(self, id: &str, acao: &str, corpo: Value) -> Option<Value> {
        self.ocupado.set_value(true);
        let caminho = format!("{BASE}/paginas/{id}/{acao}");
        let r = http::post_json_detalhado::<_, Value>(&caminho, &corpo).await;
        self.ocupado.set_value(false);
        match r {
            Ok(mut v) => {
                if self.id() == id {
                    self.adotar(v["pagina"].clone());
                }
                v["pagina"]["corpo"].take();
                Some(v)
            }
            Err(e) => {
                self.aviso.set(Some(e));
                None
            }
        }
    }

    /// `outra` passa para dentro da nota aberta.
    pub(super) async fn juntar(self, outra: String, titulo: String) {
        let id = self.id();
        if !self.descarregar().await {
            return;
        }
        // Nada grava entre ler as versões e juntar.
        self.ocupado.set_value(true);
        let versoes =
            async { Ok::<_, String>((self.versao_de(&id).await?, self.versao_de(&outra).await?)) };
        let (versao, versao_outra) = match versoes.await {
            Ok(v) => v,
            Err(e) => {
                self.ocupado.set_value(false);
                return self.aviso.set(Some(e));
            }
        };
        let corpo = json!({"versao": versao, "outra": outra, "versao_outra": versao_outra});
        let Some(mut r) = self.arrumar(&id, "juntar", corpo).await else {
            return;
        };
        let mut volta = r["desfazer"].take();
        volta["versao"] = r["pagina"]["versao"].take();
        self.volta.set(Some(Volta {
            frase: crate::tf!(
                "«{}» veio para dentro desta página. ",
                "“{}” was merged into this page. ",
                titulo
            ),
            nota: id.clone(),
            passos: vec![(format!("{BASE}/paginas/{id}/desjuntar"), Some(volta))],
        }));
    }

    /// Fatos da nota aberta vão para uma página nova. `corpo`: `{versao, fatos, titulo}`.
    pub(super) async fn separar(self, corpo: Value) -> bool {
        let id = self.id();
        if !self.descarregar().await {
            return false;
        }
        let antes = corpo["versao"].clone();
        let Some(r) = self.arrumar(&id, "separar", corpo).await else {
            return false;
        };
        let nova = &r["nova"];
        let voltar = json!({"versao": r["pagina"]["versao"], "para": antes});
        self.volta.set(Some(Volta {
            frase: crate::tf!(
                "Os fatos foram para a página «{}». ",
                "The facts moved to the page “{}”. ",
                txt(&nova["titulo"])
            ),
            passos: vec![
                (format!("{BASE}/paginas/{id}/voltar"), Some(voltar)),
                (
                    format!(
                        "{BASE}/paginas/{}?versao={}",
                        txt(&nova["id"]),
                        nova["versao"]
                    ),
                    None,
                ),
            ],
            nota: id,
        }));
        true
    }

    async fn voltar_atras(self, mut volta: Volta) {
        if !self.descarregar().await {
            return;
        }
        self.volta.set(None);
        while let Some((caminho, corpo)) = volta.passos.first() {
            let r = match corpo {
                Some(c) => http::post_json_detalhado::<_, Value>(caminho, c).await,
                None => http::delete_http::<Value>(caminho)
                    .await
                    .map_err(|e| e.texto),
            };
            if let Err(e) = r {
                // O aviso continua com o que falta, para a pessoa tentar de novo.
                self.aviso.set(Some(e));
                self.volta.set(Some(volta.clone()));
                break;
            }
            volta.passos.remove(0);
        }
        self.abrir(volta.nota).await;
    }

    /// Quem cita a nota aberta e quem ela cita.
    async fn ligacoes(self, id: String) {
        let caminho = format!("{BASE}/paginas/{id}");
        let Ok(v) = http::get_json_detalhado::<Value>(&caminho).await else {
            return;
        };
        if self.id() == id {
            self.citada_por.set(itens(&v["apontam"]));
            self.cita.set(itens(&v["cita"]));
        }
    }

    async fn criar(self, cliente: String) {
        let agora = chrono::Local::now().format("%d-%m-%Y %Hh%M");
        let titulo = crate::tf!("Nota de {}", "Note of {}", agora);
        let nova = json!({"titulo": titulo, "cliente": cliente});
        match http::post_json_detalhado::<_, Value>(&format!("{BASE}/paginas"), &nova).await {
            Ok(p) => {
                self.abrir(txt(&p["id"])).await;
                self.nova.set(true);
            }
            Err(e) => self.aviso.set(Some(e)),
        }
    }

    pub(super) async fn fechar(self) {
        if self.descarregar().await {
            self.largar();
        }
    }

    fn largar(self) {
        self.gravado.set_value(String::new());
        self.texto.set(String::new());
        self.nota.set(None);
        self.outra.set(None);
    }

    async fn apagar(self) {
        let (id, titulo) = (self.id(), untrack(|| self.campo("titulo")));
        if !self.descarregar().await {
            return;
        }
        self.ocupado.set_value(true);
        let r = match self.versao_de(&id).await {
            Ok(versao) => {
                let caminho = format!("{BASE}/paginas/{id}?versao={versao}");
                http::delete_http::<Value>(&caminho).await.map_err(|_| ())
            }
            Err(_) => Err(()),
        };
        self.ocupado.set_value(false);
        let aberta = self.id() == id;
        match r {
            // Letra digitada enquanto apagava: a gravação dela traz a nota de volta.
            Ok(_) if aberta && self.sujo() => {}
            Ok(_) => {
                if aberta {
                    self.largar();
                }
                self.apagada.set(Some(json!({"id": id, "titulo": titulo})));
            }
            Err(_) => self.aviso.set(Some(
                crate::t!(
                    "Não deu para apagar. Abra a nota de novo e tente outra vez.",
                    "Could not delete it. Open the note again and retry."
                )
                .into(),
            )),
        }
    }

    async fn desfazer(self, id: String) {
        let caminho = format!("{BASE}/paginas/{id}/restaurar");
        match http::post_json_detalhado::<_, Value>(&caminho, &json!({})).await {
            Ok(_) => {
                self.apagada.set(None);
                self.abrir(id).await;
            }
            Err(e) => self.aviso.set(Some(e)),
        }
    }

    /// Guarda o arquivo no caderno e devolve o que escrever na nota.
    async fn anexar(self, arquivo: web_sys::File) -> Result<String, String> {
        use base64::Engine;
        let bytes = wasm_bindgen_futures::JsFuture::from(arquivo.array_buffer())
            .await
            .map_err(|_| crate::t!("Não deu para ler o arquivo.", "Could not read the file."))?;
        let bytes = js_sys::Uint8Array::new(&bytes).to_vec();
        let corpo = json!({
            "nome": arquivo.name(),
            "base64": base64::engine::general_purpose::STANDARD.encode(bytes),
            "cliente": untrack(|| self.campo("cliente")),
        });
        let r: Value = http::post_json_detalhado(&format!("{BASE}/anexos"), &corpo).await?;
        let imagem = arquivo.type_().starts_with("image/");
        Ok(format!(
            "{}[[{}]]",
            if imagem { "!" } else { "" },
            txt(&r["caminho"])
        ))
    }
}

fn erro_ao_baixar(_: u16, _: &str) -> String {
    crate::t!(
        "O arquivo não está mais no caderno.",
        "The file is no longer in the notebook."
    )
    .into()
}

/// No celular, o Caderno é só anotar (F89.12): as páginas ficam no PC.
#[component]
pub fn CadernoNoCelular() -> impl IntoView {
    view! {
        <h2>{crate::t!("Caderno", "Notebook")}</h2>
        <Anotar ed=editor() ao_mudar=Callback::new(|()| {}) />
        <p class="muted">{crate::t!(
            "As páginas e a caixa de entrada ficam no caderno do PC.",
            "The pages and the inbox stay in the notebook on the PC."
        )}</p>
    }
}

#[component]
pub fn PainelCaderno() -> impl IntoView {
    let ed = editor();
    let lista = RwSignal::new(Vec::<Value>::new());
    let total = RwSignal::new(0);
    let clientes = RwSignal::new(Vec::<String>::new());
    let reservados = RwSignal::new(Vec::<String>::new());
    let cliente = RwSignal::new(String::new());
    let busca = RwSignal::new(String::new());
    let etiqueta = RwSignal::new(String::new());
    let limite = RwSignal::new(PAGINA);
    let vista = RwSignal::new(Vista::Notas);
    let centro = RwSignal::new(None::<Value>);
    // O número do processo sem página cuja ficha está aberta no lugar da nota.
    let avulso = RwSignal::new(None::<String>);

    let pedido = StoredValue::new(0);
    let carregar = move || {
        pedido.update_value(|p| *p += 1);
        let meu = pedido.get_value();
        let caminho = untrack(|| {
            format!(
                "{BASE}/paginas?cliente={}&q={}&etiqueta={}&limite={}",
                url(&cliente.get()),
                url(&busca.get()),
                url(&etiqueta.get()),
                limite.get()
            )
        });
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            // Uma busca mais nova já saiu, ou a tela fechou.
            if pedido.try_get_value() != Some(meu) {
                return;
            }
            match r {
                Ok(v) => {
                    total.set(v["total"].as_u64().unwrap_or(0) as usize);
                    lista.set(itens(&v["paginas"]));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    let carregar_clientes = move || {
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&format!("{BASE}/clientes")).await;
            if let Ok(v) = r {
                let _ = reservados.try_set(itens(&v["reservados"]).iter().map(txt).collect());
                let _ = clientes.try_set(itens(&v["clientes"]).iter().map(txt).collect());
            }
        });
    };
    let filtrar = move || {
        limite.set(PAGINA);
        carregar();
    };
    // Cada gravação muda o título, o trecho ou a ordem da lista.
    let versao = Memo::new(move |_| (ed.campo("id"), ed.campo("versao")));
    Effect::new(move |_| {
        // `get`, e não `track`: um Memo que ninguém leu não avisa.
        let (id, _) = versao.get();
        // Só uma nota aberta toma o lugar da ficha avulsa: ao abrir a ficha, a nota fecha antes.
        if !id.is_null() {
            avulso.set(None);
        }
        carregar();
        carregar_clientes();
    });
    spawn_local(async move {
        for id in rascunhos() {
            if id != ed.id() {
                // Sem servidor, o rascunho espera a próxima vez.
                let _ = recuperar(&id).await;
            }
        }
        let caminho = format!("{BASE}/importar-espacos");
        let r = http::post_json_detalhado::<_, Value>(&caminho, &json!({})).await;
        let trazidas = r.map_or(0, |v| v["trazidas"].as_u64().unwrap_or(0));
        if trazidas > 0 {
            ed.aviso.set(Some(crate::tf!(
                "{} notas dos Espaços vieram para o caderno.",
                "{} notes came from Spaces.",
                trazidas
            )));
            if pedido.try_get_value().is_some() {
                carregar();
            }
        }
    });

    let ao_buscar = move |texto: String| {
        busca.set(texto.clone());
        gloo_timers::callback::Timeout::new(300, move || {
            if busca.try_get_untracked() == Some(texto) {
                filtrar();
            }
        })
        .forget();
    };
    let etiquetas = move || {
        let mut todas: Vec<String> = lista.with(|l| {
            l.iter()
                .flat_map(|n| itens(&n["etiquetas"]))
                .map(|e| txt(&e))
                .collect()
        });
        todas.sort();
        todas.dedup();
        todas
    };

    let lista_de_notas = move || {
        view! {
                <input class="input" type="search" data-teste="caderno-busca" placeholder={crate::t!("Procurar nas notas", "Search notes")}
                    aria-label={crate::t!("Procurar nas notas", "Search notes")}
                    prop:value=move || busca.get() on:input=move |ev| ao_buscar(event_target_value(&ev)) />
                <div class="timeline-row">
                    {move || etiquetas().into_iter().map(|e| {
                        let (e2, e3) = (e.clone(), e.clone());
                        view! {
                            <button class="btn btn-sm" aria-pressed=move || (etiqueta.get() == e2).to_string()
                                on:click=move |_| {
                                    etiqueta.update(|atual| *atual = if *atual == e3 { String::new() } else { e3.clone() });
                                    filtrar();
                                }>{format!("#{e}")}</button>
                        }
                    }).collect_view()}
                </div>
                {move || lista.with(Vec::is_empty).then(|| view! {
                    <p class="muted">{if busca.with(String::is_empty) && etiqueta.with(String::is_empty) {
                        crate::t!("Nenhuma nota ainda. Clique em Nova nota e comece a escrever.", "No notes yet. Click New note and start writing.")
                    } else {
                        crate::t!("Nada encontrado.", "Nothing found.")
                    }}</p>
                })}
                {move || lista.get().into_iter().map(|n| {
                    let (id, id2) = (txt(&n["id"]), txt(&n["id"]));
                    let onde = [txt(&n["cliente"]), conta::caderno_de(&txt(&n["arquivo"])).to_string()];
                    let onde: Vec<String> = onde.into_iter().filter(|o| !o.is_empty()).collect();
                    view! {
                        <button class="run-item" data-teste="caderno-item" class:active=move || ed.campo("id") == id2.as_str()
                            on:click=move |_| spawn_local(ed.abrir(id.clone()))>
                            <strong>{(n["fixada"] == true).then_some("📌 ")}{txt(&n["titulo"])}</strong>
                            <span class="muted">{onde.join(" · ")}</span>
                            <span class="run-task">{txt(&n["trecho"])}</span>
                        </button>
                    }
                }).collect_view()}
                {move || (total.get() > limite.get()).then(|| view! {
                    <button class="btn btn-sm" on:click=move |_| { limite.update(|l| *l += PAGINA); carregar(); }>
                        {crate::t!("Mostrar mais", "Show more")}
                    </button>
                })}
        }
    };

    view! {
        <div class="runs-panel caderno" class:com-nota=move || avulso.with(Option::is_some) || ed.nota.with(Option::is_some)
            class:com-mapa=move || vista.get() == Vista::Mapa>
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Caderno", "Notebook")}</h2>
                    <button class="btn btn-sm btn-primary" data-teste="caderno-nova"
                        on:click=move |_| spawn_local(ed.criar(cliente.get_untracked().trim().to_string()))>
                        {crate::t!("Nova nota", "New note")}
                    </button>
                </div>
                <div class="timeline-row" role="group" aria-label={crate::t!("O que mostrar", "What to show")}>
                    {Vista::TODAS.map(|v| view! {
                        <button class="btn btn-sm" data-teste=format!("vista-{}", v.chave())
                            aria-pressed=move || (vista.get() == v).to_string() on:click=move |_| vista.set(v)>{v.nome()}</button>
                    }).into_iter().collect_view()}
                </div>
                <label class="muted" hidden=move || vista.get() == Vista::Dados>{crate::t!("Cliente (vazio: só o que é geral)", "Client (empty: general only)")}
                    <input class="input" list="caderno-clientes" data-teste="caderno-cliente" prop:value=move || cliente.get()
                        on:change=move |ev| { cliente.set(event_target_value(&ev).trim().to_string()); filtrar(); } />
                </label>
                <datalist id="caderno-clientes">
                    {move || clientes.get().into_iter().map(|c| view! { <option value=c></option> }).collect_view()}
                </datalist>
                <SoNesteComputador ed cliente clientes reservados />
                <PerguntasPerdidas ed />
                {move || match vista.get() {
                    Vista::Notas => view! {
                        <Anotar ed ao_mudar=Callback::new(move |()| { filtrar(); carregar_clientes(); }) />
                        {lista_de_notas()}
                    }.into_any(),
                    Vista::Processos => view! {
                        <Processos ed escolher=Callback::new(move |n| spawn_local(async move {
                            // A nota aberta é gravada antes de sair da tela.
                            ed.fechar().await;
                            if ed.nota.with_untracked(Option::is_none) {
                                let _ = avulso.try_set(Some(n));
                            }
                        })) />
                    }.into_any(),
                    Vista::Busca => view! { <BuscaEmTudo ed cliente /> }.into_any(),
                    Vista::Mudancas => view! { <Mudancas ed /> }.into_any(),
                    Vista::Mapa => view! {
                        <MapaDasNotas ed cliente centro ao_abrir=Callback::new(move |id| {
                            vista.set(Vista::Notas);
                            spawn_local(ed.abrir(id));
                        }) />
                    }.into_any(),
                    Vista::Dados => view! {
                        <GuardarEEsquecer ed ao_mudar=Callback::new(move |()| { filtrar(); carregar_clientes(); }) />
                    }.into_any(),
                }}
            </div>
            <div class="runs-detail">
                {move || ed.aviso.get().map(|a| view! {
                    <div class="alert" role="status">{a} " "
                        <button class="btn btn-sm" on:click=move |_| ed.aviso.set(None)>{crate::t!("Fechar", "Close")}</button>
                    </div>
                })}
                {move || ed.apagada.get().map(|n| {
                    let id = txt(&n["id"]);
                    view! {
                        <div class="alert" role="status">
                            {crate::tf!("«{}» foi apagada. ", "“{}” was deleted. ", txt(&n["titulo"]))}
                            <button class="btn btn-sm" data-teste="caderno-desfazer"
                                on:click=move |_| spawn_local(ed.desfazer(id.clone()))>{crate::t!("Desfazer", "Undo")}</button>
                        </div>
                    }
                })}
                {move || ed.volta.get().map(|v| {
                    let frase = v.frase.clone();
                    view! {
                        <div class="alert" role="status">{frase}
                            <button class="btn btn-sm" data-teste="cerebro-desfazer"
                                on:click=move |_| spawn_local(ed.voltar_atras(v.clone()))>{crate::t!("Desfazer", "Undo")}</button>
                            <button class="btn btn-sm" on:click=move |_| ed.volta.set(None)>{crate::t!("Fechar", "Close")}</button>
                        </div>
                    }
                })}
                {move || avulso.get().map(|n| view! {
                    <button class="btn btn-sm caderno-voltar" on:click=move |_| avulso.set(None)>
                        {crate::t!("Voltar aos processos", "Back to cases")}
                    </button>
                    <Ficha ed pedido=format!("processo={}", url(&n)) />
                })}
                <Show when=move || ed.nota.with(Option::is_some)
                    fallback=move || avulso.with(Option::is_none).then(|| view! { <p class="muted">{crate::t!("Escolha uma nota ou comece uma nova.", "Pick a note or start a new one.")}</p> })>
                    <Nota ed ver_mapa=Callback::new(move |nota: Value| {
                        // O mapa é por cliente: o da nota, para ela estar nele.
                        cliente.set(untrack(|| txt(&ed.campo("cliente"))));
                        filtrar();
                        centro.set(Some(nota));
                        vista.set(Vista::Mapa);
                    }) />
                </Show>
            </div>
        </div>
    }
}

#[component]
fn Nota(ed: Editor, ver_mapa: Callback<Value>) -> impl IntoView {
    let area = NodeRef::<html::Textarea>::new();
    let escolher = NodeRef::<html::Input>::new();
    let titulo = NodeRef::<html::Input>::new();
    let lendo = RwSignal::new(false);
    let sugestoes = RwSignal::new(Vec::<Value>::new());
    let marcada = RwSignal::new(0_usize);
    let versoes = RwSignal::new(Vec::<Value>::new());
    let id = Memo::new(move |_| txt(&ed.campo("id")));
    Effect::new(move |_| {
        id.get();
        sugestoes.set(Vec::new());
        versoes.set(Vec::new());
    });
    let da_ficha = Memo::new(move |_| format!("pagina={}", url(&id.get())));
    // O título e o cliente dizem de quem é a ficha; ela não se refaz a cada tecla do texto.
    let de_quem = Memo::new(move |_| {
        let campos = [ed.campo("titulo"), ed.campo("cliente")];
        campos.map(|v| txt(&v)).join("\n")
    });
    // Cada gravação pode criar ou desfazer ligações.
    let versao = Memo::new(move |_| (id.get(), ed.campo("versao")));
    Effect::new(move |_| {
        let (id, _) = versao.get();
        spawn_local(ed.ligacoes(id));
    });

    Effect::new(move |_| {
        if let (true, Some(campo)) = (ed.nova.get(), titulo.get()) {
            ed.nova.set(false);
            lendo.set(false);
            let _ = campo.focus();
            campo.select();
        }
    });

    let selecao = move || {
        // `try`: a tela pode ter fechado enquanto uma resposta vinha.
        let a = area.try_get_untracked()??;
        let inicio = a.selection_start().ok().flatten()?;
        let fim = a.selection_end().ok().flatten()?;
        Some((inicio, fim))
    };
    // O texto novo na tela, com a seleção no lugar certo.
    let editar = move |e: Edicao| {
        ed.digitou(e.texto);
        sugestoes.set(Vec::new());
        let Some(a) = area.get_untracked() else {
            return;
        };
        // O valor antes da seleção: trocá-lo depois mandaria o cursor para o fim.
        a.set_value(&ed.texto.get_untracked());
        let _ = a.focus();
        let _ = a.set_selection_range(e.inicio, e.fim);
    };
    let agir = move |acao: Acao| {
        if let Some((i, f)) = selecao() {
            editar(ed.texto.with_untracked(|t| conta::aplicar(t, i, f, acao)));
        }
    };
    let sugerir = move || {
        let aberta = selecao().and_then(|(_, cursor)| {
            ed.texto
                .with_untracked(|t| conta::ligacao_aberta(t, cursor).map(str::to_string))
        });
        let Some(q) = aberta else {
            return sugestoes.set(Vec::new());
        };
        let dono = untrack(|| txt(&ed.campo("cliente")));
        let caminho = format!("{BASE}/sugestoes?q={}&cliente={}", url(&q), url(&dono));
        spawn_local(async move {
            let Ok(v) = http::get_json_detalhado::<Value>(&caminho).await else {
                return;
            };
            // O cursor pode ter saído do `[[` enquanto a resposta vinha.
            let ainda = selecao().is_some_and(|(_, c)| {
                ed.texto
                    .with_untracked(|t| conta::ligacao_aberta(t, c) == Some(q.as_str()))
            });
            if ainda {
                marcada.set(0);
                sugestoes.set(itens(&v["sugestoes"]));
            }
        });
    };
    let completar = move |s: &Value| {
        if let Some((_, cursor)) = selecao() {
            let ligacao = txt(&s["ligacao"]);
            editar(
                ed.texto
                    .with_untracked(|t| conta::completar(t, cursor, &ligacao)),
            );
        }
    };
    let tecla = move |ev: KeyboardEvent| {
        if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("b") {
            ev.prevent_default();
            return agir(Acao::Negrito);
        }
        let n = sugestoes.with_untracked(Vec::len);
        if n == 0 {
            return;
        }
        match ev.key().as_str() {
            "ArrowDown" => marcada.update(|m| *m = (*m + 1) % n),
            "ArrowUp" => marcada.update(|m| *m = (*m + n - 1) % n),
            "Escape" => sugestoes.set(Vec::new()),
            "Enter" | "Tab" => {
                let s = sugestoes.with_untracked(|s| s.get(marcada.get_untracked()).cloned());
                if let Some(s) = s {
                    completar(&s);
                }
            }
            _ => return,
        }
        ev.prevent_default();
    };
    let anexar = move |_| {
        let Some(campo) = escolher.get_untracked() else {
            return;
        };
        let arquivo = campo.files().and_then(|f| f.get(0));
        // Vazio de novo, para o mesmo arquivo poder ser escolhido outra vez.
        campo.set_value("");
        let Some(arquivo) = arquivo else { return };
        let nota = ed.id();
        spawn_local(async move {
            match ed.anexar(arquivo).await {
                Ok(trecho) if ed.id() == nota => {
                    if let Some((i, f)) = selecao() {
                        editar(
                            ed.texto
                                .with_untracked(|t| conta::inserir(t, i, f, &trecho)),
                        );
                    }
                }
                Ok(_) => {}
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    let marcar = move |etiquetas: Value, fixada: bool| {
        let corpo = json!({"etiquetas": etiquetas, "fixada": fixada});
        spawn_local(async move { ed.pedir("marcar", corpo).await });
    };
    let fixada = move || ed.campo("fixada") == true;
    let etiquetas = move || {
        let todas: Vec<String> = itens(&ed.campo("etiquetas")).iter().map(txt).collect();
        todas.join(", ")
    };
    let carregar_versoes = move || {
        let caminho = format!("{BASE}/paginas/{}/versoes", ed.id());
        spawn_local(async move {
            match http::get_json_detalhado::<Value>(&caminho).await {
                Ok(v) => {
                    let _ = versoes.try_set(itens(&v["versoes"]));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    let botao = move |rotulo: &'static str, acao: Acao| {
        view! { <button class="btn btn-sm" on:click=move |_| agir(acao)>{rotulo}</button> }
    };
    let notas = move |titulo: &'static str, quais: RwSignal<Vec<Value>>| {
        move || {
            (!quais.with(Vec::is_empty)).then(|| {
                view! {
                    <p class="muted">{titulo} " "
                        {quais.get().into_iter().map(|n| {
                            let id = txt(&n["id"]);
                            view! {
                                <button class="btn btn-sm" on:click=move |_| spawn_local(ed.abrir(id.clone()))>{txt(&n["titulo"])}</button>
                            }
                        }).collect_view()}
                    </p>
                }
            })
        }
    };

    view! {
        <button class="btn btn-sm caderno-voltar" on:click=move |_| spawn_local(ed.fechar())>
            {crate::t!("Voltar às notas", "Back to notes")}
        </button>
        {move || ed.outra.get().map(|id| view! {
            <div class="alert" role="alert">
                {crate::t!("Esta nota mudou em outro lugar. O que você escreveu ficou nesta cópia. ", "This note changed elsewhere. What you wrote is in this copy. ")}
                <button class="btn btn-sm" on:click=move |_| spawn_local(ed.abrir(id.clone()))>{crate::t!("Ver a outra", "See the other one")}</button>
            </div>
        })}
        <input class="input titulo-da-nota" data-teste="caderno-titulo" node_ref=titulo aria-label={crate::t!("Título", "Title")}
            prop:value=move || txt(&ed.campo("titulo"))
            on:change=move |ev| {
                let titulo = event_target_value(&ev);
                spawn_local(async move { ed.pedir("renomear", json!({"titulo": titulo})).await });
            } />
        <div class="caderno-campos">
            <label class="muted">{crate::t!("Caderno", "Notebook")}
                <input class="input" data-teste="caderno-caderno" prop:value=move || conta::caderno_de(&txt(&ed.campo("arquivo"))).to_string()
                    on:change=move |ev| {
                        let caderno = event_target_value(&ev);
                        spawn_local(async move { ed.pedir("mover", json!({"caderno": caderno})).await });
                    } />
            </label>
            <label class="muted">{crate::t!("Etiquetas, separadas por vírgula", "Labels, separated by commas")}
                <input class="input" data-teste="caderno-etiquetas"
                    prop:value=etiquetas
                    on:change=move |ev| marcar(json!(conta::etiquetas(&event_target_value(&ev))), untrack(fixada)) />
            </label>
            <button class="btn btn-sm" on:click=move |_| marcar(untrack(|| ed.campo("etiquetas")), !untrack(fixada))>
                {move || if fixada() { crate::t!("Desafixar", "Unpin") } else { crate::t!("Fixar no topo", "Pin to top") }}
            </button>
            <button class="btn btn-sm" data-teste="caderno-apagar" on:click=move |_| spawn_local(ed.apagar())>{crate::t!("Apagar", "Delete")}</button>
        </div>
        <Ficha ed pedido=da_ficha muda_com=de_quem />
        <div class="timeline-row">
            <span class="caderno-botoes" hidden=move || lendo.get()>
                {botao(crate::t!("Título", "Heading"), Acao::Titulo)}
                {botao(crate::t!("Negrito", "Bold"), Acao::Negrito)}
                {botao(crate::t!("Lista", "List"), Acao::Lista)}
                {botao(crate::t!("Tarefa", "Task"), Acao::Tarefa)}
                <button class="btn btn-sm" on:click=move |_| {
                    if let Some((i, f)) = selecao() {
                        editar(ed.texto.with_untracked(|t| conta::inserir(t, i, f, "[[")));
                        sugerir();
                    }
                }>{crate::t!("Ligar a outra nota", "Link to another note")}</button>
                <button class="btn btn-sm" on:click=move |_| if let Some(c) = escolher.get_untracked() { c.click() }>
                    {crate::t!("Anexar arquivo", "Attach file")}
                </button>
            </span>
            <input type="file" hidden node_ref=escolher data-teste="caderno-arquivo" aria-label={crate::t!("Arquivo para anexar", "File to attach")} on:change=anexar />
            <button class="btn btn-sm" data-teste="caderno-ler" on:click=move |_| lendo.update(|l| *l = !*l)>
                {move || if lendo.get() { crate::t!("Escrever", "Write") } else { crate::t!("Ler", "Read") }}
            </button>
        </div>
        <div class="caderno-escrita">
        {move || (!sugestoes.with(Vec::is_empty)).then(|| view! {
            <div class="runs-list" role="listbox" data-teste="caderno-sugestoes" aria-label={crate::t!("Notas para ligar", "Notes to link")}>
                {sugestoes.get().into_iter().enumerate().map(|(i, s)| view! {
                    <button class="run-item" role="option" class:active=move || marcada.get() == i
                        aria-selected=move || (marcada.get() == i).to_string()
                        on:click={ let s = s.clone(); move |_| completar(&s) }>{txt(&s["titulo"])}</button>
                }).collect_view()}
            </div>
        })}
        <textarea class="input caderno-texto" data-teste="caderno-texto" node_ref=area hidden=move || lendo.get()
            aria-label={crate::t!("Texto da nota", "Note text")}
            placeholder={crate::t!("Escreva aqui. Digite [[ para ligar a outra nota.", "Write here. Type [[ to link to another note.")}
            prop:value=move || ed.texto.get()
            on:input=move |ev| { ed.digitou(event_target_value(&ev)); sugerir(); }
            on:click=move |_| sugerir()
            on:keydown=tecla />
        </div>
        {move || lendo.get().then(|| {
            let html = ed.texto.with(|t| super::chat_panel::markdown_seguro(&conta::ligacoes_para_leitura(t)));
            view! { <div class="chat2-md" data-teste="caderno-leitura" inner_html=html></div> }
        })}
        <p class="muted" role="status" data-teste="caderno-estado">
            {move || match ed.estado.get() {
                Estado::Salvo => crate::t!("Salvo", "Saved").to_string(),
                Estado::Salvando => crate::t!("Salvando…", "Saving…").to_string(),
                Estado::Falhou(motivo) => motivo,
            }}
        </p>
        {notas(crate::t!("Cita:", "Links to:"), ed.cita)}
        {notas(crate::t!("Citada em:", "Linked from:"), ed.citada_por)}
        {move || {
            let anexos = ed.texto.with(|t| conta::anexos(t));
            (!anexos.is_empty()).then(|| view! {
                <p class="muted">{crate::t!("Arquivos:", "Files:")} " "
                    {anexos.into_iter().map(|a| {
                        let nome = a.rsplit('/').next().unwrap_or(&a).to_string();
                        let rotulo = nome.clone();
                        let baixar = move |_| {
                            let (a, nome) = (a.clone(), nome.clone());
                            let dono = untrack(|| txt(&ed.campo("cliente")));
                            spawn_local(async move {
                                let caminho = format!("{BASE}/anexos?caminho={}&cliente={}", url(&a), url(&dono));
                                let r = match http::api_url(&caminho) {
                                    Ok(u) => http::baixar(&u, &nome, "", erro_ao_baixar).await,
                                    Err(e) => Err(e),
                                };
                                if let Err(e) = r {
                                    ed.aviso.set(Some(e));
                                }
                            });
                        };
                        view! { <button class="btn btn-sm" on:click=baixar>{rotulo}</button> }
                    }).collect_view()}
                </p>
            })
        }}
        <button class="btn btn-sm" data-teste="cerebro-ver-mapa"
            on:click=move |_| ver_mapa.run(untrack(|| json!({"id": ed.campo("id"), "titulo": ed.campo("titulo")})))>
            {crate::t!("Ver no mapa", "See on the map")}
        </button>
        // Outra nota, outro histórico: fecha junto.
        {move || { id.get(); view! {
            <RespostasAntigas ed />
            <Fatos ed />
            <Juntar ed />
            <details on:toggle=move |_| carregar_versoes()>
                <summary>{crate::t!("Textos anteriores", "Earlier texts")}</summary>
                <ul data-teste="caderno-versoes">
                    {move || versoes.get().into_iter().skip(1).map(|v| {
                        let quem = if v["autor"] == "pessoa" { crate::t!("você", "you") } else { "zylos" };
                        let para = v["versao"].clone();
                        view! {
                            <li>{data_hora(&txt(&v["quando"]))} " · " {quem} " "
                                <button class="btn btn-sm" on:click=move |_| {
                                    let corpo = json!({"para": para});
                                    spawn_local(async move {
                                        ed.pedir("voltar", corpo).await;
                                        carregar_versoes();
                                    });
                                }>{crate::t!("Voltar a este texto", "Go back to this text")}</button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </details>
        }}}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_ruim_sai_como_veio() {
        assert_eq!(data_hora("ontem"), "ontem");
        assert_eq!(data_hora("2026-12-25"), "25/12/2026");
        assert_eq!(data_hora("2026-12-25T19:40:00Z").len(), 16);
    }
}
