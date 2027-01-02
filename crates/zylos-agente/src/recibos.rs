//! Recibos de execução de ferramenta (F35.1, ideia dos recibos HMAC do ZeroClaw).
//!
//! Cada resultado de ferramenta sai com um recibo: HMAC-SHA256, com uma chave só desta
//! execução (derivada da chave da instalação e do id da execução), sobre a execução, a
//! chamada, o nome da ferramenta, o hash dos argumentos e o hash do resultado. O modelo vê o
//! recibo curto (`r-1a2b3c4d`) no fim do resultado e pode citá-lo.
//!
//! [`verificar`] confere a execução inteira e marca:
//! - resultado de ferramenta sem recibo (forjado no histórico ou colado de outra execução);
//! - resultado alterado depois de assinado;
//! - citação `r-xxxxxxxx` que não bate com nenhum recibo válido (o modelo inventou);
//! - resposta final que cita uma ferramenta que não rodou nesta execução.
//!
//! O juiz por evidência da 32.3 usa este relatório como prova de que um resultado veio de
//! uma ferramenta de verdade.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::Execucao;

type HmacSha256 = Hmac<Sha256>;

/// Começo da parte de texto que leva o recibo, nofim de cada resultado.
pub const MARCA: &str = "recibo zylos: ";
/// Versão do formato assinado.
const VERSAO: &str = "zylos-recibo-v1";
/// Versão canônica: campos em JSON ordenado, sem ambiguidade de separador.
const VERSAO_CANONICA: u8 = 2;
/// Versão canônica com o digest do fato no livro (F39.58).
const VERSAO_FATO: u8 = 3;

/// A chave da instalação (32 bytes). Nunca sai do processo nem vai para o banco.
#[derive(Clone)]
pub struct ChaveRecibos([u8; 32]);

impl std::fmt::Debug for ChaveRecibos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ChaveRecibos(..)")
    }
}

impl ChaveRecibos {
    pub fn de_bytes(b: [u8; 32]) -> Self {
        ChaveRecibos(b)
    }

    /// Chave nova, sorteada pelo sistema operacional.
    pub fn aleatoria() -> Self {
        use rand::RngCore;
        let mut b = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut b);
        ChaveRecibos(b)
    }

    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// A chave desta execução: um recibo de outra execução não vale aqui.
    fn da_execucao(&self, execucao_id: &str) -> HmacSha256 {
        let mut m = <HmacSha256 as Mac>::new_from_slice(&self.0).expect("HMAC aceita 32 bytes");
        m.update(VERSAO.as_bytes());
        m.update(b"|");
        m.update(execucao_id.as_bytes());
        let derivada = m.finalize().into_bytes();
        <HmacSha256 as Mac>::new_from_slice(&derivada).expect("HMAC aceita 32 bytes")
    }
}

/// O recibo de uma chamada de ferramenta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recibo {
    pub id_chamada: String,
    pub nome: String,
    pub argumentos_sha256: String,
    pub resultado_sha256: String,
    pub erro: bool,
    pub em: DateTime<Utc>,
    /// HMAC-SHA256 em hexadecimal.
    pub mac: String,
    /// 1 = formato antigo com `|`; 2 = canônico. Recibos antigos não têm o campo.
    #[serde(default = "versao_antiga")]
    pub versao: u8,
    /// Digest do fato no livro (F39.58); `None` quando a chamada não foi ao livro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fato: Option<String>,
}

fn versao_antiga() -> u8 {
    1
}

impl Recibo {
    /// O que o modelo vê e cita: `r-` e os 8 primeiros dígitos do HMAC.
    pub fn curto(&self) -> String {
        format!("r-{}", &self.mac[..8.min(self.mac.len())])
    }
}

