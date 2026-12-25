//! Prova com a força certa: cada comportamento exige um nível de prova, e só
//! evidência de nível igual ou maior conta. Casos gravados provam `Teste`; o
//! app rodando prova `AppRodando`. Leitura é a mais fraca.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::Res;

/// Força da prova, do mais fraco ao mais forte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NivelProva {
    Leitura,
    Teste,
    AppRodando,
}

/// Estado de um comportamento diante das evidências.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Provado,
    Refutado,
    Incerto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evidencia {
    pub nivel: NivelProva,
    pub favoravel: bool,
    pub fonte: String,
    /// SHA-256 do plugin que gerou a prova.
    #[serde(default)]
    pub porte: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comportamento {
    pub nome: String,
    pub exigido: NivelProva,
    /// Casos da gravação que exercitam o comportamento: é por eles que o portão prova `Teste`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub casos: Vec<String>,
    #[serde(default)]
    pub evidencias: Vec<Evidencia>,
}

impl Comportamento {
    /// Refuta a evidência contrária do nível exigido; um teste contrário refuta sempre.
    pub fn status(&self) -> Status {
        let refuta = self.exigido.min(NivelProva::Teste);
        if self
            .evidencias
            .iter()
            .any(|e| !e.favoravel && e.nivel >= refuta)
        {
            return Status::Refutado;
        }
        if self
            .evidencias
            .iter()
            .any(|e| e.favoravel && e.nivel >= self.exigido)
        {
            return Status::Provado;
        }
        Status::Incerto
    }
}

/// Nome do arquivo do livro de provas na pasta de dados.
pub const ARQ_PROVAS: &str = "provas.json";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Livro {
    pub comportamentos: BTreeMap<String, Comportamento>,
}

impl Livro {
    /// Declara um comportamento. Nunca baixa o nível já exigido.
    pub fn exigir(&mut self, nome: &str, nivel: NivelProva) {
        match self.comportamentos.get_mut(nome) {
            Some(c) => c.exigido = c.exigido.max(nivel),
            None => {
                self.comportamentos.insert(
                    nome.to_string(),
                    Comportamento {
                        nome: nome.to_string(),
                        exigido: nivel,
                        casos: Vec::new(),
                        evidencias: Vec::new(),
                    },
                );
            }
        }
    }

    /// Anota evidência num comportamento já declarado.
    pub fn anotar(&mut self, nome: &str, evidencia: Evidencia) -> Res<()> {
        match self.comportamentos.get_mut(nome) {
            Some(c) => {
                c.evidencias.push(evidencia);
                Ok(())
            }
            None => Err(crate::ErroAssimilador::Gravacao(format!(
                "comportamento não declarado: {nome}"
            ))),
        }
    }

    /// Descarta evidência cujo `porte` não é esse sha: prova de um porte não vale para outro.
    pub fn so_do_porte(&mut self, sha: &str) {
        for comportamento in self.comportamentos.values_mut() {
            comportamento
                .evidencias
                .retain(|e| e.porte.as_deref() == Some(sha));
        }
    }

    /// Nomes dos comportamentos que ainda não estão provados.
    pub fn pendentes(&self) -> Vec<String> {
        self.comportamentos
            .values()
            .filter(|c| c.status() != Status::Provado)
            .map(|c| c.nome.clone())
            .collect()
    }

    /// Resumo de uma linha: "5 provados, 1 refutados, 2 incertos".
    pub fn resumo(&self) -> String {
        let contar = |status: Status| {
            self.comportamentos
                .values()
                .filter(|c| c.status() == status)
                .count()
        };
        format!(
            "{} provados, {} refutados, {} incertos",
            contar(Status::Provado),
            contar(Status::Refutado),
            contar(Status::Incerto)
        )
    }

    /// Lê o livro de um arquivo JSON (começa vazio se não existir).
    pub fn carregar(caminho: &Path) -> Res<Livro> {
        if !caminho.exists() {
            return Ok(Livro::default());
        }
        Ok(serde_json::from_str(&std::fs::read_to_string(caminho)?)?)
    }

    /// Grava o livro como JSON em um arquivo.
    pub fn gravar(&self, caminho: &Path) -> Res<()> {
        if let Some(pasta) = caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(pasta)?;
        }
        std::fs::write(caminho, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn comportamento(exigido: NivelProva) -> Comportamento {
        Comportamento {
            nome: "x".into(),
            exigido,
            casos: Vec::new(),
            evidencias: Vec::new(),
        }
    }

    fn ev(nivel: NivelProva, favoravel: bool) -> Evidencia {
        Evidencia {
            nivel,
            favoravel,
            fonte: "teste".into(),
            porte: None,
        }
    }

    #[test]
    fn escada_de_status() {
        let mut c = comportamento(NivelProva::Teste);
        assert_eq!(c.status(), Status::Incerto);
        c.evidencias.push(ev(NivelProva::Leitura, true));
        assert_eq!(c.status(), Status::Incerto);
        c.evidencias.push(ev(NivelProva::Leitura, false));
        assert_eq!(c.status(), Status::Incerto);
        c.evidencias.push(ev(NivelProva::Teste, false));
        assert_eq!(c.status(), Status::Refutado);

        let mut c = comportamento(NivelProva::Teste);
        c.evidencias.push(ev(NivelProva::Teste, true));
        assert_eq!(c.status(), Status::Provado);
        c.evidencias.push(ev(NivelProva::Leitura, false));
        assert_eq!(c.status(), Status::Provado);
        c.evidencias.push(ev(NivelProva::AppRodando, false));
        assert_eq!(c.status(), Status::Refutado);

        let mut c = comportamento(NivelProva::Leitura);
        c.evidencias.push(ev(NivelProva::Leitura, true));
        assert_eq!(c.status(), Status::Provado);
        c.evidencias.push(ev(NivelProva::Leitura, false));
        assert_eq!(c.status(), Status::Refutado);

        let mut c = comportamento(NivelProva::AppRodando);
        c.evidencias.push(ev(NivelProva::Teste, true));
        assert_eq!(c.status(), Status::Incerto);
        c.evidencias.push(ev(NivelProva::AppRodando, true));
        assert_eq!(c.status(), Status::Provado);
    }

    #[test]
    fn exigir_nunca_baixa() {
        let mut livro = Livro::default();
        livro.exigir("x", NivelProva::AppRodando);
        livro.exigir("x", NivelProva::Leitura);
        assert_eq!(livro.comportamentos["x"].exigido, NivelProva::AppRodando);
        livro.exigir("x", NivelProva::Teste);
        assert_eq!(livro.comportamentos["x"].exigido, NivelProva::AppRodando);
    }

    #[test]
    fn anotar_desconhecido_e_erro() {
        let mut livro = Livro::default();
        assert!(livro.anotar("x", ev(NivelProva::Teste, true)).is_err());
        livro.exigir("x", NivelProva::Teste);
        assert!(livro.anotar("x", ev(NivelProva::Teste, true)).is_ok());
    }

    #[test]
    fn pendentes_e_resumo() {
        let mut livro = Livro::default();
        livro.exigir("a", NivelProva::Teste);
        livro.exigir("b", NivelProva::Teste);
        livro.exigir("c", NivelProva::Teste);
        livro.anotar("a", ev(NivelProva::Teste, true)).unwrap();
        livro.anotar("b", ev(NivelProva::Teste, false)).unwrap();
        assert_eq!(livro.pendentes(), vec!["b", "c"]);
        assert_eq!(livro.resumo(), "1 provados, 1 refutados, 1 incertos");
    }

    #[test]
    fn ida_e_volta_json() {
        let mut livro = Livro::default();
        livro.exigir("x", NivelProva::AppRodando);
        livro.anotar("x", ev(NivelProva::Teste, true)).unwrap();
        let pasta = std::env::temp_dir().join(format!("zylos-forca-{}", std::process::id()));
        let caminho = pasta.join("livro.json");
        livro.gravar(&caminho).unwrap();
        let lido = Livro::carregar(&caminho).unwrap();
        assert_eq!(lido, livro);
        std::fs::remove_dir_all(&pasta).unwrap();
    }
}
