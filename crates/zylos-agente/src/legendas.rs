use std::collections::HashMap;
#[cfg(test)]
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::cerebro::Cerebro;

/// Gera a descrição de uma imagem.
#[async_trait::async_trait]
pub trait Legendador: Send + Sync {
    /// Nome para o rastro (ex.: "openai/gpt-x").
    fn nome(&self) -> String;
    async fn legendar(&self, mime: &str, base64: &str) -> Result<String, String>;
}

/// Pedido enviado ao modelo de visão para gerar a legenda.
pub const PEDIDO_LEGENDA: &str = "Descreva esta imagem para alguém que não pode vê-la, em português, em até 120 palavras. Diga o que aparece, textos legíveis (transcreva), números, gráficos e tabelas. Seja objetivo; não invente o que não dá para ver.";

/// Legendador que usa um Cerebro com visão: manda uma mensagem de usuário
/// com a imagem e o pedido, sem ferramentas, e devolve o texto cortado em
/// 1200 caracteres sem quebrar UTF-8.
pub struct LegendadorCerebro {
    cerebro: Arc<dyn Cerebro>,
}

impl LegendadorCerebro {
    pub fn novo(c: Arc<dyn Cerebro>) -> Self {
        Self { cerebro: c }
    }
}

#[async_trait::async_trait]
impl Legendador for LegendadorCerebro {
    fn nome(&self) -> String {
        format!("{}/{}", self.cerebro.provedor(), self.cerebro.modelo())
    }

    async fn legendar(&self, mime: &str, base64: &str) -> Result<String, String> {
        let partes = vec![
            Parte::Imagem {
                mime: mime.to_string(),
                base64: base64.to_string(),
            },
            Parte::texto(PEDIDO_LEGENDA),
        ];
        let mensagens = vec![Mensagem::Usuario { partes }];

        let resposta = self
            .cerebro
            .pensar("", &mensagens, &[])
            .await
            .map_err(|e| format!("{e:?}"))?;

        let texto = resposta.texto();

        // Corta em 1200 caracteres sem quebrar UTF-8
        if texto.chars().count() <= 1200 {
            Ok(texto)
        } else {
            let truncada: String = texto.chars().take(1200).collect();
            Ok(truncada)
        }
    }
}

/// Troca imagens por legendas, com cache por conteúdo (sha256 do base64)
/// e limite de imagens por chamada.
pub struct Legendas {
    legendador: Arc<dyn Legendador>,
    cache: Mutex<HashMap<String, String>>,
    max_por_chamada: usize,
}

impl Legendas {
    pub fn novo(l: Arc<dyn Legendador>) -> Self {
        Self {
            legendador: l,
            cache: Mutex::new(HashMap::new()),
            max_por_chamada: 8,
        }
    }

    #[cfg(test)]
    pub fn com_maximo(mut self, n: usize) -> Self {
        self.max_por_chamada = n;
        self
    }

    /// Devolve as mensagens com cada `Parte::Imagem` trocada por
    /// `Parte::Texto("[imagem (descrição automática por <nome>): <legenda>]")`.
    /// Erro do legendador ou imagem além do máximo →
    /// `[imagem: sem descrição (<motivo curto>)]` — nunca falha a conversa.
    pub async fn aplicar(&self, mensagens: &[Mensagem]) -> Vec<Mensagem> {
        let mut resultado = Vec::with_capacity(mensagens.len());
        let mut contador_imagens: usize = 0;
        let nome = self.legendador.nome();

        for msg in mensagens {
            match msg {
                Mensagem::Usuario { partes } => {
                    let novas_partes = self
                        .processar_partes(partes, &mut contador_imagens, &nome)
                        .await;
                    resultado.push(Mensagem::Usuario {
                        partes: novas_partes,
                    });
                }
                Mensagem::Assistente { partes, chamadas } => {
                    let novas_partes = self
                        .processar_partes(partes, &mut contador_imagens, &nome)
                        .await;
                    resultado.push(Mensagem::Assistente {
                        partes: novas_partes,
                        chamadas: chamadas.clone(),
                    });
                }
                Mensagem::ResultadoFerramenta {
                    id_chamada,
                    partes,
                    erro,
                } => {
                    let novas_partes = self
                        .processar_partes(partes, &mut contador_imagens, &nome)
                        .await;
                    resultado.push(Mensagem::ResultadoFerramenta {
                        id_chamada: id_chamada.clone(),
                        partes: novas_partes,
                        erro: *erro,
                    });
                }
            }
        }

        resultado
    }

