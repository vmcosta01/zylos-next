//! F52.5: juiz de "preso". Quando a medida local (sem modelo, F52.4) mostra espiral de
//! falhas, ou uma execução além do envelope do projeto repetindo falhas, um modelo julga um
//! RESUMO (nomes de ferramentas, comandos e erros normalizados; nunca conteúdo de arquivo nem
//! resultado de ferramenta) e diz se o agente gira em falso. Com certeza de
//! [`CERTEZA_MIN`] ou mais o laço manda UM recado curto ao modelo; se seguir preso, avisa a
//! pessoa. O juiz nunca para a execução sozinho, e entre um julgamento e outro espera cada vez
//! mais (backoff). Ideias do TokenEconomizer (Microsoft, MIT); nada copiado.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::assinaturas::normalizar_erro;
use crate::f52_estagnacao::{medir, Envelope};
use crate::tipos::{Execucao, TipoPasso};

/// Certeza mínima para o veredito valer.
pub const CERTEZA_MIN: f64 = 0.7;
/// Recados ao modelo por execução; depois deles, só aviso à pessoa.
pub const MAX_RECADOS: u32 = 1;
/// Passos de espera depois do primeiro julgamento (dobra a cada novo julgamento).
pub const PASSOS_ENTRE_JUIZES: u32 = 3;
/// Espera máxima entre julgamentos, em passos.
const ESPERA_MAXIMA: u32 = 48;
/// Chamadas de ferramenta que entram no resumo.
const ULTIMAS_CHAMADAS: usize = 30;
const COMANDO_MAX: usize = 80;
const MOTIVO_MAX: usize = 200;
const TEXTO_MAX: usize = 300;

/// Portão grátis: só abre em espiral, ou além do p90 do projeto com falhas repetidas.
pub fn portao_gratis(e: &Execucao, env: &Envelope) -> bool {
    let est = medir(e);
    est.espiral
        || env
            .p90
            .is_some_and(|p90| e.passos.len() as u32 > p90 && est.repetidas >= 2)
}

/// O que o resumo mostra de uma chamada: a 1ª linha do bash, ou só os nomes das chaves.
fn comando(nome: &str, args: &Value) -> String {
    if nome.starts_with("codigo.executar") {
        if let Some(c) = args["codigo"].as_str() {
            // Só o programa e o primeiro argumento: basta para ver a repetição e não leva ao
            // juiz o resto da linha (cabeçalhos, tokens, variáveis).
            let linha = c
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            let mut partes = linha.split_whitespace().filter(|p| !p.contains('='));
            let curto: Vec<&str> = partes.by_ref().take(2).collect();
            let resto = if partes.next().is_some() { " …" } else { "" };
            return format!("{}{resto}", curto.join(" "))
                .chars()
                .take(COMANDO_MAX)
                .collect();
        }
    }
    let mut chaves: Vec<&str> = args
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    chaves.sort_unstable();
    chaves.join(", ")
}

/// O resumo que vai ao juiz (sem conteúdo de arquivo nem resultado de ferramenta).
pub fn resumo(e: &Execucao, env: &Envelope) -> String {
    let chamadas: Vec<&Value> = e
        .passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Ferramenta && p.detalhe["pai"].is_null())
        .map(|p| &p.detalhe)
        .collect();
    let inicio = chamadas.len().saturating_sub(ULTIMAS_CHAMADAS);
    let mut linhas: Vec<String> = chamadas[inicio..]
        .iter()
        .enumerate()
        .map(|(n, d)| {
            let nome = d["nome"].as_str().unwrap_or("?");
            let erro = d["erro"].as_bool().unwrap_or(false);
            let mut l = format!(
                "{}. {nome} [{}] {}",
                inicio + n + 1,
                if erro { "erro" } else { "ok" },
                comando(nome, &d["argumentos"])
            );
            if let Some(t) = d["erro_texto"].as_str().filter(|_| erro) {
                l.push_str(" — ");
                l.push_str(&normalizar_erro(t));
            }
            l
        })
        .collect();
    let est = medir(e);
    linhas.push(format!(
        "falhas: {}, repetidas: {}, edições: {}",
        est.falhas, est.repetidas, est.edicoes
    ));
    if let Some(p90) = env.p90 {
        linhas.push(format!(
            "execuções que dão certo aqui terminam em ~{p90} passos; esta está em {}",
            e.passos.len()
        ));
    }
    linhas.join("\n")
}

