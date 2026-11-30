//! Anexos soltos no chat e na pergunta rápida (F19.B7).
//!
//! Soltar arquivos na janela envia cada um para `POST /api/v1/files` na pasta `anexos` (até
//! 10 MB cada, com aviso para o que passar) e mostra uma etiqueta por arquivo acima do campo.
//! Ao mandar a mensagem, a lista vai junto em `executar` (`anexos`), e o gateway copia os
//! arquivos para `anexos/` no espaço da execução. Funciona igual no navegador e no desktop
//! (no desktop o arrastar nativo do Tauri fica desligado para o soltar chegar à página).
//! Pastas ainda não: a página avisa para soltar os arquivos (indexar uma pasta inteira como
//! coleção de documentos depende do F22).

use leptos::prelude::*;
use serde::Serialize;

/// Pasta de `/files` onde os anexos ficam.
pub const PASTA: &str = "anexos";
/// Maior arquivo aceito (o mesmo limite do gateway).
pub const MAX_BYTES: f64 = 10.0 * 1024.0 * 1024.0;
/// Mais anexos numa mensagem (o mesmo limite do gateway).
pub const MAX_ANEXOS: usize = 20;
const MAX_NOME: usize = 80;

/// Um arquivo já guardado no gateway, pronto para ir com a mensagem.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anexo {
    pub folder: String,
    pub name: String,
    /// Nome que a pessoa vê (o original, com acentos).
    #[serde(skip)]
    pub original: String,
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
pub fn checar(nome: &str, bytes: f64, ja_tem: usize) -> Result<(), String> {
    if ja_tem >= MAX_ANEXOS {
        return Err(format!(
            "{nome}: no máximo {MAX_ANEXOS} anexos por mensagem"
        ));
    }
    if bytes > MAX_BYTES {
        return Err(format!(
            "{nome} tem {:.1} MB; o limite é 10 MB por arquivo",
            bytes / (1024.0 * 1024.0)
        ));
    }
    Ok(())
}

/// Texto que fica na conversa junto da mensagem.
pub fn linha_na_conversa(lista: &[Anexo]) -> Option<String> {
    (!lista.is_empty()).then(|| {
        let nomes: Vec<&str> = lista.iter().map(|a| a.original.as_str()).collect();
        format!("Anexos: {}", nomes.join(", "))
    })
}

/// Estado de anexos de um campo de mensagem.
#[derive(Clone, Copy)]
pub struct Anexos {
    pub lista: RwSignal<Vec<Anexo>>,
    pub avisos: RwSignal<Vec<String>>,
    pub enviando: RwSignal<usize>,
    pub por_cima: RwSignal<bool>,
}

impl Anexos {
    pub fn novo() -> Self {
        Self {
            lista: RwSignal::new(Vec::new()),
            avisos: RwSignal::new(Vec::new()),
            enviando: RwSignal::new(0),
            por_cima: RwSignal::new(false),
        }
    }

    /// Tira a lista para mandar com a mensagem (e limpa os avisos).
    pub fn tirar(&self) -> Vec<Anexo> {
        self.avisos.set(Vec::new());
        std::mem::take(&mut *self.lista.write())
    }

    pub fn ocupado(&self) -> bool {
        self.enviando.get() > 0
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
        let Some(dt) = ev.data_transfer() else { return };
        let itens = dt.items();
        let mut pastas = 0usize;
        let mut arquivos = Vec::new();
        for i in 0..itens.length() {
            let Some(item) = itens.get(i) else { continue };
            if item.kind() != "file" {
                continue;
            }
            if item
                .webkit_get_as_entry()
                .ok()
                .flatten()
                .is_some_and(|e| e.is_directory())
            {
                pastas += 1;
                continue;
            }
            if let Ok(Some(f)) = item.get_as_file() {
                arquivos.push(f);
            }
        }
        let mut avisos = Vec::new();
        if pastas > 0 {
            avisos.push(
                "Pastas ainda não podem ser anexadas: abra a pasta e solte os arquivos.".into(),
            );
        }
        let me = *self;
        let mut fila = 0;
        for f in arquivos {
            let nome = f.name();
            let ja = self.lista.with_untracked(Vec::len) + self.enviando.get_untracked() + fila;
            if let Err(a) = checar(&nome, f.size(), ja) {
                avisos.push(a);
                continue;
            }
            fila += 1;
            me.enviando.update(|n| *n += 1);
            leptos::task::spawn_local(async move {
                match enviar(f).await {
                    Ok(a) => me.lista.update(|l| l.push(a)),
                    Err(e) => me.avisos.update(|v| v.push(format!("{nome}: {e}"))),
                }
                me.enviando.update(|n| *n = n.saturating_sub(1));
            });
        }
        if !avisos.is_empty() {
            self.avisos.update(|v| v.extend(avisos));
        }
    }
}

impl Default for Anexos {
    fn default() -> Self {
        Self::novo()
    }
}

#[cfg(target_arch = "wasm32")]
async fn enviar(f: web_sys::File) -> Result<Anexo, String> {
    let original = f.name();
    let name = nome_seguro(&original, js_sys::Date::now() as u64);
    let enc = |t: &str| String::from(js_sys::encode_uri_component(t));
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/files?folder={}&name={}",
        enc(PASTA),
        enc(&name)
    ))?;
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .body(f)
        .map_err(|e| format!("não deu para enviar: {e}"))?
        .send()
        .await
        .map_err(|e| format!("sem conexão com o gateway: {e}"))?;
    match resp.status() {
        201 => Ok(Anexo {
            folder: PASTA.into(),
            name,
            original,
        }),
        413 => Err("passa de 10 MB".into()),
        401 | 403 => Err("sem permissão: entre de novo no cockpit".into()),
        s => Err(format!("o gateway recusou (erro {s})")),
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
                    <i class="ph ph-paperclip" aria-hidden="true"></i>
                    {a.original.clone()}
                    <button class="btn btn-sm" aria-label=format!("Tirar {}", a.original)
                        style="padding:0 4px;border:none;background:none;cursor:pointer"
                        on:click=move |_| estado.lista.update(|l| { if i < l.len() { l.remove(i); } })>
                        <i class="ph ph-x" aria-hidden="true"></i>
                    </button>
                </span>
            }).collect_view()}
            {move || (estado.enviando.get() > 0).then(|| view! {
                <span style="font-size:12px;color:var(--ink-2)">{format!("enviando {}…", estado.enviando.get())}</span>
            })}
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
                "Solte para anexar"
            </div>
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(checar("a", 1024.0, 0).is_ok());
        assert!(checar("a", MAX_BYTES + 1.0, 0)
            .unwrap_err()
            .contains("10 MB"));
        assert!(checar("a", 1.0, MAX_ANEXOS).unwrap_err().contains("20"));
    }

    #[test]
    fn linha_na_conversa_lista_os_nomes_originais() {
        let a = |o: &str| Anexo {
            folder: PASTA.into(),
            name: "x".into(),
            original: o.into(),
        };
        assert_eq!(linha_na_conversa(&[]), None);
        assert_eq!(
            linha_na_conversa(&[a("notas.csv"), a("relatório.pdf")]).unwrap(),
            "Anexos: notas.csv, relatório.pdf"
        );
    }
}
