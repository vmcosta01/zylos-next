//! F34.5: investigador de CI vermelho. Veio do `zylos-soar` (arquivado no F20) para o gateway, onde a rota `ci_api` usa.
//!
//! Investigador de CI vermelho e modo GitHub para o zylos-next.
//!
//! Módulo puro (sem rede, sem async) que classifica falhas de workflow,
//! calcula métricas de confiabilidade, detecta menções em comentários e
//! gera relatórios em Markdown e JSON.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Tipo de falha identificada no job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoFalha {
    /// Falha de infraestrutura (runner, rede, disco, timeout, etc).
    Confiabilidade,
    /// Falha no código fonte ou testes.
    Codigo,
    /// Não foi possível classificar.
    Desconhecida,
}

/// Representa um job que falhou em um workflow run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobVermelho {
    /// ID da execução do workflow.
    pub run_id: u64,
    /// Nome do job.
    pub job: String,
    /// SHA do commit.
    pub commit: String,
    /// Conteúdo bruto do log.
    pub log: String,
    /// Conclusão reportada pela API ("failure", "cancelled", "timed_out").
    pub conclusao: String,
}

/// Resultado da classificação de um job vermelho.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Diagnostico {
    /// ID da execução.
    pub run_id: u64,
    /// Nome do job.
    pub job: String,
    /// Classificação da falha.
    pub tipo: TipoFalha,
    /// Motivo resumido da falha.
    pub motivo: String,
    /// Trecho relevante do log (até 600 chars).
    pub trecho: String,
    /// Arquivo onde ocorreu o erro, se aplicável.
    pub arquivo: Option<String>,
    /// Linha onde ocorreu o erro, se aplicável.
    pub linha: Option<u32>,
    /// Sugestão de ação em português.
    pub sugestao: String,
}

/// Dados de uma execução de CI para cálculo de métricas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunCi {
    /// ID da execução.
    pub run_id: u64,
    /// SHA do commit.
    pub commit: String,
    /// Nome do workflow.
    pub workflow: String,
    /// Conclusão ("success", "failure", "cancelled", "timed_out").
    pub conclusao: String,
    /// Número da tentativa (1 = primeira).
    pub tentativa: u32,
    /// Duração total em segundos.
    pub duracao_s: u64,
    /// Tempo em fila em segundos.
    pub fila_s: u64,
}

/// Métricas agregadas de confiabilidade da CI.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metricas {
    /// Total de runs analisados.
    pub total: usize,
    /// Runs com sucesso.
    pub verdes: usize,
    /// Runs com falha.
    pub vermelhos: usize,
    /// Runs cancelados ou estouraram timeout.
    pub cancelados: usize,
    /// Commits que falharam e passaram em outra tentativa (instáveis).
    pub instaveis: usize,
    /// Taxa de sucesso (0.0 a 1.0).
    pub taxa_sucesso: f64,
    /// Mediana do tempo de fila em segundos.
    pub fila_mediana_s: u64,
    /// Mediana da duração em segundos.
    pub duracao_mediana_s: u64,
}

/// Menção ao bot em comentário de PR ou issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mencao {
    /// Texto do pedido após a menção.
    pub pedido: String,
}

/// Etapa atual do processamento do investigador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etapa {
    /// Lendo logs e dados.
    Lendo,
    /// Classificando falhas.
    Classificando,
    /// Aplicando correções automáticas.
    Corrigindo,
    /// Processamento concluído com sucesso.
    Pronto,
    /// Ocorreu um erro fatal no investigador.
    Falhou,
}

