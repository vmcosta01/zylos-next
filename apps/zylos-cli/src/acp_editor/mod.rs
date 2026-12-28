//! O lado do editor na ponte (27.23 e 27.24): anuncia ao gateway o que o editor empresta,
//! busca os pedidos das ferramentas do bot e os roda aqui, na máquina da pessoa.

use std::collections::HashMap;
use std::sync::Arc;

use rand::rngs::OsRng;
use rand::RngCore;
use reqwest::StatusCode;
use serde_json::Value;
use tokio::time::{sleep, timeout, Duration};
use tokio_util::sync::{CancellationToken, DropGuard};
use tracing::{debug, warn};

use zylos_acp::agente::Sessao;
use zylos_ferramentas::editor::{Anuncio, FerramentaMcp, Pedido, Resposta, Resultado};
use zylos_ferramentas::{Contexto, ErroFerramenta, Ferramenta, Saida};

mod arquivos;
mod comandos;
mod servidores;

const ESPERA_INICIAL: Duration = Duration::from_secs(1);
const ESPERA_MAXIMA: Duration = Duration::from_secs(15);

/// Uma sessão do editor ligada ao gateway. Largar a ponte para o laço e a desliga.
pub struct Ponte {
    id: String,
    _parar: DropGuard,
}

/// O que cada pedido usa para rodar.
struct Lado {
    http: reqwest::Client,
    /// Endereço da ponte no gateway.
    url: String,
    sessao: Sessao,
    /// Dos servidores MCP do editor. Segurá-las mantém os servidores vivos.
    ferramentas: Vec<Arc<dyn Ferramenta>>,
    anuncio: Anuncio,
}

