//! Rastro sem perda dos pedidos ao modelo (F56.13).
//!
//! [`CerebroGravado`] embrulha qualquer [`Cerebro`] e grava cada volta numa linha JSONL com o
//! pedido inteiro (sistema, mensagens e ferramentas, exatamente como foram ao cérebro), a
//! resposta (ou o erro) e um hash do pedido. Com a linha dá para refazer o pedido idêntico
//! ([`PedidoGravado::pedido`]) e conferir que nada se perdeu ([`PedidoGravado::confere`]).
//! É o que os benchmarks usam para comparar braços (harness completo × mínimo) pedido a pedido.
//!
//! O arquivo pode ter segredos e conteúdo de quem usa: fica só na máquina (o padrão dos
//! exemplos é dentro de `target/`), nunca vai para o repositório.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, RespostaConversa};
use zylos_pensar::linguas::ErroProvedor;

use crate::Cerebro;

/// Uma volta gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoGravado {
    /// Ordem da volta neste gravador (começa em 1).
    pub n: u64,
    /// Rótulo de quem gravou (o braço do benchmark, por exemplo).
    pub rotulo: String,
    pub provedor: String,
    pub modelo: String,
    pub sistema: String,
    pub mensagens: Vec<Mensagem>,
    pub ferramentas: Vec<DefinicaoFerramenta>,
    /// SHA-256 de `sistema`, `mensagens` e `ferramentas` em JSON.
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resposta: Option<RespostaConversa>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
}

/// Hash de um pedido: muda se qualquer byte do que foi ao modelo mudar.
pub fn hash_pedido(
    sistema: &str,
    mensagens: &[Mensagem],
    ferramentas: &[DefinicaoFerramenta],
) -> String {
    let mut h = Sha256::new();
    h.update(sistema.as_bytes());
    h.update([0]);
    h.update(serde_json::to_vec(mensagens).unwrap_or_default());
    h.update([0]);
    h.update(serde_json::to_vec(ferramentas).unwrap_or_default());
    hex::encode(h.finalize())
}

impl PedidoGravado {
    /// O pedido como foi ao cérebro: `(sistema, mensagens, ferramentas)`.
    pub fn pedido(&self) -> (&str, &[Mensagem], &[DefinicaoFerramenta]) {
        (&self.sistema, &self.mensagens, &self.ferramentas)
    }

    /// O pedido refeito a partir da linha bate com o hash gravado?
    pub fn confere(&self) -> bool {
        hash_pedido(&self.sistema, &self.mensagens, &self.ferramentas) == self.hash
    }
}

/// Lê um arquivo de rastro. Linhas que não são pedidos gravados contam em `ruins`.
pub fn ler(caminho: &Path) -> std::io::Result<(Vec<PedidoGravado>, usize)> {
    let texto = std::fs::read_to_string(caminho)?;
    let mut bons = Vec::new();
    let mut ruins = 0;
    for l in texto.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str::<PedidoGravado>(l) {
            Ok(p) => bons.push(p),
            Err(_) => ruins += 1,
        }
    }
    Ok((bons, ruins))
}

/// O cérebro que grava cada volta antes de devolver a resposta.
pub struct CerebroGravado {
    interno: Arc<dyn Cerebro>,
    caminho: PathBuf,
    rotulo: String,
    voltas: AtomicU64,
    trava: Mutex<()>,
}

impl CerebroGravado {
    /// Grava em `caminho` (acrescentando; cria a pasta se faltar).
    pub fn novo(interno: Arc<dyn Cerebro>, caminho: impl Into<PathBuf>, rotulo: &str) -> Self {
        Self {
            interno,
            caminho: caminho.into(),
            rotulo: rotulo.to_string(),
            voltas: AtomicU64::new(0),
            trava: Mutex::new(()),
        }
    }