/// Classifica um job vermelho como falha de código, confiabilidade ou desconhecida.
///
/// Regras de precedência: erros de compilação/teste com arquivo:linha vencem
/// sobre padrões de confiabilidade quando ambos estiverem presentes.
pub fn classificar(job: &JobVermelho) -> Diagnostico {
    let log = &job.log;
    let conclusao = job.conclusao.as_str();

    // Tenta extrair erro de código primeiro (maior prioridade)
    if let Some(diag) = tentar_classificar_codigo(job) {
        return diag;
    }

    // Verifica padrões de confiabilidade
    if let Some(diag) = tentar_classificar_confiabilidade(job) {
        return diag;
    }

    // Cancelled/timed_out sem erro de código explícito é confiabilidade
    if conclusao == "cancelled" || conclusao == "timed_out" {
        return Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Confiabilidade,
            motivo: format!("Job {} sem erro de código evidente", conclusao),
            trecho: extrair_trecho(log, 0, 3),
            arquivo: None,
            linha: None,
            sugestao: "Repetir o job; não mexer no código.".to_string(),
        };
    }

    Diagnostico {
        run_id: job.run_id,
        job: job.job.clone(),
        tipo: TipoFalha::Desconhecida,
        motivo: "Padrão de falha não reconhecido".to_string(),
        trecho: extrair_trecho(log, 0, 3),
        arquivo: None,
        linha: None,
        sugestao: "Investigar manualmente os logs completos.".to_string(),
    }
}

/// Calcula métricas de confiabilidade para uma lista de runs.
pub fn metricas(runs: &[RunCi]) -> Metricas {
    if runs.is_empty() {
        return Metricas {
            total: 0,
            verdes: 0,
            vermelhos: 0,
            cancelados: 0,
            instaveis: 0,
            taxa_sucesso: 0.0,
            fila_mediana_s: 0,
            duracao_mediana_s: 0,
        };
    }

    let total = runs.len();
    let verdes = runs.iter().filter(|r| r.conclusao == "success").count();
    let vermelhos = runs.iter().filter(|r| r.conclusao == "failure").count();
    let cancelados = runs
        .iter()
        .filter(|r| r.conclusao == "cancelled" || r.conclusao == "timed_out")
        .count();

    // Instáveis: commits que têm pelo menos um failure e pelo menos um success
    // no mesmo workflow
    let mut por_workflow_commit: HashMap<(String, String), Vec<&RunCi>> = HashMap::new();
    for run in runs {
        por_workflow_commit
            .entry((run.workflow.clone(), run.commit.clone()))
            .or_default()
            .push(run);
    }

    let instaveis = por_workflow_commit
        .values()
        .filter(|group| {
            let tem_sucesso = group.iter().any(|r| r.conclusao == "success");
            let tem_falha = group.iter().any(|r| r.conclusao == "failure");
            tem_sucesso && tem_falha
        })
        .count();

    let taxa_sucesso = if total > 0 {
        verdes as f64 / total as f64
    } else {
        0.0
    };

    let mut filas: Vec<u64> = runs.iter().map(|r| r.fila_s).collect();
    filas.sort_unstable();
    let fila_mediana_s = mediana(&filas);

    let mut duracoes: Vec<u64> = runs.iter().map(|r| r.duracao_s).collect();
    duracoes.sort_unstable();
    let duracao_mediana_s = mediana(&duracoes);

    Metricas {
        total,
        verdes,
        vermelhos,
        cancelados,
        instaveis,
        taxa_sucesso,
        fila_mediana_s,
        duracao_mediana_s,
    }
}

/// Detecta menção ao gatilho em corpo de comentário, ignorando blocos de código e citações.
///
/// O gatilho deve ser palavra inteira. Retorna o texto após a menção até o fim da linha.
pub fn mencao(corpo: &str, gatilho: &str) -> Option<Mencao> {
    // Remove blocos de código fenced (```)
    let sem_blocos = remover_blocos_codigo(corpo);

    for linha in sem_blocos.lines() {
        let trim = linha.trim();
        // Ignora linhas de citação
        if trim.starts_with('>') {
            continue;
        }

        if let Some(pos) = encontrar_gatilho_palavra_inteira(trim, gatilho) {
            let apos = pos + gatilho.len();
            let pedido = trim[apos..].trim().to_string();
            return Some(Mencao { pedido });
        }
    }

    None
}

