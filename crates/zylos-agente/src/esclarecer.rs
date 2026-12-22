//! F60.2: perguntar antes de adivinhar, com limite.
//!
//! As dúvidas de uma mudança do `zylos spec` (56.7) ficam na `proposta.md`, numa seção de nível 2
//! `## Dúvidas` (vai até o próximo `## ` ou o fim do arquivo):
//!
//! ```text
//! ## Dúvidas
//!
//! ### D1 [escopo] A exportação inclui arquivos apagados?
//! - a) Não, só os ativos (recomendada)
//! - b) Sim, todos
//! - Resposta: a
//! ```
//!
//! No máximo [`MAX_DUVIDAS`] dúvidas marcadas; cada uma tem categoria (escopo, segurança e
//! privacidade, experiência, técnico, nesta ordem de prioridade), pelo menos duas opções por letra
//! e exatamente uma `(recomendada)`. O `zylos spec esclarecer` pergunta uma por vez, no máximo
//! [`MAX_PERGUNTAS_POR_RODADA`] por rodada, e grava `- Resposta: <letra>`. Escopo e segurança
//! nunca são adivinhados: só uma pessoa responde.

use serde::Serialize;

/// Quantas dúvidas uma proposta pode marcar.
pub const MAX_DUVIDAS: usize = 3;

/// Quantas perguntas uma rodada de esclarecimento faz.
pub const MAX_PERGUNTAS_POR_RODADA: usize = 5;

const SECAO: &str = "## Dúvidas";
const SUFIXO_RECOMENDADA: &str = "(recomendada)";
const PREFIXO_RESPOSTA: &str = "- Resposta:";

/// Categoria de uma dúvida; a ordem das variantes é a prioridade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Categoria {
    Escopo,
    Seguranca,
    Experiencia,
    Tecnico,
}

impl Categoria {
    /// Escopo e segurança nunca são adivinhados (nem pela opção recomendada).
    pub fn pode_adivinhar(self) -> bool {
        !matches!(self, Categoria::Escopo | Categoria::Seguranca)
    }

    /// O nome em português.
    pub fn nome(self) -> &'static str {
        match self {
            Categoria::Escopo => "escopo",
            Categoria::Seguranca => "segurança",
            Categoria::Experiencia => "experiência",
            Categoria::Tecnico => "técnico",
        }
    }
}

fn categoria_de(texto: &str) -> Option<Categoria> {
    match texto.trim().to_lowercase().as_str() {
        "escopo" => Some(Categoria::Escopo),
        "seguranca" | "segurança" | "privacidade" => Some(Categoria::Seguranca),
        "experiencia" | "experiência" => Some(Categoria::Experiencia),
        "tecnico" | "técnico" => Some(Categoria::Tecnico),
        _ => None,
    }
}

/// Uma opção de resposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Opcao {
    pub letra: char,
    /// Sem o sufixo `(recomendada)`.
    pub texto: String,
    pub recomendada: bool,
}

/// Uma dúvida marcada na proposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Duvida {
    /// Como no texto, por exemplo `D1`.
    pub id: String,
    /// `None` quando a categoria falta ou é desconhecida.
    pub categoria: Option<Categoria>,
    pub pergunta: String,
    pub opcoes: Vec<Opcao>,
    /// A letra respondida, minúscula.
    pub resposta: Option<char>,
}

impl Duvida {
    /// A opção recomendada (a primeira, se houver mais de uma).
    pub fn recomendada(&self) -> Option<&Opcao> {
        self.opcoes.iter().find(|o| o.recomendada)
    }
}

/// O que uma linha da seção de dúvidas é.
enum Linha<'a> {
    Cabecalho(&'a str),
    Opcao(Opcao),
    Resposta(Option<char>),
    FimDaSecao,
    Outra,
}

fn classificar(bruta: &str) -> Linha<'_> {
    let linha = bruta.trim();
    if linha.starts_with("## ") {
        return Linha::FimDaSecao;
    }
    if let Some(corpo) = linha.strip_prefix("### ") {
        return Linha::Cabecalho(corpo.trim());
    }
    if let Some(resto) = linha.strip_prefix(PREFIXO_RESPOSTA) {
        let letra = resto.trim().chars().next().map(|c| c.to_ascii_lowercase());
        return Linha::Resposta(letra);
    }
    match opcao_em(linha) {
        Some(o) => Linha::Opcao(o),
        None => Linha::Outra,
    }
}

