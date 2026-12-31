mod editar;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use serde_json::{json, Value};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::arquivos;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Parte, Perfil, Saida};

// ---------------------------------------------------------------------------
// Utilitários de localização e diagnóstico (F39.96)
// ---------------------------------------------------------------------------

/// Procura um executável pelo nome, respeitando variáveis de ambiente e PATH.
pub fn achar(nome: &str) -> Option<PathBuf> {
    let env_var = format!("ZYLOS_{}", nome.to_uppercase());
    if let Ok(caminho) = std::env::var(&env_var) {
        let p = PathBuf::from(caminho);
        if p.is_file() {
            return Some(p);
        }
    }

    #[cfg(windows)]
    let candidatos = vec![format!("{}.exe", nome), nome.to_string()];
    #[cfg(not(windows))]
    let candidatos = vec![nome.to_string()];

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for cand in &candidatos {
                let full = dir.join(cand);
                if full.is_file() {
                    return Some(full);
                }
            }
        }
    }
    None
}

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct Diagnostico {
    pub disponivel: bool,
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
    pub versao: Option<String>,
    pub como_resolver: Option<String>,
}

pub fn diagnostico() -> Diagnostico {
    let ffmpeg = achar("ffmpeg").map(|p| p.display().to_string());
    let ffprobe = achar("ffprobe").map(|p| p.display().to_string());

    let versao = ffmpeg.as_ref().and_then(|bin| {
        std::process::Command::new(bin)
            .arg("-version")
            .output()
            .ok()
            .and_then(|o| {
                String::from_utf8(o.stdout)
                    .ok()
                    .and_then(|s| s.lines().next().map(|l| l.to_string()))
            })
    });

    let disponivel = ffmpeg.is_some() && ffprobe.is_some();
    let como_resolver = if !disponivel {
        Some(resolucao_sistema().to_string())
    } else {
        None
    };

    Diagnostico {
        disponivel,
        ffmpeg,
        ffprobe,
        versao,
        como_resolver,
    }
}

fn resolucao_sistema() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "winget install Gyan.FFmpeg"
    }
    #[cfg(target_os = "macos")]
    {
        "brew install ffmpeg"
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        "sudo apt install ffmpeg (ou o gerenciador da sua distro)"
    }
}

pub fn mensagem_falta() -> String {
    format!(
        "A ferramenta de vídeo precisa do ffmpeg e do ffprobe, que não foram encontrados. \
         Instale com: {}. Ou aponte ZYLOS_FFMPEG e ZYLOS_FFPROBE para os programas.",
        resolucao_sistema()
    )
}

// ---------------------------------------------------------------------------
// Funções puras
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct InfoVideo {
    pub duracao_s: f64,
    pub largura: u32,
    pub altura: u32,
    pub fps: f64,
    pub codec: String,
    pub tem_audio: bool,
}

pub fn ler_ffprobe(json_str: &str) -> Result<InfoVideo, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| e.to_string())?;

    let streams = v["streams"]
        .as_array()
        .ok_or_else(|| "campo 'streams' ausente ou inválido".to_string())?;

    let video_stream = streams
        .iter()
        .find(|s| s["codec_type"].as_str() == Some("video"))
        .ok_or_else(|| "nenhum stream de vídeo encontrado".to_string())?;

    let tem_audio = streams
        .iter()
        .any(|s| s["codec_type"].as_str() == Some("audio"));

    let codec = video_stream["codec_name"]
        .as_str()
        .unwrap_or("desconhecido")
        .to_string();

    let largura = video_stream["width"]
        .as_u64()
        .ok_or_else(|| "largura ausente".to_string())? as u32;
    let altura = video_stream["height"]
        .as_u64()
        .ok_or_else(|| "altura ausente".to_string())? as u32;
    // Vídeo de celular em pé é gravado deitado, com a rotação anotada: vale como aparece na tela.
    let de_lado = video_stream["side_data_list"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["rotation"].as_i64())
        .any(|graus| graus % 180 != 0);
    let (largura, altura) = if de_lado {
        (altura, largura)
    } else {
        (largura, altura)
    };

    let fps = parse_r_frame_rate(video_stream["r_frame_rate"].as_str().unwrap_or("0/1"))?;

    // Duração: preferir format.duration, senão stream.duration
    let duracao_s = v["format"]["duration"]
        .as_str()
        .or_else(|| video_stream["duration"].as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| "duração não encontrada".to_string())?;

    Ok(InfoVideo {
        duracao_s,
        largura,
        altura,
        fps,
        codec,
        tem_audio,
    })
}

