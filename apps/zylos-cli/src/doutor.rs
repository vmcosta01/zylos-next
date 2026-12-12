//! `zylos-cli doutor` e `zylos-cli sandbox ...` (F17.8): diagnóstico dos executores de código
//! nesta máquina e preparo do que falta. Roda localmente, sem precisar do gateway.

use clap::Subcommand;
use serde_json::Value;
use zylos_ferramentas::agentes_externos;
use zylos_ferramentas::codigo::{self, OpcoesCodigo};
use zylos_sandbox::executor_wasm::ExecutorWasm;
use zylos_sandbox::executor_wsl::ExecutorWsl;

#[derive(Subcommand)]
pub enum SandboxAcao {
    /// Baixa os runtimes WebAssembly (Python e JavaScript) agora, conferindo o hash
    BaixarRuntimes,
    /// Windows: cria a distro WSL `zylos-sandbox` (Alpine, sem discos do Windows, sem interop)
    PrepararWsl {
        /// Usa este .tar.gz do Alpine minirootfs em vez de baixar (máquina sem internet)
        #[arg(long)]
        tar: Option<std::path::PathBuf>,
    },
}

fn opcoes() -> OpcoesCodigo {
    OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok())
}

/// Texto do diagnóstico (separado para teste).
pub fn formatar(v: &Value) -> String {
    let mut s = String::from("Execução de código\n");
    let escada: Vec<&str> = v["escada"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    s.push_str(&format!(
        "  ordem (ZYLOS_CODIGO_EXECUTORES): {}\n\n",
        escada.join(" → ")
    ));
    for i in v["executores"].as_array().into_iter().flatten() {
        let ok = i["disponivel"].as_bool().unwrap_or(false);
        let nome = i["nome"].as_str().unwrap_or("?");
        let fora = if i["ordem"].is_null() {
            " (fora da escada)"
        } else {
            ""
        };
        s.push_str(&format!(
            "  {} {nome}{fora}: {}\n",
            if ok { "[ok]" } else { "[--]" },
            i["detalhe"].as_str().unwrap_or("")
        ));
        if let Some(r) = i["como_resolver"].as_str() {
            s.push_str(&format!("       como ligar: {r}\n"));
        }
        let c = &i["capacidades"];
        s.push_str(&format!(
            "       roda: {}; isolamento {}; {}\n",
            c["linguagens"]
                .as_array()
                .map(|a| a
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "))
                .unwrap_or_default(),
            c["isolamento"].as_str().unwrap_or("?"),
            c["observacao"].as_str().unwrap_or("")
        ));
    }
    s.push_str("\n  quem roda cada linguagem agora:\n");
    for l in ["python", "javascript", "bash"] {
        s.push_str(&format!(
            "    {l}: {}\n",
            v["escolhido_por_linguagem"][l].as_str().unwrap_or("nenhum")
        ));
    }
    s.push_str(&format!(
        "\n  {}\n",
        v["recomendacao"].as_str().unwrap_or("")
    ));
    if let Some(ags) = v["agentes_externos"].as_array() {
        s.push_str("\nAgentes de código (codigo.delegar_*)\n");
        for a in ags {
            let ok = a["instalado"].as_bool().unwrap_or(false);
            s.push_str(&format!(
                "  {} {}{}: {}\n",
                if ok { "[ok]" } else { "[--]" },
                a["nome"].as_str().unwrap_or("?"),
                a["versao"]
                    .as_str()
                    .map(|v| format!(" {v}"))
                    .unwrap_or_default(),
                a["detalhe"].as_str().unwrap_or("")
            ));
            if let Some(r) = a["como_resolver"].as_str() {
                s.push_str(&format!("       como ligar: {r}\n"));
            }
        }
    }
    s
}

pub async fn doutor(
    json: bool,
    economia: Option<&str>,
    banco: Option<&std::path::Path>,
) -> anyhow::Result<()> {
    if let Some(id) = economia {
        return mostrar_economia(id, banco, json);
    }
    let mut v = codigo::diagnostico(&opcoes()).await;
    let ambiente = |n: &str| std::env::var(n).ok();
    let agentes =
        agentes_externos::diagnostico(&agentes_externos::OpcoesAgentes::do_ambiente(&ambiente))
            .await;
    v["agentes_externos"] = serde_json::to_value(agentes)?;
    if json {
        let mut mapa = match v {
            Value::Object(m) => m,
            outra => serde_json::Map::from_iter([("diagnostico".into(), outra)]),
        };
        let ffmpeg = verificar_programa("ffmpeg");
        let ffprobe = verificar_programa("ffprobe");
        mapa.insert("video".into(), video_status_com(&ffmpeg, &ffprobe));
        println!("{}", serde_json::to_string_pretty(&Value::Object(mapa))?);
    } else {
        let ffmpeg = verificar_programa("ffmpeg");
        let ffprobe = verificar_programa("ffprobe");
        print!("{}", formatar(&v));
        print!("{}", formatar_video_com(&ffmpeg, &ffprobe));
    }
    Ok(())
}

/// 44.7: o que cada ferramenta da execução produziu e o que foi ao modelo.
fn mostrar_economia(id: &str, banco: Option<&std::path::Path>, json: bool) -> anyhow::Result<()> {
    use anyhow::Context;
    use zylos_agente::economia_ferramentas;
    let e = crate::execucao::abrir_leitor(banco)?
        .execucao(id)
        .map_err(|e| anyhow::anyhow!("{e}"))
        .with_context(|| format!("não consegui ler a execução {id}"))?;
    let r = economia_ferramentas::relatorio(&e);
    if json {
        println!("{}", serde_json::to_string_pretty(&r)?);
    } else {
        print!("{}", economia_ferramentas::texto(&r));
    }
    Ok(())
}

fn video_status_com(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> Value {
    serde_json::json!({
        "ffmpeg": ffmpeg,
        "ffprobe": ffprobe,
        "ok": ffmpeg.presente && ffprobe.presente,
        "mensagem": mensagem_video(ffmpeg, ffprobe),
    })
}

fn formatar_video_com(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> String {
    let mut s = String::from("\nVídeo\n");
    s.push_str(&format!(
        "  {} ffmpeg: {}\n",
        if ffmpeg.presente { "[ok]" } else { "[--]" },
        ffmpeg.detalhe
    ));
    s.push_str(&format!(
        "  {} ffprobe: {}\n",
        if ffprobe.presente { "[ok]" } else { "[--]" },
        ffprobe.detalhe
    ));
    let msg = mensagem_video(ffmpeg, ffprobe);
    if !msg.is_empty() {
        s.push_str(&format!("  → {msg}\n"));
    }
    s
}

#[derive(serde::Serialize)]
struct Verificacao {
    presente: bool,
    detalhe: String,
}

fn verificar_programa(nome: &str) -> Verificacao {
    let saida = std::process::Command::new(nome)
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match saida {
        Ok(status) if status.success() => Verificacao {
            presente: true,
            detalhe: format!("respondendo ({})", status),
        },
        Ok(status) => Verificacao {
            presente: false,
            detalhe: format!("executável existe mas falhou ({})", status),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Verificacao {
            presente: false,
            detalhe: "não encontrado no PATH".into(),
        },
        Err(e) => Verificacao {
            presente: false,
            detalhe: format!("erro ao executar: {e}"),
        },
    }
}

fn mensagem_video(ffmpeg: &Verificacao, ffprobe: &Verificacao) -> &'static str {
    if ffmpeg.presente && ffprobe.presente {
        ""
    } else {
        "instale o ffmpeg para usar video.info e video.quadros"
    }
}

pub async fn sandbox(acao: SandboxAcao) -> anyhow::Result<()> {
    let op = opcoes();
    match acao {
        SandboxAcao::BaixarRuntimes => {
            for p in ExecutorWasm::novo(op.wasm.clone()).preparar().await? {
                println!("pronto: {}", p.display());
            }
        }
        SandboxAcao::PrepararWsl { tar } => {
            let log = ExecutorWsl::novo(op.casa.clone())
                .preparar(tar.as_deref())
                .await?;
            print!("{log}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn formata_cada_executor_com_o_que_fazer() {
        let v = json!({
            "escada": ["docker", "wasm"],
            "executores": [
                {"nome": "docker", "ordem": 0, "disponivel": false, "detalhe": "o daemon não respondeu",
                 "como_resolver": "abra o Docker Desktop",
                 "capacidades": {"linguagens": ["python", "bash"], "isolamento": "forte", "observacao": "x"}},
                {"nome": "wsl", "ordem": null, "disponivel": false, "detalhe": "só no Windows",
                 "como_resolver": "use o WASM",
                 "capacidades": {"linguagens": ["python"], "isolamento": "fraco", "observacao": "y"}},
                {"nome": "wasm", "ordem": 1, "disponivel": true, "detalhe": "pronto",
                 "capacidades": {"linguagens": ["python", "javascript"], "isolamento": "forte", "observacao": "z"}}
            ],
            "escolhido_por_linguagem": {"python": "wasm", "javascript": "wasm", "bash": null},
            "recomendacao": "Só o modo leve",
            "agentes_externos": [
                {"nome": "claude", "instalado": true, "versao": "2.1.0", "detalhe": "pronto"},
                {"nome": "codex", "instalado": false, "detalhe": "não encontrado",
                 "como_resolver": "rode codex login"}
            ]
        });
        let t = formatar(&v);
        assert!(
            t.contains("ordem (ZYLOS_CODIGO_EXECUTORES): docker → wasm"),
            "{t}"
        );
        assert!(t.contains("[--] docker: o daemon não respondeu"), "{t}");
        assert!(t.contains("como ligar: abra o Docker Desktop"), "{t}");
        assert!(t.contains("[--] wsl (fora da escada)"), "{t}");
        assert!(t.contains("[ok] wasm: pronto"), "{t}");
        assert!(t.contains("[ok] claude 2.1.0: pronto"), "{t}");
        assert!(t.contains("[--] codex: não encontrado"), "{t}");
        assert!(t.contains("como ligar: rode codex login"), "{t}");
        assert!(t.contains("bash: nenhum"), "{t}");
    }
}
