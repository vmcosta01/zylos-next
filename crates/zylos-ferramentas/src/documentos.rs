//! `documentos.importar` e `documentos.buscar`: o agente indexa arquivos do espaço de
//! trabalho (Markdown, texto, HTML, DOCX, PDF) e busca neles por palavras e significado.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_rag::Indice;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Coleção quando o agente não diz qual.
pub const COLECAO_PADRAO: &str = "documentos";
const MAX_ARQUIVO: u64 = 30 * 1024 * 1024;
const MAX_RESPOSTA: usize = 8000;

fn colecao_de(a: &Value) -> String {
    a.get("colecao")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(COLECAO_PADRAO)
        .to_string()
}

struct Importar {
    perfil: Perfil,
    indice: Arc<Indice>,
}

#[async_trait]
impl Ferramenta for Importar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = ctx
            .pasta_trabalho
            .clone()
            .ok_or_else(|| ErroFerramenta::falhou("esta execução não tem pasta de trabalho"))?;
        let caminho = a["caminho"].as_str().unwrap_or_default();
        let alvo = crate::arquivos::resolver(&raiz, caminho)?;
        let meta = std::fs::metadata(&alvo)
            .map_err(|e| ErroFerramenta::falhou(format!("{caminho}: {e}")))?;
        let arquivos: Vec<std::path::PathBuf> = if meta.is_dir() {
            walkdir::WalkDir::new(&alvo)
                .max_depth(6)
                .into_iter()
                .flatten()
                .filter(|e| e.file_type().is_file())
                .map(|e| e.into_path())
                .filter(|p| {
                    let n = p.to_string_lossy().to_ascii_lowercase();
                    [".md", ".txt", ".html", ".htm", ".docx", ".pdf", ".rst"]
                        .iter()
                        .any(|x| n.ends_with(x))
                })
                .take(500)
                .collect()
        } else {
            vec![alvo.clone()]
        };
        let col = colecao_de(&a);
        let mut feitos = Vec::new();
        let mut erros = Vec::new();
        for p in arquivos {
            if ctx.cancelar.is_cancelled() {
                break;
            }
            let rel = p
                .strip_prefix(&raiz)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            let tam = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            if tam > MAX_ARQUIVO {
                erros.push(format!("{rel}: grande demais"));
                continue;
            }
            let lido = std::fs::read(&p)
                .map_err(|e| e.to_string())
                .and_then(|b| zylos_rag::formatos::ler(&rel, &b));
            match lido {
                Ok(t) => match self.indice.adicionar(&col, &rel, "arquivo", &t).await {
                    Ok(d) => {
                        feitos.push(json!({"nome": rel, "pedacos": d.pedacos, "novo": d.novo}))
                    }
                    Err(e) => erros.push(format!("{rel}: {e}")),
                },
                Err(e) => erros.push(format!("{rel}: {e}")),
            }
        }
        let mut t = format!(
            "{} documento(s) na coleção {col}: {}.",
            feitos.len(),
            feitos
                .iter()
                .map(|d| format!(
                    "{} ({} pedaços)",
                    d["nome"].as_str().unwrap_or(""),
                    d["pedacos"]
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if !erros.is_empty() {
            t.push_str(&format!("\nNão deu: {}", erros.join("; ")));
        }
        if feitos.is_empty() && !erros.is_empty() {
            return Err(ErroFerramenta::falhou(t));
        }
        Ok(
            Saida::texto(t)
                .com_dados(json!({"colecao": col, "documentos": feitos, "erros": erros})),
        )
    }
}

struct Buscar {
    perfil: Perfil,
    indice: Arc<Indice>,
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let consulta = a["consulta"].as_str().unwrap_or_default();
        let limite = a.get("limite").and_then(Value::as_u64).unwrap_or(5) as usize;
        let col = colecao_de(&a);
        let achados = self
            .indice
            .buscar(&col, consulta, limite)
            .await
            .map_err(ErroFerramenta::falhou)?;
        if achados.is_empty() {
            return Ok(Saida::texto(format!("Nada encontrado na coleção {col}."))
                .com_dados(json!({"itens": []})));
        }
        let mut t = String::new();
        for (i, x) in achados.iter().enumerate() {
            let onde = onde(x);
            let bloco = format!("[{}] {onde}\n{}\n\n", i + 1, x.texto);
            if t.len() + bloco.len() > MAX_RESPOSTA {
                break;
            }
            t.push_str(&bloco);
        }
        // As fontes vão para o chat citar (F22.7); o trecho vai curto, o modelo já leu tudo.
        let fontes: Vec<Value> = achados
            .iter()
            .map(|x| {
                json!({
                    "colecao": col,
                    "documento": x.documento,
                    "secao": x.secao,
                    "pagina": x.pagina,
                    "trecho": curto(&x.texto, TRECHO_FONTE),
                })
            })
            .collect();
        Ok(Saida::texto(t.trim_end().to_string())
            .com_dados(json!({"colecao": col, "itens": achados, "fontes": fontes})))
    }
}

