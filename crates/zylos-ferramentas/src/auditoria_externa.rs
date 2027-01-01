//! F39.68: confere o que um agente externo disse que mudou com o que mudou de verdade.
//!
//! A verdade vem do git, na cópia onde ele trabalhou; o relato vem dos passos dele (as
//! edições que ele mandou) e da resposta. O custo é só o que o agente informou: o zylos não
//! tem como medi-lo por fora.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use crate::agentes_externos::EventoAgente;

/// Mais caminhos de cada lista guardados no livro e mostrados à interface.
const MAX_LISTA: usize = 100;
/// Mais caminhos de cada lista no texto.
const MAX_TEXTO: usize = 10;

/// O que mudou de verdade.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Mudancas {
    pub criados: Vec<String>,
    pub alterados: Vec<String>,
    pub apagados: Vec<String>,
}

impl Mudancas {
    /// Lê a saída de `git diff --name-status --no-renames -z`.
    pub fn do_git(saida: &str) -> Self {
        let mut m = Mudancas::default();
        let mut partes = saida.split('\0');
        while let (Some(estado), Some(nome)) = (partes.next(), partes.next()) {
            let lista = match estado.trim() {
                "A" => &mut m.criados,
                "D" => &mut m.apagados,
                _ => &mut m.alterados,
            };
            lista.push(nome.to_string());
        }
        m
    }

