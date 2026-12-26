//! `codigo.simbolo` (F39.47): onde um símbolo é definido, quem o usa e quais testes o cobrem.

use std::collections::BTreeMap;
use std::path::Path;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_grafo_codigo::simbolo::{responder, Resposta};
use zylos_grafo_codigo::GrafoCodigo;

use crate::grafo::{confianca, montar};
use crate::programador::pasta_arg;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// A ferramenta `codigo.simbolo`: definição, quem usa e quais testes cobrem, numa chamada.
pub struct Simbolo {
    perfil: Perfil,
}

impl Default for Simbolo {
    fn default() -> Self {
        Simbolo {
            perfil: Perfil::novo(
                "codigo.simbolo",
                "Onde um símbolo é definido e o que quebra se ele mudar, numa chamada só: definição, quem usa e quais testes cobrem.",
                json!({
                    "type": "object",
                    "properties": {
                        "simbolo": {"type": "string", "minLength": 1, "maxLength": 200},
                        "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
                        "profundidade": {"type": "integer", "minimum": 1, "maximum": 5, "description": "Profundidade do raio de impacto. Padrão: 2."},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 300, "description": "Usos mostrados. Padrão: 40."}
                    },
                    "required": ["simbolo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Simbolo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (_raiz, pasta) = pasta_arg(&a, ctx)?;
        let nome = a
            .get("simbolo")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta 'simbolo'".into()))?
            .to_string();
        let profundidade = a
            .get("profundidade")
            .and_then(Value::as_u64)
            .map(|v| v.clamp(1, 5) as usize)
            .unwrap_or(2);
        let limite = a
            .get("limite")
            .and_then(Value::as_u64)
            .map(|v| v.clamp(1, 300) as usize)
            .unwrap_or(40);
        let g = montar(&pasta).await?;
        let resposta = responder(&g, &nome, 10, profundidade, limite);
        let texto = texto_da_resposta(&g, &resposta, &pasta, &nome);
        Ok(Saida::texto(texto).com_dados(json!({"resposta": resposta})))
    }
}

/// Texto da saída: definição, homônimos, usos diretos e indiretos, testes e total.
fn texto_da_resposta(g: &GrafoCodigo, r: &Resposta, pasta: &Path, nome: &str) -> String {
    let Some((primeira, outras)) = r.definicoes.split_first() else {
        return format!(
            "Nenhum símbolo chamado {nome} no código lido ({} arquivos).",
            g.arquivos_lidos
        );
    };
    let mut t = format!(
        "{} ({}:{}-{})\n",
        primeira.nome, primeira.arquivo, primeira.linha, primeira.linha_fim
    );
    for linha in assinatura(&pasta.join(&primeira.arquivo), primeira.linha) {
        t.push_str(&format!("  {linha}\n"));
    }
    let homonimos = outras.iter().take(5);
    secao(
        &mut t,
        "Outros com o mesmo nome",
        homonimos.map(|d| format!("{} ({}:{})", d.nome, d.arquivo, d.linha)),
    );
    let Some(raio) = &r.raio else {
        return t;
    };
    let (diretos, indiretos): (Vec<_>, Vec<_>) = raio.sites.iter().partition(|s| s.distancia == 1);
    secao(
        &mut t,
        "Usos diretos",
        diretos.iter().map(|s| {
            let certeza = confianca(&s.confianca);
            format!(
                "{}:{}  {}  ({certeza})  {}",
                s.arquivo, s.linha, s.simbolo, s.trecho
            )
        }),
    );
    let mut por_arquivo: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &indiretos {
        *por_arquivo.entry(&s.arquivo).or_default() += 1;
    }
    secao(
        &mut t,
        "Usos indiretos (por arquivo)",
        por_arquivo
            .iter()
            .map(|(arquivo, n)| format!("{arquivo}: {n}")),
    );
    secao(&mut t, "Testes", r.testes.iter().cloned());
    t.push_str(&format!("\nArquivos afetados: {}\n", raio.arquivos.len()));
    if raio.truncado {
        t.push_str("Lista cortada pelo limite.\n");
    }
    t
}

/// Um título e uma linha por item; nada quando não há item.
fn secao(t: &mut String, titulo: &str, itens: impl Iterator<Item = String>) {
    for (i, item) in itens.enumerate() {
        if i == 0 {
            t.push_str(&format!("\n{titulo}:\n"));
        }
        t.push_str(&format!("  {item}\n"));
    }
}

/// Até 6 linhas a partir da definição, parando na que abre o corpo sozinha. Vazio se o arquivo
/// não puder ser lido.
fn assinatura(caminho: &Path, linha: usize) -> Vec<String> {
    let texto = std::fs::read_to_string(caminho).unwrap_or_default();
    texto
        .lines()
        .skip(linha.saturating_sub(1))
        .take(6)
        .take_while(|l| !l.trim_start().starts_with('{'))
        .map(|l| l.trim_end().to_string())
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Parte;

    fn lido(s: &Saida) -> &str {
        match s.partes.as_slice() {
            [Parte::Texto { texto }] => texto,
            outro => panic!("{outro:?}"),
        }
    }

    fn ctx(d: &Path) -> Contexto {
        Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(d.to_path_buf()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn uma_chamada_traz_definicao_uso_e_teste() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("lib.rs"), "pub fn alvo() {}\n").unwrap();
        std::fs::write(
            d.path().join("main.rs"),
            "fn chamador() { alvo(); }\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn testa() { alvo(); }\n}\n",
        )
        .unwrap();
        let s = Simbolo::default()
            .executar(json!({"simbolo": "alvo"}), &ctx(d.path()))
            .await
            .unwrap();
        let texto = lido(&s);
        assert!(texto.contains("alvo (lib.rs:1-1)"), "{texto}");
        assert!(texto.contains("chamador"), "{texto}");
        let testes = texto.split("Testes:").nth(1).unwrap();
        assert!(testes.contains("main.rs:5: testa"), "{texto}");
    }

    #[tokio::test]
    async fn simbolo_inexistente_nao_inventa() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("lib.rs"), "pub fn alvo() {}\n").unwrap();
        let s = Simbolo::default()
            .executar(json!({"simbolo": "fantasma"}), &ctx(d.path()))
            .await
            .unwrap();
        let texto = lido(&s);
        assert!(texto.contains("Nenhum símbolo chamado fantasma"), "{texto}");
    }
}
