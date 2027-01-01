//! Ordens permanentes do coordenador: quantas conversas manter abertas, abrir a
//! próxima do plano quando uma acaba, um só resumo quando todas acabam, com
//! pausa e limite de gasto. Guardadas em `ordens.json` do projeto.

use crate::{Loja, Quadro, Situacao};
use serde::{Deserialize, Serialize};

/// O teto de conversas que uma ordem pode pedir.
pub const MAX_MANTER: usize = 10;

/// As ordens permanentes de um projeto. `manter: 0` = não abrir sozinho.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ordens {
    /// Quantas conversas manter abertas (só as `Fazendo` contam).
    pub manter: usize,
    /// Postar um resumo quando todas as conversas acabarem.
    pub resumo: bool,
    /// Limite de gasto (USD) desde que a ordem foi dada; `None` = sem limite.
    pub limite_usd: Option<f64>,
    /// Pausada: não abre nada até retomar.
    pub pausada: bool,
    /// Quando a ordem foi dada (ISO 8601), para o resumo e o gasto.
    pub desde: String,
    /// O que o quadro já tinha gasto quando a ordem foi dada.
    pub gasto_antes_usd: f64,
    /// O resumo já saiu para esta ordem.
    pub resumido: bool,
}

impl Ordens {
    /// Estas ordens com os campos de `a` no lugar (`manter`, `resumo`, `limite_usd`,
    /// `pausada`); o que não veio fica como está. Mudar o limite recomeça a conta do gasto.
    pub fn mudar(mut self, a: &serde_json::Value, q: &Quadro) -> Result<Ordens, String> {
        let campos = a.as_object().ok_or("mande um objeto com o que muda")?;
        for (campo, v) in campos {
            let ruim = || format!("{campo}: valor inválido");
            match campo.as_str() {
                "manter" => {
                    self.manter = v
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .filter(|n| *n <= MAX_MANTER)
                        .ok_or_else(|| format!("manter: use de 0 a {MAX_MANTER}"))?;
                }
                "resumo" => self.resumo = v.as_bool().ok_or_else(ruim)?,
                "pausada" => self.pausada = v.as_bool().ok_or_else(ruim)?,
                "limite_usd" => {
                    self.limite_usd = match v {
                        serde_json::Value::Null => None,
                        v => Some(v.as_f64().filter(|l| *l >= 0.0).ok_or_else(ruim)?),
                    };
                    self.gasto_antes_usd = gasto(q);
                }
                _ => return Err(format!("não conheço {campo}")),
            }
        }
        // O resumo conta desde a primeira ordem, ou desde o último resumo.
        if self.desde.is_empty() || self.resumido {
            self.desde = crate::agora();
        }
        self.resumido = false;
        Ok(self)
    }

    /// O gasto do quadro desde que a ordem foi dada.
    fn gasto_desde(&self, q: &Quadro) -> f64 {
        (gasto(q) - self.gasto_antes_usd).max(0.0)
    }

    /// As próximas tarefas a abrir, até completar `manter`. Vazio se pausada,
    /// `manter` é 0 ou o limite foi atingido. As `Fazendo` ocupam vagas; as
    /// `Aguardando` esperam a pessoa e não contam.
    pub fn a_abrir(&self, q: &Quadro) -> Vec<u64> {
        if self.pausada || self.manter == 0 {
            return Vec::new();
        }
        if let Some(limite) = self.limite_usd {
            if self.gasto_desde(q) >= limite {
                return Vec::new();
            }
        }
        let ocupadas = q
            .tarefas
            .iter()
            .filter(|t| t.situacao == Situacao::Fazendo)
            .count();
        let mut vagas = self.manter.saturating_sub(ocupadas);
        let mut ids = Vec::new();
        for t in q.tarefas.iter().filter(|t| t.situacao == Situacao::Aberta) {
            if vagas == 0 {
                break;
            }
            if q.pronta(t) {
                ids.push(t.id);
                vagas -= 1;
            }
        }
        ids
    }
}

fn gasto(q: &Quadro) -> f64 {
    q.tarefas.iter().fold(0.0, |soma, t| soma + t.custo_usd)
}

