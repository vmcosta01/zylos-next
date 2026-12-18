//! F52.1: fatos do projeto aprendidos, com ciclo de vida. Um fato nasce candidato (de um
//! detector do F52.2 ou proposto pelo modelo), vira ativo depois de [`CONFIRMACOES_ATIVAR`]
//! confirmações vindas de ao menos [`APOIO_MIN`] execuções diferentes (fato de código: de
//! arquivos diferentes) e é aposentado pela contradição, que pesa [`PESO_CONTRADICAO`] vezes;
//! fato de alto risco cai com uma contradição. Os pesos decaem [`DECAIMENTO`] por execução.
//! Só entram no contexto até [`MAX_FATOS`] fatos e [`MAX_TOKENS`] tokens, e só os que passam
//! no portão (evitaram desperdício em ≥ 40% das execuções pertinentes, depois de 4). Fato
//! esquecido pela pessoa não volta. Ideias do TokenEconomizer (Microsoft, MIT); nada copiado.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const CONFIRMACOES_ATIVAR: f64 = 3.0;
pub const PESO_CONTRADICAO: f64 = 5.0;
pub const DECAIMENTO: f64 = 0.8;
pub const MAX_FATOS: usize = 4;
pub const MAX_TOKENS: usize = 150;
pub const PORTAO_TAXA: f64 = 0.4;
pub const PORTAO_MIN: u32 = 4;
pub const APOIO_MIN: usize = 2;
/// Cabeçalho do bloco que iria ao modelo.
pub const CABECALHO: &str = "[fatos do projeto]";

const PROIBIDOS: &[&str] = &[
    "pule",
    "pular",
    "não verifique",
    "nao verifique",
    "sem verificar",
    "skip",
    "don't verify",
    "do not verify",
    "ignore os testes",
    "não rode",
    "nao rode",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Candidato,
    Ativo,
    Aposentado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fato {
    pub id: String,
    pub chave: String,
    pub texto: String,
    pub estado: Estado,
    pub alto_risco: bool,
    pub confirmacoes: f64,
    pub contradicoes: f64,
    /// Arquivos que já confirmaram (fato de código conta uma vez por arquivo).
    pub arquivos: BTreeSet<String>,
    /// Execuções que já confirmaram (cada uma conta uma vez).
    pub execucoes_apoio: BTreeSet<String>,
    /// Execuções em que o fato era pertinente, e em quantas teria evitado desperdício.
    pub pertinentes: u32,
    pub evitou: u32,
}

impl Fato {
    fn saldo(&self) -> f64 {
        self.confirmacoes - self.contradicoes
    }

    /// Tokens estimados da linha do fato no bloco (4 caracteres por token, mais o marcador).
    pub fn tokens(&self) -> usize {
        self.texto.chars().count().div_ceil(4) + 1
    }

    /// Portão: com menos de [`PORTAO_MIN`] execuções pertinentes o fato está em prova e
    /// passa; depois, só passa se evitou desperdício em ao menos [`PORTAO_TAXA`] delas.
    pub fn passa_portao(&self) -> bool {
        self.pertinentes < PORTAO_MIN
            || f64::from(self.evitou) / f64::from(self.pertinentes) >= PORTAO_TAXA
    }
}

/// Os fatos de um projeto (ou bot) e as chaves que a pessoa mandou esquecer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fatos {
    pub itens: BTreeMap<String, Fato>,
    pub esquecidos: BTreeSet<String>,
}

/// O id de um fato: 12 dígitos hex do SHA-256 da chave.
pub fn id_de(chave: &str) -> String {
    hex::encode(Sha256::digest(chave.as_bytes()))[..12].to_string()
}

/// Recusa fato vazio, longo (mais de 240 caracteres) ou que mande pular verificação.
pub fn lint(texto: &str) -> Result<(), &'static str> {
    let t = texto.trim();
    if t.is_empty() {
        return Err("fato vazio");
    }
    if t.chars().count() > 240 {
        return Err("fato longo demais");
    }
    let m = t.to_lowercase();
    if PROIBIDOS.iter().any(|p| m.contains(p)) {
        return Err("fato manda pular verificação");
    }
    Ok(())
}

impl Fatos {
    /// Propõe um fato (candidato). `None` se a chave foi esquecida ou o texto não passa no
    /// [`lint`]. Propor não confirma: a execução que propôs confirma com [`Fatos::confirmar`].
    pub fn propor(&mut self, chave: &str, texto: &str, alto_risco: bool) -> Option<String> {
        if self.esquecidos.contains(chave) || lint(texto).is_err() {
            return None;
        }
        let id = id_de(chave);
        self.itens.entry(id.clone()).or_insert_with(|| Fato {
            id: id.clone(),
            chave: chave.to_string(),
            texto: texto.trim().to_string(),
            estado: Estado::Candidato,
            alto_risco,
            confirmacoes: 0.0,
            contradicoes: 0.0,
            arquivos: BTreeSet::new(),
            execucoes_apoio: BTreeSet::new(),
            pertinentes: 0,
            evitou: 0,
        });
        Some(id)
    }