impl Ponte {
    /// Anuncia e começa a atender. `None`: o editor não oferece nada, ou o gateway é antigo e
    /// não tem a rota; a conversa segue só com as ferramentas do bot.
    pub async fn abrir(
        http: reqwest::Client,
        base: &str,
        sessao: Sessao,
        mcp: &[Value],
    ) -> Option<Ponte> {
        let ferramentas = servidores::conectar(mcp).await;
        let anuncio = montar_anuncio(&sessao, &ferramentas, na_mesma_maquina(base));
        if !anuncio.arquivos && anuncio.mcp.is_empty() {
            return None;
        }
        let id = gerar_id();
        let lado = Arc::new(Lado {
            http,
            url: format!("{}/api/v1/editor/pontes/{id}", base.trim_end_matches('/')),
            sessao,
            ferramentas,
            anuncio,
        });
        if let Err(erro) = lado.anunciar().await {
            warn!(%erro, "o gateway não ligou os arquivos, o terminal e os servidores MCP do editor; seguem só as ferramentas do bot");
            return None;
        }
        let parar = CancellationToken::new();
        tokio::spawn(atender(lado, parar.clone()));
        Some(Ponte {
            id,
            _parar: parar.drop_guard(),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

fn gerar_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// O gateway está nesta máquina? Só então a pasta do editor é uma pasta que ele também vê.
fn na_mesma_maquina(base: &str) -> bool {
    reqwest::Url::parse(base)
        .is_ok_and(|u| matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")))
}

fn montar_anuncio(
    sessao: &Sessao,
    ferramentas: &[Arc<dyn Ferramenta>],
    mesma_maquina: bool,
) -> Anuncio {
    let editor = &sessao.editor;
    // Só ler deixaria o bot editando uma pasta e lendo outra.
    let arquivos = editor.ler_arquivo && editor.escrever_arquivo;
    Anuncio {
        editor: editor.nome.clone().unwrap_or_default(),
        sistema: std::env::consts::OS.to_string(),
        pasta: sessao.cwd.to_string_lossy().into_owned(),
        mesma_maquina,
        arquivos,
        terminal: editor.terminal && arquivos,
        mcp: ferramentas
            .iter()
            .map(|f| FerramentaMcp {
                nome: f.perfil().nome.clone(),
                descricao: f.perfil().descricao.clone(),
                esquema: f.perfil().esquema.clone(),
            })
            .collect(),
    }
}

/// Busca os pedidos até a ponte ser largada; aí cancela o que roda e desliga.
async fn atender(lado: Arc<Lado>, parar: CancellationToken) {
    let mut espera = ESPERA_INICIAL;
    let mut rodando: HashMap<String, CancellationToken> = HashMap::new();
    loop {
        let busca = tokio::select! {
            _ = parar.cancelled() => break,
            r = lado.buscar() => r,
        };
        match busca {
            Ok(pedidos) => {
                espera = ESPERA_INICIAL;
                // A tarefa cancela o próprio token quando acaba.
                rodando.retain(|_, t| !t.is_cancelled());
                for pedido in pedidos {
                    match pedido {
                        Pedido::Chamar {
                            id,
                            ferramenta,
                            argumentos,
                        } => {
                            let token = parar.child_token();
                            rodando.insert(id.clone(), token.clone());
                            tokio::spawn(lado.clone().tratar(id, ferramenta, argumentos, token));
                        }
                        Pedido::Cancelar { id } => {
                            if let Some(token) = rodando.remove(&id) {
                                token.cancel();
                            }
                        }
                    }
                }
            }
            Err(erro) => {
                debug!(%erro, "a busca de pedidos do gateway falhou; tentando de novo");
                tokio::select! {
                    _ = parar.cancelled() => break,
                    _ = sleep(espera) => {}
                }
                espera = (espera * 2).min(ESPERA_MAXIMA);
            }
        }
    }
    let _ = timeout(Duration::from_secs(3), lado.http.delete(&lado.url).send()).await;
}

impl Lado {
    async fn anunciar(&self) -> reqwest::Result<()> {
        let r = self.http.put(&self.url).json(&self.anuncio).send().await?;
        r.error_for_status().map(|_| ())
    }

    async fn buscar(&self) -> reqwest::Result<Vec<Pedido>> {
        #[derive(serde::Deserialize)]
        struct Pedidos {
            pedidos: Vec<Pedido>,
        }
        let r = self
            .http
            .get(format!("{}/pedidos?esperar=25", self.url))
            .timeout(Duration::from_secs(40))
            .send()
            .await?;
        if r.status() == StatusCode::NOT_FOUND {
            // O gateway reiniciou e esqueceu a ponte.
            self.anunciar().await?;
            return Ok(vec![]);
        }
        let p: Pedidos = r.error_for_status()?.json().await?;
        Ok(p.pedidos)
    }

    async fn tratar(
        self: Arc<Self>,
        id: String,
        ferramenta: String,
        argumentos: Value,
        token: CancellationToken,
    ) {
        let r = self.rodar(&id, &ferramenta, argumentos, &token).await;
        // Cancelado: ninguém espera mais a resposta.
        if !token.is_cancelled() {
            self.responder(Resposta {
                id,
                resultado: r.into(),
            })
            .await;
        }
        token.cancel();
    }

    /// Entrega o resultado, insistindo se o gateway tropeçar.
    async fn responder(&self, mut resposta: Resposta) {
        let url = format!("{}/respostas", self.url);
        for _ in 0..3 {
            match self.http.post(&url).json(&resposta).send().await {
                Ok(r) if r.status() == StatusCode::PAYLOAD_TOO_LARGE => {
                    // Sem isto, quem chamou esperaria até o tempo-limite.
                    resposta.resultado = Resultado::Erro(ErroFerramenta::falhou(
                        "o resultado passou do tamanho que o gateway aceita; peça uma parte menor",
                    ));
                }
                // 404: ninguém espera mais.
                Ok(r) if !r.status().is_server_error() => return,
                _ => sleep(Duration::from_millis(500)).await,
            }
        }
        warn!(id = %resposta.id, "o gateway não recebeu o resultado da ferramenta");
    }

    async fn rodar(
        &self,
        id: &str,
        ferramenta: &str,
        argumentos: Value,
        cancelar: &CancellationToken,
    ) -> Result<Saida, ErroFerramenta> {
        let so_le = ["arquivos.ler", "arquivos.listar", "arquivos.procurar"].contains(&ferramenta);
        // O gateway já negou antes; esta é a segunda trava, com o modo de agora.
        if self.sessao.modo() == "perguntar" && !so_le {
            return Err(ErroFerramenta::Negada(
                "o modo Perguntar não muda nada".into(),
            ));
        }
        if let Some(f) = self
            .ferramentas
            .iter()
            .find(|f| f.perfil().nome == ferramenta)
        {
            let ctx = Contexto {
                cancelar: cancelar.clone(),
                ..Default::default()
            };
            return tokio::select! {
                _ = cancelar.cancelled() => Err(ErroFerramenta::Cancelada),
                r = f.executar(argumentos, &ctx) => r,
            };
        }
        if ferramenta == "codigo.executar" && self.anuncio.terminal {
            return comandos::rodar(&self.sessao, id, &argumentos, cancelar).await;
        }
        if !self.anuncio.arquivos {
            return Err(ErroFerramenta::Desconhecida(ferramenta.to_string()));
        }
        let armazem = arquivos::ArmazemEditor::novo(self.sessao.clone())
            .map_err(|e| ErroFerramenta::falhou(format!("a pasta do editor não abriu: {e}")))?;
        arquivos::rodar(ferramenta, argumentos, Arc::new(armazem), cancelar.clone()).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn id_tem_32_hex() {
        let id = gerar_id();
        assert_eq!(id.len(), 32);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn so_o_gateway_local_ve_a_pasta_do_editor() {
        assert!(na_mesma_maquina("http://localhost:3000"));
        assert!(na_mesma_maquina("http://127.0.0.1:3000/"));
        assert!(na_mesma_maquina("http://[::1]:3000"));
        assert!(!na_mesma_maquina("https://outra-maquina:3000"));
        assert!(!na_mesma_maquina("http://localhost.exemplo.com"));
    }
}
