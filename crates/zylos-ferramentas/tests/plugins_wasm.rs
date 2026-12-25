//! F39.109: os plugins portados do Qwen-MM-Plugins respondem como ferramentas do agente
//! (`multimodal.*`) igual à gravação do original. Reproduz casos das gravações do assimilador
//! passando os arquivos pela pasta da execução, como o agente faria.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use base64::Engine;
use serde_json::{json, Value};
use zylos_ferramentas::{plugins_wasm, Contexto, Registro};
use zylos_pensar::conversa::Parte;

fn fixture(nome: &str) -> Value {
    let caminho = format!(
        "{}/../zylos-assimilator/tests/fixtures/{}/gravacao/recording.json",
        env!("CARGO_MANIFEST_DIR"),
        nome
    );
    let conteudo =
        fs::read_to_string(&caminho).unwrap_or_else(|e| panic!("falha ao ler {caminho}: {e}"));
    serde_json::from_str(&conteudo).expect("recording.json inválido")
}

fn ctx(raiz: &Path) -> Contexto {
    Contexto {
        pasta_trabalho: Some(raiz.join("exec")),
        ..Default::default()
    }
}

fn registrar_tudo() -> Registro {
    let mut r = Registro::novo();
    for f in ferramentas_como_vec() {
        r.registrar_arc(f).expect("falha ao registrar ferramenta");
    }
    r
}

fn ferramentas_como_vec() -> Vec<Arc<dyn zylos_ferramentas::Ferramenta>> {
    plugins_wasm::ferramentas()
}

/// 155: a descrição diz ao modelo todo dado que cada função recebeu nas gravações do original.
#[test]
fn descricao_diz_os_dados_de_cada_funcao() {
    let ferramentas = ferramentas_como_vec();
    let descricao = |nome: &str| {
        let f = ferramentas.iter().find(|f| f.perfil().nome == nome);
        f.unwrap().perfil().descricao.clone()
    };
    for (ferramenta, gravacao) in [
        ("multimodal.utilidades", "qwen_mm_shared"),
        ("multimodal.legendas", "qwen_mm_core"),
        ("multimodal.mhs", "qwen_mm_mhs"),
        ("multimodal.nifti", "qwen_mm_nifti"),
        ("multimodal.nifti", "qwen_mm_nifti_leitor"),
        ("multimodal.video_nota", "qwen_mm_video2note"),
    ] {
        let texto = descricao(ferramenta);
        for caso in fixture(gravacao)["cases"].as_array().unwrap() {
            let entrada = caso["entrada"].as_object().unwrap();
            let funcao = entrada["funcao"].as_str().unwrap();
            // `media_info` tem ferramenta própria, `multimodal.midia_info`.
            if caso["resultado"]["tipo"] != "ok" || funcao == "media_info" {
                continue;
            }
            let pede = texto
                .split_once(&format!(" {funcao}("))
                .and_then(|(_, r)| r.split_once(')'))
                .map_or("", |(campos, _)| campos);
            for campo in entrada.keys() {
                if ["funcao", "arquivo", "arquivos"].contains(&campo.as_str()) {
                    continue;
                }
                assert!(
                    pede.split(", ")
                        .any(|c| c.split([':', '?']).next() == Some(campo)),
                    "{ferramenta}: {funcao} não diz que pede `{campo}` ({pede})"
                );
            }
        }
    }
}

#[tokio::test]
async fn registra_as_seis_ferramentas() {
    let lista = ferramentas_como_vec();
    let mut nomes: Vec<String> = Vec::new();
    let mut r = Registro::novo();
    for f in lista {
        nomes.push(f.perfil().nome.clone());
        r.registrar_arc(f).expect("falha ao registrar");
    }
    for esperado in [
        "multimodal.utilidades",
        "multimodal.legendas",
        "multimodal.mhs",
        "multimodal.nifti",
        "multimodal.edu_verificar",
        "multimodal.midia_info",
        "multimodal.video_nota",
    ] {
        assert!(
            nomes.iter().any(|n| n == esperado),
            "ferramenta {esperado} não registrada; nomes: {nomes:?}"
        );
    }
}

#[tokio::test]
async fn utilidades_format_timestamp() {
    let r = registrar_tudo();
    let raiz = tempfile::tempdir().expect("tempdir");
    let saida = r
        .chamar(
            "multimodal.utilidades",
            json!({"funcao":"format_timestamp","seconds":12.34,"max_seconds":30.0}),
            &ctx(raiz.path()),
        )
        .await
        .expect("chamada falhou");
    assert_eq!(saida.dados, Some(json!("12.3s")));
    let texto = match saida.partes.first() {
        Some(Parte::Texto { texto }) => texto.clone(),
        outro => panic!("primeira parte não é texto: {outro:?}"),
    };
    assert_eq!(texto, "12.3s");
}

