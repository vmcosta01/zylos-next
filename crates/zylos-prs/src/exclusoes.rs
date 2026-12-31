//! Filtro fixo de achados de revisão que quase sempre são alarme falso (F78.8). O descartado
//! não some: volta à parte, com o motivo, para a pessoa ver.
//!
//! Ideia de anthropics/claude-code-security-review (MIT, regras de exclusão), escrita do zero.

use crate::achados::{self, Achado, Gravidade};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoExclusao {
    SoDocumentacao,
    MemoriaEmRustSeguro,
    LimiteDeTaxaGenerico,
    EsgotamentoGenerico,
    SoCodigoDeTeste,
    /// O revisor leu o arquivo inteiro e desmentiu ([`crate::releitura`]).
    Releitura,
    /// 54.7: arquivo ou linha que não existe.
    AncoraFalsa,
    /// 54.7: a citação não está no código.
    CitacaoInexistente,
    /// 54.7: maior sem prova que o próprio revisor marcou como palpite ou estilo.
    TipoSemProva,
    /// F50.5: acima da gravidade que a lente do revisor pode dar.
    TetoDaLente,
}

impl MotivoExclusao {
    pub fn texto(self) -> &'static str {
        match self {
            MotivoExclusao::SoDocumentacao => "é documento, não código que roda",
            MotivoExclusao::MemoriaEmRustSeguro => "o Rust sem `unsafe` já impede isso",
            MotivoExclusao::LimiteDeTaxaGenerico => "pede limite de taxa sem dizer o risco",
            MotivoExclusao::EsgotamentoGenerico => "esgotamento em tese, sem prova",
            MotivoExclusao::SoCodigoDeTeste => "entrada hostil em código de teste",
            MotivoExclusao::Releitura => "o arquivo inteiro desmente",
            MotivoExclusao::AncoraFalsa => "o arquivo ou a linha não existe",
            MotivoExclusao::CitacaoInexistente => "o trecho citado não está no código",
            MotivoExclusao::TipoSemProva => "sem prova, e o revisor marcou como palpite ou estilo",
            MotivoExclusao::TetoDaLente => "a lente deste revisor não deixa ir além",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Excluido {
    pub achado: Achado,
    pub motivo: MotivoExclusao,
    /// O porquê dito pelo revisor na releitura; "" no filtro fixo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub explicacao: String,
}

impl Excluido {
    /// Linha para a pessoa ver o que saiu e por quê.
    pub fn resumo(&self) -> String {
        let verbo = match self.motivo {
            MotivoExclusao::TipoSemProva | MotivoExclusao::TetoDaLente => "rebaixado",
            _ => "descartado",
        };
        let mut s = format!("{verbo} ({})", self.motivo.texto());
        if !self.explicacao.is_empty() {
            s.push_str(&format!(" [{}]", self.explicacao));
        }
        format!("{s}: {}", achados::resumo(&self.achado))
    }
}

/// Regex fixa, compilada uma vez, contra o texto em minúsculas.
macro_rules! casa {
    ($texto:expr, $re:literal) => {{
        static RE: OnceLock<Regex> = OnceLock::new();
        RE.get_or_init(|| Regex::new($re).expect("regex fixa"))
            .is_match($texto)
    }};
}

const FIM_DE_TESTE: [&str; 2] = ["_test.rs", "_tests.rs"];
const PASTA_DE_TESTE: [&str; 3] = ["tests", "benches", "examples"];

fn de_teste(arquivo: &str) -> bool {
    FIM_DE_TESTE.iter().any(|f| arquivo.ends_with(f))
        || arquivo.split('/').any(|p| PASTA_DE_TESTE.contains(&p))
}

fn de_documento(arquivo: &str) -> bool {
    [".md", ".txt", ".rst"].iter().any(|f| arquivo.ends_with(f))
}

fn so_documentacao(arquivo: &str, texto: &str) -> bool {
    de_documento(arquivo)
        && casa!(
            texto,
            r"inje[çc][ãa]o|estouro|condi[çc][ãa]o de corrida|vazamento de mem[óo]ria|\bxss\b|\bssrf\b"
        )
        && !casa!(
            texto,
            r"segredo|senha|chave|token|credencia|contradi|diverge|diferente do c[óo]digo"
        )
}

fn memoria_em_rust_seguro(arquivo: &str, texto: &str, evidencia: &str) -> bool {
    arquivo.ends_with(".rs")
        && !evidencia.trim().is_empty()
        && casa!(
            texto,
            r"estouro de buffer|buffer overflow|uso ap[óo]s libera[çc][ãa]o|use.after.free|double free|ponteiro solto"
        )
        && !casa!(evidencia, r#"unsafe|extern "c"|\*mut|\*const|from_raw"#)
}

fn limite_de_taxa_generico(texto: &str) -> bool {
    casa!(
        texto,
        r"rate.limit|limite de taxa|limitar requisi[çc][õo]es"
    ) && !casa!(
        texto,
        r"dinheiro|gasto|custo|cobran[çc]a|senha|login|for[çc]a bruta|brute"
    )
}

fn esgotamento_generico(texto: &str, evidencia: &str) -> bool {
    evidencia.trim().is_empty()
        && casa!(
            texto,
            r"nega[çc][ãa]o de servi[çc]o|esgota(r|mento)|denial of service"
        )
        && casa!(texto, r"\bpode(ria|m|riam)?\b|em teoria|em tese")
}

fn entrada_hostil_em_teste(arquivo: &str, texto: &str) -> bool {
    de_teste(arquivo)
        && casa!(
            texto,
            r"inje[çc][ãa]o|\bssrf\b|path traversal|caminho n[ãa]o validado"
        )
        && !casa!(
            texto,
            r"teste (errado|fr[áa]gil|apagado|enfraquecido|n[ãa]o (prova|testa|cobre))|asser[çt]"
        )
}

/// Por que este achado sai do caminho; `None` = fica.
pub fn motivo(a: &Achado) -> Option<MotivoExclusao> {
    let arquivo = a.arquivo.as_deref().unwrap_or_default();
    let texto = a.texto.to_lowercase();
    let evidencia = a.evidencia.to_lowercase();
    if so_documentacao(arquivo, &texto) {
        return Some(MotivoExclusao::SoDocumentacao);
    }
    if memoria_em_rust_seguro(arquivo, &texto, &evidencia) {
        return Some(MotivoExclusao::MemoriaEmRustSeguro);
    }
    // Um bloqueador só cai pelos dois motivos acima, que não dependem de opinião.
    if a.gravidade == Gravidade::Bloqueador {
        return None;
    }
    if limite_de_taxa_generico(&texto) {
        return Some(MotivoExclusao::LimiteDeTaxaGenerico);
    }
    if esgotamento_generico(&texto, &evidencia) {
        return Some(MotivoExclusao::EsgotamentoGenerico);
    }
    entrada_hostil_em_teste(arquivo, &texto).then_some(MotivoExclusao::SoCodigoDeTeste)
}

pub fn separar(achados: Vec<Achado>) -> (Vec<Achado>, Vec<Excluido>) {
    let mut mantidos = Vec::new();
    let mut excluidos = Vec::new();
    for a in achados {
        match motivo(&a) {
            Some(m) => excluidos.push(Excluido {
                achado: a,
                motivo: m,
                explicacao: String::new(),
            }),
            None => mantidos.push(a),
        }
    }
    (mantidos, excluidos)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achado(
        arquivo: Option<&str>,
        linha: Option<u32>,
        texto: &str,
        evidencia: &str,
        gravidade: Gravidade,
    ) -> Achado {
        Achado {
            gravidade,
            arquivo: arquivo.map(|s| s.to_string()),
            linha,
            evidencia: evidencia.to_string(),
            texto: texto.to_string(),
            fontes: Vec::new(),
            rebaixado: false,
            recusa: None,
        }
    }

    #[test]
    fn documentacao_exclui() {
        let a = achado(
            Some("docs/guia.md"),
            Some(10),
            "possível injeção de SQL",
            "",
            Gravidade::Maior,
        );
        assert_eq!(motivo(&a), Some(MotivoExclusao::SoDocumentacao));
    }

    #[test]
    fn documentacao_chave_fica() {
        let a = achado(
            Some("docs/guia.md"),
            Some(10),
            "chave exposta no documento",
            "",
            Gravidade::Maior,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn memoria_segura_exclui() {
        let a = achado(
            Some("src/lib.rs"),
            Some(5),
            "estouro de buffer",
            "let x = vec![1];",
            Gravidade::Maior,
        );
        assert_eq!(motivo(&a), Some(MotivoExclusao::MemoriaEmRustSeguro));
    }

    #[test]
    fn memoria_com_unsafe_fica() {
        let a = achado(
            Some("src/lib.rs"),
            Some(5),
            "estouro de buffer",
            "unsafe { *p }",
            Gravidade::Maior,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn limite_taxa_exclui() {
        let a = achado(
            Some("src/api.rs"),
            Some(1),
            "rate limit genérico",
            "",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), Some(MotivoExclusao::LimiteDeTaxaGenerico));
    }

    #[test]
    fn limite_taxa_login_fica() {
        let a = achado(
            Some("src/api.rs"),
            Some(1),
            "rate limit no login",
            "",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn esgotamento_exclui() {
        let a = achado(
            Some("src/api.rs"),
            Some(1),
            "pode haver esgotamento de memória",
            "",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), Some(MotivoExclusao::EsgotamentoGenerico));
    }

    #[test]
    fn esgotamento_com_evidencia_fica() {
        let a = achado(
            Some("src/api.rs"),
            Some(1),
            "pode haver esgotamento de memória",
            "alocação sem limite",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn teste_hostil_exclui() {
        let a = achado(
            Some("tests/integracao.rs"),
            Some(1),
            "injeção em teste",
            "",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), Some(MotivoExclusao::SoCodigoDeTeste));
    }

    #[test]
    fn teste_enfraquecido_fica() {
        let a = achado(
            Some("tests/integracao.rs"),
            Some(1),
            "teste enfraquecido: a injeção deixou de ser conferida",
            "",
            Gravidade::Detalhe,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn bloqueador_teste_fica() {
        let a = achado(
            Some("tests/integracao.rs"),
            Some(1),
            "injeção",
            "",
            Gravidade::Bloqueador,
        );
        assert_eq!(motivo(&a), None);
    }

    #[test]
    fn separar_preserva_ordem() {
        let a1 = achado(
            Some("docs/guia.md"),
            Some(1),
            "injeção",
            "",
            Gravidade::Maior,
        );
        let a2 = achado(
            Some("src/api.rs"),
            Some(2),
            "o unwrap derruba o servidor",
            "",
            Gravidade::Detalhe,
        );
        let (mantidos, excluidos) = separar(vec![a1, a2]);
        assert_eq!(mantidos.len(), 1);
        assert_eq!(excluidos.len(), 1);
        assert_eq!(excluidos[0].motivo, MotivoExclusao::SoDocumentacao);
    }

    #[test]
    fn o_descartado_continua_visivel() {
        let a = achado(Some("docs/a.md"), Some(3), "injeção", "", Gravidade::Maior);
        let (_, excluidos) = separar(vec![a]);
        let linha = excluidos[0].resumo();
        assert!(linha.contains("é documento"), "{linha}");
        assert!(linha.contains("docs/a.md:3 — injeção"), "{linha}");
    }
}
