//! F46.9: permissão de publicar só em prefixos de ramo, com prazo (ideia do `publish grant` do
//! harness do openworker, MIT).
//!
//! Uma pessoa concede, por um tempo, publicar em ramos que começam com certos prefixos (por
//! exemplo `zylos/`). Antes de qualquer acesso à rede, [`crate::git::GitLocal`] confere a
//! permissão: ramo fora dos prefixos, concessão vencida ou revogada é recusado. Revogar vale na
//! hora e fica gravado no arquivo, se houver.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};

/// Uma permissão de publicar: só em ramos que casam com um dos `prefixos`, até `ate_unix`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Concessao {
    pub id: String,
    pub prefixos: Vec<String>,
    /// Fim da validade, em segundos desde a época Unix.
    pub ate_unix: u64,
    pub revogada: bool,
}

impl Concessao {
    fn cobre(&self, ramo: &str) -> bool {
        self.prefixos.iter().any(|p| prefixo_casa(p, ramo))
    }
}

/// Por que a publicação foi recusada.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Recusa {
    #[error("não há permissão para publicar ramos; peça uma concessão com prefixo e prazo")]
    SemConcessao,
    #[error("o ramo `{ramo}` está fora dos prefixos que a concessão permite")]
    ForaDoPrefixo { ramo: String },
    #[error("a concessão para publicar este ramo venceu; peça outra")]
    Vencida,
    #[error("a concessão para publicar este ramo foi revogada")]
    Revogada,
}

/// `zylos/` casa com `zylos/x`; `zylos` também casa com `zylos/x` (fronteira em `/`), mas nunca
/// com `zylosx`. Prefixo vazio não casa com nada.
pub fn prefixo_casa(prefixo: &str, ramo: &str) -> bool {
    let p = prefixo.trim_end_matches('/');
    !p.is_empty()
        && ramo
            .strip_prefix(p)
            .is_some_and(|resto| resto.starts_with('/'))
}

/// As concessões em vigor, com arquivo JSON opcional.
#[derive(Debug, Clone, Default)]
pub struct Concessoes {
    lista: Arc<RwLock<Vec<Concessao>>>,
    arquivo: Option<PathBuf>,
}

impl Concessoes {
    /// Lista vazia, só em memória.
    pub fn nova() -> Self {
        Self::default()
    }

    /// Lê o arquivo (se existir) e passa a gravar nele a cada mudança. Arquivo ilegível é erro:
    /// perder uma revogação em silêncio liberaria o que a pessoa fechou.
    pub fn carregar(arquivo: impl Into<PathBuf>) -> Result<Self, String> {
        let arquivo = arquivo.into();
        let lista = match std::fs::read(&arquivo) {
            Ok(b) => serde_json::from_slice(&b)
                .map_err(|e| format!("{} ilegível: {e}", arquivo.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("{}: {e}", arquivo.display())),
        };
        Ok(Concessoes {
            lista: Arc::new(RwLock::new(lista)),
            arquivo: Some(arquivo),
        })
    }

    /// Concede publicar nos `prefixos` por `duracao_s` segundos a partir de `agora`.
    pub fn conceder(
        &self,
        prefixos: Vec<String>,
        duracao_s: u64,
        agora: u64,
    ) -> Result<String, String> {
        let mut lista = self.lista.write().unwrap_or_else(|e| e.into_inner());
        let id = format!("c{}-{agora}", lista.len() + 1);
        let mut nova = lista.clone();
        nova.push(Concessao {
            id: id.clone(),
            prefixos,
            ate_unix: agora.saturating_add(duracao_s),
            revogada: false,
        });
        // Grava antes de valer: se o arquivo falha, a memória não diverge dele.
        self.gravar(&nova)?;
        *lista = nova;
        Ok(id)
    }

    /// Revoga na hora. `Ok(false)` se o id não existe.
    pub fn revogar(&self, id: &str) -> Result<bool, String> {
        let mut lista = self.lista.write().unwrap_or_else(|e| e.into_inner());
        let Some(i) = lista.iter().position(|c| c.id == id) else {
            return Ok(false);
        };
        // Revogar vale na memória mesmo se o arquivo falhar: fechar nunca espera o disco.
        lista[i].revogada = true;
        self.gravar(&lista)?;
        Ok(true)
    }

    /// Pode publicar `ramo` em `agora`? Vale a primeira concessão viva que cobre o ramo. Sem
    /// nenhuma viva que cubra, o motivo diz o que aconteceu com as que cobriam (revogada vence
    /// vencida); sem nenhuma que cubra, fora do prefixo; sem concessão, sem concessão.
    pub fn permite(&self, ramo: &str, agora: u64) -> Result<(), Recusa> {
        let lista = self.lista.read().unwrap_or_else(|e| e.into_inner());
        if lista.is_empty() {
            return Err(Recusa::SemConcessao);
        }
        let cobrem: Vec<&Concessao> = lista.iter().filter(|c| c.cobre(ramo)).collect();
        if cobrem.iter().any(|c| !c.revogada && agora < c.ate_unix) {
            return Ok(());
        }
        if cobrem.iter().any(|c| c.revogada) {
            Err(Recusa::Revogada)
        } else if !cobrem.is_empty() {
            Err(Recusa::Vencida)
        } else {
            Err(Recusa::ForaDoPrefixo {
                ramo: ramo.to_string(),
            })
        }
    }

    /// Escrita atômica: temporário ao lado + rename.
    fn gravar(&self, lista: &[Concessao]) -> Result<(), String> {
        let Some(arquivo) = &self.arquivo else {
            return Ok(());
        };
        gravar_atomico(
            arquivo,
            &serde_json::to_vec_pretty(lista).map_err(|e| e.to_string())?,
        )
    }
}

fn gravar_atomico(arquivo: &Path, corpo: &[u8]) -> Result<(), String> {
    if let Some(pai) = arquivo.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pai).map_err(|e| format!("{}: {e}", pai.display()))?;
    }
    let tmp = arquivo.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, corpo).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, arquivo).map_err(|e| format!("{}: {e}", arquivo.display()))
}