fn sha256_hex(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

fn hash_argumentos(versao: u8, args: &Value) -> String {
    match versao {
        2 | 3 => crate::governanca::hash_canonico(args),
        _ => sha256_hex(args.to_string().as_bytes()),
    }
}

fn hash_resultado(partes: &[Parte]) -> String {
    sha256_hex(&serde_json::to_vec(partes).unwrap_or_default())
}

fn mensagem(execucao_id: &str, r: &Recibo) -> Option<String> {
    match r.versao {
        1 => Some(format!(
            "{}|{}|{}|{}|{}|{}|{}",
            execucao_id,
            r.id_chamada,
            r.nome,
            r.argumentos_sha256,
            r.resultado_sha256,
            r.erro,
            r.em.to_rfc3339()
        )),
        2 | 3 => {
            let mut campos = serde_json::json!({
            "versao": r.versao,
            "execucao": execucao_id,
            "id_chamada": r.id_chamada,
            "nome": r.nome,
            "argumentos_sha256": r.argumentos_sha256,
            "resultado_sha256": r.resultado_sha256,
            "erro": r.erro,
            "em": r.em.to_rfc3339(),
            });
            if r.versao == VERSAO_FATO {
                campos["fato"] = r
                    .fato
                    .clone()
                    .map(serde_json::Value::String)
                    .unwrap_or(serde_json::Value::Null);
            }
            Some(crate::governanca::hash_canonico(&campos))
        }
        _ => None,
    }
}

fn campos_limpos(execucao_id: &str, r: &Recibo) -> bool {
    [execucao_id, r.id_chamada.as_str(), r.nome.as_str()]
        .iter()
        .all(|s| !s.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0))
}

/// Assina o resultado (`partes`, sem a parte do recibo) de uma chamada.
pub fn assinar(
    chave: &ChaveRecibos,
    execucao_id: &str,
    id_chamada: &str,
    nome: &str,
    argumentos: &Value,
    partes: &[Parte],
    erro: bool,
) -> Recibo {
    com_mac(
        chave,
        execucao_id,
        Recibo {
            id_chamada: id_chamada.into(),
            nome: nome.into(),
            argumentos_sha256: hash_argumentos(VERSAO_CANONICA, argumentos),
            resultado_sha256: hash_resultado(partes),
            erro,
            em: Utc::now(),
            mac: String::new(),
            versao: VERSAO_CANONICA,
            fato: None,
        },
    )
}

fn com_mac(chave: &ChaveRecibos, execucao_id: &str, mut r: Recibo) -> Recibo {
    if r.versao != 1 && !campos_limpos(execucao_id, &r) {
        tracing::warn!("recibo com campo sujo: mac vazio");
        r.mac = String::new();
        return r;
    }
    let Some(texto) = mensagem(execucao_id, &r) else {
        r.mac = String::new();
        return r;
    };
    let mut m = chave.da_execucao(execucao_id);
    m.update(texto.as_bytes());
    r.mac = hex::encode(m.finalize().into_bytes());
    r
}

/// Assina de novo um recibo já conferido, acrescentando o digest do fato do livro (F39.58).
/// Devolve o recibo versão 3; se o recibo não confere, devolve-o como veio.
pub fn com_fato(chave: &ChaveRecibos, execucao_id: &str, r: Recibo, fato: String) -> Recibo {
    if !mac_valido(chave, execucao_id, &r) {
        return r;
    }
    com_mac(
        chave,
        execucao_id,
        Recibo {
            versao: VERSAO_FATO,
            fato: Some(fato),
            ..r
        },
    )
}

/// Junta um aviso do zylos a um resultado já assinado, antes do recibo, e assina de novo. Só
/// quando o recibo ainda confere (`None` se não): um resultado alterado não ganha recibo novo.
pub fn com_aviso(
    chave: &ChaveRecibos,
    execucao_id: &str,
    r: &Recibo,
    partes: &mut Vec<Parte>,
    aviso: &str,
) -> Option<Recibo> {
    let (recibo, corpo) = partes.split_last()?;
    if *recibo != parte(r)
        || !mac_valido(chave, execucao_id, r)
        || r.resultado_sha256 != hash_resultado(corpo)
    {
        return None;
    }
    partes.pop();
    partes.push(Parte::texto(aviso));
    let novo = com_mac(
        chave,
        execucao_id,
        Recibo {
            resultado_sha256: hash_resultado(partes),
            ..r.clone()
        },
    );
    partes.push(parte(&novo));
    Some(novo)
}