/// `- a) texto (recomendada)`.
fn opcao_em(linha: &str) -> Option<Opcao> {
    let resto = linha.strip_prefix("- ")?;
    let mut chars = resto.chars();
    let letra = chars.next().filter(|c| c.is_ascii_alphabetic())?;
    let texto = chars.as_str().strip_prefix(')')?.trim();
    let (texto, recomendada) = match texto.strip_suffix(SUFIXO_RECOMENDADA) {
        Some(t) => (t.trim_end(), true),
        None => (texto, false),
    };
    Some(Opcao {
        letra: letra.to_ascii_lowercase(),
        texto: texto.to_string(),
        recomendada,
    })
}

/// `D1 [escopo] Pergunta?`
fn duvida_do_cabecalho(corpo: &str) -> Duvida {
    let (id, resto) = corpo.split_once(' ').unwrap_or((corpo, ""));
    let resto = resto.trim_start();
    let (categoria, pergunta) = match resto.strip_prefix('[').and_then(|r| r.split_once(']')) {
        Some((cat, pergunta)) => (categoria_de(cat), pergunta.trim()),
        None => (None, resto),
    };
    Duvida {
        id: id.to_string(),
        categoria,
        pergunta: pergunta.to_string(),
        opcoes: Vec::new(),
        resposta: None,
    }
}

fn e_secao_de_duvidas(linha: &str) -> bool {
    linha.trim().eq_ignore_ascii_case(SECAO) || linha.trim() == "## Duvidas"
}

/// As linhas da seção `## Dúvidas` (número da linha a partir de 1, texto), sem linhas vazias
/// nem comentários HTML (`<!--` até a linha com `-->`), até o próximo `## `. Comentário aberto
/// e não fechado dentro da seção vira uma linha fora do formato (senão esconderia dúvidas).
fn linhas_da_secao(proposta: &str) -> Vec<(usize, &str)> {
    const SEM_FECHAR: &str = "comentário <!-- sem --> de fechamento";
    let mut out = Vec::new();
    let mut na_secao = false;
    let mut comentario_desde: Option<usize> = None;
    for (i, bruta) in proposta.lines().enumerate() {
        let texto = bruta.trim();
        if !na_secao {
            na_secao = e_secao_de_duvidas(texto);
            continue;
        }
        if matches!(classificar(texto), Linha::FimDaSecao) {
            break;
        }
        if comentario_desde.is_some() || texto.starts_with("<!--") {
            comentario_desde = (!texto.contains("-->")).then(|| comentario_desde.unwrap_or(i + 1));
            continue;
        }
        if !texto.is_empty() {
            out.push((i + 1, texto));
        }
    }
    if let Some(n) = comentario_desde {
        out.push((n, SEM_FECHAR));
    }
    out
}

/// Lê as dúvidas da seção `## Dúvidas`, na ordem do texto.
pub fn ler_duvidas(proposta: &str) -> Vec<Duvida> {
    let mut duvidas: Vec<Duvida> = Vec::new();
    for (_, texto) in linhas_da_secao(proposta) {
        match classificar(texto) {
            Linha::Cabecalho(corpo) => duvidas.push(duvida_do_cabecalho(corpo)),
            Linha::Opcao(o) => {
                if let Some(d) = duvidas.last_mut() {
                    d.opcoes.push(o);
                }
            }
            Linha::Resposta(letra) => {
                if let Some(d) = duvidas.last_mut() {
                    d.resposta = letra;
                }
            }
            Linha::FimDaSecao | Linha::Outra => {}
        }
    }
    duvidas
}