/// Todas as conversas acabaram: há ao menos uma tarefa que terminou e nenhuma
/// `Aberta`, `Fazendo` ou `Aguardando`.
pub fn acabou_tudo(q: &Quadro) -> bool {
    let terminou = q.tarefas.iter().any(|t| {
        matches!(
            t.situacao,
            Situacao::Feita | Situacao::Falhou | Situacao::Recusada | Situacao::Parada
        )
    });
    terminou
        && !q.tarefas.iter().any(|t| {
            matches!(
                t.situacao,
                Situacao::Aberta | Situacao::Fazendo | Situacao::Aguardando
            )
        })
}

/// O que o coordenador precisa saber quando a pessoa pediu um resumo só no fim (254): quem o
/// manda é o zylos, e o dele sairia repetido.
pub fn lembrete_do_resumo(o: &Ordens, q: &Quadro) -> Option<String> {
    if !o.resumo || q.tarefas.is_empty() {
        return None;
    }
    let quando = if acabou_tudo(q) {
        "as conversas acabaram e o zylos manda sozinho esse resumo, com o resultado de cada uma"
    } else {
        "ainda há conversas por acabar"
    };
    Some(format!(
        "A pessoa pediu um resumo só, no fim: {quando}. Não escreva outro resumo nem conte o que \
         cada conversa entregou. Fale só para responder à pessoa, avisar de um bloqueio ou \
         perguntar; fora isso, responda só \"{}\"",
        crate::projeto::SEM_RESPOSTA
    ))
}

/// O resumo das conversas que acabaram: uma linha por tarefa atualizada depois
/// de `desde`, revisoras (`revisa`) fora, e o custo total quando maior que 0.
pub fn texto_do_resumo(q: &Quadro, desde: &str) -> String {
    let mut s = String::from("Todas as conversas do projeto acabaram.");
    let mut custo = 0.0;
    for t in q
        .tarefas
        .iter()
        .filter(|t| t.atualizada_em.as_str() > desde)
    {
        if t.revisa.is_some() {
            continue;
        }
        let rotulo = match t.situacao {
            Situacao::Feita => "feita",
            Situacao::Falhou => "falhou",
            Situacao::Recusada => "recusada",
            Situacao::Parada => "parada",
            _ => continue,
        };
        let primeira = t
            .resultado
            .as_deref()
            .or(t.erro.as_deref())
            .and_then(|r| r.lines().next())
            .unwrap_or_default();
        let primeira: String = primeira.chars().take(160).collect();
        s.push_str(&format!(
            "\n#{} {}: {}{}",
            t.id,
            t.titulo,
            rotulo,
            if primeira.is_empty() {
                String::new()
            } else {
                format!(" ({primeira})")
            }
        ));
        custo += t.custo_usd;
    }
    if custo > 0.0 {
        s.push_str(&format!("\nCusto total: US$ {custo:.2}"));
    }
    s
}

impl Loja {
    /// As ordens do projeto (padrão quando não há arquivo).
    pub fn ordens(&self, nome: &str) -> Ordens {
        self.ler_json(nome, "ordens.json")
    }

    pub fn gravar_ordens(&self, nome: &str, o: &Ordens) -> Result<(), String> {
        self.gravar_json(nome, "ordens.json", o)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Cargo, Empresa, TarefaNova};

    fn empresa() -> Empresa {
        let mut e = crate::tests::redacao();
        e.cargos.push(Cargo {
            id: "dev".into(),
            chefe: Some("editor".into()),
            ..e.cargos[0].clone()
        });
        e
    }

    fn nova(q: &mut Quadro, titulo: &str, depende_de: Vec<u64>) -> u64 {
        q.adicionar(
            &empresa(),
            TarefaNova {
                titulo: titulo.to_string(),
                descricao: String::new(),
                cargo: "dev".to_string(),
                precisa_aprovacao: false,
                depende_de,
            },
            None,
        )
        .unwrap()
    }

    fn ordens(manter: usize) -> Ordens {
        Ordens {
            manter,
            ..Ordens::default()
        }
    }

