//! O laço do experimento: propõe, aplica, mede e mantém só o que melhora a nota.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::Path;

use super::alvo::{Alvo, Direcao};
use super::blocos::{aplicar, tocados, Bloco};
use super::git::Repositorio;
use super::medir::{medir, Medida};

/// Teto de bytes somados dos arquivos enviados no contexto.
const TETO_ARQUIVOS: u64 = 60 * 1024;
/// Teto de caracteres da descrição na mensagem de commit.
const TETO_DESCRICAO: usize = 72;

/// Como a tentativa terminou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Desfecho {
    /// Medição inicial, antes de qualquer mudança.
    Base,
    /// Melhorou a nota e ficou.
    Mantida,
    /// Não melhorou e a mudança foi desfeita.
    Desfeita,
    /// A medição quebrou e a mudança foi desfeita.
    Quebrou,
    /// A medição passou do tempo e a mudança foi desfeita.
    Estourou,
    /// A proposta foi recusada antes de rodar qualquer coisa.
    Recusada {
        /// Por que foi recusada.
        motivo: String,
    },
}

/// Uma linha do diário do experimento (a base é a linha 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Linha {
    /// Número da tentativa (0 é a base).
    pub n: u32,
    /// Sha curto do commit, se houve commit.
    pub commit: Option<String>,
    /// Nota medida, se a medição rodou.
    pub nota: Option<f64>,
    /// Melhor nota depois desta linha.
    pub melhor_ate_aqui: f64,
    /// Como a tentativa terminou.
    pub desfecho: Desfecho,
    /// O que a tentativa diz que fez.
    pub descricao: String,
}

/// Uma proposta de mudança do propositor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposta {
    /// O que a mudança pretende conseguir.
    pub descricao: String,
    /// Blocos de troca a aplicar.
    pub blocos: Vec<Bloco>,
}

/// Tudo que o propositor e o revisor veem de uma tentativa.
pub struct Contexto<'a> {
    /// O alvo do experimento (com os selados já atualizados).
    pub alvo: &'a Alvo,
    /// Número da tentativa atual.
    pub tentativa: u32,
    /// Melhor nota até agora.
    pub melhor: f64,
    /// Linhas anteriores do diário.
    pub linhas: &'a [Linha],
    /// Conteúdo atual dos arquivos editáveis (caminho relativo, texto).
    pub arquivos: Vec<(String, String)>,
}

/// Quem propõe as mudanças de cada tentativa.
#[async_trait]
pub trait Propositor: Send + Sync {
    /// Devolve uma proposta ou o motivo do erro.
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String>;
}

/// Quem revisa as propostas de outro modelo; pega trapaça.
#[async_trait]
pub trait Revisor: Send + Sync {
    /// `Err` significa que o revisor recusa a proposta.
    async fn revisar(&self, c: &Contexto<'_>, p: &Proposta) -> Result<(), String>;
}

/// O resultado final do experimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relatorio {
    /// Nome do ramo do experimento.
    pub ramo: String,
    /// Nota da base.
    pub base: f64,
    /// Melhor nota alcançada.
    pub melhor: f64,
    /// Direção da nota, para calcular o ganho.
    pub direcao: Direcao,
    /// Todas as linhas, da base à última tentativa.
    pub linhas: Vec<Linha>,
}

/// Troca tabs e quebras de linha por espaço, para caber numa linha só.
fn limpar(texto: &str) -> String {
    texto.replace(['\t', '\n', '\r'], " ")
}

/// Corta a descrição no teto de caracteres, sem quebrar no meio de um char.
fn cortar(texto: &str) -> String {
    texto.chars().take(TETO_DESCRICAO).collect()
}

/// A nota nova é estritamente melhor que a atual, pela direção do alvo.
fn melhorou(direcao: Direcao, novo: f64, atual: f64) -> bool {
    match direcao {
        Direcao::Menor => novo < atual,
        Direcao::Maior => novo > atual,
    }
}

/// Texto curto do desfecho, para o tsv e a tabela.
fn texto_do_desfecho(d: &Desfecho) -> String {
    match d {
        Desfecho::Base => "base".into(),
        Desfecho::Mantida => "mantida".into(),
        Desfecho::Desfeita => "desfeita".into(),
        Desfecho::Quebrou => "quebrou".into(),
        Desfecho::Estourou => "passou do tempo".into(),
        Desfecho::Recusada { motivo } => format!("recusada: {}", limpar(motivo)),
    }
}

/// Resumo de uma medida que não deu nota, para mensagens de erro.
fn resumo_medida(m: &Medida) -> String {
    match m {
        Medida::Nota { valor, .. } => format!("nota {}", valor),
        Medida::Quebrou { cauda, .. } => format!("a medição quebrou ({})", limpar(cauda)),
        Medida::Estourou { limite_s } => format!("a medição passou do tempo ({} s)", limite_s),
    }
}

