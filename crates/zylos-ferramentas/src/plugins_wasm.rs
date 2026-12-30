//! Plugins portados do Qwen-MM-Plugins (Apache-2.0, F39.109) expostos como ferramentas do agente.
//! Cada plugin é um componente wasm32-wasip2 embutido no binário e roda no sandbox do
//! zylos-sandbox sem rede, sem pastas e com combustível limitado.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Map;
use walkdir::WalkDir;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::Value;
use tokio::task::spawn_blocking;
use tokio_util::sync::CancellationToken;
use tracing::debug;
use zylos_sandbox::plugin_skill::{HostSkill, PluginSkill, COMBUSTIVEL_PADRAO, MEMORIA_PADRAO};

use crate::arquivos;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

/// Host fechado: nenhum plugin tem acesso a rede, e-mail ou qualquer efeito colateral
/// além de mensagens de depuração.
struct HostFechado;

impl HostSkill for HostFechado {
    fn http(&mut self, _metodo: &str, _url: &str, _corpo: &str) -> (u16, String) {
        (403, "rede fechada para plugins".into())
    }

    fn email(&mut self, _de: &str, _para: &[String], _dados: &str) {
        // Sem e-mail no sandbox: chamada ignorada.
    }

    fn log(&mut self, m: &str) {
        debug!(target: "zylos::plugins", "{m}");
    }
}

/// Um plugin wasm embutido no binário, carregado sob demanda e guardado em cache.
pub(crate) struct Pacote {
    nome: &'static str,
    bytes: &'static [u8],
    combustivel: u64,
    memoria: usize,
    carregado: OnceLock<Result<Arc<PluginSkill>, String>>,
}

impl Pacote {
    pub(crate) const fn novo(nome: &'static str, bytes: &'static [u8]) -> Self {
        Self {
            nome,
            bytes,
            combustivel: COMBUSTIVEL_PADRAO,
            memoria: MEMORIA_PADRAO,
            carregado: OnceLock::new(),
        }
    }

    /// Para quem abre documentos inteiros: 2 GB de memória e uns cinco minutos de trabalho.
    pub(crate) const fn grande(nome: &'static str, bytes: &'static [u8]) -> Self {
        Self::novo(nome, bytes).com_limites(400_000_000_000, 2 * 1024 * 1024 * 1024)
    }

    /// Troca os limites de cada chamada, para plugin que recebe arquivo grande.
    pub(crate) const fn com_limites(mut self, combustivel: u64, memoria: usize) -> Self {
        self.combustivel = combustivel;
        self.memoria = memoria;
        self
    }

    /// Carrega o plugin uma única vez; falhas são memorizadas e reapresentadas.
    pub(crate) fn plugin(&self) -> Result<Arc<PluginSkill>, ErroFerramenta> {
        let resultado = self.carregado.get_or_init(|| {
            PluginSkill::carregar(self.bytes)
                .map(|mut plugin| {
                    plugin.combustivel = self.combustivel;
                    plugin.memoria = self.memoria;
                    Arc::new(plugin)
                })
                .map_err(|e| format!("plugin {} inválido: {e}", self.nome))
        });
        match resultado {
            Ok(plugin) => Ok(Arc::clone(plugin)),
            Err(msg) => Err(ErroFerramenta::falhou(msg.clone())),
        }
    }
}

/// Chama uma peça de `Pacote::grande`, que responde com os próprios campos.
pub(crate) async fn chamar_grande(
    pacote: &'static Pacote,
    entrada: &Value,
    cancelar: &CancellationToken,
) -> Result<Value, ErroFerramenta> {
    // A primeira vez compila a peça, o que leva segundos.
    let plugin = spawn_blocking(|| pacote.plugin())
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))??;
    rodar(pacote.nome, plugin, entrada, cancelar).await
}

/// Chama a função pedida no plugin, respeitando o cancelamento da execução.
pub(crate) async fn chamar(
    pacote: &'static Pacote,
    entrada: Value,
    cancelar: &CancellationToken,
) -> Result<Value, ErroFerramenta> {
    rodar(pacote.nome, pacote.plugin()?, &entrada, cancelar)
        .await?
        .get("resultado")
        .cloned()
        .ok_or_else(|| ErroFerramenta::falhou("resposta do plugin sem resultado"))
}