fn parse_r_frame_rate(s: &str) -> Result<f64, String> {
    let partes: Vec<&str> = s.split('/').collect();
    match partes.len() {
        1 => partes[0]
            .parse::<f64>()
            .map_err(|e| format!("fps inválida '{s}': {e}")),
        2 => {
            let num: f64 = partes[0]
                .parse()
                .map_err(|e| format!("numerador fps inválido: {e}"))?;
            let den: f64 = partes[1]
                .parse()
                .map_err(|e| format!("denominador fps inválido: {e}"))?;
            if den == 0.0 {
                Err("denominador de fps é zero".into())
            } else {
                Ok(num / den)
            }
        }
        _ => Err(format!("r_frame_rate malformado: '{s}'")),
    }
}

pub fn momentos_uniformes(duracao_s: f64, quadros: u32, inicio: f64, fim: Option<f64>) -> Vec<f64> {
    if quadros == 0 || duracao_s <= 0.0 {
        return Vec::new();
    }
    let fim = fim.unwrap_or(duracao_s).min(duracao_s);
    let inicio = inicio.max(0.0);
    if inicio >= fim {
        return Vec::new();
    }
    let intervalo = fim - inicio;
    let fatia = intervalo / quadros as f64;
    (0..quadros)
        .map(|i| inicio + fatia * (i as f64 + 0.5))
        .filter(|&t| t >= 0.0 && t < duracao_s)
        .collect()
}

pub fn marca(t: f64) -> String {
    let total_ms = (t * 1000.0).round() as i64;
    let ms = (total_ms % 1000).max(0) as u32;
    let total_seg = (total_ms / 1000).max(0) as u64;
    let seg = (total_seg % 60) as u32;
    let min = ((total_seg / 60) % 60) as u32;
    let hora = (total_seg / 3600) as u32;
    format!("{hora:02}:{min:02}:{seg:02}.{ms:03}")
}

pub fn escala(largura: u32, altura: u32, lado_max: u32) -> (u32, u32) {
    if largura == 0 || altura == 0 || lado_max == 0 {
        return (0, 0);
    }
    if largura <= lado_max && altura <= lado_max {
        // Não aumenta, mas garante paridade
        return ((largura - largura % 2).max(2), (altura - altura % 2).max(2));
    }
    let ratio_w = lado_max as f64 / largura as f64;
    let ratio_h = lado_max as f64 / altura as f64;
    let ratio = ratio_w.min(ratio_h);
    let mut nova_l = (largura as f64 * ratio).round() as u32;
    let mut nova_a = (altura as f64 * ratio).round() as u32;
    // Garante que ambos sejam pares
    nova_l -= nova_l % 2;
    nova_a -= nova_a % 2;
    // Nunca aumenta além do original
    nova_l = nova_l.min(largura);
    nova_a = nova_a.min(altura);
    (nova_l.max(2), nova_a.max(2))
}

// ---------------------------------------------------------------------------
// Implementações das ferramentas
// ---------------------------------------------------------------------------

struct VideoInfo;

#[async_trait]
impl Ferramenta for VideoInfo {
    fn perfil(&self) -> &Perfil {
        static PERFIL: std::sync::OnceLock<Perfil> = std::sync::OnceLock::new();
        PERFIL.get_or_init(|| {
            let esquema = json!({
                "type": "object",
                "properties": {
                    "caminho": { "type": "string", "description": "Caminho relativo do vídeo na pasta da execução" }
                },
                "required": ["caminho"],
                "additionalProperties": false
            });
            let mut p = Perfil::novo(
                "video.info",
                "Obtém metadados de um arquivo de vídeo local (duração, resolução, fps, codec, áudio).",
                esquema,
                Efeito::Leitura,
            );
            p.tempo_limite = Duration::from_secs(30);
            p
        })
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        verificar_dependencias()?;

        let caminho_rel = argumentos["caminho"].as_str().ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("campo 'caminho' deve ser string".into())
        })?;

        let raiz = arquivos::raiz(ctx)?;
        let caminho_abs = arquivos::resolver(&raiz, caminho_rel).map_err(|e| {
            ErroFerramenta::ArgumentosInvalidos(format!("caminho inválido `{caminho_rel}`: {e}"))
        })?;

        if !caminho_abs.exists() {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "arquivo não encontrado: {caminho_rel}"
            )));
        }

        let info = rodar_ffprobe(&caminho_abs, &ctx.cancelar).await?;

        let texto = format!(
            "Duração: {:.3}s | Resolução: {}x{} | FPS: {:.2} | Codec: {} | Áudio: {}",
            info.duracao_s,
            info.largura,
            info.altura,
            info.fps,
            info.codec,
            if info.tem_audio { "sim" } else { "não" }
        );

        Ok(Saida {
            partes: vec![Parte::texto(texto)],
            dados: Some(serde_json::to_value(&info).unwrap()),
            completa: None,
        })
    }
}

