//! Divisor de lote sem conflito (F47.3): antes de rodar N tarefas em paralelo, prevê os
//! arquivos que cada uma toca (arquivos e símbolos citados + raio de impacto, 38.5/38.6) e
//! monta ondas: dentro de uma onda as tarefas não se cruzam e rodam em paralelo (cada uma
//! no seu worktree); as que se cruzam vão para ondas seguintes. Tarefa sem previsão roda
//! sozinha no fim, porque não dá para garantir que não conflita.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::GrafoCodigo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TarefaLote {
    pub id: String,
    pub texto: String,
    #[serde(default)]
    pub arquivos: Vec<String>,
    #[serde(default)]
    pub simbolos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Previsao {
    pub id: String,
    pub arquivos: BTreeSet<String>,
    pub motivos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Divisao {
    /// Em sequência; as tarefas de cada onda rodam em paralelo.
    pub ondas: Vec<Vec<String>>,
    /// Pares que se cruzam e os arquivos em comum.
    pub separadas: Vec<(String, String, Vec<String>)>,
    pub sem_previsao: Vec<String>,
}

const EXTENSOES: [&str; 8] = [".rs", ".py", ".ts", ".tsx", ".js", ".go", ".toml", ".md"];
/// Profundidade e limite do raio de impacto por tarefa.
const PROFUNDIDADE: usize = 2;
const LIMITE: usize = 300;

fn normalizar(caminho: &str) -> String {
    let c = caminho.trim().replace('\\', "/");
    let mut s = c.as_str();
    while let Some(r) = s.strip_prefix("./") {
        s = r;
    }
    s.to_string()
}

/// Arquivos do grafo iguais ao citado ou que terminam em `/citado`.
fn casar_arquivo(arquivos: &BTreeSet<&str>, citado: &str) -> Vec<String> {
    let fim = format!("/{citado}");
    arquivos
        .iter()
        .filter(|a| **a == citado || a.ends_with(&fim))
        .map(|a| a.to_string())
        .collect()
}

pub fn prever(grafo: &GrafoCodigo, t: &TarefaLote) -> Previsao {
    let mut arquivos = BTreeSet::new();
    let mut motivos = Vec::new();
    for a in t
        .arquivos
        .iter()
        .map(|a| normalizar(a))
        .filter(|a| !a.is_empty())
    {
        motivos.push(format!("arquivo declarado: {a}"));
        arquivos.insert(a);
    }
    let do_grafo: BTreeSet<&str> = grafo.simbolos.iter().map(|s| s.arquivo.as_str()).collect();
    let separador = |c: char| c.is_whitespace() || "`,();:\"'".contains(c);
    let citados: BTreeSet<String> = t
        .texto
        .split(separador)
        .map(|p| normalizar(p.trim_end_matches('.')))
        .filter(|p| p.contains('/') || EXTENSOES.iter().any(|e| p.ends_with(e)))
        .collect();
    let mut novos = Vec::new();
    for c in citados {
        let casados = casar_arquivo(&do_grafo, &c);
        match casados.len() {
            // Caminho completo que ainda não existe: arquivo novo.
            0 if c.contains('/') && EXTENSOES.iter().any(|e| c.ends_with(e)) => {
                motivos.push(format!("arquivo novo citado: {c}"));
                novos.push(c.clone());
                arquivos.insert(c);
            }
            0 => {}
            1 => motivos.push(format!("arquivo citado: {}", casados[0])),
            n => motivos.push(format!("arquivo citado {c} é ambíguo: conta os {n}")),
        }
        arquivos.extend(casados);
    }
    // Arquivo novo num crate pede registrar o módulo no lib.rs ou main.rs dele.
    for n in novos {
        if let Some((pacote, _)) = n.split_once("/src/") {
            let raiz_mod = ["lib.rs", "main.rs"]
                .iter()
                .map(|f| format!("{pacote}/src/{f}"))
                .find(|f| do_grafo.contains(f.as_str()));
            if let Some(r) = raiz_mod.filter(|r| *r != n) {
                motivos.push(format!("{n} é novo: registrar em {r}"));
                arquivos.insert(r);
            }
        }
    }
    let mut nomes: Vec<String> = t.simbolos.clone();
    let crases = t.texto.split('`').skip(1).step_by(2).map(str::trim);
    for id in crases {
        let parece_simbolo = !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == ':');
        if parece_simbolo && !nomes.iter().any(|n| n == id) && !grafo.buscar(id).is_empty() {
            nomes.push(id.to_string());
        }
    }
    if !nomes.is_empty() {
        let raio = grafo.raio_por_simbolos(&nomes, PROFUNDIDADE, LIMITE);
        motivos.push(format!(
            "símbolos {} → {} arquivos pelo raio de impacto{}",
            nomes
                .iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", "),
            raio.arquivos.len(),
            if raio.truncado { " (cortado)" } else { "" }
        ));
        arquivos.extend(raio.arquivos);
    }
    Previsao {
        id: t.id.clone(),
        arquivos,
        motivos,
    }
}

