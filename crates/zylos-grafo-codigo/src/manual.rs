//! Manual de comportamentos (F40.8, do paper "Harness Handbook"): liga cada comportamento do
//! harness aos pontos do código (arquivo:linha, seguindo as chamadas) e aos campos do estado
//! da execução que ele lê e escreve. O catálogo de comportamentos é escrito à mão (TOML); o
//! resto sai do grafo de chamadas. Âncora que sumiu do código aparece em `faltando`, para o
//! manual não mentir sem ninguém ver.

use std::collections::{BTreeMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{Confianca, GrafoCodigo, SimboloNodo, TipoAresta, TipoSimbolo};

/// Um comportamento do catálogo.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comportamento {
    /// Identificador curto e estável.
    pub id: String,
    /// Nome para pessoas.
    pub nome: String,
    /// O que o comportamento faz, em uma ou duas frases.
    pub descricao: String,
    /// Símbolos de entrada (`nome` ou `Dono::nome`).
    pub ancoras: Vec<String>,
}

/// O catálogo escrito à mão.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogo {
    /// Campos do estado da execução a rastrear (`e.<campo>`).
    #[serde(default)]
    pub campos_estado: Vec<String>,
    /// Os comportamentos, na ordem do manual.
    pub comportamento: Vec<Comportamento>,
}

// peça solta: usada pelo exemplo `manual_do_zylos`, que gera o manual
/// Lê o catálogo. Recusa id repetido e comportamento sem âncora.
pub fn ler_catalogo(texto: &str) -> Result<Catalogo, String> {
    let c: Catalogo = toml::from_str(texto).map_err(|e| format!("catálogo inválido: {e}"))?;
    let mut ids = HashSet::new();
    for b in &c.comportamento {
        if !ids.insert(b.id.as_str()) {
            return Err(format!("id repetido no catálogo: {}", b.id));
        }
        if b.ancoras.is_empty() {
            return Err(format!("comportamento sem âncora: {}", b.id));
        }
    }
    Ok(c)
}

/// Um ponto do código ligado a um comportamento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Local {
    /// `Dono::nome` ou `nome`.
    pub simbolo: String,
    /// Caminho relativo.
    pub arquivo: String,
    /// Linha da definição.
    pub linha: usize,
    /// 0 = âncora; n = chamado a n passos dela.
    pub profundidade: usize,
}

/// Se o comportamento lê e/ou escreve um campo do estado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Uso {
    /// Lê o campo.
    pub le: bool,
    /// Escreve o campo.
    pub escreve: bool,
}

/// Um comportamento resolvido no código.
#[derive(Debug, Clone, Serialize)]
pub struct Entrada {
    /// Id do catálogo.
    pub id: String,
    /// Nome do catálogo.
    pub nome: String,
    /// Descrição do catálogo.
    pub descricao: String,
    /// Pontos do código, por profundidade, arquivo e linha.
    pub locais: Vec<Local>,
    /// Âncoras que não existem mais no código.
    pub faltando: Vec<String>,
    /// Campos do estado lidos/escritos nos locais.
    pub estado: BTreeMap<String, Uso>,
}

fn nome_de(s: &SimboloNodo) -> String {
    match &s.dono {
        Some(d) => format!("{d}::{}", s.nome),
        None => s.nome.clone(),
    }
}

const ESCRITAS: [&str; 8] = [
    ".push(",
    ".insert(",
    ".remove(",
    ".clear(",
    ".extend(",
    ".entry(",
    ".retain(",
    ".truncate(",
];

fn eh_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Usos de `e.<campo>`/`exec.<campo>` numa linha: (lê, escreve).
fn usos_na_linha(linha: &str, campo: &str, uso: &mut Uso) {
    for prefixo in ["e.", "exec."] {
        let padrao = format!("{prefixo}{campo}");
        let b = linha.as_bytes();
        let mut desde = 0;
        while let Some(p) = linha[desde..].find(&padrao) {
            let i = desde + p;
            let fim = i + padrao.len();
            desde = fim;
            if (i > 0 && (eh_ident(b[i - 1]) || b[i - 1] == b'.'))
                || b.get(fim).is_some_and(|c| eh_ident(*c))
            {
                continue;
            }
            let resto = &linha[fim..];
            let r = resto.trim_start();
            let atribui = (r.starts_with('=') && !r.starts_with("=="))
                || r.starts_with("+=")
                || r.starts_with("-=");
            if atribui || ESCRITAS.iter().any(|m| resto.starts_with(m)) {
                uso.escreve = true;
            } else {
                uso.le = true;
            }
        }
    }
}