/// O HMAC do recibo confere (comparação em tempo constante)?
pub fn mac_valido(chave: &ChaveRecibos, execucao_id: &str, r: &Recibo) -> bool {
    if r.versao != 1 && !campos_limpos(execucao_id, r) {
        return false;
    }
    let Some(texto) = mensagem(execucao_id, r) else {
        return false;
    };
    let Ok(esperado) = hex::decode(&r.mac) else {
        return false;
    };
    let mut m = chave.da_execucao(execucao_id);
    m.update(texto.as_bytes());
    m.verify_slice(&esperado).is_ok()
}

/// A parte de texto que leva o recibo, para pôr no fim do resultado.
pub fn parte(r: &Recibo) -> Parte {
    Parte::texto(format!("{MARCA}{}", r.curto()))
}

/// Por que a verificação marcou a execução.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Marca {
    /// Resultado de ferramenta no histórico sem recibo desta execução.
    SemRecibo { id_chamada: String },
    /// Havia recibo, mas o resultado, os argumentos ou o próprio recibo mudaram.
    Alterado { id_chamada: String },
    /// O modelo citou `r-xxxxxxxx` que não bate com nenhum recibo válido.
    CitacaoInventada { citacao: String },
    /// A resposta final cita uma ferramenta que não rodou nesta execução.
    FerramentaQueNaoRodou { nome: String },
    /// F45.6: a resposta final cita entre aspas um trecho que não está, palavra por palavra,
    /// no resultado do recibo que ela aponta. `citacao` vem cortada em 120 caracteres.
    CitacaoNaoLiteral {
        recibo: String,
        citacao: String,
        motivo: String,
    },
}

/// Resultado de [`verificar`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relatorio {
    /// Resultados de ferramenta conferidos.
    pub resultados: u32,
    /// Com recibo válido.
    pub validos: u32,
    /// Resultados antigos que a compactação apagou ou resumiu (não dá para conferir).
    pub compactados: u32,
    pub marcas: Vec<Marca>,
    /// F58.2: afrouxamentos ligados nesta execução.
    #[serde(default)]
    pub contaminacoes: Vec<crate::contaminacoes::Contaminacao>,
    /// 63.4: frases da resposta final que citam um recibo mas não batem com o resultado
    /// citado (número que não está lá ou quase nenhum termo em comum). Só aviso: não marca
    /// a execução, porque a frase pode resumir o resultado com outras palavras.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sem_apoio: Vec<SemApoio>,
}

/// 63.4: uma frase da resposta final sem apoio no resultado que ela cita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemApoio {
    pub citacao: String,
    pub frase: String,
    pub motivo: String,
}

impl Relatorio {
    /// Há algum resultado sem prova de que veio de uma ferramenta.
    pub fn marcado(&self) -> bool {
        !self.marcas.is_empty()
    }

    /// Selo verde: tudo com prova e nada afrouxado (F58.2).
    pub fn selo_verde(&self) -> bool {
        !self.marcado() && crate::contaminacoes::selo_verde(&self.contaminacoes)
    }
}

/// Frases de uma linha: corta em `.`, `!` ou `?` seguidos de espaço ou do fim (um `3.5` ou
/// `1.500` não corta).
fn frases(linha: &str) -> Vec<&str> {
    let mut v = Vec::new();
    let mut inicio = 0;
    let mut it = linha.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if matches!(c, '.' | '!' | '?') && it.peek().is_none_or(|(_, p)| p.is_whitespace()) {
            let fim = i + c.len_utf8();
            v.push(&linha[inicio..fim]);
            inicio = fim;
        }
    }
    if inicio < linha.len() {
        v.push(&linha[inicio..]);
    }
    v
}

/// Tira só o marcador de lista do começo (`1. `, `2) `, `- `, `* `, `• `); um número que é
/// parte da frase fica.
fn sem_marcador_de_lista(t: &str) -> &str {
    let t = t.trim_start();
    let digitos = t.chars().take_while(char::is_ascii_digit).count();
    let resto = &t[digitos..];
    if (1..=3).contains(&digitos) {
        if let Some(r) = resto.strip_prefix(['.', ')']) {
            if r.starts_with(' ') {
                return r.trim_start();
            }
        }
    }
    for m in ["- ", "* ", "• "] {
        if let Some(r) = t.strip_prefix(m) {
            return r.trim_start();
        }
    }
    t
}