/// Roda um plugin com a entrada dada e devolve o JSON que ele respondeu.
pub(crate) async fn rodar(
    nome: &str,
    plugin: Arc<PluginSkill>,
    entrada: &Value,
    cancelar: &CancellationToken,
) -> Result<Value, ErroFerramenta> {
    let texto = serde_json::to_string(entrada)
        .map_err(|e| ErroFerramenta::falhou(format!("entrada não serializável: {e}")))?;

    let tarefa = spawn_blocking(move || plugin.chamar(&texto, Box::new(HostFechado)));

    let (resultado, _host) = tokio::select! {
        saida = tarefa => saida.map_err(|e| ErroFerramenta::falhou(format!("plugin interrompido: {e}")))?,
        _ = cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
    };

    match resultado {
        Err(e) => Err(ErroFerramenta::falhou(format!("{nome}: {e}"))),
        Ok(Err((tipo, msg))) => Err(ErroFerramenta::falhou(format!("{tipo}: {msg}"))),
        Ok(Ok(json)) => serde_json::from_str(&json).map_err(|e| {
            ErroFerramenta::falhou(format!("resposta do plugin não é JSON válido: {e}"))
        }),
    }
}

/// Converte pixels em tons de cinza 8 bits para um PNG codificado em base64.
fn png_cinza(h: u32, w: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    if (h as usize).checked_mul(w as usize) != Some(pixels.len()) {
        return None;
    }
    let mut dados = Vec::new();
    {
        let mut codificador = png::Encoder::new(&mut dados, w, h);
        codificador.set_color(png::ColorType::Grayscale);
        codificador.set_depth(png::BitDepth::Eight);
        let mut gravador = codificador.write_header().ok()?;
        gravador.write_image_data(pixels).ok()?;
    }
    Some(dados)
}

/// Transforma o resultado do plugin em partes apresentáveis ao usuário.
pub(crate) fn para_partes(resultado: &Value) -> Vec<Parte> {
    match resultado {
        Value::Array(itens) => {
            // Lista mista: cada item é tratado individualmente.
            itens.iter().filter_map(para_partes_item).collect()
        }
        _ => para_partes_item(resultado).into_iter().collect(),
    }
}

fn para_partes_item(item: &Value) -> Option<Parte> {
    match item {
        Value::Object(obj) => match obj.get("type").and_then(Value::as_str) {
            Some("text") => {
                let texto = obj.get("text").and_then(Value::as_str).unwrap_or_default();
                Some(Parte::texto(texto))
            }
            Some("image") => {
                let invalida = || Parte::texto("[imagem inválida]");
                let forma = obj.get("forma").and_then(Value::as_array);
                let forma = match forma {
                    Some(f) if f.len() == 2 => f,
                    _ => return Some(invalida()),
                };
                let (h, w) = match (
                    forma[0].as_i64().and_then(|v| u32::try_from(v).ok()),
                    forma[1].as_i64().and_then(|v| u32::try_from(v).ok()),
                ) {
                    (Some(h), Some(w)) => (h, w),
                    _ => return Some(invalida()),
                };
                let pixels = match obj
                    .get("pixels_b64")
                    .and_then(Value::as_str)
                    .and_then(|s| STANDARD.decode(s).ok())
                {
                    Some(p) => p,
                    None => return Some(invalida()),
                };
                let png = match png_cinza(h, w, &pixels) {
                    Some(p) => p,
                    None => return Some(invalida()),
                };
                Some(Parte::Imagem {
                    mime: "image/png".into(),
                    base64: STANDARD.encode(png),
                })
            }
            _ => {
                // Objeto de verificação (edu): {"saida": str, "codigo": int}.
                if let (Some(saida), Some(codigo)) = (
                    obj.get("saida").and_then(Value::as_str),
                    obj.get("codigo").and_then(Value::as_i64),
                ) {
                    return Some(Parte::texto(format!(
                        "código de saída {}\n{}",
                        codigo, saida
                    )));
                }
                Some(Parte::texto(
                    serde_json::to_string_pretty(item).unwrap_or_default(),
                ))
            }
        },
        Value::String(s) => Some(Parte::texto(s)),
        outro => Some(Parte::texto(
            serde_json::to_string_pretty(outro).unwrap_or_default(),
        )),
    }
}

/// Como a ferramenta embute arquivos da execução na entrada do plugin.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModoArquivo {
    /// Não lê arquivos.
    Nenhum,
    /// Lê um único arquivo opcional ("caminho") e embute como base64.
    NomeB64,
    /// Lê uma pasta opcional ("pasta") de arquivos de texto.
    Pasta,
}

const LIMITE_ARQUIVO_UNICO: u64 = 256 * 1024 * 1024; // 256 MiB
const LIMITE_ARQUIVO_PASTA: u64 = 2 * 1024 * 1024; // 2 MiB por arquivo
const LIMITE_TOTAL_PASTA: u64 = 20 * 1024 * 1024; // 20 MiB no total
const LIMITE_QTD_ARQUIVOS: usize = 2000;

/// O que cada função pede, uma por linha (`nome(campo:tipo, opcional?:tipo)`), tirado das
/// gravações do código original. Função fora da lista só usa `caminho` ou `pasta`.
const ENTRADAS: &str = include_str!("plugins_wasm_entradas.txt");

