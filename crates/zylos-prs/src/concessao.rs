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
    #[error("arquivo de concessões ilegível: {motivo}")]
    Ilegivel { motivo: String },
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

/// Nome do arquivo das concessões dentro da pasta da fila.
pub const ARQUIVO: &str = "concessoes.json";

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
        let lista = ler_arquivo(&arquivo)?;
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
        let prefixos: Vec<String> = prefixos
            .into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.trim_end_matches('/').is_empty())
            .collect();
        if prefixos.is_empty() {
            return Err("prefixo vazio: informe ao menos um prefixo de ramo, como `zylos/`".into());
        }
        if duracao_s == 0 {
            return Err("duração zero: informe um prazo maior que zero".into());
        }
        let Some(arquivo) = &self.arquivo else {
            let mut lista = self.lista.write().unwrap_or_else(|e| e.into_inner());
            let mut id = format!("c{}-{agora}", lista.len() + 1);
            while lista.iter().any(|c| c.id == id) {
                id = format!("{id}-x");
            }
            let mut nova = lista.clone();
            nova.push(Concessao {
                id: id.clone(),
                prefixos,
                ate_unix: agora.saturating_add(duracao_s),
                revogada: false,
            });
            *lista = nova;
            return Ok(id);
        };
        let _trava = travar(arquivo)?;
        let mut lista = ler_arquivo(arquivo)?;
        let mut id = format!("c{}-{agora}", lista.len() + 1);
        while lista.iter().any(|c| c.id == id) {
            id = format!("{id}-x");
        }
        lista.push(Concessao {
            id: id.clone(),
            prefixos,
            ate_unix: agora.saturating_add(duracao_s),
            revogada: false,
        });
        gravar_atomico(
            arquivo,
            &serde_json::to_vec_pretty(&lista).map_err(|e| e.to_string())?,
        )?;
        *self.lista.write().unwrap_or_else(|e| e.into_inner()) = lista;
        Ok(id)
    }

    /// Revoga na hora. `Ok(false)` se o id não existe.
    pub fn revogar(&self, id: &str) -> Result<bool, String> {
        let Some(arquivo) = &self.arquivo else {
            let mut lista = self.lista.write().unwrap_or_else(|e| e.into_inner());
            let Some(i) = lista.iter().position(|c| c.id == id) else {
                return Ok(false);
            };
            lista[i].revogada = true;
            return Ok(true);
        };
        let _trava = travar(arquivo)?;
        let mut lista = ler_arquivo(arquivo)?;
        let Some(i) = lista.iter().position(|c| c.id == id) else {
            return Ok(false);
        };
        lista[i].revogada = true;
        // Quem decide é o arquivo (`permite` relê): se ele não grava, o erro sobe e a memória
        // não finge que a permissão saiu.
        gravar_atomico(
            arquivo,
            &serde_json::to_vec_pretty(&lista).map_err(|e| e.to_string())?,
        )?;
        *self.lista.write().unwrap_or_else(|e| e.into_inner()) = lista;
        Ok(true)
    }

    /// As concessões como foram carregadas, com as mudanças feitas por aqui.
    pub fn listar(&self) -> Vec<Concessao> {
        self.lista.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Pode publicar `ramo` em `agora`? Vale a primeira concessão viva que cobre o ramo. Sem
    /// nenhuma viva que cubra, o motivo diz o que aconteceu com as que cobriam (revogada vence
    /// vencida); sem nenhuma que cubra, fora do prefixo; sem concessão, sem concessão.
    pub fn permite(&self, ramo: &str, agora: u64) -> Result<(), Recusa> {
        // Com arquivo, relê a cada consulta: a revogação feita pela linha de comando, em
        // outro processo, tem de valer na hora.
        let lista = match &self.arquivo {
            Some(arquivo) => ler_arquivo(arquivo).map_err(|motivo| Recusa::Ilegivel { motivo })?,
            None => self.lista.read().unwrap_or_else(|e| e.into_inner()).clone(),
        };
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
}

/// Lê o arquivo de concessões; ausente é lista vazia, ilegível é erro.
fn ler_arquivo(arquivo: &Path) -> Result<Vec<Concessao>, String> {
    match std::fs::read(arquivo) {
        Ok(b) => {
            serde_json::from_slice(&b).map_err(|e| format!("{} ilegível: {e}", arquivo.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", arquivo.display())),
    }
}

/// Trava o arquivo ao lado do arquivo de concessões e devolve o handle, que solta a trava
/// ao cair. A pasta é criada se faltar.
fn travar(arquivo: &Path) -> Result<std::fs::File, String> {
    let trava = arquivo.with_extension("json.trava");
    if let Some(pai) = arquivo.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pai).map_err(|e| format!("{}: {e}", pai.display()))?;
    }
    let f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&trava)
        .map_err(|e| format!("{}: {e}", trava.display()))?;
    f.lock().map_err(|e| format!("{}: {e}", trava.display()))?;
    Ok(f)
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
    fn permite_rele_a_revogacao_de_outra_instancia() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("concessoes.json");
        let primeira = Concessoes::carregar(&arq).unwrap();
        let id = primeira
            .conceder(vec!["zylos/".into()], 600, 1_000)
            .unwrap();
        // Outra instância sobre o mesmo arquivo revoga; a primeira percebe na hora.
        let outra = Concessoes::carregar(&arq).unwrap();
        assert!(outra.revogar(&id).unwrap());
        assert_eq!(primeira.permite("zylos/x", 1_001), Err(Recusa::Revogada));
    }

    #[test]
    fn arquivo_quebrado_recusa_como_ilegivel() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("concessoes.json");
        let c = Concessoes::carregar(&arq).unwrap();
        c.conceder(vec!["zylos/".into()], 600, 1_000).unwrap();
        std::fs::write(&arq, "{quebrado").unwrap();
        assert!(matches!(
            c.permite("zylos/x", 1_000),
            Err(Recusa::Ilegivel { .. })
        ));
    }

    #[test]
    fn conceder_recusa_prefixo_vazio_e_duracao_zero() {
        let c = Concessoes::nova();
        assert!(c.conceder(vec!["".into()], 60, 1_000).is_err());
        assert!(c.conceder(vec!["/".into()], 60, 1_000).is_err());
        assert!(c.conceder(vec!["zylos/".into()], 0, 1_000).is_err());
        assert!(c.conceder(vec!["zylos/".into()], 60, 1_000).is_ok());
    }

    #[test]
    fn conceder_e_revogar_rele_o_arquivo_de_outra_instancia() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("concessoes.json");
        let primeira = Concessoes::carregar(&arq).unwrap();
        let id = primeira
            .conceder(vec!["zylos/".into()], 600, 1_000)
            .unwrap();
        let segunda = Concessoes::carregar(&arq).unwrap();
        assert!(segunda.revogar(&id).unwrap());
        // A primeira concede de novo sem perder a revogação da segunda.
        let id2 = primeira
            .conceder(vec!["zylos/".into()], 600, 1_000)
            .unwrap();
        assert_ne!(id, id2);
        let lista = Concessoes::carregar(&arq).unwrap().listar();
        assert!(lista.iter().any(|c| c.id == id && c.revogada));
        assert!(lista.iter().any(|c| c.id == id2 && !c.revogada));
    }

    #[test]
    fn oito_threads_concedem_sem_perder_nenhuma() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("concessoes.json");
        let mut handles = Vec::new();
        for _ in 0..8 {
            let arq = arq.clone();
            handles.push(std::thread::spawn(move || {
                let c = Concessoes::carregar(&arq).unwrap();
                c.conceder(vec!["zylos/".into()], 600, 1_000).unwrap()
            }));
        }
        let ids: Vec<String> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(ids.len(), 8);
        assert_eq!(
            ids.iter().collect::<std::collections::HashSet<_>>().len(),
            8
        );
        let de_novo = Concessoes::carregar(&arq).unwrap();
        assert_eq!(de_novo.listar().len(), 8);
    }

    #[test]
    fn prefixo_so_de_espacos_e_recusado() {
        let c = Concessoes::nova();
        assert!(c.conceder(vec!["   ".into()], 60, 1_000).is_err());
        assert!(c
            .conceder(vec!["  ".into(), " / ".into()], 60, 1_000)
            .is_err());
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