/// 63.4: cada frase da resposta que cita recibos válidos é conferida contra o texto dos
/// resultados citados ([`zylos_verification::citacao::conferir`], como inferida).
fn sem_apoio(resposta: &str, textos: &BTreeMap<String, String>) -> Vec<SemApoio> {
    let mut v = Vec::new();
    for frase in resposta
        .lines()
        .flat_map(frases)
        .map(str::trim)
        .filter(|f| !f.is_empty())
    {
        let citadas: Vec<String> = citacoes(frase)
            .into_iter()
            .filter(|c| textos.contains_key(c))
            .collect();
        if citadas.is_empty() {
            continue;
        }
        // A afirmação sem as próprias citações e sem o marcador de lista do começo.
        let mut afirmacao = frase.to_string();
        for c in &citadas {
            afirmacao = afirmacao.replace(c.as_str(), " ");
        }
        let afirmacao = sem_marcador_de_lista(&afirmacao);
        let trecho: String = citadas
            .iter()
            .filter_map(|c| textos.get(c))
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        if let Err(r) = zylos_verification::citacao::conferir(
            afirmacao,
            &trecho,
            zylos_verification::citacao::Origem::Inferido,
        ) {
            let motivo = match r {
                zylos_verification::citacao::Reprovacao::NumeroForaDoTrecho(n) => {
                    format!("número(s) fora do resultado citado: {}", n.join(", "))
                }
                zylos_verification::citacao::Reprovacao::PoucaSobreposicao { fracao, piso } => {
                    format!(
                        "só {:.0}% dos termos estão no resultado (piso {:.0}%)",
                        fracao * 100.0,
                        piso * 100.0
                    )
                }
            };
            v.push(SemApoio {
                citacao: citadas.join(","),
                frase: frase.chars().take(200).collect(),
                motivo,
            });
        }
    }
    v
}

fn citacoes(texto: &str) -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    let b = texto.as_bytes();
    let mut i = 0;
    while i + 10 <= b.len() {
        if b[i] == b'r'
            && b[i + 1] == b'-'
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
            && b[i + 2..i + 10].iter().all(|c| c.is_ascii_hexdigit())
            && b.get(i + 10).is_none_or(|c| !c.is_ascii_alphanumeric())
        {
            v.insert(String::from_utf8_lossy(&b[i..i + 10]).to_lowercase());
            i += 10;
        } else {
            i += 1;
        }
    }
    v
}

/// Resultado que o próprio zylos tirou ou cortou sem guardar o original (compactação ou
/// encurtamento sem dobra): não há com o que conferir o texto, só o recibo da chamada.
fn compactado(partes: &[Parte]) -> bool {
    matches!(partes, [Parte::Texto { texto }]
        if texto.starts_with("[resultado antigo removido")
            || texto.starts_with("[resumo dos resultados antigos]"))
        || partes
            .iter()
            .any(|p| matches!(p, Parte::Texto { texto } if crate::economia::foi_encurtado(texto)))
}

