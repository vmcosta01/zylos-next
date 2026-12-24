//! Confere a revisão que o modelo fez antes de alguém usar (F83.4): o trecho existe no contrato, a
//! base existe na lei e a redação sugerida não usa regra vencida. O que não passa vira aviso.

use std::collections::HashSet;

use regex::Regex;
use serde::Serialize;
use zylos_juridico::normas::sem_acento;
use zylos_juridico::vencidas::procurar;
use zylos_juridico::verificar::{verificar, Acervo, Veredito};
use zylos_word::edicao::{Acao, Pedido};

use crate::revisao::{Ponto, Revisao, Tipo};

/// A revisão depois da conferência, com o que uma pessoa ainda precisa olhar.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Conferida {
    pub revisao: Revisao,
    pub avisos: Vec<String>,
    /// O começo de cada artigo citado. O artigo existir não prova que ele trata do problema.
    pub leis: Vec<String>,
}

/// Confere cada ponto e põe os de risco alto primeiro.
pub fn conferir(mut revisao: Revisao, contrato: &str, acervo: Option<&Acervo>) -> Conferida {
    let mut avisos = Vec::new();
    let mut leis = Vec::new();
    if acervo.is_none() && revisao.pontos.iter().any(|p| !p.base.trim().is_empty()) {
        avisos.push("sem acervo de leis: nenhuma base foi conferida".to_string());
    }
    for ponto in &mut revisao.pontos {
        if let Some(acervo) = acervo {
            conferir_base(ponto, acervo, &mut avisos, &mut leis);
        }
        conferir_vencidas(ponto, &mut avisos);
        conferir_trecho(ponto, contrato, &mut avisos);
        ajustar_acao(ponto);
    }
    revisao.pontos.sort_by_key(|p| p.risco);
    Conferida {
        revisao,
        avisos,
        leis,
    }
}

/// Sem lugar certo no contrato, a sugestão fica só no relatório.
fn conferir_trecho(ponto: &mut Ponto, contrato: &str, avisos: &mut Vec<String>) {
    let achados = achar(contrato, &ponto.trecho);
    if let [unico] = achados.as_slice() {
        ponto.trecho = unico.to_string();
        return;
    }
    let motivo = match achados.len() {
        0 => "não achei o trecho no contrato".to_string(),
        n => format!("o trecho aparece {n} vezes no contrato"),
    };
    avisos.push(format!(
        "cláusula {}: {motivo}; a sugestão ficou só no relatório",
        ponto.clausula
    ));
    if !ponto.sugestao.trim().is_empty() {
        let sugestao = std::mem::take(&mut ponto.sugestao);
        ponto.problema = format!("{} Redação sugerida: {sugestao}", ponto.problema);
    }
    ponto.acao = Acao::Comentar;
    ponto.trecho.clear();
}

/// Onde o trecho aparece, sem ligar para espaços repetidos nem para o tipo das aspas e do
/// travessão. Não passa de um parágrafo para outro.
fn achar<'c>(contrato: &'c str, trecho: &str) -> Vec<&'c str> {
    let palavras: Vec<String> = trecho.split_whitespace().map(padrao_da_palavra).collect();
    if palavras.is_empty() {
        return Vec::new();
    }
    let Ok(padrao) = Regex::new(&palavras.join(r"[^\S\n]+")) else {
        return Vec::new();
    };
    padrao.find_iter(contrato).map(|m| m.as_str()).collect()
}

fn padrao_da_palavra(palavra: &str) -> String {
    palavra
        .chars()
        .map(|c| match c {
            '"' | '\u{201c}' | '\u{201d}' => "[\"\u{201c}\u{201d}]".to_string(),
            '\'' | '\u{2018}' | '\u{2019}' => "['\u{2018}\u{2019}]".to_string(),
            '-' | '\u{2010}'..='\u{2015}' => "[-\u{2010}-\u{2015}]".to_string(),
            c => regex::escape(&c.to_string()),
        })
        .collect()
}