/// Gera comentário de progresso em Markdown com marcador para edição in-place.
pub fn comentario_progresso(
    etapa: Etapa,
    diagnosticos: &[Diagnostico],
    link_execucao: Option<&str>,
) -> String {
    let mut s = String::from("<!-- zylos-ci -->\n\n");

    // Checklist de etapas
    let etapas = [
        (Etapa::Lendo, "Lendo logs"),
        (Etapa::Classificando, "Classificando falhas"),
        (Etapa::Corrigindo, "Corrigindo automaticamente"),
        (Etapa::Pronto, "Concluído"),
    ];

    for (et, nome) in &etapas {
        let icone = if *et == etapa {
            match etapa {
                Etapa::Falhou => "✱",
                _ => "✓",
            }
        } else if etapa_ordinal(etapa) > etapa_ordinal(*et) {
            "✓"
        } else {
            "○"
        };
        s.push_str(&format!("- {} {}\n", icone, nome));
    }

    if etapa == Etapa::Falhou {
        s.push_str("\n⚠️ O investigador encontrou um erro interno.\n");
    }

    // Tabela de diagnósticos
    if !diagnosticos.is_empty() {
        s.push_str("\n| Job | Tipo | Motivo |\n");
        s.push_str("|-----|------|--------|\n");
        for d in diagnosticos {
            let tipo_str = match d.tipo {
                TipoFalha::Codigo => "Código",
                TipoFalha::Confiabilidade => "Confiabilidade",
                TipoFalha::Desconhecida => "Desconhecida",
            };
            s.push_str(&format!("| {} | {} | {} |\n", d.job, tipo_str, d.motivo));
        }
    }

    if let Some(link) = link_execucao {
        s.push_str(&format!("\n [Ver execução]({})\n", link));
    }

    s.push_str("\n_Feito pelo zylos_\n");
    s
}

/// Gera saída JSON estruturada do investigador.
pub fn saida_json(diagnosticos: &[Diagnostico]) -> serde_json::Value {
    let tem_codigo = diagnosticos.iter().any(|d| d.tipo == TipoFalha::Codigo);
    let tem_confiabilidade = diagnosticos
        .iter()
        .any(|d| d.tipo == TipoFalha::Confiabilidade);
    let vazio = diagnosticos.is_empty();

    let conclusao = if vazio {
        "nada"
    } else if tem_codigo && tem_confiabilidade {
        "misto"
    } else if tem_codigo {
        "codigo"
    } else if tem_confiabilidade {
        "confiabilidade"
    } else {
        "nada"
    };

    let repetir_ci = !vazio
        && diagnosticos
            .iter()
            .all(|d| d.tipo == TipoFalha::Confiabilidade);
    let corrigir_codigo = tem_codigo;

    let diags_json: Vec<serde_json::Value> = diagnosticos
        .iter()
        .map(|d| {
            serde_json::json!({
                "run_id": d.run_id,
                "job": d.job,
                "tipo": d.tipo,
                "motivo": d.motivo,
                "trecho": d.trecho,
                "arquivo": d.arquivo,
                "linha": d.linha,
                "sugestao": d.sugestao,
            })
        })
        .collect();

    // Hash determinístico para idempotência
    let hash_input = format!("{:?}{:?}", conclusao, diags_json);
    let mut hasher = Sha256::new();
    hasher.update(hash_input.as_bytes());
    let hash = hex::encode(hasher.finalize());

    serde_json::json!({
        "conclusao": conclusao,
        "diagnosticos": diags_json,
        "repetir_ci": repetir_ci,
        "corrigir_codigo": corrigir_codigo,
        "hash": hash,
    })
}

// ---------------------------------------------------------------------------
// Funções privadas
// ---------------------------------------------------------------------------

