//! Comandos no terminal do editor: `codigo.executar` e as linguagens dele.

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_acp::agente::Sessao;
use zylos_acp::rpc::ErroRpc;
use zylos_ferramentas::{codigo, ErroFerramenta, Saida};

/// Quanto o editor tem para matar um comando que passou do tempo.
const PRAZO_PARAR: Duration = Duration::from_secs(10);
/// Limite de bytes de saída guardados pelo terminal.
const LIMITE_BYTES: u64 = 200_000;
/// Tempo padrão, em segundos, quando o pedido não traz `tempo_limite_s`.
const TEMPO_PADRAO: u64 = 120;
/// Maior tempo permitido, em segundos.
const TEMPO_MAXIMO: u64 = 600;
/// Texto acima disto é cortado para o modelo.
const LIMITE_TEXTO: usize = 20_000;
/// Quantos caracteres ficam do começo quando o texto é cortado.
const COMECO: usize = 8_000;
/// Quantos caracteres ficam do fim quando o texto é cortado.
const FIM: usize = 12_000;

/// Programa e argumentos para rodar `codigo` na `linguagem`.
fn programa_e_args(linguagem: &str, codigo: &str) -> Option<(String, Vec<String>)> {
    match linguagem {
        "bash" => Some(("bash".to_owned(), vec!["-c".to_owned(), codigo.to_owned()])),
        "powershell" => {
            let programa = if cfg!(windows) { "powershell" } else { "pwsh" };
            Some((
                programa.to_owned(),
                vec![
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    codigo.to_owned(),
                ],
            ))
        }
        "python" => {
            let programa = if cfg!(windows) { "python" } else { "python3" };
            Some((
                programa.to_owned(),
                vec!["-c".to_owned(), codigo.to_owned()],
            ))
        }
        "javascript" => Some(("node".to_owned(), vec!["-e".to_owned(), codigo.to_owned()])),
        _ => None,
    }
}

/// Título da ferramenta: a primeira linha do código, até 80 caracteres.
fn titulo(codigo: &str) -> String {
    let primeira = codigo.lines().next().unwrap_or("");
    primeira.chars().take(80).collect()
}

/// Texto para o modelo, cortando o meio quando passa de 20_000 caracteres.
fn texto_para_modelo(
    saida: &str,
    truncada: bool,
    codigo_saida: Option<i64>,
    sinal: Option<&str>,
    morto: bool,
    tempo_limite_s: u64,
) -> (String, Option<String>) {
    let mut texto = String::new();
    texto.push_str("executor: terminal do editor\n");
    match (codigo_saida, sinal) {
        (Some(codigo), _) => texto.push_str(&format!("código de saída: {codigo}")),
        (None, Some(sinal)) => texto.push_str(&format!("sem código (sinal {sinal})")),
        (None, None) => texto.push_str("sem código de saída"),
    }
    if morto {
        texto.push_str(&format!(" (morto: passou de {tempo_limite_s} s)"));
    }
    texto.push_str("\n--- saída ---\n");
    if truncada {
        texto.push_str("[o começo da saída foi cortado pelo editor]\n");
    }
    let total = saida.chars().count();
    if total <= LIMITE_TEXTO {
        texto.push_str(saida);
        return (texto, None);
    }
    texto.extend(saida.chars().take(COMECO));
    texto.push_str(&format!(
        "\n[... {} caracteres cortados ...]\n",
        total - COMECO - FIM
    ));
    texto.extend(saida.chars().skip(total - FIM));
    (texto, Some(saida.to_owned()))
}