/// Só fica na base, e vai escrito no contrato em nome do advogado, o artigo que existe no acervo e
/// diz o que o modelo falou que ele diz. O resto vira aviso, com o texto da lei.
fn conferir_base(
    ponto: &mut Ponto,
    acervo: &Acervo,
    avisos: &mut Vec<String>,
    leis: &mut Vec<String>,
) {
    let mut confirmadas = Vec::new();
    let mut caiu = false;
    let itens = verificar(&ponto.base, acervo).itens;
    let tem_artigo = itens.iter().any(|i| i.citacao.artigo.is_some());
    for item in itens {
        // "Código Civil, art. 412" traz também a menção solta ao Código, que não diz nada a mais.
        if tem_artigo && item.citacao.artigo.is_none() {
            continue;
        }
        let sustenta = acervo
            .texto(&item)
            .is_some_and(|lei| diz(lei, &ponto.base_diz));
        let citado = item.citacao.texto;
        let motivo = match item.veredito {
            Veredito::Confirmada { trecho } => {
                let trecho = trecho.split_whitespace().collect::<Vec<_>>().join(" ");
                if sustenta {
                    leis.push(format!("cláusula {}, {citado}: {trecho}", ponto.clausula));
                    confirmadas.push(citado);
                    continue;
                }
                format!("a base {citado:?} parece tratar de outra coisa (a lei diz: {trecho})")
            }
            Veredito::Inexistente { motivo } => format!("a base {citado:?} não existe ({motivo})"),
            Veredito::ForaDoCorpus { motivo } | Veredito::ForaDaVigencia { motivo } => {
                format!("não confirmei a base {citado:?} ({motivo})")
            }
        };
        caiu = true;
        avisos.push(format!(
            "cláusula {}: {motivo}; ficou fora do contrato",
            ponto.clausula
        ));
    }
    if caiu {
        ponto.base = confirmadas.join("; ");
    }
    for item in verificar(&ponto.problema, acervo).itens {
        if let Veredito::Inexistente { motivo } = item.veredito {
            avisos.push(format!(
                "cláusula {}: o problema cita lei que não existe ({motivo})",
                ponto.clausula
            ));
        }
    }
}

/// Pelo menos três palavras de peso, e metade das ditas, estão no artigo.
fn diz(lei: &str, dito: &str) -> bool {
    let (lei, dito) = (radicais(lei), radicais(dito));
    let achadas = dito.intersection(&lei).count();
    achadas >= 3 && achadas * 2 >= dito.len()
}

/// O começo das palavras de quatro letras ou mais, sem acento: "devolução" e "devolver" contam
/// como a mesma.
fn radicais(texto: &str) -> HashSet<String> {
    sem_acento(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 4)
        .map(|p| p.chars().take(5).collect())
        .collect()
}

fn conferir_vencidas(ponto: &Ponto, avisos: &mut Vec<String>) {
    let texto = format!("{}\n{}\n{}", ponto.base, ponto.sugestao, ponto.alternativa);
    for vencida in procurar(&texto, None) {
        avisos.push(format!(
            "cláusula {}: a sugestão usa regra vencida: {}. Hoje: {} ({})",
            ponto.clausula, vencida.trecho, vencida.hoje, vencida.fonte
        ));
    }
}

/// A ação que cabe com o que o modelo escreveu.
fn ajustar_acao(ponto: &mut Ponto) {
    let sem_texto = ponto.sugestao.trim().is_empty();
    match ponto.acao {
        Acao::Trocar if sem_texto || ponto.sugestao.trim() == ponto.trecho.trim() => {
            ponto.acao = Acao::Comentar
        }
        Acao::Incluir if sem_texto => ponto.acao = Acao::Comentar,
        Acao::Excluir => ponto.sugestao.clear(),
        _ => {}
    }
    if ponto.alternativa.trim() == ponto.sugestao.trim() {
        ponto.alternativa.clear();
    }
}

/// As mudanças para marcar no Word. Dois pontos no mesmo trecho: só o primeiro muda o texto, o
/// segundo comenta. A cláusula válida fica só no relatório.
pub fn pedidos(revisao: &Revisao) -> Vec<Pedido> {
    let mut vistos = HashSet::new();
    revisao
        .pontos
        .iter()
        .filter(|p| p.tipo != Tipo::Negociar && !p.trecho.is_empty())
        .map(|p| {
            let acao = if vistos.insert(p.trecho.as_str()) {
                p.acao
            } else {
                Acao::Comentar
            };
            Pedido {
                acao,
                trecho: p.trecho.clone(),
                texto: p.sugestao.clone(),
                comentario: comentario(p),
                numerar: acao == Acao::Incluir,
            }
        })
        .collect()
}