/// Tenta classificar como falha de código extraindo arquivo e linha.
fn tentar_classificar_codigo(job: &JobVermelho) -> Option<Diagnostico> {
    let log = &job.log;

    // error[E####]
    if let Some(caps) = regex_lite_find(log, r"error\[E\d+\]") {
        let (arquivo, linha) = extrair_localizacao(log, caps.0);
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: caps.1.to_string(),
            trecho: extrair_trecho_contexto(log, caps.0, 2),
            arquivo: arquivo.clone(),
            linha,
            sugestao: format!(
                "Corrigir erro de compilação{}.",
                localizacao_str(&arquivo, linha)
            ),
        });
    }

    // error: could not compile
    if let Some(caps) = regex_lite_find(log, "error: could not compile") {
        let (arquivo, linha) = extrair_localizacao(log, caps.0);
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: "Erro de compilação".to_string(),
            trecho: extrair_trecho_contexto(log, caps.0, 2),
            arquivo: arquivo.clone(),
            linha,
            sugestao: format!(
                "Corrigir erro de compilação{}.",
                localizacao_str(&arquivo, linha)
            ),
        });
    }

    // test ... FAILED
    if let Some(caps) = regex_lite_find(log, r"test .* \.\.\. FAILED") {
        // Procura panicked at próximo
        let (arquivo, linha) = if let Some(pan) = regex_lite_find(log, r"panicked at") {
            extrair_localizacao_panicked(log, pan.0)
        } else {
            (None, None)
        };
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: caps.1.to_string(),
            trecho: extrair_trecho_contexto(log, caps.0, 2),
            arquivo: arquivo.clone(),
            linha,
            sugestao: format!("Corrigir teste falho{}.", localizacao_str(&arquivo, linha)),
        });
    }

    // panicked at (sem test FAILED antes)
    if let Some(caps) = regex_lite_find(log, r"panicked at") {
        let (arquivo, linha) = extrair_localizacao_panicked(log, caps.0);
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: "Panic em teste ou runtime".to_string(),
            trecho: extrair_trecho_contexto(log, caps.0, 2),
            arquivo: arquivo.clone(),
            linha,
            sugestao: format!("Corrigir panic{}.", localizacao_str(&arquivo, linha)),
        });
    }

    // Diff in (rustfmt)
    if log.contains("Diff in") {
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: "Formatação incorreta (rustfmt)".to_string(),
            trecho: extrair_trecho(log, 0, 5),
            arquivo: None,
            linha: None,
            sugestao: "Executar `cargo fmt` e commitar as mudanças.".to_string(),
        });
    }

    // clippy::
    if let Some(caps) = regex_lite_find(log, r"clippy::") {
        let (arquivo, linha) = extrair_localizacao(log, caps.0);
        return Some(Diagnostico {
            run_id: job.run_id,
            job: job.job.clone(),
            tipo: TipoFalha::Codigo,
            motivo: format!("Lint clippy: {}", caps.1),
            trecho: extrair_trecho_contexto(log, caps.0, 2),
            arquivo: arquivo.clone(),
            linha,
            sugestao: format!("Corrigir lint clippy{}.", localizacao_str(&arquivo, linha)),
        });
    }

    // warning com -D warnings
    if log.contains("-D warnings") {
        if let Some(caps) = regex_lite_find(log, r"warning: .*") {
            let (arquivo, linha) = extrair_localizacao(log, caps.0);
            return Some(Diagnostico {
                run_id: job.run_id,
                job: job.job.clone(),
                tipo: TipoFalha::Codigo,
                motivo: format!("Warning tratado como erro (-D warnings): {}", caps.1),
                trecho: extrair_trecho_contexto(log, caps.0, 2),
                arquivo: arquivo.clone(),
                linha,
                sugestao: format!("Corrigir warning{}.", localizacao_str(&arquivo, linha)),
            });
        }
    }

    None
}

/// Tenta classificar como falha de confiabilidade.
fn tentar_classificar_confiabilidade(job: &JobVermelho) -> Option<Diagnostico> {
    let log = &job.log;

    let padroes: &[(&str, &str)] = &[
        (
            "The runner has received a shutdown signal",
            "Runner recebeu sinal de desligamento",
        ),
        (
            "lost communication with the server",
            "Perda de comunicação com o servidor",
        ),
        ("No space left on device", "Disco cheio no runner"),
        ("Could not resolve host", "Falha de DNS"),
        ("connection reset", "Conexão resetada"),
        ("503 Service Unavailable", "Serviço indisponível (503)"),
        ("rate limit", "Rate limit do GitHub atingido"),
        ("LNK1102", "Linker sem memória (LNK1102)"),
        ("out of memory", "Memória insuficiente (OOM)"),
        (
            "The operation was canceled",
            "Operação cancelada pela infraestrutura",
        ),
        (
            "exceeded the maximum execution time",
            "Tempo máximo de execução excedido",
        ),
        ("Failed to download", "Falha ao baixar dependência/artefato"),
    ];

    for &(padrao, motivo) in padroes {
        if log.contains(padrao) {
            return Some(Diagnostico {
                run_id: job.run_id,
                job: job.job.clone(),
                tipo: TipoFalha::Confiabilidade,
                motivo: motivo.to_string(),
                trecho: extrair_trecho_proximo(log, padrao, 2),
                arquivo: None,
                linha: None,
                sugestao: "Repetir o job; não mexer no código.".to_string(),
            });
        }
    }

    None
}

