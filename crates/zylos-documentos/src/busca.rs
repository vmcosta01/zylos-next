//! Achar o documento certo para um incidente: o primeiro passo do ciclo de correção (33.15).
//!
//! Busca lexical e determinística (sem modelo, sem rede): o incidente vira termos, cada
//! documento operacional ganha pontos pelos termos que aparecem no título, nas etiquetas do
//! YAML (gatilho e `tags`), nos subtítulos e no corpo, com pesos diferentes. O SOAR do gateway
//! anexa as 3 melhores sugestões a cada incidente.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::catalogo;
use crate::familia::{Familia, Tipo};
use crate::indice::{Documento, Indice};

/// O que a busca precisa de um incidente (o mesmo formato do SOAR, F21).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Incidente {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub categoria: String,
    #[serde(default)]
    pub origem: String,
    #[serde(default)]
    pub severidade: String,
}

impl Incidente {
    /// Lê os campos de um incidente do SOAR em JSON.
    pub fn do_json(v: &serde_json::Value) -> Incidente {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        Incidente {
            id: s("id"),
            titulo: s("titulo"),
            descricao: s("descricao"),
            categoria: s("categoria"),
            origem: s("origem"),
            severidade: s("severidade"),
        }
    }
}

/// Uma sugestão de documento.
#[derive(Debug, Clone, Serialize)]
pub struct Sugestao {
    pub caminho: String,
    pub titulo: String,
    pub tipo: Tipo,
    pub pontos: u32,
    /// Termos do incidente que casaram.
    pub termos: Vec<String>,
    /// Pares executáveis (`.runbook.yaml`) ou textos (`.md`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pares: Vec<String>,
}

const VAZIAS: &[&str] = &[
    "a", "o", "as", "os", "um", "uma", "de", "da", "do", "das", "dos", "e", "em", "no", "na",
    "nos", "nas", "por", "para", "com", "sem", "que", "se", "ao", "the", "and", "for", "with",
    "of", "to", "in", "on", "is", "not", "nao", "foi", "ser", "esta", "isso", "mais", "ou",
    "zylos",
];

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        x => x,
    }
}

/// Termos de um texto: minúsculas, sem acento, separados por tudo que não é letra ou número,
/// sem palavras vazias e sem termos de 1 ou 2 letras.
pub fn termos(texto: &str) -> BTreeSet<String> {
    let norm: String = texto
        .to_lowercase()
        .chars()
        .map(sem_acento)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    norm.split_whitespace()
        .filter(|t| t.len() > 2 && !VAZIAS.contains(t))
        .map(|t| raiz_simples(t).to_string())
        .collect()
}

/// Corta plural simples para `falhas`/`falha`, `runbooks`/`runbook` casarem.
fn raiz_simples(t: &str) -> &str {
    if t.len() > 4 {
        if let Some(r) = t.strip_suffix("es") {
            if r.ends_with('r') || r.ends_with('s') || r.ends_with('z') {
                return r;
            }
        }
        if let Some(r) = t.strip_suffix('s') {
            return r;
        }
    }
    t
}