fn comentario(ponto: &Ponto) -> String {
    let mut texto = format!("Risco {}: {}", ponto.risco.nome(), ponto.problema);
    for (rotulo, parte) in [("Base", &ponto.base), ("Segunda opção", &ponto.alternativa)] {
        if !parte.trim().is_empty() {
            texto.push_str(&format!(" {rotulo}: {parte}"));
        }
    }
    texto
}

const NEGOCIAVEIS: &str = "Cláusulas válidas que dá para negociar (não foram marcadas no Word)";

fn escrever_ponto(saida: &mut String, ponto: &Ponto) {
    saida.push_str(&format!("{}\n", ponto.problema));
    for (rotulo, texto) in [
        ("Hoje diz", &ponto.trecho),
        ("Sugestão", &ponto.sugestao),
        ("Segunda opção", &ponto.alternativa),
        ("Base", &ponto.base),
    ] {
        if !texto.trim().is_empty() {
            saida.push_str(&format!("- {rotulo}: {texto}\n"));
        }
    }
}

/// O relatório para uma pessoa ler, em Markdown.
pub fn relatorio(c: &Conferida) -> String {
    let mut saida = String::new();
    saida.push_str(&format!("**Lado:** {}\n", c.revisao.lado));
    if !c.revisao.premissa.is_empty() {
        saida.push_str(&format!("**Premissa:** {}\n", c.revisao.premissa));
    }
    if !c.revisao.resumo.is_empty() {
        saida.push_str(&format!("{}\n", c.revisao.resumo));
    }
    let (negociaveis, problemas): (Vec<&Ponto>, Vec<&Ponto>) = c
        .revisao
        .pontos
        .iter()
        .partition(|p| p.tipo == Tipo::Negociar);
    for (indice, ponto) in problemas.into_iter().enumerate() {
        saida.push_str(&format!(
            "\n### {}. Cláusula {}: risco {}\n",
            indice + 1,
            ponto.clausula,
            ponto.risco.nome()
        ));
        escrever_ponto(&mut saida, ponto);
    }
    if !negociaveis.is_empty() {
        saida.push_str(&format!("\n## {NEGOCIAVEIS}\n"));
        for ponto in negociaveis {
            saida.push_str(&format!("\n### Cláusula {}\n", ponto.clausula));
            escrever_ponto(&mut saida, ponto);
        }
    }
    for (titulo, itens) in [
        ("Conferir", &c.avisos),
        (
            "O que diz a lei citada (veja se trata do problema)",
            &c.leis,
        ),
    ] {
        if !itens.is_empty() {
            saida.push_str(&format!("\n**{titulo}:**\n- {}\n", itens.join("\n- ")));
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::revisao::Risco;

    const CONTRATO: &str = "A multa é de \u{201c}vinte  por cento\u{201d} do preço \u{2013} e só.\nO prazo é de dez anos.\nO foro é Vitória. O foro muda.";

    fn ponto(trecho: &str, risco: Risco, acao: Acao, sugestao: &str) -> Ponto {
        Ponto {
            clausula: "1".into(),
            trecho: trecho.into(),
            tipo: Tipo::Ilegal,
            risco,
            problema: "pesa.".into(),
            base: String::new(),
            base_diz: String::new(),
            acao,
            sugestao: sugestao.into(),
            alternativa: String::new(),
        }
    }

    fn conferida(pontos: Vec<Ponto>, acervo: Option<&Acervo>) -> Conferida {
        let revisao = Revisao {
            lado: "a contratada".into(),
            pontos,
            ..Revisao::default()
        };
        conferir(revisao, CONTRATO, acervo)
    }

    #[test]
    fn o_trecho_volta_como_esta_no_contrato() {
        let c = conferida(
            vec![
                ponto("dez anos", Risco::Baixo, Acao::Trocar, "um ano"),
                ponto(
                    "de \"vinte por cento\" do preço - e só",
                    Risco::Alto,
                    Acao::Trocar,
                    "de 2% do",
                ),
            ],
            None,
        );
        let trechos: Vec<_> = c.revisao.pontos.iter().map(|p| p.trecho.as_str()).collect();
        assert_eq!(
            trechos,
            [
                "de \u{201c}vinte  por cento\u{201d} do preço \u{2013} e só",
                "dez anos"
            ]
        );
        assert_eq!(c.avisos, [] as [&str; 0]);
    }

    #[test]
    fn sem_lugar_certo_a_sugestao_nao_vai_para_o_word() {
        let c = conferida(
            vec![
                ponto("cláusula inventada", Risco::Alto, Acao::Trocar, "outra"),
                ponto("O foro", Risco::Alto, Acao::Trocar, "O tribunal"),
                ponto("preço. O prazo", Risco::Alto, Acao::Trocar, "x"),
            ],
            None,
        );
        assert!(pedidos(&c.revisao).is_empty());
        assert_eq!(c.avisos.len(), 3);
        assert!(c.avisos[1].contains("aparece 2 vezes"), "{}", c.avisos[1]);
        assert!(relatorio(&c).contains("Redação sugerida: outra"));
    }

    #[test]
    fn so_fica_a_base_que_existe_e_diz_isso() {
        let artigos: Vec<(String, String)> = (1..=2_046)
            .map(|n| {
                (
                    n.to_string(),
                    format!("Artigo {n}: a prestação de serviço não passa de quatro anos."),
                )
            })
            .collect();
        let artigos = artigos
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        let acervo = Acervo::de_memoria(vec![("codigo-civil", artigos)]);
        let mut certo = ponto("dez anos", Risco::Alto, Acao::Trocar, "quatro anos");
        certo.base = "Código Civil, art. 598".into();
        certo.base_diz = "não se pode convencionar serviços por mais de quatro anos".into();
        let mut outro_assunto = ponto("vinte por cento", Risco::Medio, Acao::Trocar, "2%");
        outro_assunto.base = "art. 412 do Código Civil".into();
        outro_assunto.base_diz = "a multa não pode exceder a obrigação principal".into();
        let mut errado = ponto("foro é", Risco::Baixo, Acao::Trocar, "tribunal é");
        errado.base = "art. 9.999 do Código Civil".into();
        let c = conferida(vec![certo, outro_assunto, errado], Some(&acervo));
        let bases: Vec<_> = c.revisao.pontos.iter().map(|p| p.base.as_str()).collect();
        assert_eq!(bases, ["Código Civil, art. 598", "", ""], "{:?}", c.avisos);
        assert_eq!(c.leis.len(), 1, "{:?}", c.leis);
        assert!(
            c.leis[0].starts_with("cláusula 1, Código Civil, art. 598: "),
            "{:?}",
            c.leis
        );
        for motivo in ["tratar de outra coisa", "não existe"] {
            assert!(
                c.avisos.iter().any(|a| a.contains(motivo)),
                "{motivo}: {:?}",
                c.avisos
            );
        }
    }

    #[test]
    fn regra_vencida_na_sugestao_vira_aviso() {
        let c = conferida(
            vec![ponto(
                "dez anos",
                Risco::Alto,
                Acao::Trocar,
                "Mudar o contrato social da limitada exige três quartos do capital social",
            )],
            None,
        );
        assert!(
            c.avisos.iter().any(|a| a.contains("regra vencida")),
            "{:?}",
            c.avisos
        );
    }

    #[test]
    fn clausula_valida_fica_so_no_relatorio() {
        let mut valida = ponto("vinte por cento", Risco::Alto, Acao::Trocar, "2%");
        valida.tipo = Tipo::Negociar;
        let problema = ponto("dez anos", Risco::Baixo, Acao::Trocar, "um ano");
        let c = conferida(vec![valida, problema], None);
        let trechos: Vec<_> = pedidos(&c.revisao).into_iter().map(|p| p.trecho).collect();
        assert_eq!(trechos, ["dez anos"]);
        let texto = relatorio(&c);
        let (problemas, negociaveis) = texto.split_once(NEGOCIAVEIS).unwrap();
        assert!(
            problemas.contains("### 1. Cláusula 1: risco baixo"),
            "{texto}"
        );
        assert!(negociaveis.contains("Sugestão: 2%"), "{texto}");
    }

    #[test]
    fn dois_pontos_no_mesmo_trecho_mudam_o_texto_uma_vez() {
        let c = conferida(
            vec![
                ponto("dez anos", Risco::Alto, Acao::Trocar, "um ano"),
                ponto("dez anos", Risco::Medio, Acao::Trocar, "dois anos"),
                ponto("O foro muda", Risco::Baixo, Acao::Trocar, ""),
            ],
            None,
        );
        let acoes: Vec<_> = pedidos(&c.revisao).iter().map(|p| p.acao).collect();
        assert_eq!(acoes, [Acao::Trocar, Acao::Comentar, Acao::Comentar]);
    }
}