fn entrada_de(funcao: &str) -> Option<&'static str> {
    ENTRADAS
        .lines()
        .find(|l| l.strip_prefix(funcao).is_some_and(|r| r.starts_with('(')))
}

pub(crate) struct FerramentaPlugin {
    perfil: Perfil,
    funcoes: Vec<(&'static str, &'static Pacote)>,
    modo: ModoArquivo,
}

impl FerramentaPlugin {
    pub(crate) fn nova(
        nome: &str,
        descricao: &str,
        funcoes: Vec<(&'static str, &'static Pacote)>,
        modo: ModoArquivo,
    ) -> Self {
        let nomes: Vec<&str> = funcoes.iter().map(|(n, _)| *n).collect();
        let mut propriedades = Map::new();
        propriedades.insert(
            "funcao".into(),
            serde_json::json!({ "type": "string", "enum": nomes }),
        );
        match modo {
            ModoArquivo::NomeB64 => {
                propriedades.insert("caminho".into(), serde_json::json!({ "type": "string" }));
            }
            ModoArquivo::Pasta => {
                propriedades.insert("pasta".into(), serde_json::json!({ "type": "string" }));
            }
            ModoArquivo::Nenhum => {}
        }
        let esquema = serde_json::json!({
            "type": "object",
            "properties": propriedades,
            "required": ["funcao"],
            "additionalProperties": true,
        });
        let entradas: Vec<&str> = nomes.iter().filter_map(|n| entrada_de(n)).collect();
        let mut descricao = descricao.to_string();
        if !entradas.is_empty() {
            descricao.push_str(&format!(
                " Além de `funcao`, passe os dados que ela pede (`?` = opcional): {}.",
                entradas.join("; ")
            ));
        }
        let mut perfil = Perfil::novo(nome, descricao, esquema, Efeito::Leitura);
        perfil.tempo_limite = Duration::from_secs(120);
        Self {
            perfil,
            funcoes,
            modo,
        }
    }

    fn pacote_de(&self, funcao: &str) -> Option<&'static Pacote> {
        self.funcoes
            .iter()
            .find(|(n, _)| *n == funcao)
            .map(|(_, p)| *p)
    }
}

/// Remove "caminho"/"pasta" dos argumentos, mantendo o resto (inclusive "funcao").
fn entrada_base(argumentos: &Value) -> Value {
    let mut mapa: Map<String, Value> = argumentos.as_object().cloned().unwrap_or_default();
    mapa.remove("caminho");
    mapa.remove("pasta");
    Value::Object(mapa)
}

/// Lê um único arquivo (NomeB64) e embute {"nome", "b64"} na entrada.
fn aplicar_nome_b64(raiz: &Path, mapa: &mut Map<String, Value>) -> Result<(), ErroFerramenta> {
    let Some(Value::String(rel)) = mapa.get("caminho") else {
        return Ok(()); // sem caminho: segue sem arquivo
    };
    let caminho = arquivos::resolver(raiz, rel)?;
    let meta = std::fs::metadata(&caminho).map_err(|e| {
        ErroFerramenta::ArgumentosInvalidos(format!("não foi possível ler '{}': {}", rel, e))
    })?;
    if meta.len() > LIMITE_ARQUIVO_UNICO {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "arquivo '{}' maior que 256 MiB",
            rel
        )));
    }
    let bytes = std::fs::read(&caminho).map_err(|e| {
        ErroFerramenta::ArgumentosInvalidos(format!("não foi possível ler '{}': {}", rel, e))
    })?;
    let nome = caminho
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "arquivo".into());
    mapa.insert(
        "arquivo".into(),
        serde_json::json!({ "nome": nome, "b64": STANDARD.encode(bytes) }),
    );
    Ok(())
}

/// Ignora pastas internas comuns na varredura de pasta.
fn pasta_ignorada(rel: &str) -> bool {
    rel.split('/')
        .any(|p| p == ".git" || p == "node_modules" || p == "target")
}