fn escrever_exec(raiz: &Path, nome: &str, bytes: &[u8]) {
    let destino = raiz.join("exec").join(nome);
    if let Some(pai) = destino.parent() {
        fs::create_dir_all(pai).expect("criar pasta");
    }
    fs::write(&destino, bytes).expect("gravar arquivo");
}

fn campos_menos(entrada: &Value, tirar: &[&str]) -> Value {
    let mut obj = entrada
        .as_object()
        .expect("entrada deve ser objeto")
        .clone();
    for k in tirar {
        obj.remove(*k);
    }
    Value::Object(obj)
}

#[tokio::test]
async fn nifti_replay() {
    let rec = fixture("qwen_mm_nifti_leitor");
    let cases = rec["cases"].as_array().expect("cases ausente").clone();
    let raiz = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(raiz.path().join("exec")).expect("criar exec");
    let mut rodados = 0;
    for case in cases.iter().take(40) {
        if rodados >= 15 {
            break;
        }
        if case["resultado"]["tipo"] != "ok" {
            continue;
        }
        let entrada = &case["entrada"];
        if entrada["funcao"] != "metadados" {
            continue;
        }
        let b64 = entrada["arquivo"]["b64"].as_str().expect("b64 ausente");
        let nome = entrada["arquivo"]["nome"].as_str().expect("nome ausente");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .expect("base64 inválido");
        escrever_exec(raiz.path(), nome, &bytes);
        let mut args = campos_menos(entrada, &["arquivo"]);
        args["caminho"] = json!(nome);
        let r = registrar_tudo();
        let saida = r
            .chamar("multimodal.nifti", args, &ctx(raiz.path()))
            .await
            .expect("chamada nifti falhou");
        assert_eq!(
            saida.dados,
            Some(case["resultado"]["valor"]["resultado"].clone())
        );
        rodados += 1;
    }
    assert!(rodados >= 5, "esperava pelo menos 5 casos, rodei {rodados}");
}

/// `multimodal.video_nota` dá o mesmo resultado que o omni-video2note original em todos os
/// casos de sucesso gravados, cobrindo cada função exposta.
#[tokio::test]
async fn video_nota_replay() {
    let rec = fixture("qwen_mm_video2note");
    let r = registrar_tudo();
    let raiz = tempfile::tempdir().expect("tempdir");
    let mut rodados = 0;
    let mut funcoes = std::collections::BTreeSet::new();
    for case in rec["cases"].as_array().expect("cases ausente") {
        if case["resultado"]["tipo"] != "ok" {
            continue;
        }
        let entrada = &case["entrada"];
        let saida = r
            .chamar("multimodal.video_nota", entrada.clone(), &ctx(raiz.path()))
            .await
            .unwrap_or_else(|e| panic!("caso {}: chamada falhou: {e}", case["id"]));
        assert_eq!(
            saida.dados,
            Some(case["resultado"]["valor"]["resultado"].clone()),
            "caso {}",
            case["id"]
        );
        funcoes.insert(entrada["funcao"].as_str().unwrap_or_default().to_string());
        rodados += 1;
    }
    assert!(
        rodados >= 200,
        "esperava pelo menos 200 casos, rodei {rodados}"
    );
    assert!(funcoes.len() >= 20, "poucas funções cobertas: {funcoes:?}");
}

#[tokio::test]
async fn nifti_render_tem_png() {
    let rec = fixture("qwen_mm_nifti_leitor");
    let cases = rec["cases"].as_array().expect("cases ausente").clone();
    let raiz = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(raiz.path().join("exec")).expect("criar exec");
    let mut escolhido = None;
    for case in cases.iter().take(60) {
        if case["resultado"]["tipo"] != "ok" || case["entrada"]["funcao"] != "render" {
            continue;
        }
        let texto = case["resultado"]["valor"]["resultado"].to_string();
        if texto.contains("\"type\":\"image\"") || texto.contains("\"type\": \"image\"") {
            escolhido = Some(case.clone());
            break;
        }
    }
    let case = escolhido.expect("nenhum case de render com bloco image");
    let entrada = &case["entrada"];
    let b64 = entrada["arquivo"]["b64"].as_str().expect("b64 ausente");
    let nome = entrada["arquivo"]["nome"].as_str().expect("nome ausente");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .expect("base64 inválido");
    escrever_exec(raiz.path(), nome, &bytes);
    let mut args = campos_menos(entrada, &["arquivo"]);
    args["caminho"] = json!(nome);
    let r = registrar_tudo();
    let saida = r
        .chamar("multimodal.nifti", args, &ctx(raiz.path()))
        .await
        .expect("chamada render falhou");
    let mut achou = false;
    for parte in &saida.partes {
        if let Parte::Imagem { mime, base64: b } = parte {
            if mime == "image/png" {
                let dec = base64::engine::general_purpose::STANDARD
                    .decode(b)
                    .expect("base64 da imagem inválido");
                assert!(dec.starts_with(&[0x89u8, b'P', b'N', b'G']), "não é PNG");
                achou = true;
            }
        }
    }
    assert!(achou, "nenhuma parte image/png encontrada");
}