/// Confere a execução. `ferramentas` são os nomes das ferramentas registradas (para achar
/// citação de ferramenta que não rodou na resposta final).
pub fn verificar<'a>(
    chave: &ChaveRecibos,
    e: &Execucao,
    ferramentas: impl IntoIterator<Item = &'a str>,
) -> Relatorio {
    let mut rel = Relatorio {
        contaminacoes: e.contaminacoes.clone(),
        ..Default::default()
    };
    // Argumentos de cada chamada, como o modelo pediu.
    let mut args: BTreeMap<&str, &Value> = BTreeMap::new();
    for m in &e.mensagens {
        if let Mensagem::Assistente { chamadas, .. } = m {
            for c in chamadas {
                args.insert(c.id.as_str(), &c.argumentos);
            }
        }
    }
    let mut validos: Vec<&Recibo> = Vec::new();
    // F45.6: o texto de cada resultado com recibo válido, para conferir citação literal.
    let mut fontes: BTreeMap<String, String> = BTreeMap::new();
    let mut textos: BTreeMap<String, String> = BTreeMap::new();
    for m in &e.mensagens {
        let Mensagem::ResultadoFerramenta {
            id_chamada, partes, ..
        } = m
        else {
            continue;
        };
        rel.resultados += 1;
        // Dobrado ou encurtado pelo próprio zylos: confere o original que a dobra guardou.
        let partes = e
            .dobras
            .original_do_resultado(id_chamada, partes)
            .unwrap_or(partes);
        if compactado(partes) {
            // A compactação apaga o resultado mas o recibo fica: sem recibo válido desta
            // chamada, a "compactação" é texto forjado com a marca (red-team, F58.15).
            let recibo = e.recibos.get(id_chamada).filter(|r| {
                mac_valido(chave, &e.id, r)
                    && r.id_chamada == *id_chamada
                    && args
                        .get(id_chamada.as_str())
                        .is_some_and(|a| hash_argumentos(r.versao, a) == r.argumentos_sha256)
            });
            if let Some(r) = recibo {
                rel.compactados += 1;
                // Citar um resultado que depois saiu da conversa não é citação inventada.
                validos.push(r);
            } else {
                rel.marcas.push(Marca::SemRecibo {
                    id_chamada: id_chamada.clone(),
                });
            }
            continue;
        }
        let (corpo, curto) = match partes.split_last() {
            Some((Parte::Texto { texto }, resto)) if texto.starts_with(MARCA) => {
                (resto, Some(texto[MARCA.len()..].trim().to_string()))
            }
            _ => (partes, None),
        };
        let Some(r) = e.recibos.get(id_chamada) else {
            rel.marcas.push(Marca::SemRecibo {
                id_chamada: id_chamada.clone(),
            });
            continue;
        };
        let ok = mac_valido(chave, &e.id, r)
            && r.id_chamada == *id_chamada
            && curto.as_deref() == Some(r.curto().as_str())
            && r.resultado_sha256 == hash_resultado(corpo)
            && args
                .get(id_chamada.as_str())
                .is_some_and(|a| hash_argumentos(r.versao, a) == r.argumentos_sha256);
        if ok {
            rel.validos += 1;
            let texto: String = corpo
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            textos.insert(r.curto(), texto);
            validos.push(r);
            fontes.insert(r.curto(), texto_das_partes(corpo));
        } else {
            rel.marcas.push(Marca::Alterado {
                id_chamada: id_chamada.clone(),
            });
        }
    }
    // Citações: em tudo que o modelo escreveu.
    let validos_curtos: BTreeSet<String> = validos.iter().map(|r| r.curto()).collect();
    let mut escrito = String::new();
    for m in &e.mensagens {
        if let Mensagem::Assistente { partes, .. } = m {
            for p in partes {
                if let Parte::Texto { texto } = p {
                    escrito.push_str(texto);
                    escrito.push('\n');
                }
            }
        }
    }
    if let Some(r) = &e.resposta {
        escrito.push_str(r);
    }
    for c in citacoes(&escrito) {
        if !validos_curtos.contains(&c) {
            rel.marcas.push(Marca::CitacaoInventada { citacao: c });
        }
    }
    if let Some(resposta) = &e.resposta {
        rel.sem_apoio = sem_apoio(resposta, &textos);
    }
    // Ferramenta citada na resposta final sem ter rodado.
    // Conta também a que rodou e depois foi compactada (o recibo continua válido).
    let rodaram: BTreeSet<&str> = e
        .recibos
        .values()
        .filter(|r| mac_valido(chave, &e.id, r))
        .map(|r| r.nome.as_str())
        .collect();
    if let Some(resposta) = &e.resposta {
        let mut vistas = BTreeSet::new();
        for nome in ferramentas {
            if !nome.contains('.')
                || nome.starts_with("humano.")
                || nome.starts_with("plano.")
                || rodaram.contains(nome)
            {
                continue;
            }
            let apelido = nome.replace('.', "__");
            if (resposta.contains(nome) || resposta.contains(&apelido)) && vistas.insert(nome) {
                rel.marcas
                    .push(Marca::FerramentaQueNaoRodou { nome: nome.into() });
            }
        }
    }
    if let Some(resposta) = &e.resposta {
        rel.marcas.extend(citacoes_nao_literais(resposta, &fontes));
    }
    rel
}

fn texto_das_partes(partes: &[Parte]) -> String {
    let textos: Vec<&str> = partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect();
    textos.join("\n")
}

