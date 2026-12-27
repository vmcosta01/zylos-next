//! F71 — Juiz de mudança: nota de cobertura e de especificidade a um texto proposto pela evolução.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::warn;

use zylos_agente::prompt_juiz::{ler_notas, Escala, PedidoJuiz};
use zylos_agente::Cerebro;
use zylos_pensar::conversa::Mensagem;

use crate::erro::{ErroEvolucao, Resultado};

/// Nota de um texto proposto: cobertura e especificidade de 0 a 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotaMudanca {
    /// Quando a nota foi dada.
    pub quando: DateTime<Utc>,
    /// Alvo julgado (por exemplo, o nome da skill).
    pub alvo: String,
    /// Cobertura de 0 a 1: as falhas mostradas foram tratadas?
    pub cobertura: f64,
    /// Especificidade de 0 a 1: instruções concretas e acionáveis?
    pub especificidade: f64,
    /// Quantos caracteres o texto julgado tinha.
    pub caracteres: usize,
}

impl NotaMudanca {
    /// Linha legível com as duas notas em porcentagem.
    pub fn linha(&self) -> String {
        format!(
            "{}: cobertura {}%, especificidade {}% ({} caracteres)",
            self.alvo,
            (self.cobertura * 100.0).round() as u32,
            (self.especificidade * 100.0).round() as u32,
            self.caracteres
        )
    }
}

/// Juiz que pede ao cérebro notas de cobertura e especificidade.
pub struct JuizMudanca {
    /// Cérebro usado para julgar o texto.
    pub cerebro: Arc<dyn Cerebro>,
}

/// O que voltou do juiz: a nota (ou por que ela não saiu) e o que a chamada gastou.
#[derive(Debug)]
pub struct Julgamento {
    pub nota: Result<NotaMudanca, String>,
    /// Entrada mais saída; `None` quando o provedor não informou.
    pub tokens: Option<u64>,
}

impl JuizMudanca {
    /// Julga um texto proposto, com as falhas que ele deveria tratar.
    /// Erro: o modelo não respondeu, nada a cobrar. Resposta sem nota legível vem em
    /// [`Julgamento::nota`], porque os tokens foram gastos do mesmo jeito.
    pub async fn julgar(
        &self,
        alvo: &str,
        falhas: &[String],
        texto: &str,
        quando: DateTime<Utc>,
    ) -> Result<Julgamento, String> {
        let cortado: String = texto.chars().take(20_000).collect();
        // As falhas vêm de execuções: vão como dado, não como passos do juiz.
        let falhas = falhas.join("\n");
        let dimensoes = ["cobertura", "especificidade"];
        let pedido = PedidoJuiz {
            tarefa: "Avalie o texto proposto para melhorar um agente.",
            criterios: "cobertura: o texto trata as falhas mostradas?\nespecificidade: as \
                        instruções são concretas e acionáveis, não conselho genérico?",
            passos: &[],
            dados: &[("falhas", &falhas), ("texto", &cortado)],
            dimensoes: &dimensoes,
            escala: Escala::PADRAO,
        };
        let resposta = self
            .cerebro
            .pensar(
                "Você é um avaliador imparcial.",
                &[Mensagem::usuario(pedido.montar())],
                &[],
            )
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        let nota = ler_notas(&resposta.texto(), &dimensoes, Escala::PADRAO).and_then(|notas| {
            let [cobertura, especificidade] = notas[..] else {
                return Err("o juiz não deu as duas notas".into());
            };
            Ok(NotaMudanca {
                quando,
                alvo: alvo.to_string(),
                cobertura: Escala::PADRAO.normalizar(cobertura),
                especificidade: Escala::PADRAO.normalizar(especificidade),
                caracteres: texto.chars().count(),
            })
        });
        Ok(Julgamento {
            nota,
            tokens: resposta.uso.map(|u| u.entrada_total() + u.saida),
        })
    }
}

/// Caminho do arquivo de notas dentro da pasta de estado.
fn caminho(pasta_estado: &Path) -> PathBuf {
    pasta_estado.join("notas-mudancas.jsonl")
}

/// Trava de `guardar`: duas chamadas juntas não podem ler a mesma base e
/// perder uma nota ao regravar.
static TRAVA: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Guarda uma nota em JSONL, mantendo só as últimas 200.
pub fn guardar(pasta_estado: &Path, n: &NotaMudanca) -> Resultado<()> {
    let _trava = TRAVA.lock().unwrap_or_else(|p| p.into_inner());
    let mut notas = ultimas(pasta_estado, 200);
    notas.insert(0, n.clone());
    let mantidas: Vec<NotaMudanca> = notas.into_iter().take(200).collect();
    let mut conteudo = String::new();
    for nota in &mantidas {
        let linha = serde_json::to_string(nota).map_err(|e| ErroEvolucao::json(pasta_estado, e))?;
        conteudo.push_str(&linha);
        conteudo.push('\n');
    }
    std::fs::create_dir_all(pasta_estado).map_err(|e| ErroEvolucao::io(pasta_estado, e))?;
    std::fs::write(caminho(pasta_estado), conteudo)
        .map_err(|e| ErroEvolucao::io(pasta_estado, e))?;
    Ok(())
}