/// Lê a pasta (Pasta) e embute `{"<rel>": "<conteúdo>"}` na entrada.
fn aplicar_pasta(raiz: &Path, mapa: &mut Map<String, Value>) -> Result<(), ErroFerramenta> {
    let Some(Value::String(rel)) = mapa.get("pasta") else {
        return Ok(());
    };
    let pasta = arquivos::resolver(raiz, rel)?;
    if !pasta.is_dir() {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "'{}' não é uma pasta",
            rel
        )));
    }
    let mut arquivos_mapa: Map<String, Value> = Map::new();
    let mut total: u64 = 0;
    let mut qtd: usize = 0;
    let mut bytes_pendentes: Vec<(String, PathBuf)> = Vec::new();

    for entrada in WalkDir::new(&pasta).follow_links(false).into_iter() {
        let entrada = match entrada {
            Ok(e) => e,
            Err(_) => continue, // ignora entradas ilegíveis
        };
        if !entrada.file_type().is_file() {
            continue;
        }
        let relativo = match entrada.path().strip_prefix(&pasta) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let rel_str = relativo
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if pasta_ignorada(&rel_str) {
            continue;
        }
        qtd += 1;
        if qtd > LIMITE_QTD_ARQUIVOS {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "pasta '{}' tem mais de {} arquivos",
                rel, LIMITE_QTD_ARQUIVOS
            )));
        }
        if let Ok(meta) = entrada.metadata() {
            if meta.len() > LIMITE_ARQUIVO_PASTA {
                continue; // maior que 2 MiB: ignora
            }
            total += meta.len();
        }
        if total > LIMITE_TOTAL_PASTA {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "pasta '{}' passa de {} MiB no total",
                rel,
                LIMITE_TOTAL_PASTA / (1024 * 1024)
            )));
        }
        bytes_pendentes.push((rel_str, entrada.path().to_path_buf()));
    }

    for (rel_str, caminho) in bytes_pendentes {
        let Ok(bytes) = std::fs::read(&caminho) else {
            continue;
        };
        let Ok(conteudo) = String::from_utf8(bytes) else {
            continue;
        }; // não UTF-8: ignora
        arquivos_mapa.insert(rel_str, Value::String(conteudo));
    }

    mapa.insert("arquivos".into(), Value::Object(arquivos_mapa));
    Ok(())
}

/// Troca cada `"pixels_b64"` por `"<omitido>"` para não pesar o rastro em `dados`.
fn limpar_pixels(valor: &Value) -> Value {
    match valor {
        Value::Object(m) => {
            let mut novo = m.clone();
            if novo.contains_key("pixels_b64") {
                novo.insert("pixels_b64".into(), Value::String("<omitido>".into()));
            }
            Value::Object(
                novo.into_iter()
                    .map(|(k, v)| (k, limpar_pixels(&v)))
                    .collect(),
            )
        }
        Value::Array(a) => Value::Array(a.iter().map(limpar_pixels).collect()),
        outro => outro.clone(),
    }
}

#[async_trait]
impl Ferramenta for FerramentaPlugin {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let Some(obj) = argumentos.as_object() else {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "os argumentos devem ser um objeto JSON".into(),
            ));
        };
        let funcao = match obj.get("funcao").and_then(|v| v.as_str()) {
            Some(f) => f.to_string(),
            None => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "campo 'funcao' (string) é obrigatório".into(),
                ));
            }
        };
        let pacote = match self.pacote_de(&funcao) {
            Some(p) => p,
            None => {
                let validas: Vec<&str> = self.funcoes.iter().map(|(n, _)| *n).collect();
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "função '{}' desconhecida; válidas: {}",
                    funcao,
                    validas.join(", ")
                )));
            }
        };

        // Monta a entrada em spawn_blocking quando há leitura de disco.
        let modo = self.modo;
        let entrada = if modo != ModoArquivo::Nenhum {
            let raiz = arquivos::raiz(ctx)?;
            let trabalho = spawn_blocking(move || -> Result<Map<String, Value>, ErroFerramenta> {
                // Copia o mapa inteiro, mantendo "caminho"/"pasta" para a leitura.
                let mut mapa = argumentos.as_object().cloned().unwrap_or_default();
                match modo {
                    ModoArquivo::NomeB64 => aplicar_nome_b64(&raiz, &mut mapa)?,
                    ModoArquivo::Pasta => aplicar_pasta(&raiz, &mut mapa)?,
                    ModoArquivo::Nenhum => {}
                }
                Ok(mapa)
            })
            .await
            .map_err(|_| ErroFerramenta::falhou("tarefa de leitura de arquivos encerrada"))??;
            // "caminho"/"pasta" não vão para o plugin.
            let mut mapa = trabalho;
            mapa.remove("caminho");
            mapa.remove("pasta");
            Value::Object(mapa)
        } else {
            entrada_base(&argumentos)
        };

        let cancelar: CancellationToken = ctx.cancelar.clone();
        let resultado = chamar(pacote, entrada, &cancelar).await?;

        let mut dados = resultado.clone();
        if para_tem_imagem(&resultado) {
            dados = limpar_pixels(&resultado);
        }
        Ok(Saida {
            partes: para_partes(&resultado),
            dados: Some(dados),
            completa: None,
        })
    }
}

