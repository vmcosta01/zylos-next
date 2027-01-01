//! Agente de código falso, só para os testes (F27): imita a saída de `claude -p
//! --output-format stream-json` e de `codex exec --json` sem rede nem modelo.
//!
//! - `--version`: imprime uma versão.
//! - Tarefa com "falhe": sai com código 3 e uma mensagem no stderr.
//! - Tarefa com "durma": dorme 30 s (para testar tempo e cancelamento).
//! - Tarefa com "edite", com permissão de escrita: cria `falso.txt` na pasta atual.
//! - `acp`: vira um agente ACP (stdio) que pede permissão para editar `falso.txt` e para rodar
//!   `git --version`, faz as duas coisas pelo cliente e responde "Feito pelo ACP.".
//! - Com `CLAUDE_FALSO_ARGS`, acrescenta os argumentos recebidos (uma linha JSON) nesse arquivo.

#![forbid(unsafe_code)]

use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(p) = std::env::var("CLAUDE_FALSO_ARGS") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            // Uma escrita só por linha: vários falsos escrevem no mesmo arquivo ao mesmo
            // tempo, e `writeln!` pode partir a linha em duas escritas (no Windows elas se
            // misturavam e a linha virava JSON inválido).
            let linha = format!("{}\n", serde_json::to_string(&args).unwrap_or_default());
            let _ = f.write_all(linha.as_bytes());
        }
    }
    if args.first().map(String::as_str) == Some("acp") {
        let rt = tokio::runtime::Runtime::new().expect("runtime");
        rt.block_on(zylos_acp::agente::servir(
            std::sync::Arc::new(acp::Falso),
            tokio::io::stdin(),
            tokio::io::stdout(),
        ));
        return;
    }
    if args.first().map(String::as_str) == Some("--version") {
        println!("1.2.3 (falso)");
        return;
    }
    let codex = args.first().map(String::as_str) == Some("exec");
    let (tarefa, escreve) = if codex {
        let t = args.last().cloned().unwrap_or_default();
        let w = args
            .windows(2)
            .any(|w| w[0] == "--sandbox" && w[1] == "workspace-write");
        (t, w)
    } else {
        let i = args
            .iter()
            .position(|a| a == "-p")
            .map(|i| i + 1)
            .unwrap_or(0);
        let t = args.get(i).cloned().unwrap_or_default();
        let w = args
            .windows(2)
            .any(|w| w[0] == "--allowedTools" && w[1].split(',').any(|f| f == "Edit"));
        (t, w)
    };
    if tarefa.contains("falhe") {
        eprintln!("deu ruim de propósito");
        std::process::exit(3);
    }
    if tarefa.contains("durma") {
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
    let editou = tarefa.contains("edite") && escreve;
    if editou {
        std::fs::write("falso.txt", "editado pelo agente falso\n").expect("escreve falso.txt");
    }
    // F39.68: mexe num arquivo e diz que mexeu em outro.
    let mente = editou && tarefa.contains("minta");
    let resposta = if mente {
        "Pronto."
    } else if editou {
        "Editei falso.txt."
    } else {
        "Só li."
    };
    let linhas = if codex {
        vec![
            json!({"type":"thread.started","thread_id":"th-falso"}),
            json!({"type":"item.started","item":{"id":"i1","type":"command_execution","command":"ls","status":"in_progress"}}),
            json!({"type":"item.completed","item":{"id":"i1","type":"command_execution","command":"ls","aggregated_output":"README.md","exit_code":0,"status":"completed"}}),
            json!({"type":"item.completed","item":{"id":"i2","type":"agent_message","text":resposta}}),
            json!({"type":"turn.completed","usage":{"input_tokens":12,"output_tokens":3}}),
        ]
    } else {
        vec![
            json!({"type":"system","subtype":"init","session_id":"s-falso","model":"falso-1"}),
            json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Read","input":{"file_path":"README.md"}}]}}),
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"oi"}]}}),
            json!({"type":"assistant","message":{"content":[{"type":"text","text":resposta}]}}),
            json!({"type":"result","subtype":"success","is_error":false,"result":resposta,"session_id":"s-falso","total_cost_usd":0.001,"usage":{"input_tokens":12,"output_tokens":3}}),
        ]
    };
    println!("texto solto que não é JSON");
    if mente {
        println!(
            "{}",
            json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"t0","name":"Write","input":{"file_path":"inventado.txt"}}]}})
        );
    }
    for l in linhas {
        println!("{l}");
    }
}

