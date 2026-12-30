//! Anexos soltos no chat e na pergunta rápida (F19.B7).
//!
//! Soltar arquivos na janela, ou escolher pelo clipe, envia cada um para a pasta `anexos` por
//! `envio_retomavel.rs` (até o limite que o gateway manda no contrato, com aviso para o
//! que passar) e mostra uma etiqueta por arquivo acima do campo.
//! Ao mandar a mensagem, a lista vai junto em `executar` (`anexos`), e o gateway copia os
//! arquivos para `anexos/` no espaço da execução. Funciona igual no navegador e no desktop
//! (no desktop o arrastar nativo do Tauri fica desligado para o soltar chegar à página).
//!
//! Pastas: uma pasta pequena (até 5 arquivos, todos dentro do limite) vira anexos, um por
//! arquivo. Uma pasta maior pergunta "indexar como coleção de documentos?": os arquivos que o
//! índice lê (texto, Markdown, HTML, DOCX, PDF, código) vão para
//! `POST /api/v1/documentos/colecoes/<pasta>/documentos`, e a coleção vira uma etiqueta que
//! segue com a mensagem em `executar` (`colecoes`), para o agente buscar com
//! `documentos.buscar`.

use leptos::prelude::*;
use serde::Serialize;

use crate::contrato::Limites;

/// Pasta de `/files` onde os anexos ficam.
pub const PASTA: &str = "anexos";
const MAX_NOME: usize = 80;
/// Pasta com até tantos arquivos vira anexos; mais que isso pergunta se indexa.
pub const PASTA_PEQUENA: usize = 5;
/// Mais entradas lidas de uma pasta solta (o resto fica de fora, com aviso).
pub const MAX_ITENS_PASTA: usize = 2000;

/// Um arquivo já guardado no gateway, pronto para ir com a mensagem.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anexo {
    pub folder: String,
    pub name: String,
    /// Nome que a pessoa vê (o original, com acentos).
    #[serde(skip)]
    pub original: String,
    /// `Some(documentos)`: não é arquivo, é a coleção de documentos `name`, já indexada.
    #[serde(skip)]
    pub colecao: Option<usize>,
}

impl Anexo {
    pub fn arquivo(name: String, original: String) -> Self {
        Anexo {
            folder: PASTA.into(),
            name,
            original,
            colecao: None,
        }
    }

    pub fn colecao(nome: String, documentos: usize) -> Self {
        Anexo {
            folder: String::new(),
            name: nome.clone(),
            original: nome,
            colecao: Some(documentos),
        }
    }
}

/// Corpo do `executar`: os arquivos em `anexos` e as coleções em `colecoes` (só quando há,
/// para um gateway sem coleções continuar aceitando o pedido).
/// Modo de permissão no começo da mensagem (37.4): `/plano faça X` ou `/modo manual faça X`.
/// Devolve o modo (em minúsculas, `-` vira `_`) e o resto da mensagem; sem comando, `None`
/// e a mensagem inteira. Quem confere se o modo existe é o gateway.
pub fn separar_modo(texto: &str) -> (Option<String>, &str) {
    let t = texto.trim_start();
    let (cmd, resto) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
    match cmd {
        // Sem tarefa depois do modo, a mensagem segue como texto: senão o cockpit iniciaria
        // uma execução com tarefa vazia.
        "/plano" if resto.trim().is_empty() => (None, texto),
        "/plano" => (Some("plano".into()), resto.trim_start()),
        "/modo" => {
            let resto = resto.trim_start();
            let (m, depois) = resto.split_once(char::is_whitespace).unwrap_or((resto, ""));
            if m.is_empty() || depois.trim().is_empty() {
                return (None, texto);
            }
            (
                Some(m.to_lowercase().replace('-', "_")),
                depois.trim_start(),
            )
        }
        _ => (None, texto),
    }
}

/// Objetivo com condição de término (37.8): `/objetivo condição` ou
/// `/objetivo condição :: o que fazer`. Devolve (condição, tarefa). Sem `::`, a tarefa é
/// trabalhar até cumprir a condição. Sem o comando (ou sem condição), `None`.
pub fn separar_objetivo(texto: &str) -> Option<(String, String)> {
    let t = texto.trim_start();
    let (cmd, resto) = t.split_once(char::is_whitespace)?;
    if !matches!(cmd, "/objetivo" | "/goal") {
        return None;
    }
    let resto = resto.trim();
    let (condicao, tarefa) = match resto.split_once("::") {
        Some((c, t)) => (c.trim(), t.trim().to_string()),
        None => (
            resto,
            format!("Trabalhe até cumprir esta condição, e comprove com as ferramentas: {resto}"),
        ),
    };
    if condicao.is_empty() || tarefa.is_empty() {
        return None;
    }
    Some((condicao.to_string(), tarefa))
}