/// Verifica (raso) se o resultado contém blocos "image".
fn para_tem_imagem(valor: &Value) -> bool {
    match valor {
        Value::Object(m) => {
            if m.get("type").and_then(|v| v.as_str()) == Some("image") {
                return true;
            }
            m.values().any(para_tem_imagem)
        }
        Value::Array(a) => a.iter().any(para_tem_imagem),
        _ => false,
    }
}

static SHARED: Pacote = Pacote::novo(
    "qwen-mm-shared",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-shared.wasm"),
);
static CORE: Pacote = Pacote::novo(
    "qwen-mm-core",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-core.wasm"),
);
static MHS: Pacote = Pacote::novo(
    "qwen-mm-mhs",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-mhs.wasm"),
);
static NIFTI: Pacote = Pacote::novo(
    "qwen-mm-nifti",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-nifti.wasm"),
);
static EDU: Pacote = Pacote::novo(
    "qwen-mm-edu",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-edu.wasm"),
);
static VIDEO2NOTE: Pacote = Pacote::novo(
    "qwen-mm-video2note",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-video2note.wasm"),
);
static EDU2: Pacote = Pacote::novo(
    "qwen-mm-edu2",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-edu2.wasm"),
);
#[cfg(feature = "navegador")]
static EDU_RENDER: Pacote = Pacote::novo(
    "qwen-mm-edu-render",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-edu-render.wasm"),
);
static EDU3: Pacote = Pacote::novo(
    "qwen-mm-edu3",
    include_bytes!("../../zylos-sandbox/tests/plugins/qwen-mm-edu3.wasm"),
);

const SHARED_FNS: &[&str] = &[
    "smart_resize",
    "norm_to_pixel",
    "budget_to_pixels",
    "compute_dynamic_fps",
    "parse_time",
    "format_timestamp",
    "parse_grounding",
];

const CORE_TEXTO_FNS: &[&str] = &["parse_srt", "parse_vtt", "parse_pages"];

/// Partes puras do omni-video2note (lote 8): amostragem de quadros, quase-duplicatas,
/// limpeza da resposta do modelo Omni e montagem da nota. Rede, ffmpeg e disco ficam no zylos.
const VIDEO2NOTE_FNS: &[&str] = &[
    "rate",
    "bounded_time",
    "uniform_anchor_times",
    "step_window",
    "sample_window_times",
    "fine_sample_times",
    "candidate_times_r1",
    "candidate_times_r2",
    "hamming_distance",
    "histogram_similarity",
    "entropy",
    "are_near_duplicates",
    "has_cjk",
    "section_labels",
    "all_text",
    "plain_evidence",
    "recover_json_object",
    "json_payload",
    "normalize_understanding",
    "normalize_understanding_payload",
    "normalize_schema_payload",
    "validar",
    "build_document",
    "coerce_score",
    "clean_fact",
    "unique_text",
    "deduplicate_events",
];

const MHS_FNS: &[&str] = &[
    "normalize_device_summary",
    "normalize_meta",
    "check_read",
    "check_write",
    "command_accepted",
    "format_number",
    "to_content_blocks",
    "parse_adapter",
    "segment",
];

const NIFTI_FNS: &[&str] = &[
    "metadados",
    "render",
    "resolve_slice_indices",
    "sample_stride",
    "parse_volumes",
    "resolve_intensity",
    "intensity_text",
    "format_number",
];

const EDU_FNS: &[&str] = &[
    "check_asset_mirror",
    "check_no_glass",
    "check_animation_on_timeline",
    "check_chromosome_example",
    "check_katex_cjk",
    "check_scene_coverage",
    "check_caption_overflow",
    "check_composition_format",
    "check_svg_filter_bbox",
    "check_circuit_inventory",
];

const EDU2_FNS: &[&str] = &[
    "check_splint_orientation",
    "check_smooth_curve",
    "check_svg_arrow",
    "check_svg_label_on_figure",
    "check_geometry_verification",
];

const EDU3_FNS: &[&str] = &[
    "check_caption_position",
    "check_caption_safe_zone",
    "check_caption_size",
    "check_cjk_font",
    "check_composition_root_id",
    "check_frac_unrendered",
    "check_katex_escaping",
    "check_no_hidden_content",
    "check_root_compositions",
    "check_scene_layout",
    "check_scene_overflow",
    "check_svg_height_bound",
    "check_svg_label_overlap",
    "check_svg_node_graph",
    "check_svg_transform_anim",
];

// Ferramenta que roda ffprobe e devolve os metadados de mídia via plugin CORE.
struct MidiaInfo {
    perfil: Perfil,
}