/// Segundos desde a época Unix, agora.
pub fn agora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com(prefixo: &str) -> (Concessoes, String) {
        let c = Concessoes::nova();
        let id = c.conceder(vec![prefixo.into()], 60, 1_000).unwrap();
        (c, id)
    }

    #[test]
    fn prefixo_certo_passa_e_fora_do_prefixo_recusa() {
        let (c, _) = com("zylos/");
        assert_eq!(c.permite("zylos/fix-1", 1_010), Ok(()));
        assert_eq!(
            c.permite("master", 1_010),
            Err(Recusa::ForaDoPrefixo {
                ramo: "master".into()
            })
        );
    }

    #[test]
    fn prefixo_casa_por_segmento() {
        assert!(prefixo_casa("zylos/", "zylos/x"));
        assert!(prefixo_casa("zylos", "zylos/x"));
        assert!(!prefixo_casa("zylos/", "zylosx"));
        assert!(!prefixo_casa("zylos/", "zylos"));
        assert!(!prefixo_casa("", "qualquer"));
        assert!(!prefixo_casa("/", "a/b"));
    }

    #[test]
    fn depois_do_prazo_recusa_como_vencida() {
        let (c, _) = com("zylos/");
        assert_eq!(c.permite("zylos/x", 1_060), Err(Recusa::Vencida));
    }

    #[test]
    fn sem_nenhuma_concessao_recusa() {
        assert_eq!(
            Concessoes::nova().permite("zylos/x", 0),
            Err(Recusa::SemConcessao)
        );
    }

    #[test]
    fn revogar_recusa_na_hora() {
        let (c, id) = com("zylos/");
        assert!(c.revogar(&id).unwrap());
        assert_eq!(c.permite("zylos/x", 1_001), Err(Recusa::Revogada));
        assert!(!c.revogar("nao-existe").unwrap());
    }

    #[test]
    fn recarregar_do_arquivo_mantem_a_revogacao() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("sub").join("concessoes.json");
        let c = Concessoes::carregar(&arq).unwrap();
        let id = c.conceder(vec!["zylos/".into()], 60, 1_000).unwrap();
        c.revogar(&id).unwrap();
        let de_novo = Concessoes::carregar(&arq).unwrap();
        assert_eq!(de_novo.permite("zylos/x", 1_001), Err(Recusa::Revogada));
        std::fs::write(&arq, "{quebrado").unwrap();
        assert!(Concessoes::carregar(&arq).is_err());
    }
}