/// Busca simples por substring retornando (posição, texto_encontrado).
/// Para padrões regex-like, usa busca literal dos caracteres especiais como parte da string.
fn regex_lite_find<'a>(texto: &'a str, padrao: &str) -> Option<(usize, &'a str)> {
    // Se o padrão contém caracteres regex, fazemos busca heurística
    if padrao.contains(r"\d") || padrao.contains(".*") || padrao.contains(r"\.") {
        return regex_heuristica(texto, padrao);
    }
    texto
        .find(padrao)
        .map(|pos| (pos, &texto[pos..pos + padrao.len()]))
}

/// Heurística simples para padrões regex comuns usados neste módulo.
fn regex_heuristica<'a>(texto: &'a str, padrao: &str) -> Option<(usize, &'a str)> {
    // error[E\d+]
    if padrao == r"error\[E\d+\]" {
        let idx = texto.find("error[E")?;
        let resto = &texto[idx + 7..];
        let fim = resto.find(']')?;
        let num = &resto[..fim];
        if num.chars().all(|c| c.is_ascii_digit()) && !num.is_empty() {
            let len = 7 + fim + 1;
            return Some((idx, &texto[idx..idx + len]));
        }
        return None;
    }

    // test .* ... FAILED
    if padrao == r"test .* \.\.\. FAILED" {
        let search = "test ";
        let suffix = " ... FAILED";
        let mut start = 0;
        while let Some(idx) = texto[start..].find(search) {
            let abs = start + idx;
            let after_test = &texto[abs + 5..];
            if let Some(end_rel) = after_test.find(suffix) {
                let len = 5 + end_rel + suffix.len();
                return Some((abs, &texto[abs..abs + len]));
            }
            start = abs + 5;
        }
        return None;
    }

    // panicked at
    if padrao == "panicked at" {
        return texto
            .find("panicked at")
            .map(|pos| (pos, &texto[pos..pos + 11]));
    }

    // clippy::
    if padrao == r"clippy::" {
        if let Some(pos) = texto.find("clippy::") {
            let resto = &texto[pos + 8..];
            let fim = resto
                .find(|c: char| !c.is_alphanumeric() && c != '_' && c != ':')
                .unwrap_or(resto.len());
            let nome = &resto[..fim];
            if !nome.is_empty() {
                let len = 8 + fim;
                return Some((pos, &texto[pos..pos + len]));
            }
        }
        return None;
    }

    // warning: .*
    if padrao == r"warning: .*" {
        if let Some(pos) = texto.find("warning: ") {
            let resto = &texto[pos + 9..];
            let fim = resto.find('\n').unwrap_or(resto.len());
            let msg = resto[..fim].trim_end();
            let len = 9 + fim;
            return Some((pos, &texto[pos..pos + len.min(msg.len() + 9)]));
        }
        return None;
    }

    None
}

/// Extrai arquivo e linha do padrão `--> caminho.rs:12:5`.
fn extrair_localizacao(log: &str, pos_referencia: usize) -> (Option<String>, Option<u32>) {
    // Procura --> nas proximidades (até 2000 bytes antes/depois)
    let inicio = pos_referencia.saturating_sub(2000);
    let fim = (pos_referencia + 2000).min(log.len());
    let janela = &log[inicio..fim];

    if let Some(seta) = janela.find("-->") {
        let depois = janela[seta + 3..].trim_start();
        let linha_raw = depois.lines().next().unwrap_or("");
        return parse_arquivo_linha(linha_raw.trim());
    }

    (None, None)
}