impl MidiaInfo {
    fn nova() -> Self {
        let esquema = serde_json::json!({
            "type": "object",
            "properties": {
                "caminho": { "type": "string", "description": "Caminho relativo do arquivo de mídia na pasta da execução" },
                "raw": { "type": "boolean", "description": "Se true, devolve o ffprobe bruto sem normalização" }
            },
            "required": ["caminho"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "multimodal.midia_info",
            "Rodando ffprobe para obter metadados de mídia, como o plugin media_info do Qwen-MM-Plugins. Passe o arquivo em `caminho`.",
            esquema,
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(90);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for MidiaInfo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let caminho_rel = argumentos
            .get("caminho")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                ErroFerramenta::ArgumentosInvalidos("campo `caminho` (string) é obrigatório".into())
            })?;
        let raw = argumentos
            .get("raw")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let raiz = arquivos::raiz(ctx)?;
        let arquivo = arquivos::resolver(&raiz, &caminho_rel)?;
        if !tokio::fs::metadata(&arquivo)
            .await
            .map(|m| m.is_file())
            .unwrap_or(false)
        {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "arquivo não encontrado: {}",
                caminho_rel
            )));
        }

        let ffprobe = crate::video::achar("ffprobe").ok_or_else(|| {
            ErroFerramenta::falhou(
                "ffprobe não encontrado; instale o FFmpeg ou defina ZYLOS_FFPROBE",
            )
        })?;

        // Roda ffprobe com cancelamento e tempo limite de 60 s.
        let mut cmd = tokio::process::Command::new(&ffprobe);
        cmd.args([
            "-v",
            "error",
            "-show_format",
            "-show_streams",
            "-show_chapters",
            "-of",
            "json",
        ])
        .arg(&arquivo)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
        let saida = tokio::select! {
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            r = tokio::time::timeout(Duration::from_secs(60), cmd.output()) => r
                .map_err(|_| ErroFerramenta::falhou("ffprobe excedeu o tempo limite de 60 s"))?
                .map_err(|e| ErroFerramenta::falhou(format!("falha ao executar ffprobe: {}", e)))?,
        };

        let stdout = String::from_utf8_lossy(&saida.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&saida.stderr).trim().to_string();

        let mut entrada = serde_json::json!({
            "funcao": "media_info",
            "path": caminho_rel,
            "raw": raw,
        });
        if saida.status.success() {
            match serde_json::from_str::<Value>(&stdout) {
                Ok(obj @ Value::Object(_)) => {
                    entrada["probe"] = obj;
                }
                Ok(_) => {
                    let msg = if stderr.is_empty() {
                        "unknown error"
                    } else {
                        &stderr
                    };
                    entrada["erro_probe"] = Value::String(format!("ffprobe failed: {}", msg));
                }
                Err(e) => {
                    let msg = if stderr.is_empty() {
                        format!("JSON inválido: {}", e)
                    } else {
                        stderr.clone()
                    };
                    entrada["erro_probe"] = Value::String(format!("ffprobe failed: {}", msg));
                }
            }
        } else {
            let msg = if stderr.is_empty() {
                "unknown error"
            } else {
                &stderr
            };
            entrada["erro_probe"] = Value::String(format!("ffprobe failed: {}", msg));
        }

        let r = chamar(&CORE, entrada, &ctx.cancelar).await?;
        Ok(Saida {
            partes: para_partes(&r),
            dados: Some(r),
            completa: None,
        })
    }
}

