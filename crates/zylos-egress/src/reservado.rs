//! F110.4: o cliente que não sai do computador.
//!
//! A pessoa marca um cliente, e nenhum texto que o cita vai a modelo de fora: nem pelo principal,
//! nem por reserva, resumo, juiz, figura ou vetor de busca. A conferência fica no recibo de saída
//! ([`crate::recibo::antes_de_enviar`]), por onde todo pedido a modelo passa.
//!
//! O texto pode perder o nome no caminho: o juiz só lê a resposta, e o resumo pode dizer "o
//! cliente". Por isso a execução que leu algo do cliente fica fechada até o fim ([`na_execucao`]).
//!
//! O que não se reconhece: imagem ou texto do cliente sem nome, CPF, CNPJ, e-mail nem processo
//! dele, numa execução que ainda não leu nada que o cite.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

/// O que a pessoa lê quando só há modelo de fora.
pub const MOTIVO: &str = "esta conversa tem dados de um cliente que só pode ser lido por modelo \
deste computador, e este bot não tem um. Nada foi enviado. Ponha um modelo local neste bot \
(Ollama, LM Studio ou llama.cpp) ou desmarque o cliente no Caderno.";
/// O começo do [`MOTIVO`]: o erro do provedor pode chegar cortado.
const SINAL: &str = "esta conversa tem dados de um cliente que só pode ser lido por modelo";

/// Um jeito de citar um cliente: as palavras seguidas, sem acento e em minúsculas.
type Citacao = Vec<String>;

/// Por tenant, para um não desfazer a marca do outro. Na conferência valem todos: na dúvida, o
/// texto não sai.
static RESERVADOS: RwLock<Option<HashMap<String, Vec<Citacao>>>> = RwLock::new(None);

tokio::task_local! {
    static EXECUCAO: Arc<AtomicBool>;
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        _ => c,
    }
}