/// Roda `codigo.executar` no terminal do editor.
pub(super) async fn rodar(
    sessao: &Sessao,
    id_pedido: &str,
    argumentos: &Value,
    cancelar: &CancellationToken,
) -> Result<Saida, ErroFerramenta> {
    let linguagem = argumentos
        .get("linguagem")
        .and_then(Value::as_str)
        .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta `linguagem`".to_owned()))?;
    let codigo = argumentos
        .get("codigo")
        .and_then(Value::as_str)
        .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta `codigo`".to_owned()))?;
    if codigo.trim().is_empty() {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "código vazio".to_owned(),
        ));
    }
    let tempo_limite_s = argumentos
        .get("tempo_limite_s")
        .and_then(Value::as_u64)
        .unwrap_or(TEMPO_PADRAO)
        .clamp(1, TEMPO_MAXIMO);
    let (programa, args) = programa_e_args(linguagem, codigo).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos(format!("linguagem desconhecida: {linguagem}"))
    })?;
    codigo::recusar_catastrofico(linguagem, codigo, &sessao.cwd)?;
    zylos_ferramentas::pacotes_comando::recusar_pacote_falso(linguagem, codigo, &sessao.cwd)
        .await?;

    let id_ferramenta = format!("terminal-{id_pedido}");
    sessao.ferramenta(&id_ferramenta, &titulo(codigo), "execute", argumentos, &[]);

    let pasta = sessao.cwd.to_string_lossy();
    let terminal = OnceLock::new();
    let ao_abrir = |tid: &str| {
        let conteudo = json!({"type": "terminal", "terminalId": tid});
        sessao.ferramenta_atualizada(&id_ferramenta, "in_progress", vec![conteudo.clone()]);
        let _ = terminal.set(conteudo);
    };
    // O tempo esgotado mata o comando mas guarda o que ele já escreveu.
    let parar = cancelar.child_token();
    let rodando = sessao.rodar_no_terminal(
        &programa,
        &args,
        Some(&pasta),
        LIMITE_BYTES,
        &parar,
        &ao_abrir,
    );
    tokio::pin!(rodando);
    let (resultado, morto) = tokio::select! {
        r = &mut rodando => (r, false),
        _ = tokio::time::sleep(Duration::from_secs(tempo_limite_s)) => {
            parar.cancel();
            // Um editor que não atende ao pedido de parar não prende a chamada.
            let r = tokio::time::timeout(PRAZO_PARAR, rodando).await;
            (r.unwrap_or_else(|_| Err(ErroRpc::interno("o comando não parou no tempo-limite"))), true)
        }
    };
    let fim = |estado: &str| {
        sessao.ferramenta_atualizada(
            &id_ferramenta,
            estado,
            terminal.get().cloned().into_iter().collect(),
        );
    };
    if cancelar.is_cancelled() {
        fim("failed");
        return Err(ErroFerramenta::Cancelada);
    }
    let saida_terminal = match resultado {
        Ok(saida) => saida,
        Err(e) => {
            fim("failed");
            return Err(ErroFerramenta::falhou(format!(
                "o terminal do editor falhou: {e}"
            )));
        }
    };
    let falhou = morto || saida_terminal.codigo != Some(0);
    fim(if falhou { "failed" } else { "completed" });

    let (texto, completa) = texto_para_modelo(
        &saida_terminal.saida,
        saida_terminal.truncada,
        saida_terminal.codigo,
        saida_terminal.sinal.as_deref(),
        morto,
        tempo_limite_s,
    );
    let mut saida = Saida::texto(texto);
    if let Some(completa) = completa {
        saida = saida.com_completa(completa);
    }
    let dados = json!({
        "executor": "terminal do editor",
        "codigo_saida": saida_terminal.codigo,
        "linguagem": linguagem,
        "mudou_arquivos": true,
        "morto": morto,
        "falhou": falhou,
    });
    Ok(saida.com_dados(dados))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bash_usa_c() {
        assert_eq!(
            programa_e_args("bash", "echo oi"),
            Some((
                "bash".to_owned(),
                vec!["-c".to_owned(), "echo oi".to_owned()]
            ))
        );
    }

    #[test]
    fn python_usa_c_com_interpretador_da_plataforma() {
        let esperado = if cfg!(windows) { "python" } else { "python3" };
        assert_eq!(
            programa_e_args("python", "print(1)"),
            Some((
                esperado.to_owned(),
                vec!["-c".to_owned(), "print(1)".to_owned()]
            ))
        );
    }

    #[test]
    fn powershell_usa_flags_e_interpretador_da_plataforma() {
        let esperado = if cfg!(windows) { "powershell" } else { "pwsh" };
        assert_eq!(
            programa_e_args("powershell", "Write-Host oi"),
            Some((
                esperado.to_owned(),
                vec![
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    "Write-Host oi".to_owned(),
                ]
            ))
        );
    }

    #[test]
    fn javascript_usa_node_e() {
        assert_eq!(
            programa_e_args("javascript", "console.log(1)"),
            Some((
                "node".to_owned(),
                vec!["-e".to_owned(), "console.log(1)".to_owned()]
            ))
        );
    }

    #[test]
    fn linguagem_desconhecida_nao_tem_programa() {
        assert_eq!(programa_e_args("ruby", "puts 1"), None);
    }

    #[test]
    fn texto_curto_leva_a_saida_inteira() {
        let (texto, completa) = texto_para_modelo("oi\n", false, Some(0), None, false, 120);
        assert_eq!(
            texto,
            "executor: terminal do editor\ncódigo de saída: 0\n--- saída ---\noi\n"
        );
        assert_eq!(completa, None);
    }

    #[test]
    fn texto_com_tempo_esgotado_marca_o_morto() {
        let (texto, _) = texto_para_modelo("parou\n", false, None, Some("SIGTERM"), true, 30);
        assert!(texto.contains("sem código (sinal SIGTERM) (morto: passou de 30 s)"));
    }

    #[test]
    fn texto_longo_corta_o_meio_e_guarda_a_completa() {
        let saida = "a".repeat(25_000);
        let (texto, completa) = texto_para_modelo(&saida, false, Some(0), None, false, 120);
        assert_eq!(completa.as_deref(), Some(saida.as_str()));
        assert!(texto.contains("[... 5000 caracteres cortados ...]"));
    }
}