/// Até onde duas tarefas contam como "se cruzam".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Granularidade {
    /// Mesmo pacote (`crates/x`, `apps/x`; fora deles, o arquivo): o padrão. A previsão pelo
    /// texto erra arquivos vizinhos (o `lib.rs` que registra o módulo, o arquivo central do
    /// crate), então tarefas no mesmo pacote vão em sequência.
    #[default]
    Pacote,
    /// Só o mesmo arquivo previsto: mais paralelo, mais risco de conflito.
    Arquivo,
}

fn chave(arquivo: &str, g: Granularidade) -> String {
    let partes: Vec<&str> = arquivo.splitn(3, '/').collect();
    match (g, partes.as_slice()) {
        (Granularidade::Pacote, ["crates" | "apps", pacote, _]) => {
            format!("{}/{pacote}/", partes[0])
        }
        _ => arquivo.to_string(),
    }
}

pub fn dividir(previsoes: &[Previsao], g: Granularidade) -> Divisao {
    let chaves: Vec<BTreeSet<String>> = previsoes
        .iter()
        .map(|p| p.arquivos.iter().map(|a| chave(a, g)).collect())
        .collect();
    let mut separadas = Vec::new();
    for i in 0..previsoes.len() {
        for j in i + 1..previsoes.len() {
            let comuns: Vec<String> = chaves[i].intersection(&chaves[j]).cloned().collect();
            if !comuns.is_empty() {
                separadas.push((previsoes[i].id.clone(), previsoes[j].id.clone(), comuns));
            }
        }
    }
    let mut ondas: Vec<(Vec<String>, BTreeSet<&str>)> = Vec::new();
    let mut sem_previsao = Vec::new();
    for (p, ks) in previsoes.iter().zip(&chaves) {
        if ks.is_empty() {
            sem_previsao.push(p.id.clone());
            continue;
        }
        let livre = ondas
            .iter_mut()
            .find(|(_, usadas)| ks.iter().all(|k| !usadas.contains(k.as_str())));
        match livre {
            Some((ids, usadas)) => {
                ids.push(p.id.clone());
                usadas.extend(ks.iter().map(String::as_str));
            }
            None => ondas.push((vec![p.id.clone()], ks.iter().map(String::as_str).collect())),
        }
    }
    Divisao {
        ondas: ondas
            .into_iter()
            .map(|(ids, _)| ids)
            .chain(sem_previsao.iter().map(|id| vec![id.clone()]))
            .collect(),
        separadas,
        sem_previsao,
    }
}