    #[test]
    fn mantem_tres() {
        let mut q = Quadro::default();
        let a = nova(&mut q, "a", vec![]);
        let b = nova(&mut q, "b", vec![]);
        let c = nova(&mut q, "c", vec![]);
        let d = nova(&mut q, "d", vec![]);
        let e = nova(&mut q, "e", vec![d]);
        q.mudar(a, Situacao::Fazendo);
        q.mudar(b, Situacao::Fazendo);
        q.mudar(c, Situacao::Fazendo);
        assert_eq!(ordens(3).a_abrir(&q), Vec::<u64>::new());
        q.mudar(c, Situacao::Feita);
        // Abre a próxima pronta (d) e pula a que tem dependência aberta (e).
        assert_eq!(ordens(3).a_abrir(&q), vec![d]);
        let _ = e;
    }

    #[test]
    fn pausada_e_zero_nao_abrem() {
        let mut q = Quadro::default();
        nova(&mut q, "a", vec![]);
        assert_eq!(ordens(0).a_abrir(&q), Vec::<u64>::new());
        let mut o = ordens(3);
        o.pausada = true;
        assert_eq!(o.a_abrir(&q), Vec::<u64>::new());
    }

    #[test]
    fn limite_para_de_abrir() {
        let mut q = Quadro::default();
        let a = nova(&mut q, "a", vec![]);
        q.tarefa_mut(a).unwrap().custo_usd = 5.0;
        q.mudar(a, Situacao::Feita);
        nova(&mut q, "b", vec![]);
        let mut o = ordens(3);
        o.limite_usd = Some(5.0);
        assert_eq!(o.a_abrir(&q), Vec::<u64>::new());
        o.limite_usd = Some(6.0);
        assert_eq!(o.a_abrir(&q).len(), 1);
    }

    #[test]
    fn resumo_so_quando_tudo_acabou() {
        let mut q = Quadro::default();
        let a = nova(&mut q, "a", vec![]);
        assert!(!acabou_tudo(&q));
        q.mudar(a, Situacao::Feita);
        assert!(acabou_tudo(&q));
        let b = nova(&mut q, "b", vec![]);
        assert!(!acabou_tudo(&q));
        q.mudar(b, Situacao::Aguardando);
        assert!(!acabou_tudo(&q));
    }

    #[test]
    fn texto_do_resumo_lista_e_custo() {
        let mut q = Quadro::default();
        let a = nova(&mut q, "a", vec![]);
        q.mudar(a, Situacao::Feita);
        let t = q.tarefa_mut(a).unwrap();
        t.resultado = Some("pronto\nsegunda linha".to_string());
        t.custo_usd = 1.5;
        t.atualizada_em = "2026-01-02T00:00:00Z".to_string();
        let s = texto_do_resumo(&q, "2026-01-01T00:00:00Z");
        assert!(s.starts_with("Todas as conversas do projeto acabaram."));
        assert!(s.contains("#1 a: feita (pronto)"));
        assert!(s.contains("Custo total: US$ 1.50"));
    }

    #[test]
    fn lembrete_do_resumo_so_quando_a_pessoa_pediu() {
        let mut q = Quadro::default();
        let mut o = Ordens {
            resumo: true,
            ..Default::default()
        };
        assert_eq!(lembrete_do_resumo(&o, &q), None, "projeto vazio");
        let a = nova(&mut q, "a", vec![]);
        assert!(lembrete_do_resumo(&o, &q).unwrap().contains("ainda há"));
        q.mudar(a, Situacao::Feita);
        assert!(lembrete_do_resumo(&o, &q).unwrap().contains("acabaram"));
        o.resumo = false;
        assert_eq!(lembrete_do_resumo(&o, &q), None);
    }

    #[test]
    fn mudar_so_o_que_veio() {
        let q = Quadro::default();
        let o = Ordens::default()
            .mudar(&serde_json::json!({"manter": 3, "resumo": true}), &q)
            .unwrap();
        assert!(o.manter == 3 && o.resumo && !o.desde.is_empty());
        let o = o.mudar(&serde_json::json!({"pausada": true}), &q).unwrap();
        assert!(o.manter == 3 && o.pausada);
        for ruim in [
            serde_json::json!({"manter": 11}),
            serde_json::json!({"limite_usd": -1}),
            serde_json::json!({"outro": 1}),
        ] {
            assert!(o.clone().mudar(&ruim, &q).is_err(), "{ruim}");
        }
    }
}