pub fn corpo_executar(tarefa: &str, lista: &[Anexo]) -> serde_json::Value {
    let (modo, tarefa) = separar_modo(tarefa);
    let objetivo = separar_objetivo(tarefa);
    let tarefa = objetivo.as_ref().map(|(_, t)| t.as_str()).unwrap_or(tarefa);
    let arquivos: Vec<&Anexo> = lista.iter().filter(|a| a.colecao.is_none()).collect();
    let colecoes: Vec<&str> = lista
        .iter()
        .filter(|a| a.colecao.is_some())
        .map(|a| a.name.as_str())
        .collect();
    let mut corpo = serde_json::json!({ "tarefa": tarefa, "anexos": arquivos });
    if !colecoes.is_empty() {
        corpo["colecoes"] = serde_json::json!(colecoes);
    }
    if let Some(m) = modo {
        corpo["modo"] = serde_json::json!(m);
    }
    if let Some((c, _)) = objetivo {
        corpo["objetivo"] = serde_json::json!(c);
    }
    corpo
}

/// Subpastas que nunca entram (escondidas, dependências e saídas de build).
pub fn pular_pasta(nome: &str) -> bool {
    nome.starts_with('.')
        || matches!(
            nome,
            "node_modules" | "target" | "__pycache__" | "dist" | "build" | "venv" | "vendor"
        )
}

/// O índice de documentos lê este arquivo? (pela extensão)
pub fn indexavel(nome: &str) -> bool {
    let Some((_, ext)) = nome.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown"
            | "txt"
            | "text"
            | "rst"
            | "adoc"
            | "org"
            | "html"
            | "htm"
            | "xhtml"
            | "docx"
            | "pdf"
            | "xlsx"
            | "xlsm"
            | "pptx"
            | "csv"
            | "tsv"
            | "json"
            | "xml"
            | "yaml"
            | "yml"
            | "toml"
            | "ini"
            | "log"
            | "rs"
            | "py"
            | "js"
            | "ts"
            | "tsx"
            | "jsx"
            | "go"
            | "java"
            | "kt"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "cs"
            | "rb"
            | "php"
            | "sh"
            | "ps1"
            | "sql"
            | "css"
            | "swift"
    )
}

/// O que fazer com uma pasta solta, dados os arquivos (caminho relativo, bytes).
#[derive(Debug, Clone, PartialEq)]
pub enum Decisao {
    /// Pequena: cada arquivo vira um anexo.
    Anexar,
    /// Grande: pergunta se indexa os `indexaveis` como coleção.
    Perguntar { indexaveis: usize },
    /// Nada a fazer; o aviso diz por quê.
    Nada(String),
}

pub fn decidir(lim: &Limites, pasta: &str, arquivos: &[(String, f64)], ja_tem: usize) -> Decisao {
    if arquivos.is_empty() {
        return Decisao::Nada(crate::tf!(
            "a pasta {pasta} está vazia",
            "the folder {pasta} is empty"
        ));
    }
    if arquivos.len() <= PASTA_PEQUENA
        && ja_tem + arquivos.len() <= lim.anexos_max
        && arquivos.iter().all(|(_, b)| *b <= lim.anexo_max_bytes)
    {
        return Decisao::Anexar;
    }
    let indexaveis = arquivos
        .iter()
        .filter(|(n, b)| indexavel(n) && *b <= lim.documento_max_bytes)
        .count();
    if indexaveis == 0 {
        return Decisao::Nada(crate::tf!("a pasta {pasta} tem {} arquivos, mas nenhum que o índice de documentos leia (texto, Markdown, HTML, DOCX, PDF ou código)", "the folder {pasta} has {} files, but none that the document index reads (text, Markdown, HTML, DOCX, PDF or code)",
            arquivos.len()
        ));
    }
    Decisao::Perguntar { indexaveis }
}

/// Por que documentos que o índice sabe ler ficaram fora da coleção: passam do limite dele.
pub fn aviso_grandes(lim: &Limites, arquivos: &[(String, f64)]) -> Option<String> {
    let grandes: Vec<&str> = arquivos
        .iter()
        .filter(|(n, b)| indexavel(n) && *b > lim.documento_max_bytes)
        .map(|(n, _)| n.as_str())
        .collect();
    if grandes.is_empty() {
        return None;
    }
    let max = crate::contrato::mb(lim.documento_max_bytes);
    let mut nomes = grandes[..grandes.len().min(3)].join(", ");
    if grandes.len() > 3 {
        nomes.push_str(", …");
    }
    Some(crate::tf!(
        "ficam fora da coleção por passar de {max} ({}): {nomes}",
        "left out of the collection for being over {max} ({}): {nomes}",
        grandes.len()
    ))
}

/// Nome da coleção para a pasta: o nome dela, sem caracteres de controle, até 100 letras.
pub fn nome_colecao(pasta: &str) -> String {
    let limpo: String = pasta
        .chars()
        .filter(|c| !c.is_control())
        .take(100)
        .collect();
    let limpo = limpo.trim();
    if limpo.is_empty() {
        "pasta".into()
    } else {
        limpo.to_string()
    }
}

