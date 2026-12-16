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
        achados.push(Achado {
            gravidade: if rebaixado {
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

/// Tira os achados Detalhe que são só elogio ou desculpa (sobram menos de
/// [`PALAVRAS_DE_ACHADO`] palavras sem os termos); Maior e Bloqueador ficam sempre.
/// Devolve os achados que ficaram e os termos achados nos que saíram.
pub fn tirar_bajulacao(achados: Vec<Achado>) -> (Vec<Achado>, Vec<&'static str>) {
    let mut termos: Vec<&'static str> = Vec::new();
    let mut ficam = Vec::with_capacity(achados.len());
    for a in achados {
        let achou = if a.gravidade == Gravidade::Detalhe {
            bajulacao(&a.texto)
        } else {
            Vec::new()
        };
        if achou.is_empty() || palavras_sem(&a.texto, &achou) >= PALAVRAS_DE_ACHADO {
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

/// Formato pedido ao revisor (F50.10 + F58.13), para o fim do prompt de sistema.
pub const INSTRUCOES_FORMATO: &str = "Comece pelo erro: sem elogio, sem desculpa, sem resumo do PR. \
Gravidades: \"bloqueador\" (quebra, falha de segurança, perda de dados, teste que não testa), \
\"maior\" (erro provável ou regra do projeto violada), \"detalhe\" (o resto). \
Todo bloqueador precisa de arquivo, linha e evidência copiada exatamente do diff; sem isso ele conta como maior. \
Se não conseguiu ler ou revisar o diff inteiro, responda {\"revisado\": false, \"achados\": []}. \
Responda só o JSON, neste formato: \
{\"revisado\": true, \"achados\": [{\"gravidade\": \"bloqueador|maior|detalhe\", \"arquivo\": \"caminho\", \"linha\": 12, \"evidencia\": \"trecho do diff\", \"texto\": \"o problema em uma frase\"}], \"resolvidos\": [\"id de achado anterior que este commit corrigiu\"]}";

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
        assert!(ficam[0].texto.starts_with("Desculpe"));
        assert_eq!(ficam[1].gravidade, Gravidade::Maior);
        assert_eq!(termos, vec!["ótimo trabalho", "parabéns"]);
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
}
