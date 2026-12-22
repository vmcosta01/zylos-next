//! F49.8: ata e tarefas no fim da reunião.
//!
//! O dono pede (`{"tipo":"gerar_ata"}`); a transcrição que o agente guardou (F49.7) vai ao
//! modelo de um bot (`ZYLOS_SALA_ATA_BOT`), a resposta é conferida por
//! [`zylos_live_comm::ata::ler`] (só JSON no formato pedido, responsável só entre os
//! participantes) e a ata é entregue a todos na chamada e guardada em
//! `<casa do zylos>/salas/<sala>/ata-<hora>.md` (e `.json`).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use zylos_live_comm::ata::{self, Ata, FalaRegistrada};

/// Tempo máximo para o modelo escrever a ata (meta do plano: ata em até 2 min).
pub const PRAZO: Duration = Duration::from_secs(110);

/// Quem escreve a ata.
#[async_trait::async_trait]
pub trait Redator: Send + Sync {
    async fn redigir(&self, sistema: &str, pedido: &str) -> Result<String, String>;

    /// F49.11: com uma imagem (JPEG em base64) junto do pedido. Quem não vê imagem só
    /// recebe o texto.
    async fn redigir_vendo(
        &self,
        sistema: &str,
        pedido: &str,
        _jpeg_base64: Option<&str>,
    ) -> Result<String, String> {
        self.redigir(sistema, pedido).await
    }
}

/// O modelo de um bot do zylos escreve a ata.
pub struct RedatorDoBot {
    cfg: Arc<zylos_pensar::Config>,
    cliente: reqwest::Client,
    bot: String,
}

impl RedatorDoBot {
    /// Com `ZYLOS_SALA_ATA_BOT` definido; sem ele, não há ata.
    pub fn do_ambiente(cfg: Arc<zylos_pensar::Config>, cliente: reqwest::Client) -> Option<Self> {
        let bot = crate::bots_api::ambiente("ZYLOS_SALA_ATA_BOT")?
            .trim()
            .to_string();
        (!bot.is_empty()).then_some(Self { cfg, cliente, bot })
    }

    /// O modelo de um bot qualquer (F49.11: o agente que responde na reunião).
    pub fn do_bot(cfg: Arc<zylos_pensar::Config>, cliente: reqwest::Client, bot: String) -> Self {
        Self { cfg, cliente, bot }
    }
}

#[async_trait::async_trait]
impl Redator for RedatorDoBot {
    async fn redigir(&self, sistema: &str, pedido: &str) -> Result<String, String> {
        self.redigir_vendo(sistema, pedido, None).await
    }