/// Lista de ferramentas multimodais fornecidas pelos plugins embutidos.
pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(FerramentaPlugin::nova(
            "multimodal.utilidades",
            "Utilitários de imagem, tempo e grounding portados do Qwen-MM-Plugins: redimensionamento inteligente, coordenadas normalizadas, FPS dinâmico, timestamps e caixas de grounding. Argumentos com os mesmos nomes da função Python original.",
            SHARED_FNS.iter().map(|f| (*f, &SHARED)).collect(),
            ModoArquivo::Nenhum,
        )),
        Arc::new(FerramentaPlugin::nova(
            "multimodal.legendas",
            "Lê legendas SRT/VTT e intervalos de páginas como o Qwen-MM-Plugins.",
            CORE_TEXTO_FNS.iter().map(|f| (*f, &CORE)).collect(),
            ModoArquivo::Nenhum,
        )),
        Arc::new(FerramentaPlugin::nova(
            "multimodal.mhs",
            "Protocolo MHS do Qwen-MM-Plugins: normaliza resumo e metadados de dispositivo, confere leitura e escrita, monta blocos de conteúdo e segmenta.",
            MHS_FNS.iter().map(|f| (*f, &MHS)).collect(),
            ModoArquivo::Nenhum,
        )),
        Arc::new(FerramentaPlugin::nova(
            "multimodal.nifti",
            "Lê imagens médicas NIfTI (.nii, .nii.gz) da pasta da execução: metadados do cabeçalho, fatias em PNG e estatísticas de intensidade, como o plugin nifti do Qwen-MM-Plugins. Passe o arquivo em `caminho`.",
            NIFTI_FNS.iter().map(|f| (*f, &NIFTI)).collect(),
            ModoArquivo::NomeB64,
        )),
        Arc::new(FerramentaPlugin::nova(
            "multimodal.edu_verificar",
            "Verificações de projetos de vídeo educativo (HyperFrames) do Qwen-MM-Plugins: legendas, KaTeX, SVG, composições e cenas. Passe a pasta do projeto em `pasta`; devolve o código de saída e o relatório.",
            EDU_FNS.iter().map(|f| (*f, &EDU))
                .chain(EDU2_FNS.iter().map(|f| (*f, &EDU2)))
                .chain(EDU3_FNS.iter().map(|f| (*f, &EDU3)))
                .collect(),
            ModoArquivo::Pasta,
        )),
        Arc::new(FerramentaPlugin::nova(
            "multimodal.video_nota",
            "Partes puras do omni-video2note do Qwen-MM-Plugins: escolhe os instantes de quadro a amostrar, compara quadros (hash, histograma, entropia) para descartar quase-duplicatas, limpa e normaliza a resposta JSON do modelo de vídeo, remove eventos repetidos e monta a nota final em Markdown. Argumentos com os mesmos nomes da função Python original.",
            VIDEO2NOTE_FNS.iter().map(|f| (*f, &VIDEO2NOTE)).collect(),
            ModoArquivo::Nenhum,
        )),
        Arc::new(MidiaInfo::nova()),
        #[cfg(feature = "navegador")]
        Arc::new(EduRender::nova()),
    ]
}

/// Checks do edu-agent que medem a página renderizada (lote 9): o navegador do zylos mede
/// (`crate::edu_render`) e o plugin `qwen-mm-edu-render` aplica as regras do original.
#[cfg(feature = "navegador")]
struct EduRender {
    perfil: Perfil,
}

#[cfg(feature = "navegador")]
impl EduRender {
    fn nova() -> Self {
        let esquema = serde_json::json!({
            "type": "object",
            "properties": {
                "funcao": {
                    "type": "string",
                    "enum": ["check_scene_fit", "check_render_overlap", "check_smooth_curve_render", "check_circuit_closed", "check_curves_rendered"],
                    "description": "Qual verificação rodar"
                },
                "pasta": { "type": "string", "description": "Pasta do projeto (a `dist`, com compositions/*.html)" }
            },
            "required": ["funcao", "pasta"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "multimodal.edu_verificar_render",
            "Verificações de vídeo educativo (HyperFrames) do Qwen-MM-Plugins que abrem cada cena no Chrome sem janela e medem o resultado: conteúdo cortado pelo quadro 1920x1080, texto coberto por caixas, curvas desenhadas como segmentos retos, circuito com fio solto e linha/curva que some do vídeo renderizado (compara a cena no Chrome com quadros do output.mp4 tirados pelo ffmpeg). Sem Chrome, só a checagem estática do circuito roda. Devolve o código de saída e o relatório.",
            esquema,
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(300);
        Self { perfil }
    }
}

#[cfg(feature = "navegador")]
#[async_trait]
impl Ferramenta for EduRender {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let funcao = argumentos
            .get("funcao")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let check = crate::edu_render::Check::de_funcao(&funcao);
        if check.is_none() && funcao != "check_curves_rendered" {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "função '{funcao}' desconhecida; válidas: check_scene_fit, check_render_overlap, check_smooth_curve_render, check_circuit_closed, check_curves_rendered"
            )));
        }
        let Some(rel) = argumentos.get("pasta").and_then(Value::as_str) else {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "campo `pasta` (string) é obrigatório".into(),
            ));
        };
        let raiz = arquivos::raiz(ctx)?;
        let pasta = arquivos::resolver(&raiz, rel)?;
        let mut mapa = Map::new();
        mapa.insert("funcao".into(), Value::String(funcao.clone()));
        mapa.insert("pasta".into(), Value::String(rel.to_string()));
        let mut mapa = spawn_blocking(move || -> Result<Map<String, Value>, ErroFerramenta> {
            aplicar_pasta(&raiz, &mut mapa)?;
            Ok(mapa)
        })
        .await
        .map_err(|_| ErroFerramenta::falhou("tarefa de leitura de arquivos encerrada"))??;
        mapa.remove("pasta");
        let Some(check) = check else {
            return curvas_renderizadas(mapa, &pasta, ctx).await;
        };

        // O original só chama o Chrome quando há compositions/; sem Chrome, `chrome: false`.
        let exe = zylos_browser::cdp::achar_executavel();
        let comp = pasta.join("compositions");
        let medicao = match &exe {
            Some(exe) if comp.is_dir() => {
                tokio::select! {
                    m = crate::edu_render::medir(check, &comp, exe) => m,
                    _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
                }
            }
            _ => String::new(),
        };
        mapa.insert("chrome".into(), Value::Bool(exe.is_some()));
        mapa.insert("medicao".into(), Value::String(medicao));
        mapa.insert("stderr".into(), Value::String(String::new()));
        mapa.insert("falha".into(), Value::Null);

        let resultado = chamar(&EDU_RENDER, Value::Object(mapa), &ctx.cancelar).await?;
        Ok(Saida {
            partes: para_partes(&resultado),
            dados: Some(resultado),
            completa: None,
        })
    }
}