struct VideoQuadros;

#[async_trait]
impl Ferramenta for VideoQuadros {
    fn perfil(&self) -> &Perfil {
        static PERFIL: std::sync::OnceLock<Perfil> = std::sync::OnceLock::new();
        PERFIL.get_or_init(|| {
            let esquema = json!({
                "type": "object",
                "properties": {
                    "caminho": { "type": "string", "description": "Caminho relativo do vídeo" },
                    "quadros": { "type": "integer", "minimum": 1, "maximum": 32, "description": "Número de quadros a extrair (padrão 8)" },
                    "inicio": { "type": "number", "minimum": 0, "description": "Início em segundos" },
                    "fim": { "type": "number", "minimum": 0, "description": "Fim em segundos" },
                    "momentos": {
                        "type": "array",
                        "items": { "type": "number" },
                        "maxItems": 32,
                        "description": "Lista explícita de marcas de tempo em segundos (sobrescreve 'quadros')"
                    },
                    "lado_max": { "type": "integer", "minimum": 160, "maximum": 1280, "description": "Lado máximo em pixels (padrão 768)" }
                },
                "required": ["caminho"],
                "additionalProperties": false
            });
            let mut p = Perfil::novo(
                "video.quadros",
                "Extrai quadros de um vídeo em momentos específicos e retorna como imagens JPEG com marca de tempo.",
                esquema,
                Efeito::Leitura,
            );
            p.tempo_limite = Duration::from_secs(120);
            p
        })
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        verificar_dependencias()?;

        let caminho_rel = argumentos["caminho"].as_str().ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("campo 'caminho' deve ser string".into())
        })?;

        let raiz = arquivos::raiz(ctx)?;
        let caminho_abs = arquivos::resolver(&raiz, caminho_rel).map_err(|e| {
            ErroFerramenta::ArgumentosInvalidos(format!("caminho inválido `{caminho_rel}`: {e}"))
        })?;

        if !caminho_abs.exists() {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "arquivo não encontrado: {caminho_rel}"
            )));
        }

        let info = rodar_ffprobe(&caminho_abs, &ctx.cancelar).await?;

        let momentos: Vec<f64> = if let Some(arr) = argumentos["momentos"].as_array() {
            arr.iter()
                .filter_map(|v| v.as_f64())
                .take(32)
                .filter(|&t| t >= 0.0 && t < info.duracao_s)
                .collect()
        } else {
            let quadros = argumentos["quadros"].as_u64().unwrap_or(8).clamp(1, 32) as u32;
            let inicio = argumentos["inicio"].as_f64().unwrap_or(0.0);
            let fim = argumentos["fim"].as_f64();
            momentos_uniformes(info.duracao_s, quadros, inicio, fim)
        };

        if momentos.is_empty() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "nenhum momento válido dentro da duração do vídeo".into(),
            ));
        }

        let lado_max = argumentos["lado_max"]
            .as_u64()
            .unwrap_or(768)
            .clamp(160, 1280) as u32;
        let (w, h) = escala(info.largura, info.altura, lado_max);

        let mut partes: Vec<Parte> = Vec::with_capacity(momentos.len() * 2 + 1);
        let engine = base64::engine::general_purpose::STANDARD;

        for &t in &momentos {
            partes.push(Parte::texto(format!("[{}]", marca(t))));
            let jpeg = extrair_quadro(&caminho_abs, t, w, h, &ctx.cancelar).await?;
            let b64 = engine.encode(&jpeg);
            partes.push(Parte::Imagem {
                mime: "image/jpeg".into(),
                base64: b64,
            });
        }

        let resumo = format!(
            "{} quadros de {:.3}s ({}). Descreva o que acontece em cada marca de tempo.",
            momentos.len(),
            info.duracao_s,
            caminho_rel
        );
        partes.push(Parte::texto(resumo));

        let dados = json!({
            "momentos": momentos,
            "info": info,
        });

        Ok(Saida {
            partes,
            dados: Some(dados),
            completa: None,
        })
    }
}

// ---------------------------------------------------------------------------
// Helpers internos
// ---------------------------------------------------------------------------

fn verificar_dependencias() -> Result<(), ErroFerramenta> {
    if achar("ffmpeg").is_none() || achar("ffprobe").is_none() {
        return Err(ErroFerramenta::falhou(mensagem_falta()));
    }
    Ok(())
}

