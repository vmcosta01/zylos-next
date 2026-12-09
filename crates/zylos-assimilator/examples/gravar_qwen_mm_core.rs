//! Grava o comportamento das partes puras do `core` do Qwen-MM-Plugins (QwenLM, Apache-2.0)
//! para o lote 2 da F39.109: resumo do `media_info` a partir do JSON do ffprobe, leitura de
//! legendas SRT/VTT e intervalo de páginas. Precisa de `python3` com `pydantic`:
//!
//! ```text
//! cargo run -p zylos-assimilator --example gravar_qwen_mm_core
//! ```

use std::path::PathBuf;

use serde_json::{json, Value};
use zylos_assimilator::{record, ComandoOriginal, OpcoesGravacao};

pub const ARQUIVOS: &[&str] = &[
    "__init__.py",
    "env.py",
    "image.py",
    "video.py",
    "syscmd.py",
    "content.py",
    "media_info.py",
    "renderers__init__.py",
    "code.py",
    "subtitle.py",
];

fn main() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qwen_mm_core");
    let mut original =
        ComandoOriginal::novo("python3", &["adaptador.py"]).com_arquivo(pasta.join("adaptador.py"));
    for nome in ARQUIVOS {
        original = original.com_arquivo(pasta.join("original").join(nome));
    }
    let mut op = OpcoesGravacao::nova("qwen_mm_core");
    op.fuzz = 200;
    let rec = record(&original, &entradas(), &op).expect("gravação");
    let destino = pasta.join("gravacao");
    rec.salvar(&destino).expect("salvar");
    println!(
        "{} casos, {} de fuzz, {} instáveis, fingerprint {} → {}",
        rec.cases.len(),
        rec.heldout.len(),
        rec.instaveis.len(),
        rec.fingerprint,
        destino.display()
    );
}

fn entradas() -> Vec<Value> {
    let mut v = Vec::new();
    let mp4 = json!({
        "format": {"format_name": "mov,mp4,m4a,3gp,3g2,mj2", "duration": "3725.48", "size": "1610612736",
                   "bit_rate": "3456789", "start_time": "0.000000",
                   "tags": {"title": "Aula 1", "encoder": "Lavf60.3.100", "creation_time": "2024-01-02T03:04:05.000000Z"}},
        "streams": [
            {"index": 0, "codec_type": "video", "codec_name": "h264", "profile": "High", "width": 1920, "height": 1080,
             "display_aspect_ratio": "16:9", "pix_fmt": "yuv420p", "r_frame_rate": "30000/1001", "avg_frame_rate": "30000/1001",
             "bit_rate": "3200000", "nb_frames": "111653", "color_space": "bt709",
             "disposition": {"default": 1, "forced": 0, "attached_pic": 0}, "tags": {"language": "und"}},
            {"index": 1, "codec_type": "audio", "codec_name": "aac", "profile": "LC", "sample_rate": "48000", "channels": 2,
             "channel_layout": "stereo", "sample_fmt": "fltp", "bit_rate": "128000", "duration": "3725.48",
             "disposition": {"default": 1}, "tags": {"language": "por", "title": "Português"}}
        ],
        "chapters": [
            {"start_time": "0.000000", "end_time": "60.500000", "tags": {"title": "Abertura"}},
            {"start_time": "60.500000", "end_time": "3725.480000", "tags": {}}
        ]
    });
    let mkv = json!({
        "format": {"format_name": "matroska,webm", "duration": "59.97", "size": "5242880", "bit_rate": "700000", "start_time": "1.234"},
        "streams": [
            {"index": 0, "codec_type": "video", "codec_name": "vp9", "width": 1280, "height": 720,
             "display_aspect_ratio": "0:1", "r_frame_rate": "60/1", "avg_frame_rate": "30/1",
             "tags": {"BPS": "650000", "DURATION": "00:00:59.970000000"}, "side_data_list": [{"rotation": -90}]},
            {"index": 1, "codec_type": "subtitle", "codec_name": "subrip", "tags": {"language": "eng"},
             "disposition": {"forced": 1}},
            {"index": 2, "codec_type": "attachment", "codec_type_extra": "x"}
        ]
    });
    let audio = json!({
        "format": {"format_name": "mp3", "duration": "N/A", "size": "0"},
        "streams": [{"index": 0, "codec_type": "audio", "codec_name": "mp3", "sample_rate": "44100", "channels": 1,
                     "duration": "245.5", "bit_rate": "999999"}]
    });
    let vazio = json!({"format": {}, "streams": []});
    let rotacao = json!({
        "format": {"duration": "0"},
        "streams": [{"index": 3, "codec_type": "video", "width": 640, "height": 480, "r_frame_rate": "0/0",
                     "avg_frame_rate": "25/1", "duration": "12.5", "tags": {"rotate": "180"}, "pix_fmt": "yuvj420p",
                     "color_space": "unknown"}]
    });
    for (p, raw) in [
        (&mp4, false),
        (&mkv, false),
        (&audio, false),
        (&vazio, false),
        (&rotacao, true),
    ] {
        v.push(
            json!({"funcao": "media_info", "path": "/midia/arquivo.mp4", "probe": p, "raw": raw}),
        );
    }
    v.push(json!({"funcao": "media_info", "path": "", "probe": vazio}));
    v.push(json!({"funcao": "media_info", "path": "/midia/x.mov", "erro_probe": "ffprobe failed: Invalid data found when processing input"}));
    v.push(json!({"funcao": "media_info", "path": "/midia/x.mov", "probe": "não é objeto"}));

    for t in [
        "1\n00:00:01,000 --> 00:00:02,500\nOlá\nmundo\n\n2\n00:00:03,000 --> 00:00:04,000\n<i>fim</i>\n",
        "\u{feff}1\r\n00:00:01,000 --> 00:00:02,000\r\nlinha com CRLF\r\n\r\n2\r\nsem carimbo\r\n",
        "só uma linha",
        "1\n00:00:05,000 --> 00:00:06,000\n\n\n3\n00:00:07,000 --> 00:00:08,000\n   espaços   \n  \n",
        "",
    ] {
        v.push(json!({"funcao": "parse_srt", "texto": t}));
    }
    for t in [
        "WEBVTT\n\n00:00.000 --> 00:01.000\nOi\n\nNOTE comentário\n\n00:02.000 --> 00:03.000 align:start\nduas\nlinhas\n",
        "WEBVTT\n\n00:00.000 --> 00:01.000\n\n00:01.000 --> 00:02.000\nx",
        "nada",
    ] {
        v.push(json!({"funcao": "parse_vtt", "texto": t}));
    }
    for (p, n) in [
        ("1-5", 10),
        ("3", 2),
        ("1,3,5-8", 10),
        (" 2 , 2, 0-3 ", 5),
        ("", 50),
        ("   ", 3),
        ("99", 5),
        ("a-b", 5),
        ("7-3", 10),
        ("-2", 4),
        ("1-", 4),
    ] {
        v.push(json!({"funcao": "parse_pages", "pages": p, "total": n}));
    }
    v.push(json!({"funcao": "outra"}));
    v
}
