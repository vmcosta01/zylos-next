//! SHA-256 dos autos e das fontes consultadas (F66.12): o primeiro registro é a prova;
//! se algo mudar depois, a gente vê o quê.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashPeca {
    pub id: String,
    pub paginas: (usize, usize),
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashesAutos {
    pub arquivo_sha256: String,
    pub paginas: usize,
    pub pecas: Vec<HashPeca>,
    pub quando: String,
}
/// SHA-256 em hex minúsculo de qualquer coisa.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}
/// SHA-256 do PDF inteiro e de cada peça (o texto das páginas da peça unido por "\u{c}").
pub fn hashes_dos_autos(
    pdf: &[u8],
    paginas: &[String],
    pecas: &[crate::autos::Peca],
    quando: &str,
) -> HashesAutos {
    let mut provas = Vec::with_capacity(pecas.len());
    for peca in pecas {
        let texto = paginas_unidas(paginas, peca.pagina_inicio, peca.pagina_fim);
        provas.push(HashPeca {
            id: peca.id.clone(),
            paginas: (peca.pagina_inicio, peca.pagina_fim),
            sha256: sha256_hex(texto.as_bytes()),
        });
    }
    HashesAutos {
        arquivo_sha256: sha256_hex(pdf),
        paginas: paginas.len(),
        pecas: provas,
        quando: quando.to_string(),
    }
}
/// Páginas de ini a fim (contando de 1) unidas por "\u{c}"; faixa inválida = texto vazio.
fn paginas_unidas(paginas: &[String], ini: usize, fim: usize) -> String {
    if ini == 0 || fim < ini {
        return String::new();
    }
    paginas
        .get(ini - 1..fim.min(paginas.len()))
        .unwrap_or_default()
        .join("\u{c}")
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diferenca {
    pub arquivo_mudou: bool,
    pub pecas_mudadas: Vec<String>,
    pub pecas_novas: Vec<String>,
    pub pecas_sumidas: Vec<String>,
}
impl Diferenca {
    /// Nenhuma mudança: mesma prova, mesmas peças.
    pub fn nenhuma(&self) -> bool {
        !self.arquivo_mudou
            && self.pecas_mudadas.is_empty()
            && self.pecas_novas.is_empty()
            && self.pecas_sumidas.is_empty()
    }
}
/// Compara os dois registros de prova, peça por peça, pelo id.
pub fn comparar(antes: &HashesAutos, agora: &HashesAutos) -> Diferenca {
    let pecas_mudadas: Vec<String> = agora
        .pecas
        .iter()
        .filter(|p| {
            antes
                .pecas
                .iter()
                .any(|a| a.id == p.id && (a.sha256 != p.sha256 || a.paginas != p.paginas))
        })
        .map(|p| p.id.clone())
        .collect();
    let pecas_novas: Vec<String> = agora
        .pecas
        .iter()
        .filter(|p| !antes.pecas.iter().any(|a| a.id == p.id))
        .map(|p| p.id.clone())
        .collect();
    let pecas_sumidas: Vec<String> = antes
        .pecas
        .iter()
        .filter(|a| !agora.pecas.iter().any(|p| p.id == a.id))
        .map(|a| a.id.clone())
        .collect();
    Diferenca {
        arquivo_mudou: antes.arquivo_sha256 != agora.arquivo_sha256,
        pecas_mudadas,
        pecas_novas,
        pecas_sumidas,
    }
}

/// Fontes consultadas (página da lei, decisão, documento) e quem dependia delas.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fontes {
    #[serde(default)]
    pub fontes: Vec<FonteConsultada>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FonteConsultada {
    pub id: String,
    pub onde: String,
    pub sha256: String,
    pub quando: String,
    #[serde(default)]
    pub dependentes: Vec<String>,
}
impl Fontes {
    /// Registra a fonte e acrescenta o dependente (sem repetir). Se ela já existe com outro hash, não troca: devolve Err dizendo que mudou (use `reabrir`).
    pub fn registrar(
        &mut self,
        id: &str,
        onde: &str,
        conteudo: &[u8],
        dependente: &str,
        quando: &str,
    ) -> Result<(), String> {
        let novo = sha256_hex(conteudo);
        let Some(i) = self.fontes.iter().position(|f| f.id == id) else {
            self.fontes.push(FonteConsultada {
                id: id.to_owned(),
                onde: onde.to_owned(),
                sha256: novo,
                quando: quando.to_owned(),
                dependentes: vec![dependente.to_owned()],
            });
            return Ok(());
        };
        let f = &mut self.fontes[i];
        if f.sha256 != novo {
            return Err(format!(
                "a fonte {id} mudou desde {}: use reabrir",
                f.quando
            ));
        }
        if !f.dependentes.iter().any(|d| d == dependente) {
            f.dependentes.push(dependente.to_owned());
        }
        Ok(())
    }
    /// As fontes cujo conteúdo atual difere do registrado, com os dependentes a reabrir. Fonte ausente no mapa não é conferida.
    pub fn mudaram(
        &self,
        atual: &std::collections::HashMap<String, Vec<u8>>,
    ) -> Vec<(String, Vec<String>)> {
        self.fontes
            .iter()
            .filter_map(|f| {
                let bytes = atual.get(&f.id)?;
                if sha256_hex(bytes) == f.sha256 {
                    return None;
                }
                Some((f.id.clone(), f.dependentes.clone()))
            })
            .collect()
    }
    /// Aceita o conteúdo novo: troca hash e data e devolve os dependentes (None se a fonte não existe).
    pub fn reabrir(&mut self, id: &str, conteudo: &[u8], quando: &str) -> Option<Vec<String>> {
        let hash = sha256_hex(conteudo);
        self.fontes.iter_mut().find(|f| f.id == id).map(|f| {
            f.sha256 = hash;
            f.quando = quando.to_owned();
            f.dependentes.clone()
        })
    }
    /// O dependente não vem mais de fonte nenhuma. Fonte sem dependente sai da lista.
    pub fn soltar(&mut self, dependente: &str) {
        self.fontes.retain_mut(|f| {
            f.dependentes.retain(|d| d != dependente);
            !f.dependentes.is_empty()
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;
    fn peca(id: &str, ini: usize, fim: usize) -> crate::autos::Peca {
        crate::autos::Peca {
            id: id.to_string(),
            tipo: "peticao",
            titulo: None,
            pagina_inicio: ini,
            pagina_fim: fim,
            numero: ini as u64,
        }
    }
    fn paginas() -> Vec<String> {
        vec![
            "pg1".to_string(),
            "pg2".to_string(),
            "pg3".to_string(),
            "pg4".to_string(),
        ]
    }
    #[test]
    fn hash_estavel_e_de_64_caracteres() {
        let pdf = b"autos";
        let ps = paginas();
        let pecas = vec![peca("p1", 1, 2), peca("p2", 3, 4)];
        let a = hashes_dos_autos(pdf, &ps, &pecas, "2026-01-01");
        let b = hashes_dos_autos(pdf, &ps, &pecas, "2026-01-01");
        assert_eq!(a.arquivo_sha256.len(), 64);
        assert_eq!(a.arquivo_sha256, b.arquivo_sha256); // mesmo input, mesmo hash
        assert_eq!(a.paginas, 4);
        assert!(a.pecas.iter().all(|h| h.sha256.len() == 64));
        assert!(comparar(&a, &b).pecas_mudadas.is_empty());
    }
    #[test]
    fn pagina_3_muda_so_a_peca_que_a_contem() {
        let mut ps = paginas();
        ps[2] = "pg3 revisada".to_string();
        let pecas = vec![peca("p1", 1, 2), peca("p2", 3, 4)];
        let a = hashes_dos_autos(b"autos", &paginas(), &pecas, "q");
        let b = hashes_dos_autos(b"autos", &ps, &pecas, "q");
        assert_eq!(a.pecas[0].sha256, b.pecas[0].sha256); // p1 (1-2) intacta
        assert_ne!(a.pecas[1].sha256, b.pecas[1].sha256); // p2 (3-4) mudou
        assert_eq!(comparar(&a, &b).pecas_mudadas, vec!["p2".to_string()]);
    }
    #[test]
    fn comparar_aponta_mudada_nova_e_sumida() {
        let mut ps = paginas();
        ps[2] = "pg3 revisada".to_string();
        let a = hashes_dos_autos(
            b"autos v1",
            &paginas(),
            &[peca("p1", 1, 2), peca("p2", 3, 4), peca("p3", 1, 4)],
            "q",
        );
        let b = hashes_dos_autos(
            b"autos v2",
            &ps,
            &[peca("p1", 1, 2), peca("p2", 3, 4), peca("p4", 4, 4)],
            "q",
        );
        let d = comparar(&a, &b);
        assert!(d.arquivo_mudou); // PDF trocado
        assert_eq!(d.pecas_mudadas, vec!["p2".to_string()]);
        assert_eq!(d.pecas_novas, vec!["p4".to_string()]);
        assert_eq!(d.pecas_sumidas, vec!["p3".to_string()]);
    }
    #[test]
    fn registrar_junta_dependentes_sem_repetir() {
        let mut f = Fontes::default();
        assert!(f
            .registrar("doc", "origem", b"conteudo", "dep1", "q")
            .is_ok());
        assert!(f
            .registrar("doc", "origem", b"conteudo", "dep2", "q")
            .is_ok());
        assert!(f
            .registrar("doc", "origem", b"conteudo", "dep1", "q")
            .is_ok()); // repetição é ignorada
        let cur = HashMap::from([("doc".to_string(), b"conteudo".to_vec())]);
        assert!(f.mudaram(&cur).is_empty());
        assert_eq!(
            f.fontes[0].dependentes,
            vec!["dep1".to_string(), "dep2".to_string()]
        );
    }
    #[test]
    fn conteudo_diferente_da_err_e_reabrir_limpa() {
        let mut f = Fontes::default();
        assert!(f.registrar("doc", "origem", b"antigo", "a", "q").is_ok());
        assert!(f.registrar("doc", "origem", b"antigo", "b", "q").is_ok());
        assert!(f.registrar("doc", "origem", b"novo", "c", "q").is_err()); // outro conteúdo não entra
        let cur = HashMap::from([("doc".to_string(), b"novo".to_vec())]);
        let m = f.mudaram(&cur);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].0, "doc");
        assert_eq!(m[0].1, vec!["a".to_string(), "b".to_string()]);
        assert!(f.reabrir("doc", b"novo", "q").is_some());
        assert!(f.mudaram(&cur).is_empty()); // depois de reabrir, nada acusada
    }
}
