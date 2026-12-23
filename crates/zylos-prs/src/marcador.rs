//! F56.6: marcador oculto de revisão no PR (veredito, revisores, commit, diff por assunto,
//! arquivos ignorados com motivo) e a conferência que o check de CI faz.

use serde::{Deserialize, Serialize};

pub const ETIQUETA: &str = "zylos-revisao:v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VereditoMarcador {
    Aprova,
    Reprova,
    PrecisaDiscutir,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisorMarcador {
    pub modelo: String,
    pub veredito: VereditoMarcador,
    #[serde(default)]
    pub pontos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grupo {
    pub assunto: String,
    pub arquivos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ignorado {
    pub arquivo: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marcador {
    pub commit: String,
    pub revisores: Vec<RevisorMarcador>,
    pub veredito: VereditoMarcador,
    #[serde(default)]
    pub grupos: Vec<Grupo>,
    #[serde(default)]
    pub ignorados: Vec<Ignorado>,
    #[serde(default)]
    pub quando: String,
}

/// Todo `-` vira `\u002d` (o marcador só tem texto, sem número negativo): assim nenhum `--`
/// (nem `---`) fecha o comentário HTML, e o JSON continua válido sem desfazer nada.
fn escapar_json_para_html(json: &str) -> String {
    json.replace('-', "\\u002d")
}

fn texto_veredito(v: VereditoMarcador) -> &'static str {
    match v {
        VereditoMarcador::Aprova => "Aprova",
        VereditoMarcador::Reprova => "Reprova",
        VereditoMarcador::PrecisaDiscutir => "Precisa discutir",
    }
}

pub fn renderizar(m: &Marcador) -> String {
    let mut saida = String::new();
    saida.push_str("## Revisão zylos\n\n");

    saida.push_str(&format!("**Veredito:** {}\n\n", texto_veredito(m.veredito)));

    if !m.revisores.is_empty() {
        saida.push_str("### Revisores\n\n");
        for r in &m.revisores {
            let v = texto_veredito(r.veredito);
            saida.push_str(&format!("- **{}**: {}", r.modelo, v));
            if !r.pontos.is_empty() {
                saida.push_str(&format!(" — {}", r.pontos.join("; ")));
            }
            saida.push('\n');
        }
        saida.push('\n');
    }

    if !m.grupos.is_empty() {
        saida.push_str("### Arquivos por assunto\n\n");
        for g in &m.grupos {
            saida.push_str(&format!("- **{}**: {}\n", g.assunto, g.arquivos.join(", ")));
        }
        saida.push('\n');
    }

    if !m.ignorados.is_empty() {
        saida.push_str("### Ignorados\n\n");
        for i in &m.ignorados {
            saida.push_str(&format!("- `{}`: {}\n", i.arquivo, i.motivo));
        }
        saida.push('\n');
    }

    if let Ok(json) = serde_json::to_string(m) {
        let json_escapado = escapar_json_para_html(&json);
        saida.push_str(&format!("<!-- {} {} -->\n", ETIQUETA, json_escapado));
    }

    saida
}

pub fn extrair(textos: &[&str]) -> Vec<Marcador> {
    let mut marcadores = Vec::new();
    let prefixo = format!("<!-- {} ", ETIQUETA);

    for texto in textos {
        let mut busca = *texto;
        while let Some(inicio) = busca.find(&prefixo) {
            let apos_prefixo = &busca[inicio + prefixo.len()..];
            if let Some(fim) = apos_prefixo.find("-->") {
                let conteudo_bruto = &apos_prefixo[..fim];
                let conteudo = conteudo_bruto.trim();
                if let Ok(marcador) = serde_json::from_str::<Marcador>(conteudo) {
                    marcadores.push(marcador);
                }
                busca = &apos_prefixo[fim + 3..];
            } else {
                break;
            }
        }
    }

    marcadores
}

fn commits_batem(commit_marcador: &str, sha_atual: &str) -> bool {
    let a = commit_marcador.to_lowercase();
    let b = sha_atual.to_lowercase();
    if a.len() < 7 || b.len() < 7 {
        return false;
    }
    a.starts_with(&b) || b.starts_with(&a)
}

pub fn conferir(marcadores: &[Marcador], sha_atual: &str) -> Result<String, Vec<String>> {
    let mut erros = Vec::new();

    let ultimo = match marcadores.last() {
        Some(m) => m,
        None => {
            erros.push("o PR não tem marcador de revisão".to_string());
            return Err(erros);
        }
    };

    if !commits_batem(&ultimo.commit, sha_atual) {
        erros.push(format!(
            "a revisão é do commit {}, o PR está em {}",
            ultimo.commit, sha_atual
        ));
    }

    // 63.5: conta famílias, não nomes (rotas do mesmo modelo e Opus/Sonnet são uma só).
    let familias: std::collections::HashSet<String> = ultimo
        .revisores
        .iter()
        .filter(|r| !r.modelo.trim().is_empty())
        .map(|r| zylos_panel::familia::familia_do_modelo(&r.modelo))
        .collect();
    if familias.len() < 2 {
        erros.push(format!(
            "só {} família(s) de modelo revisou(aram); precisa de 2 diferentes",
            familias.len()
        ));
    }

    for r in &ultimo.revisores {
        match r.veredito {
            VereditoMarcador::Reprova => {
                let msg = if r.pontos.is_empty() {
                    format!("{} reprovou", r.modelo)
                } else {
                    format!("{} reprovou: {}", r.modelo, r.pontos.join("; "))
                };
                erros.push(msg);
            }
            VereditoMarcador::PrecisaDiscutir => {
                erros.push(format!("{} pediu discussão", r.modelo));
            }
            VereditoMarcador::Aprova => {}
        }
    }

    if ultimo.veredito == VereditoMarcador::PrecisaDiscutir {
        let ja_tem = erros.iter().any(|e| e.contains("pediu discussão"));
        if !ja_tem {
            erros.push("veredito final pede discussão".to_string());
        }
    }

    if ultimo.veredito != VereditoMarcador::Aprova
        && ultimo.veredito != VereditoMarcador::PrecisaDiscutir
    {
        erros.push(format!(
            "veredito final não é aprova: {:?}",
            ultimo.veredito
        ));
    }

    if erros.is_empty() {
        Ok(format!("revisão aprovada no commit {}", sha_atual))
    } else {
        Err(erros)
    }
}

fn eh_ignorado(caminho: &str) -> Option<&'static str> {
    if caminho.ends_with(".lock") {
        return Some("gerado pelo gerenciador de pacotes");
    }
    if caminho == "docs/ferramentas.md" {
        return Some("gerado pelo teste referencia_ferramentas");
    }
    if caminho.starts_with("docs/trackrecord.d/") {
        return Some("registro de trilha, sem código");
    }
    let extensoes_binarias = [
        ".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".wasm", ".pdf",
    ];
    let minusculo = caminho.to_lowercase();
    for ext in &extensoes_binarias {
        if minusculo.ends_with(ext) {
            return Some("binário, revisão não lê");
        }
    }
    None
}

fn assunto_do_caminho(caminho: &str) -> String {
    if let Some(resto) = caminho.strip_prefix("crates/") {
        if let Some(nome) = resto.split('/').next() {
            return format!("crate {}", nome);
        }
    }
    if let Some(resto) = caminho.strip_prefix("apps/") {
        if let Some(nome) = resto.split('/').next() {
            return format!("app {}", nome);
        }
    }
    if caminho.starts_with("docs/") {
        return "documentação".to_string();
    }
    if caminho.starts_with(".github/") {
        return "CI".to_string();
    }
    if caminho.starts_with("examples/") {
        return "exemplos".to_string();
    }
    if caminho.starts_with("skills/") {
        return "skills".to_string();
    }
    "outros".to_string()
}

pub fn agrupar(caminhos: &[String]) -> (Vec<Grupo>, Vec<Ignorado>) {
    let mut ignorados = Vec::new();
    let mut mapa_grupos: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();

    for caminho in caminhos {
        if let Some(motivo) = eh_ignorado(caminho) {
            ignorados.push(Ignorado {
                arquivo: caminho.clone(),
                motivo: motivo.to_string(),
            });
        } else {
            let assunto = assunto_do_caminho(caminho);
            mapa_grupos
                .entry(assunto)
                .or_default()
                .push(caminho.clone());
        }
    }

    let mut grupos = Vec::new();
    for (assunto, mut arquivos) in mapa_grupos {
        arquivos.sort();
        grupos.push(Grupo { assunto, arquivos });
    }

    (grupos, ignorados)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marcador_exemplo() -> Marcador {
        Marcador {
            commit: "abc1234567890".to_string(),
            revisores: vec![
                RevisorMarcador {
                    modelo: "modelo-a".to_string(),
                    veredito: VereditoMarcador::Aprova,
                    pontos: vec!["tudo certo".to_string()],
                },
                RevisorMarcador {
                    modelo: "modelo-b".to_string(),
                    veredito: VereditoMarcador::Aprova,
                    pontos: vec![],
                },
            ],
            veredito: VereditoMarcador::Aprova,
            grupos: vec![Grupo {
                assunto: "crate zylos-prs".to_string(),
                arquivos: vec!["crates/zylos-prs/src/lib.rs".to_string()],
            }],
            ignorados: vec![],
            quando: "2026-12-13T10:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_renderizar_extrair_ida_e_volta() {
        let mut m = marcador_exemplo();
        m.revisores[0]
            .pontos
            .push("cuidado com -- e --> e --- no meio".to_string());

        let texto = renderizar(&m);
        let extraidos = extrair(&[&texto]);

        assert_eq!(extraidos.len(), 1);
        assert_eq!(extraidos[0], m);
    }

    #[test]
    fn test_conferir_sem_marcador() {
        let resultado = conferir(&[], "abc1234567890");
        assert!(resultado.is_err());
        let erros = resultado.unwrap_err();
        assert!(erros.iter().any(|e| e.contains("não tem marcador")));
    }

    #[test]
    fn test_conferir_commit_antigo() {
        let mut m = marcador_exemplo();
        m.commit = "antigo1234567".to_string();
        let sha_atual = "novoabc1234567";

        let resultado = conferir(&[m], sha_atual);
        assert!(resultado.is_err());
        let erros = resultado.unwrap_err();
        assert!(erros
            .iter()
            .any(|e| e.contains("antigo1234567") && e.contains(sha_atual)));
    }

    #[test]
    fn test_conferir_so_um_modelo() {
        let mut m = marcador_exemplo();
        m.revisores = vec![
            RevisorMarcador {
                modelo: "claude-opus-5-5".to_string(),
                veredito: VereditoMarcador::Aprova,
                pontos: vec![],
            },
            RevisorMarcador {
                modelo: "Claude-Opus-5-5[1m]".to_string(),
                veredito: VereditoMarcador::Aprova,
                pontos: vec![],
            },
        ];
        m.commit = "abc1234567890".to_string();

        let resultado = conferir(&[m], "abc1234567890");
        assert!(resultado.is_err());
        let erros = resultado.unwrap_err();
        assert!(erros.iter().any(|e| e.contains("precisa de 2")));
    }

    #[test]
    fn test_conferir_dois_modelos_sha_curto_ok() {
        let mut m = marcador_exemplo();
        m.commit = "abc1234".to_string();
        m.revisores = vec![
            RevisorMarcador {
                modelo: "modelo-a".to_string(),
                veredito: VereditoMarcador::Aprova,
                pontos: vec![],
            },
            RevisorMarcador {
                modelo: "modelo-b".to_string(),
                veredito: VereditoMarcador::Aprova,
                pontos: vec![],
            },
        ];
        m.veredito = VereditoMarcador::Aprova;

        let sha_completo = "abc1234567890def";
        let resultado = conferir(&[m], sha_completo);
        assert!(resultado.is_ok());
    }

    #[test]
    fn test_conferir_reprova_e_discutir() {
        let mut m = marcador_exemplo();
        m.commit = "abc1234567890".to_string();
        m.revisores = vec![
            RevisorMarcador {
                modelo: "modelo-a".to_string(),
                veredito: VereditoMarcador::Reprova,
                pontos: vec!["falta teste".to_string(), "nome ruim".to_string()],
            },
            RevisorMarcador {
                modelo: "modelo-b".to_string(),
                veredito: VereditoMarcador::PrecisaDiscutir,
                pontos: vec![],
            },
        ];
        m.veredito = VereditoMarcador::PrecisaDiscutir;

        let resultado = conferir(&[m], "abc1234567890");
        assert!(resultado.is_err());
        let erros = resultado.unwrap_err();
        assert!(erros
            .iter()
            .any(|e| e.contains("reprovou") && e.contains("falta teste")));
        assert!(erros.iter().any(|e| e.contains("pediu discussão")));
    }

    #[test]
    fn test_conferir_vale_o_ultimo() {
        let mut antigo = marcador_exemplo();
        antigo.commit = "abc1234567890".to_string();
        antigo.veredito = VereditoMarcador::Aprova;

        let mut novo = marcador_exemplo();
        novo.commit = "abc1234567890".to_string();
        novo.veredito = VereditoMarcador::Reprova;
        novo.revisores = vec![
            RevisorMarcador {
                modelo: "modelo-a".to_string(),
                veredito: VereditoMarcador::Reprova,
                pontos: vec!["quebrou tudo".to_string()],
            },
            RevisorMarcador {
                modelo: "modelo-b".to_string(),
                veredito: VereditoMarcador::Aprova,
                pontos: vec![],
            },
        ];

        let resultado = conferir(&[antigo, novo], "abc1234567890");
        assert!(resultado.is_err());
        let erros = resultado.unwrap_err();
        assert!(erros.iter().any(|e| e.contains("reprovou")));
    }

    #[test]
    fn test_extrair_ignora_invalidos() {
        let textos = [
            "texto normal sem marcador",
            "<!-- zylos-revisao:v1 {json invalido aqui -->",
            "mais texto aleatório",
        ];
        let refs: Vec<&str> = textos.to_vec();
        let marcadores = extrair(&refs);
        assert!(marcadores.is_empty());
    }

    #[test]
    fn test_agrupar_caminhos() {
        let caminhos = vec![
            "Cargo.lock".to_string(),
            "docs/ferramentas.md".to_string(),
            "imagem.png".to_string(),
            "crates/zylos-prs/src/a.rs".to_string(),
            "crates/zylos-prs/tests/b.rs".to_string(),
            ".github/workflows/ci.yml".to_string(),
        ];

        let (grupos, ignorados) = agrupar(&caminhos);

        assert_eq!(ignorados.len(), 3);
        assert!(
            ignorados
                .iter()
                .any(|i| i.arquivo == "Cargo.lock"
                    && i.motivo == "gerado pelo gerenciador de pacotes")
        );
        assert!(ignorados.iter().any(|i| i.arquivo == "docs/ferramentas.md"
            && i.motivo == "gerado pelo teste referencia_ferramentas"));
        assert!(ignorados
            .iter()
            .any(|i| i.arquivo == "imagem.png" && i.motivo == "binário, revisão não lê"));

        let grupo_crate = grupos.iter().find(|g| g.assunto == "crate zylos-prs");
        assert!(grupo_crate.is_some());
        let gc = grupo_crate.unwrap();
        assert_eq!(gc.arquivos.len(), 2);
        assert!(gc
            .arquivos
            .contains(&"crates/zylos-prs/src/a.rs".to_string()));
        assert!(gc
            .arquivos
            .contains(&"crates/zylos-prs/tests/b.rs".to_string()));

        let grupo_ci = grupos.iter().find(|g| g.assunto == "CI");
        assert!(grupo_ci.is_some());
        assert_eq!(grupo_ci.unwrap().arquivos, vec![".github/workflows/ci.yml"]);
    }
}

/// Marcador a partir da revisão dupla da fila (autor + auditor, F39.9/39.10). Parecer pulado
/// vira "precisa discutir" com o motivo, para o check não aceitar revisão que não houve.
pub fn de_registro(reg: &crate::revisao::RegistroRevisao, arquivos: &[String]) -> Marcador {
    use crate::exclusoes::Excluido;
    use crate::revisao::{MotivoPulo, Veredito};
    let revisores: Vec<RevisorMarcador> = [&reg.autor, &reg.auditor]
        .into_iter()
        .map(|p| {
            let (veredito, pontos) = match &p.veredito {
                Veredito::Aprova => (VereditoMarcador::Aprova, Vec::new()),
                Veredito::Reprova { pontos, .. } => (VereditoMarcador::Reprova, pontos.clone()),
                Veredito::Pulado { motivo } => (
                    VereditoMarcador::PrecisaDiscutir,
                    vec![match motivo {
                        MotivoPulo::Orcamento { .. } => {
                            "revisão pulada: teto de gasto do dia".into()
                        }
                        MotivoPulo::SemRevisor => "revisão pulada: sem revisor".into(),
                        MotivoPulo::Erro { detalhe } => format!("revisão pulada: {detalhe}"),
                        MotivoPulo::NaoRevisado { motivo } => {
                            format!("revisão não conta: {motivo}")
                        }
                    }],
                ),
            };
            // F78.8: o alarme falso que saiu do caminho continua no relatório.
            let descartados = p.descartados.iter().map(Excluido::resumo);
            RevisorMarcador {
                modelo: p.modelo.clone(),
                veredito,
                pontos: pontos.into_iter().chain(descartados).collect(),
            }
        })
        .collect();
    let veredito = if revisores
        .iter()
        .any(|r| r.veredito == VereditoMarcador::PrecisaDiscutir)
    {
        VereditoMarcador::PrecisaDiscutir
    } else if reg.liberado {
        VereditoMarcador::Aprova
    } else {
        VereditoMarcador::Reprova
    };
    let (grupos, ignorados) = agrupar(arquivos);
    Marcador {
        commit: reg.sha.clone(),
        revisores,
        veredito,
        grupos,
        ignorados,
        quando: reg.quando.clone(),
    }
}

#[cfg(test)]
mod testes_registro {
    use super::*;
    use crate::revisao::{Papel, Parecer, RegistroRevisao, Veredito};

    #[test]
    fn registro_liberado_vira_marcador_que_passa() {
        let p = |papel, modelo: &str| Parecer {
            papel,
            modelo: modelo.into(),
            veredito: Veredito::Aprova,
            resolvidos: vec![],
            descartados: vec![],
        };
        let reg = RegistroRevisao {
            filtrados_por_licao: 0,
            numero: 7,
            sha: "abcdef1234567".into(),
            autor: p(Papel::Autor, "gpt-6-astra"),
            auditor: p(Papel::Auditor, "claude-opus-5-5"),
            liberado: true,
            divergencia: None,
            quando: "2026-12-12T20:00:00Z".into(),
            base: String::new(),
            merge_base: String::new(),
            achados: vec![],
            pergunta: None,
        };
        let m = de_registro(&reg, &["crates/a/src/lib.rs".into(), "Cargo.lock".into()]);
        let texto = renderizar(&m);
        assert!(conferir(&extrair(&[&texto]), "abcdef1234567").is_ok());
        assert_eq!(m.ignorados.len(), 1);
    }
}