/// Extrai arquivo e linha do padrão `panicked at caminho.rs:12:5`.
fn extrair_localizacao_panicked(log: &str, pos: usize) -> (Option<String>, Option<u32>) {
    let depois = &log[pos + 11..]; // "panicked at" = 11 chars
    let linha_raw = depois.lines().next().unwrap_or("").trim();
    // Remove aspas e mensagens extras
    let limpo = linha_raw
        .trim_start_matches(['"', '\''])
        .split(['"', '\''])
        .next()
        .unwrap_or(linha_raw);
    parse_arquivo_linha(limpo.trim())
}

/// Parseia `caminho/arquivo.rs:12:5` ou `caminho/arquivo.rs:12`.
fn parse_arquivo_linha(s: &str) -> (Option<String>, Option<u32>) {
    // Formato: path/file.rs:linha:coluna ou path/file.rs:linha (o rustc novo põe ":" no fim).
    let s = s.trim_end_matches(':');
    let partes: Vec<&str> = s.rsplitn(3, ':').collect();
    match partes.len() {
        3 => {
            // col:linha:arquivo (reverso)
            let linha = partes[1].parse::<u32>().ok();
            let arquivo = partes[2].to_string();
            if !arquivo.is_empty() && arquivo.contains('.') {
                (Some(arquivo), linha)
            } else {
                (None, None)
            }
        }
        2 => {
            let linha = partes[0].parse::<u32>().ok();
            let arquivo = partes[1].to_string();
            if !arquivo.is_empty() && arquivo.contains('.') {
                (Some(arquivo), linha)
            } else {
                (None, None)
            }
        }
        _ => (None, None),
    }
}

/// Extrai trecho do log centrado numa posição com N linhas de contexto.
fn extrair_trecho_contexto(log: &str, pos: usize, contexto: usize) -> String {
    let linhas: Vec<&str> = log.lines().collect();
    let linha_idx = byte_offset_para_linha(log, pos);
    let inicio = linha_idx.saturating_sub(contexto);
    let fim = (linha_idx + contexto + 1).min(linhas.len());
    let trecho: String = linhas[inicio..fim].join("\n");
    limitar_trecho(&trecho, 600)
}

/// Extrai trecho próximo a uma substring com N linhas de contexto.
fn extrair_trecho_proximo(log: &str, substr: &str, contexto: usize) -> String {
    if let Some(pos) = log.find(substr) {
        extrair_trecho_contexto(log, pos, contexto)
    } else {
        extrair_trecho(log, 0, 3)
    }
}

/// Extrai N linhas do log a partir de uma linha inicial.
fn extrair_trecho(log: &str, inicio_linha: usize, qtd: usize) -> String {
    let linhas: Vec<&str> = log.lines().collect();
    let fim = (inicio_linha + qtd).min(linhas.len());
    let trecho: String = linhas[inicio_linha..fim].join("\n");
    limitar_trecho(&trecho, 600)
}

/// Limita trecho a max_chars caracteres.
fn limitar_trecho(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let mut truncado = s[..max].to_string();
        truncado.push_str("\n... (truncado)");
        truncado
    }
}

/// Converte byte offset para índice de linha.
fn byte_offset_para_linha(texto: &str, offset: usize) -> usize {
    let safe_offset = offset.min(texto.len());
    texto[..safe_offset].matches('\n').count()
}

/// Formata localização para mensagem de sugestão.
fn localizacao_str(arquivo: &Option<String>, linha: Option<u32>) -> String {
    match (arquivo, linha) {
        (Some(a), Some(l)) => format!(" em {}:{} ", a, l),
        (Some(a), None) => format!(" em {} ", a),
        _ => String::new(),
    }
}

/// Calcula mediana de slice ordenado.
fn mediana(valores: &[u64]) -> u64 {
    if valores.is_empty() {
        return 0;
    }
    let mid = valores.len() / 2;
    if valores.len().is_multiple_of(2) {
        (valores[mid - 1] + valores[mid]) / 2
    } else {
        valores[mid]
    }
}

/// Remove blocos de código fenced (```) do texto.
fn remover_blocos_codigo(texto: &str) -> String {
    let mut resultado = String::with_capacity(texto.len());
    let mut dentro_bloco = false;

    for linha in texto.lines() {
        let trim = linha.trim();
        if trim.starts_with("```") {
            dentro_bloco = !dentro_bloco;
            continue;
        }
        if !dentro_bloco {
            resultado.push_str(linha);
            resultado.push('\n');
        }
    }

    resultado
}