/// O pedido ao juiz: só um JSON com o veredito.
pub fn pergunta(resumo: &str) -> String {
    format!(
        "Você julga se um agente está preso. Abaixo, o RESUMO da execução (só nomes de \
         ferramentas, comandos e erros normalizados).\n\n{resumo}\n\n\
         \"Preso\" é repetir a mesma abordagem sem progresso. Trabalho difícil com erros \
         DIFERENTES a cada tentativa NÃO é preso. Na dúvida, preso=false.\n\n\
         Responda SÓ um JSON: {{\"preso\": true|false, \"certeza\": 0.0 a 1.0, \
         \"motivo\": \"<o padrão em até 20 palavras>\"}}"
    )
}

/// O veredito do juiz.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Veredito {
    pub preso: bool,
    pub certeza: f64,
    pub motivo: String,
}

/// Lê o veredito de um texto (aceita texto em volta e cercas ```json); inválido = `None`.
pub fn ler_veredito(texto: &str) -> Option<Veredito> {
    let ini = texto.find('{')?;
    let fim = texto.rfind('}')?;
    let mut v: Veredito = serde_json::from_str(texto.get(ini..=fim)?).ok()?;
    if !(0.0..=1.0).contains(&v.certeza) {
        return None;
    }
    v.motivo = v.motivo.chars().take(MOTIVO_MAX).collect();
    Some(v)
}

/// O que o laço faz com o veredito.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Acao {
    Nada,
    /// Nota curta ao modelo.
    Recado(String),
    /// Aviso à pessoa (a execução continua).
    AvisarPessoa(String),
}

/// O estado do juiz numa execução.
#[derive(Debug, Default, Clone)]
pub struct Juiz {
    pub recados: u32,
    pub proximo_passo: u32,
    pub chamadas: u32,
}

impl Juiz {
    pub fn pode_julgar(&self, passo_atual: u32) -> bool {
        passo_atual >= self.proximo_passo
    }

    /// Marca um julgamento e agenda o próximo: 3, 6, 12… passos depois (até 48).
    pub fn agendar(&mut self, passo_atual: u32) {
        self.chamadas = self.chamadas.saturating_add(1);
        let dobras = self.chamadas.saturating_sub(1).min(5);
        let espera = (PASSOS_ENTRE_JUIZES << dobras).min(ESPERA_MAXIMA);
        self.proximo_passo = passo_atual.saturating_add(espera);
    }

    /// A ação para o veredito: nada sem certeza; um recado; depois, aviso à pessoa.
    pub fn decidir(&mut self, v: Option<&Veredito>) -> Acao {
        match v {
            Some(v) if v.preso && v.certeza >= CERTEZA_MIN => {
                if self.recados < MAX_RECADOS {
                    self.recados += 1;
                    Acao::Recado(recado(&v.motivo))
                } else {
                    Acao::AvisarPessoa(aviso(&v.motivo))
                }
            }
            _ => Acao::Nada,
        }
    }
}

fn cortar(s: String) -> String {
    s.chars().take(TEXTO_MAX).collect()
}

/// O recado ao modelo: nomeia o padrão e pede outra abordagem, sem dar a solução nem mandar
/// parar.
pub fn recado(motivo: &str) -> String {
    cortar(format!(
        "[zylos] Você parece estar repetindo: {motivo}. Antes de tentar de novo, mude de \
         estratégia: leia o erro com atenção, confira uma suposição ou tente um caminho diferente."
    ))
}