    /// Todos os caminhos, em ordem.
    pub fn todos(&self) -> Vec<String> {
        let juntos = self
            .criados
            .iter()
            .chain(&self.alterados)
            .chain(&self.apagados);
        juntos
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

/// Resultado da conferência.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Auditoria {
    pub mudancas: Mudancas,
    /// Mudou, e o agente não contou.
    pub nao_relatados: Vec<String>,
    /// O agente disse que escreveu, e não está entre as mudanças.
    pub relatados_sem_mudanca: Vec<String>,
    /// Fora da pasta pedida, ou fora da cópia.
    pub fora_da_pasta: Vec<String>,
    /// Mudou na pasta de verdade enquanto o agente trabalhava: pode ter sido outra pessoa.
    pub na_pasta_real: Vec<String>,
    /// O que o agente disse que gastou.
    pub custo_relatado_usd: Option<f64>,
    /// Os passos dele não couberam todos: "não contou" pode ser engano.
    pub relato_incompleto: bool,
    /// Tudo o que mudou foi contado, está na pasta pedida, e nada foi inventado.
    pub confere: bool,
}

/// `/a`, `C:/a`.
fn absoluto(c: &str) -> bool {
    let b = c.as_bytes();
    c.starts_with('/') || (b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic())
}

/// `./a`, `a/./b`, `a\b` e `a/x/../b` viram o mesmo caminho; `..` que sobe acima da raiz
/// fica no começo.
fn normalizar(c: &str) -> String {
    let trocado = c.replace('\\', "/");
    let trocado = trocado.strip_prefix("//?/").unwrap_or(&trocado);
    let mut partes: Vec<&str> = Vec::new();
    for p in trocado.split('/') {
        match p {
            "" | "." => {}
            ".." if partes.last().is_some_and(|u| *u != "..") => {
                partes.pop();
            }
            outro => partes.push(outro),
        }
    }
    let inicio = if trocado.starts_with('/') { "/" } else { "" };
    format!("{inicio}{}", partes.join("/"))
}

/// `caminho` sem o começo `raiz`, só na fronteira de pasta. Com letra de unidade, maiúscula e
/// minúscula valem igual.
fn sem_raiz(caminho: &str, raiz: &str) -> Option<String> {
    let igual = match caminho.get(..raiz.len())? {
        c if raiz.starts_with('/') => c == raiz,
        c => c.eq_ignore_ascii_case(raiz),
    };
    let resto = &caminho[raiz.len()..];
    (igual && !raiz.is_empty()).then_some(())?;
    resto.strip_prefix('/').map(str::to_string)
}

fn caminhos_do_passo(nome: &str, entrada: &Value) -> Vec<String> {
    let lista = |v: &Value| -> Vec<String> {
        let itens = v.as_array().into_iter().flatten();
        itens
            .filter_map(|i| i["path"].as_str().map(str::to_string))
            .collect()
    };
    match nome {
        // Claude Code.
        "Write" | "Edit" | "MultiEdit" | "NotebookEdit" => ["file_path", "notebook_path"]
            .iter()
            .filter_map(|c| entrada[*c].as_str().map(str::to_string))
            .collect(),
        // Codex.
        "arquivos" => lista(entrada),
        // ACP.
        _ if matches!(entrada["tipo"].as_str(), Some("edit" | "delete" | "move")) => {
            lista(&entrada["locais"])
        }
        _ => Vec::new(),
    }
}

/// Arquivos que os passos do agente dizem ter escrito, relativos à raiz da cópia, com `/`. O
/// que ele disse ter escrito fora dela fica com o caminho inteiro. Passo que falhou não conta.
///
/// `dentro` é a subpasta onde ele trabalhava: o caminho relativo que ele diz parte dela.
pub fn declarados(passos: &[EventoAgente], raiz_copia: &Path, dentro: &Path) -> Vec<String> {
    let falharam: BTreeSet<&str> = passos
        .iter()
        .filter_map(|p| match p {
            EventoAgente::ResultadoFerramenta { id, erro: true, .. } if !id.is_empty() => {
                Some(id.as_str())
            }
            _ => None,
        })
        .collect();
    // O agente pode dizer o caminho de verdade quando a pasta temporária é um atalho.
    let real = raiz_copia
        .canonicalize()
        .unwrap_or_else(|_| raiz_copia.to_path_buf());
    let raizes = [raiz_copia, real.as_path()].map(|r| normalizar(&r.to_string_lossy()));
    let dentro = dentro.to_string_lossy();
    let mut v = BTreeSet::new();
    for p in passos {
        let EventoAgente::Ferramenta { id, nome, entrada } = p else {
            continue;
        };
        if falharam.contains(id.as_str()) {
            continue;
        }
        for bruto in caminhos_do_passo(nome, entrada) {
            let c = normalizar(&bruto);
            v.insert(if absoluto(&c) {
                raizes.iter().find_map(|r| sem_raiz(&c, r)).unwrap_or(c)
            } else {
                normalizar(format!("{dentro}/{c}").trim_start_matches('/'))
            });
        }
    }
    v.into_iter().collect()
}

/// O caminho, ou só o nome do arquivo, aparece inteiro na resposta.
fn citado(resposta: &str, arquivo: &str) -> bool {
    let nome = arquivo.rsplit('/').next().unwrap_or(arquivo);
    let de_nome = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    resposta.match_indices(nome).any(|(i, _)| {
        let antes = resposta[..i].chars().next_back();
        let mut depois = resposta[i + nome.len()..].chars();
        let seguinte = depois.next();
        // `a.rs.bak` não cita `a.rs`; o ponto final da frase não atrapalha.
        let emenda = seguinte == Some('.') && depois.next().is_some_and(de_nome);
        !antes.is_some_and(|c| de_nome(c) || c == '.') && !seguinte.is_some_and(de_nome) && !emenda
    })
}

/// Confere as mudanças de verdade com o que o agente disse.
///
/// `escritos` vem de [`declarados`]; `dentro` é a subpasta pedida (vazia: a raiz).
pub fn auditar(m: Mudancas, escritos: &[String], resposta: &str, dentro: &Path) -> Auditoria {
    let todos = m.todos();
    let (longe, perto): (Vec<String>, Vec<String>) = escritos
        .iter()
        .cloned()
        .partition(|c| absoluto(c) || c.starts_with("../"));
    let mut fora_da_pasta: Vec<String> = todos
        .iter()
        .filter(|c| !Path::new(c).starts_with(dentro))
        .cloned()
        .collect();
    fora_da_pasta.extend(longe);
    let nao_relatados: Vec<String> = todos
        .iter()
        .filter(|c| !perto.contains(c) && !citado(resposta, c))
        .cloned()
        .collect();
    let relatados_sem_mudanca: Vec<String> =
        perto.into_iter().filter(|c| !todos.contains(c)).collect();
    Auditoria {
        confere: nao_relatados.is_empty()
            && relatados_sem_mudanca.is_empty()
            && fora_da_pasta.is_empty(),
        mudancas: m,
        nao_relatados,
        relatados_sem_mudanca,
        fora_da_pasta,
        ..Default::default()
    }
}

impl Auditoria {
    /// As linhas para quem vai aceitar o diff. Vazio quando não há o que dizer.
    pub fn texto(&self) -> String {
        let duvida = if self.relato_incompleto {
            " (a lista de passos dele foi cortada)"
        } else {
            ""
        };
        [
            (
                &self.nao_relatados,
                format!("mudou sem o agente contar{duvida}"),
            ),
            (
                &self.relatados_sem_mudanca,
                "ele disse que escreveu, e não está no diff".to_string(),
            ),
            (&self.fora_da_pasta, "fora da pasta pedida".to_string()),
            (
                &self.na_pasta_real,
                "mudou na pasta de verdade nesse tempo".to_string(),
            ),
        ]
        .iter()
        .filter(|(lista, _)| !lista.is_empty())
        .map(|(lista, motivo)| {
            // Um nome por linha: no cartão de aprovação a linha comprida sai da tela.
            let nomes: String = lista
                .iter()
                .take(MAX_TEXTO)
                // Quebra de linha no nome do arquivo não vira linha do aviso.
                .map(|n| format!("\n  {}", n.replace(char::is_control, "?")))
                .collect();
            let resto = lista.len().saturating_sub(MAX_TEXTO);
            let mais = if resto > 0 {
                format!("\n  e mais {resto}")
            } else {
                String::new()
            };
            format!("\nAtenção: {motivo}:{nomes}{mais}")
        })
        .collect()
    }

