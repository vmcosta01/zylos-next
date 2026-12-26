//! O que a pessoa decidiu sobre a extensão do navegador: a ligação e os sites liberados.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;
use zylos_extensao_nucleo::sites::{self, Site, Veredito};

use crate::identidade::Identidade;

/// Pedidos de site que esperam decisão; acima disso a extensão ouve um não.
const MAX_SITES_PEDIDOS: usize = 20;

/// Situação da ligação da extensão.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "situacao", rename_all = "snake_case")]
pub enum Ligacao {
    /// Nenhuma extensão chamou ainda.
    #[default]
    NaoPedida,
    /// A extensão chamou e espera o sim da pessoa.
    Esperando { desde: String },
    /// A pessoa aceitou; os pedidos da extensão valem como dela.
    Aceita { em: String, por: Identidade },
    /// A pessoa recusou ou desligou.
    Recusada,
}

/// O que fica em `estado.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estado {
    pub ligacao: Ligacao,
    pub sites: Vec<Site>,
    /// Sites que o painel pediu e a pessoa ainda não decidiu.
    #[serde(default)]
    pub pedidos: Vec<Site>,
}

/// Estado da extensão, compartilhado entre a porta principal e a da extensão.
#[derive(Clone)]
pub struct ExtensaoState {
    pasta: Arc<PathBuf>,
    token: Arc<str>,
    estado: Arc<Mutex<Estado>>,
    parar: Arc<Mutex<CancellationToken>>,
}

impl ExtensaoState {
    /// Lê `estado.json` de `pasta` e sorteia o token desta partida.
    ///
    /// Arquivo ilegível vale como ligação recusada e nenhum site liberado; ele só é trocado
    /// quando a pessoa decidir de novo.
    pub fn carregar(pasta: PathBuf) -> Self {
        let estado = match std::fs::read(pasta.join("estado.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| recusado(&e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Estado::default(),
            Err(e) => recusado(&e),
        };
        Self {
            pasta: Arc::new(pasta),
            token: hex::encode(rand::random::<[u8; 32]>()).into(),
            estado: Arc::new(Mutex::new(estado)),
            parar: Arc::default(),
        }
    }

    /// Pasta da extensão nos dados do zylos.
    pub fn pasta(&self) -> &PathBuf {
        &self.pasta
    }

    /// Token que a ponte precisa apresentar nesta partida.
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Cópia do estado atual.
    pub fn atual(&self) -> Estado {
        self.trancar().clone()
    }

    /// Marca a primeira chegada da extensão e devolve a situação.
    pub fn chegou(&self) -> Result<Ligacao, String> {
        let mut estado = self.trancar();
        if estado.ligacao == Ligacao::NaoPedida {
            self.trocar(&mut estado, |e| {
                e.ligacao = Ligacao::Esperando { desde: agora() }
            })?;
        }
        Ok(estado.ligacao.clone())
    }

    /// Guarda o sim de quem aceitou.
    pub fn aceitar(&self, por: Identidade) -> Result<(), String> {
        self.trocar(&mut self.trancar(), |e| {
            e.ligacao = Ligacao::Aceita { em: agora(), por }
        })
    }

    /// Recusa ou desliga: corta na hora o que estiver aberto, mesmo se o disco falhar.
    pub fn desligar(&self) -> Result<(), String> {
        let mut estado = self.trancar();
        estado.ligacao = Ligacao::Recusada;
        let antigo = std::mem::take(&mut *destravar(self.parar.lock()));
        antigo.cancel();
        self.gravar(&estado)
    }

    /// Sinal que dispara no próximo [`Self::desligar`].
    pub fn parar(&self) -> CancellationToken {
        destravar(self.parar.lock()).clone()
    }

    /// Libera um site e tira o pedido dele da espera.
    pub fn liberar_site(&self, entrada: &str) -> Result<(), String> {
        let site = site_permitido(entrada)?;
        self.trocar(&mut self.trancar(), |e| {
            e.pedidos.retain(|s| s.host != site.host);
            e.sites.retain(|s| s.host != site.host);
            e.sites.push(site);
        })
    }

    /// Tira um site da lista e da espera. Vale para a próxima leitura.
    pub fn remover_site(&self, entrada: &str) -> Result<(), String> {
        let site = sites::normalizar(entrada)?;
        self.trocar(&mut self.trancar(), |e| {
            e.pedidos.retain(|s| s.host != site.host);
            e.sites.retain(|s| s.host != site.host);
        })
    }

    /// Guarda o pedido do painel para a pessoa decidir no aplicativo.
    pub fn pedir_site(&self, entrada: &str) -> Result<(), String> {
        let site = site_permitido(entrada)?;
        let mut estado = self.trancar();
        if estado.sites.contains(&site) || estado.pedidos.contains(&site) {
            return Ok(());
        }
        if estado.pedidos.len() >= MAX_SITES_PEDIDOS {
            return Err("há pedidos demais esperando; decida no zylos primeiro".to_string());
        }
        self.trocar(&mut estado, |e| e.pedidos.push(site))
    }

    fn trancar(&self) -> MutexGuard<'_, Estado> {
        destravar(self.estado.lock())
    }

