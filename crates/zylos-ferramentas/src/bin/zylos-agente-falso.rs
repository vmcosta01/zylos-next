//! Agente de código falso, só para os testes (F27): imita a saída de `claude -p
//! --output-format stream-json` e de `codex exec --json` sem rede nem modelo.
//!
//! - `--version`: imprime uma versão.
//! - Tarefa com "falhe": sai com código 3 e uma mensagem no stderr.
//! - Tarefa com "durma": dorme 30 s (para testar tempo e cancelamento).
//! - Tarefa com "edite", com permissão de escrita: cria `falso.txt` na pasta atual.
//! - Com `ZYLOS_FALSO_ARGS`, acrescenta os argumentos recebidos (uma linha JSON) nesse arquivo.

use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Ok(p) = std::env::var("ZYLOS_FALSO_ARGS") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            let _ = writeln!(f, "{}", serde_json::to_string(&args).unwrap_or_default());
        }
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
    let resposta = if editou {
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
    for l in linhas {
        println!("{l}");
    }
}