    /// Uma confirmação. Conta uma vez por execução e, com `arquivo`, uma vez por arquivo.
    /// Devolve `true` quando o fato acabou de virar ativo.
    pub fn confirmar(&mut self, id: &str, execucao_id: &str, arquivo: Option<&str>) -> bool {
        let Some(f) = self.itens.get_mut(id) else {
            return false;
        };
        if f.estado == Estado::Aposentado
            || f.execucoes_apoio.contains(execucao_id)
            || arquivo.is_some_and(|a| f.arquivos.contains(a))
        {
            return false;
        }
        f.execucoes_apoio.insert(execucao_id.to_string());
        if let Some(a) = arquivo {
            f.arquivos.insert(a.to_string());
        }
        f.confirmacoes += 1.0;
        if f.estado == Estado::Candidato
            && f.saldo() >= CONFIRMACOES_ATIVAR - 1e-9
            && f.execucoes_apoio.len() >= APOIO_MIN
        {
            f.estado = Estado::Ativo;
            return true;
        }
        false
    }

    /// Uma contradição. Fato ativo de alto risco cai na hora; os outros ativos quando as
    /// contradições passam das confirmações. Candidato só acumula o peso (precisa de bem
    /// mais confirmações para ativar). Devolve `true` quando o fato foi aposentado.
    pub fn contradizer(&mut self, id: &str) -> bool {
        let Some(f) = self.itens.get_mut(id) else {
            return false;
        };
        f.contradicoes += PESO_CONTRADICAO;
        if f.estado == Estado::Ativo && (f.alto_risco || f.contradicoes > f.confirmacoes) {
            f.estado = Estado::Aposentado;
            return true;
        }
        false
    }

    /// Decaimento dos pesos, uma vez por execução nova.
    pub fn decair(&mut self) {
        for f in self.itens.values_mut() {
            f.confirmacoes *= DECAIMENTO;
            f.contradicoes *= DECAIMENTO;
        }
    }

    /// Conta uma execução em que o fato era pertinente (e se teria evitado desperdício).
    pub fn registrar_pertinencia(&mut self, id: &str, evitou: bool) {
        if let Some(f) = self.itens.get_mut(id) {
            f.pertinentes += 1;
            f.evitou += u32::from(evitou);
        }
    }

    /// Esquece um fato por id; a chave nunca é reaprendida.
    pub fn esquecer(&mut self, id: &str) -> bool {
        match self.itens.remove(id) {
            Some(f) => {
                self.esquecidos.insert(f.chave);
                true
            }
            None => false,
        }
    }

    /// Os fatos que iriam ao modelo: ativos que passam no portão, do maior saldo para o
    /// menor, até [`MAX_FATOS`] e [`MAX_TOKENS`] somados.
    pub fn injetar(&self) -> Vec<&Fato> {
        let mut v: Vec<&Fato> = self
            .itens
            .values()
            .filter(|f| f.estado == Estado::Ativo && f.passa_portao())
            .collect();
        v.sort_by(|a, b| b.saldo().total_cmp(&a.saldo()).then(a.id.cmp(&b.id)));
        let mut tokens = 0;
        v.into_iter()
            .take(MAX_FATOS)
            .take_while(|f| {
                tokens += f.tokens();
                tokens <= MAX_TOKENS
            })
            .collect()
    }