async fn rodar_ffprobe(
    arquivo: &Path,
    cancelar: &CancellationToken,
) -> Result<InfoVideo, ErroFerramenta> {
    let bin = achar("ffprobe").expect("ffprobe verificado anteriormente");
    let mut cmd = Command::new(bin);
    cmd.args([
        "-v",
        "error",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
    ])
    .arg(arquivo)
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped())
    .kill_on_drop(true);

    let child = cmd
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("erro ao iniciar ffprobe: {e}")))?;

    let output = tokio::select! {
        _ = cancelar.cancelled() => {
            return Err(ErroFerramenta::Cancelada);
        }
        out = child.wait_with_output() => {
            out.map_err(|e| ErroFerramenta::falhou(format!("erro ao esperar ffprobe: {e}")))?
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = truncar(&stderr, 500);
        return Err(ErroFerramenta::falhou(format!("ffprobe falhou: {msg}")));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| ErroFerramenta::falhou(format!("saída ffprobe não é UTF-8: {e}")))?;

    ler_ffprobe(&stdout)
        .map_err(|e| ErroFerramenta::falhou(format!("erro ao analisar saída do ffprobe: {e}")))
}

async fn extrair_quadro(
    arquivo: &Path,
    tempo: f64,
    largura: u32,
    altura: u32,
    cancelar: &CancellationToken,
) -> Result<Vec<u8>, ErroFerramenta> {
    let bin = achar("ffmpeg").expect("ffmpeg verificado anteriormente");
    let vf = format!("scale={}:{}", largura, altura);
    let ts = format!("{:.6}", tempo);

    let mut cmd = Command::new(bin);
    cmd.args(["-hide_banner", "-loglevel", "error", "-ss", &ts, "-i"])
        .arg(arquivo)
        .args([
            "-frames:v",
            "1",
            "-vf",
            &vf,
            "-q:v",
            "5",
            "-f",
            "image2pipe",
            "-vcodec",
            "mjpeg",
            "pipe:1",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);

    let child = cmd
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("erro ao iniciar ffmpeg: {e}")))?;

    let output = tokio::select! {
        _ = cancelar.cancelled() => {
            return Err(ErroFerramenta::Cancelada);
        }
        out = child.wait_with_output() => {
            out.map_err(|e| ErroFerramenta::falhou(format!("erro ao esperar ffmpeg: {e}")))?
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = truncar(&stderr, 500);
        return Err(ErroFerramenta::falhou(format!(
            "ffmpeg falhou em t={:.3}s: {msg}",
            tempo
        )));
    }

    if output.stdout.is_empty() {
        return Err(ErroFerramenta::falhou(format!(
            "ffmpeg não produziu imagem em t={:.3}s",
            tempo
        )));
    }

    Ok(output.stdout)
}

fn truncar(s: &str, max: usize) -> String {
    let mut t = s.to_string();
    if crate::corte::truncar_bytes(&mut t, max) {
        t.push('…');
    }
    t
}