fn subtitulos(md: &str) -> String {
    catalogo::sem_blocos_de_codigo(md)
        .lines()
        .filter(|l| l.starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Peso de cada lugar onde um termo aparece.
const PESO_TITULO: u32 = 6;
const PESO_ETIQUETA: u32 = 5;
const PESO_CAMINHO: u32 = 4;
const PESO_SUBTITULO: u32 = 2;
const PESO_CORPO: u32 = 1;

fn pontuar(raiz: &Path, d: &Documento, procura: &BTreeSet<String>) -> (u32, Vec<String>) {
    let texto = std::fs::read_to_string(raiz.join(&d.caminho)).unwrap_or_default();
    let lugares = [
        (termos(&d.titulo), PESO_TITULO),
        (termos(&d.etiquetas.join(" ")), PESO_ETIQUETA),
        (
            termos(&d.caminho.replace(['-', '_', '/', '.'], " ")),
            PESO_CAMINHO,
        ),
        (termos(&subtitulos(&texto)), PESO_SUBTITULO),
        (termos(&texto), PESO_CORPO),
    ];
    let mut pontos = 0;
    let mut casados = Vec::new();
    for t in procura {
        let mut melhor = 0;
        for (conj, peso) in &lugares {
            if conj.contains(t) {
                melhor += peso;
            }
        }
        if melhor > 0 {
            pontos += melhor;
            casados.push(t.clone());
        }
    }
    // Um termo só no corpo é fraco: exige pelo menos dois termos ou um forte.
    if casados.len() < 2 && pontos <= PESO_CORPO + PESO_SUBTITULO {
        return (0, Vec::new());
    }
    (pontos, casados)
}

/// Os `n` documentos operacionais que mais combinam com o incidente.
pub fn sugerir(raiz: &Path, indice: &Indice, inc: &Incidente, n: usize) -> Vec<Sugestao> {
    let procura = termos(&format!(
        "{} {} {} {} {}",
        inc.titulo,
        inc.titulo, // o título pesa o dobro na consulta
        inc.categoria.replace('_', " "),
        inc.origem,
        inc.descricao
    ));
    if procura.is_empty() {
        return Vec::new();
    }
    let mut v: Vec<Sugestao> = indice
        .documentos
        .iter()
        .filter(|d| d.familia == Some(Familia::Operacionais))
        .filter_map(|d| {
            let (pontos, termos) = pontuar(raiz, d, &procura);
            (pontos > 0).then(|| Sugestao {
                caminho: d.caminho.clone(),
                titulo: d.titulo.clone(),
                tipo: d.tipo,
                pontos,
                termos,
                pares: d.pares.clone(),
            })
        })
        .collect();
    // Mais pontos primeiro; empate: o executável (YAML ou fluxo) antes do texto, depois o nome.
    let exec = |t: Tipo| !matches!(t, Tipo::RunbookYaml | Tipo::PlaybookSoar);
    v.sort_by(|a, b| {
        b.pontos
            .cmp(&a.pontos)
            .then(exec(a.tipo).cmp(&exec(b.tipo)))
            .then(a.caminho.cmp(&b.caminho))
    });
    v.truncate(n);
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn termos_sem_acento_plural_e_vazias() {
        let t = termos("Falhas de aprovação no Gateway, runbooks");
        assert!(t.contains("falha"));
        assert!(t.contains("aprovacao"));
        assert!(t.contains("gateway"));
        assert!(t.contains("runbook"));
        assert!(!t.contains("de"));
    }

    #[test]
    fn acha_o_runbook_certo() {
        let d = tempfile::tempdir().expect("tmp");
        let r = d.path();
        let w = |rel: &str, c: &str| {
            let p = r.join(rel);
            std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
            std::fs::write(p, c).expect("gravar");
        };
        w(
            "runbooks/rb-zylos-backup.md",
            "# Backup e restauração\n\n## Backup falhou\nRode `zylos backup`.\n",
        );
        w(
            "runbooks/rb-zylos-aprovacao.md",
            "# Aprovação\n\n## Aprovação expirou\nConfira a caixa.\n",
        );
        w(
            "docs/soar/runbooks/zylos-backup.runbook.yaml",
            "metadata:\n  name: zylos-backup\n  version: \"1.0\"\n  trigger: backup_falhou\n  tags: [backup, restore]\n",
        );
        w("docs/guia.md", "# Guia de backup\nbackup backup backup\n");
        let i = Indice::montar(r);
        let inc = Incidente {
            titulo: "Backup noturno falhou".into(),
            categoria: "backup_falhou".into(),
            ..Default::default()
        };
        let s = sugerir(r, &i, &inc, 3);
        assert_eq!(s.len(), 2, "{s:?}");
        assert_eq!(s[0].caminho, "docs/soar/runbooks/zylos-backup.runbook.yaml");
        assert_eq!(s[1].caminho, "runbooks/rb-zylos-backup.md");
        // O guia não é operacional e não entra.
        assert!(s.iter().all(|x| x.caminho != "docs/guia.md"));
        assert!(sugerir(r, &i, &Incidente::default(), 3).is_empty());
    }
}