/// Resolve o catálogo no grafo. Segue as chamadas (confiança alta ou média) até
/// `profundidade` níveis, só funções e métodos, no máximo `max_locais` por comportamento.
pub fn montar(
    g: &GrafoCodigo,
    cat: &Catalogo,
    fonte: &dyn Fn(&str) -> Option<String>,
    profundidade: usize,
    max_locais: usize,
) -> Vec<Entrada> {
    let mut cache: BTreeMap<String, Option<String>> = BTreeMap::new();
    cat.comportamento
        .iter()
        .map(|b| {
            let mut vistos: HashSet<usize> = HashSet::new();
            let mut achados: Vec<(&SimboloNodo, usize)> = Vec::new();
            let mut fila = VecDeque::new();
            let mut faltando = Vec::new();
            for a in &b.ancoras {
                let s = g.buscar(a);
                if s.is_empty() {
                    faltando.push(a.clone());
                }
                for s in s {
                    if achados.len() < max_locais && vistos.insert(s.id) {
                        achados.push((s, 0));
                        fila.push_back((s.id, 0));
                    }
                }
            }
            while let Some((id, prof)) = fila.pop_front() {
                if prof >= profundidade {
                    continue;
                }
                for ar in g.chamados(id) {
                    if ar.tipo != TipoAresta::Chama || ar.confianca == Confianca::Baixa {
                        continue;
                    }
                    for &alvo in &ar.para {
                        let Some(s) = g.simbolos.get(alvo).filter(|s| s.id == alvo) else {
                            continue;
                        };
                        if !matches!(s.tipo, TipoSimbolo::Funcao | TipoSimbolo::Metodo)
                            || achados.len() >= max_locais
                            || !vistos.insert(alvo)
                        {
                            continue;
                        }
                        achados.push((s, prof + 1));
                        fila.push_back((alvo, prof + 1));
                    }
                }
            }
            achados.sort_by(|(a, pa), (b, pb)| {
                (pa, &a.arquivo, a.linha).cmp(&(pb, &b.arquivo, b.linha))
            });
            let mut estado: BTreeMap<String, Uso> = BTreeMap::new();
            for (s, _) in &achados {
                let texto = cache
                    .entry(s.arquivo.clone())
                    .or_insert_with(|| fonte(&s.arquivo));
                let Some(texto) = texto else { continue };
                for linha in texto
                    .lines()
                    .skip(s.linha.saturating_sub(1))
                    .take(s.linha_fim.saturating_sub(s.linha) + 1)
                {
                    for c in &cat.campos_estado {
                        let mut u = Uso::default();
                        usos_na_linha(linha, c, &mut u);
                        if u.le || u.escreve {
                            let t = estado.entry(c.clone()).or_default();
                            t.le |= u.le;
                            t.escreve |= u.escreve;
                        }
                    }
                }
            }
            Entrada {
                id: b.id.clone(),
                nome: b.nome.clone(),
                descricao: b.descricao.clone(),
                locais: achados
                    .iter()
                    .map(|(s, p)| Local {
                        simbolo: nome_de(s),
                        arquivo: s.arquivo.clone(),
                        linha: s.linha,
                        profundidade: *p,
                    })
                    .collect(),
                faltando,
                estado,
            }
        })
        .collect()
}