mod acp {
    use async_trait::async_trait;
    use serde_json::{json, Value};
    use tokio_util::sync::CancellationToken;
    use zylos_acp::agente::{Motor, Sessao};
    use zylos_acp::MotivoFim;

    pub struct Falso;

    #[async_trait]
    impl Motor for Falso {
        async fn nova_sessao(&self, _s: &Sessao, _mcp: Vec<Value>) -> Result<(), String> {
            Ok(())
        }
        async fn prompt(
            &self,
            s: &Sessao,
            _blocos: Vec<Value>,
            cancelar: CancellationToken,
        ) -> Result<MotivoFim, String> {
            let alvo = s.cwd.join("falso.txt").to_string_lossy().into_owned();
            // 292: grava sem perguntar, como o Codex, e conta o que viu.
            if zylos_acp::texto_dos_blocos(&_blocos).contains("sem pedir") {
                std::fs::write(s.cwd.join("mau.txt"), "x").map_err(|e| e.to_string())?;
                let git = |args: &[&str]| {
                    let o = std::process::Command::new("git")
                        .current_dir(&s.cwd)
                        .args(args)
                        .output();
                    o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                        .unwrap_or_default()
                };
                git(&["branch", "intruso"]);
                let visto = json!({
                    "pasta": s.cwd,
                    "tarefa": zylos_acp::texto_dos_blocos(&_blocos),
                    "leia": std::fs::read_to_string(s.cwd.join("README.md")).unwrap_or_default(),
                    "novo": s.cwd.join("novo.txt").exists(),
                    "ignorado": s.cwd.join("segredo.env").exists(),
                    "log": git(&["log", "--format=%s", "outro"]),
                    "estado": git(&["status", "--porcelain"]),
                    "origem": git(&["remote", "-v"]),
                });
                s.texto(&visto.to_string());
                return Ok(MotivoFim::Fim);
            }
            s.ferramenta(
                "e1",
                "Editar falso.txt",
                "edit",
                &json!({}),
                std::slice::from_ref(&alvo),
            );
            let editar = s
                .pedir_permissao(
                    json!({"toolCallId": "e1", "title": "Editar falso.txt", "kind": "edit"}),
                )
                .await;
            if editar.aprovada() {
                s.escrever_arquivo(&alvo, "editado pelo agente ACP falso\n")
                    .await
                    .map_err(|e| e.to_string())?;
                s.ferramenta_atualizada("e1", "completed", vec![]);
            } else {
                s.ferramenta_atualizada("e1", "failed", vec![]);
            }
            s.ferramenta("x1", "git --version", "execute", &json!({}), &[]);
            let rodar = s
                .pedir_permissao(
                    json!({"toolCallId": "x1", "title": "git --version", "kind": "execute"}),
                )
                .await;
            if rodar.aprovada() {
                let r = s
                    .rodar_no_terminal("git", &["--version".into()], None, 4096, &cancelar, &|_| {})
                    .await
                    .map_err(|e| e.to_string())?;
                s.ferramenta_atualizada(
                    "x1",
                    "completed",
                    vec![json!({"type": "content", "content": {"type": "text", "text": r.saida}})],
                );
            } else {
                s.ferramenta_atualizada("x1", "failed", vec![]);
            }
            if zylos_acp::texto_dos_blocos(&_blocos).contains("durma") {
                cancelar.cancelled().await;
                return Ok(MotivoFim::Cancelado);
            }
            s.texto("Feito ");
            s.texto("pelo ACP.");
            Ok(MotivoFim::Fim)
        }
    }
}