    async fn redigir_vendo(
        &self,
        sistema: &str,
        pedido: &str,
        jpeg_base64: Option<&str>,
    ) -> Result<String, String> {
        use zylos_agente::Cerebro;
        use zylos_pensar::conversa::{Mensagem, Parte};
        let (cfg, bot) = (self.cfg.clone(), self.bot.clone());
        let pronto = tokio::task::spawn_blocking(move || {
            zylos_pensar::preparar(&cfg, &crate::bots_api::ambiente, &bot)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
        let mut saida = format!("{sistema}\n{pedido}").into_bytes();
        if let Some(b) = jpeg_base64 {
            saida.extend_from_slice(b.as_bytes());
        }
        zylos_egress::recibo::registrar(
            &zylos_egress::recibo::Destino::de_url(
                zylos_egress::recibo::TipoDestino::ProvedorIa,
                &pronto.provedor.endereco,
            ),
            &saida,
            zylos_egress::recibo::Consentimento::Configuracao {
                chave: format!("bot:{}", self.bot),
            },
        )
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        let cerebro = zylos_agente::CerebroProvedor::novo(self.cliente.clone(), &pronto);
        let mut partes = vec![Parte::texto(pedido.to_string())];
        if let Some(b) = jpeg_base64 {
            partes.push(Parte::Imagem {
                mime: "image/jpeg".into(),
                base64: b.to_string(),
            });
        }
        let mensagens = [Mensagem::Usuario { partes }];
        let resposta = cerebro
            .pensar(sistema, &mensagens, &[])
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        Ok(resposta.texto())
    }
}

/// Escreve a ata; devolve a ata conferida e o Markdown.
pub async fn gerar(
    redator: &dyn Redator,
    falas: &[FalaRegistrada],
    participantes: &[String],
) -> Result<(Ata, String), String> {
    if falas.is_empty() {
        return Err("não há transcrição: ligue o agente durante a reunião".into());
    }
    let fuso = *chrono::Local::now().offset();
    let pedido = ata::pedido(falas, participantes, fuso);
    let resposta = tokio::time::timeout(PRAZO, redator.redigir(ata::SISTEMA, &pedido))
        .await
        .map_err(|_| "o modelo demorou demais para escrever a ata".to_string())??;
    let ata = ata::ler(&resposta, participantes)?;
    let titulo = format!(
        "Reunião de {}",
        Utc::now().with_timezone(&fuso).format("%d/%m/%Y %H:%M")
    );
    let md = ata::markdown(&ata, &titulo, participantes);
    Ok((ata, md))
}

/// Pasta das atas da sala.
pub fn pasta(sala: &str) -> PathBuf {
    zylos_pensar::casa_zylos(&crate::bots_api::ambiente)
        .join("salas")
        .join(sala)
}

/// Guarda a ata em Markdown e JSON; devolve o caminho do Markdown. `tenant` vai em
/// `sala.json`, para a auditoria saber de quem era quando o prazo de guarda apagar (F49.13).
pub fn salvar(sala: &str, tenant: Option<&str>, ata: &Ata, md: &str) -> std::io::Result<PathBuf> {
    // O id da sala é hexadecimal (gerado pelo servidor); nada de `..` ou barras.
    if sala.is_empty() || !sala.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(std::io::Error::other("id de sala inválido"));
    }
    let dir = pasta(sala);
    std::fs::create_dir_all(&dir)?;
    let base = format!("ata-{}", Utc::now().format("%Y%m%dT%H%M%SZ"));
    let caminho = dir.join(format!("{base}.md"));
    std::fs::write(&caminho, md)?;
    let json = serde_json::to_vec_pretty(ata).map_err(std::io::Error::other)?;
    std::fs::write(dir.join(format!("{base}.json")), json)?;
    if let Some(t) = tenant {
        let dono = serde_json::to_vec(&serde_json::json!({ "tenant": t }))
            .map_err(std::io::Error::other)?;
        std::fs::write(dir.join(crate::sala_guarda::ARQUIVO_DONO), dono)?;
    }
    Ok(caminho)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixo(&'static str);

    #[async_trait::async_trait]
    impl Redator for Fixo {
        async fn redigir(&self, sistema: &str, pedido: &str) -> Result<String, String> {
            assert!(sistema.contains("JSON"));
            assert!(pedido.contains("Dono: vamos fechar"));
            Ok(self.0.to_string())
        }
    }

    fn falas() -> Vec<FalaRegistrada> {
        vec![FalaRegistrada {
            quem: "Dono".into(),
            texto: "vamos fechar com o fornecedor A".into(),
            em: Utc::now(),
        }]
    }

    #[tokio::test]
    async fn gera_a_ata_conferida() {
        let r = Fixo(
            r#"{"resumo":"Fornecedor","decisoes":["A"],"tarefas":[{"descricao":"Contrato","responsavel":"Dono"}]}"#,
        );
        let (ata, md) = gerar(&r, &falas(), &["Dono".into()]).await.unwrap();
        assert_eq!(ata.tarefas[0].responsavel.as_deref(), Some("Dono"));
        assert!(md.contains("- [ ] Contrato — Dono"));
    }

    #[tokio::test]
    async fn sem_transcricao_ou_resposta_ruim_da_erro() {
        let r = Fixo("{}");
        assert!(gerar(&r, &[], &[]).await.is_err());
        assert!(gerar(&r, &falas(), &["Dono".into()]).await.is_err());
    }

    #[test]
    fn nao_salva_fora_da_pasta() {
        let ata = Ata {
            resumo: "r".into(),
            decisoes: vec![],
            tarefas: vec![],
        };
        assert!(salvar("../x", None, &ata, "").is_err());
        assert!(salvar("", None, &ata, "").is_err());
    }
}