/// O que está errado nas dúvidas marcadas (vazio = tudo certo).
pub fn problemas(duvidas: &[Duvida]) -> Vec<String> {
    let mut out = Vec::new();
    if duvidas.len() > MAX_DUVIDAS {
        out.push(format!(
            "{} dúvidas marcadas: o limite é {MAX_DUVIDAS}; decida as menos importantes",
            duvidas.len()
        ));
    }
    for d in duvidas {
        let id = &d.id;
        if d.categoria.is_none() {
            out.push(format!(
                "{id}: categoria desconhecida (use escopo, segurança, experiência ou técnico)"
            ));
        }
        if d.opcoes.len() < 2 {
            out.push(format!("{id}: precisa de pelo menos duas opções"));
        }
        if d.opcoes.iter().filter(|o| o.recomendada).count() != 1 {
            out.push(format!(
                "{id}: precisa de exatamente uma opção (recomendada)"
            ));
        }
        let mut letras: Vec<char> = d.opcoes.iter().map(|o| o.letra).collect();
        letras.sort_unstable();
        letras.dedup();
        if letras.len() != d.opcoes.len() {
            out.push(format!("{id}: letras de opção repetidas"));
        }
        if let Some(r) = d.resposta {
            if !letras.contains(&r) {
                out.push(format!("{id}: a resposta \"{r}\" não é letra de uma opção"));
            }
        }
    }
    out
}

/// As linhas da seção `## Dúvidas` que não são dúvida, opção nem resposta (vazio = tudo
/// certo). Linhas vazias e comentários HTML (`<!--` até a linha com `-->`) não contam. Sem
/// isso, uma dúvida escrita como "1. Qual banco?" sumia: nada para perguntar e nenhum aviso.
pub fn linhas_fora_do_formato(proposta: &str) -> Vec<String> {
    linhas_da_secao(proposta)
        .into_iter()
        .filter(|(_, t)| matches!(classificar(t), Linha::Outra))
        .map(|(n, t)| format!("linha {n} fora do formato em ## Dúvidas: {t}"))
        .collect()
}

/// Tudo o que está errado na seção `## Dúvidas`: dúvidas mal escritas e linhas fora do formato.
pub fn problemas_da_proposta(proposta: &str) -> Vec<String> {
    let mut out = problemas(&ler_duvidas(proposta));
    out.extend(linhas_fora_do_formato(proposta));
    out
}

/// As dúvidas sem resposta, da mais importante para a menos, no máximo
/// [`MAX_PERGUNTAS_POR_RODADA`]. Sem categoria vai por último.
pub fn pendentes(duvidas: &[Duvida]) -> Vec<&Duvida> {
    let mut out: Vec<&Duvida> = duvidas.iter().filter(|d| d.resposta.is_none()).collect();
    out.sort_by_key(|d| (d.categoria.is_none(), d.categoria));
    out.truncate(MAX_PERGUNTAS_POR_RODADA);
    out
}

/// Grava `- Resposta: <letra>` na dúvida `id`: troca a linha que existe ou acrescenta logo
/// depois da última opção. O resto do texto fica igual.
pub fn responder(proposta: &str, id: &str, letra: char) -> Result<String, String> {
    let letra = letra.to_ascii_lowercase();
    let duvida = ler_duvidas(proposta)
        .into_iter()
        .find(|d| d.id == id)
        .ok_or_else(|| format!("dúvida {id} não existe na proposta"))?;
    if !duvida.opcoes.iter().any(|o| o.letra == letra) {
        return Err(format!("{id}: \"{letra}\" não é letra de uma opção"));
    }

    let mut linhas: Vec<String> = proposta.split_inclusive('\n').map(String::from).collect();
    let (resposta, ultima_opcao) = posicoes_na_duvida(&linhas, id);
    let nova = format!("{PREFIXO_RESPOSTA} {letra}");
    match (resposta, ultima_opcao) {
        (Some(i), _) => {
            let fim = &linhas[i][linhas[i].trim_end().len()..];
            linhas[i] = format!("{nova}{fim}");
        }
        (None, Some(i)) => {
            if !linhas[i].ends_with('\n') {
                linhas[i].push('\n');
                linhas.insert(i + 1, nova);
            } else {
                linhas.insert(i + 1, format!("{nova}\n"));
            }
        }
        (None, None) => return Err(format!("{id}: dúvida sem opções")),
    }
    Ok(linhas.concat())
}

