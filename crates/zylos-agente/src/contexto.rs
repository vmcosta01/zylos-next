//! `/contexto` e `/compactar` (F37.6): quanto da janela cada parte ocupa, compactação pedida
//! (com foco) e compactação ociosa.
//!
//! A conta é a mesma estimativa do laço ([`crate::tokens_estimados`]: caracteres / 4), para o
//! relatório bater com o que dispara a compactação automática.

use serde::Serialize;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, Parte};

use crate::Execucao;

/// Quantos resultados grandes o relatório lista.
const MAIORES: usize = 5;
/// Foco da compactação: mais que isso é cortado.
pub const MAX_FOCO: usize = 500;
/// Sem chamada ao modelo há mais que isso (minutos), o cache de prompt já expirou: compactar
/// agora não perde nada (padrão; `ZYLOS_COMPACTAR_OCIOSO_MIN`, `0` desliga).
pub const OCIOSO_MIN_PADRAO: u64 = 5;

/// Uma parte da janela de contexto.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Parcela {
    pub tokens: usize,
    pub itens: usize,
}

/// Um resultado de ferramenta grande, para saber o que pesa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResultadoGrande {
    pub id_chamada: String,
    pub tokens: usize,
}

/// O relatório do `/contexto`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RelatorioContexto {
    pub sistema: Parcela,
    pub ferramentas: Parcela,
    pub pessoa: Parcela,
    pub agente: Parcela,
    pub resultados: Parcela,
    pub raciocinio: Parcela,
    pub total: usize,
    /// `max_tokens_contexto` da execução (0 = sem limite).
    pub limite: usize,
    /// `total / limite` em %, quando há limite.
    pub percentual: Option<f64>,
    /// A partir daqui (% do limite) o laço poda; a partir de `compacta_em`, compacta.
    pub poda_em: u8,
    pub compacta_em: u8,
    pub maiores: Vec<ResultadoGrande>,
}

fn tokens(c: usize) -> usize {
    c / 4
}

/// Monta o relatório de uma execução. `definicoes` = ferramentas mandadas ao modelo (vazio
/// quando a execução não tem mais agente, restaurada sem o bot).
pub fn relatorio(e: &Execucao, definicoes: &[DefinicaoFerramenta]) -> RelatorioContexto {
    let mut r = RelatorioContexto {
        sistema: Parcela {
            tokens: tokens(e.sistema.len()),
            itens: 1,
        },
        ferramentas: Parcela {
            tokens: tokens(
                definicoes
                    .iter()
                    .map(|d| d.nome.len() + d.descricao.len() + d.esquema.to_string().len())
                    .sum(),
            ),
            itens: definicoes.len(),
        },
        limite: e.limites.max_tokens_contexto as usize,
        poda_em: 50,
        compacta_em: 80,
        ..Default::default()
    };
    let mut grandes: Vec<ResultadoGrande> = Vec::new();
    for m in crate::recomeco::historico(e).iter() {
        match m {
            Mensagem::Usuario { partes } => somar(&mut r.pessoa, partes, &mut r.raciocinio),
            Mensagem::Assistente { partes, chamadas } => {
                somar(&mut r.agente, partes, &mut r.raciocinio);
                r.agente.tokens += tokens(
                    chamadas
                        .iter()
                        .map(|c| c.nome.len() + c.argumentos.to_string().len())
                        .sum(),
                );
            }
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } => {
                let antes = r.resultados.tokens;
                somar(&mut r.resultados, partes, &mut r.raciocinio);
                grandes.push(ResultadoGrande {
                    id_chamada: id_chamada.clone(),
                    tokens: r.resultados.tokens - antes,
                });
            }
        }
    }
    grandes.sort_by_key(|g| std::cmp::Reverse(g.tokens));
    grandes.truncate(MAIORES);
    r.maiores = grandes;
    r.total = r.sistema.tokens
        + r.ferramentas.tokens
        + r.pessoa.tokens
        + r.agente.tokens
        + r.resultados.tokens
        + r.raciocinio.tokens;
    r.percentual =
        (r.limite > 0).then(|| (r.total as f64 * 1000.0 / r.limite as f64).round() / 10.0);
    r
}

fn somar(alvo: &mut Parcela, partes: &[Parte], raciocinio: &mut Parcela) {
    alvo.itens += 1;
    for p in partes {
        match p {
            Parte::Texto { texto } => alvo.tokens += tokens(texto.len()),
            Parte::Imagem { .. } => alvo.tokens += tokens(4_000),
            Parte::Raciocinio { texto, cifrado, .. } => {
                raciocinio.itens += 1;
                raciocinio.tokens += tokens(texto.len() + cifrado.as_ref().map_or(0, String::len));
            }
            Parte::Bloco { bruto } => alvo.tokens += tokens(bruto.to_string().len()),
        }
    }
}