/// Chamada de planejamento ao plugin: um erro do plugin só deixa o plano vazio (o check final
/// repete e mostra o erro), mas o cancelamento é propagado.
#[cfg(feature = "navegador")]
async fn planejar(entrada: Value, ctx: &Contexto) -> Result<Option<Value>, ErroFerramenta> {
    match chamar(&EDU_RENDER, entrada, &ctx.cancelar).await {
        Ok(v) => Ok(Some(v)),
        Err(ErroFerramenta::Cancelada) => Err(ErroFerramenta::Cancelada),
        Err(_) => Ok(None),
    }
}

/// `check_curves_rendered` (lote 9c): o plugin dá o `timing` das cenas, o Chrome mede os traços
/// com o JavaScript do driver original, o plugin diz em que instantes quer quadros do vídeo, o
/// ffmpeg tira esses quadros e o plugin aplica as regras do original.
#[cfg(feature = "navegador")]
async fn curvas_renderizadas(
    mut mapa: Map<String, Value>,
    pasta: &Path,
    ctx: &Contexto,
) -> Result<Saida, ErroFerramenta> {
    use crate::edu_render as er;
    let exe = zylos_browser::cdp::achar_executavel();
    let ffmpeg = crate::video::achar("ffmpeg");
    // O vídeo (binário, fora de `arquivos`) entra como um nome: o plugin só precisa saber qual é.
    let video = er::achar_video(pasta);
    if let Some(Value::Object(arqs)) = mapa.get_mut("arquivos") {
        arqs.retain(|k, _| !(k.ends_with(".mp4") && !k.contains('/')));
        if let Some(nome) = video.as_ref().and_then(|v| v.file_name()) {
            arqs.insert(
                nome.to_string_lossy().into_owned(),
                Value::String(String::new()),
            );
        }
    }
    mapa.insert("chrome".into(), Value::Bool(exe.is_some()));
    mapa.insert("ffmpeg".into(), Value::Bool(ffmpeg.is_some()));
    mapa.insert("medicao".into(), Value::String(String::new()));
    mapa.insert("stderr".into(), Value::String(String::new()));
    mapa.insert("falha".into(), Value::Null);
    let plano = |mapa: &Map<String, Value>| {
        let mut m = mapa.clone();
        m.insert("funcao".into(), Value::String("curves_plano".into()));
        Value::Object(m)
    };

    let comp = pasta.join("compositions");
    let libs = er::LibsCurvas::achar(pasta);
    if let (Some(exe), true, true) = (&exe, comp.is_dir(), libs.gsap.is_some()) {
        let timing = planejar(plano(&mapa), ctx)
            .await?
            .and_then(|p| p.get("timing").cloned())
            .unwrap_or_else(|| Value::Object(Map::new()));
        let medicao = tokio::select! {
            m = er::medir_curvas(&comp, exe, &libs, &timing) => m,
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        };
        mapa.insert("medicao".into(), Value::String(medicao));
    }

    let mut quadros = Map::new();
    if let (Some(ffmpeg), Some(video)) = (&ffmpeg, &video) {
        let pedidos = planejar(plano(&mapa), ctx)
            .await?
            .and_then(|p| p.get("quadros").cloned())
            .unwrap_or_default();
        for q in pedidos.as_array().into_iter().flatten() {
            let (Some(chave), Some(t)) = (q["chave"].as_str(), q["t"].as_f64()) else {
                continue;
            };
            if quadros.contains_key(chave) {
                continue;
            }
            let rgb = tokio::select! {
                r = er::extrair_quadro(ffmpeg, video, t) => r,
                _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            };
            let png = rgb.as_deref().and_then(er::quadro_png_b64);
            quadros.insert(chave.to_string(), png.map_or(Value::Null, Value::String));
        }
    }
    mapa.insert("quadros".into(), Value::Object(quadros));

    let resultado = chamar(&EDU_RENDER, Value::Object(mapa), &ctx.cancelar).await?;
    Ok(Saida {
        partes: para_partes(&resultado),
        dados: Some(resultado),
        completa: None,
    })
}
