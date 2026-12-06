use serde::{Deserialize, Serialize};

use crate::estado::Estado;
use crate::modelo::ArquivoMudado;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Autor,
    Auditor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo")]
pub enum MotivoPulo {
    Orcamento {
        teto_usd_centavos: u64,
        gasto_usd_centavos: u64,
    },
    SemRevisor,
    Erro {
        detalhe: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "veredito")]
pub enum Veredito {
    Aprova,
    Reprova { pontos: Vec<String> },
    Pulado { motivo: MotivoPulo },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parecer {
    pub papel: Papel,
    pub modelo: String,
    pub veredito: Veredito,
}

/// O que o revisor recebe. Sem campo para o prompt ou a conversa do autor, de propósito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PedidoRevisao {
    pub numero: u64,
    pub titulo: String,
    pub sha: String,
    pub arquivos: Vec<ArquivoMudado>,
}

#[async_trait::async_trait]
pub trait Revisor: Send + Sync {
    /// Modelo que este revisor usa para o papel (para conferir que autor ≠ auditor ANTES de gastar).
    fn modelo(&self, papel: Papel) -> String;
    fn custo_estimado(&self, papel: Papel) -> f64;
    /// Devolve o parecer e o custo real em dólares.
    async fn parecer(&self, papel: Papel, pedido: &PedidoRevisao) -> (Parecer, f64);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroRevisao {
    pub numero: u64,
    pub sha: String,
    pub autor: Parecer,
    pub auditor: Parecer,
    pub liberado: bool,
    pub divergencia: Option<String>,
    pub quando: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecisaoRevisao {
    Liberado,
    Bloqueado { motivos: Vec<String> },
}

fn normalizar_modelo(s: &str) -> String {
    s.to_lowercase().replace(' ', "")
}

/// Regra pura: Liberado só com Aprova + Aprova e modelos diferentes (comparação sem maiúsculas, ignorando espaços).
/// Qualquer Pulado → Bloqueado com motivo em português. Reprova → motivo com os pontos.
pub fn decidir(autor: &Parecer, auditor: &Parecer) -> DecisaoRevisao {
    let mut motivos = Vec::new();

    if normalizar_modelo(&autor.modelo) == normalizar_modelo(&auditor.modelo) {
        motivos.push("autor e auditor não podem ser o mesmo modelo".to_string());
    }

    for p in [autor, auditor] {
        match &p.veredito {
            Veredito::Aprova => {}
            Veredito::Reprova { pontos } => {
                let nome = match p.papel {
                    Papel::Autor => "autor",
                    Papel::Auditor => "auditor",
                };
                for ponto in pontos {
                    motivos.push(format!("{} reprovou: {}", nome, ponto));
                }
            }
            Veredito::Pulado { motivo } => {
                let nome = match p.papel {
                    Papel::Autor => "autor",
                    Papel::Auditor => "auditor",
                };
                let texto = match motivo {
                    MotivoPulo::Orcamento { .. } => {
                        format!("revisão do {} pulada: limite de gasto do dia", nome)
                    }
                    MotivoPulo::SemRevisor => {
                        format!("revisão do {} pulada: sem revisor disponível", nome)
                    }
                    MotivoPulo::Erro { detalhe } => {
                        format!("revisão do {} pulada: {}", nome, detalhe)
                    }
                };
                motivos.push(texto);
            }
        }
    }

    if motivos.is_empty() {
        DecisaoRevisao::Liberado
    } else {
        DecisaoRevisao::Bloqueado { motivos }
    }
}

/// "o autor aprovou e o auditor reprovou: `<pontos>`" (ou o contrário); None se concordam ou se algum foi pulado.
pub fn divergencia(autor: &Parecer, auditor: &Parecer) -> Option<String> {
    match (&autor.veredito, &auditor.veredito) {
        (Veredito::Aprova, Veredito::Reprova { pontos }) => Some(format!(
            "o autor aprovou e o auditor reprovou: {}",
            pontos.join(", ")
        )),
        (Veredito::Reprova { pontos }, Veredito::Aprova) => Some(format!(
            "o auditor aprovou e o autor reprovou: {}",
            pontos.join(", ")
        )),
        _ => None,
    }
}

/// Faz a revisão dupla respeitando o teto: para cada papel, se gasto_do_dia + custo_estimado > teto
/// → Pulado{Orcamento} sem chamar o revisor; senão chama e soma o gasto real (estado.somar_gasto).
/// `revisor` None → os dois Pulado{SemRevisor}. Se `modelo(Autor)` == `modelo(Auditor)` → nem chama:
/// os dois Pulado{Erro{"autor e auditor com o mesmo modelo"}}.
/// Guarda o RegistroRevisao em `estado.revisoes` (chave "numero:sha") e devolve (decisão, registro).
/// Se já existe registro para "numero:sha", reaproveita (não gasta de novo).
pub async fn revisar(
    revisor: Option<&dyn Revisor>,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
    agora: &str,
) -> (DecisaoRevisao, RegistroRevisao) {
    let chave = format!("{}:{}", pedido.numero, pedido.sha);

    // Reaproveita registro existente
    if let Some(reg) = estado.revisoes.get(&chave) {
        let decisao = decidir(&reg.autor, &reg.auditor);
        return (decisao, reg.clone());
    }

    let rev = match revisor {
        Some(r) => r,
        None => {
            let autor_parecer = Parecer {
                papel: Papel::Autor,
                modelo: String::new(),
                veredito: Veredito::Pulado {
                    motivo: MotivoPulo::SemRevisor,
                },
            };
            let auditor_parecer = Parecer {
                papel: Papel::Auditor,
                modelo: String::new(),
                veredito: Veredito::Pulado {
                    motivo: MotivoPulo::SemRevisor,
                },
            };
            let decisao = decidir(&autor_parecer, &auditor_parecer);
            let div = divergencia(&autor_parecer, &auditor_parecer);
            let registro = RegistroRevisao {
                numero: pedido.numero,
                sha: pedido.sha.clone(),
                autor: autor_parecer,
                auditor: auditor_parecer,
                liberado: matches!(decisao, DecisaoRevisao::Liberado),
                divergencia: div,
                quando: agora.to_string(),
            };
            estado.revisoes.insert(chave, registro.clone());
            return (decisao, registro);
        }
    };

    let modelo_autor = rev.modelo(Papel::Autor);
    let modelo_auditor = rev.modelo(Papel::Auditor);

    // Mesma validação de modelo antes de gastar qualquer coisa
    if normalizar_modelo(&modelo_autor) == normalizar_modelo(&modelo_auditor) {
        let erro = MotivoPulo::Erro {
            detalhe: "autor e auditor com o mesmo modelo".to_string(),
        };
        let autor_parecer = Parecer {
            papel: Papel::Autor,
            modelo: modelo_autor,
            veredito: Veredito::Pulado {
                motivo: erro.clone(),
            },
        };
        let auditor_parecer = Parecer {
            papel: Papel::Auditor,
            modelo: modelo_auditor,
            veredito: Veredito::Pulado { motivo: erro },
        };
        let decisao = decidir(&autor_parecer, &auditor_parecer);
        let div = divergencia(&autor_parecer, &auditor_parecer);
        let registro = RegistroRevisao {
            numero: pedido.numero,
            sha: pedido.sha.clone(),
            autor: autor_parecer,
            auditor: auditor_parecer,
            liberado: matches!(decisao, DecisaoRevisao::Liberado),
            divergencia: div,
            quando: agora.to_string(),
        };
        estado.revisoes.insert(chave, registro.clone());
        return (decisao, registro);
    }

    // Avalia o autor
    let gasto_atual = estado.gasto_do_dia(hoje);
    let custo_est_autor = rev.custo_estimado(Papel::Autor);
    let autor_parecer = if gasto_atual + custo_est_autor > teto_dia_usd {
        let teto_centavos = (teto_dia_usd * 100.0).round() as u64;
        let gasto_centavos = (gasto_atual * 100.0).round() as u64;
        Parecer {
            papel: Papel::Autor,
            modelo: modelo_autor,
            veredito: Veredito::Pulado {
                motivo: MotivoPulo::Orcamento {
                    teto_usd_centavos: teto_centavos,
                    gasto_usd_centavos: gasto_centavos,
                },
            },
        }
    } else {
        let (parecer, custo_real) = rev.parecer(Papel::Autor, pedido).await;
        estado.gastar(hoje, custo_real);
        parecer
    };

    // Avalia o auditor
    let gasto_atual = estado.gasto_do_dia(hoje);
    let custo_est_auditor = rev.custo_estimado(Papel::Auditor);
    let auditor_parecer = if gasto_atual + custo_est_auditor > teto_dia_usd {
        let teto_centavos = (teto_dia_usd * 100.0).round() as u64;
        let gasto_centavos = (gasto_atual * 100.0).round() as u64;
        Parecer {
            papel: Papel::Auditor,
            modelo: modelo_auditor,
            veredito: Veredito::Pulado {
                motivo: MotivoPulo::Orcamento {
                    teto_usd_centavos: teto_centavos,
                    gasto_usd_centavos: gasto_centavos,
                },
            },
        }
    } else {
        let (parecer, custo_real) = rev.parecer(Papel::Auditor, pedido).await;
        estado.gastar(hoje, custo_real);
        parecer
    };

    let decisao = decidir(&autor_parecer, &auditor_parecer);
    let div = divergencia(&autor_parecer, &auditor_parecer);
    let registro = RegistroRevisao {
        numero: pedido.numero,
        sha: pedido.sha.clone(),
        autor: autor_parecer,
        auditor: auditor_parecer,
        liberado: matches!(decisao, DecisaoRevisao::Liberado),
        divergencia: div,
        quando: agora.to_string(),
    };

    estado.revisoes.insert(chave, registro.clone());
    (decisao, registro)
}

/// Texto do aviso ao Victor quando houve pulo por orçamento (None se não houve).
pub fn aviso_pulo(reg: &RegistroRevisao, teto_dia_usd: f64) -> Option<String> {
    let mut houve_pulo_orcamento = false;
    for p in [&reg.autor, &reg.auditor] {
        if let Veredito::Pulado {
            motivo: MotivoPulo::Orcamento { .. },
        } = &p.veredito
        {
            houve_pulo_orcamento = true;
        }
    }
    if !houve_pulo_orcamento {
        return None;
    }
    Some(format!(
        "A revisão independente do PR #{} foi pulada porque o limite de gasto com modelos de hoje (US$ {:.2}) acabou. Ele não entra sozinho; dê o seu sim se quiser.",
        reg.numero, teto_dia_usd
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::StatusArquivo;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct RevisorFalso {
        modelo_autor: String,
        modelo_auditor: String,
        custo_autor: f64,
        custo_auditor: f64,
        veredito_autor: Veredito,
        veredito_auditor: Veredito,
        chamadas: AtomicU32,
    }

    impl RevisorFalso {
        fn novo(
            modelo_autor: &str,
            modelo_auditor: &str,
            custo_autor: f64,
            custo_auditor: f64,
            veredito_autor: Veredito,
            veredito_auditor: Veredito,
        ) -> Self {
            Self {
                modelo_autor: modelo_autor.to_string(),
                modelo_auditor: modelo_auditor.to_string(),
                custo_autor,
                custo_auditor,
                veredito_autor,
                veredito_auditor,
                chamadas: AtomicU32::new(0),
            }
        }

        fn total_chamadas(&self) -> u32 {
            self.chamadas.load(Ordering::SeqCst)
        }
    }

    #[async_trait::async_trait]
    impl Revisor for RevisorFalso {
        fn modelo(&self, papel: Papel) -> String {
            match papel {
                Papel::Autor => self.modelo_autor.clone(),
                Papel::Auditor => self.modelo_auditor.clone(),
            }
        }

        fn custo_estimado(&self, papel: Papel) -> f64 {
            match papel {
                Papel::Autor => self.custo_autor,
                Papel::Auditor => self.custo_auditor,
            }
        }

        async fn parecer(&self, papel: Papel, _pedido: &PedidoRevisao) -> (Parecer, f64) {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            let (veredito, custo) = match papel {
                Papel::Autor => (self.veredito_autor.clone(), self.custo_autor),
                Papel::Auditor => (self.veredito_auditor.clone(), self.custo_auditor),
            };
            let parecer = Parecer {
                papel,
                modelo: self.modelo(papel),
                veredito,
            };
            (parecer, custo)
        }
    }

    fn pedido_teste() -> PedidoRevisao {
        PedidoRevisao {
            numero: 7,
            titulo: "teste".to_string(),
            sha: "abc123".to_string(),
            arquivos: vec![ArquivoMudado {
                caminho: "src/lib.rs".to_string(),
                adicionadas: 10,
                removidas: 2,
                status: StatusArquivo::Modificado,
            }],
        }
    }

    fn estado_vazio() -> Estado {
        Estado::default()
    }

    #[tokio::test]
    async fn dois_aprova_modelos_diferentes_liberado() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(decisao, DecisaoRevisao::Liberado);
        assert!(reg.liberado);
        assert_eq!(revisor.total_chamadas(), 2);
        // Custo somado: 0.05 + 0.05 = 0.10
        let gasto = estado.gasto_do_dia("2026-12-06");
        assert!((gasto - 0.10).abs() < 1e-9);
    }

    #[tokio::test]
    async fn aprova_reprova_bloqueado_com_divergencia() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Reprova {
                pontos: vec!["falta teste".to_string(), "nome ruim".to_string()],
            },
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        match &decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("falta teste")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(!reg.liberado);
        let div = reg.divergencia.unwrap();
        assert!(div.contains("falta teste"));
        assert!(div.contains("nome ruim"));
    }

    #[tokio::test]
    async fn mesmo_modelo_nenhuma_chamada_bloqueado() {
        let revisor = RevisorFalso::novo(
            "mesmo-modelo",
            "mesmo-modelo",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, _reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(revisor.total_chamadas(), 0);
        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("mesmo modelo")));
            }
            _ => panic!("esperava bloqueado"),
        }
    }

    #[tokio::test]
    async fn teto_insuficiente_auditor_pulado() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.08,
            0.08,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        // Teto 0.10, custo 0.08 por papel. Autor roda (0+0.08 <= 0.10), auditor pula (0.08+0.08 > 0.10)
        let (decisao, reg) = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            0.10,
            "2026-12-06",
            "agora",
        )
        .await;

        assert_eq!(revisor.total_chamadas(), 1);
        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("limite de gasto")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(matches!(
            reg.auditor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::Orcamento { .. }
            }
        ));

        let aviso = aviso_pulo(&reg, 0.10).unwrap();
        assert!(aviso.contains("#7"));
        assert!(aviso.contains("limite"));
    }

    #[tokio::test]
    async fn revisor_none_bloqueado_sem_revisor() {
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let (decisao, reg) = revisar(None, &pedido, &mut estado, 1.0, "2026-12-06", "agora").await;

        match decisao {
            DecisaoRevisao::Bloqueado { motivos } => {
                assert!(motivos.iter().any(|m| m.contains("sem revisor")));
            }
            _ => panic!("esperava bloqueado"),
        }
        assert!(matches!(
            reg.autor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::SemRevisor
            }
        ));
        assert!(matches!(
            reg.auditor.veredito,
            Veredito::Pulado {
                motivo: MotivoPulo::SemRevisor
            }
        ));
    }

    #[tokio::test]
    async fn segunda_chamada_reaproveita_registro() {
        let revisor = RevisorFalso::novo(
            "modelo-a",
            "modelo-b",
            0.05,
            0.05,
            Veredito::Aprova,
            Veredito::Aprova,
        );
        let pedido = pedido_teste();
        let mut estado = estado_vazio();

        let _ = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "agora",
        )
        .await;
        assert_eq!(revisor.total_chamadas(), 2);

        // Segunda chamada com o mesmo numero:sha
        let _ = revisar(
            Some(&revisor),
            &pedido,
            &mut estado,
            1.0,
            "2026-12-06",
            "depois",
        )
        .await;
        // Continua 2, não chamou de novo
        assert_eq!(revisor.total_chamadas(), 2);
    }

    #[test]
    fn pedido_revisao_serializado_sem_prompt_nem_conversa() {
        let pedido = pedido_teste();
        let json = serde_json::to_string(&pedido).unwrap();
        assert!(!json.contains("prompt"));
        assert!(!json.contains("conversa"));
    }
}