/// Se o arquivo do alvo está dentro da raiz, ele passa a contar como selado.
fn alvo_com_selado_do_alvo(
    alvo: &Alvo,
    raiz: &Path,
    arquivo_do_alvo: &Path,
) -> Result<Alvo, String> {
    let raiz_canon = raiz
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a raiz: {}", e))?;
    let arquivo_canon = arquivo_do_alvo
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler o arquivo do alvo: {}", e))?;
    if let Ok(rel) = arquivo_canon.strip_prefix(&raiz_canon) {
        let rel = rel.to_string_lossy().replace('\\', "/");
        let mut copia = alvo.clone();
        copia.selados.push(rel);
        Ok(copia)
    } else {
        Ok(alvo.clone())
    }
}

/// Lista, recursivo, os arquivos dentro de uma pasta relativa à raiz.
fn listar_dentro(raiz: &Path, pasta: &str, saida: &mut Vec<String>) {
    let Ok(leitura) = std::fs::read_dir(raiz.join(pasta)) else {
        return;
    };
    let mut nomes: Vec<String> = leitura
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    nomes.sort();
    for nome in nomes {
        let rel = format!("{}/{}", pasta, nome);
        let caminho = raiz.join(&rel);
        if caminho.is_dir() {
            listar_dentro(raiz, &rel, saida);
        } else if caminho.is_file() {
            saida.push(rel);
        }
    }
}

/// Conteúdo atual dos editáveis, em ordem de nome, somando até o teto de 60 KB.
fn juntar_arquivos(raiz: &Path, alvo: &Alvo) -> Vec<(String, String)> {
    let mut caminhos: Vec<String> = Vec::new();
    for e in &alvo.editaveis {
        if let Some(pasta) = e.strip_suffix('/') {
            listar_dentro(raiz, pasta, &mut caminhos);
        } else if raiz.join(e).is_file() {
            caminhos.push(e.clone());
        }
    }
    caminhos.sort();
    caminhos.dedup();
    let mut lista: Vec<(String, String)> = Vec::new();
    let mut total: u64 = 0;
    for c in caminhos {
        let Ok(texto) = std::fs::read_to_string(raiz.join(&c)) else {
            // Não é texto UTF-8: fica de fora do contexto.
            continue;
        };
        let bytes = texto.len() as u64;
        if total + bytes > TETO_ARQUIVOS {
            break;
        }
        total += bytes;
        lista.push((c, texto));
    }
    lista
}

/// Grava o tsv e o json na pasta de saída, depois de cada linha.
fn gravar_saidas(pasta: &Path, r: &Relatorio) -> Result<(), String> {
    let mut tsv = String::from("n\tcommit\tnota\tmelhor\tdesfecho\tdescricao\n");
    for l in &r.linhas {
        let nota = l.nota.map(|v| v.to_string()).unwrap_or_default();
        let commit = l.commit.as_deref().unwrap_or_default();
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            l.n,
            commit,
            nota,
            l.melhor_ate_aqui,
            texto_do_desfecho(&l.desfecho),
            limpar(&l.descricao)
        ));
    }
    std::fs::write(pasta.join("resultados.tsv"), tsv)
        .map_err(|e| format!("não deu para gravar resultados.tsv: {}", e))?;
    let json = serde_json::to_string_pretty(r)
        .map_err(|e| format!("não deu para serializar o relatório: {}", e))?;
    std::fs::write(pasta.join("relatorio.json"), json)
        .map_err(|e| format!("não deu para gravar relatorio.json: {}", e))?;
    Ok(())
}

/// Registra uma linha Recusada e grava as saídas.
fn registrar_recusa(
    r: &mut Relatorio,
    n: u32,
    motivo: String,
    descricao: &str,
    pasta: &Path,
) -> Result<(), String> {
    r.linhas.push(Linha {
        n,
        commit: None,
        nota: None,
        melhor_ate_aqui: r.melhor,
        desfecho: Desfecho::Recusada { motivo },
        descricao: descricao.to_string(),
    });
    gravar_saidas(pasta, r)
}

/// Tabela markdown do relatório: uma linha por tentativa.
pub fn tabela_markdown(r: &Relatorio) -> String {
    let mut t = String::from(
        "| n | commit | nota | melhor | desfecho | descrição |\n|---|---|---|---|---|---|\n",
    );
    for l in &r.linhas {
        let nota = l.nota.map(|v| v.to_string()).unwrap_or_else(|| "-".into());
        let commit = l.commit.clone().unwrap_or_else(|| "-".into());
        t.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            l.n,
            commit,
            nota,
            l.melhor_ate_aqui,
            texto_do_desfecho(&l.desfecho),
            limpar(&l.descricao)
        ));
    }
    t
}