    /// Quantas legendas estão no cache (para teste e rastro).
    pub fn em_cache(&self) -> usize {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    async fn processar_partes(
        &self,
        partes: &[Parte],
        contador: &mut usize,
        nome: &str,
    ) -> Vec<Parte> {
        let mut novas_partes = Vec::with_capacity(partes.len());

        for parte in partes {
            match parte {
                Parte::Imagem { mime, base64 } => {
                    *contador += 1;

                    if *contador > self.max_por_chamada {
                        novas_partes.push(Parte::texto(format!(
                            "[imagem: sem descrição (limite de {} imagens excedido)]",
                            self.max_por_chamada
                        )));
                        continue;
                    }

                    // Calcula o hash fora do mutex
                    let mut hasher = Sha256::new();
                    hasher.update(base64.as_bytes());
                    let hash = format!("{:x}", hasher.finalize());

                    // Verifica cache sem segurar o mutex durante o await
                    let em_cache = {
                        let cache = self.cache.lock().unwrap();
                        cache.get(&hash).cloned()
                    };

                    if let Some(legenda) = em_cache {
                        novas_partes.push(Parte::texto(format!(
                            "[imagem (descrição automática por {}): {}]",
                            nome, legenda
                        )));
                    } else {
                        match self.legendador.legendar(mime, base64).await {
                            Ok(legenda) => {
                                // Insere no cache após o await
                                {
                                    let mut cache = self.cache.lock().unwrap();
                                    cache.insert(hash, legenda.clone());
                                }
                                novas_partes.push(Parte::texto(format!(
                                    "[imagem (descrição automática por {}): {}]",
                                    nome, legenda
                                )));
                            }
                            Err(e) => {
                                novas_partes
                                    .push(Parte::texto(format!("[imagem: sem descrição ({})]", e)));
                            }
                        }
                    }
                }
                outro => {
                    novas_partes.push(outro.clone());
                }
            }
        }

        novas_partes
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use async_trait::async_trait;
    use std::sync::atomic::AtomicUsize;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, RespostaConversa};

    use zylos_pensar::linguas::ErroProvedor;

    // --- Dublês de teste ---

    struct LegendadorFalso {
        contador: AtomicUsize,
        resposta: Mutex<Result<String, String>>,
    }

    impl LegendadorFalso {
        fn novo(resposta: Result<String, String>) -> Self {
            Self {
                contador: AtomicUsize::new(0),
                resposta: Mutex::new(resposta),
            }
        }

        fn chamadas(&self) -> usize {
            self.contador.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl Legendador for LegendadorFalso {
        fn nome(&self) -> String {
            "falso/teste".to_string()
        }

        async fn legendar(&self, _mime: &str, _base64: &str) -> Result<String, String> {
            self.contador.fetch_add(1, Ordering::SeqCst);
            self.resposta.lock().unwrap().clone()
        }
    }

    struct CerebroFalso {
        texto_fixo: String,
    }

    impl CerebroFalso {
        fn novo(texto: &str) -> Self {
            Self {
                texto_fixo: texto.to_string(),
            }
        }
    }

    #[async_trait]
    impl Cerebro for CerebroFalso {
        fn provedor(&self) -> &str {
            "teste"
        }

        fn modelo(&self) -> &str {
            "visao-falsa"
        }

        async fn pensar(
            &self,
            _sistema: &str,
            mensagens: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            // Confere que recebeu uma Parte::Imagem e o PEDIDO_LEGENDA
            assert_eq!(mensagens.len(), 1, "esperava exatamente uma mensagem");
            if let Mensagem::Usuario { partes } = &mensagens[0] {
                assert_eq!(partes.len(), 2, "esperava imagem + texto do pedido");
                assert!(
                    matches!(&partes[0], Parte::Imagem { .. }),
                    "primeira parte deveria ser Imagem"
                );
                if let Parte::Texto { texto } = &partes[1] {
                    assert_eq!(
                        texto.as_str(),
                        PEDIDO_LEGENDA,
                        "segunda parte deveria ser o PEDIDO_LEGENDA"
                    );
                } else {
                    panic!("segunda parte deveria ser Texto");
                }
            } else {
                panic!("esperava mensagem de Usuario");
            }

            Ok(RespostaConversa {
                partes: vec![Parte::texto(self.texto_fixo.clone())],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    fn base64_falso(conteudo: &str) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(conteudo.as_bytes());
        format!("{:x}", h.finalize())
    }

    // --- Testes ---

    #[tokio::test]
    async fn uma_imagem_vira_texto_com_legenda_preservando_ordem() {
        let leg = Arc::new(LegendadorFalso::novo(Ok("um gato sentado".to_string())));
        let legendas = Legendas::novo(leg);

        let mensagens = vec![Mensagem::Usuario {
            partes: vec![
                Parte::texto("veja isso: "),
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base64_falso("gato"),
                },
                Parte::texto(" agora acabou."),
            ],
        }];

        let res = legendas.aplicar(&mensagens).await;
        assert_eq!(res.len(), 1);

        if let Mensagem::Usuario { partes } = &res[0] {
            assert_eq!(partes.len(), 3);
            assert!(matches!(&partes[0], Parte::Texto { texto } if texto == "veja isso: "));
            assert!(
                matches!(&partes[1], Parte::Texto { texto } if texto.contains("um gato sentado"))
            );
            assert!(matches!(&partes[1], Parte::Texto { texto } if texto.contains("falso/teste")));
            assert!(matches!(&partes[2], Parte::Texto { texto } if texto == " agora acabou."));
        } else {
            panic!("esperava Usuario");
        }
    }

    #[tokio::test]
    async fn mesma_imagem_em_duas_mensagens_e_chamadas_legendador_uma_vez() {
        let leg = Arc::new(LegendadorFalso::novo(Ok("mesma foto".to_string())));
        let legendas = Legendas::novo(leg.clone());

        let base = base64_falso("repetida");
        let mensagens = vec![
            Mensagem::Usuario {
                partes: vec![Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base.clone(),
                }],
            },
            Mensagem::Usuario {
                partes: vec![Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base.clone(),
                }],
            },
        ];

        // Primeira chamada
        let _ = legendas.aplicar(&mensagens).await;
        // Segunda chamada
        let _ = legendas.aplicar(&mensagens).await;

        assert_eq!(
            leg.chamadas(),
            1,
            "legendador deveria ser chamado só uma vez"
        );
        assert_eq!(legendas.em_cache(), 1);
    }

    #[tokio::test]
    async fn legendador_com_erro_nao_entra_no_cache() {
        let leg = Arc::new(LegendadorFalso::novo(Err("falhou na api".to_string())));
        let legendas = Legendas::novo(leg);

        let mensagens = vec![Mensagem::Usuario {
            partes: vec![Parte::Imagem {
                mime: "image/png".into(),
                base64: base64_falso("erro"),
            }],
        }];

        let res = legendas.aplicar(&mensagens).await;

        if let Mensagem::Usuario { partes } = &res[0] {
            if let Parte::Texto { texto } = &partes[0] {
                assert!(
                    texto.contains("[imagem: sem descrição ("),
                    "deveria conter marcador de erro, got: {}",
                    texto
                );
            } else {
                panic!("esperava texto");
            }
        } else {
            panic!("esperava Usuario");
        }

        assert_eq!(legendas.em_cache(), 0, "erro não deve entrar no cache");
    }

    #[tokio::test]
    async fn max_por_chamada_1_com_2_imagens_segunda_sem_descricao() {
        let leg = Arc::new(LegendadorFalso::novo(Ok("ok".to_string())));
        let legendas = Legendas::novo(leg).com_maximo(1);

        let mensagens = vec![Mensagem::Usuario {
            partes: vec![
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base64_falso("img1"),
                },
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base64_falso("img2"),
                },
            ],
        }];

        let res = legendas.aplicar(&mensagens).await;

        if let Mensagem::Usuario { partes } = &res[0] {
            assert_eq!(partes.len(), 2);
            // A primeira deve ter sido legendada normalmente
            if let Parte::Texto { texto } = &partes[0] {
                assert!(
                    texto.contains("descrição automática"),
                    "primeira imagem deveria ter legenda"
                );
            }
            // A segunda deve estar sem descrição por limite
            if let Parte::Texto { texto } = &partes[1] {
                assert!(
                    texto.contains("sem descrição (limite"),
                    "segunda imagem deveria indicar limite, got: {}",
                    texto
                );
            } else {
                panic!("esperava texto na segunda parte");
            }
        } else {
            panic!("esperava Usuario");
        }
    }

    #[tokio::test]
    async fn resultado_ferramenta_preserva_id_e_erro() {
        let leg = Arc::new(LegendadorFalso::novo(Ok("desc".to_string())));
        let legendas = Legendas::novo(leg);

        let mensagens = vec![Mensagem::ResultadoFerramenta {
            id_chamada: "chamada-123".to_string(),
            partes: vec![Parte::Imagem {
                mime: "image/png".into(),
                base64: base64_falso("ferramenta"),
            }],
            erro: true,
        }];

        let res = legendas.aplicar(&mensagens).await;

        if let Mensagem::ResultadoFerramenta {
            id_chamada,
            erro,
            partes,
        } = &res[0]
        {
            assert_eq!(id_chamada, "chamada-123");
            assert!(*erro, "flag de erro deveria ser preservada");
            assert_eq!(partes.len(), 1);
            assert!(matches!(&partes[0], Parte::Texto { .. }));
        } else {
            panic!("esperava ResultadoFerramenta");
        }
    }

    #[tokio::test]
    async fn legendador_cerebro_corta_resposta_longa_em_1200_caracteres() {
        // Texto com acentos para testar corte seguro de UTF-8
        let texto_longo: String = "áéíóúãõç ".repeat(200); // ~1800 caracteres
        let cerebro = Arc::new(CerebroFalso::novo(&texto_longo));
        let leg = LegendadorCerebro::novo(cerebro);

        let resultado = leg
            .legendar("image/png", &base64_falso("qualquer"))
            .await
            .expect("não deveria falhar");

        assert_eq!(
            resultado.chars().count(),
            1200,
            "deveria cortar exatamente em 1200 caracteres"
        );
        // Garante que não quebrou UTF-8: se compila e chars().count() funciona, está válido
        assert!(!resultado.is_empty());
    }
}