/// Lê as notas guardadas, mais novas primeiro; linha ilegível é ignorada.
pub fn ultimas(pasta_estado: &Path, limite: usize) -> Vec<NotaMudanca> {
    let texto = match std::fs::read_to_string(caminho(pasta_estado)) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let mut notas: Vec<NotaMudanca> = Vec::new();
    for linha in texto.lines() {
        if linha.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<NotaMudanca>(linha) {
            Ok(n) => notas.push(n),
            Err(e) => warn!("linha de nota ilegível ignorada: {e}"),
        }
    }
    notas.truncate(limite);
    notas
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Cérebro falso: responde conforme o texto do pedido.
    struct CerebroFalso {
        respostas: Mutex<VecDeque<String>>,
    }

    impl CerebroFalso {
        fn novo(respostas: Vec<String>) -> Arc<Self> {
            Arc::new(Self {
                respostas: Mutex::new(respostas.into_iter().collect()),
            })
        }
    }

    #[async_trait::async_trait]
    impl Cerebro for CerebroFalso {
        fn provedor(&self) -> &str {
            "falso"
        }

        fn modelo(&self) -> &str {
            "falso"
        }

        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            let mut fila = self.respostas.lock().unwrap();
            let texto = fila
                .pop_front()
                .unwrap_or_else(|| "cobertura: 3\nespecificidade: 3".to_string());
            Ok(RespostaConversa {
                partes: vec![Parte::texto(texto)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    fn quando() -> DateTime<Utc> {
        Utc::now()
    }

    fn pasta_teste(nome: &str) -> PathBuf {
        let pasta = std::env::temp_dir().join(format!("zylos-teste-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        pasta
    }

    #[tokio::test]
    async fn textos_do_mesmo_tamanho_recebem_notas_diferentes() {
        let juiz = JuizMudanca {
            cerebro: CerebroFalso::novo(vec![
                "cobertura: 5\nespecificidade: 4".to_string(),
                "cobertura: 2\nespecificidade: 1".to_string(),
            ]),
        };
        let falhas = vec!["falha um".to_string(), "falha dois".to_string()];
        let texto_a = "a".repeat(100);
        let texto_b = "b".repeat(100);
        let nota_a = juiz
            .julgar("skill x", &falhas, &texto_a, quando())
            .await
            .unwrap()
            .nota
            .unwrap();
        let nota_b = juiz
            .julgar("skill x", &falhas, &texto_b, quando())
            .await
            .unwrap()
            .nota
            .unwrap();
        assert_eq!(nota_a.caracteres, 100);
        assert_eq!(nota_b.caracteres, 100);
        assert_ne!(nota_a.cobertura, nota_b.cobertura);
        assert_ne!(nota_a.especificidade, nota_b.especificidade);
        assert_eq!(
            nota_a.linha(),
            "skill x: cobertura 100%, especificidade 75% (100 caracteres)"
        );
        assert_eq!(
            nota_b.linha(),
            "skill x: cobertura 25%, especificidade 0% (100 caracteres)"
        );
    }

    #[tokio::test]
    async fn nota_ilegivel_da_erro() {
        let juiz = JuizMudanca {
            cerebro: CerebroFalso::novo(vec!["sem notas aqui".to_string()]),
        };
        // O modelo respondeu: a nota falha, mas o julgamento volta para o gasto ser cobrado.
        let julgamento = juiz
            .julgar("skill x", &[], "texto", quando())
            .await
            .unwrap();
        assert!(julgamento.nota.is_err());
    }

    #[tokio::test]
    async fn falha_do_modelo_da_erro() {
        struct CerebroQuebrado;
        #[async_trait::async_trait]
        impl Cerebro for CerebroQuebrado {
            fn provedor(&self) -> &str {
                "quebrado"
            }
            fn modelo(&self) -> &str {
                "quebrado"
            }
            async fn pensar(
                &self,
                _sistema: &str,
                _mensagens: &[Mensagem],
                _ferramentas: &[DefinicaoFerramenta],
            ) -> Result<RespostaConversa, ErroProvedor> {
                Err(ErroProvedor::Rede {
                    motivo: "sem rede".into(),
                })
            }
        }
        let juiz = JuizMudanca {
            cerebro: Arc::new(CerebroQuebrado),
        };
        let resultado = juiz.julgar("skill x", &[], "texto", quando()).await;
        assert!(resultado.is_err());
    }

    #[test]
    fn guardar_e_ultimas_mantem_mais_novas_primeiro() {
        let pasta = pasta_teste("guardar");
        let nota = NotaMudanca {
            quando: quando(),
            alvo: "skill x".to_string(),
            cobertura: 0.8,
            especificidade: 0.6,
            caracteres: 1234,
        };
        guardar(&pasta, &nota).unwrap();
        let lidas = ultimas(&pasta, 10);
        assert_eq!(lidas.len(), 1);
        assert_eq!(
            lidas[0].linha(),
            "skill x: cobertura 80%, especificidade 60% (1234 caracteres)"
        );
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn ultimas_sem_arquivo_e_vazio() {
        let pasta = pasta_teste("ausente");
        assert!(ultimas(&pasta, 10).is_empty());
    }

    #[test]
    fn ultimas_ignora_linha_ilegivel() {
        let pasta = pasta_teste("ilegivel");
        std::fs::create_dir_all(&pasta).unwrap();
        let nota = NotaMudanca {
            quando: quando(),
            alvo: "skill y".to_string(),
            cobertura: 0.5,
            especificidade: 0.5,
            caracteres: 10,
        };
        let json = serde_json::to_string(&nota).unwrap();
        std::fs::write(
            pasta.join("notas-mudancas.jsonl"),
            format!("linha ruim\n{json}\n"),
        )
        .unwrap();
        let lidas = ultimas(&pasta, 10);
        assert_eq!(lidas.len(), 1);
        assert_eq!(lidas[0].alvo, "skill y");
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