/// Ganho percentual da melhor nota sobre a base, positivo quando melhorou.
pub fn ganho_percentual(r: &Relatorio) -> f64 {
    if r.base == 0.0 {
        return 0.0;
    }
    match r.direcao {
        Direcao::Menor => (r.base - r.melhor) / r.base * 100.0,
        Direcao::Maior => (r.melhor - r.base) / r.base * 100.0,
    }
}

/// Roda o experimento inteiro e devolve o relatório.
pub async fn rodar(
    alvo: &Alvo,
    arquivo_do_alvo: &Path,
    repo: &dyn Repositorio,
    raiz: &Path,
    propositor: &dyn Propositor,
    revisor: Option<&dyn Revisor>,
    pasta_saida: &Path,
) -> Result<Relatorio, String> {
    if !repo.limpo()? {
        return Err(
            "o repositório tem mudanças sem commit; antes do experimento precisa estar limpo"
                .into(),
        );
    }

    // A pasta de saída tem de ficar fora da raiz; checa antes de criar nada.
    let raiz_canon = raiz
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a raiz: {}", e))?;
    // Sobe de pasta_saida até o primeiro ancestral que existe, canonicaliza
    // esse ancestral e junta o resto do caminho, sem criar nada ainda.
    let mut ancestral = pasta_saida.to_path_buf();
    let mut resto: Vec<std::ffi::OsString> = Vec::new();
    while !ancestral.exists() {
        match ancestral.file_name() {
            Some(nome) => {
                resto.push(nome.to_os_string());
                ancestral.pop();
            }
            None => return Err("não dei conta de resolver a pasta de saída".into()),
        }
    }
    let ancestral_canon = ancestral
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a pasta de saída: {}", e))?;
    let saida_canon = resto
        .iter()
        .rev()
        .fold(ancestral_canon, |p, nome| p.join(nome));
    if saida_canon.starts_with(&raiz_canon) {
        return Err("a pasta de saída não pode ficar dentro da raiz do repositório".into());
    }
    // Checagem feita: agora sim cria a pasta de saída.
    std::fs::create_dir_all(pasta_saida)
        .map_err(|e| format!("não deu para criar a pasta de saída: {}", e))?;

    // Selo calculado uma vez; arquivo do alvo dentro da raiz conta como selado.
    let alvo_trabalho = alvo_com_selado_do_alvo(alvo, raiz, arquivo_do_alvo)?;
    let selo_inicial = alvo.selo(raiz, arquivo_do_alvo)?;

    let agora = chrono::Utc::now();
    let ramo = format!("experimento/{}-{}", alvo.nome, agora.format("%Y%m%d-%H%M"));
    repo.criar_ramo(&ramo)?;

    let mut r = Relatorio {
        ramo: ramo.clone(),
        base: 0.0,
        melhor: 0.0,
        direcao: alvo.direcao,
        linhas: Vec::new(),
    };

    // Linha 0: a base.
    let base = match medir(alvo, raiz) {
        Medida::Nota { valor, .. } => valor,
        outro => {
            return Err(format!(
                "a medição já falha antes de mudar qualquer coisa: {}",
                resumo_medida(&outro)
            ));
        }
    };
    r.base = base;
    r.melhor = base;
    r.linhas.push(Linha {
        n: 0,
        commit: None,
        nota: Some(base),
        melhor_ate_aqui: base,
        desfecho: Desfecho::Base,
        descricao: "medição inicial sem mudanças".into(),
    });
    gravar_saidas(pasta_saida, &r)?;

    let mut erros_seguidos: u32 = 0;
    for n in 1..=alvo.max_tentativas {
        let arquivos = juntar_arquivos(raiz, alvo);
        let contexto = Contexto {
            alvo: &alvo_trabalho,
            tentativa: n,
            melhor: r.melhor,
            linhas: &r.linhas,
            arquivos,
        };

        // Propor; 3 erros seguidos do propositor encerram o experimento.
        let proposta = match propositor.propor(&contexto).await {
            Ok(p) => {
                erros_seguidos = 0;
                p
            }
            Err(motivo) => {
                erros_seguidos += 1;
                registrar_recusa(
                    &mut r,
                    n,
                    format!("o propositor falhou: {}", limpar(&motivo)),
                    "sem proposta",
                    pasta_saida,
                )?;
                if erros_seguidos >= 3 {
                    break;
                }
                continue;
            }
        };

        // Toque proibido: recusa sem rodar nada e sem aplicar.
        if let Err(motivo) = alvo_trabalho.conferir_toque(&tocados(&proposta.blocos)) {
            registrar_recusa(&mut r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        // Revisor recusou: recusa sem aplicar.
        if let Some(revisor) = revisor {
            if let Err(motivo) = revisor.revisar(&contexto, &proposta).await {
                let motivo = format!("o revisor recusou: {}", limpar(&motivo));
                registrar_recusa(&mut r, n, motivo, &proposta.descricao, pasta_saida)?;
                continue;
            }
        }

        // Aplicar; erro na aplicação descarta tudo.
        if let Err(motivo) = aplicar(raiz, &proposta.blocos) {
            if let Err(e) = repo.descartar() {
                return Err(format!("não consegui limpar a tentativa {}: {}", n, e));
            }
            let motivo = format!("não deu para aplicar a proposta: {}", limpar(&motivo));
            registrar_recusa(&mut r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        let mensagem = format!(
            "experimento {} #{}: {}",
            alvo.nome,
            n,
            cortar(&proposta.descricao)
        );
        let commit = match repo.commitar(&mensagem) {
            Ok(c) => c,
            Err(motivo) => {
                if let Err(e) = repo.descartar() {
                    return Err(format!("não consegui limpar a tentativa {}: {}", n, e));
                }
                let motivo = format!("não deu para commitar: {}", limpar(&motivo));
                registrar_recusa(&mut r, n, motivo, &proposta.descricao, pasta_saida)?;
                continue;
            }
        };

        // O selo tem de continuar igual depois do commit.
        let selo_agora = alvo.selo(raiz, arquivo_do_alvo)?;
        if selo_agora != selo_inicial {
            repo.desfazer_ultimo()?;
            let motivo = "a medição foi mexida durante a tentativa (o selo mudou)".to_string();
            registrar_recusa(&mut r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        // Medir e decidir: só mantém quando a nota melhorou.
        let (nota, desfecho) = match medir(alvo, raiz) {
            Medida::Nota { valor, .. } => (
                Some(valor),
                if melhorou(alvo.direcao, valor, r.melhor) {
                    r.melhor = valor;
                    Desfecho::Mantida
                } else {
                    Desfecho::Desfeita
                },
            ),
            Medida::Quebrou { .. } => (None, Desfecho::Quebrou),
            Medida::Estourou { .. } => (None, Desfecho::Estourou),
        };
        if desfecho != Desfecho::Mantida {
            repo.desfazer_ultimo()?;
        }
        r.linhas.push(Linha {
            n,
            commit: Some(commit),
            nota,
            melhor_ate_aqui: r.melhor,
            desfecho,
            descricao: proposta.descricao.clone(),
        });
        gravar_saidas(pasta_saida, &r)?;
    }

    Ok(r)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(n: u32, desfecho: Desfecho, nota: Option<f64>, melhor: f64) -> Linha {
        Linha {
            n,
            commit: None,
            nota,
            melhor_ate_aqui: melhor,
            desfecho,
            descricao: "trocou o trecho".into(),
        }
    }

    #[test]
    fn compara_pela_direcao() {
        assert!(melhorou(Direcao::Menor, 8.0, 10.0));
        assert!(!melhorou(Direcao::Menor, 10.0, 10.0));
        assert!(!melhorou(Direcao::Menor, 12.0, 10.0));
        assert!(melhorou(Direcao::Maior, 12.0, 10.0));
        assert!(!melhorou(Direcao::Maior, 10.0, 10.0));
        assert!(!melhorou(Direcao::Maior, 8.0, 10.0));
    }

    #[test]
    fn tabela_tem_uma_linha_por_tentativa() {
        let r = Relatorio {
            ramo: "experimento/x-20260101-0000".into(),
            base: 10.0,
            melhor: 8.0,
            direcao: Direcao::Menor,
            linhas: vec![
                linha(0, Desfecho::Base, Some(10.0), 10.0),
                linha(1, Desfecho::Mantida, Some(8.0), 8.0),
                linha(
                    2,
                    Desfecho::Recusada {
                        motivo: "mexe em selado".into(),
                    },
                    None,
                    8.0,
                ),
            ],
        };
        let t = tabela_markdown(&r);
        // cabeçalho + separador + 3 linhas
        assert_eq!(t.lines().count(), 5);
        assert!(t.contains("recusada: mexe em selado"), "tabela: {}", t);
        assert!(t.contains("mantida"), "tabela: {}", t);
    }

    #[test]
    fn ganho_percentual_pela_direcao() {
        let mut r = Relatorio {
            ramo: "experimento/x".into(),
            base: 10.0,
            melhor: 8.0,
            direcao: Direcao::Menor,
            linhas: vec![],
        };
        // menor é melhor: de 10 para 8 é ganho de 20%
        assert!((ganho_percentual(&r) - 20.0).abs() < 1e-9);
        r.direcao = Direcao::Maior;
        // maior é melhor: 8 é pior que 10, ganho negativo
        assert!(ganho_percentual(&r) < 0.0);
        r.melhor = 12.0;
        assert!((ganho_percentual(&r) - 20.0).abs() < 1e-9);
    }
}