/// O aviso à pessoa quando o agente segue preso depois do recado.
pub fn aviso(motivo: &str) -> String {
    cortar(format!(
        "O agente parece preso ({motivo}) mesmo depois de um aviso. Ele continua rodando; \
         você pode orientar ou cancelar."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn execucao() -> Execucao {
        Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    fn passo(e: &mut Execucao, nome: &str, args: Value, erro: Option<&str>) {
        let mut d = json!({"nome": nome, "argumentos": args, "erro": erro.is_some()});
        if let Some(t) = erro {
            d["erro_texto"] = json!(t);
        }
        let i = e.novo_passo(TipoPasso::Ferramenta, d);
        e.fechar_passo(i);
    }

    const SEM_ENVELOPE: Envelope = Envelope {
        amostras: 0,
        p90: None,
    };

    #[test]
    fn comando_nao_leva_o_resto_da_linha() {
        let a = json!({"codigo": "TOKEN=abc curl -H \"Authorization: Bearer sk-1\" https://x"});
        assert_eq!(comando("codigo.executar", &a), "curl -H …");
        assert_eq!(
            comando("codigo.executar", &json!({"codigo": "cargo test"})),
            "cargo test"
        );
    }

    #[test]
    fn espiral_abre_o_portao_e_erros_diferentes_nao() {
        let mut e = execucao();
        for _ in 0..3 {
            passo(
                &mut e,
                "a.ler",
                json!({"c": 1}),
                Some("arquivo não existe: /tmp/x"),
            );
        }
        assert!(portao_gratis(&e, &SEM_ENVELOPE));
        let mut e = execucao();
        for t in ["permissão negada", "disco cheio", "conexão recusada"] {
            passo(&mut e, "a.ler", json!({"c": 1}), Some(t));
        }
        assert!(!portao_gratis(&e, &SEM_ENVELOPE));
    }

    #[test]
    fn alem_do_envelope_com_repeticao_abre() {
        let mut e = execucao();
        // Duas falhas que se repetem duas vezes cada: não é espiral, mas passou do envelope.
        for i in 0..12 {
            let erro = match i {
                0 | 6 => Some("timeout"),
                3 | 9 => Some("disco cheio"),
                _ => None,
            };
            passo(&mut e, "a.ler", json!({"c": i}), erro);
        }
        assert!(!medir(&e).espiral);
        let env = Envelope {
            amostras: 10,
            p90: Some(5),
        };
        assert!(portao_gratis(&e, &env));
    }

    #[test]
    fn resumo_esconde_valores_e_mostra_o_envelope() {
        let mut e = execucao();
        passo(
            &mut e,
            "arquivos.escrever",
            json!({"caminho": "segredo.txt", "conteudo": "SENHA123"}),
            None,
        );
        passo(
            &mut e,
            "codigo.executar",
            json!({"linguagem": "bash", "codigo": "cargo test\necho fim"}),
            Some("error: could not compile"),
        );
        for _ in 0..7 {
            passo(&mut e, "a.ler", json!({"c": 1}), None);
        }
        let r = resumo(
            &e,
            &Envelope {
                amostras: 10,
                p90: Some(9),
            },
        );
        assert!(!r.contains("SENHA123") && !r.contains("segredo.txt"), "{r}");
        assert!(
            r.contains("1. arquivos.escrever [ok] caminho, conteudo"),
            "{r}"
        );
        assert!(r.contains("2. codigo.executar [erro] cargo test — "), "{r}");
        assert!(!r.contains("echo fim"));
        assert!(r.contains("~9 passos; esta está em 9"), "{r}");
    }

    #[test]
    fn le_o_veredito() {
        let t = "Antes:\n```json\n{\"preso\": true, \"certeza\": 0.9, \"motivo\": \"mesma leitura 3x\"}\n```";
        let v = ler_veredito(t).expect("válido");
        assert!(v.preso && v.motivo == "mesma leitura 3x");
        assert!(ler_veredito("{\"preso\": true, \"certeza\": 1.5, \"motivo\": \"x\"}").is_none());
        assert!(ler_veredito("sem json").is_none());
    }

    #[test]
    fn um_recado_depois_aviso_a_pessoa() {
        let mut j = Juiz::default();
        let v = |preso, certeza| Veredito {
            preso,
            certeza,
            motivo: "repetição".into(),
        };
        assert_eq!(j.decidir(Some(&v(true, 0.6))), Acao::Nada);
        assert!(matches!(j.decidir(Some(&v(true, 0.8))), Acao::Recado(_)));
        assert!(matches!(
            j.decidir(Some(&v(true, 0.8))),
            Acao::AvisarPessoa(_)
        ));
        assert_eq!(j.decidir(Some(&v(false, 0.9))), Acao::Nada);
        assert_eq!(j.decidir(None), Acao::Nada);
    }

    #[test]
    fn recado_nao_da_solucao_nem_manda_parar() {
        let r = recado("mesma chamada 3x");
        assert!(r.starts_with("[zylos] ") && r.chars().count() <= TEXTO_MAX);
        let m = r.to_lowercase();
        let palavras: Vec<&str> = m.split(|c: char| !c.is_alphabetic()).collect();
        for proibida in ["pare", "parar", "desista", "stop", "solução"] {
            assert!(!palavras.contains(&proibida), "{proibida}: {r}");
        }
    }

    #[test]
    fn espera_cada_vez_mais() {
        let mut j = Juiz::default();
        assert!(j.pode_julgar(0));
        j.agendar(10);
        assert!(!j.pode_julgar(12) && j.pode_julgar(13));
        j.agendar(13);
        assert!(!j.pode_julgar(18) && j.pode_julgar(19));
        for _ in 0..10 {
            j.agendar(100);
        }
        assert_eq!(j.proximo_passo, 148);
    }
}
