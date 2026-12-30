//! Receita fixa para A/B com modelo real (F57.13).
//!
//! Dá a mesma forma a todo aceite com modelo real no PC:
//! - **plano antes de rodar**: o texto do plano tem hash, e o hash vai em cada linha de
//!   resultado ([`hash_plano`]); mudar o plano depois obriga a rodar de novo;
//! - **ordem sorteada e intercalada**: cada tarefa roda nas duas pontas, a ordem das tarefas
//!   e qual ponta vem primeiro em cada uma saem de uma semente ([`ordem`]), para o tempo do
//!   dia, a fila do provedor ou o cache não favorecerem uma ponta;
//! - **conjunto reservado**: uma parte das tarefas, escolhida pela semente, nunca é usada para
//!   ajustar nada ([`Conjunto`]); só a rodada final a usa;
//! - **a ponta é conferida pelo registro de início**, nunca pelo que o modelo diz:
//!   [`RegistroInicio`] guarda as chaves de ambiente que valiam quando a tarefa começou e
//!   [`RegistroInicio::confere`] recusa a linha se não baterem com a ponta;
//! - **pasta pessoal nova por sessão** com só a credencial copiada ([`casa_isolada`]);
//! - tokens e custo vêm da resposta do provedor (o `gasto` da execução), não de estimativa.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Uma das duas pontas do A/B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ponta {
    /// Sem a mudança: as chaves valem `0`.
    Sem,
    /// Com a mudança: nenhuma chave vale `0`. Mudança desligada de fábrica precisa da chave em
    /// `1`: sem valor, as duas pontas rodariam iguais.
    Com,
}

// peça solta: usada pelos exemplos de medição A/B
/// Hash (sha256 hex) do texto do plano, sem `\r` (o checkout do Windows não muda o hash).
pub fn hash_plano(plano: &str) -> String {
    format!("{:x}", Sha256::digest(plano.replace('\r', "").as_bytes()))
}

// peça solta: usada pelo exemplo `21_compactacao_dura`, que roda a medição
/// Hash (sha256 hex) do executável que está rodando, para não misturar versões numa medição.
pub fn hash_programa() -> std::io::Result<String> {
    let bytes = std::fs::read(std::env::current_exe()?)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

/// Gerador pequeno e estável (splitmix64): a mesma semente dá a mesma ordem em qualquer
/// máquina e versão.
fn proximo(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *estado;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Ordem de execução: as tarefas embaralhadas pela semente e, em cada uma, as duas pontas
/// seguidas, com a primeira sorteada. Cada tarefa aparece uma vez em cada ponta.
pub fn ordem(semente: u64, tarefas: &[u64]) -> Vec<(u64, Ponta)> {
    let mut estado = semente;
    let mut t = tarefas.to_vec();
    // Fisher-Yates.
    for i in (1..t.len()).rev() {
        let j = (proximo(&mut estado) % (i as u64 + 1)) as usize;
        t.swap(i, j);
    }
    t.into_iter()
        .flat_map(|tarefa| {
            let (a, b) = if proximo(&mut estado).is_multiple_of(2) {
                (Ponta::Sem, Ponta::Com)
            } else {
                (Ponta::Com, Ponta::Sem)
            };
            [(tarefa, a), (tarefa, b)]
        })
        .collect()
}

/// Tarefas para ajustar e tarefas reservadas, que nunca entram no ajuste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conjunto {
    pub ajuste: Vec<u64>,
    pub reservado: Vec<u64>,
}

impl Conjunto {
    /// Separa `tarefas` pela semente: cerca de `pct_reservado`% ficam reservadas (ao menos
    /// uma quando há duas ou mais tarefas). A mesma semente dá sempre a mesma separação.
    pub fn separar(semente: u64, tarefas: &[u64], pct_reservado: u8) -> Self {
        let mut com_peso: Vec<(u64, u64)> = tarefas
            .iter()
            .map(|&t| {
                let mut e = semente ^ t.wrapping_mul(0xA24B_AED4_963E_E407);
                (proximo(&mut e), t)
            })
            .collect();
        com_peso.sort();
        let n = tarefas.len();
        let mut k = n * usize::from(pct_reservado.min(100)) / 100;
        if k == 0 && n >= 2 && pct_reservado > 0 {
            k = 1;
        }
        let mut reservado: Vec<u64> = com_peso[..k].iter().map(|(_, t)| *t).collect();
        let mut ajuste: Vec<u64> = com_peso[k..].iter().map(|(_, t)| *t).collect();
        reservado.sort_unstable();
        ajuste.sort_unstable();
        Self { ajuste, reservado }
    }
}

/// O que valia quando a tarefa começou: a ponta pedida e o valor de cada chave de ambiente
/// (`None` = não definida).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroInicio {
    pub ponta: Ponta,
    pub chaves: BTreeMap<String, Option<String>>,
}

impl RegistroInicio {
    /// Lê as `chaves` do ambiente agora, para a `ponta` que vai rodar.
    pub fn agora(ponta: Ponta, chaves: &[&str], ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            ponta,
            chaves: chaves
                .iter()
                .map(|k| ((*k).to_string(), ambiente(k)))
                .collect(),
        }
    }

    /// A ponta bate com as chaves? "sem" exige todas valendo `0`; "com" exige nenhuma
    /// valendo `0`. Devolve o motivo quando não bate.
    pub fn confere(&self) -> Result<(), String> {
        let desligada = |v: &Option<String>| v.as_deref().map(str::trim) == Some("0");
        let erradas: Vec<&str> = self
            .chaves
            .iter()
            .filter(|(_, v)| match self.ponta {
                Ponta::Sem => !desligada(v),
                Ponta::Com => desligada(v),
            })
            .map(|(k, _)| k.as_str())
            .collect();
        if erradas.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "ponta {:?} começou com {} no valor errado",
                self.ponta,
                erradas.join(", ")
            ))
        }
    }
}

