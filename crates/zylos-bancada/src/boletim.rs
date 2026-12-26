//! Item 84.2: boletim com a melhor nota de cada matéria.
//! Ideia de MakazhanAlpamys/Soup (Apache-2.0), item 84.2.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::prova::{Condicoes, Notas};

pub const LIMITE_DE_QUEDA: f64 = 0.05;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Versao {
    pub rotulo: String,
    pub condicoes: Condicoes,
    pub notas: Notas,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Boletim {
    pub versoes: Vec<Versao>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parecer {
    pub rotulo: String,
    pub limite: f64,
    pub materias: BTreeMap<String, Materia>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Materia {
    pub nota: f64,
    pub melhor: Option<(String, f64)>,
    pub queda: f64,
    pub reprovada: bool,
}

impl Parecer {
    pub fn aprovado(&self) -> bool {
        self.materias.values().all(|m| !m.reprovada)
    }

    pub fn em_markdown(&self) -> String {
        let mut saida = String::new();
        saida.push_str(&format!(
            "# Parecer: {}\n\nLimite de queda: {:.0} pontos.\n\n",
            self.rotulo,
            self.limite * 100.0
        ));
        saida.push_str("| Matéria | Nota | Melhor até hoje | Queda (pontos) | Situação |\n");
        saida.push_str("| --- | ---: | --- | ---: | --- |\n");
        for (nome, materia) in &self.materias {
            let melhor = match &materia.melhor {
                Some((rotulo, nota)) => format!("{nota:.2} ({rotulo})"),
                None => "—".to_string(),
            };
            // nota que subiu não é queda negativa
            let queda = format!("{:.1}", materia.queda.max(0.0) * 100.0);
            let situacao = if materia.reprovada {
                "reprovada"
            } else {
                "aprovada"
            };
            saida.push_str(&format!(
                "| {nome} | {:.2} | {melhor} | {queda} | {situacao} |\n",
                materia.nota
            ));
        }
        if self.aprovado() {
            saida.push_str("\nConclusão: aprovada.\n");
        } else {
            saida.push_str("\nConclusão: reprovada.\n");
        }
        saida
    }
}

impl Boletim {
    pub fn julgar(&self, versao: &Versao, limite: f64) -> Result<Parecer, String> {
        if versao.rotulo.trim().is_empty() {
            return Err("rótulo vazio".to_string());
        }
        if self.versoes.iter().any(|v| v.rotulo == versao.rotulo) {
            return Err(format!("rótulo já usado: {}", versao.rotulo));
        }
        if !(0.0..1.0).contains(&limite) {
            return Err(format!("limite fora de 0..1: {limite}"));
        }
        if versao.notas.is_empty() {
            return Err("versão sem nenhuma nota".to_string());
        }
        for (materia, nota) in &versao.notas {
            if !nota.is_finite() || !(0.0..=1.0).contains(nota) {
                return Err(format!("nota fora de 0..=1 na matéria {materia}: {nota}"));
            }
        }
        // Condições antes de qualquer comparação: uma nota melhor sob
        // condições diferentes não é comparável.
        for gravada in &self.versoes {
            let diferencas = versao.condicoes.diferencas(&gravada.condicoes);
            if !diferencas.is_empty() {
                return Err(format!(
                    "condições diferentes de {}: {}",
                    gravada.rotulo,
                    diferencas.join(", ")
                ));
            }
        }
        let mut materias = BTreeMap::new();
        for (nome, nota) in &versao.notas {
            let melhor = self
                .versoes
                .iter()
                .filter_map(|v| v.notas.get(nome).map(|n| (v.rotulo.clone(), *n)))
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            let (melhor, queda, reprovada) = match melhor {
                Some((rotulo, melhor_nota)) => {
                    let queda = melhor_nota - nota;
                    (Some((rotulo, melhor_nota)), queda, queda > limite + 1e-9)
                }
                None => (None, 0.0, false),
            };
            materias.insert(
                nome.clone(),
                Materia {
                    nota: *nota,
                    melhor,
                    queda,
                    reprovada,
                },
            );
        }
        // Matéria já vista que sumiu da versão nova é erro, não queda zero.
        for gravada in &self.versoes {
            for nome in gravada.notas.keys() {
                if !versao.notas.contains_key(nome) {
                    return Err(format!(
                        "matéria {nome} vista em {} sumiu da versão {}",
                        gravada.rotulo, versao.rotulo
                    ));
                }
            }
        }
        Ok(Parecer {
            rotulo: versao.rotulo.clone(),
            limite,
            materias,
        })
    }

    pub fn registrar(&mut self, versao: Versao, limite: f64) -> Result<Parecer, String> {
        let parecer = self.julgar(&versao, limite)?;
        if parecer.aprovado() {
            self.versoes.push(versao);
        }
        Ok(parecer)
    }

    pub fn abrir(caminho: &Path) -> Result<Boletim, String> {
        match std::fs::read_to_string(caminho) {
            Ok(texto) => serde_json::from_str(&texto)
                .map_err(|e| format!("JSON inválido em {}: {e}", caminho.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Boletim::default()),
            Err(e) => Err(format!("não consegui ler {}: {e}", caminho.display())),
        }
    }

    pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
        let texto = serde_json::to_string_pretty(self)
            .map_err(|e| format!("não consegui serializar o boletim: {e}"))?;
        let mut temporario = caminho.as_os_str().to_os_string();
        temporario.push(".tmp");
        let temporario = Path::new(&temporario);
        let mut arquivo = File::create(temporario)
            .map_err(|e| format!("não consegui criar {}: {e}", temporario.display()))?;
        arquivo
            .write_all(texto.as_bytes())
            .map_err(|e| format!("não consegui escrever em {}: {e}", temporario.display()))?;
        arquivo
            .sync_all()
            .map_err(|e| format!("não consegui sincronizar {}: {e}", temporario.display()))?;
        drop(arquivo);
        std::fs::rename(temporario, caminho).map_err(|e| {
            format!(
                "não consegui renomear {} para {}: {e}",
                temporario.display(),
                caminho.display()
            )
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn condicoes() -> Condicoes {
        Condicoes {
            precisao: "fp8".to_string(),
            compressao: "nenhuma".to_string(),
            pensar: "sim".to_string(),
            temperatura: 0.0,
            prova: "v1".to_string(),
        }
    }

    fn versao(rotulo: &str, notas: &[(&str, f64)]) -> Versao {
        Versao {
            rotulo: rotulo.to_string(),
            condicoes: condicoes(),
            notas: notas.iter().map(|(m, n)| (m.to_string(), *n)).collect(),
        }
    }

    fn pasta_temporaria(nome: &str) -> std::path::PathBuf {
        static CONTADOR: AtomicUsize = AtomicUsize::new(0);
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let pasta = std::env::temp_dir().join(format!(
            "zylos-bancada-boletim-{}-{nome}-{n}",
            std::process::id()
        ));
        std::fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn tres_primeiras_aprovadas_e_a_quarta_reprovada() {
        let mut boletim = Boletim::default();
        let versoes = [
            versao("90", &[("rust", 0.90), ("python", 0.90)]),
            versao("88", &[("rust", 0.88), ("python", 0.88)]),
            versao("86", &[("rust", 0.86), ("python", 0.86)]),
            versao("84", &[("rust", 0.84), ("python", 0.84)]),
        ];
        for (i, v) in versoes.iter().enumerate() {
            let parecer = boletim.registrar(v.clone(), LIMITE_DE_QUEDA).unwrap();
            if i < 3 {
                assert!(parecer.aprovado(), "versão {} deveria aprovar", v.rotulo);
            } else {
                assert!(!parecer.aprovado(), "versão 84 deveria reprovar");
            }
        }
        assert_eq!(boletim.versoes.len(), 3);
        assert_eq!(boletim.versoes[2].rotulo, "86");
    }

    #[test]
    fn queda_exatamente_de_cinco_pontos_passa() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        let parecer = boletim
            .registrar(versao("85", &[("rust", 0.85)]), LIMITE_DE_QUEDA)
            .unwrap();
        assert!(parecer.aprovado());
        assert_eq!(boletim.versoes.len(), 2);
    }

    #[test]
    fn precisao_diferente_da_erro_antes_da_comparacao() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        let mut nova = versao("91", &[("rust", 0.99)]);
        nova.condicoes.precisao = "fp16".to_string();
        let erro = boletim.julgar(&nova, LIMITE_DE_QUEDA).unwrap_err();
        assert!(
            erro.contains("precisão") || erro.contains("precisao"),
            "{erro}"
        );
        assert!(erro.contains("90"), "{erro}");
    }

    #[test]
    fn versao_reprovada_nao_entra() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        let parecer = boletim
            .registrar(versao("84", &[("rust", 0.84)]), LIMITE_DE_QUEDA)
            .unwrap();
        assert!(!parecer.aprovado());
        assert_eq!(boletim.versoes.len(), 1);
    }

    #[test]
    fn materia_sumida_da_erro() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(
                versao("90", &[("rust", 0.90), ("python", 0.90)]),
                LIMITE_DE_QUEDA,
            )
            .unwrap();
        let erro = boletim
            .julgar(&versao("89", &[("rust", 0.89)]), LIMITE_DE_QUEDA)
            .unwrap_err();
        assert!(erro.contains("python"), "{erro}");
    }

    #[test]
    fn gravar_e_abrir_devolve_igual() {
        let pasta = pasta_temporaria("ida-e-volta");
        let caminho = pasta.join("boletim.json");
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        boletim.gravar(&caminho).unwrap();
        let lido = Boletim::abrir(&caminho).unwrap();
        assert_eq!(lido, boletim);
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn json_estragado_da_erro() {
        let pasta = pasta_temporaria("json-estragado");
        let caminho = pasta.join("boletim.json");
        std::fs::write(&caminho, "{ nao e json").unwrap();
        assert!(Boletim::abrir(&caminho).is_err());
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn arquivo_inexistente_e_boletim_vazio() {
        let pasta = pasta_temporaria("inexistente");
        let lido = Boletim::abrir(&pasta.join("boletim.json")).unwrap();
        assert!(lido.versoes.is_empty());
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn materia_nova_entra_sem_melhor() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        let parecer = boletim
            .julgar(
                &versao("91", &[("rust", 0.91), ("go", 0.50)]),
                LIMITE_DE_QUEDA,
            )
            .unwrap();
        let go = &parecer.materias["go"];
        assert_eq!(go.melhor, None);
        assert_eq!(go.queda, 0.0);
        assert!(!go.reprovada);
    }

    #[test]
    fn markdown_tem_tabela_e_conclusao() {
        let mut boletim = Boletim::default();
        boletim
            .registrar(versao("90", &[("rust", 0.90)]), LIMITE_DE_QUEDA)
            .unwrap();
        let parecer = boletim
            .julgar(&versao("84", &[("rust", 0.84)]), LIMITE_DE_QUEDA)
            .unwrap();
        let texto = parecer.em_markdown();
        assert!(
            texto.contains("| rust | 0.84 | 0.90 (90) | 6.0 | reprovada |"),
            "{texto}"
        );
        assert!(texto.contains("Conclusão: reprovada."), "{texto}");
    }
}