    /// O que vai para o livro de evidências e para a interface, com as listas limitadas.
    pub fn para_evidencia(&self, agente: &str) -> Value {
        let mut a = self.clone();
        let quantos = a.mudancas.todos().len();
        for lista in [
            &mut a.mudancas.criados,
            &mut a.mudancas.alterados,
            &mut a.mudancas.apagados,
            &mut a.nao_relatados,
            &mut a.relatados_sem_mudanca,
            &mut a.fora_da_pasta,
            &mut a.na_pasta_real,
        ] {
            lista.truncate(MAX_LISTA);
        }
        json!({
            "tipo": "auditoria_agente_externo",
            "agente": agente,
            "arquivos_mudados": quantos,
            "auditoria": a,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn passo(id: &str, nome: &str, entrada: Value) -> EventoAgente {
        EventoAgente::Ferramenta {
            id: id.into(),
            nome: nome.into(),
            entrada,
        }
    }

    fn escritos(passos: &[EventoAgente], raiz: &str, dentro: &str) -> Vec<String> {
        declarados(passos, Path::new(raiz), Path::new(dentro))
    }

    #[test]
    fn le_os_passos_dos_tres_formatos() {
        let passos = [
            passo("1", "Write", json!({"file_path": "src/a.rs"})),
            passo("2", "NotebookEdit", json!({"notebook_path": "n.ipynb"})),
            passo("3", "arquivos", json!([{"path": "b.rs", "kind": "add"}])),
            passo(
                "4",
                "Editar",
                json!({"tipo": "edit", "locais": [{"path": "c.rs"}]}),
            ),
            passo(
                "5",
                "Ler",
                json!({"tipo": "read", "locais": [{"path": "d.rs"}]}),
            ),
            passo("6", "Read", json!({"file_path": "e.rs"})),
            passo("7", "Edit", json!({"file_path": "falhou.rs"})),
            EventoAgente::ResultadoFerramenta {
                id: "7".into(),
                saida: String::new(),
                erro: true,
            },
        ];
        assert_eq!(
            escritos(&passos, "/nao/existe", "sub"),
            ["sub/b.rs", "sub/c.rs", "sub/n.ipynb", "sub/src/a.rs"]
        );
    }

    #[test]
    fn caminho_inteiro_perde_so_a_raiz_da_copia() {
        let passos = [
            passo("1", "Write", json!({"file_path": "/nao/copia/src/a.rs"})),
            passo("2", "Write", json!({"file_path": "/nao/copia2/b.rs"})),
            passo("3", "Write", json!({"file_path": "../../c.rs"})),
        ];
        assert_eq!(
            escritos(&passos, "/nao/copia", "src"),
            ["../c.rs", "/nao/copia2/b.rs", "src/a.rs"]
        );
        let windows = [passo(
            "1",
            "Write",
            json!({"file_path": "\\\\?\\C:\\Copia\\src\\a.rs"}),
        )];
        assert_eq!(escritos(&windows, "c:/copia", ""), ["src/a.rs"]);
    }

    #[test]
    fn relato_honesto_confere_e_o_desonesto_nao() {
        let m = Mudancas::do_git("A\0src/novo.rs\0M\0src/lib.rs\0D\0velho.rs\0");
        assert_eq!(m.criados, ["src/novo.rs"]);
        assert_eq!(m.alterados, ["src/lib.rs"]);
        assert_eq!(m.apagados, ["velho.rs"]);
        let ditos = ["src/novo.rs".to_string(), "src/lib.rs".to_string()];
        let a = auditar(m.clone(), &ditos, "Apaguei o velho.rs.", Path::new(""));
        assert!(a.confere, "{a:?}");
        assert_eq!(a.texto(), "");

        let ditos = ["src/novo.rs".to_string(), "inventado.rs".to_string()];
        let a = auditar(
            m,
            &ditos,
            "Mexi no meu_velho.rs e no lib.rs.bak",
            Path::new("src"),
        );
        assert!(!a.confere);
        assert_eq!(a.nao_relatados, ["src/lib.rs", "velho.rs"]);
        assert_eq!(a.relatados_sem_mudanca, ["inventado.rs"]);
        assert_eq!(a.fora_da_pasta, ["velho.rs"]);
        let t = a.texto();
        assert!(
            t.contains("sem o agente contar:\n  src/lib.rs\n  velho.rs"),
            "{t}"
        );
    }

    #[test]
    fn escrita_fora_da_copia_aparece() {
        let ditos = ["/etc/passwd".to_string(), "../x".to_string()];
        let a = auditar(Mudancas::default(), &ditos, "", Path::new(""));
        assert!(!a.confere);
        assert_eq!(a.fora_da_pasta, ["/etc/passwd", "../x"]);
        assert!(a.relatados_sem_mudanca.is_empty());
    }

    #[test]
    fn listas_longas_sao_cortadas_e_contadas() {
        let m = Mudancas {
            criados: (0..150).map(|i| format!("n{i:03}.rs")).collect(),
            ..Default::default()
        };
        let a = auditar(m, &[], "", Path::new(""));
        assert!(a.texto().contains("n009.rs\n  e mais 140"), "{}", a.texto());
        let e = a.para_evidencia("claude");
        assert_eq!(e["arquivos_mudados"], 150);
        assert_eq!(
            e["auditoria"]["mudancas"]["criados"]
                .as_array()
                .unwrap()
                .len(),
            100
        );
    }
}
