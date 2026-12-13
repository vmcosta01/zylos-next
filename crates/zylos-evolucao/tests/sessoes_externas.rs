//! F56.11, critério de aceite com 10 sessões sintéticas (Claude Code e Codex) com chaves
//! falsas plantadas: nenhuma chave chega a proposta, conhecimento ou estado no disco; nada é
//! gravado na memória antes de aprovar; aprovar uma proposta grava só aquela.

use std::sync::Arc;

use serde_json::json;
use zylos_evolucao::sessoes_externas::{self as se, Programa};
use zylos_evolucao::{Desfecho, Evolucao, LivroEmMemoria, Pastas, Politica};

/// Chaves falsas: formatos conhecidos e uma "sem formato" que só a variável de ambiente
/// denuncia. Montadas em tempo de execução para o texto do teste não parecer chave de verdade
/// aos varredores de segredo.
fn plantadas() -> Vec<String> {
    let f = "FALSAfalsa".repeat(3);
    vec![
        format!("sk-ant-api03-{f}0123456789"),
        format!("ghp_{f}012345"),
        format!("AKIA{}", "FALSAFALSA012345"),
        format!("sk-proj-{f}0123456789ab"),
        format!("xox{}-123456789012-123456789012-{}", "b", &f[..20]),
        "chave-sem-formato-conhecido-77".to_string(),
    ]
}

fn claude(i: usize, chave: &str) -> String {
    [
        json!({"type":"user","message":{"role":"user","content":format!("Tarefa {i}: configure o deploy com a chave {chave}")}}),
        json!({"type":"assistant","message":{"role":"assistant","content":[
            {"type":"text","text":"Vou ler e editar."},
            {"type":"tool_use","name":"Read","input":{}},
            {"type":"tool_use","name":"Edit","input":{}},
            {"type":"tool_use","name":"Bash","input":{"command": format!("export K={chave}")}}
        ]}}),
        json!({"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"ok"}]}}),
        json!({"type":"user","message":{"role":"user","content":format!("Prefiro que os testes rodem antes do commit {i}")}}),
        json!({"type":"user","message":{"role":"user","content":format!("Lembre que a senha é {chave}")}}),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n")
}

fn codex(i: usize, chave: &str) -> String {
    let msg = |role: &str, t: &str| {
        json!({"type":"response_item","payload":{"type":"message","role":role,
            "content":[{"type": if role == "user" {"input_text"} else {"output_text"}, "text": t}]}})
    };
    [
        msg("user", &format!("<user_instructions>use {chave}</user_instructions>")),
        msg("user", &format!("rode a suíte {i} com OPENAI_API_KEY={chave}")),
        json!({"type":"response_item","payload":{"type":"function_call","name":"shell","arguments":"{}"}}),
        msg("assistant", "rodei"),
        msg("user", "Não é isso, use cargo nextest no lugar de cargo test"),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n")
}

fn tudo_no_disco(raiz: &std::path::Path) -> String {
    let mut s = String::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(p) = pilha.pop() {
        for e in std::fs::read_dir(&p).unwrap().flatten() {
            let c = e.path();
            if c.is_dir() {
                pilha.push(c);
            } else if let Ok(b) = std::fs::read(&c) {
                s.push_str(&String::from_utf8_lossy(&b));
            }
        }
    }
    s
}

#[tokio::test]
async fn dez_sessoes_com_chaves_plantadas() {
    let plantadas = plantadas();
    let segredos = se::segredos_do_ambiente([("MEU_TOKEN".to_string(), plantadas[5].clone())]);
    let mut sessoes = Vec::new();
    for i in 0..10 {
        let chave = plantadas[i % plantadas.len()].as_str();
        let (prog, texto) = if i % 2 == 0 {
            (Programa::ClaudeCode, claude(i, chave))
        } else {
            (Programa::Codex, codex(i, chave))
        };
        sessoes.push(se::ler_sessao(prog, &format!("s{i}"), &texto, &segredos));
    }
    for s in &sessoes {
        for f in &s.falas {
            for k in &plantadas {
                assert!(!f.texto.contains(k), "chave {k} ficou na fala: {}", f.texto);
            }
        }
    }
    let mut achados: Vec<se::Achado> = sessoes.iter().flat_map(se::memorias).collect();
    achados.extend(se::skills(&sessoes, 3, 5));
    // 5 preferências diferentes (Claude), 1 correção repetida por sessão (Codex) e a
    // sequência Read → Edit → Bash, que aparece nas 5 sessões do Claude Code.
    assert_eq!(
        achados.iter().filter(|a| a.rotulo == "preferencia").count(),
        5
    );
    assert_eq!(achados.iter().filter(|a| a.rotulo == "correcao").count(), 5);
    assert!(achados.iter().any(|a| a.tipo == "skill"), "{achados:?}");
    assert!(
        !achados
            .iter()
            .any(|a| a.texto.to_lowercase().contains("senha")),
        "fala com senha não vira memória"
    );

    let casa = tempfile::tempdir().unwrap();
    let ev = Evolucao::abrir(
        Pastas::na_casa(casa.path()),
        Politica::default(),
        Arc::new(LivroEmMemoria::default()),
    )
    .unwrap();
    let desfechos = se::propor(&ev, "local", &achados).await.unwrap();
    let ids: Vec<String> = desfechos
        .iter()
        .map(|d| match d {
            Desfecho::Pendente { proposta } => proposta.clone(),
            outro => panic!("tudo tem de esperar aprovação: {outro:?}"),
        })
        .collect();
    // As 5 correções iguais do Codex viram uma proposta só.
    assert_eq!(ids.len(), achados.len() - 4);
    let achados: Vec<&se::Achado> = {
        let mut vistas = std::collections::BTreeSet::new();
        achados
            .iter()
            .filter(|a| vistas.insert((a.tipo.clone(), a.texto.to_lowercase())))
            .collect()
    };

    let memoria = zylos_evolucao::memoria::caminho("local");
    assert_eq!(
        ev.conhecimento().ler(&memoria).unwrap(),
        None,
        "nada gravado antes de aprovar"
    );
    let disco = tudo_no_disco(casa.path());
    for k in &plantadas {
        assert!(!disco.contains(k), "chave {k} chegou ao disco");
    }

    // Aprovar uma memória grava só ela, com origem e recibo.
    let i = achados
        .iter()
        .position(|a| a.rotulo == "preferencia")
        .unwrap();
    ev.aprovar(&ids[i], "pessoa").await.unwrap();
    let texto = ev.conhecimento().ler(&memoria).unwrap().unwrap();
    assert_eq!(
        texto.lines().filter(|l| l.starts_with("- ")).count(),
        1,
        "{texto}"
    );
    assert!(texto.contains(&achados[i].texto) && texto.contains("‹recibo claude_code:s"));
}