    /// Muda o estado só se a gravação der certo.
    fn trocar(&self, estado: &mut Estado, mudar: impl FnOnce(&mut Estado)) -> Result<(), String> {
        let mut novo = estado.clone();
        mudar(&mut novo);
        self.gravar(&novo)?;
        *estado = novo;
        Ok(())
    }

    fn gravar(&self, estado: &Estado) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(estado).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&*self.pasta).map_err(|e| e.to_string())?;
        let arquivo = self.pasta.join("estado.json");
        zylos_pensar::escrita_segura::gravar_atomico(&arquivo, &json, 3)
            .map_err(|e| format!("não deu para guardar a decisão: {e}"))
    }
}

fn recusado(motivo: &dyn std::fmt::Display) -> Estado {
    tracing::warn!("extensão: estado.json ilegível ({motivo}); ligação recusada até nova decisão");
    Estado {
        ligacao: Ligacao::Recusada,
        ..Estado::default()
    }
}

/// O site normalizado, se não for bloqueado de fábrica.
fn site_permitido(entrada: &str) -> Result<Site, String> {
    let site = sites::normalizar(entrada)?;
    match sites::avaliar(&format!("https://{}/", site.host), &[]) {
        Veredito::Bloqueado { motivo } => Err(motivo),
        _ => Ok(site),
    }
}

fn agora() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn destravar<T>(trava: Result<T, PoisonError<T>>) -> T {
    trava.unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn novo() -> (tempfile::TempDir, ExtensaoState) {
        let pasta = tempfile::tempdir().unwrap();
        let st = ExtensaoState::carregar(pasta.path().to_path_buf());
        (pasta, st)
    }

    #[test]
    fn decisoes_sobrevivem_a_reinicio_com_token_novo() {
        let (pasta, st) = novo();
        assert!(matches!(st.chegou(), Ok(Ligacao::Esperando { .. })));
        st.aceitar(Identidade::local()).unwrap();
        st.liberar_site("*.exemplo.com").unwrap();
        st.pedir_site("outro.com").unwrap();

        let depois = ExtensaoState::carregar(pasta.path().to_path_buf());
        assert!(matches!(depois.chegou(), Ok(Ligacao::Aceita { .. })));
        assert_eq!(depois.atual(), st.atual());
        assert_eq!(depois.token().len(), 64);
        assert_ne!(depois.token(), st.token());
    }

    #[test]
    fn arquivo_ilegivel_falha_fechado_sem_sobrescrever() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("estado.json");
        std::fs::write(&arquivo, "{quebrado").unwrap();
        let st = ExtensaoState::carregar(pasta.path().to_path_buf());
        assert_eq!(st.chegou(), Ok(Ligacao::Recusada));
        assert_eq!(std::fs::read_to_string(&arquivo).unwrap(), "{quebrado");
    }

    #[test]
    fn desligar_corta_o_aberto_e_aceitar_reabre() {
        let (_pasta, st) = novo();
        st.aceitar(Identidade::local()).unwrap();
        let aberto = st.parar();
        st.desligar().unwrap();
        assert!(aberto.is_cancelled());
        assert_eq!(st.chegou(), Ok(Ligacao::Recusada));
        st.aceitar(Identidade::local()).unwrap();
        assert!(!st.parar().is_cancelled());
    }

    #[test]
    fn site_pedido_so_vale_depois_de_liberado() {
        let (_pasta, st) = novo();
        st.pedir_site("https://exemplo.com/pagina?x=1").unwrap();
        assert!(st.atual().sites.is_empty());
        st.liberar_site("exemplo.com").unwrap();
        assert_eq!(st.atual().sites[0].host, "exemplo.com");
        assert!(st.atual().pedidos.is_empty());
        st.remover_site("exemplo.com").unwrap();
        assert!(st.atual().sites.is_empty());
    }

    #[test]
    fn banco_nao_entra_nem_por_pedido() {
        let (_pasta, st) = novo();
        assert!(st.liberar_site("bb.com.br").is_err());
        assert!(st.pedir_site("www.itau.com.br").is_err());
        assert_eq!(st.atual(), Estado::default());
    }

    #[test]
    fn pedidos_de_site_tem_limite() {
        let (_pasta, st) = novo();
        for n in 0..20 {
            st.pedir_site(&format!("s{n}.com")).unwrap();
        }
        assert!(st.pedir_site("s20.com").is_err());
        assert!(st.pedir_site("s3.com").is_ok());
    }
}