/// Quantos caracteres do trecho a citação mostra.
const TRECHO_FONTE: usize = 600;

/// `manual.pdf › Garantia · p. 3`.
fn onde(x: &zylos_rag::Achado) -> String {
    let mut s = x.documento.clone();
    if !x.secao.is_empty() {
        s.push_str(&format!(" › {}", x.secao));
    }
    if let Some(p) = x.pagina {
        s.push_str(&format!(" · p. {p}"));
    }
    s
}

fn curto(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        return t.to_string();
    }
    let mut s: String = t.chars().take(max).collect();
    s.push('…');
    s
}

pub fn ferramentas(indice: Arc<Indice>) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Importar {
            perfil: Perfil::novo(
                "documentos.importar",
                "Indexa um arquivo ou uma pasta do espaço de trabalho (Markdown, texto, HTML, DOCX, PDF) para buscar depois com documentos.buscar.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Arquivo ou pasta, relativo ao espaço de trabalho"},
                        "colecao": {"type": "string", "maxLength": 100}
                    },
                    "required": ["caminho"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(std::time::Duration::from_secs(600)),
            indice: indice.clone(),
        }),
        Arc::new(Buscar {
            perfil: Perfil::novo(
                "documentos.buscar",
                "Busca nos documentos indexados (por palavras e por significado) e devolve os trechos mais relevantes, com o documento e a seção de cada um.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "minLength": 1, "maxLength": 1000},
                        "colecao": {"type": "string", "maxLength": 100},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 20}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
            indice,
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn importa_pasta_e_busca() {
        let d = tempfile::tempdir().unwrap();
        let w = d.path().join("w");
        std::fs::create_dir_all(w.join("manual")).unwrap();
        std::fs::write(
            w.join("manual/ferias.md"),
            "# Férias\n\nCada pessoa tem 30 dias de férias por ano.",
        )
        .unwrap();
        std::fs::write(
            w.join("manual/reembolso.html"),
            "<h1>Reembolso</h1><p>Despesas de viagem são reembolsadas em até 10 dias.</p>",
        )
        .unwrap();
        std::fs::write(w.join("manual/foto.png"), [0u8, 1, 2]).unwrap();
        let ind = Arc::new(Indice::em_memoria(Arc::new(zylos_rag::Hash::default())).unwrap());
        let fs = ferramentas(ind);
        let ctx = Contexto {
            pasta_trabalho: Some(w.clone()),
            ..Default::default()
        };
        let s = fs[0]
            .executar(json!({"caminho": "manual"}), &ctx)
            .await
            .unwrap();
        assert_eq!(
            s.dados.as_ref().unwrap()["documentos"]
                .as_array()
                .unwrap()
                .len(),
            2,
            "{s:?}"
        );
        let s = fs[1]
            .executar(
                json!({"consulta": "quantos dias de férias", "limite": 1}),
                &ctx,
            )
            .await
            .unwrap();
        let itens = s.dados.as_ref().unwrap()["itens"]
            .as_array()
            .unwrap()
            .clone();
        assert_eq!(itens[0]["documento"], "manual/ferias.md");
        // A fonte para o chat citar: documento, seção e o trecho.
        let fonte = &s.dados.as_ref().unwrap()["fontes"][0];
        assert_eq!(fonte["documento"], "manual/ferias.md");
        assert_eq!(fonte["secao"], "Férias");
        assert!(fonte["trecho"].as_str().unwrap().contains("30 dias"));
        assert!(fs[0]
            .executar(json!({"caminho": "../fora"}), &ctx)
            .await
            .is_err());
    }
}
