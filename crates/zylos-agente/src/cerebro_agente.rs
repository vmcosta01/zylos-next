//! Agente externo como cérebro (F27 27.13 e 27.26): o bot pensa por um agente de código que
//! a pessoa já tem (Claude Code ou Codex logados na assinatura, ou qualquer agente ACP), sem
//! chave de API.
//!
//! Cada volta do laço vira uma tarefa só leitura para o agente externo, com as instruções do
//! bot e a conversa em texto. As ferramentas do zylos vão descritas no mesmo formato das
//! "ferramentas por texto" (o agente responde com um bloco JSON), e quem as executa é o laço
//! do zylos: aprovação, egress, rastro e evidência continuam valendo. O agente externo não
//! edita nada por conta própria (permissão só leitura, numa pasta vazia).
//!
//! Limitações: sem streaming por token e sem controle fino de tokens; o custo aparece em uso
//! (tokens informados pelo agente), não em dinheiro de API. Fichas `agente_cli`/`agente_acp`
//! só valem com `ZYLOS_ASSINATURA_COMO_CEREBRO=1` (desligado por padrão: os termos de uso de
//! cada assinatura precisam permitir esse uso automatizado).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::agentes_externos::{AgenteExterno, PedidoAgente, Permissoes};
use zylos_pensar::conversa::{
    DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa, UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

use crate::cerebro::Cerebro;
use crate::ferramentas_texto;

/// Mais caracteres de conversa mandados ao agente (o começo é cortado; a linha de comando
/// do Windows não passa de 32 mil caracteres).
const MAX_CONVERSA: usize = 24_000;

pub struct CerebroAgente {
    agente: Arc<dyn AgenteExterno>,
    provedor: String,
    modelo: String,
    pasta: PathBuf,
    tempo_limite: Duration,
}

impl CerebroAgente {
    /// `pasta` é onde o agente roda (criada se faltar; fica vazia).
    pub fn novo(
        agente: Arc<dyn AgenteExterno>,
        provedor: &str,
        modelo: &str,
        pasta: PathBuf,
        tempo_limite: Duration,
    ) -> Self {
        CerebroAgente {
            agente,
            provedor: provedor.into(),
            modelo: modelo.into(),
            pasta,
            tempo_limite,
        }
    }

    pub fn em_arc(self) -> Arc<dyn Cerebro> {
        Arc::new(self)
    }
}

fn texto_de(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            Parte::Imagem { .. } => Some("[imagem]"),
            // O raciocínio de outro modelo não vai para o agente externo.
            Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A tarefa para o agente: instruções e a conversa em texto (as chamadas e resultados de
/// ferramenta já vêm reescritos como texto por `ferramentas_texto::mensagens`).
pub fn montar_tarefa(sistema: &str, mensagens: &[Mensagem]) -> String {
    let mut conversa = String::new();
    for m in mensagens {
        let (quem, t) = match m {
            Mensagem::Usuario { partes } => ("Pessoa", texto_de(partes)),
            Mensagem::Assistente { partes, .. } => ("Você", texto_de(partes)),
            Mensagem::ResultadoFerramenta { partes, .. } => {
                ("Resultado de ferramenta", texto_de(partes))
            }
        };
        conversa.push_str(&format!("### {quem}\n{t}\n\n"));
    }
    let n = conversa.chars().count();
    if n > MAX_CONVERSA {
        conversa = format!(
            "[início da conversa cortado]\n{}",
            conversa.chars().skip(n - MAX_CONVERSA).collect::<String>()
        );
    }
    format!(
        "Você está respondendo como o cérebro de um bot do zylos. Não use as suas próprias \
         ferramentas nem mexa em arquivos: responda só com texto, seguindo as instruções.\n\n\
         <instrucoes>\n{}\n</instrucoes>\n\n<conversa>\n{}</conversa>\n\n\
         Escreva agora a próxima resposta do bot (\"Você\").",
        sistema.trim(),
        conversa
    )
}

#[async_trait]
impl Cerebro for CerebroAgente {
    fn provedor(&self) -> &str {
        &self.provedor
    }

    fn modelo(&self) -> &str {
        &self.modelo
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        // F110.4: o agente externo manda o texto ao modelo dele, que não está neste computador.
        if zylos_egress::reservado::conferir_com(|| {
            crate::mascara_provedor::tudo(sistema, mensagens)
        }) {
            return Err(ErroProvedor::RespostaEstranha {
                motivo: zylos_egress::reservado::MOTIVO.into(),
            });
        }
        let sis = if ferramentas.is_empty() {
            sistema.to_string()
        } else {
            ferramentas_texto::sistema(sistema, ferramentas)
        };
        let mut msgs = ferramentas_texto::mensagens(mensagens);
        ferramentas_texto::lembrar_formato(mensagens, &mut msgs, ferramentas);
        std::fs::create_dir_all(&self.pasta).map_err(|e| ErroProvedor::Rede {
            motivo: format!("pasta do cérebro: {e}"),
        })?;
        let pedido = PedidoAgente {
            tarefa: montar_tarefa(&sis, &msgs),
            pasta: self.pasta.clone(),
            permissoes: Permissoes::SoLeitura,
            orcamento_tempo: self.tempo_limite,
            modelo: (self.modelo != "padrao").then(|| self.modelo.clone()),
            retomar: None,
        };
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let r = self
            .agente
            .executar(&pedido, tx, CancellationToken::new())
            .await
            .map_err(|motivo| ErroProvedor::Rede {
                motivo: format!("{}: {motivo}", self.agente.titulo()),
            })?;
        if r.resposta.trim().is_empty() {
            return Err(ErroProvedor::RespostaEstranha {
                motivo: format!(
                    "{} não respondeu{}",
                    self.agente.titulo(),
                    r.erro.map(|e| format!(": {e}")).unwrap_or_default()
                ),
            });
        }
        let uso = match (r.tokens_entrada, r.tokens_saida) {
            (None, None) => None,
            (e, s) => Some(UsoConversa {
                entrada: e.unwrap_or(0),
                saida: s.unwrap_or(0),
                ..Default::default()
            }),
        };
        let resposta = RespostaConversa {
            partes: vec![Parte::texto(r.resposta.clone())],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso,
        };
        if ferramentas.is_empty() {
            return Ok(resposta);
        }
        let ja = ferramentas_texto::chamadas_no_historico(mensagens);
        // Bloco de ferramenta quebrado: vale como resposta em texto (o agente externo não
        // tem segunda tentativa barata).
        Ok(ferramentas_texto::extrair(resposta.clone(), ferramentas, ja).unwrap_or(resposta))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tokio::sync::mpsc;
    use zylos_ferramentas::agentes_externos::{Disponibilidade, EventoAgente, ResultadoAgente};

    struct Eco(std::sync::Mutex<Vec<String>>, &'static str);

    #[async_trait]
    impl AgenteExterno for Eco {
        fn nome(&self) -> &str {
            "eco"
        }
        fn titulo(&self) -> &str {
            "Eco"
        }
        async fn disponivel(&self) -> Disponibilidade {
            unreachable!()
        }
        async fn executar(
            &self,
            p: &PedidoAgente,
            _e: mpsc::UnboundedSender<EventoAgente>,
            _c: CancellationToken,
        ) -> Result<ResultadoAgente, String> {
            assert_eq!(p.permissoes, Permissoes::SoLeitura);
            self.0.lock().unwrap().push(p.tarefa.clone());
            Ok(ResultadoAgente {
                resposta: self.1.into(),
                tokens_entrada: Some(5),
                tokens_saida: Some(2),
                ..Default::default()
            })
        }
    }

    #[tokio::test]
    async fn texto_e_ferramenta_por_bloco() {
        let d = tempfile::tempdir().unwrap();
        let eco = Arc::new(Eco(Default::default(), "Olá!"));
        let c = CerebroAgente::novo(
            eco.clone(),
            "assinatura",
            "padrao",
            d.path().join("c"),
            Duration::from_secs(5),
        );
        let r = c
            .pensar("Seja breve.", &[Mensagem::usuario("oi")], &[])
            .await
            .unwrap();
        assert_eq!(r.texto(), "Olá!");
        assert_eq!(r.uso.unwrap().saida, 2);
        let t = eco.0.lock().unwrap()[0].clone();
        assert!(
            t.contains("Seja breve.") && t.contains("### Pessoa\noi"),
            "{t}"
        );

        let def = DefinicaoFerramenta {
            nome: "relogio.agora".into(),
            descricao: "hora".into(),
            esquema: json!({"type": "object", "properties": {}}),
        };
        let bloco = Arc::new(Eco(
            Default::default(),
            "```json\n{\"ferramenta\": \"relogio.agora\", \"argumentos\": {}}\n```",
        ));
        let c = CerebroAgente::novo(
            bloco.clone(),
            "assinatura",
            "padrao",
            d.path().join("c"),
            Duration::from_secs(5),
        );
        let r = c
            .pensar("", &[Mensagem::usuario("que horas são?")], &[def])
            .await
            .unwrap();
        assert_eq!(r.chamadas.len(), 1);
        assert_eq!(r.chamadas[0].nome, "relogio.agora");
        assert!(bloco.0.lock().unwrap()[0].contains("## Ferramentas"));
    }

    #[test]
    fn conversa_longa_e_cortada_no_comeco() {
        let longa = "x".repeat(MAX_CONVERSA + 500);
        let t = montar_tarefa("s", &[Mensagem::usuario(longa), Mensagem::usuario("fim")]);
        assert!(t.contains("[início da conversa cortado]"));
        assert!(t.contains("### Pessoa\nfim"));
    }
}
