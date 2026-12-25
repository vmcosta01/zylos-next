//! Achados de revisão com gravidade e evidência (F50.1), "revisão vazia ou cortada nunca é
//! aprovação" (F58.13) e o sintetizador que junta os achados de vários revisores (F50.2).
//!
//! A gravidade vem da evidência: um Bloqueador sem arquivo ou sem trecho que prove o problema
//! vira Maior (marcado `rebaixado`). Continua impedindo a aprovação, mas não se apresenta como
//! certeza.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Gravidade de um achado, em ordem crescente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gravidade {
    Detalhe,
    Maior,
    Bloqueador,
}

impl Gravidade {
    pub fn nome(self) -> &'static str {
        match self {
            Gravidade::Detalhe => "detalhe",
            Gravidade::Maior => "maior",
            Gravidade::Bloqueador => "bloqueador",
        }
    }
}

/// 54.7: por que um achado foi descartado ou rebaixado (recusa tipada).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recusa {
    /// Arquivo fora do PR e ilegível, ou linha que não existe no arquivo.
    AncoraFalsa,
    /// A evidência não aparece literalmente nem no arquivo nem no diff.
    CitacaoInexistente,
    SpeculativeWhatIf,
    StyleOrNit,
    DefensiveNullParanoia,
    LowConfidence,
}

impl Recusa {
    pub fn nome(self) -> &'static str {
        match self {
            Recusa::AncoraFalsa => "ancora_falsa",
            Recusa::CitacaoInexistente => "citacao_inexistente",
            Recusa::SpeculativeWhatIf => "speculative_what_if",
            Recusa::StyleOrNit => "style_or_nit",
            Recusa::DefensiveNullParanoia => "defensive_null_paranoia",
            Recusa::LowConfidence => "low_confidence",
        }
    }

    /// O `tipo` que o revisor pôs no próprio achado; outro valor = ignorado.
    fn de_tipo(t: &str) -> Option<Recusa> {
        [
            Recusa::SpeculativeWhatIf,
            Recusa::StyleOrNit,
            Recusa::DefensiveNullParanoia,
            Recusa::LowConfidence,
        ]
        .into_iter()
        .find(|r| r.nome() == t.trim())
    }
}

/// Um problema apontado por um revisor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achado {
    pub gravidade: Gravidade,
    /// Caminho relativo; None = sem local.
    pub arquivo: Option<String>,
    pub linha: Option<u32>,
    /// Trecho do diff ou fato verificável que prova o problema; "" = sem evidência.
    pub evidencia: String,
    /// O problema, em uma frase.
    pub texto: String,
    /// Modelos que apontaram (preenchido pelo sintetizador).
    #[serde(default)]
    pub fontes: Vec<String>,
    /// true quando era Bloqueador sem local ou evidência e virou Maior.
    #[serde(default)]
    pub rebaixado: bool,
    /// 54.7: era Maior sem prova, o próprio revisor marcou como especulação, estilo etc., e virou
    /// detalhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recusa: Option<Recusa>,
}

/// Como terminou a resposta do modelo (`choices[0].finish_reason`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fim {
    Completo,
    Cortado,
    Desconhecido,
}

impl Fim {
    pub fn de_finish_reason(s: Option<&str>) -> Fim {
        match s {
            Some("stop") | Some("end_turn") => Fim::Completo,
            None => Fim::Desconhecido,
            // length, max_tokens, content_filter, tool_calls ou um motivo novo: a resposta não
            // terminou normalmente e não conta como revisão.
            Some(_) => Fim::Cortado,
        }
    }
}

/// O que se tirou da resposta de um revisor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leitura {
    /// Revisão válida: lista (vazia = nada achado) e ids de achados anteriores dados como resolvidos.
    Revisado {
        achados: Vec<Achado>,
        resolvidos: Vec<String>,
    },
    /// Não conta como revisão (nunca como aprovação).
    NaoRevisado { motivo: String },
}

const TETO_TEXTO: usize = 2000;
const TETO_ACHADOS: usize = 50;

#[derive(Deserialize)]
struct RespostaJson {
    #[serde(default = "sim")]
    revisado: bool,
    achados: Option<Vec<AchadoBruto>>,
    #[serde(default)]
    resolvidos: Vec<String>,
}

fn sim() -> bool {
    true
}

#[derive(Deserialize)]
struct AchadoBruto {
    gravidade: String,
    arquivo: Option<String>,
    linha: Option<u32>,
    #[serde(default)]
    evidencia: String,
    #[serde(default)]
    texto: String,
    /// 54.7: tipo de recusa marcado pelo próprio revisor.
    #[serde(default)]
    tipo: Option<String>,
}

