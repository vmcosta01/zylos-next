//! Conselho multiprovedor com quórum, limite por provedor e divergência registrada.

use serde::{Deserialize, Serialize};

/// Um assento no conselho, ligando um bot ao seu provedor.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Assento {
    pub bot: String,
    pub provedor: String,
}

/// Configuração do conselho multiprovedor.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Conselho {
    pub assentos: Vec<Assento>,
    #[serde(default = "quorum_padrao")]
    pub quorum: f64,
    #[serde(default = "limite_padrao")]
    pub limite_por_provedor: usize,
}

fn quorum_padrao() -> f64 {
    0.5
}

fn limite_padrao() -> usize {
    2
}

impl Conselho {
    /// Valida as regras de formação do conselho.
    pub fn validar(&self) -> Result<(), String> {
        if self.assentos.len() < 2 || self.assentos.len() > 9 {
            return Err("O conselho deve ter entre 2 e 9 assentos.".to_string());
        }
        if self.quorum <= 0.0 || self.quorum >= 1.0 {
            return Err("O quórum deve estar entre 0 e 1 (exclusivo).".to_string());
        }
        if self.limite_por_provedor < 1 {
            return Err("O limite por provedor deve ser pelo menos 1.".to_string());
        }
        let mut bots = Vec::new();
        for a in &self.assentos {
            if bots.contains(&a.bot) {
                return Err(format!("Bot repetido no conselho: {}", a.bot));
            }
            bots.push(a.bot.clone());
        }
        let mut provedores = Vec::new();
        for a in &self.assentos {
            if !provedores.contains(&a.provedor) {
                provedores.push(a.provedor.clone());
            }
        }
        if provedores.len() < 2 {
            return Err(
                "O conselho deve ser multiprovedor: são necessários pelo menos 2 provedores diferentes."
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Separa os assentos prontos dos ausentes usando a função de prontidão.
    pub fn sentar(&self, prontidao: &dyn Fn(&Assento) -> Prontidao) -> Mesa {
        let mut presentes = Vec::new();
        let mut ausentes = Vec::new();
        for a in &self.assentos {
            match prontidao(a) {
                Prontidao::Pronto => presentes.push(a.clone()),
                p => ausentes.push((a.clone(), p)),
            }
        }
        Mesa {
            presentes,
            ausentes,
        }
    }
}

/// Estado de prontidão de um assento antes da votação.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Prontidao {
    Pronto,
    SemChave,
    SemCota { volta_em: Option<String> },
    Fora { motivo: String },
}

/// Resultado da verificação de prontidão dos assentos.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Mesa {
    pub presentes: Vec<Assento>,
    pub ausentes: Vec<(Assento, Prontidao)>,
}

impl Mesa {
    /// Verifica se há pelo menos 2 presentes de pelo menos 2 provedores diferentes.
    pub fn tem_quorum_minimo(&self, _c: &Conselho) -> bool {
        if self.presentes.len() < 2 {
            return false;
        }
        let mut provedores = Vec::new();
        for a in &self.presentes {
            if !provedores.contains(&a.provedor) {
                provedores.push(a.provedor.clone());
            }
        }
        provedores.len() >= 2
    }
}

/// Divide os assentos em ondas respeitando o limite por provedor.
pub fn ondas(presentes: &[Assento], limite: usize) -> Vec<Vec<Assento>> {
    let mut resultado: Vec<Vec<Assento>> = Vec::new();
    for a in presentes {
        let mut colocado = false;
        for onda in &mut resultado {
            let contagem = onda.iter().filter(|x| x.provedor == a.provedor).count();
            if contagem < limite {
                onda.push(a.clone());
                colocado = true;
                break;
            }
        }
        if !colocado {
            resultado.push(vec![a.clone()]);
        }
    }
    resultado
}

/// Voto individual de um assento.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Voto {
    pub assento: Assento,
    pub resposta: Option<String>,
    pub erro: Option<String>,
}

/// Grupo de respostas iguais após normalização.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Grupo {
    pub resposta: String,
    pub assentos: Vec<Assento>,
    pub provedores: Vec<String>,
}

/// Registro de divergência quando há mais de um grupo de respostas.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Divergencia {
    pub minoria: Vec<Grupo>,
    pub so_um_provedor_na_maioria: bool,
}

