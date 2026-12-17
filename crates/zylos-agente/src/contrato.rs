//! F45.1/45.2/45.3: contrato de etapa (`CONTEXT.md`), ideia do método ICM (icm-architect).
//!
//! Uma etapa é uma pasta dentro da pasta fixa do agente com um `CONTEXT.md` curto:
//!
//! ```text
//! ---
//! teto_tokens: 8000
//! ---
//! ## Entradas
//! - docs/brief.md
//! - etapas/01-pesquisa/output/notas.md
//! ## Processo
//! Escreva o rascunho a partir das notas.
//! ## Saídas
//! - etapas/02-rascunho/output/rascunho.md
//! ## Checagem
//! Grave check.md com `pass` ou `fail: motivo`.
//! ## Não carregue
//! - segredos/**
//! - *.env
//! ```
//!
//! O agente da etapa recebe só este contrato e as entradas declaradas (caminhos exatos,
//! relativos à pasta fixa). O que casa com "Não carregue" nunca entra: nem como entrada nem
//! por ferramenta, mesmo que o modelo peça (a governança barra). A etapa termina gravando
//! `check.md` na pasta dela; `fail` para o fluxo ali ([`ler_checagem`]).

use std::path::{Component, Path, PathBuf};

pub const ARQUIVO: &str = "CONTEXT.md";
pub const CHECAGEM: &str = "check.md";
/// Teto de uma entrada; o que passa é cortado com aviso.
pub const MAX_ENTRADA: usize = 40_000;
/// Teto do contrato inteiro com as entradas.
pub const MAX_TOTAL: usize = 120_000;
const MAX_ITENS: usize = 64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contrato {
    /// Pasta da etapa, relativa à raiz, com `/`.
    pub etapa: String,
    pub entradas: Vec<String>,
    pub processo: String,
    pub saidas: Vec<String>,
    pub checagem: String,
    /// Padrões (glob) do que nunca entra no contexto desta etapa.
    pub excluir: Vec<String>,
    /// Teto de contexto declarado (45.8 usa).
    pub teto_tokens: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Secao {
    Nenhuma,
    Entradas,
    Processo,
    Saidas,
    Checagem,
    Excluir,
}

fn secao(titulo: &str) -> Secao {
    let t = titulo
        .trim()
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .replace(['ã', 'á'], "a")
        .replace('í', "i")
        .replace('ç', "c");
    match t.as_str() {
        "entradas" | "inputs" => Secao::Entradas,
        "processo" | "process" => Secao::Processo,
        "saidas" | "outputs" => Secao::Saidas,
        "checagem" | "check" | "verificacao" => Secao::Checagem,
        "nao carregue" | "nao carregue isto" | "do not load" | "exclusoes" => Secao::Excluir,
        _ => Secao::Nenhuma,
    }
}

/// Caminho relativo sem `..`, sem raiz e sem `.`; `None` se sai da pasta.
fn caminho_limpo(c: &str) -> Option<String> {
    let mut partes = Vec::new();
    for comp in Path::new(c.trim()).components() {
        match comp {
            Component::Normal(n) => partes.push(n.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!partes.is_empty()).then(|| partes.join("/"))
}

/// Lê o texto de um `CONTEXT.md`. Erro em palavras se faltar o essencial.
pub fn ler(etapa: &str, texto: &str) -> Result<Contrato, String> {
    let mut c = Contrato {
        etapa: caminho_limpo(etapa).ok_or_else(|| format!("etapa inválida: {etapa}"))?,
        ..Default::default()
    };
    let mut corpo = texto;
    if let Some(resto) = texto.strip_prefix("---\n") {
        if let Some((cab, depois)) = resto.split_once("\n---") {
            for l in cab.lines() {
                if let Some(v) = l.trim().strip_prefix("teto_tokens:") {
                    c.teto_tokens = Some(
                        v.trim()
                            .parse()
                            .map_err(|_| format!("teto_tokens inválido: {}", v.trim()))?,
                    );
                }
            }
            corpo = depois;
        }
    }
    let mut atual = Secao::Nenhuma;
    for l in corpo.lines() {
        let t = l.trim();
        if t.starts_with('#') {
            atual = secao(t);
            continue;
        }
        let item = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .map(|i| i.trim().trim_matches('`').trim());
        let lista = match atual {
            Secao::Entradas => Some(&mut c.entradas),
            Secao::Saidas => Some(&mut c.saidas),
            Secao::Excluir => Some(&mut c.excluir),
            _ => None,
        };
        match (lista, item) {
            (Some(l), Some(i)) if !i.is_empty() => {
                if l.len() >= MAX_ITENS {
                    return Err(format!("mais de {MAX_ITENS} itens numa lista"));
                }
                if atual == Secao::Excluir {
                    glob::Pattern::new(i).map_err(|e| format!("padrão inválido {i}: {e}"))?;
                    l.push(i.to_string());
                } else {
                    l.push(caminho_limpo(i).ok_or_else(|| format!("caminho fora da pasta: {i}"))?);
                }
            }
            (None, _) if atual == Secao::Processo => push_linha(&mut c.processo, l),
            (None, _) if atual == Secao::Checagem => push_linha(&mut c.checagem, l),
            _ => {}
        }
    }
    c.processo = c.processo.trim().to_string();
    c.checagem = c.checagem.trim().to_string();
    if c.processo.is_empty() {
        return Err("o contrato não tem a seção Processo".into());
    }
    if let Some(e) = c.entradas.iter().find(|e| c.exclui(e)) {
        return Err(format!("a entrada {e} está em Não carregue"));
    }
    Ok(c)
}

fn push_linha(s: &mut String, l: &str) {
    s.push_str(l);
    s.push('\n');
}

impl Contrato {
    /// O caminho (relativo à raiz, com `/`) casa com "Não carregue"? Padrão sem `/` vale
    /// para o nome de qualquer parte do caminho (como no `.gitignore`); `pasta/**` vale para
    /// tudo dentro dela.
    pub fn exclui(&self, caminho: &str) -> bool {
        let caminho = caminho.trim_start_matches("./");
        let opcoes = glob::MatchOptions {
            case_sensitive: !cfg!(windows),
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        self.excluir.iter().any(|p| {
            let Ok(padrao) = glob::Pattern::new(p) else {
                return true;
            };
            if p.contains('/') {
                // Também as pastas-mãe: `segredos/**` barra `segredos` e o que tem dentro.
                let mut prefixo = String::new();
                caminho.split('/').any(|parte| {
                    if !prefixo.is_empty() {
                        prefixo.push('/');
                    }
                    prefixo.push_str(parte);
                    padrao.matches_with(&prefixo, opcoes)
                        || padrao.matches_with(&format!("{prefixo}/x"), opcoes)
                })
            } else {
                caminho
                    .split('/')
                    .any(|parte| padrao.matches_with(parte, opcoes))
            }
        })
    }

    /// O bloco para o prompt de sistema: o contrato e o texto das entradas declaradas.
    /// Entrada que falta vira aviso (a etapa anterior pode não ter rodado).
    pub fn bloco(&self, raiz: &Path) -> String {
        let lista = |v: &[String]| {
            if v.is_empty() {
                "- (nenhuma)\n".to_string()
            } else {
                v.iter().map(|x| format!("- {x}\n")).collect()
            }
        };
        let mut t = format!(
            "\n\n# Etapa {}\nVocê trabalha só nesta etapa. Use só as entradas abaixo; o que está \
             em \"Não carregue\" é bloqueado.\n\n## Processo\n{}\n\n## Saídas\n{}\n## Checagem\n{}\n\
             Ao terminar, grave {}/{} com a primeira linha `pass` ou `fail: motivo`.\n",
            self.etapa,
            self.processo,
            lista(&self.saidas),
            if self.checagem.is_empty() { "(confira as saídas)" } else { &self.checagem },
            self.etapa,
            CHECAGEM,
        );
        if !self.excluir.is_empty() {
            t.push_str(&format!("\n## Não carregue\n{}", lista(&self.excluir)));
        }
        t.push_str("\n## Entradas\n");
        for e in &self.entradas {
            if t.len() >= MAX_TOTAL {
                t.push_str(&format!("\n(sem espaço para {e})\n"));
                continue;
            }
            match ler_dentro(raiz, e) {
                Some(mut texto) => {
                    if texto.len() > MAX_ENTRADA {
                        let mut corte = MAX_ENTRADA;
                        while !texto.is_char_boundary(corte) {
                            corte -= 1;
                        }
                        texto.truncate(corte);
                        texto.push_str("\n[cortado]");
                    }
                    t.push_str(&format!(
                        "\n### {e}\n```\n{}\n```\n",
                        texto.replace("```", "`\u{200b}``")
                    ));
                }
                None => t.push_str(&format!("\n### {e}\n(não encontrado)\n")),
            }
        }
        t
    }
}

/// Lê `raiz/rel` sem sair da raiz por link simbólico.
fn ler_dentro(raiz: &Path, rel: &str) -> Option<String> {
    let raiz = raiz.canonicalize().ok()?;
    let p = raiz.join(rel).canonicalize().ok()?;
    if !p.starts_with(&raiz) || !p.is_file() {
        return None;
    }
    std::fs::read_to_string(p).ok()
}

/// Carrega o contrato da etapa `etapa` (pasta relativa à raiz).
pub fn carregar(raiz: &Path, etapa: &str) -> Result<Contrato, String> {
    let rel = caminho_limpo(etapa).ok_or_else(|| format!("etapa inválida: {etapa}"))?;
    let texto = ler_dentro(raiz, &format!("{rel}/{ARQUIVO}"))
        .ok_or_else(|| format!("{rel}/{ARQUIVO} não encontrado"))?;
    ler(&rel, &texto)
}

/// O caminho do `check.md` da etapa.
pub fn caminho_checagem(raiz: &Path, etapa: &str) -> Option<PathBuf> {
    caminho_limpo(etapa).map(|rel| raiz.join(rel).join(CHECAGEM))
}

/// Primeira linha não vazia de `check.md`: `pass` passa; `fail: motivo` (ou qualquer outra
/// coisa) para o fluxo com o motivo.
pub fn ler_checagem(texto: &str) -> Result<(), String> {
    let linha = texto
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let baixa = linha.to_lowercase();
    if baixa == "pass" {
        return Ok(());
    }
    match baixa.strip_prefix("fail") {
        Some(_) => {
            let motivo = linha[4..].trim_start_matches([':', ' ']).trim();
            Err(if motivo.is_empty() {
                "a checagem reprovou a etapa".into()
            } else {
                motivo.to_string()
            })
        }
        None => Err(format!(
            "check.md precisa começar com pass ou fail: motivo (veio {:?})",
            linha.chars().take(60).collect::<String>()
        )),
    }
}

/// F45.2: a chamada mexe (lendo ou escrevendo) num caminho de "Não carregue"? Olha os
/// campos de caminho da ferramenta e, nas que agem por texto (terminal), cada palavra do
/// comando. Devolve o caminho barrado.
pub fn barrada(
    excluir: &[String],
    perfil: &zylos_ferramentas::Perfil,
    argumentos: &serde_json::Value,
    pasta: Option<&Path>,
) -> Option<String> {
    if excluir.is_empty() {
        return None;
    }
    let c = Contrato {
        excluir: excluir.to_vec(),
        ..Default::default()
    };
    let relativo = |bruto: &str| -> String {
        let s = bruto.replace('\\', "/");
        let base = pasta.map(|p| p.to_string_lossy().replace('\\', "/"));
        match base.as_deref().and_then(|b| s.strip_prefix(b)) {
            Some(r) => r.trim_start_matches('/').to_string(),
            None => s,
        }
    };
    let mut candidatos = crate::piso_caminhos::caminhos_da_chamada(perfil, argumentos);
    if perfil.capacidades.age_pelo_texto() {
        let texto = argumentos.to_string().replace("\\n", " ");
        candidatos.extend(
            texto
                .split(|ch: char| {
                    ch.is_whitespace()
                        || matches!(ch, '"' | '\'' | ';' | '&' | '|' | '(' | ')' | '<' | '>')
                })
                .filter(|p| !p.is_empty())
                .map(String::from),
        );
    }
    candidatos
        .into_iter()
        .find(|bruto| c.exclui(&relativo(bruto)))
}

/// F45.2: tira do resultado de uma ferramenta as linhas que começam por um caminho de
/// "Não carregue" (busca no projeto devolve `caminho:linha: texto`; listagem devolve o
/// caminho). Devolve quantas linhas saíram.
pub fn filtrar_linhas(excluir: &[String], texto: &mut String, pasta: Option<&Path>) -> usize {
    if excluir.is_empty() {
        return 0;
    }
    let c = Contrato {
        excluir: excluir.to_vec(),
        ..Default::default()
    };
    let base = pasta.map(|p| p.to_string_lossy().replace('\\', "/"));
    let barrada = |linha: &str| {
        let inicio = linha.trim_start().split(':').next().unwrap_or("");
        let inicio = inicio.split_whitespace().next().unwrap_or("");
        if inicio.is_empty() {
            return false;
        }
        let s = inicio.replace('\\', "/");
        let r = match base.as_deref().and_then(|b| s.strip_prefix(b)) {
            Some(r) => r.trim_start_matches('/'),
            None => s.as_str(),
        };
        c.exclui(r)
    };
    let mut fora = 0;
    let filtrado: Vec<&str> = texto
        .lines()
        .filter(|l| {
            let sai = barrada(l);
            fora += usize::from(sai);
            !sai
        })
        .collect();
    if fora > 0 {
        *texto = filtrado.join("\n");
    }
    fora
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn filtra_linhas_de_busca_barradas() {
        let ex = vec!["segredos/**".to_string()];
        let mut t = "docs/a.md:3: ok\nsegredos/chave.txt:1: XYZ\n/raiz/segredos/b:2: W".to_string();
        assert_eq!(filtrar_linhas(&ex, &mut t, Some(Path::new("/raiz"))), 2);
        assert_eq!(t, "docs/a.md:3: ok");
    }

    const EXEMPLO: &str = "---\nteto_tokens: 8000\n---\n# Rascunho\n## Entradas\n- docs/brief.md\n- `etapas/01/output/notas.md`\n## Processo\nEscreva o rascunho.\n## Saídas\n- etapas/02/output/rascunho.md\n## Checagem\nConfira o tamanho.\n## Não carregue\n- segredos/**\n- *.env\n- rascunhos-velhos\n";

    #[test]
    fn le_o_contrato() {
        let c = ler("etapas/02", EXEMPLO).unwrap();
        assert_eq!(
            c.entradas,
            vec!["docs/brief.md", "etapas/01/output/notas.md"]
        );
        assert_eq!(c.saidas, vec!["etapas/02/output/rascunho.md"]);
        assert_eq!(c.processo, "Escreva o rascunho.");
        assert_eq!(c.checagem, "Confira o tamanho.");
        assert_eq!(c.teto_tokens, Some(8000));
        assert_eq!(c.excluir.len(), 3);
        assert!(
            ler("etapas/02", "## Entradas\n- a.md\n").is_err(),
            "sem processo"
        );
        assert!(ler("etapas/02", "## Entradas\n- ../fora.md\n## Processo\nx\n").is_err());
        assert!(ler("../x", EXEMPLO).is_err());
        let conflito = "## Entradas\n- a.env\n## Processo\nx\n## Não carregue\n- *.env\n";
        assert!(ler("e", conflito).unwrap_err().contains("Não carregue"));
    }

    #[test]
    fn exclusoes_por_nome_e_por_pasta() {
        let c = ler("etapas/02", EXEMPLO).unwrap();
        assert!(c.exclui("segredos/chave.txt"));
        assert!(c.exclui("segredos"));
        assert!(c.exclui("./config/.env"));
        assert!(c.exclui("a/rascunhos-velhos/v1.md"));
        assert!(!c.exclui("docs/brief.md"));
        assert!(!c.exclui("docs/segredos.md"));
    }

    #[test]
    fn bloco_leva_so_as_entradas_declaradas() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        std::fs::create_dir_all(r.join("docs")).unwrap();
        std::fs::create_dir_all(r.join("segredos")).unwrap();
        std::fs::write(r.join("docs/brief.md"), "BRIEF-AQUI").unwrap();
        std::fs::write(r.join("docs/outro.md"), "OUTRO-NAO").unwrap();
        std::fs::write(r.join("segredos/chave.txt"), "CHAVE-NAO").unwrap();
        std::fs::create_dir_all(r.join("etapas/02")).unwrap();
        std::fs::write(r.join("etapas/02/CONTEXT.md"), EXEMPLO).unwrap();
        let c = carregar(r, "etapas/02").unwrap();
        let b = c.bloco(r);
        assert!(b.contains("BRIEF-AQUI"));
        assert!(b.contains("### etapas/01/output/notas.md\n(não encontrado)"));
        assert!(!b.contains("OUTRO-NAO") && !b.contains("CHAVE-NAO"));
        assert!(b.contains("etapas/02/check.md"));
        assert!(carregar(r, "etapas/09").is_err());
    }

    #[test]
    fn checagem_pass_e_fail() {
        assert_eq!(ler_checagem("\npass\nresto"), Ok(()));
        assert_eq!(ler_checagem("PASS"), Ok(()));
        assert_eq!(
            ler_checagem("fail: faltou a seção 3"),
            Err("faltou a seção 3".into())
        );
        assert!(ler_checagem("fail").is_err());
        assert!(ler_checagem("talvez").unwrap_err().contains("pass ou fail"));
        assert!(ler_checagem("").is_err());
    }
}