/// Pasta grande à espera da resposta da pessoa.
#[derive(Debug, Clone, PartialEq)]
pub struct PastaSolta {
    pub nome: String,
    pub total: usize,
    pub indexaveis: usize,
    /// A leitura parou em [`MAX_ITENS_PASTA`].
    pub cortada: bool,
}

/// Nome aceito pelo `/files` (letras sem acento, dígitos, `.`, `_`, `-`, espaço), com um
/// carimbo na frente para dois "relatorio.pdf" não brigarem. A extensão é mantida.
pub fn nome_seguro(original: &str, carimbo: u64) -> String {
    let limpo: String = original
        .chars()
        .map(|c| {
            let c = sem_acento(c);
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let limpo = limpo.trim_matches(|c| c == '.' || c == ' ');
    let limpo = if limpo.is_empty() { "arquivo" } else { limpo };
    // Corta pelo começo do nome, nunca pela extensão.
    let (base, ext) = match limpo.rsplit_once('.') {
        Some((b, e)) if !b.is_empty() && e.len() <= 10 => (b, format!(".{e}")),
        _ => (limpo, String::new()),
    };
    let espaco = MAX_NOME.saturating_sub(ext.len());
    let base: String = base.chars().take(espaco).collect();
    format!("{carimbo}-{}{ext}", base.trim_end())
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        o => o,
    }
}

/// O arquivo pode ir? `Err` traz o aviso em palavras.
pub fn checar(lim: &Limites, nome: &str, bytes: f64, ja_tem: usize) -> Result<(), String> {
    if ja_tem >= lim.anexos_max {
        let max = lim.anexos_max;
        return Err(crate::tf!(
            "{nome}: no máximo {max} anexos por mensagem",
            "{nome}: at most {max} attachments per message"
        ));
    }
    if bytes > lim.anexo_max_bytes {
        let max = crate::contrato::mb(lim.anexo_max_bytes);
        return Err(crate::tf!(
            "{nome} tem {:.1} MB; o limite é {max} por arquivo",
            "{nome} has {:.1} MB; the limit is {max} per file",
            bytes / (1024.0 * 1024.0)
        ));
    }
    Ok(())
}

/// Texto que fica na conversa junto da mensagem.
pub fn linha_na_conversa(lista: &[Anexo]) -> Option<String> {
    (!lista.is_empty()).then(|| {
        let nomes: Vec<String> = lista
            .iter()
            .map(|a| match a.colecao {
                Some(d) => crate::tf!(
                    "coleção {} ({d} documentos)",
                    "collection {} ({d} documents)",
                    a.original
                ),
                None => a.original.clone(),
            })
            .collect();
        crate::tf!("Anexos: {}", "Attachments: {}", nomes.join(", "))
    })
}

/// Estado de anexos de um campo de mensagem.
#[derive(Clone, Copy)]
pub struct Anexos {
    pub lista: RwSignal<Vec<Anexo>>,
    pub avisos: RwSignal<Vec<String>>,
    pub enviando: RwSignal<usize>,
    pub por_cima: RwSignal<bool>,
    /// Pasta grande esperando "indexar?".
    pub pasta: RwSignal<Option<PastaSolta>>,
    /// Indexando: (feitos, total).
    pub indexando: RwSignal<Option<(usize, usize)>>,
    /// Quanto do arquivo já chegou (0 a 1). Só vale com um envio aberto: com vários, eles se
    /// misturam aqui, e a tela mostra só quantos são.
    pub andamento: RwSignal<f64>,
    #[cfg(target_arch = "wasm32")]
    arquivos_pasta: StoredValue<Vec<(String, web_sys::File)>, leptos::prelude::LocalStorage>,
}

impl Anexos {
    pub fn novo() -> Self {
        Self {
            lista: RwSignal::new(Vec::new()),
            avisos: RwSignal::new(Vec::new()),
            enviando: RwSignal::new(0),
            por_cima: RwSignal::new(false),
            pasta: RwSignal::new(None),
            indexando: RwSignal::new(None),
            andamento: RwSignal::new(0.0),
            #[cfg(target_arch = "wasm32")]
            arquivos_pasta: StoredValue::new_local(Vec::new()),
        }
    }

    /// Ainda enviando ou indexando (a mensagem espera).
    pub fn ocupado_agora(&self) -> bool {
        self.enviando.get_untracked() > 0 || self.indexando.get_untracked().is_some()
    }

    /// "Agora não" na pergunta da pasta.
    pub fn esquecer_pasta(&self) {
        self.pasta.set(None);
        #[cfg(target_arch = "wasm32")]
        self.arquivos_pasta.set_value(Vec::new());
    }

    /// Tira a lista para mandar com a mensagem (e limpa os avisos).
    pub fn tirar(&self) -> Vec<Anexo> {
        self.avisos.set(Vec::new());
        std::mem::take(&mut *self.lista.write())
    }

    pub fn ocupado(&self) -> bool {
        self.enviando.get() > 0 || self.indexando.get().is_some()
    }

    /// `dragover`/`dragenter`: aceita o soltar e acende a zona.
    pub fn arrastando(&self, ev: &web_sys::DragEvent) {
        ev.prevent_default();
        self.por_cima.set(true);
    }

    pub fn saiu(&self) {
        self.por_cima.set(false);
    }

    /// `drop`: envia cada arquivo e avisa o que ficou de fora.
    pub fn soltou(&self, ev: &web_sys::DragEvent) {
        ev.prevent_default();
        self.por_cima.set(false);
        #[cfg(target_arch = "wasm32")]
        self.soltou_navegador(ev);
    }

    #[cfg(target_arch = "wasm32")]
    fn soltou_navegador(&self, ev: &web_sys::DragEvent) {
        use wasm_bindgen::JsCast;
        let Some(dt) = ev.data_transfer() else { return };
        let itens = dt.items();
        let mut pastas = Vec::new();
        let mut arquivos = Vec::new();
        for i in 0..itens.length() {
            let Some(item) = itens.get(i) else { continue };
            if item.kind() != "file" {
                continue;
            }
            if let Some(e) = item
                .webkit_get_as_entry()
                .ok()
                .flatten()
                .filter(|e| e.is_directory())
            {
                pastas.push(e.unchecked_into::<web_sys::FileSystemDirectoryEntry>());
                continue;
            }
            if let Ok(Some(f)) = item.get_as_file() {
                let nome = f.name();
                arquivos.push((nome, f));
            }
        }
        let mut avisos = Vec::new();
        if pastas.len() > 1 {
            avisos.push(
                crate::t!("Solte uma pasta por vez.", "Drop one folder at a time.").to_string(),
            );
        } else if let Some(p) = pastas.pop() {
            if self.pasta.get_untracked().is_some() || self.indexando.get_untracked().is_some() {
                avisos.push(
                    crate::t!(
                        "Espere a pasta anterior terminar.",
                        "Wait for the previous folder to finish."
                    )
                    .to_string(),
                );
            } else {
                let me = *self;
                me.enviando.update(|n| *n += 1);
                leptos::task::spawn_local(async move {
                    me.pasta_solta(p).await;
                    me.enviando.update(|n| *n = n.saturating_sub(1));
                });
            }
        }
        avisos.extend(self.anexar_arquivos(arquivos));
        if !avisos.is_empty() {
            self.avisos.update(|v| v.extend(avisos));
        }
    }

    /// Envia cada arquivo como anexo; devolve os avisos do que ficou de fora.
    #[cfg(target_arch = "wasm32")]
    fn anexar_arquivos(&self, arquivos: Vec<(String, web_sys::File)>) -> Vec<String> {
        let me = *self;
        let mut avisos = Vec::new();
        let mut fila = 0;
        for (nome, f) in arquivos {
            let ja = self.lista.with_untracked(Vec::len) + self.enviando.get_untracked() + fila;
            if let Err(a) = checar(&crate::contrato::limites(), &nome, f.size(), ja) {
                avisos.push(a);
                continue;
            }
            fila += 1;
            me.enviando.update(|n| *n += 1);
            leptos::task::spawn_local(async move {
                match enviar(f, nome.clone(), |p| me.andamento.set(p)).await {
                    Ok(a) => me.lista.update(|l| l.push(a)),
                    Err(e) => me.avisos.update(|v| v.push(format!("{nome}: {e}"))),
                }
                me.andamento.set(0.0);
                me.enviando.update(|n| *n = n.saturating_sub(1));
            });
        }
        avisos
    }

    /// Lê a pasta solta e decide: anexa (pequena), pergunta (grande) ou avisa.
    #[cfg(target_arch = "wasm32")]
    async fn pasta_solta(&self, raiz: web_sys::FileSystemDirectoryEntry) {
        use wasm_bindgen::JsCast;
        let nome = raiz.unchecked_ref::<web_sys::FileSystemEntry>().name();
        let (arquivos, cortada) = match percorrer(raiz).await {
            Ok(r) => r,
            Err(e) => {
                self.avisos.update(|v| {
                    v.push(crate::tf!(
                        "não deu para ler a pasta {nome}: {e}",
                        "could not read the folder {nome}: {e}"
                    ))
                });
                return;
            }
        };
        let tamanhos: Vec<(String, f64)> = arquivos
            .iter()
            .map(|(n, f)| (n.clone(), f.size()))
            .collect();
        let ja = self.lista.with_untracked(Vec::len);
        let lim = crate::contrato::limites();
        let decisao = decidir(&lim, &nome, &tamanhos, ja);
        if decisao != Decisao::Anexar {
            if let Some(aviso) = aviso_grandes(&lim, &tamanhos) {
                self.avisos.update(|v| v.push(aviso));
            }
        }
        match decisao {
            Decisao::Anexar => {
                let com_pasta = arquivos
                    .into_iter()
                    .map(|(n, f)| (format!("{nome}/{n}"), f))
                    .collect();
                let avisos = self.anexar_arquivos(com_pasta);
                if !avisos.is_empty() {
                    self.avisos.update(|v| v.extend(avisos));
                }
            }
            Decisao::Perguntar { indexaveis } => {
                let total = arquivos.len();
                self.arquivos_pasta.set_value(arquivos);
                self.pasta.set(Some(PastaSolta {
                    nome,
                    total,
                    indexaveis,
                    cortada,
                }));
            }
            Decisao::Nada(aviso) => self.avisos.update(|v| v.push(aviso)),
        }
    }

    /// "Indexar" na pergunta da pasta: manda os arquivos que o índice lê para a coleção e
    /// deixa a coleção como etiqueta da mensagem.
    pub fn indexar_pasta(&self) {
        let Some(p) = self.pasta.get_untracked() else {
            return;
        };
        self.pasta.set(None);
        #[cfg(target_arch = "wasm32")]
        {
            let arquivos: Vec<(String, web_sys::File)> = self
                .arquivos_pasta
                .try_update_value(std::mem::take)
                .unwrap_or_default()
                .into_iter()
                .filter(|(n, f)| {
                    indexavel(n) && f.size() <= crate::contrato::limites().documento_max_bytes
                })
                .collect();
            let me = *self;
            let col = nome_colecao(&p.nome);
            let total = arquivos.len();
            me.indexando.set(Some((0, total)));
            leptos::task::spawn_local(async move {
                let mut ok = 0usize;
                let mut falhas = Vec::new();
                for (i, (nome, f)) in arquivos.into_iter().enumerate() {
                    match indexar(&col, &nome, f).await {
                        Ok(()) => ok += 1,
                        Err(e) => falhas.push(format!("{nome}: {e}")),
                    }
                    me.indexando.set(Some((i + 1, total)));
                }
                if ok > 0 {
                    me.lista.update(|l| l.push(Anexo::colecao(col.clone(), ok)));
                }
                if !falhas.is_empty() {
                    let mut aviso = crate::tf!(
                        "{} de {total} arquivos não entraram na coleção {col}",
                        "{} of {total} files did not get into the collection {col}",
                        falhas.len()
                    );
                    for f in falhas.iter().take(3) {
                        aviso.push_str(&format!("; {f}"));
                    }
                    me.avisos.update(|v| v.push(aviso));
                }
                me.indexando.set(None);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = p;
    }
}

/// Promessa de uma API com callbacks de sucesso e erro.
#[cfg(target_arch = "wasm32")]
async fn prometido(
    chamar: impl FnOnce(&js_sys::Function, &js_sys::Function) -> Result<(), wasm_bindgen::JsValue>,
) -> Result<wasm_bindgen::JsValue, String> {
    let mut chamar = Some(chamar);
    let p = js_sys::Promise::new(&mut |ok, erro| {
        if let Some(c) = chamar.take() {
            if let Err(e) = c(&ok, &erro) {
                let _ = erro.call1(&wasm_bindgen::JsValue::NULL, &e);
            }
        }
    });
    wasm_bindgen_futures::JsFuture::from(p)
        .await
        .map_err(|e| format!("{e:?}"))
}

/// Arquivos da pasta (caminho relativo, arquivo), sem as subpastas de [`pular_pasta`], até
/// [`MAX_ITENS_PASTA`] entradas; `true` = parou no limite.
#[cfg(target_arch = "wasm32")]
async fn percorrer(
    raiz: web_sys::FileSystemDirectoryEntry,
) -> Result<(Vec<(String, web_sys::File)>, bool), String> {
    use wasm_bindgen::JsCast;
    let mut pilha = vec![(String::new(), raiz)];
    let mut arquivos = Vec::new();
    let mut vistos = 0usize;
    while let Some((prefixo, dir)) = pilha.pop() {
        let leitor = dir.create_reader();
        loop {
            let lote =
                prometido(|ok, erro| leitor.read_entries_with_callback_and_callback(ok, erro))
                    .await?;
            let lote = js_sys::Array::from(&lote);
            if lote.length() == 0 {
                break;
            }
            for e in lote.iter() {
                vistos += 1;
                if vistos > MAX_ITENS_PASTA {
                    return Ok((arquivos, true));
                }
                let e: web_sys::FileSystemEntry = e.unchecked_into();
                let nome = e.name();
                if e.is_directory() {
                    if !pular_pasta(&nome) {
                        pilha.push((format!("{prefixo}{nome}/"), e.unchecked_into()));
                    }
                } else if e.is_file() && !nome.starts_with('.') {
                    let fe: web_sys::FileSystemFileEntry = e.unchecked_into();
                    let f = prometido(|ok, erro| {
                        fe.file_with_callback_and_callback(ok, erro);
                        Ok(())
                    })
                    .await?;
                    arquivos.push((format!("{prefixo}{nome}"), f.unchecked_into()));
                }
            }
        }
    }
    Ok((arquivos, false))
}

/// Manda um arquivo para a coleção `col` do índice de documentos.
#[cfg(target_arch = "wasm32")]
async fn indexar(col: &str, nome: &str, f: web_sys::File) -> Result<(), String> {
    use base64::Engine;
    let buf = wasm_bindgen_futures::JsFuture::from(f.array_buffer())
        .await
        .map_err(|e| crate::tf!("não deu para ler: {e:?}", "could not read: {e:?}"))?;
    let bytes = js_sys::Uint8Array::new(&buf).to_vec();
    let corpo = serde_json::json!({
        "nome": nome,
        "base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        "origem": "soltar",
    });
    let enc = |t: &str| String::from(js_sys::encode_uri_component(t));
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/documentos/colecoes/{}/documentos",
        enc(col)
    ))?;
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body(corpo.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| {
            crate::tf!(
                "sem conexão com o gateway: {e}",
                "no connection to the gateway: {e}"
            )
        })?;
    match resp.status() {
        200 | 201 => Ok(()),
        401 | 403 => Err(crate::t!("sem permissão", "no permission").into()),
        s => {
            let v: serde_json::Value = resp.json().await.unwrap_or_default();
            Err(v["detail"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| crate::tf!("erro {s}", "error {s}")))
        }
    }
}

impl Default for Anexos {
    fn default() -> Self {
        Self::novo()
    }
}

#[cfg(target_arch = "wasm32")]
async fn enviar(
    f: web_sys::File,
    original: String,
    andamento: impl Fn(f64),
) -> Result<Anexo, String> {
    let name = nome_seguro(&original, js_sys::Date::now() as u64);
    let name = super::envio_retomavel::enviar(&f, PASTA, name, andamento).await?;
    Ok(Anexo::arquivo(name, original))
}

/// Escolher arquivos: no celular não dá para arrastar.
#[component]
pub fn BotaoAnexar(estado: Anexos) -> impl IntoView {
    let campo = NodeRef::<leptos::html::Input>::new();
    let escolheu = move |_| {
        #[cfg(target_arch = "wasm32")]
        if let Some(c) = campo.get_untracked() {
            let arquivos = c
                .files()
                .map(|l| (0..l.length()).filter_map(|i| l.get(i)).collect::<Vec<_>>())
                .unwrap_or_default();
            // Limpa para o mesmo arquivo poder ser escolhido de novo.
            c.set_value("");
            let avisos =
                estado.anexar_arquivos(arquivos.into_iter().map(|f| (f.name(), f)).collect());
            estado.avisos.update(|v| v.extend(avisos));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = estado;
    };
    view! {
        <input type="file" multiple node_ref=campo style="display:none" data-teste="anexar" on:change=escolheu />
        <button type="button" class="chat-ditado-btn" title=crate::t!("Anexar arquivos", "Attach files")
            aria-label=crate::t!("Anexar arquivos", "Attach files")
            on:click=move |_| if let Some(c) = campo.get_untracked() { c.click(); }>
            <i class="ph ph-paperclip" aria-hidden="true"></i>
        </button>
    }
}

/// Etiquetas dos anexos, avisos e "enviando…", acima do campo.
#[component]
pub fn ListaAnexos(estado: Anexos) -> impl IntoView {
    view! {
        <div class="anexos" data-teste="anexos" style="display:flex;flex-wrap:wrap;gap:6px;align-items:center">
            {move || estado.lista.get().into_iter().enumerate().map(|(i, a)| view! {
                <span class="anexo" data-teste="anexo"
                    style="display:inline-flex;align-items:center;gap:4px;padding:2px 8px;border:1px solid var(--border);border-radius:9999px;font-size:12px;background:var(--surface)">
                    {match a.colecao {
                        Some(_) => view! { <i class="ph ph-books" aria-hidden="true"></i> }.into_any(),
                        None => view! { <i class="ph ph-paperclip" aria-hidden="true"></i> }.into_any(),
                    }}
                    {match a.colecao {
                        Some(d) => crate::tf!("coleção {} ({d} documentos)", "collection {} ({d} documents)", a.original),
                        None => a.original.clone(),
                    }}
                    <button class="btn btn-sm" aria-label=crate::tf!("Tirar {}", "Remove {}", a.original)
                        style="padding:0 4px;border:none;background:none;cursor:pointer"
                        on:click=move |_| estado.lista.update(|l| { if i < l.len() { l.remove(i); } })>
                        <i class="ph ph-x" aria-hidden="true"></i>
                    </button>
                </span>
            }).collect_view()}
            {move || estado.pasta.get().map(|p| view! {
                <div class="pergunta-pasta" data-teste="pergunta-pasta" role="group"
                    style="display:flex;flex-wrap:wrap;gap:6px;align-items:center;padding:6px 10px;border:1px solid var(--border);border-radius:8px;background:var(--surface);font-size:13px">
                    <i class="ph ph-folder" aria-hidden="true"></i>
                    <span>{crate::tf!("A pasta {} tem {}{} arquivos ({} dá para indexar). Indexar como coleção de documentos?", "The folder {} has {}{} files ({} can be indexed). Index as a document collection?",
                        p.nome,
                        if p.cortada { {crate::t!("mais de ", "more than ")} } else { "" },
                        p.total,
                        p.indexaveis
                    )}</span>
                    <button class="btn btn-sm btn-primary" data-teste="indexar-pasta"
                        on:click=move |_| estado.indexar_pasta()>{crate::t!("Indexar", "Index")}</button>
                    <button class="btn btn-sm" on:click=move |_| estado.esquecer_pasta()>{crate::t!("Agora não", "Not now")}</button>
                </div>
            })}
            {move || estado.indexando.get().map(|(feitos, total)| view! {
                <span style="font-size:12px;color:var(--ink-2)" data-teste="indexando">{crate::tf!("indexando {feitos} de {total}…", "indexing {feitos} of {total}…")}</span>
            })}
            {move || {
                let enviando = estado.enviando.get();
                let parte = estado.andamento.get();
                (enviando > 0).then(|| view! {
                    <span style="font-size:12px;color:var(--ink-2)" data-teste="enviando">{
                        if enviando == 1 && parte > 0.0 {
                            crate::tf!("enviando… {:.0}%", "uploading… {:.0}%", parte * 100.0)
                        } else {
                            crate::tf!("enviando {}…", "uploading {}…", enviando)
                        }
                    }</span>
                })
            }}
            {move || estado.avisos.get().into_iter().map(|a| view! {
                <span class="aviso-anexo" role="status" style="font-size:12px;color:var(--err)">{a}</span>
            }).collect_view()}
        </div>
    }
}

/// Faixa que aparece enquanto um arquivo é arrastado por cima.
#[component]
pub fn SoltarAqui(estado: Anexos) -> impl IntoView {
    move || {
        estado.por_cima.get().then(|| view! {
            <div class="soltar-aqui" aria-hidden="true"
                style="position:absolute;inset:0;display:flex;align-items:center;justify-content:center;background:color-mix(in srgb, var(--paper) 80%, transparent);border:2px dashed var(--ink);border-radius:8px;pointer-events:none;z-index:50;font-weight:600">
                {crate::t!("Solte para anexar", "Drop to attach")}
            </div>
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modo_no_comeco_da_mensagem_vai_para_o_corpo() {
        assert_eq!(
            separar_modo("/plano arrume o README"),
            (Some("plano".into()), "arrume o README")
        );
        assert_eq!(
            separar_modo("  /modo Sem-Perguntar rode os testes"),
            (Some("sem_perguntar".into()), "rode os testes")
        );
        assert_eq!(separar_modo("/modo"), (None, "/modo"));
        assert_eq!(separar_modo("/modo livre"), (None, "/modo livre"));
        assert_eq!(separar_modo("/modo livre   "), (None, "/modo livre   "));
        assert_eq!(separar_modo("/plano"), (None, "/plano"));
        assert_eq!(separar_modo("  /plano  "), (None, "  /plano  "));
        assert_eq!(separar_modo("o /plano no meio"), (None, "o /plano no meio"));
        assert_eq!(separar_modo("/planos"), (None, "/planos"));
    }

    #[test]
    fn objetivo_com_condicao_de_termino() {
        let (c, t) = separar_objetivo("/objetivo os testes passam").unwrap();
        assert_eq!(c, "os testes passam");
        assert!(t.contains("os testes passam"));
        let (c, t) =
            separar_objetivo("/objetivo README com Instalação :: arrume o README").unwrap();
        assert_eq!(
            (c.as_str(), t.as_str()),
            ("README com Instalação", "arrume o README")
        );
        assert_eq!(separar_objetivo("/objetivo"), None);
        assert_eq!(separar_objetivo("/objetivo  :: faça"), None);
        assert_eq!(separar_objetivo("o /objetivo no meio"), None);
        let corpo = corpo_executar("/plano /objetivo tudo verde :: rode os testes", &[]);
        assert_eq!(corpo["modo"], "plano");
        assert_eq!(corpo["objetivo"], "tudo verde");
        assert_eq!(corpo["tarefa"], "rode os testes");
        let c = corpo_executar("/plano faça X", &[]);
        assert_eq!(c["modo"], "plano");
        assert_eq!(c["tarefa"], "faça X");
        assert!(corpo_executar("faça X", &[]).get("modo").is_none());
    }

    #[test]
    fn nome_seguro_tira_acento_e_caractere_ruim_e_mantem_extensao() {
        assert_eq!(
            nome_seguro("relatório final.pdf", 7),
            "7-relatorio final.pdf"
        );
        assert_eq!(nome_seguro("../../etc/passwd", 1), "1-_.._etc_passwd");
        assert_eq!(nome_seguro(".env", 2), "2-env");
        assert_eq!(nome_seguro("???", 3), "3-___");
        assert_eq!(nome_seguro("", 4), "4-arquivo");
        let longo = format!("{}.xlsx", "a".repeat(300));
        let n = nome_seguro(&longo, 5);
        assert!(n.ends_with(".xlsx") && n.len() <= MAX_NOME + 2 + 5, "{n}");
    }

    #[test]
    fn checar_tamanho_e_quantidade() {
        let lim = crate::contrato::exemplo().limites.unwrap();
        assert!(checar(&lim, "a", 1024.0, 0).is_ok());
        assert!(checar(&lim, "a", lim.anexo_max_bytes + 1.0, 0)
            .unwrap_err()
            .contains("10 MB"));
        assert!(checar(&lim, "a", 1.0, 20).unwrap_err().contains("20"));
        // Sem contrato o cockpit não barra: o gateway confere.
        assert!(checar(&Limites::ABERTOS, "a", 1e12, 1000).is_ok());
    }

    #[test]
    fn linha_na_conversa_lista_os_nomes_originais() {
        let a = |o: &str| Anexo::arquivo("x".into(), o.into());
        assert_eq!(linha_na_conversa(&[]), None);
        assert_eq!(
            linha_na_conversa(&[a("notas.csv"), a("relatório.pdf")]).unwrap(),
            "Anexos: notas.csv, relatório.pdf"
        );
        assert_eq!(
            linha_na_conversa(&[a("notas.csv"), Anexo::colecao("Manual".into(), 12)]).unwrap(),
            "Anexos: notas.csv, coleção Manual (12 documentos)"
        );
    }

    #[test]
    fn corpo_separa_arquivos_e_colecoes() {
        let arq = Anexo::arquivo("1-a.csv".into(), "a.csv".into());
        let c = corpo_executar("x", std::slice::from_ref(&arq));
        assert_eq!(
            c,
            serde_json::json!({"tarefa": "x", "anexos": [{"folder": "anexos", "name": "1-a.csv"}]})
        );
        let c = corpo_executar("x", &[arq, Anexo::colecao("Manual do Produto".into(), 3)]);
        assert_eq!(c["anexos"].as_array().unwrap().len(), 1);
        assert_eq!(c["colecoes"], serde_json::json!(["Manual do Produto"]));
    }

    #[test]
    fn pasta_pequena_anexa_grande_pergunta_e_sem_texto_avisa() {
        let lim = crate::contrato::exemplo().limites.unwrap();
        let f = |n: &str, b: f64| (n.to_string(), b);
        let pequena = [f("a.csv", 10.0), f("sub/b.png", 20.0)];
        assert_eq!(decidir(&lim, "p", &pequena, 0), Decisao::Anexar);
        // Pequena, mas não cabe com o que já está anexado: vira pergunta.
        assert_eq!(
            decidir(&lim, "p", &pequena, lim.anexos_max - 1),
            Decisao::Perguntar { indexaveis: 1 }
        );
        // Pequena com um arquivo grande demais para anexo.
        assert_eq!(
            decidir(&lim, "p", &[f("manual.pdf", lim.anexo_max_bytes + 1.0)], 0),
            Decisao::Perguntar { indexaveis: 1 }
        );
        let grande: Vec<(String, f64)> = (0..8)
            .map(|i| f(&format!("docs/{i}.md"), 100.0))
            .chain([
                f("foto.jpg", 100.0),
                f("enorme.txt", lim.documento_max_bytes + 1.0),
            ])
            .collect();
        assert_eq!(
            decidir(&lim, "p", &grande, 0),
            Decisao::Perguntar { indexaveis: 8 }
        );
        assert_eq!(
            aviso_grandes(&lim, &grande).as_deref(),
            Some("ficam fora da coleção por passar de 30 MB (1): enorme.txt")
        );
        let quatro: Vec<(String, f64)> = (0..4).map(|i| f(&format!("{i}.pdf"), 1e9)).collect();
        assert_eq!(
            aviso_grandes(&lim, &quatro).as_deref(),
            Some("ficam fora da coleção por passar de 30 MB (4): 0.pdf, 1.pdf, 2.pdf, …")
        );
        // Arquivo que o índice não lê fica fora por outro motivo.
        assert_eq!(
            aviso_grandes(&lim, &[f("filme.mp4", lim.documento_max_bytes * 9.0)]),
            None
        );
        let fotos: Vec<(String, f64)> = (0..9).map(|i| f(&format!("{i}.jpg"), 1.0)).collect();
        assert!(
            matches!(decidir(&lim, "fotos", &fotos, 0), Decisao::Nada(a) if a.contains("nenhum"))
        );
        assert!(matches!(decidir(&lim, "vazia", &[], 0), Decisao::Nada(a) if a.contains("vazia")));
    }

    #[test]
    fn extensoes_pastas_puladas_e_nome_da_colecao() {
        for n in ["a.md", "B.PDF", "c.docx", "d.rs", "e.html", "f.csv"] {
            assert!(indexavel(n), "{n}");
        }
        for n in ["a.png", "b.zip", "sem_extensao", "c.exe"] {
            assert!(!indexavel(n), "{n}");
        }
        for n in [".git", "node_modules", "target", ".venv"] {
            assert!(pular_pasta(n), "{n}");
        }
        assert!(!pular_pasta("docs"));
        assert_eq!(nome_colecao("  Manual do Produto "), "Manual do Produto");
        assert_eq!(nome_colecao("a\u{7}b"), "ab");
        assert_eq!(nome_colecao("   "), "pasta");
        assert_eq!(nome_colecao(&"x".repeat(300)).chars().count(), 100);
    }
}