/// Cria `<base>/<sessao>` vazia e copia para ela só os arquivos de credencial pedidos (pelo
/// nome, a partir de `origem`). Arquivo de credencial que não existe é pulado. Devolve a
/// pasta nova, para ser a casa do zylos (`ZYLOS_DADOS`) só desta sessão.
pub fn casa_isolada(
    base: &Path,
    sessao: &str,
    origem: &Path,
    credenciais: &[&str],
) -> std::io::Result<PathBuf> {
    let casa = base.join(sessao);
    if casa.exists() {
        std::fs::remove_dir_all(&casa)?;
    }
    std::fs::create_dir_all(&casa)?;
    for nome in credenciais {
        let de = origem.join(nome);
        if de.is_file() {
            let para = casa.join(nome);
            if let Some(pasta) = para.parent() {
                std::fs::create_dir_all(pasta)?;
            }
            std::fs::copy(&de, &para)?;
        }
    }
    Ok(casa)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ordem_intercala_e_e_estavel() {
        let tarefas = [1, 2, 3, 4, 5, 6];
        let o = ordem(7, &tarefas);
        assert_eq!(o, ordem(7, &tarefas), "mesma semente, mesma ordem");
        assert_ne!(o, ordem(8, &tarefas));
        assert_eq!(o.len(), 12);
        // Cada tarefa roda nas duas pontas, uma logo depois da outra.
        for par in o.chunks(2) {
            assert_eq!(par[0].0, par[1].0);
            assert_ne!(par[0].1, par[1].1);
        }
        // A ponta que vem primeiro varia (não é sempre a mesma).
        let primeiras: std::collections::BTreeSet<Ponta> = o.chunks(2).map(|p| p[0].1).collect();
        assert_eq!(primeiras.len(), 2, "{o:?}");
        // E as tarefas saem embaralhadas.
        let seq: Vec<u64> = o.chunks(2).map(|p| p[0].0).collect();
        assert_ne!(seq, tarefas);
    }

    #[test]
    fn reservado_nao_entra_no_ajuste() {
        let tarefas: Vec<u64> = (1..=20).collect();
        let c = Conjunto::separar(3, &tarefas, 25);
        assert_eq!(c.reservado.len(), 5);
        assert_eq!(c.ajuste.len(), 15);
        assert!(c.reservado.iter().all(|t| !c.ajuste.contains(t)));
        assert_eq!(c, Conjunto::separar(3, &tarefas, 25));
        assert_eq!(Conjunto::separar(3, &[1, 2], 10).reservado.len(), 1);
        assert!(Conjunto::separar(3, &[1, 2], 0).reservado.is_empty());
    }

    #[test]
    fn ponta_conferida_pelas_chaves_do_inicio() {
        let sem = |k: &str| (k == "A" || k == "B").then(|| "0".to_string());
        let com = |_: &str| None;
        let chaves = ["A", "B"];
        assert!(RegistroInicio::agora(Ponta::Sem, &chaves, &sem)
            .confere()
            .is_ok());
        assert!(RegistroInicio::agora(Ponta::Com, &chaves, &com)
            .confere()
            .is_ok());
        // Ponta trocada: recusa e diz qual chave.
        let erro = RegistroInicio::agora(Ponta::Com, &chaves, &sem)
            .confere()
            .unwrap_err();
        assert!(erro.contains("A, B"), "{erro}");
        let meio = |k: &str| (k == "A").then(|| "0".to_string());
        let erro = RegistroInicio::agora(Ponta::Sem, &chaves, &meio)
            .confere()
            .unwrap_err();
        assert!(erro.contains('B') && !erro.contains("A,"), "{erro}");
    }

    #[test]
    fn casa_nova_so_com_a_credencial() {
        let raiz = std::env::temp_dir().join(format!("zylos-receita-ab-{}", std::process::id()));
        let origem = raiz.join("origem");
        std::fs::create_dir_all(&origem).unwrap();
        std::fs::write(origem.join("chaves.toml"), "k").unwrap();
        std::fs::write(origem.join("execucoes.db"), "dados reais").unwrap();
        let casa = casa_isolada(
            &raiz.join("sessoes"),
            "s1",
            &origem,
            &["chaves.toml", "falta.toml"],
        )
        .unwrap();
        std::fs::write(casa.join("lixo"), "x").unwrap();
        // De novo: começa vazia outra vez.
        let casa = casa_isolada(&raiz.join("sessoes"), "s1", &origem, &["chaves.toml"]).unwrap();
        let nomes: Vec<String> = std::fs::read_dir(&casa)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(nomes, ["chaves.toml"]);
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn hash_do_plano_ignora_crlf() {
        assert_eq!(hash_plano("a\r\nb\r\n"), hash_plano("a\nb\n"));
        assert_ne!(hash_plano("a\nb\n"), hash_plano("a\nc\n"));
    }
}