fn cortar(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn fora_do_formato(texto: &str, erro: &str) -> Leitura {
    Leitura::NaoRevisado {
        motivo: format!(
            "resposta fora do formato: {erro} (início: {})",
            cortar(texto.trim(), 80)
        ),
    }
}

/// Lê a resposta de um revisor. Cortada, vazia, fora do formato ou com `"revisado": false`
/// vira [`Leitura::NaoRevisado`].
pub fn ler_resposta(texto: &str, fim: Fim) -> Leitura {
    if fim == Fim::Cortado {
        return Leitura::NaoRevisado {
            motivo: "resposta cortada ou interrompida antes do fim".into(),
        };
    }
    if texto.trim().is_empty() {
        return Leitura::NaoRevisado {
            motivo: "resposta vazia".into(),
        };
    }
    let json = match (texto.find('{'), texto.rfind('}')) {
        (Some(i), Some(f)) if i < f => &texto[i..=f],
        _ => return fora_do_formato(texto, "sem objeto JSON"),
    };
    let resp: RespostaJson = match serde_json::from_str(json) {
        Ok(r) => r,
        Err(e) => return fora_do_formato(texto, &e.to_string()),
    };
    if !resp.revisado {
        return Leitura::NaoRevisado {
            motivo: "o revisor disse que não revisou".into(),
        };
    }
    let Some(brutos) = resp.achados else {
        return fora_do_formato(texto, "sem a lista `achados`");
    };

    let mut achados = Vec::with_capacity(brutos.len());
    for b in brutos {
        let gravidade = match b.gravidade.trim() {
            "detalhe" => Gravidade::Detalhe,
            "maior" => Gravidade::Maior,
            "bloqueador" => Gravidade::Bloqueador,
            outra => {
                return fora_do_formato(
                    texto,
                    &format!("gravidade desconhecida: {}", cortar(outra, 30)),
                )
            }
        };
        let arquivo = b.arquivo.filter(|s| !s.trim().is_empty());
        let sem_prova = arquivo.is_none() || b.evidencia.trim().is_empty();
        let rebaixado = gravidade == Gravidade::Bloqueador && sem_prova;
        // 54.7: o maior sem prova que o revisor marcou como especulação, estilo etc. não impede.
        // Com arquivo e citação, quem decide é a conferência no código ([`ancorar`]): os modelos
        // preenchem `tipo` até em bloqueador provado (defeito 124).
        let recusa = b
            .tipo
            .as_deref()
            .filter(|_| gravidade == Gravidade::Maior && sem_prova)
            .and_then(Recusa::de_tipo);
        achados.push(Achado {
            gravidade: if recusa.is_some() {
                Gravidade::Detalhe
            } else if rebaixado {
                Gravidade::Maior
            } else {
                gravidade
            },
            arquivo,
            linha: b.linha,
            evidencia: cortar(&b.evidencia, TETO_TEXTO),
            texto: cortar(&b.texto, TETO_TEXTO),
            fontes: Vec::new(),
            rebaixado,
            recusa,
        });
    }
    // F50.10: elogio não é achado.
    let (mut achados, termos) = tirar_bajulacao(achados);
    if !termos.is_empty() {
        tracing::debug!("achados de elogio descartados: {}", termos.join(", "));
    }
    if achados.len() > TETO_ACHADOS {
        // Ordenação estável: entre iguais, fica a ordem do revisor.
        achados.sort_by_key(|a| std::cmp::Reverse(a.gravidade));
        achados.truncate(TETO_ACHADOS);
    }
    Leitura::Revisado {
        achados,
        resolvidos: resp.resolvidos,
    }
}

/// Minúsculas, só letras e dígitos, separados por um espaço.
pub(crate) fn normalizar(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn fnv1a_64(dados: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in dados {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Id estável de um achado entre rodadas: FNV-1a 64 de "arquivo|texto normalizado", em hex.
/// A linha fica de fora porque muda entre commits.
pub fn id(a: &Achado) -> String {
    let entrada = format!(
        "{}|{}",
        a.arquivo.as_deref().unwrap_or(""),
        normalizar(&a.texto)
    );
    format!("{:016x}", fnv1a_64(entrada.as_bytes()))
}

fn palavras(texto: &str) -> BTreeSet<String> {
    normalizar(texto)
        .split(' ')
        .filter(|p| p.chars().count() >= 3)
        .map(String::from)
        .collect()
}

/// Jaccard das palavras de 3+ letras ≥ 60%.
fn parecidos(a: &str, b: &str) -> bool {
    let pa = palavras(a);
    let pb = palavras(b);
    let uniao = pa.union(&pb).count();
    let comuns = pa.intersection(&pb).count();
    // A conta mora em `zylos-provado`, com prova formal do anneal (F58.14). Acima de u32 (não
    // acontece com texto de verdade) a conta exata em u128, sem truncar e inverter o resultado.
    match (u32::try_from(comuns), u32::try_from(uniao)) {
        (Ok(c), Ok(u)) => zylos_provado::parecidos(c, u),
        _ => uniao > 0 && (comuns as u128) * 10 >= (uniao as u128) * 6,
    }
}

/// `ach` (da fonte `fonte`) aponta o mesmo problema do `grupo`?
fn mesmo_ponto(grupo: &Achado, ach: &Achado, fonte: &str) -> bool {
    if id(grupo) == id(ach) {
        return true;
    }
    let (Some(fa), Some(fb), Some(la), Some(lb)) =
        (&grupo.arquivo, &ach.arquivo, grupo.linha, ach.linha)
    else {
        return false;
    };
    if fa != fb {
        return false;
    }
    let distancia = la.abs_diff(lb);
    if distancia > 3 {
        return false;
    }
    if parecidos(&grupo.texto, &ach.texto) {
        return true;
    }
    // 48.3: fontes diferentes descrevem o mesmo trecho com palavras diferentes.
    if grupo.fontes.iter().any(|f| f == fonte) {
        return false;
    }
    if mesma_evidencia(&grupo.evidencia, &ach.evidencia) {
        return true;
    }
    let regra_no_grupo = grupo.fontes.iter().any(|f| f == crate::sintaxe::FONTE);
    let regra_nova = fonte == crate::sintaxe::FONTE;
    distancia <= 1
        && match (regra_no_grupo, regra_nova) {
            (true, false) => cita_a_regra(grupo, ach),
            (false, true) => cita_a_regra(ach, grupo),
            _ => false,
        }
}

fn mesma_evidencia(a: &str, b: &str) -> bool {
    let espacos = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let a = espacos(a);
    !a.is_empty() && a == espacos(b)
}

/// O texto do modelo cita o nome que a regra de sintaxe achou: palavra que está no texto da
/// regra e na linha de código dela (ex.: `unwrap`).
fn cita_a_regra(regra: &Achado, modelo: &Achado) -> bool {
    let do_modelo = palavras(&modelo.texto);
    palavras(&regra.texto)
        .intersection(&palavras(&regra.evidencia))
        .any(|nome| do_modelo.contains(nome))
}

/// Junta `ach` ao grupo: fica a maior gravidade, o texto e a evidência mais longos, a menor linha.
fn fundir(grupo: &mut Achado, ach: &Achado, modelo: &str) {
    if ach.gravidade > grupo.gravidade {
        grupo.gravidade = ach.gravidade;
        grupo.rebaixado = ach.rebaixado;
    } else if ach.gravidade == grupo.gravidade {
        grupo.rebaixado &= ach.rebaixado;
    }
    if ach.texto.chars().count() > grupo.texto.chars().count() {
        grupo.texto = ach.texto.clone();
    }
    if ach.evidencia.chars().count() > grupo.evidencia.chars().count() {
        grupo.evidencia = ach.evidencia.clone();
    }
    grupo.linha = match (grupo.linha, ach.linha) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
    for f in fontes_de(ach, modelo) {
        if !grupo.fontes.contains(&f) {
            grupo.fontes.push(f);
        }
    }
}

/// As fontes que o achado já traz (cópias juntadas antes, F50.7) ou, sem nenhuma, o revisor.
fn fontes_de(ach: &Achado, modelo: &str) -> Vec<String> {
    if ach.fontes.is_empty() {
        vec![modelo.to_string()]
    } else {
        ach.fontes.clone()
    }
}

/// F50.2: junta os achados de vários revisores (`(modelo, achados)` por revisor).
///
/// No grupo fica a maior gravidade, o texto e a evidência mais longos, a menor linha e as
/// `fontes` (modelos distintos, em ordem de chegada). `rebaixado` só fica se a gravidade final
/// veio apenas de achados rebaixados. Saída por gravidade (mais grave primeiro), arquivo, linha.
pub fn sintetizar(por_revisor: &[(String, Vec<Achado>)]) -> Vec<Achado> {
    let mut grupos: Vec<Achado> = Vec::new();
    for (modelo, achados) in por_revisor {
        for ach in achados {
            if let Some(g) = grupos.iter_mut().find(|g| mesmo_ponto(g, ach, modelo)) {
                fundir(g, ach, modelo);
            } else {
                let mut novo = ach.clone();
                novo.fontes = fontes_de(ach, modelo);
                grupos.push(novo);
            }
        }
    }
    grupos.sort_by(|a, b| {
        b.gravidade
            .cmp(&a.gravidade)
            .then_with(|| a.arquivo.cmp(&b.arquivo))
            .then_with(|| a.linha.cmp(&b.linha))
    });
    grupos
}

/// true se algum achado é Bloqueador ou Maior (o que impede aprovar).
pub fn impede(achados: &[Achado]) -> bool {
    achados.iter().any(|a| a.gravidade >= Gravidade::Maior)
}

/// Linha curta para aviso: "\[bloqueador\] src/a.rs:12 — texto (evidência: ...)".
pub fn resumo(a: &Achado) -> String {
    let local = match (&a.arquivo, a.linha) {
        (Some(arq), Some(l)) => format!("{arq}:{l}"),
        (Some(arq), None) => arq.clone(),
        (None, _) => "sem local".into(),
    };
    let ev = cortar(a.evidencia.trim(), 80);
    let ev = if ev.is_empty() {
        String::new()
    } else {
        format!(" (evidência: {ev})")
    };
    let reb = if a.rebaixado {
        " [era bloqueador, sem prova]"
    } else {
        ""
    };
    format!("[{}] {local} — {}{ev}{reb}", a.gravidade.nome(), a.texto)
}

/// Elogio ou desculpa de revisor (F50.10): termos que não são achado.
pub const TERMOS_BAJULACAO: &[&str] = &[
    "ótimo trabalho",
    "otimo trabalho",
    "excelente trabalho",
    "bom trabalho",
    "parabéns",
    "parabens",
    "bem feito",
    "muito bem",
    "código limpo",
    "codigo limpo",
    "desculpe",
    "desculpa",
    "peço desculpas",
    "great job",
    "nice work",
    "well done",
    "looks good",
    "lgtm",
    "sorry",
    "i apologize",
    "my apologies",
    "excellent work",
];

/// Termos de [`TERMOS_BAJULACAO`] presentes no texto, por palavra inteira, sem repetição.
pub fn bajulacao(texto: &str) -> Vec<&'static str> {
    let alvo = format!(" {} ", normalizar(texto));
    TERMOS_BAJULACAO
        .iter()
        .copied()
        .filter(|t| alvo.contains(&format!(" {} ", normalizar(t))))
        .collect()
}

/// Abaixo disto (em palavras, tirados os termos de elogio) um Detalhe elogioso não tem achado.
const PALAVRAS_DE_ACHADO: usize = 4;

/// Palavras do texto que sobram depois de tirar os termos.
fn palavras_sem(texto: &str, termos: &[&str]) -> usize {
    let mut resto = format!(" {} ", normalizar(texto));
    for t in termos {
        resto = resto.replace(&format!(" {} ", normalizar(t)), " ");
    }
    resto.split_whitespace().count()
}

/// O texto sem as frases que são só elogio ou desculpa. O elogio que abre uma frase de verdade
/// ("ótimo trabalho, mas falta...") sai até o "mas". Termo no meio de uma frase com conteúdo fica:
/// pode ser o próprio assunto do achado.
fn sem_bajulacao(texto: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    let mut inicio = 0;
    let mut letras = texto.char_indices().peekable();
    while let Some((i, c)) = letras.next() {
        let acaba = letras.peek().is_none_or(|(_, p)| p.is_whitespace());
        if c == '\n' || (matches!(c, '.' | '!' | '?' | ';' | ',' | ':') && acaba) {
            let fim = i + c.len_utf8();
            partes.push(&texto[inicio..fim]);
            inicio = fim;
        }
    }
    partes.push(&texto[inicio..]);
    let mut fica = String::new();
    let mut tirou = false;
    for parte in partes {
        let termos = bajulacao(parte);
        let mut parte = parte;
        if !termos.is_empty() {
            let abre = termos.iter().any(|t| {
                format!("{} ", normalizar(parte)).starts_with(&format!("{} ", normalizar(t)))
            });
            let depois_do_mas = [" mas ", " porém ", " but "]
                .iter()
                .find_map(|m| parte.split_once(m).map(|(_, d)| d));
            match depois_do_mas {
                Some(d) if abre => parte = d,
                _ if abre || palavras_sem(parte, &termos) < PALAVRAS_DE_ACHADO => {
                    tirou = true;
                    continue;
                }
                _ => {}
            }
        }
        if std::mem::take(&mut tirou) {
            let p = parte.trim_start();
            parte = ["mas ", "Mas ", "porém ", "but ", "But "]
                .iter()
                .find_map(|m| p.strip_prefix(m))
                .unwrap_or(parte);
        }
        if !fica.is_empty()
            && !fica.ends_with(char::is_whitespace)
            && !parte.starts_with(char::is_whitespace)
        {
            fica.push(' ');
        }
        fica.push_str(parte);
    }
    fica.trim().to_string()
}

/// Tira o elogio e a desculpa do texto dos achados. O Detalhe em que não sobra nada sai; Maior e
/// Bloqueador ficam sempre. Devolve os achados que ficaram e os termos achados nos que saíram.
pub fn tirar_bajulacao(achados: Vec<Achado>) -> (Vec<Achado>, Vec<&'static str>) {
    let mut termos: Vec<&'static str> = Vec::new();
    let mut ficam = Vec::with_capacity(achados.len());
    for mut a in achados {
        let achou = bajulacao(&a.texto);
        if achou.is_empty() {
            ficam.push(a);
            continue;
        }
        let texto = sem_bajulacao(&a.texto);
        if !texto.is_empty() {
            a.texto = texto;
            ficam.push(a);
        } else if a.gravidade != Gravidade::Detalhe {
            a.texto = "(o revisor não descreveu o problema)".into();
            ficam.push(a);
        } else {
            for t in achou {
                if !termos.contains(&t) {
                    termos.push(t);
                }
            }
        }
    }
    (ficam, termos)
}

/// F50.10: nada do que o revisor escreveu sai com um termo da lista geral (F45.7). O texto é
/// trocado, e não o achado tirado: um bloqueador continua bloqueando.
pub fn tirar_proibidos(
    mut achados: Vec<Achado>,
    lista: &zylos_documentos::proibidos::Lista,
) -> Vec<Achado> {
    if lista.vazia() {
        return achados;
    }
    for texto in achados
        .iter_mut()
        .flat_map(|a| [&mut a.texto, &mut a.evidencia])
    {
        if !lista.conferir(texto).is_empty() {
            *texto = "(texto tirado: tinha um termo da lista de proibidos do repositório)".into();
        }
    }
    achados
}

/// 54.8: a resposta é deste pedido e deste estado do código? A primeira linha não vazia tem de
/// ser `arvore: <hash>` (ou `árvore:`, sem diferenciar maiúsculas) com o hash pedido. Devolve o
/// resto do texto, para [`ler_resposta`]. `esperada` vazia = nada a exigir.
pub fn conferir_arvore<'a>(texto: &'a str, esperada: &str) -> Result<&'a str, String> {
    if esperada.is_empty() {
        return Ok(texto);
    }
    let mut inicio = 0;
    for linha in texto.split_inclusive('\n') {
        inicio += linha.len();
        let limpa = linha.trim().trim_matches(['`', '*']).trim();
        if limpa.is_empty() {
            continue;
        }
        let veio = limpa.split_once(':').and_then(|(rotulo, hash)| {
            matches!(rotulo.trim().to_lowercase().as_str(), "arvore" | "árvore")
                .then(|| hash.trim().to_ascii_lowercase())
        });
        return match veio {
            None => break,
            Some(h) if h == esperada.to_ascii_lowercase() => Ok(&texto[inicio..]),
            Some(h) => Err(format!(
                "revisão de outra árvore: veio {}, esperada {} (54.8)",
                cortar(&h, 12),
                cortar(esperada, 12)
            )),
        };
    }
    Err("a resposta não começa com a árvore do head (54.8)".into())
}

/// Linha de evidência, do arquivo ou do diff, sem o marcador do diff e sem espaços nas pontas.
fn linha_limpa(l: &str) -> &str {
    l.strip_prefix(['+', '-', ' ']).unwrap_or(l).trim()
}

/// Menos letras que isto (sem espaço) só vale como linha inteira: `}` está em todo lugar.
const MINIMO_DO_TRECHO: usize = 8;

/// A citação está em `palheiro`, em linhas seguidas. O revisor costuma citar só um pedaço da
/// linha (defeito 83): a primeira linha citada pode ser o fim da de verdade, a última o começo, e
/// uma citação de uma linha só pode ser um trecho do meio.
fn em_sequencia(agulha: &[&str], palheiro: &[&str]) -> bool {
    if agulha.is_empty() {
        return false;
    }
    if palheiro.windows(agulha.len()).any(|j| j == agulha) {
        return true;
    }
    let letras = |l: &&str| l.chars().filter(|c| !c.is_whitespace()).count();
    if agulha.iter().map(letras).sum::<usize>() < MINIMO_DO_TRECHO {
        return false;
    }
    match agulha {
        [so] => palheiro.iter().any(|l| l.contains(so)),
        [primeira, meio @ .., ultima] => palheiro.windows(agulha.len()).any(|j| {
            j[0].ends_with(primeira)
                && j[1..j.len() - 1] == *meio
                && j[j.len() - 1].starts_with(ultima)
        }),
        [] => false,
    }
}

/// 54.7: confere a âncora (arquivo e linha) e a citação (evidência literal) de cada achado que
/// impede (maior ou bloqueador) e tem arquivo; detalhe e achado sem arquivo passam. A
/// evidência, linha a linha, tem de aparecer em sequência no arquivo do head ou no diff.
/// Devolve (mantidos, descartados) na ordem original.
pub fn ancorar(
    achados: Vec<Achado>,
    arquivos_mudados: &[String],
    diff: &str,
    conteudo: &dyn Fn(&str) -> Option<String>,
) -> (Vec<Achado>, Vec<(Achado, Recusa)>) {
    let linhas_diff: Vec<&str> = diff.lines().map(linha_limpa).collect();
    let (mut mantidos, mut descartados) = (Vec::new(), Vec::new());
    for a in achados {
        let Some(arquivo) = a
            .arquivo
            .as_deref()
            .filter(|_| a.gravidade >= Gravidade::Maior)
        else {
            mantidos.push(a);
            continue;
        };
        let texto = conteudo(arquivo);
        let linhas_arquivo: Vec<&str> = texto
            .as_deref()
            .unwrap_or("")
            .lines()
            .map(linha_limpa)
            .collect();
        let existe = texto.is_some() || arquivos_mudados.iter().any(|c| c == arquivo);
        let linha_ok = match (a.linha, &texto) {
            (Some(n), Some(_)) => n >= 1 && n as usize <= linhas_arquivo.len(),
            _ => true,
        };
        let evidencia: Vec<&str> = a
            .evidencia
            .lines()
            .map(linha_limpa)
            .filter(|l| !l.is_empty() && !l.starts_with("```"))
            .collect();
        let no_diff = em_sequencia(&evidencia, &linhas_diff);
        // Linha além do fim do head pode ser de linha removida: vale se a citação está no diff.
        let recusa = if !existe || (!linha_ok && !no_diff) {
            Some(Recusa::AncoraFalsa)
        } else if !evidencia.is_empty() && !no_diff && !em_sequencia(&evidencia, &linhas_arquivo) {
            Some(Recusa::CitacaoInexistente)
        } else {
            None
        };
        match recusa {
            Some(r) => descartados.push((a, r)),
            None => mantidos.push(a),
        }
    }
    (mantidos, descartados)
}

/// Formato pedido ao revisor (F50.10 + F58.13), para o fim do prompt de sistema.
pub const INSTRUCOES_FORMATO: &str = "Comece pelo erro: sem elogio, sem desculpa, sem resumo do PR. \
Gravidades: \"bloqueador\" (quebra, falha de segurança, perda de dados, teste que não testa), \
\"maior\" (erro provável ou regra do projeto violada), \"detalhe\" (o resto). \
Todo bloqueador precisa de arquivo, linha e evidência copiada exatamente do diff; sem isso ele conta como maior. \
Arquivo, linha e evidência são conferidos no código: achado maior ou bloqueador com linha que não existe ou citação que não está lá é descartado. \
Só no achado que NÃO deve impedir o PR (especulação, estilo, checagem defensiva de nulo ou baixa confiança), use gravidade \"detalhe\" e marque \"tipo\": \"speculative_what_if\", \"style_or_nit\", \"defensive_null_paranoia\" ou \"low_confidence\"; em bloqueador, ou em maior com citação, o tipo não vale nada. \
Se não conseguiu ler ou revisar o diff inteiro, responda {\"revisado\": false, \"achados\": []}. \
Responda só o JSON (depois da linha da árvore, se o pedido trouxer uma), neste formato: \
{\"revisado\": true, \"achados\": [{\"gravidade\": \"bloqueador|maior|detalhe\", \"arquivo\": \"caminho\", \"linha\": 12, \"evidencia\": \"trecho do diff\", \"texto\": \"o problema em uma frase\", \"tipo\": \"opcional\"}], \"resolvidos\": [\"id de achado anterior que este commit corrigiu\"]}";

#[cfg(test)]
mod testes {
    use super::*;

    fn ach(g: Gravidade, arq: &str, l: u32, ev: &str, txt: &str) -> Achado {
        Achado {
            gravidade: g,
            arquivo: Some(arq.into()),
            linha: Some(l),
            evidencia: ev.into(),
            texto: txt.into(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    fn revisado(l: Leitura) -> Vec<Achado> {
        match l {
            Leitura::Revisado { achados, .. } => achados,
            outra => panic!("esperava revisado: {outra:?}"),
        }
    }

    fn motivo(l: Leitura) -> String {
        match l {
            Leitura::NaoRevisado { motivo } => motivo,
            outra => panic!("esperava não revisado: {outra:?}"),
        }
    }

    #[test]
    fn cortada_nunca_conta_mesmo_com_json_completo() {
        let j = r#"{"revisado":true,"achados":[]}"#;
        assert_eq!(
            motivo(ler_resposta(j, Fim::Cortado)),
            "resposta cortada ou interrompida antes do fim"
        );
        assert_eq!(Fim::de_finish_reason(Some("content_filter")), Fim::Cortado);
        assert_eq!(Fim::de_finish_reason(Some("length")), Fim::Cortado);
        assert_eq!(Fim::de_finish_reason(Some("max_tokens")), Fim::Cortado);
        assert_eq!(Fim::de_finish_reason(Some("stop")), Fim::Completo);
        assert_eq!(Fim::de_finish_reason(None), Fim::Desconhecido);
    }

    #[test]
    fn vazia_nao_conta() {
        assert_eq!(
            motivo(ler_resposta("  \n ", Fim::Completo)),
            "resposta vazia"
        );
    }

    #[test]
    fn json_dentro_de_bloco_markdown() {
        let t = "Segue:\n```json\n{\"achados\":[{\"gravidade\":\"detalhe\",\"arquivo\":\"a.rs\",\"linha\":1,\"evidencia\":\"x\",\"texto\":\"y\"}]}\n```";
        assert_eq!(revisado(ler_resposta(t, Fim::Completo)).len(), 1);
    }

    #[test]
    fn fora_do_formato_nao_conta_e_nao_ecoa_tudo() {
        let lixo = format!("{{quebrado {}", "z".repeat(500));
        let m = motivo(ler_resposta(&lixo, Fim::Completo));
        assert!(m.starts_with("resposta fora do formato"), "{m}");
        assert!(m.matches('z').count() <= 80);
        let m = motivo(ler_resposta(r#"{"revisado":true}"#, Fim::Completo));
        assert!(m.contains("achados"), "{m}");
        let m = motivo(ler_resposta("tudo certo, aprovado!", Fim::Completo));
        assert!(m.starts_with("resposta fora do formato"), "{m}");
    }

    #[test]
    fn revisor_que_diz_que_nao_revisou() {
        let j = r#"{"revisado":false,"achados":[]}"#;
        assert_eq!(
            motivo(ler_resposta(j, Fim::Completo)),
            "o revisor disse que não revisou"
        );
    }

    #[test]
    fn fim_desconhecido_com_json_valido_conta() {
        let j = r#"{"achados":[],"resolvidos":["abc"]}"#;
        match ler_resposta(j, Fim::Desconhecido) {
            Leitura::Revisado {
                achados,
                resolvidos,
            } => {
                assert!(achados.is_empty());
                assert_eq!(resolvidos, vec!["abc".to_string()]);
            }
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn gravidade_desconhecida_nao_conta() {
        let j = r#"{"achados":[{"gravidade":"critico","arquivo":"a.rs","linha":1,"evidencia":"e","texto":"t"}]}"#;
        assert!(motivo(ler_resposta(j, Fim::Completo)).contains("gravidade desconhecida"));
    }

    #[test]
    fn bloqueador_sem_prova_vira_maior() {
        let sem_ev = r#"{"achados":[{"gravidade":"bloqueador","arquivo":"a.rs","linha":1,"evidencia":"  ","texto":"t"}]}"#;
        let sem_arq =
            r#"{"achados":[{"gravidade":"bloqueador","arquivo":"","evidencia":"e","texto":"t"}]}"#;
        for j in [sem_ev, sem_arq] {
            let a = revisado(ler_resposta(j, Fim::Completo));
            assert_eq!(a[0].gravidade, Gravidade::Maior);
            assert!(a[0].rebaixado);
        }
        let com_prova = r#"{"achados":[{"gravidade":"bloqueador","arquivo":"a.rs","linha":3,"evidencia":"x.unwrap()","texto":"t"}]}"#;
        let a = revisado(ler_resposta(com_prova, Fim::Completo));
        assert_eq!(a[0].gravidade, Gravidade::Bloqueador);
        assert!(!a[0].rebaixado);
        let maior = r#"{"achados":[{"gravidade":"maior","texto":"t"}]}"#;
        let a = revisado(ler_resposta(maior, Fim::Completo));
        assert_eq!(a[0].gravidade, Gravidade::Maior);
        assert!(!a[0].rebaixado);
    }

    #[test]
    fn textos_longos_sao_cortados_por_caractere() {
        let longo = "ç".repeat(2500);
        let j = format!(
            r#"{{"achados":[{{"gravidade":"detalhe","arquivo":"a.rs","evidencia":"{longo}","texto":"{longo}"}}]}}"#
        );
        let a = revisado(ler_resposta(&j, Fim::Completo));
        assert_eq!(a[0].texto.chars().count(), TETO_TEXTO);
        assert_eq!(a[0].evidencia.chars().count(), TETO_TEXTO);
    }

    #[test]
    fn mais_de_50_ficam_os_mais_graves() {
        let mut itens: Vec<String> = (0..60)
            .map(|i| {
                format!(r#"{{"gravidade":"detalhe","arquivo":"a.rs","linha":{i},"evidencia":"e","texto":"t{i}"}}"#)
            })
            .collect();
        itens.push(
            r#"{"gravidade":"bloqueador","arquivo":"b.rs","linha":1,"evidencia":"e","texto":"grave"}"#
                .into(),
        );
        let j = format!(r#"{{"achados":[{}]}}"#, itens.join(","));
        let a = revisado(ler_resposta(&j, Fim::Completo));
        assert_eq!(a.len(), 50);
        assert_eq!(a[0].texto, "grave");
        assert_eq!(a[1].texto, "t0");
    }

    #[test]
    fn id_ignora_linha_e_pontuacao_mas_nao_o_arquivo() {
        let a = ach(
            Gravidade::Maior,
            "src/a.rs",
            10,
            "e",
            "Falta tratar o erro!",
        );
        let b = ach(
            Gravidade::Maior,
            "src/a.rs",
            99,
            "e",
            "falta  tratar o erro",
        );
        let c = ach(
            Gravidade::Maior,
            "src/b.rs",
            10,
            "e",
            "Falta tratar o erro!",
        );
        assert_eq!(id(&a), id(&b));
        assert_ne!(id(&a), id(&c));
        assert_eq!(id(&a).len(), 16);
    }

    #[test]
    fn sintetizar_junta_o_mesmo_ponto_de_dois_revisores() {
        let a = ach(
            Gravidade::Maior,
            "src/x.rs",
            12,
            "curta",
            "erro de leitura do arquivo sem tratar",
        );
        let b = ach(
            Gravidade::Bloqueador,
            "src/x.rs",
            10,
            "evidência bem mais longa",
            "erro de leitura do arquivo sem tratar direito",
        );
        let s = sintetizar(&[("m-a".into(), vec![a]), ("m-b".into(), vec![b])]);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].gravidade, Gravidade::Bloqueador);
        assert_eq!(s[0].fontes, vec!["m-a".to_string(), "m-b".to_string()]);
        assert_eq!(s[0].evidencia, "evidência bem mais longa");
        assert_eq!(s[0].linha, Some(10));
    }

    /// Casos do teste real da 48.3: mesmo unwrap, linhas 451/452, textos diferentes.
    const EV_UNWRAP: &str = "let primeira = notas.first().unwrap();";
    const ARQ: &str = "crates/zylos-prs/src/licoes.rs";

    #[test]
    fn sintetizar_junta_mesma_evidencia_de_modelos_diferentes() {
        let opus = ach(Gravidade::Bloqueador, ARQ, 451, EV_UNWRAP,
            "unwrap() em código de produção viola a regra do projeto e entra em pânico com slice vazio; deve retornar erro via thiserror ou Option.");
        let astra = ach(
            Gravidade::Maior,
            ARQ,
            452,
            "let primeira =  notas.first().unwrap();",
            "unwrap entra em pânico",
        );
        let s = sintetizar(&[("opus".into(), vec![opus]), ("astra".into(), vec![astra])]);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].gravidade, Gravidade::Bloqueador);
        assert_eq!(s[0].fontes, vec!["opus".to_string(), "astra".to_string()]);
    }

    #[test]
    fn mesma_evidencia_do_mesmo_modelo_nao_junta() {
        let a = ach(
            Gravidade::Maior,
            ARQ,
            451,
            EV_UNWRAP,
            "unwrap entra em pânico",
        );
        let b = ach(
            Gravidade::Detalhe,
            ARQ,
            452,
            EV_UNWRAP,
            "nome ruim para a variável",
        );
        assert_eq!(sintetizar(&[("opus".into(), vec![a, b])]).len(), 2);
    }

    #[test]
    fn regra_de_sintaxe_junta_com_o_modelo_que_cita_o_nome() {
        let regra = ach(
            Gravidade::Detalhe,
            ARQ,
            451,
            EV_UNWRAP,
            "[unwrap-fora-de-teste] unwrap() fora de teste derruba o processo; trate o erro.",
        );
        let modelo = ach(
            Gravidade::Bloqueador,
            ARQ,
            452,
            "notas.first().unwrap()",
            "o `unwrap()` quebra com lista vazia",
        );
        let s = sintetizar(&[
            ("astra".into(), vec![modelo.clone()]),
            (crate::sintaxe::FONTE.into(), vec![regra.clone()]),
        ]);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].gravidade, Gravidade::Bloqueador);
        // Ordem inversa também junta.
        let s = sintetizar(&[
            (crate::sintaxe::FONTE.into(), vec![regra.clone()]),
            ("astra".into(), vec![modelo]),
        ]);
        assert_eq!(s.len(), 1);
        // Modelo que fala de outra coisa na mesma linha não junta.
        let outro = ach(
            Gravidade::Maior,
            ARQ,
            451,
            "x",
            "divisão por zero com lista vazia",
        );
        let s = sintetizar(&[
            (crate::sintaxe::FONTE.into(), vec![regra]),
            ("astra".into(), vec![outro]),
        ]);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn sintetizar_separa_pontos_diferentes_e_ordena() {
        let s = sintetizar(&[
            (
                "m1".into(),
                vec![
                    ach(Gravidade::Detalhe, "z.rs", 1, "e", "nome ruim"),
                    ach(Gravidade::Maior, "a.rs", 9, "e", "sem teste de erro"),
                ],
            ),
            (
                "m2".into(),
                vec![
                    ach(Gravidade::Bloqueador, "a.rs", 50, "e", "senha no log"),
                    ach(
                        Gravidade::Maior,
                        "a.rs",
                        2,
                        "e",
                        "outro problema sem relação",
                    ),
                ],
            ),
        ]);
        let ordem: Vec<_> = s.iter().map(|a| (a.gravidade, a.linha)).collect();
        assert_eq!(
            ordem,
            vec![
                (Gravidade::Bloqueador, Some(50)),
                (Gravidade::Maior, Some(2)),
                (Gravidade::Maior, Some(9)),
                (Gravidade::Detalhe, Some(1)),
            ]
        );
    }

    #[test]
    fn rebaixado_so_fica_se_ninguem_provou() {
        let mut fraco = ach(Gravidade::Maior, "a.rs", 1, "", "mesmo problema aqui");
        fraco.rebaixado = true;
        let firme = ach(Gravidade::Maior, "a.rs", 1, "prova", "mesmo problema aqui");
        let s = sintetizar(&[
            ("m1".into(), vec![fraco.clone()]),
            ("m2".into(), vec![firme]),
        ]);
        assert!(!s[0].rebaixado);
        let s = sintetizar(&[("m1".into(), vec![fraco])]);
        assert!(s[0].rebaixado);
    }

    #[test]
    fn impede_so_com_maior_ou_bloqueador() {
        assert!(impede(&[ach(Gravidade::Maior, "a", 1, "e", "t")]));
        assert!(!impede(&[ach(Gravidade::Detalhe, "a", 1, "e", "t")]));
        assert!(!impede(&[]));
    }

    #[test]
    fn conferir_arvore_aceita_o_hash_pedido() {
        let h = "a".repeat(40);
        let t = format!("arvore: {h}\n{{\"achados\":[]}}");
        assert_eq!(conferir_arvore(&t, &h).unwrap(), "{\"achados\":[]}");
        let t = format!("**Árvore: {}**\r\njson", h.to_uppercase());
        assert_eq!(conferir_arvore(&t, &h).unwrap(), "json");
        let t = format!("\n\n   `arvore: {h}`\nresto");
        assert_eq!(conferir_arvore(&t, &h).unwrap(), "resto");
        assert_eq!(conferir_arvore(&format!("arvore: {h}"), &h).unwrap(), "");
        assert_eq!(conferir_arvore("qualquer", "").unwrap(), "qualquer");
    }

    #[test]
    fn conferir_arvore_recusa_sem_linha_ou_com_outro_hash() {
        let h = "b".repeat(40);
        let m = conferir_arvore("{\"achados\":[]}", &h).unwrap_err();
        assert!(m.contains("não começa com a árvore"), "{m}");
        let outra = "c".repeat(40);
        let m = conferir_arvore(&format!("arvore: {outra}\nresto"), &h).unwrap_err();
        assert!(
            m.contains("outra árvore") && m.contains(&outra[..12]),
            "{m}"
        );
        assert!(!m.contains(&outra[..13]), "hash não é cortado: {m}");
    }

    #[test]
    fn resumo_corta_a_evidencia() {
        let a = ach(
            Gravidade::Bloqueador,
            "src/a.rs",
            12,
            &"e".repeat(150),
            "erro",
        );
        let r = resumo(&a);
        assert!(r.starts_with("[bloqueador] src/a.rs:12 — erro (evidência: "));
        assert_eq!(r.matches('e').count(), 80 + 3); // 80 da evidência + "bloqueador", "erro" e "evidência"
    }

    fn achado_texto(g: Gravidade, texto: &str) -> Achado {
        Achado {
            gravidade: g,
            arquivo: Some("a.rs".into()),
            linha: Some(1),
            evidencia: "x".into(),
            texto: texto.into(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    #[test]
    fn bajulacao_acha_elogio_e_desculpa_por_palavra_inteira() {
        assert_eq!(bajulacao("Ótimo trabalho!"), vec!["ótimo trabalho"]);
        assert_eq!(bajulacao("LGTM, looks good"), vec!["looks good", "lgtm"]);
        assert_eq!(bajulacao("Desculpe a demora"), vec!["desculpe"]);
        assert!(bajulacao("desculpabilidade do teste").is_empty());
        assert!(bajulacao("o código ficou otimo").is_empty());
    }

    #[test]
    fn termo_da_lista_geral_nao_sai_no_achado() {
        let lista = zylos_documentos::proibidos::Lista::ler("Fulana de Tal\n");
        let entrada = vec![
            ach(
                Gravidade::Bloqueador,
                "src/a.rs",
                1,
                "let x = 1;",
                "chave da FULANA de tal",
            ),
            ach(
                Gravidade::Maior,
                "src/a.rs",
                2,
                "let y = 2;",
                "falta conferir",
            ),
        ];
        let ficam = tirar_proibidos(entrada, &lista);
        assert_eq!(ficam.len(), 2);
        assert!(!ficam[0].texto.to_lowercase().contains("fulana"));
        assert_eq!(ficam[0].evidencia, "let x = 1;");
        assert_eq!(ficam[1].texto, "falta conferir");
    }

    #[test]
    fn tirar_bajulacao_tira_so_o_detalhe_elogioso() {
        let (ficam, termos) = tirar_bajulacao(vec![
            achado_texto(Gravidade::Detalhe, "Ótimo trabalho, parabéns!"),
            achado_texto(
                Gravidade::Detalhe,
                "Desculpe, mas falta testar o caso vazio",
            ),
            achado_texto(Gravidade::Maior, "great job, mas o erro é real"),
            achado_texto(Gravidade::Detalhe, "renomear variável para clareza"),
        ]);
        assert_eq!(ficam.len(), 3);
        assert_eq!(ficam[0].texto, "falta testar o caso vazio");
        assert_eq!(ficam[1].gravidade, Gravidade::Maior);
        assert_eq!(ficam[1].texto, "o erro é real");
        assert_eq!(termos, vec!["ótimo trabalho", "parabéns"]);
    }

    #[test]
    fn elogio_sai_do_texto_e_o_achado_fica() {
        for (veio, fica) in [
            (
                "Excelente trabalho na organização geral do módulo! O laço em `a.rs` não termina.",
                "O laço em `a.rs` não termina.",
            ),
            (
                "O laço não termina quando a lista é vazia. De resto, muito bem feito.",
                "O laço não termina quando a lista é vazia. De resto,",
            ),
            (
                "Ótimo trabalho mas a senha vai para o log",
                "a senha vai para o log",
            ),
            (
                "O texto do botão diz \"parabéns\" mesmo quando o pagamento falha",
                "O texto do botão diz \"parabéns\" mesmo quando o pagamento falha",
            ),
        ] {
            assert_eq!(sem_bajulacao(veio), fica);
        }
        let (ficam, _) = tirar_bajulacao(vec![achado_texto(Gravidade::Bloqueador, "Parabéns!")]);
        assert_eq!(ficam.len(), 1);
        assert!(!ficam[0].texto.contains("Parabéns"));
    }

    #[test]
    fn resposta_so_com_elogio_vira_revisao_sem_achados() {
        let r = r#"{"revisado": true, "achados": [{"gravidade": "detalhe", "arquivo": "a.rs",
            "linha": 1, "evidencia": "x", "texto": "Parabéns, bem feito!"}]}"#;
        match ler_resposta(r, Fim::Completo) {
            Leitura::Revisado { achados, .. } => assert!(achados.is_empty()),
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn instrucoes_proibem_elogio_e_desculpa() {
        assert!(INSTRUCOES_FORMATO.starts_with("Comece pelo erro: sem elogio, sem desculpa"));
    }

    #[test]
    fn ancorar_confere_arquivo_e_linha() {
        let arqs = ["src/a.rs".to_string()];
        let ler = |c: &str| (c == "src/a.rs").then(|| "a\nb\nc\n".to_string());
        let (m, d) = ancorar(
            vec![ach(Gravidade::Maior, "src/a.rs", 2, "b", "x")],
            &arqs,
            "",
            &ler,
        );
        assert_eq!((m.len(), d.len()), (1, 0));
        let (_, d) = ancorar(
            vec![ach(Gravidade::Maior, "src/nada.rs", 1, "b", "x")],
            &arqs,
            "",
            &ler,
        );
        assert_eq!(d[0].1, Recusa::AncoraFalsa);
        let (_, d) = ancorar(
            vec![ach(Gravidade::Bloqueador, "src/a.rs", 999, "b", "x")],
            &arqs,
            "",
            &ler,
        );
        assert_eq!(d[0].1, Recusa::AncoraFalsa);
    }

    #[test]
    fn ancorar_confere_a_citacao_no_arquivo_ou_no_diff() {
        let diff = "+    let x = 1;\n-let y = 2;\n let velho = 1;\n contexto\n";
        let arqs = ["src/a.rs".to_string()];
        let nada = |_: &str| None;
        for ev in [
            "let x = 1;",
            "+    let x = 1;",
            "let y = 2;",
            "```\nlet x = 1;\n```",
            // Só um pedaço da linha, e duas linhas começando no meio da primeira (defeito 83).
            "t velho = 1",
            "velho = 1;\n contexto",
        ] {
            let (m, _) = ancorar(
                vec![ach(Gravidade::Bloqueador, "src/a.rs", 1, ev, "x")],
                &arqs,
                diff,
                &nada,
            );
            assert_eq!(m.len(), 1, "{ev}");
        }
        let (_, d) = ancorar(
            vec![ach(Gravidade::Bloqueador, "src/a.rs", 1, "let z = 9;", "x")],
            &arqs,
            diff,
            &nada,
        );
        assert_eq!(d[0].1, Recusa::CitacaoInexistente);
        // Um pedaço curto demais está em todo lugar: não prova nada.
        let curto = vec![ach(Gravidade::Bloqueador, "src/a.rs", 1, "= 1;", "x")];
        let (_, d) = ancorar(curto, &arqs, diff, &nada);
        assert_eq!(d[0].1, Recusa::CitacaoInexistente);
        // Fora de ordem não vale.
        let (_, d) = ancorar(
            vec![ach(
                Gravidade::Maior,
                "src/a.rs",
                1,
                "contexto\nlet x = 1;",
                "x",
            )],
            &arqs,
            diff,
            &nada,
        );
        assert_eq!(d[0].1, Recusa::CitacaoInexistente);
    }

    #[test]
    fn ancorar_aceita_linha_removida_citada_no_diff() {
        let arqs = ["src/a.rs".to_string()];
        let ler = |_: &str| Some("a\n".to_string());
        let diff = "-let velho = 1;\n";
        let (m, _) = ancorar(
            vec![ach(
                Gravidade::Bloqueador,
                "src/a.rs",
                120,
                "let velho = 1;",
                "x",
            )],
            &arqs,
            diff,
            &ler,
        );
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn ancorar_deixa_passar_detalhe_e_maior_sem_evidencia() {
        let (m, d) = ancorar(
            vec![ach(Gravidade::Detalhe, "src/fora.rs", 999, "nada", "x")],
            &[],
            "",
            &|_| None,
        );
        assert_eq!((m.len(), d.len()), (1, 0));
        let arqs = ["src/a.rs".to_string()];
        let (m, _) = ancorar(
            vec![ach(Gravidade::Maior, "src/a.rs", 1, "", "x")],
            &arqs,
            "",
            &|_| None,
        );
        assert_eq!(m.len(), 1);
    }

    /// Defeito 124: o `tipo` só solta o maior que veio sem prova.
    #[test]
    fn tipo_do_revisor_so_rebaixa_maior_sem_prova() {
        let ler = |gravidade: &str, evidencia: &str| {
            let j = format!(
                r#"{{"achados":[{{"gravidade":"{gravidade}","arquivo":"a.rs","linha":1,"evidencia":"{evidencia}","texto":"t","tipo":"low_confidence"}}]}}"#
            );
            let a = revisado(ler_resposta(&j, Fim::Completo)).remove(0);
            (a.gravidade, a.rebaixado, a.recusa)
        };
        assert_eq!(ler("bloqueador", "e"), (Gravidade::Bloqueador, false, None));
        assert_eq!(ler("bloqueador", ""), (Gravidade::Maior, true, None));
        assert_eq!(ler("maior", "e"), (Gravidade::Maior, false, None));
        assert_eq!(
            ler("maior", ""),
            (Gravidade::Detalhe, false, Some(Recusa::LowConfidence))
        );
        assert_eq!(ler("detalhe", "e"), (Gravidade::Detalhe, false, None));
    }
}