/// Retorna todas as ferramentas de vídeo registradas.
pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(VideoInfo),
        Arc::new(VideoQuadros),
        Arc::new(editar::VideoEditar),
    ]
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FFPROBE_JSON_EXEMPLO: &str = r#"{
        "streams": [
            {
                "codec_type": "video",
                "codec_name": "h264",
                "width": 1920,
                "height": 1080,
                "r_frame_rate": "30000/1001",
                "duration": "12.345"
            },
            {
                "codec_type": "audio",
                "codec_name": "aac"
            }
        ],
        "format": {
            "duration": "12.345"
        }
    }"#;

    #[test]
    fn teste_ler_ffprobe() {
        let info = ler_ffprobe(FFPROBE_JSON_EXEMPLO).expect("deve analisar JSON válido");
        assert_eq!(info.duracao_s, 12.345);
        assert_eq!(info.largura, 1920);
        assert_eq!(info.altura, 1080);
        assert!((info.fps - 29.97002997).abs() < 0.001);
        assert_eq!(info.codec, "h264");
        assert!(info.tem_audio);
    }

    #[test]
    fn video_de_celular_em_pe_troca_largura_e_altura() {
        let girado = FFPROBE_JSON_EXEMPLO.replace(
            "\"height\": 1080,",
            "\"height\": 1080, \"side_data_list\": [{ \"rotation\": -90 }],",
        );
        let info = ler_ffprobe(&girado).unwrap();
        assert_eq!((info.largura, info.altura), (1080, 1920));
    }

    #[test]
    fn teste_momentos_uniformes_padrao() {
        let m = momentos_uniformes(10.0, 4, 0.0, None);
        let esperado = [1.25, 3.75, 6.25, 8.75];
        assert_eq!(m.len(), esperado.len());
        for (a, b) in m.iter().zip(esperado.iter()) {
            assert!((a - b).abs() < 1e-9, "esperado {b}, obtido {a}");
        }
    }

    #[test]
    fn teste_momentos_uniformes_com_intervalo() {
        let m = momentos_uniformes(10.0, 2, 2.0, Some(6.0));
        let esperado = [3.0, 5.0];
        assert_eq!(m.len(), esperado.len());
        for (a, b) in m.iter().zip(esperado.iter()) {
            assert!((a - b).abs() < 1e-9, "esperado {b}, obtido {a}");
        }
    }

    #[test]
    fn teste_marca() {
        assert_eq!(marca(83.5), "00:01:23.500");
        assert_eq!(marca(0.0), "00:00:00.000");
        assert_eq!(marca(3661.123), "01:01:01.123");
    }

    #[test]
    fn teste_escala_reduz() {
        assert_eq!(escala(1920, 1080, 768), (768, 432));
    }

    #[test]
    fn teste_escala_nao_aumenta() {
        assert_eq!(escala(100, 50, 768), (100, 50));
    }

    #[tokio::test]
    async fn teste_integracao_video_info_e_quadros() {
        let ffmpeg_bin = match achar("ffmpeg") {
            Some(p) => p,
            None => {
                eprintln!("ffmpeg não encontrado, pulando teste de integração");
                return;
            }
        };

        let tmp = tempfile::tempdir().expect("criar tempdir");
        let video_path = tmp.path().join("teste.mp4");

        // Gera vídeo de teste
        let status = Command::new(&ffmpeg_bin)
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=3:size=320x240:rate=10",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&video_path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .await
            .expect("executar ffmpeg para gerar vídeo");
        assert!(
            status.success(),
            "ffmpeg não conseguiu gerar vídeo de teste"
        );

        let ctx = Contexto {
            id_execucao: "teste-integracao".into(),
            cancelar: CancellationToken::new(),
            pasta_trabalho: Some(tmp.path().to_path_buf()),
            bot: None,
            tenant: None,
            ..Default::default()
        };

        // Testa video.info
        let info_tool = VideoInfo;
        let saida_info = info_tool
            .executar(json!({ "caminho": "teste.mp4" }), &ctx)
            .await
            .expect("video.info deve funcionar");
        let info_val = saida_info.dados.expect("deve ter dados");
        let info: InfoVideo = serde_json::from_value(info_val).expect("dados devem ser InfoVideo");
        assert!(
            (info.duracao_s - 3.0).abs() < 0.5,
            "duração ~3s, obtido {}",
            info.duracao_s
        );
        assert_eq!(info.largura, 320);
        assert_eq!(info.altura, 240);

        // Testa video.quadros
        let quadros_tool = VideoQuadros;
        let saida_q = quadros_tool
            .executar(json!({ "caminho": "teste.mp4", "quadros": 3 }), &ctx)
            .await
            .expect("video.quadros deve funcionar");

        let engine = base64::engine::general_purpose::STANDARD;
        let mut count_imagens = 0;
        let mut count_marcas = 0;
        for parte in &saida_q.partes {
            match parte {
                Parte::Imagem { base64, .. } => {
                    let bytes = engine.decode(base64).expect("base64 válido");
                    assert!(bytes.len() >= 2, "JPEG muito pequeno");
                    assert_eq!(bytes[0], 0xFF, "primeiro byte JPEG deve ser 0xFF");
                    assert_eq!(bytes[1], 0xD8, "segundo byte JPEG deve ser 0xD8");
                    count_imagens += 1;
                }
                Parte::Texto { texto } if texto.starts_with('[') && texto.ends_with(']') => {
                    count_marcas += 1;
                }
                _ => {}
            }
        }
        assert_eq!(count_imagens, 3, "deve haver 3 imagens JPEG");
        assert_eq!(count_marcas, 3, "deve haver 3 marcas de tempo");

        // Caminho fora da raiz deve dar erro
        let err = quadros_tool
            .executar(json!({ "caminho": "../fora.mp4" }), &ctx)
            .await;
        assert!(err.is_err(), "caminho fora da raiz deve falhar");
        match err.unwrap_err() {
            ErroFerramenta::ArgumentosInvalidos(msg) => {
                assert!(
                    msg.contains("../fora.mp4"),
                    "mensagem deve conter caminho relativo: {msg}"
                );
            }
            outro => panic!("esperado ArgumentosInvalidos, obtido: {:?}", outro),
        }
    }
}
