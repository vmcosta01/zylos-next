//! Item 84.6, primeira metade: freio no treino que falha.
//! Ideia do MakazhanAlpamys/Soup (Apache-2.0): depois de uma falha com os
//! mesmos dados e a mesma receita, esperar; na segunda, esperar mais; na
//! terceira, parar até algo mudar.

use crate::arquivo::{gravar_json, ler_json};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const ESPERAS_S: [u64; 2] = [300, 1800];

/// O que define um treino. Mudar qualquer campo é outro treino.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receita {
    pub modelo_base: String,
    pub metodo: String,
    pub ajustes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Falha {
    pub treino: String,
    pub vezes: u32,
    pub ultima_em: u64,
    pub motivo: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freio {
    pub falha: Option<Falha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    Pode,
    Espere { segundos: u64, motivo: String },
    Parado { motivo: String },
}

/// Impressão (sha256 hex) dos dados, na ordem dada. O nome do arquivo não
/// entra: os dados são os mesmos. Cada campo é precedido pelo seu tamanho
/// em bytes, para que `ab`+`c` e `a`+`bc` não colidam.
pub fn impressao_do_treino(receita: &Receita, dados: &[&Path]) -> Result<String, String> {
    if dados.is_empty() {
        return Err("nenhum arquivo de dados informado".to_string());
    }
    let mut hasher = Sha256::new();
    // A receita entra primeiro, com o mesmo esquema de tamanho.
    for campo in [&receita.modelo_base, &receita.metodo, &receita.ajustes] {
        hasher.update((campo.len() as u64).to_be_bytes());
        hasher.update(campo.as_bytes());
    }
    for caminho in dados {
        let mut arquivo = File::open(caminho)
            .map_err(|e| format!("não consegui abrir {}: {e}", caminho.display()))?;
        let tamanho = arquivo
            .metadata()
            .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?
            .len();
        hasher.update(tamanho.to_be_bytes());
        let mut buffer = [0u8; 8192];
        loop {
            let lidos = arquivo
                .read(&mut buffer)
                .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
            if lidos == 0 {
                break;
            }
            hasher.update(&buffer[..lidos]);
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

impl Freio {
    pub fn decidir(&self, treino: &str, agora: u64) -> Decisao {
        let Some(falha) = &self.falha else {
            return Decisao::Pode;
        };
        if falha.treino != treino {
            return Decisao::Pode;
        }
        let indice = falha.vezes.saturating_sub(1) as usize;
        let Some(&espera) = ESPERAS_S.get(indice) else {
            return Decisao::Parado {
                motivo: falha.motivo.clone(),
            };
        };
        // Relógio para trás: saturating_sub deixa o restante igual à espera cheia.
        let decorrido = agora.saturating_sub(falha.ultima_em);
        if decorrido >= espera {
            Decisao::Pode
        } else {
            Decisao::Espere {
                segundos: espera - decorrido,
                motivo: falha.motivo.clone(),
            }
        }
    }

    pub fn falhou(&mut self, treino: &str, agora: u64, motivo: &str) {
        let vezes = match &self.falha {
            Some(f) if f.treino == treino => f.vezes.saturating_add(1),
            _ => 1,
        };
        self.falha = Some(Falha {
            treino: treino.to_string(),
            vezes,
            ultima_em: agora,
            motivo: normalizar_motivo(motivo),
        });
    }

    pub fn deu_certo(&mut self, treino: &str) {
        if self.falha.as_ref().is_some_and(|f| f.treino == treino) {
            self.falha = None;
        }
    }

    pub fn soltar(&mut self) {
        self.falha = None;
    }

    pub fn abrir(caminho: &Path) -> Result<Freio, String> {
        ler_json(caminho)
    }

    pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
        gravar_json(caminho, self)
    }
}

/// Uma linha só, espaços juntados, no máximo 300 caracteres (por caractere,
/// não por byte). Vazio vira "motivo não informado".
fn normalizar_motivo(motivo: &str) -> String {
    let juntado: String = motivo.split_whitespace().collect::<Vec<_>>().join(" ");
    let cortado: String = juntado.chars().take(300).collect();
    if cortado.is_empty() {
        "motivo não informado".to_string()
    } else {
        cortado
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caminho_temporario(nome: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("zylos-freio-{nome}-{}", std::process::id()))
    }

    fn escrever(caminho: &Path, texto: &str) {
        std::fs::write(caminho, texto).unwrap();
    }

    fn receita() -> Receita {
        Receita {
            modelo_base: "base-1".to_string(),
            metodo: "sft".to_string(),
            ajustes: "lr=1e-5".to_string(),
        }
    }

    #[test]
    fn primeira_falha_espera_300() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        assert_eq!(
            freio.decidir("treino-a", 1_299),
            Decisao::Espere {
                segundos: 1,
                motivo: "falhou".to_string()
            }
        );
        assert_eq!(freio.decidir("treino-a", 1_300), Decisao::Pode);
    }

    #[test]
    fn segunda_falha_espera_1800() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.falhou("treino-a", 1_300, "falhou de novo");
        assert_eq!(
            freio.decidir("treino-a", 1_300 + 1_799),
            Decisao::Espere {
                segundos: 1,
                motivo: "falhou de novo".to_string()
            }
        );
        assert_eq!(freio.decidir("treino-a", 1_300 + 1_800), Decisao::Pode);
    }

    #[test]
    fn terceira_falha_para_mesmo_um_ano_depois() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "um");
        freio.falhou("treino-a", 1_300, "dois");
        freio.falhou("treino-a", 3_100, "três");
        assert_eq!(
            freio.decidir("treino-a", 3_100 + 31_536_000),
            Decisao::Parado {
                motivo: "três".to_string()
            }
        );
    }

    #[test]
    fn treino_diferente_libera() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.falhou("treino-a", 1_300, "falhou");
        freio.falhou("treino-a", 3_100, "falhou");
        assert_eq!(freio.decidir("treino-b", 3_100), Decisao::Pode);
    }

    #[test]
    fn falha_de_outro_treino_recomeca_a_conta() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.falhou("treino-a", 1_300, "falhou");
        freio.falhou("treino-b", 1_400, "outro");
        assert_eq!(freio.falha.as_ref().unwrap().vezes, 1);
        assert_eq!(freio.falha.as_ref().unwrap().treino, "treino-b");
    }

    #[test]
    fn deu_certo_limpa_so_o_mesmo_treino() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.deu_certo("treino-b");
        assert!(freio.falha.is_some());
        freio.deu_certo("treino-a");
        assert!(freio.falha.is_none());
    }

    #[test]
    fn soltar_limpa() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.soltar();
        assert!(freio.falha.is_none());
        assert_eq!(freio.decidir("treino-a", 1_000), Decisao::Pode);
    }

    #[test]
    fn relogio_para_tras_espera_cheia() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 5_000, "falhou");
        assert_eq!(
            freio.decidir("treino-a", 4_000),
            Decisao::Espere {
                segundos: 300,
                motivo: "falhou".to_string()
            }
        );
    }

    #[test]
    fn mudar_um_byte_dos_dados_libera() {
        let a = caminho_temporario("a.jsonl");
        let b = caminho_temporario("b.jsonl");
        escrever(&a, "ab");
        escrever(&b, "ac");
        let r = receita();
        let ia = impressao_do_treino(&r, &[&a]).unwrap();
        let ib = impressao_do_treino(&r, &[&b]).unwrap();
        assert_ne!(ia, ib);
        std::fs::remove_file(&a).unwrap();
        std::fs::remove_file(&b).unwrap();
    }

    #[test]
    fn mudar_a_receita_libera() {
        let a = caminho_temporario("receita.jsonl");
        escrever(&a, "dados");
        let mut r = receita();
        let i1 = impressao_do_treino(&r, &[&a]).unwrap();
        r.ajustes = "lr=2e-5".to_string();
        let i2 = impressao_do_treino(&r, &[&a]).unwrap();
        assert_ne!(i1, i2);
        std::fs::remove_file(&a).unwrap();
    }

    #[test]
    fn impressao_nao_confunde_campos_vizinhos() {
        let a = caminho_temporario("ab.jsonl");
        let b = caminho_temporario("c.jsonl");
        let c = caminho_temporario("a.jsonl");
        let d = caminho_temporario("bc.jsonl");
        escrever(&a, "ab");
        escrever(&b, "c");
        escrever(&c, "a");
        escrever(&d, "bc");
        let r = receita();
        let i1 = impressao_do_treino(&r, &[&a, &b]).unwrap();
        let i2 = impressao_do_treino(&r, &[&c, &d]).unwrap();
        assert_ne!(i1, i2);
        for p in [&a, &b, &c, &d] {
            std::fs::remove_file(p).unwrap();
        }
    }

    #[test]
    fn impressao_sem_arquivo_ou_inexistente_erra() {
        let r = receita();
        assert!(impressao_do_treino(&r, &[]).is_err());
        let ausente = caminho_temporario("ausente.jsonl");
        assert!(impressao_do_treino(&r, &[&ausente]).is_err());
    }

    #[test]
    fn motivo_longo_com_acentos_corta_por_caractere() {
        let mut freio = Freio::default();
        let motivo = "é".repeat(400);
        freio.falhou("treino-a", 1_000, &motivo);
        let guardado = freio.falha.as_ref().unwrap().motivo.clone();
        assert_eq!(guardado.chars().count(), 300);
        assert_eq!(guardado, "é".repeat(300));
    }

    #[test]
    fn motivo_vazio_e_multilinha_normaliza() {
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "  \n\t ");
        assert_eq!(freio.falha.as_ref().unwrap().motivo, "motivo não informado");
        freio.falhou("treino-a", 1_100, "linha um\nlinha   dois");
        assert_eq!(freio.falha.as_ref().unwrap().motivo, "linha um linha dois");
    }

    #[test]
    fn gravar_e_abrir_mantem_a_conta() {
        let caminho = caminho_temporario("freio.json");
        let mut freio = Freio::default();
        freio.falhou("treino-a", 1_000, "falhou");
        freio.falhou("treino-a", 1_300, "falhou");
        freio.gravar(&caminho).unwrap();
        let relido = Freio::abrir(&caminho).unwrap();
        assert_eq!(relido, freio);
        assert_eq!(relido.falha.as_ref().unwrap().vezes, 2);
        std::fs::remove_file(&caminho).unwrap();
    }

    #[test]
    fn abrir_inexistente_vem_vazio() {
        let caminho = caminho_temporario("nunca-gravado.json");
        assert_eq!(Freio::abrir(&caminho).unwrap(), Freio::default());
    }
}
