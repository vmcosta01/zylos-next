//! Confere a revisão que o modelo fez antes de alguém usar (F83.4): o trecho existe no contrato, a
//! base existe na lei e a redação sugerida não usa regra vencida. O que não passa vira aviso.

use std::collections::HashSet;

use regex::Regex;
use serde::Serialize;
use zylos_juridico::dispositivo::{parte_citada, texto_vigente, Parte};
use zylos_juridico::normas::{resolver_alias, sem_acento};
use zylos_juridico::vencidas::procurar;
use zylos_juridico::verificar::{verificar, verificar_so_artigos, Acervo, Item, Veredito};
use zylos_word::edicao::{Acao, Pedido};
use zylos_word::vista::Linha;

use crate::clausulas::{com_conteudo, inventadas, sem_parecer, todos};
use crate::revisao::{Ponto, Revisao, Tipo};

/// A revisão depois da conferência, com o que uma pessoa ainda precisa olhar.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Conferida {
    pub revisao: Revisao,
    pub avisos: Vec<String>,
    /// O começo de cada artigo citado. O artigo existir não prova que ele trata do problema.
    pub leis: Vec<String>,
    /// As cláusulas que o modelo não disse ter lido.
    pub sem_parecer: Vec<String>,
}

/// Confere cada ponto e põe os de risco alto primeiro.
pub fn conferir(mut revisao: Revisao, contrato: &str, acervo: Option<&Acervo>) -> Conferida {
    let mut avisos = Vec::new();
    let mut leis = Vec::new();
    if revisao.lado.trim().is_empty() {
        avisos.push("a revisão não diz de que lado foi feita".to_string());
    }
    if acervo.is_none() && revisao.pontos.iter().any(|p| !p.base.trim().is_empty()) {
        avisos.push("sem acervo de leis: nenhuma base foi conferida".to_string());
    }
    for ponto in &mut revisao.pontos {
        if let Some(acervo) = acervo {
            conferir_base(ponto, acervo, &mut avisos, &mut leis);
            if ponto.tipo == Tipo::Ilegal && ponto.base.is_empty() {
                avisos.push(format!(
                    "cláusula {}: o ponto diz que é ilegal, mas nenhuma lei foi confirmada; \
                     confira antes de usar",
                    ponto.clausula
                ));
            }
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
        sem_parecer: Vec::new(),
    }
}

/// Confere se cada cláusula do contrato ganhou parecer ou ponto, e avisa das que faltam.
pub fn conferir_cobertura(c: &mut Conferida, linhas: &[Linha]) {
    let todas = todos(linhas);
    let pareceres = c.revisao.clausulas.iter().map(|p| &p.clausula);
    let pontos = c.revisao.pontos.iter().map(|p| &p.clausula);
    let citadas = pareceres.chain(pontos).map(String::as_str);
    c.sem_parecer = sem_parecer(com_conteudo(linhas), citadas);
    if !c.sem_parecer.is_empty() {
        c.avisos.push(format!(
            "a revisão não diz que leu estas cláusulas; confira você: {}",
            c.sem_parecer.join(", ")
        ));
    }
    let inventadas = inventadas(&todas, &c.revisao.clausulas);
    if !inventadas.is_empty() {
        c.avisos.push(format!(
            "há parecer de cláusula que não existe no contrato: {}",
            inventadas.join(", ")
        ));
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

/// Só fica na base, e vai escrito no contrato em nome do advogado, a citação que existe no acervo,
/// até o parágrafo, o inciso e a alínea, e diz o que o modelo falou que ela diz. O resto vira aviso.
fn conferir_base(
    ponto: &mut Ponto,
    acervo: &Acervo,
    avisos: &mut Vec<String>,
    leis: &mut Vec<String>,
) {
    let mut confirmadas = Vec::new();
    for pedaco in ponto.base.split([';', '\n']) {
        let pedaco = com_o_nome_do_codigo(pedaco.trim());
        for (citado, resultado) in conferir_citacoes(&pedaco, &ponto.base_diz, acervo) {
            match resultado {
                Ok(lei) => {
                    leis.push(format!("cláusula {}, {citado}: {lei}", ponto.clausula));
                    confirmadas.push(citado);
                }
                Err(motivo) => avisos.push(format!(
                    "cláusula {}: {motivo}; ficou fora do contrato",
                    ponto.clausula
                )),
            }
        }
    }
    ponto.base = confirmadas.join("; ");
    for texto in [&ponto.problema, &ponto.sugestao, &ponto.alternativa] {
        for item in verificar(texto, acervo).itens {
            if let Veredito::Inexistente { motivo } = item.veredito {
                avisos.push(format!(
                    "cláusula {}: o ponto cita lei que não existe ({motivo})",
                    ponto.clausula
                ));
            }
        }
    }
}

/// "Lei 10.406/2002 (Código Civil), art. 421" vira "Código Civil, art. 421", que a conferência lê.
fn com_o_nome_do_codigo(base: &str) -> String {
    let Some((antes, resto)) = base.split_once('(') else {
        return base.to_string();
    };
    match resto.split_once(')') {
        Some((nome, depois)) if depois.trim_start().to_lowercase().starts_with(", art") => {
            let lei = if resolver_alias(nome).is_some() {
                nome
            } else {
                antes.trim_end()
            };
            format!("{lei}{depois}")
        }
        _ => base.to_string(),
    }
}

/// Cada citação do texto, com o trecho da lei ou o motivo de não servir. Uma citação de vários
/// artigos vale ou cai inteira.
fn conferir_citacoes(
    texto: &str,
    dito: &str,
    acervo: &Acervo,
) -> Vec<(String, Result<String, String>)> {
    if texto.is_empty() {
        return Vec::new();
    }
    let mut itens = verificar_so_artigos(texto, acervo).itens;
    // "Código Civil, art. 412" traz também a menção solta ao Código, que não diz nada a mais.
    if itens.iter().any(|i| i.citacao.artigo.is_some()) {
        itens.retain(|i| i.citacao.artigo.is_some());
    }
    itens.sort_by_key(|i| i.citacao.inicio);
    let grupos: Vec<&[Item]> = itens
        .chunk_by(|a, b| a.citacao.inicio == b.citacao.inicio)
        .collect();
    if grupos.is_empty() {
        let motivo = format!("não reconheci a base {texto:?}");
        return vec![(texto.to_string(), Err(motivo))];
    }
    let mut lidas = Vec::new();
    let mut inicio = 0;
    for (indice, grupo) in grupos.iter().enumerate() {
        // Cada citação vai até a próxima: o "§ 1º" de "art. 22, § 1º" fica depois do artigo.
        let fim = grupos
            .get(indice + 1)
            .map_or(texto.len(), |g| g[0].citacao.inicio);
        let citado = texto.get(inicio..fim).unwrap_or(texto);
        let pontas = [' ', ',', '.'];
        let citado = citado.trim_matches(pontas);
        let citado = citado.strip_suffix(" e").unwrap_or(citado);
        let citado = citado.trim_end_matches(pontas).to_string();
        inicio = fim;
        let trechos: Result<Vec<String>, String> = grupo
            .iter()
            .map(|item| conferir_item(item, &citado, dito, acervo))
            .collect();
        lidas.push((citado, trechos.map(|t| t.join(" | "))));
    }
    lidas
}

fn conferir_item(item: &Item, citado: &str, dito: &str, acervo: &Acervo) -> Result<String, String> {
    let confirmada = match &item.veredito {
        Veredito::Confirmada { trecho } => trecho,
        Veredito::Inexistente { motivo } => {
            return Err(format!("a base {citado:?} não existe ({motivo})"));
        }
        Veredito::ForaDoCorpus { motivo } | Veredito::ForaDaVigencia { motivo } => {
            return Err(format!("não confirmei a base {citado:?} ({motivo})"));
        }
    };
    let norma = item.citacao.norma.as_deref().unwrap_or_default();
    let artigo = acervo.texto(item);
    // Súmula não tem artigo: vale o que a conferência já trouxe.
    if artigo.is_none() && item.citacao.tipo == zylos_juridico::Tipo::Artigo {
        return Err(format!(
            "não confirmei a base {citado:?} (não achei o texto do artigo)"
        ));
    }
    let parte = artigo.map_or(Parte::Artigo, |a| parte_citada(citado, norma, a));
    let (trecho, inteiro) = match parte {
        Parte::Artigo => {
            let texto = artigo.map_or_else(|| confirmada.clone(), texto_vigente);
            (texto.clone(), texto)
        }
        Parte::Texto { citado, inteiro } => (citado, inteiro),
        Parte::NaoExiste(parte) | Parte::SemVigor(parte) => {
            return Err(format!(
                "a base {citado:?} não existe (o artigo existe, mas não tem {parte} em vigor)"
            ));
        }
        Parte::EmOutroLugar { citada, onde } => {
            return Err(format!(
                "não confirmei a base {citado:?} (o artigo não tem {citada} no caput, mas tem {onde}; confira na lei)"
            ));
        }
        Parte::NaoLida => {
            return Err(format!(
                "não confirmei a base {citado:?} (não deu para ter certeza dessa parte do artigo; confira na lei)"
            ));
        }
    };
    let trecho = comeco(&trecho);
    if diz(&inteiro, dito) {
        Ok(trecho)
    } else {
        Err(format!(
            "a base {citado:?} parece tratar de outra coisa (a lei diz: {trecho})"
        ))
    }
}

/// O começo do texto da lei, numa linha só.
fn comeco(lei: &str) -> String {
    let lei = lei.replace('*', "");
    let lei = lei.split_whitespace().collect::<Vec<_>>().join(" ");
    let curto: String = lei.chars().take(220).collect();
    if curto.len() < lei.len() {
        format!("{curto}…")
    } else {
        curto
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
    if so_lugar(ponto) {
        texto.insert_str(0, "Falta no contrato. ");
    }
    for (rotulo, parte) in [("Base", &ponto.base), ("Segunda opção", &ponto.alternativa)] {
        if !parte.trim().is_empty() {
            texto.push_str(&format!(" {rotulo}: {parte}"));
        }
    }
    texto
}

const NEGOCIAVEIS: &str = "Cláusulas válidas que dá para negociar (não foram marcadas no Word)";

/// Na falta, a cláusula do ponto é só o lugar da regra nova, não o problema (defeito 354). Se o
/// ponto muda o texto da cláusula, o problema está nela, e ela aparece como nos outros pontos.
fn so_lugar(ponto: &Ponto) -> bool {
    ponto.tipo == Tipo::Falta && matches!(ponto.acao, Acao::Incluir | Acao::Comentar)
}

fn lugar_da_falta(ponto: &Ponto) -> String {
    match (ponto.clausula.trim(), ponto.trecho.trim()) {
        ("", "") => String::new(),
        ("", trecho) => format!("junto de {trecho}"),
        (clausula, "") => format!("junto da cláusula {clausula}"),
        (clausula, trecho) => format!("junto da cláusula {clausula} ({trecho})"),
    }
}

fn escrever_ponto(saida: &mut String, ponto: &Ponto) {
    saida.push_str(&format!("{}\n", ponto.problema));
    let (rotulo, lugar) = if so_lugar(ponto) {
        ("Onde entra", lugar_da_falta(ponto))
    } else {
        ("Hoje diz", ponto.trecho.clone())
    };
    for (rotulo, texto) in [
        (rotulo, &lugar),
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
        let onde = if so_lugar(ponto) {
            "Falta no contrato".to_string()
        } else {
            format!("Cláusula {}", ponto.clausula)
        };
        saida.push_str(&format!(
            "\n### {}. {onde}: risco {}\n",
            indice + 1,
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
    if !c.revisao.clausulas.is_empty() {
        saida.push_str("\n## Cláusula por cláusula\n");
        for p in &c.revisao.clausulas {
            let linha = format!("- {}: {}. {}", p.clausula, p.efeito.nome(), p.nota);
            saida.push_str(linha.trim_end());
            saida.push('\n');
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
    fn a_base_e_conferida_ate_o_paragrafo() {
        let artigo = "O locador é obrigado a:\n\nX - pagar as despesas extraordinárias de condomínio.\n\n**Parágrafo único.** Por despesas extraordinárias se entendem os gastos fora da manutenção.";
        let acervo = Acervo::de_memoria(vec![("lei-inquilinato", vec![("22", artigo)])]);
        let dito = "o locador deve pagar as despesas extraordinárias de condomínio";
        let casos = [
            ("Lei 8.245/1991, art. 22, X", "Lei 8.245/1991, art. 22, X"),
            ("Lei 8.245/1991, art. 22, § 1º", ""),
            ("Lei 8.245/1991 (Lei do Inquilinato), art. 22, § 1º", ""),
            (
                "Lei 8.245/1991, art. 22, § 1º; art. 22, X, da Lei 8.245/1991",
                "art. 22, X, da Lei 8.245/1991",
            ),
            ("Lei do Locador, artigo vinte e dois", ""),
        ];
        for (base, esperada) in casos {
            let mut um = ponto("dez anos", Risco::Alto, Acao::Trocar, "quatro anos");
            um.base = base.into();
            um.base_diz = dito.into();
            let c = conferida(vec![um], Some(&acervo));
            assert_eq!(c.revisao.pontos[0].base, esperada, "{base}: {:?}", c.avisos);
            let avisou = c
                .avisos
                .iter()
                .any(|a| a.contains("ficou fora do contrato"));
            assert_eq!(avisou, base != esperada, "{base}: {:?}", c.avisos);
        }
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
    fn falta_entra_junto_da_clausula_e_comenta_como_falta() {
        let mut falta = ponto("dez anos", Risco::Medio, Acao::Incluir, "um ano");
        falta.tipo = Tipo::Falta;
        falta.problema = "falta proteção.".into();
        let abusiva = ponto("vinte por cento", Risco::Alto, Acao::Trocar, "2%");
        let c = conferida(vec![falta, abusiva], None);
        let texto = relatorio(&c);
        assert!(
            texto.contains("### 2. Falta no contrato: risco médio"),
            "{texto}"
        );
        assert!(
            texto.contains("- Onde entra: junto da cláusula 1 (dez anos)"),
            "{texto}"
        );
        assert!(texto.contains("### 1. Cláusula 1: risco alto"), "{texto}");
        assert!(texto.contains("- Hoje diz: vinte"), "{texto}");
        let pedidos = pedidos(&c.revisao);
        assert_eq!(pedidos.len(), 2);
        assert!(
            pedidos[1]
                .comentario
                .starts_with("Falta no contrato. Risco médio: falta proteção."),
            "{:?}",
            pedidos[1].comentario
        );
        assert!(
            pedidos[0].comentario.starts_with("Risco alto: pesa."),
            "{:?}",
            pedidos[0].comentario
        );
    }

    #[test]
    fn falta_que_muda_o_texto_da_clausula_continua_na_clausula() {
        let mut falta = ponto("dez anos", Risco::Medio, Acao::Trocar, "um ano");
        falta.tipo = Tipo::Falta;
        let c = conferida(vec![falta], None);
        let texto = relatorio(&c);
        assert!(texto.contains("### 1. Cláusula 1: risco médio"), "{texto}");
        assert!(texto.contains("- Hoje diz: dez anos"), "{texto}");
        assert!(pedidos(&c.revisao)[0].comentario.starts_with("Risco médio"));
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