/// O manual em Markdown.
pub fn markdown(entradas: &[Entrada]) -> String {
    let mut m = String::from("# Manual de comportamentos do zylos\n\n");
    m.push_str(
        "> Gerado; não edite à mão. O catálogo fica em `docs/manual-zylos/comportamentos.toml`; \
         regenere com `cargo run -p zylos-grafo-codigo --example manual_do_zylos`.\n\n",
    );
    for e in entradas {
        m.push_str(&format!("- [{}](#{}) (`{}`)\n", e.nome, e.id, e.id));
    }
    for e in entradas {
        m.push_str(&format!(
            "\n<a id=\"{}\"></a>\n## {} (`{}`)\n\n{}\n\nEntradas:\n\n",
            e.id, e.nome, e.id, e.descricao
        ));
        let item = |l: &Local| format!("- `{}` — `{}:{}`\n", l.simbolo, l.arquivo, l.linha);
        for l in e.locais.iter().filter(|l| l.profundidade == 0) {
            m.push_str(&item(l));
        }
        let mut nivel = 0;
        for l in e.locais.iter().filter(|l| l.profundidade > 0) {
            if l.profundidade != nivel {
                nivel = l.profundidade;
                m.push_str(&format!(
                    "\nChamados a {nivel} passo{} das entradas:\n\n",
                    if nivel > 1 { "s" } else { "" }
                ));
            }
            m.push_str(&item(l));
        }
        if !e.estado.is_empty() {
            m.push_str("\nEstado da execução:\n\n| campo | lê | escreve |\n|---|---|---|\n");
            for (c, u) in &e.estado {
                let x = |b: bool| if b { "sim" } else { "" };
                m.push_str(&format!("| `{c}` | {} | {} |\n", x(u.le), x(u.escreve)));
            }
        }
        if !e.faltando.is_empty() {
            m.push_str(&format!(
                "\nÂncoras que não existem mais: {}\n",
                e.faltando
                    .iter()
                    .map(|a| format!("`{a}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "struct Agente;
impl Agente {
    fn revisar(&self, e: &mut Execucao) {
        e.passos.push(1);
        ajuda(e);
    }
}
fn ajuda(e: &mut Execucao) {
    if e.estado == 1 {
        e.motivos.clear();
    }
    let _ = e.tarefa.len();
    let _ = e.tarefas_extra;
    e.custo += 1;
}
";

    fn cat() -> Catalogo {
        ler_catalogo(
            r#"campos_estado = ["passos", "estado", "motivos", "tarefa", "custo"]
[[comportamento]]
id = "rev"
nome = "Revisor"
descricao = "Revisa."
ancoras = ["Agente::revisar", "nao_existe"]
"#,
        )
        .unwrap()
    }

    #[test]
    fn monta_locais_e_estado() {
        let g = GrafoCodigo::de_textos(&[("src/a.rs".into(), A.into())]);
        let fonte = |c: &str| (c == "src/a.rs").then(|| A.to_string());
        let e = &montar(&g, &cat(), &fonte, 2, 50)[0];
        assert_eq!(e.faltando, vec!["nao_existe".to_string()]);
        let l: Vec<(&str, usize)> = e
            .locais
            .iter()
            .map(|l| (l.simbolo.as_str(), l.profundidade))
            .collect();
        assert_eq!(l, vec![("Agente::revisar", 0), ("ajuda", 1)]);
        let u = |c: &str| e.estado[c];
        assert_eq!(
            u("passos"),
            Uso {
                le: false,
                escreve: true
            }
        );
        assert_eq!(
            u("motivos"),
            Uso {
                le: false,
                escreve: true
            }
        );
        assert_eq!(
            u("estado"),
            Uso {
                le: true,
                escreve: false
            }
        );
        assert_eq!(
            u("tarefa"),
            Uso {
                le: true,
                escreve: false
            },
            "tarefas_extra não conta"
        );
        assert_eq!(
            u("custo"),
            Uso {
                le: false,
                escreve: true
            }
        );
        // Profundidade 0: só a âncora.
        assert_eq!(montar(&g, &cat(), &fonte, 0, 50)[0].locais.len(), 1);

        let md = markdown(&montar(&g, &cat(), &fonte, 2, 50));
        assert!(md.starts_with("# Manual de comportamentos do zylos"));
        assert!(md.contains("## Revisor (`rev`)"));
        assert!(md.contains("Chamados a 1 passo das entradas:\n\n- `ajuda` — `src/a.rs:8`"));
        assert!(md.contains("`nao_existe`"));
    }

    #[test]
    fn catalogo_recusa_id_repetido_e_sem_ancora() {
        let dois = r#"[[comportamento]]
id = "x"
nome = "X"
descricao = "d"
ancoras = ["a"]
[[comportamento]]
id = "x"
nome = "Y"
descricao = "d"
ancoras = ["b"]
"#;
        assert!(ler_catalogo(dois).unwrap_err().contains("repetido"));
        let vazio =
            "[[comportamento]]\nid = \"x\"\nnome = \"X\"\ndescricao = \"d\"\nancoras = []\n";
        assert!(ler_catalogo(vazio).is_err());
    }
}