/// Resultado completo da apuração dos votos.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Apuracao {
    pub decisao: Option<String>,
    pub votos_vencedores: usize,
    pub respondidos: usize,
    pub grupos: Vec<Grupo>,
    pub divergencia: Option<Divergencia>,
    pub precisa_juiz: bool,
}

/// Pedido acrescentado à pergunta de cada bot, para os votos poderem ser somados pela escolha.
pub const INSTRUCAO_DECISAO: &str = "Termine a resposta com uma linha só `DECISÃO: <sua escolha em poucas palavras>`; quem concorda com outra resposta escreve a mesma escolha.";

/// Rótulos que abrem uma linha de decisão (já em minúsculas e sem acento).
const ROTULOS: [&str; 7] = [
    "decisao",
    "escolha",
    "resposta final",
    "opcao",
    "decision",
    "choice",
    "answer",
];

fn sem_acento(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'ã' | 'á' | 'â' | 'à' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

/// A escolha de uma resposta, que decide em que grupo o voto cai: a última linha
/// `DECISÃO: ...` (ou escolha, opção, resposta final, decision, choice, answer), normalizada.
/// Sem essa linha, a resposta inteira normalizada: textos diferentes que escolhem a mesma
/// coisa só se somam quando dizem a escolha.
pub fn chave_escolha(resposta: &str) -> String {
    for linha in resposta.lines().rev() {
        // O rótulo é o que vem antes do `:`, sem marcadores de lista ou de ênfase, e pode
        // levar até duas palavras depois ("Decisão final:", "Opção escolhida:").
        let Some((antes, _)) = linha.split_once(':') else {
            continue;
        };
        let rotulo = sem_acento(
            &antes
                .trim_start_matches(|c: char| "*#->•—–. ".contains(c) || c.is_ascii_digit())
                .replace('*', "")
                .to_lowercase(),
        );
        let rotulo = rotulo.trim();
        let rotulada =
            rotulo.split_whitespace().count() <= 3 && ROTULOS.iter().any(|r| rotulo.starts_with(r));
        if !rotulada {
            continue;
        }
        if let Some((_, valor)) = linha.split_once(':') {
            let valor = valor.trim().trim_matches('*').trim();
            if !valor.is_empty() {
                return crate::enxame::normalizar(valor);
            }
        }
    }
    crate::enxame::normalizar(resposta)
}

/// Apura os votos do conselho aplicando as regras de quórum e maioria estrita.
pub fn apurar(c: &Conselho, votos: &[Voto]) -> Apuracao {
    let mut grupos: Vec<Grupo> = Vec::new();
    let mut respondidos = 0;

    for v in votos {
        if v.erro.is_some() {
            continue;
        }
        let resp = match &v.resposta {
            Some(r) => r,
            None => continue,
        };
        let norm = chave_escolha(resp);
        if norm.is_empty() {
            continue;
        }
        respondidos += 1;
        if let Some(g) = grupos
            .iter_mut()
            .find(|g| chave_escolha(&g.resposta) == norm)
        {
            g.assentos.push(v.assento.clone());
            if !g.provedores.contains(&v.assento.provedor) {
                g.provedores.push(v.assento.provedor.clone());
                g.provedores.sort();
            }
        } else {
            grupos.push(Grupo {
                resposta: resp.clone(),
                assentos: vec![v.assento.clone()],
                provedores: {
                    let mut p = vec![v.assento.provedor.clone()];
                    p.sort();
                    p
                },
            });
        }
    }

    grupos.sort_by(|a, b| {
        b.assentos.len().cmp(&a.assentos.len()).then_with(|| {
            votos
                .iter()
                .position(|v| v.assento == a.assentos[0])
                .unwrap_or(usize::MAX)
                .cmp(
                    &votos
                        .iter()
                        .position(|v| v.assento == b.assentos[0])
                        .unwrap_or(usize::MAX),
                )
        })
    });

    let votos_vencedores = grupos.first().map(|g| g.assentos.len()).unwrap_or(0);
    let limite_quorum = c.quorum * respondidos as f64;
    let atingiu_quorum = (votos_vencedores as f64) > limite_quorum && respondidos > 0;

    let decisao = if atingiu_quorum {
        grupos.first().map(|g| g.resposta.clone())
    } else {
        None
    };

    let divergencia = if grupos.len() > 1 {
        let vencedor = &grupos[0];
        let mut provs = Vec::new();
        for a in &vencedor.assentos {
            if !provs.contains(&a.provedor) {
                provs.push(a.provedor.clone());
            }
        }
        Some(Divergencia {
            minoria: grupos[1..].to_vec(),
            so_um_provedor_na_maioria: provs.len() == 1,
        })
    } else {
        None
    };

    let precisa_juiz = !atingiu_quorum && grupos.len() >= 2;

    Apuracao {
        decisao,
        votos_vencedores,
        respondidos,
        grupos,
        divergencia,
        precisa_juiz,
    }
}

/// Gera um registro JSON compacto para o livro de evidências.
pub fn registro(c: &Conselho, a: &Apuracao) -> serde_json::Value {
    let grupos_json: Vec<serde_json::Value> = a
        .grupos
        .iter()
        .map(|g| {
            serde_json::json!({
                "resposta": g.resposta,
                "provedores": g.provedores,
                "bots": g.assentos.iter().map(|x| &x.bot).collect::<Vec<_>>(),
            })
        })
        .collect();

    let div_json = a.divergencia.as_ref().map(|d| {
        serde_json::json!({
            "minorias": d.minoria.len(),
            "so_um_provedor_na_maioria": d.so_um_provedor_na_maioria,
        })
    });

    serde_json::json!({
        "quorum": c.quorum,
        "respondidos": a.respondidos,
        "votos_vencedores": a.votos_vencedores,
        "decisao": a.decisao,
        "grupos": grupos_json,
        "divergencia": div_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assento(bot: &str, provedor: &str) -> Assento {
        Assento {
            bot: bot.to_string(),
            provedor: provedor.to_string(),
        }
    }

    #[test]
    fn mesma_escolha_com_textos_diferentes_forma_quorum() {
        let assentos = vec![
            assento("b1", "a"),
            assento("b2", "a"),
            assento("b3", "b"),
            assento("b4", "b"),
            assento("b5", "c"),
        ];
        let c = Conselho {
            assentos: assentos.clone(),
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let textos = [
            "B é mais barata.\nDECISÃO: opção B",
            "Pesando o risco, fico com B.\n**Decisão:** Opção B.",
            "decisão: opção b",
            "1. • Decisão final: opção B\nobs: revisar depois",
            "A é mais segura.\nDECISÃO: opção A",
        ];
        let votos: Vec<Voto> = assentos
            .into_iter()
            .zip(textos)
            .map(|(assento, t)| Voto {
                assento,
                resposta: Some(t.to_string()),
                erro: None,
            })
            .collect();
        let a = apurar(&c, &votos);
        assert!(a.decisao.is_some(), "{a:?}");
        assert_eq!(a.votos_vencedores, 4);
        assert_eq!(a.grupos.len(), 2);
        assert_eq!(chave_escolha("Só texto."), "só texto");
    }

    #[test]
    fn conselho_atinge_quorum_com_3_provedores() {
        let c = Conselho {
            assentos: vec![
                assento("b1", "p1"),
                assento("b2", "p2"),
                assento("b3", "p3"),
            ],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let votos = vec![
            Voto {
                assento: assento("b1", "p1"),
                resposta: Some("403.".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b2", "p2"),
                resposta: Some(" 403 ".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b3", "p3"),
                resposta: Some("400".to_string()),
                erro: None,
            },
        ];
        let a = apurar(&c, &votos);
        assert_eq!(a.decisao, Some("403.".to_string()));
        assert_eq!(a.votos_vencedores, 2);
        assert_eq!(a.respondidos, 3);
        assert!(!a.precisa_juiz);
        let d = a.divergencia.expect("deve haver divergência");
        assert_eq!(d.minoria.len(), 1);
        assert!(!d.so_um_provedor_na_maioria);
    }

    #[test]
    fn sem_quorum_pede_juiz() {
        let c = Conselho {
            assentos: vec![
                assento("b1", "p1"),
                assento("b2", "p2"),
                assento("b3", "p3"),
                assento("b4", "p4"),
            ],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let votos = vec![
            Voto {
                assento: assento("b1", "p1"),
                resposta: Some("a".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b2", "p2"),
                resposta: Some("b".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b3", "p3"),
                resposta: Some("c".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b4", "p4"),
                resposta: Some("d".to_string()),
                erro: None,
            },
        ];
        let a = apurar(&c, &votos);
        assert_eq!(a.decisao, None);
        assert!(a.precisa_juiz);
    }

    #[test]
    fn empate_2_a_2_nao_decide() {
        let c = Conselho {
            assentos: vec![
                assento("b1", "p1"),
                assento("b2", "p2"),
                assento("b3", "p3"),
                assento("b4", "p4"),
            ],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let votos = vec![
            Voto {
                assento: assento("b1", "p1"),
                resposta: Some("sim".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b2", "p2"),
                resposta: Some("sim".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b3", "p3"),
                resposta: Some("não".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b4", "p4"),
                resposta: Some("não".to_string()),
                erro: None,
            },
        ];
        let a = apurar(&c, &votos);
        assert_eq!(a.decisao, None);
        assert!(a.precisa_juiz);
    }

    #[test]
    fn conselho_bloqueia_provedor_sem_quota() {
        let c = Conselho {
            assentos: vec![assento("b1", "a"), assento("b2", "a"), assento("b3", "b")],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let mesa = c.sentar(&|a| {
            if a.provedor == "b" {
                Prontidao::SemCota {
                    volta_em: Some("1h".to_string()),
                }
            } else {
                Prontidao::Pronto
            }
        });
        assert_eq!(mesa.presentes.len(), 2);
        assert_eq!(mesa.ausentes.len(), 1);
        assert_eq!(mesa.ausentes[0].0.provedor, "b");
        assert!(!mesa.tem_quorum_minimo(&c));
    }

    #[test]
    fn ondas_respeitam_limite_por_provedor() {
        let presentes = vec![
            assento("b1", "a"),
            assento("b2", "a"),
            assento("b3", "a"),
            assento("b4", "a"),
            assento("b5", "a"),
            assento("b6", "b"),
        ];
        let o = ondas(&presentes, 2);
        assert_eq!(o.len(), 3);
        for onda in &o {
            assert!(onda.iter().filter(|x| x.provedor == "a").count() <= 2);
        }
        assert!(o[0].iter().any(|x| x.provedor == "b"));
    }

    #[test]
    fn validar_recusa_um_provedor_so() {
        let c = Conselho {
            assentos: vec![assento("b1", "a"), assento("b2", "a")],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let res = c.validar();
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("multiprovedor"));
    }

    #[test]
    fn validar_recusa_bot_repetido() {
        let c = Conselho {
            assentos: vec![assento("b1", "a"), assento("b1", "b")],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let res = c.validar();
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("repetido"));
    }

    #[test]
    fn divergencia_marca_maioria_de_um_provedor_so() {
        let c = Conselho {
            assentos: vec![
                assento("b1", "p1"),
                assento("b2", "p1"),
                assento("b3", "p2"),
            ],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let votos = vec![
            Voto {
                assento: assento("b1", "p1"),
                resposta: Some("sim".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b2", "p1"),
                resposta: Some("sim".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b3", "p2"),
                resposta: Some("não".to_string()),
                erro: None,
            },
        ];
        let a = apurar(&c, &votos);
        let d = a.divergencia.expect("deve haver divergência");
        assert!(d.so_um_provedor_na_maioria);
    }

    #[test]
    fn erros_e_vazios_nao_contam() {
        let c = Conselho {
            assentos: vec![
                assento("b1", "p1"),
                assento("b2", "p2"),
                assento("b3", "p3"),
            ],
            quorum: 0.5,
            limite_por_provedor: 2,
        };
        let votos = vec![
            Voto {
                assento: assento("b1", "p1"),
                resposta: Some("ok".to_string()),
                erro: None,
            },
            Voto {
                assento: assento("b2", "p2"),
                resposta: None,
                erro: Some("falha".to_string()),
            },
            Voto {
                assento: assento("b3", "p3"),
                resposta: Some("   ".to_string()),
                erro: None,
            },
        ];
        let a = apurar(&c, &votos);
        assert_eq!(a.respondidos, 1);
        assert_eq!(a.grupos.len(), 1);
        assert_eq!(a.decisao, Some("ok".to_string()));
    }
}