/// Texto curto do relatório, para o chat e a CLI.
pub fn em_texto(r: &RelatorioContexto) -> String {
    let linha =
        |nome: &str, p: &Parcela| format!("- {nome}: ~{} tokens ({} itens)", p.tokens, p.itens);
    let mut s = match r.percentual {
        Some(pc) => format!("Contexto: ~{} de {} tokens ({pc}%).", r.total, r.limite),
        None => format!("Contexto: ~{} tokens (sem limite).", r.total),
    };
    for (nome, p) in [
        ("instruções do sistema", &r.sistema),
        ("ferramentas", &r.ferramentas),
        ("mensagens da pessoa", &r.pessoa),
        ("respostas do agente", &r.agente),
        ("resultados de ferramentas", &r.resultados),
        ("raciocínio", &r.raciocinio),
    ] {
        s.push('\n');
        s.push_str(&linha(nome, p));
    }
    if let Some(g) = r.maiores.first() {
        s.push_str(&format!(
            "\nMaior resultado: {} (~{} tokens).",
            g.id_chamada, g.tokens
        ));
    }
    if r.limite > 0 {
        s.push_str(&format!(
            "\nO zylos poda resultados velhos a partir de {}% e compacta a partir de {}%. Para compactar agora: /compactar [o que manter].",
            r.poda_em, r.compacta_em
        ));
    }
    s
}

/// Foco limpo: sem espaços nas pontas, até [`MAX_FOCO`] caracteres; vazio = `None`.
pub fn foco_limpo(foco: Option<&str>) -> Option<String> {
    let f = foco?.trim();
    (!f.is_empty()).then(|| f.chars().take(MAX_FOCO).collect())
}

/// Minutos sem chamar o modelo a partir dos quais a compactação ociosa vale. `None` = desligada.
pub fn ocioso_minutos(ler: &dyn Fn(&str) -> Option<String>) -> Option<u64> {
    let n = match ler("ZYLOS_COMPACTAR_OCIOSO_MIN") {
        None => OCIOSO_MIN_PADRAO,
        Some(v) => v.trim().parse().unwrap_or(OCIOSO_MIN_PADRAO),
    };
    (n > 0).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PedidoExecucao;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn execucao() -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "t".into(),
            sistema: String::new(),
            tarefa: "x".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.sistema = "s".repeat(400);
        e.limites.max_tokens_contexto = 1_000;
        e.mensagens = vec![
            Mensagem::usuario("p".repeat(40)),
            Mensagem::Assistente {
                partes: vec![Parte::texto("a".repeat(40))],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "web.ler".into(),
                    argumentos: json!({}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("r".repeat(800))],
                erro: false,
            },
        ];
        e
    }

    #[test]
    fn relatorio_soma_as_partes_e_bate_com_a_estimativa_do_laco() {
        let e = execucao();
        let r = relatorio(&e, &[]);
        assert_eq!(r.sistema.tokens, 100);
        assert_eq!(r.pessoa.tokens, 10);
        assert_eq!(r.resultados.tokens, 200);
        assert_eq!(r.maiores[0].id_chamada, "c1");
        assert_eq!(r.limite, 1_000);
        // Sem ferramentas, o total é a mesma conta do laço (arredondada por parte).
        let laco = crate::tokens_estimados(&e);
        assert!(r.total.abs_diff(laco) <= 3, "{} vs {laco}", r.total);
        assert!(r.percentual.unwrap() > 30.0);
    }

    #[test]
    fn ferramentas_entram_na_conta() {
        let e = execucao();
        let d = DefinicaoFerramenta {
            nome: "web.ler".into(),
            descricao: "d".repeat(400),
            esquema: json!({"type": "object"}),
        };
        let r = relatorio(&e, &[d]);
        assert_eq!(r.ferramentas.itens, 1);
        assert!(r.ferramentas.tokens >= 100);
    }

    #[test]
    fn texto_fala_do_limite_e_do_comando() {
        let t = em_texto(&relatorio(&execucao(), &[]));
        assert!(t.contains("tokens ("), "{t}");
        assert!(t.contains("/compactar"));
        assert!(t.contains("c1"));
    }

    #[test]
    fn foco_e_ocioso() {
        assert_eq!(foco_limpo(Some("  ")), None);
        assert_eq!(foco_limpo(Some(&"x".repeat(900))).unwrap().len(), MAX_FOCO);
        assert_eq!(ocioso_minutos(&|_| None), Some(5));
        assert_eq!(ocioso_minutos(&|_| Some("0".into())), None);
        assert_eq!(ocioso_minutos(&|_| Some("12".into())), Some(12));
    }
}