/// Encontra gatilho como palavra inteira na linha.
fn encontrar_gatilho_palavra_inteira(linha: &str, gatilho: &str) -> Option<usize> {
    let mut start = 0;
    while let Some(pos) = linha[start..].find(gatilho) {
        let abs = start + pos;
        let antes_ok = abs == 0 || {
            let c = linha.as_bytes()[abs - 1];
            !c.is_ascii_alphanumeric() && c != b'_'
        };
        let depois = abs + gatilho.len();
        let depois_ok = depois >= linha.len() || {
            let c = linha.as_bytes()[depois];
            !c.is_ascii_alphanumeric() && c != b'_'
        };
        if antes_ok && depois_ok {
            return Some(abs);
        }
        start = abs + 1;
    }
    None
}

/// Ordinal da etapa para comparação.
fn etapa_ordinal(etapa: Etapa) -> u8 {
    match etapa {
        Etapa::Lendo => 0,
        Etapa::Classificando => 1,
        Etapa::Corrigindo => 2,
        Etapa::Pronto => 3,
        Etapa::Falhou => 4,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn job_vermelho(log: &str, conclusao: &str) -> JobVermelho {
        JobVermelho {
            run_id: 100,
            job: "build".to_string(),
            commit: "abc123".to_string(),
            log: log.to_string(),
            conclusao: conclusao.to_string(),
        }
    }

    #[test]
    fn ci_repair_classifies_source_vs_reliability() {
        // 1. Erro de compilação rustc
        let j1 = job_vermelho(
            "error[E0382]: use of moved value\n  --> src/main.rs:42:5\n   |\n42 |     println!(\"{}\", x);\n   |              ^",
            "failure",
        );
        let d1 = classificar(&j1);
        assert_eq!(d1.tipo, TipoFalha::Codigo);
        assert_eq!(d1.arquivo.as_deref(), Some("src/main.rs"));
        assert_eq!(d1.linha, Some(42));

        // 2. Teste FAILED com panicked at
        let j2 = job_vermelho(
            "test tests::foo ... FAILED\npanicked at tests/foo.rs:10:5:\nassertion failed",
            "failure",
        );
        let d2 = classificar(&j2);
        assert_eq!(d2.tipo, TipoFalha::Codigo);
        assert_eq!(d2.arquivo.as_deref(), Some("tests/foo.rs"));
        assert_eq!(d2.linha, Some(10));

        // 3. rustfmt Diff
        let j3 = job_vermelho("Diff in src/lib.rs at line 5:\n-foo\n+bar", "failure");
        let d3 = classificar(&j3);
        assert_eq!(d3.tipo, TipoFalha::Codigo);
        assert!(d3.motivo.contains("rustfmt"));

        // 4. Runner shutdown (confiabilidade)
        let j4 = job_vermelho(
            "The runner has received a shutdown signal. This can happen when the runner service is stopped.",
            "failure",
        );
        let d4 = classificar(&j4);
        assert_eq!(d4.tipo, TipoFalha::Confiabilidade);

        // 5. Disco cheio (confiabilidade)
        let j5 = job_vermelho("No space left on device", "failure");
        let d5 = classificar(&j5);
        assert_eq!(d5.tipo, TipoFalha::Confiabilidade);

        // 6. Cancelado sem erro de código
        let j6 = job_vermelho("Starting job...\nUploading artifacts...", "cancelled");
        let d6 = classificar(&j6);
        assert_eq!(d6.tipo, TipoFalha::Confiabilidade);
    }

    #[test]
    fn extracao_arquivo_linha_rustc() {
        let log = "error[E0308]: mismatched types\n  --> crates/foo/src/bar.rs:99:13\n   |";
        let j = job_vermelho(log, "failure");
        let d = classificar(&j);
        assert_eq!(d.arquivo.as_deref(), Some("crates/foo/src/bar.rs"));
        assert_eq!(d.linha, Some(99));
    }

    #[test]
    fn extracao_arquivo_linha_panicked() {
        let log = "thread 'main' panicked at src/utils.rs:27:9:\ncalled `Result::unwrap()`";
        let j = job_vermelho(log, "failure");
        let d = classificar(&j);
        assert_eq!(d.arquivo.as_deref(), Some("src/utils.rs"));
        assert_eq!(d.linha, Some(27));
    }

    #[test]
    fn metricas_com_instavel() {
        let runs = vec![
            RunCi {
                run_id: 1,
                commit: "aaa".to_string(),
                workflow: "ci.yml".to_string(),
                conclusao: "failure".to_string(),
                tentativa: 1,
                duracao_s: 120,
                fila_s: 10,
            },
            RunCi {
                run_id: 2,
                commit: "aaa".to_string(),
                workflow: "ci.yml".to_string(),
                conclusao: "success".to_string(),
                tentativa: 2,
                duracao_s: 100,
                fila_s: 20,
            },
            RunCi {
                run_id: 3,
                commit: "bbb".to_string(),
                workflow: "ci.yml".to_string(),
                conclusao: "success".to_string(),
                tentativa: 1,
                duracao_s: 90,
                fila_s: 5,
            },
        ];
        let m = metricas(&runs);
        assert_eq!(m.total, 3);
        assert_eq!(m.verdes, 2);
        assert_eq!(m.vermelhos, 1);
        assert_eq!(m.instaveis, 1); // aaa falhou e passou
        assert!((m.taxa_sucesso - 2.0 / 3.0).abs() < f64::EPSILON);
        assert_eq!(m.fila_mediana_s, 10);
        assert_eq!(m.duracao_mediana_s, 100);
    }

    #[test]
    fn mencao_palavra_inteira_valida() {
        let corpo = "Oi @zylos investiga essa falha por favor";
        let m = mencao(corpo, "@zylos");
        assert_eq!(
            m,
            Some(Mencao {
                pedido: "investiga essa falha por favor".to_string()
            })
        );
    }

    #[test]
    fn mencao_nao_match_parial() {
        let corpo = "@zylosbot faz algo";
        assert_eq!(mencao(corpo, "@zylos"), None);
    }

    #[test]
    fn mencao_ignora_bloco_codigo() {
        let corpo = "```\n@zylos faz algo\n```\nTexto normal aqui";
        assert_eq!(mencao(corpo, "@zylos"), None);
    }

    #[test]
    fn mencao_ignora_citacao() {
        let corpo = "> @zylos faz algo\nTexto normal";
        assert_eq!(mencao(corpo, "@zylos"), None);
    }

    #[test]
    fn comentario_contem_marcador() {
        let c = comentario_progresso(Etapa::Pronto, &[], None);
        assert!(c.starts_with("<!-- zylos-ci -->"));
        assert!(c.contains("_Feito pelo zylos_"));
        assert!(c.contains("✓"));
    }

    #[test]
    fn saida_json_misto() {
        let diags = vec![
            Diagnostico {
                run_id: 1,
                job: "build".to_string(),
                tipo: TipoFalha::Codigo,
                motivo: "Erro".to_string(),
                trecho: String::new(),
                arquivo: None,
                linha: None,
                sugestao: String::new(),
            },
            Diagnostico {
                run_id: 2,
                job: "deploy".to_string(),
                tipo: TipoFalha::Confiabilidade,
                motivo: "Timeout".to_string(),
                trecho: String::new(),
                arquivo: None,
                linha: None,
                sugestao: String::new(),
            },
        ];
        let json = saida_json(&diags);
        assert_eq!(json["conclusao"], "misto");
        assert_eq!(json["repetir_ci"], false);
        assert_eq!(json["corrigir_codigo"], true);
    }

    #[test]
    fn saida_json_tudo_confiabilidade() {
        let diags = vec![Diagnostico {
            run_id: 1,
            job: "build".to_string(),
            tipo: TipoFalha::Confiabilidade,
            motivo: "Runner".to_string(),
            trecho: String::new(),
            arquivo: None,
            linha: None,
            sugestao: String::new(),
        }];
        let json = saida_json(&diags);
        assert_eq!(json["conclusao"], "confiabilidade");
        assert_eq!(json["repetir_ci"], true);
        assert_eq!(json["corrigir_codigo"], false);
    }
}