    fn gravar(&self, p: &PedidoGravado) {
        let linha = match serde_json::to_string(p) {
            Ok(l) => l,
            Err(e) => {
                tracing::warn!(erro = %e, "rastro de pedidos: volta não serializou");
                return;
            }
        };
        let _g = self.trava.lock().unwrap_or_else(|e| e.into_inner());
        let r = (|| {
            if let Some(pasta) = self.caminho.parent() {
                std::fs::create_dir_all(pasta)?;
            }
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.caminho)?;
            writeln!(f, "{linha}")
        })();
        if let Err(e) = r {
            tracing::warn!(erro = %e, "rastro de pedidos: volta não gravada");
        }
    }
}

#[async_trait]
impl Cerebro for CerebroGravado {
    fn provedor(&self) -> &str {
        self.interno.provedor()
    }

    fn modelo(&self) -> &str {
        self.interno.modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let r = self.interno.pensar(sistema, mensagens, ferramentas).await;
        let (resposta, erro) = match &r {
            Ok(x) => (Some(x.clone()), None),
            Err(e) => (None, Some(format!("{e:?}"))),
        };
        self.gravar(&PedidoGravado {
            n: self.voltas.fetch_add(1, Ordering::Relaxed) + 1,
            rotulo: self.rotulo.clone(),
            provedor: self.interno.provedor().to_string(),
            modelo: self.interno.modelo().to_string(),
            sistema: sistema.to_string(),
            mensagens: mensagens.to_vec(),
            ferramentas: ferramentas.to_vec(),
            hash: hash_pedido(sistema, mensagens, ferramentas),
            resposta,
            erro,
        });
        r
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::{ChamadaFerramenta, MotivoParada, Parte};

    struct Eco;

    #[async_trait]
    impl Cerebro for Eco {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "m"
        }
        async fn pensar(
            &self,
            _: &str,
            m: &[Mensagem],
            _: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            Ok(RespostaConversa {
                partes: vec![Parte::texto(format!("vi {}", m.len()))],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "codigo.executar".into(),
                    argumentos: json!({"linguagem": "bash", "codigo": "echo 'á\u{0}\"'"}),
                }],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    #[tokio::test]
    async fn grava_e_refaz_o_pedido_identico() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("sub").join("rastro.jsonl");
        let c = CerebroGravado::novo(Arc::new(Eco), &arq, "minimo");
        let msgs = vec![
            Mensagem::usuario("conte as linhas com ERRO\n\ttab e \u{1F600}"),
            Mensagem::Assistente {
                partes: vec![Parte::Raciocinio {
                    texto: "penso".into(),
                    assinatura: Some("sig".into()),
                    cifrado: None,
                    origem: None,
                }],
                chamadas: vec![ChamadaFerramenta {
                    id: "c0".into(),
                    nome: "codigo.executar".into(),
                    argumentos: json!({"x": 1.5e300, "y": [null, true]}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c0".into(),
                partes: vec![Parte::texto("3")],
                erro: false,
            },
        ];
        let ferr = vec![DefinicaoFerramenta {
            nome: "codigo.executar".into(),
            descricao: "roda".into(),
            esquema: json!({"type": "object"}),
        }];
        let r1 = c.pensar("curto", &msgs, &ferr).await.unwrap();
        c.pensar("curto", &msgs, &[]).await.unwrap();
        let (lidos, ruins) = ler(&arq).unwrap();
        assert_eq!((lidos.len(), ruins), (2, 0));
        assert!(lidos.iter().all(PedidoGravado::confere));
        let (s, m, f) = lidos[0].pedido();
        assert_eq!(hash_pedido(s, m, f), hash_pedido("curto", &msgs, &ferr));
        assert_eq!(m, &msgs[..]);
        assert_eq!(lidos[0].resposta.as_ref(), Some(&r1));
        assert_eq!(lidos[1].n, 2);
        assert_eq!(lidos[1].rotulo, "minimo");
        // Um byte a mais no pedido muda o hash.
        let mut mexido = lidos[0].clone();
        mexido.sistema.push(' ');
        assert!(!mexido.confere());
    }
}
