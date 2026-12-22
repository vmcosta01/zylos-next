//! Aprovação na instalação: um `ganchos.toml` só vale depois que o dono aprova.
//!
//! O arquivo de aprovações guarda uma **cópia do conteúdo aprovado**, e é dela que os ganchos
//! ativos saem, nunca do arquivo atual. Assim:
//! - arquivo que mudou depois da aprovação: continua valendo a versão aprovada, e a nova fica
//!   esperando aprovação (o agente não afrouxa uma regra editando o arquivo);
//! - arquivo apagado: a versão aprovada continua valendo até o dono usar `remover`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::{ler_toml, Gancho};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aprovada {
    pub conteudo: String,
    pub hash: String,
    pub aprovado_em: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Dados {
    #[serde(default)]
    fontes: BTreeMap<String, Aprovada>,
}

#[derive(Debug, Clone, Default)]
pub struct Aprovacoes {
    caminho: PathBuf,
    dados: Dados,
}

pub fn hash(texto: &str) -> String {
    Sha256::digest(texto.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Aprovacoes {
    /// Abre (arquivo inexistente = nenhuma aprovação; ilegível = erro).
    pub fn abrir(caminho: &Path) -> Result<Self, String> {
        let dados = match std::fs::read_to_string(caminho) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", caminho.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Dados::default(),
            Err(e) => return Err(format!("{}: {e}", caminho.display())),
        };
        Ok(Aprovacoes {
            caminho: caminho.to_path_buf(),
            dados,
        })
    }

    /// Grava num temporário ao lado e troca (nunca deixa o arquivo pela metade).
    pub fn salvar(&self) -> Result<(), String> {
        if let Some(p) = self.caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        let tmp = self.caminho.with_extension("json.tmp");
        let texto = serde_json::to_string_pretty(&self.dados).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, texto).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &self.caminho).map_err(|e| format!("{}: {e}", self.caminho.display()))
    }

    pub fn aprovar(&mut self, fonte: &str, conteudo: &str) {
        self.dados.fontes.insert(
            fonte.to_string(),
            Aprovada {
                conteudo: conteudo.to_string(),
                hash: hash(conteudo),
                aprovado_em: chrono::Utc::now().to_rfc3339(),
            },
        );
    }

    pub fn remover(&mut self, fonte: &str) -> bool {
        self.dados.fontes.remove(fonte).is_some()
    }

    /// O conteúdo aprovado desta fonte (`Err` se a cópia não bate com o hash gravado: o
    /// arquivo de aprovações foi mexido à mão).
    pub fn aprovado(&self, fonte: &str) -> Option<Result<&str, String>> {
        self.dados.fontes.get(fonte).map(|a| {
            if hash(&a.conteudo) == a.hash {
                Ok(a.conteudo.as_str())
            } else {
                Err(format!(
                    "{fonte}: a cópia aprovada não confere com o hash; aprove de novo"
                ))
            }
        })
    }

    pub fn fontes(&self) -> impl Iterator<Item = &str> {
        self.dados.fontes.keys().map(String::as_str)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    /// Aprovada e igual ao arquivo.
    Aprovada,
    /// O arquivo existe e nunca foi aprovado: não vale.
    Pendente,
    /// Aprovada, mas o arquivo mudou: vale a versão aprovada.
    Mudou,
    /// Aprovada, mas o arquivo sumiu: vale a versão aprovada.
    Apagada,
    /// Nem arquivo nem aprovação.
    Ausente,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstadoFonte {
    pub fonte: String,
    pub situacao: Situacao,
    /// Os ganchos que valem (os da versão aprovada); numa pendente, os do arquivo atual.
    pub ganchos: Vec<Gancho>,
    pub erro: Option<String>,
}

/// O caminho como as aprovações o guardam: a pasta resolvida (sem `..` nem atalhos) e o nome
/// do arquivo. A CLI e o gateway usam a mesma forma, e um arquivo apagado ainda casa.
pub fn normalizar(p: &Path) -> PathBuf {
    match (p.parent(), p.file_name()) {
        (Some(pai), Some(nome)) if !pai.as_os_str().is_empty() => std::fs::canonicalize(pai)
            .map(|c| sem_prefixo_verbatim(c).join(nome))
            .unwrap_or_else(|_| p.to_path_buf()),
        _ => p.to_path_buf(),
    }
}

/// No Windows o `canonicalize` devolve `\\?\C:\...`; a forma guardada é a de sempre (`C:\...`).
fn sem_prefixo_verbatim(p: PathBuf) -> PathBuf {
    let t = p.to_string_lossy();
    match t.strip_prefix(r"\\?\") {
        Some(resto) if !resto.starts_with("UNC\\") => PathBuf::from(resto),
        _ => p,
    }
}

/// A situação de cada fonte.
pub fn estado(fontes: &[PathBuf], ap: &Aprovacoes) -> Vec<EstadoFonte> {
    fontes
        .iter()
        .map(|p| {
            let p = normalizar(p);
            let fonte = p.display().to_string();
            let atual = std::fs::read_to_string(&p).ok();
            let (aprovado, erro_hash) = match ap.aprovado(&fonte) {
                None => (None, None),
                Some(Ok(t)) => (Some(t), None),
                Some(Err(m)) => (Some(""), Some(m)),
            };
            let situacao = match (&atual, aprovado) {
                (None, None) => Situacao::Ausente,
                (Some(_), None) => Situacao::Pendente,
                (None, Some(_)) => Situacao::Apagada,
                (Some(a), Some(b)) if a == b => Situacao::Aprovada,
                (_, Some(_)) if erro_hash.is_some() => Situacao::Mudou,
                (Some(_), Some(_)) => Situacao::Mudou,
            };
            let texto = aprovado.or(atual.as_deref()).unwrap_or_default();
            let (ganchos, erro) = if let Some(m) = erro_hash {
                (Vec::new(), Some(m))
            } else if texto.is_empty() {
                (Vec::new(), None)
            } else {
                match ler_toml(texto, &fonte) {
                    Ok(g) => (g, None),
                    Err(e) => (Vec::new(), Some(e)),
                }
            };
            EstadoFonte {
                fonte,
                situacao,
                ganchos,
                erro,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UM: &str = "[[gancho]]\nnome = \"um\"\nevento = \"fim_sessao\"\ntipo = \"comando\"\ncomando = \"true\"\n";
    const DOIS: &str = "[[gancho]]\nnome = \"dois\"\nevento = \"fim_sessao\"\ntipo = \"comando\"\ncomando = \"true\"\n";

    #[test]
    fn versao_aprovada_vale_mesmo_mudando_ou_sumindo() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("ganchos.toml");
        let ap_arq = d.path().join("ganchos-aprovados.json");
        std::fs::write(&arq, UM).unwrap();
        let fontes = vec![arq.clone(), d.path().join("outro.toml")];

        let mut ap = Aprovacoes::abrir(&ap_arq).unwrap();
        let e = estado(&fontes, &ap);
        assert_eq!(e[0].situacao, Situacao::Pendente);
        assert_eq!(e[1].situacao, Situacao::Ausente);

        ap.aprovar(&normalizar(&arq).display().to_string(), UM);
        ap.salvar().unwrap();
        let ap = Aprovacoes::abrir(&ap_arq).unwrap();
        assert_eq!(estado(&fontes, &ap)[0].situacao, Situacao::Aprovada);

        std::fs::write(&arq, DOIS).unwrap();
        let e = estado(&fontes, &ap);
        assert_eq!(e[0].situacao, Situacao::Mudou);
        assert_eq!(e[0].ganchos[0].nome, "um");

        std::fs::remove_file(&arq).unwrap();
        let e = estado(&fontes, &ap);
        assert_eq!(e[0].situacao, Situacao::Apagada);
        assert_eq!(e[0].ganchos[0].nome, "um");
    }

    #[test]
    fn copia_mexida_a_mao_nao_vale() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("ganchos.toml");
        let ap_arq = d.path().join("ap.json");
        std::fs::write(&arq, UM).unwrap();
        let fonte = normalizar(&arq).display().to_string();
        let mut ap = Aprovacoes::abrir(&ap_arq).unwrap();
        ap.aprovar(&fonte, UM);
        ap.salvar().unwrap();
        // Alguém troca a cópia aprovada sem passar pela CLI (o hash não bate mais).
        let t = std::fs::read_to_string(&ap_arq).unwrap();
        // Troca só o nome dentro do texto guardado (`\"um\"` no JSON): trocar "um" solto
        // também mexia no caminho da pasta temporária quando o nome sorteado tinha "um".
        let mexida = t.replace("\\\"um\\\"", "\\\"outro\\\"");
        assert_ne!(mexida, t, "o texto aprovado devia conter o nome do gancho");
        std::fs::write(&ap_arq, mexida).unwrap();
        let ap = Aprovacoes::abrir(&ap_arq).unwrap();
        assert!(matches!(ap.aprovado(&fonte), Some(Err(_))));
        let e = estado(std::slice::from_ref(&arq), &ap);
        assert!(e[0].ganchos.is_empty());
        assert!(e[0].erro.is_some());
        assert!(crate::Ganchos::carregar_estrito(&[arq], &ap).is_err());
    }

    #[test]
    fn arquivo_ilegivel_e_erro() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.json");
        std::fs::write(&p, "{não é json").unwrap();
        assert!(Aprovacoes::abrir(&p).is_err());
    }
}