pub fn relatorio(d: &Divisao, previsoes: &[Previsao]) -> String {
    let mut s = String::new();
    for (i, onda) in d.ondas.iter().enumerate() {
        let juntas = if onda.len() > 1 { " (em paralelo)" } else { "" };
        s.push_str(&format!("Onda {}{juntas}: {}\n", i + 1, onda.join(", ")));
    }
    if !d.separadas.is_empty() {
        s.push_str("Separadas:\n");
        for (a, b, comuns) in &d.separadas {
            s.push_str(&format!("- {a} × {b}: {}\n", comuns.join(", ")));
        }
    }
    if !d.sem_previsao.is_empty() {
        s.push_str(&format!(
            "Sem previsão (rodam sozinhas): {}\n",
            d.sem_previsao.join(", ")
        ));
    }
    for p in previsoes {
        let m = if p.motivos.is_empty() {
            "nada citado".to_string()
        } else {
            p.motivos.join("; ")
        };
        s.push_str(&format!("{}: {} arquivos — {m}\n", p.id, p.arquivos.len()));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grafo() -> GrafoCodigo {
        GrafoCodigo::de_textos(&[
            ("src/a.rs".into(), "pub fn base() -> u32 { 1 }\n".into()),
            (
                "src/b.rs".into(),
                "pub fn usa() -> u32 { crate::a::base() + 1 }\n".into(),
            ),
            ("src/c.rs".into(), "pub fn solta() -> u32 { 3 }\n".into()),
            ("outro/c.rs".into(), "pub fn outra() -> u32 { 4 }\n".into()),
        ])
    }

    fn t(id: &str, texto: &str) -> TarefaLote {
        TarefaLote {
            id: id.into(),
            texto: texto.into(),
            arquivos: vec![],
            simbolos: vec![],
        }
    }

    #[test]
    fn simbolo_traz_quem_chama_e_separa_as_que_se_cruzam() {
        let g = grafo();
        let ts = [
            t("muda-base", "Troque o retorno de `base` para u64."),
            t("mexe-b", "Ajuste src/b.rs para logar."),
            t("mexe-c", "Renomeie em src/c.rs."),
            t("vaga", "Melhore a documentação."),
        ];
        let ps: Vec<Previsao> = ts.iter().map(|x| prever(&g, x)).collect();
        assert!(
            ps[0].arquivos.contains("src/a.rs") && ps[0].arquivos.contains("src/b.rs"),
            "{:?}",
            ps[0]
        );
        let d = dividir(&ps, Granularidade::Arquivo);
        assert_eq!(
            d.ondas,
            vec![
                vec!["muda-base".to_string(), "mexe-c".into()],
                vec!["mexe-b".into()],
                vec!["vaga".into()]
            ]
        );
        assert_eq!(
            d.separadas,
            vec![("muda-base".into(), "mexe-b".into(), vec!["src/b.rs".into()])]
        );
        assert_eq!(d.sem_previsao, vec!["vaga".to_string()]);
        let r = relatorio(&d, &ps);
        assert!(
            r.starts_with("Onda 1 (em paralelo): muda-base, mexe-c\nOnda 2: mexe-b\n"),
            "{r}"
        );
        assert!(r.contains("- muda-base × mexe-b: src/b.rs"));
    }

    #[test]
    fn por_pacote_o_mesmo_crate_vai_em_sequencia() {
        let p = |id: &str, a: &[&str]| Previsao {
            id: id.into(),
            arquivos: a.iter().map(|s| s.to_string()).collect(),
            motivos: vec![],
        };
        let ps = [
            p("x", &["crates/zylos-a/src/um.rs"]),
            p("y", &["crates/zylos-a/src/dois.rs"]),
            p("z", &["apps/cli/src/main.rs", "docs/um.md"]),
            p("w", &["docs/dois.md"]),
        ];
        let d = dividir(&ps, Granularidade::Pacote);
        assert_eq!(
            d.ondas,
            vec![
                vec!["x".to_string(), "z".into(), "w".into()],
                vec!["y".into()]
            ]
        );
        assert_eq!(
            d.separadas,
            vec![("x".into(), "y".into(), vec!["crates/zylos-a/".into()])]
        );
        assert_eq!(dividir(&ps, Granularidade::Arquivo).ondas.len(), 1);
    }

    #[test]
    fn nome_ambiguo_conta_os_dois_e_declarado_entra() {
        let g = grafo();
        let mut x = t("x", "Mude c.rs.");
        x.arquivos = vec![".\\docs\\leia.md".into()];
        let p = prever(&g, &x);
        let esperado: BTreeSet<String> = ["docs/leia.md", "outro/c.rs", "src/c.rs"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(p.arquivos, esperado);
        assert!(p.motivos.iter().any(|m| m.contains("ambíguo")));
    }
}