#[tokio::test]
async fn edu_replay() {
    let rec = fixture("qwen_mm_edu");
    let cases = rec["cases"].as_array().expect("cases ausente").clone();
    let mut rodados = 0;
    for case in cases.iter().take(60) {
        if rodados >= 20 {
            break;
        }
        if case["resultado"]["tipo"] != "ok" {
            continue;
        }
        let entrada = &case["entrada"];
        let funcao = entrada["funcao"]
            .as_str()
            .expect("funcao ausente")
            .to_string();
        let arquivos: BTreeMap<String, String> =
            serde_json::from_value(entrada["arquivos"].clone())
                .expect("arquivos deve ser mapa rel -> texto");
        if arquivos
            .keys()
            .any(|rel| rel.contains("..") || rel.starts_with('/'))
        {
            continue;
        }
        // Pasta nova por caso: arquivos de um caso não podem vazar para o seguinte.
        let raiz = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(raiz.path().join("exec/proj")).expect("criar pasta");
        for (rel, texto) in &arquivos {
            let destino = raiz.path().join("exec").join("proj").join(rel);
            fs::create_dir_all(destino.parent().unwrap()).expect("criar pasta");
            fs::write(&destino, texto).expect("gravar arquivo");
        }
        let mut args = campos_menos(entrada, &["arquivos"]);
        args["funcao"] = json!(funcao);
        args["pasta"] = json!("proj");
        let r = registrar_tudo();
        let saida = r
            .chamar("multimodal.edu_verificar", args, &ctx(raiz.path()))
            .await
            .expect("chamada edu falhou");
        assert_eq!(
            saida.dados,
            Some(case["resultado"]["valor"]["resultado"].clone())
        );
        rodados += 1;
    }
    assert!(
        rodados >= 10,
        "esperava pelo menos 10 casos edu, rodei {rodados}"
    );
}

/// Com ffmpeg/ffprobe na máquina, `multimodal.midia_info` roda o ffprobe de verdade e o plugin
/// monta o resumo. Sem eles o teste não tem o que medir e sai cedo.
#[tokio::test]
async fn midia_info_com_ffprobe_real() {
    let (Some(ffmpeg), Some(_)) = (
        zylos_ferramentas::video::achar("ffmpeg"),
        zylos_ferramentas::video::achar("ffprobe"),
    ) else {
        eprintln!("sem ffmpeg/ffprobe: teste pulado");
        return;
    };
    let raiz = tempfile::tempdir().expect("tempdir");
    let exec = raiz.path().join("exec");
    fs::create_dir_all(&exec).expect("criar exec");
    let ok = std::process::Command::new(ffmpeg)
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
        ])
        .arg(exec.join("tom.wav"))
        .status()
        .expect("rodar ffmpeg")
        .success();
    assert!(ok, "ffmpeg não gerou o áudio de teste");
    let r = registrar_tudo();
    let saida = r
        .chamar(
            "multimodal.midia_info",
            json!({"caminho": "tom.wav"}),
            &ctx(raiz.path()),
        )
        .await
        .expect("midia_info falhou");
    let texto = match saida.partes.first() {
        Some(Parte::Texto { texto }) => texto.clone(),
        outro => panic!("primeira parte não é texto: {outro:?}"),
    };
    assert!(texto.contains("wav"), "resumo sem o formato: {texto}");
    assert!(
        texto.contains("44100") || texto.contains("Hz"),
        "resumo sem o áudio: {texto}"
    );

    // Arquivo que o ffprobe não entende: o plugin devolve o erro do jeito do original.
    fs::write(exec.join("lixo.mp4"), b"isto nao e video").expect("gravar lixo");
    let saida = r
        .chamar(
            "multimodal.midia_info",
            json!({"caminho": "lixo.mp4"}),
            &ctx(raiz.path()),
        )
        .await
        .expect("midia_info falhou");
    let texto = match saida.partes.first() {
        Some(Parte::Texto { texto }) => texto.clone(),
        outro => panic!("primeira parte não é texto: {outro:?}"),
    };
    assert!(texto.starts_with("Error: ffprobe failed:"), "{texto}");
}