/// Índices da linha de resposta e da última opção da dúvida `id` (dentro de `## Dúvidas`).
fn posicoes_na_duvida(linhas: &[String], id: &str) -> (Option<usize>, Option<usize>) {
    let mut na_secao = false;
    let mut na_duvida = false;
    let mut resposta = None;
    let mut ultima_opcao = None;
    for (i, bruta) in linhas.iter().enumerate() {
        if e_secao_de_duvidas(bruta) {
            na_secao = true;
            continue;
        }
        if !na_secao {
            continue;
        }
        match classificar(bruta) {
            Linha::FimDaSecao if na_duvida => break,
            Linha::FimDaSecao => na_secao = false,
            Linha::Cabecalho(corpo) => {
                if na_duvida {
                    break;
                }
                na_duvida = duvida_do_cabecalho(corpo).id == id;
            }
            Linha::Opcao(_) if na_duvida => ultima_opcao = Some(i),
            Linha::Resposta(_) if na_duvida => resposta = Some(i),
            _ => {}
        }
    }
    (resposta, ultima_opcao)
}

/// O que impede aprovar: uma mensagem por dúvida sem resposta.
pub fn bloqueios_para_aprovar(duvidas: &[Duvida]) -> Vec<String> {
    duvidas
        .iter()
        .filter(|d| d.resposta.is_none())
        .map(|d| {
            let cat = d.categoria.map_or("sem categoria", Categoria::nome);
            format!(
                "{} ({cat}) sem resposta: rode `zylos spec esclarecer`",
                d.id
            )
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn linha_fora_do_formato_e_acusada() {
        let proposta =
            "# x\n\n## Dúvidas\n\n<!-- regra:\nformato -->\n1. Qual banco usar?\n\n## Outra\n1. livre\n";
        let ps = linhas_fora_do_formato(proposta);
        assert_eq!(ps.len(), 1, "{ps:?}");
        assert!(
            ps[0].contains("linha 7") && ps[0].contains("Qual banco"),
            "{ps:?}"
        );
        assert_eq!(problemas_da_proposta(proposta), ps);
        assert!(linhas_fora_do_formato("## Dúvidas\n\n<!-- x -->\n").is_empty());
        // O exemplo de formato dentro do comentário não vira dúvida.
        let modelo = "## Dúvidas\n\n<!-- regra\n### D1 [escopo] P?\n- a) x (recomendada)\n-->\n";
        assert!(ler_duvidas(modelo).is_empty());
        // Comentário sem fechar não esconde as dúvidas sem aviso.
        let aberto = "## Dúvidas\n\n<!-- esqueci\n### D1 [escopo] P?\n\n## Outra\n";
        let ps = linhas_fora_do_formato(aberto);
        assert!(
            ps.len() == 1 && ps[0].contains("linha 3") && ps[0].contains("sem -->"),
            "{ps:?}"
        );
    }

    const EXEMPLO: &str = "## Dúvidas\n\n### D1 [escopo] A exportação inclui arquivos apagados?\n- a) Não, só os ativos (recomendada)\n- b) Sim, todos\n- Resposta: a\n";

    fn com_duvidas(cabecalhos: &[&str]) -> String {
        let mut p = String::from("## Dúvidas\n\n");
        for c in cabecalhos {
            p.push_str(&format!("### {c}\n- a) x (recomendada)\n- b) y\n\n"));
        }
        p
    }

    #[test]
    fn le_o_exemplo_da_doc() {
        let d = &ler_duvidas(EXEMPLO)[0];
        assert_eq!(d.id, "D1");
        assert_eq!(d.categoria, Some(Categoria::Escopo));
        assert_eq!(d.pergunta, "A exportação inclui arquivos apagados?");
        assert_eq!(d.opcoes.len(), 2);
        assert_eq!(d.recomendada().unwrap().texto, "Não, só os ativos");
        assert_eq!(d.resposta, Some('a'));
        assert!(problemas(std::slice::from_ref(d)).is_empty());
    }

    #[test]
    fn pendentes_vem_por_prioridade_e_no_maximo_cinco() {
        let p = com_duvidas(&[
            "D1 [técnico] A?",
            "D2 [escopo] B?",
            "D3 [experiência] C?",
            "D4 [x] D?",
            "D5 [privacidade] E?",
        ]);
        let ids: Vec<String> = pendentes(&ler_duvidas(&p))
            .iter()
            .map(|d| d.id.clone())
            .collect();
        assert_eq!(ids, ["D2", "D5", "D3", "D1", "D4"]);

        let p = com_duvidas(&[
            "D1 [técnico] 1?",
            "D2 [técnico] 2?",
            "D3 [técnico] 3?",
            "D4 [técnico] 4?",
            "D5 [técnico] 5?",
            "D6 [técnico] 6?",
            "D7 [escopo] 7?",
        ]);
        let ids: Vec<String> = pendentes(&ler_duvidas(&p))
            .iter()
            .map(|d| d.id.clone())
            .collect();
        assert_eq!(ids, ["D7", "D1", "D2", "D3", "D4"]);
    }

    #[test]
    fn problemas_acusa_limite_e_formato() {
        let p = com_duvidas(&[
            "D1 [técnico] A?",
            "D2 [técnico] B?",
            "D3 [técnico] C?",
            "D4 [técnico] D?",
        ]);
        assert_eq!(
            problemas(&ler_duvidas(&p)),
            ["4 dúvidas marcadas: o limite é 3; decida as menos importantes"]
        );

        let p = "## Dúvidas\n### D1 [código] P?\n- a) x (recomendada)\n- b) y (recomendada)\n- Resposta: z\n";
        assert_eq!(
            problemas(&ler_duvidas(p)),
            [
                "D1: categoria desconhecida (use escopo, segurança, experiência ou técnico)",
                "D1: precisa de exatamente uma opção (recomendada)",
                "D1: a resposta \"z\" não é letra de uma opção",
            ]
        );
    }

    #[test]
    fn responder_troca_a_resposta_e_preserva_o_resto() {
        let p = "intro\n\n## Dúvidas\n\n### D1 [escopo] P?\n- a) x (recomendada)\n- b) y\n- Resposta: b\n\nfim\n";
        let esperado = "intro\n\n## Dúvidas\n\n### D1 [escopo] P?\n- a) x (recomendada)\n- b) y\n- Resposta: a\n\nfim\n";
        assert_eq!(responder(p, "D1", 'A').unwrap(), esperado);
    }

    #[test]
    fn responder_acrescenta_depois_da_ultima_opcao_da_duvida_certa() {
        let p = "## Dúvidas\n\n### D1 [técnico] P?\n- a) x (recomendada)\n- b) y\n\n### D2 [escopo] Q?\n- a) x (recomendada)\n- b) y\n\n## Outra\n- a) não é opção\n";
        let esperado = "## Dúvidas\n\n### D1 [técnico] P?\n- a) x (recomendada)\n- b) y\n\n### D2 [escopo] Q?\n- a) x (recomendada)\n- b) y\n- Resposta: b\n\n## Outra\n- a) não é opção\n";
        assert_eq!(responder(p, "D2", 'b').unwrap(), esperado);

        let sem_fim_de_linha = "## Dúvidas\n### D1 [técnico] P?\n- a) x (recomendada)\n- b) y";
        assert_eq!(
            responder(sem_fim_de_linha, "D1", 'a').unwrap(),
            format!("{sem_fim_de_linha}\n- Resposta: a")
        );
    }

    #[test]
    fn responder_recusa_letra_ou_id_que_nao_existe() {
        let p = "## Dúvidas\n### D1 [técnico] P?\n- a) x (recomendada)\n- b) y\n";
        assert!(responder(p, "D1", 'z').is_err());
        assert!(responder(p, "D9", 'a').is_err());
    }

    #[test]
    fn escopo_e_seguranca_nunca_sao_adivinhados() {
        assert!(!Categoria::Escopo.pode_adivinhar());
        assert!(!Categoria::Seguranca.pode_adivinhar());
        assert!(Categoria::Experiencia.pode_adivinhar());
        assert!(Categoria::Tecnico.pode_adivinhar());
    }

    #[test]
    fn bloqueia_aprovar_so_pelas_sem_resposta() {
        assert!(bloqueios_para_aprovar(&ler_duvidas(EXEMPLO)).is_empty());
        let p = "## Dúvidas\n### D1 [escopo] P?\n- a) x (recomendada)\n- b) y\n### D2 [técnico] Q?\n- a) x (recomendada)\n- b) y\n- Resposta: b\n";
        assert_eq!(
            bloqueios_para_aprovar(&ler_duvidas(p)),
            ["D1 (escopo) sem resposta: rode `zylos spec esclarecer`"]
        );
    }
}