fn palavras(texto: &str) -> Vec<String> {
    // Num JSON, a quebra de linha antes do nome é `\n`, e o "n" ficaria colado nele.
    let texto = texto
        .replace("\\n", " ")
        .replace("\\r", " ")
        .replace("\\t", " ")
        .to_lowercase();
    texto
        // O til que vem separado da letra (NFD) some.
        .replace(|c: char| ('\u{300}'..='\u{36f}').contains(&c), "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| p.chars().map(sem_acento).collect())
        .collect()
}

/// Troca os clientes reservados de um tenant. Cada item é um nome, apelido, documento, e-mail ou
/// número de processo.
pub fn definir(tenant: &str, citacoes: &[String]) {
    let lista = separar(citacoes);
    let mut todos = RESERVADOS.write().unwrap_or_else(PoisonError::into_inner);
    todos
        .get_or_insert_default()
        .insert(tenant.to_string(), lista);
}

/// Soma aos clientes reservados de um tenant, sem tirar nenhum: para quando não se pôde ler tudo.
pub fn somar(tenant: &str, citacoes: &[String]) {
    let lista = separar(citacoes);
    let mut todos = RESERVADOS.write().unwrap_or_else(PoisonError::into_inner);
    let ja = todos
        .get_or_insert_default()
        .entry(tenant.to_string())
        .or_default();
    for c in lista {
        if !ja.contains(&c) {
            ja.push(c);
        }
    }
}

fn separar(citacoes: &[String]) -> Vec<Citacao> {
    let mut lista: Vec<Citacao> = citacoes.iter().map(|c| palavras(c)).collect();
    // Documento e processo também aparecem sem pontuação.
    lista.extend(citacoes.iter().filter_map(|c| {
        let digitos: String = c.chars().filter(char::is_ascii_digit).collect();
        (digitos.len() >= 11 && !c.contains(char::is_alphabetic)).then(|| vec![digitos])
    }));
    lista.retain(|c| !c.is_empty());
    lista
}

/// Há algum cliente reservado.
pub fn ha() -> bool {
    let todos = RESERVADOS.read().unwrap_or_else(PoisonError::into_inner);
    todos
        .as_ref()
        .is_some_and(|t| t.values().any(|l| !l.is_empty()))
}

/// O texto cita um cliente reservado.
pub fn cita(texto: &str) -> bool {
    if !ha() {
        return false;
    }
    let todos = RESERVADOS.read().unwrap_or_else(PoisonError::into_inner);
    let Some(todos) = todos.as_ref() else {
        return false;
    };
    let texto = palavras(texto);
    todos
        .values()
        .flatten()
        .any(|c| texto.windows(c.len()).any(|j| j == c.as_slice()))
}

/// Roda `f` como uma execução. `fechada` guarda se ela já leu algo de um cliente reservado, e
/// continua valendo depois que `f` termina.
pub async fn na_execucao<F: Future>(fechada: Arc<AtomicBool>, f: F) -> F::Output {
    EXECUCAO.scope(fechada, f).await
}

/// Confere um texto antes de máscaras e cortes. `true`: daqui em diante, só modelo local.
pub fn conferir(texto: &str) -> bool {
    conferir_com(|| texto.to_string())
}

/// Como [`conferir`], montando o texto só se houver o que procurar nele.
pub fn conferir_com(texto: impl FnOnce() -> String) -> bool {
    if fechada() {
        return true;
    }
    let citou = ha() && cita(&texto());
    if citou {
        fechar();
    }
    citou
}

/// Fecha a execução de agora: ela recebeu algo de um cliente reservado por outro caminho.
pub fn fechar() {
    let _ = EXECUCAO.try_with(|f| f.store(true, Ordering::Relaxed));
}

/// A execução de agora já leu algo de um cliente reservado.
pub fn fechada() -> bool {
    EXECUCAO
        .try_with(|f| f.load(Ordering::Relaxed))
        .unwrap_or(false)
}

/// Se o erro é desta trava, e não do provedor.
pub fn e_desta_trava(erro: &str) -> bool {
    erro.contains(SINAL)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::recibo::{
        antes_de_enviar, Bloqueio, Consentimento, Destino, LivroMemoria, TipoDestino,
    };

    fn sair(url: &str, corpo: &str) -> Result<(), Bloqueio> {
        antes_de_enviar(
            &mut LivroMemoria::default(),
            &Destino::de_url(TipoDestino::ProvedorIa, url),
            corpo.as_bytes(),
            Consentimento::Configuracao { chave: "t".into() },
        )
        .map(drop)
    }

    #[test]
    fn somar_nao_tira_o_que_ja_valia() {
        let t = "reservado-somar";
        definir(t, &["Ibirapuitã".into(), "04.252.011/0001-10".into()]);
        for _ in 0..2 {
            somar(t, &["Ibirapuitã".into(), "Jaguariaíva".into()]);
        }
        assert!(cita("pague 04252011000110") && cita("a Jaguariaiva ligou"));
        // Nome, documento com e sem pontuação, e o nome novo.
        assert_eq!(RESERVADOS.read().unwrap().as_ref().unwrap()[t].len(), 4);
        definir(t, &[]);
    }

    #[tokio::test]
    async fn o_que_cita_nao_sai_e_a_execucao_fecha() {
        assert!(MOTIVO.starts_with(SINAL));
        const FORA: &str = "https://modelo.exemplo/v1";
        let t = "reservado-teste";
        definir(
            t,
            &[
                "Quíxara Têxtil".into(),
                "529.982.247-25".into(),
                "fin@quixara.exemplo".into(),
            ],
        );
        for corpo in [
            r#"{"texto":"linha\nQUIXARA  textil deve"}"#,
            "CPF 52998224725",
            "CPF 529.982.247-25",
            "para fin@quixara.exemplo",
        ] {
            assert!(
                matches!(sair(FORA, corpo), Err(Bloqueio::ClienteReservado(_))),
                "{corpo}"
            );
            assert!(sair("http://localhost:11434/v1", corpo).is_ok());
        }
        for livre in ["Quixara", "têxtil quíxara", "529.982.247", "nada"] {
            assert!(sair(FORA, livre).is_ok(), "{livre}");
        }
        // Depois de ler o nome, nem o que não o traz sai desta execução. Outra segue livre.
        let fechou = Arc::new(AtomicBool::new(false));
        na_execucao(fechou.clone(), async {
            assert!(!conferir("nada"));
            assert!(sair(FORA, "o valor é 5 mil").is_ok());
            assert!(conferir("a Quíxara Têxtil deve 5 mil"));
            assert!(sair(FORA, "o valor é 5 mil").is_err());
            assert!(sair("http://127.0.0.1:1234/v1", "o valor é 5 mil").is_ok());
        })
        .await;
        assert!(fechou.load(Ordering::Relaxed) && !fechada());
        assert!(sair(FORA, "o valor é 5 mil").is_ok());
        definir(t, &[]);
        assert!(sair(FORA, "Quíxara Têxtil").is_ok());
    }
}