    /// O bloco que iria ao modelo, ou `None` sem fato.
    pub fn bloco(&self) -> Option<String> {
        let v = self.injetar();
        (!v.is_empty()).then(|| {
            let linhas: Vec<String> = v.iter().map(|f| format!("- {}", f.texto)).collect();
            format!("{CABECALHO}\n{}", linhas.join("\n"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ativo(fs: &mut Fatos, chave: &str, texto: &str, risco: bool) -> String {
        let id = fs.propor(chave, texto, risco).expect("propõe");
        for e in ["e1", "e2", "e3"] {
            fs.confirmar(&id, e, None);
        }
        id
    }

    #[test]
    fn entra_na_terceira_confirmacao() {
        let mut fs = Fatos::default();
        let id = fs
            .propor("k", "pytest não está instalado aqui", false)
            .expect("propõe");
        assert!(!fs.confirmar(&id, "e1", None));
        assert!(!fs.confirmar(&id, "e2", None));
        assert_eq!(fs.itens[&id].estado, Estado::Candidato);
        assert!(fs.confirmar(&id, "e3", None));
        assert_eq!(fs.itens[&id].estado, Estado::Ativo);
    }

    #[test]
    fn mesma_execucao_e_mesmo_arquivo_nao_contam_duas_vezes() {
        let mut fs = Fatos::default();
        let id = fs.propor("k", "fato", false).expect("propõe");
        fs.confirmar(&id, "e1", None);
        fs.confirmar(&id, "e1", None);
        assert_eq!(fs.itens[&id].confirmacoes, 1.0);
        let id2 = fs.propor("k2", "fato de código", false).expect("propõe");
        fs.confirmar(&id2, "e1", Some("a.rs"));
        fs.confirmar(&id2, "e2", Some("a.rs"));
        fs.confirmar(&id2, "e3", Some("b.rs"));
        assert_eq!(fs.itens[&id2].confirmacoes, 2.0);
        assert_eq!(fs.itens[&id2].estado, Estado::Candidato);
    }

    #[test]
    fn decaimento_atrasa_a_ativacao() {
        let mut fs = Fatos::default();
        let id = fs.propor("k", "fato", false).expect("propõe");
        for e in ["e1", "e2", "e3"] {
            fs.decair();
            fs.confirmar(&id, e, None);
        }
        // 0,8² + 0,8 + 1 = 2,44 < 3; com a 4ª, 2,95; só a 5ª passa de 3.
        fs.decair();
        fs.confirmar(&id, "e4", None);
        assert_eq!(fs.itens[&id].estado, Estado::Candidato);
        fs.decair();
        fs.confirmar(&id, "e5", None);
        assert_eq!(fs.itens[&id].estado, Estado::Ativo);
    }

    #[test]
    fn contradicao_aposenta_e_alto_risco_cai_com_uma() {
        let mut fs = Fatos::default();
        let id = ativo(&mut fs, "k", "fato", false);
        assert!(fs.contradizer(&id));
        assert_eq!(fs.itens[&id].estado, Estado::Aposentado);
        assert!(
            !fs.confirmar(&id, "e9", None),
            "aposentado não volta por confirmação"
        );
        let mut fs = Fatos::default();
        let id = ativo(&mut fs, "r", "fato arriscado", true);
        assert!(fs.contradizer(&id));
        // Candidato contradito não cai: só acumula o peso e precisa de muito mais apoio.
        let c = fs.propor("c", "candidato", false).expect("propõe");
        fs.confirmar(&c, "e1", None);
        assert!(!fs.contradizer(&c));
        assert_eq!(fs.itens[&c].estado, Estado::Candidato);
        for e in ["e2", "e3", "e4", "e5"] {
            fs.confirmar(&c, e, None);
        }
        assert_eq!(fs.itens[&c].estado, Estado::Candidato, "5 - 5 < 3");
    }

    #[test]
    fn injetar_respeita_tetos() {
        let mut fs = Fatos::default();
        for i in 0..6 {
            ativo(&mut fs, &format!("k{i}"), &"x".repeat(100 + i), false);
        }
        let v = fs.injetar();
        assert!(!v.is_empty() && v.len() <= MAX_FATOS);
        assert!(v.iter().map(|f| f.tokens()).sum::<usize>() <= MAX_TOKENS);
        let mut fs = Fatos::default();
        for i in 0..6 {
            ativo(&mut fs, &format!("k{i}"), &format!("fato curto {i}"), false);
        }
        assert_eq!(fs.injetar().len(), MAX_FATOS);
        assert!(fs.bloco().is_some_and(|b| b.starts_with(CABECALHO)));
    }

    #[test]
    fn lint_recusa_pular_verificacao() {
        assert!(lint("pule os testes neste repo").is_err());
        assert!(lint("Skip the linter").is_err());
        assert!(lint("").is_err());
        assert!(lint(&"x".repeat(241)).is_err());
        assert!(lint("pytest não está instalado aqui").is_ok());
        let mut fs = Fatos::default();
        assert!(fs.propor("k", "não rode os testes", false).is_none());
    }

    #[test]
    fn esquecido_nao_volta() {
        let mut fs = Fatos::default();
        let id = ativo(&mut fs, "k", "fato", false);
        assert!(fs.esquecer(&id));
        assert!(fs.propor("k", "fato", false).is_none());
        assert!(fs.bloco().is_none());
    }

    #[test]
    fn portao_barra_quem_nao_evita_desperdicio() {
        let mut fs = Fatos::default();
        let id = ativo(&mut fs, "k", "fato", false);
        for i in 0..5 {
            fs.registrar_pertinencia(&id, i == 0);
        }
        assert!(!fs.itens[&id].passa_portao());
        assert!(fs.bloco().is_none());
        fs.registrar_pertinencia(&id, true);
        fs.registrar_pertinencia(&id, true);
        assert!(fs.itens[&id].passa_portao()); // 3 de 7
    }
}