/// F45.6: citações da resposta final cujo recibo é válido mas o texto não está na fonte.
/// Recibo inválido já é `CitacaoInventada`; resultado compactado não tem fonte para conferir.
fn citacoes_nao_literais(resposta: &str, fontes: &BTreeMap<String, String>) -> Vec<Marca> {
    use crate::citacao_literal::{citacoes_com_recibo, conferir, Falha};
    let mut marcas = Vec::new();
    for (citacao, recibo) in citacoes_com_recibo(resposta) {
        let Some(fonte) = fontes.get(&recibo) else {
            continue;
        };
        let motivo = match conferir(fonte, &citacao) {
            Ok(()) => continue,
            Err(Falha::NaoEncontrada) => "não está na fonte".to_string(),
            Err(Falha::CorteTiraNegacao(palavra)) => format!("o corte tira a negação: {palavra}"),
        };
        marcas.push(Marca::CitacaoNaoLiteral {
            recibo,
            citacao: citacao.chars().take(120).collect(),
            motivo,
        });
    }
    marcas
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fato_trocado_depois_de_assinado_nao_confere() {
        let k = ChaveRecibos::aleatoria();
        let partes = vec![Parte::texto("2")];
        let r = assinar(
            &k,
            "e1",
            "c1",
            "matematica.calcular",
            &json!({"x": 1}),
            &partes,
            false,
        );
        let com = com_fato(&k, "e1", r, "fato:abc".into());
        assert_eq!(com.versao, 3);
        assert_eq!(com.fato.as_deref(), Some("fato:abc"));
        assert!(mac_valido(&k, "e1", &com));
        let mut trocado = com.clone();
        trocado.fato = Some("fato:def".into());
        assert!(!mac_valido(&k, "e1", &trocado));
        let mut sem = com.clone();
        sem.fato = None;
        assert!(!mac_valido(&k, "e1", &sem));
    }

    #[test]
    fn recibo_de_outra_execucao_nao_vale() {
        let k = ChaveRecibos::aleatoria();
        let partes = vec![Parte::texto("2")];
        let r = assinar(
            &k,
            "e1",
            "c1",
            "matematica.calcular",
            &json!({"x": 1}),
            &partes,
            false,
        );
        assert!(mac_valido(&k, "e1", &r));
        assert!(!mac_valido(&k, "e2", &r));
        assert!(!mac_valido(&ChaveRecibos::aleatoria(), "e1", &r));
        let mut mexido = r.clone();
        mexido.resultado_sha256 = sha256_hex(b"3");
        assert!(!mac_valido(&k, "e1", &mexido));
        assert!(r.curto().starts_with("r-") && r.curto().len() == 10);
    }

    #[test]
    fn acha_citacoes() {
        let c = citacoes(
            "veja [r-1a2b3c4d] e r-DEADBEEF, mas não xr-11111111 nem r-1234567 nem r-123456789",
        );
        assert_eq!(
            c.into_iter().collect::<Vec<_>>(),
            vec!["r-1a2b3c4d".to_string(), "r-deadbeef".to_string()]
        );
    }

    #[test]
    fn debug_nao_mostra_a_chave() {
        let k = ChaveRecibos::de_bytes([7; 32]);
        assert_eq!(format!("{k:?}"), "ChaveRecibos(..)");
    }
}

#[cfg(test)]
mod testes_63_4 {
    use super::*;

    #[test]
    fn frase_nao_corta_no_decimal_e_marcador_so_tira_lista() {
        assert_eq!(
            frases("custou 3.5 mil. Depois veio 1.500!"),
            vec!["custou 3.5 mil.", " Depois veio 1.500!"]
        );
        assert_eq!(sem_marcador_de_lista("1. Achei 7 itens"), "Achei 7 itens");
        assert_eq!(
            sem_marcador_de_lista("7 resultados vieram"),
            "7 resultados vieram"
        );
        assert_eq!(sem_marcador_de_lista("- 2 itens"), "2 itens");
    }

    #[test]
    fn numero_no_comeco_da_frase_conta() {
        let mut t = BTreeMap::new();
        t.insert(
            "r-0000abcd".to_string(),
            "3 resultados para rust".to_string(),
        );
        let v = sem_apoio("7 resultados para rust r-0000abcd.", &t);
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(sem_apoio("3 resultados para rust r-0000abcd.", &t).is_empty());
    }
}
