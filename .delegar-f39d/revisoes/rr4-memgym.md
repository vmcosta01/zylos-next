Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Esta é a SEGUNDA revisão de uma tarefa: confira (1) se cada problema da lista abaixo foi de fato corrigido e (2) se as correções criaram problemas novos (bugs, casos de borda, testes frágeis, clippy).
Responda em português: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois a lista numerada de pendências, cada uma com arquivo, trecho e correção curta. Só problemas reais, nada de estilo. No máximo 40 linhas.

=== PROBLEMAS A CORRIGIR ===
1. `recuperar` ignora `limite_prompt`: depois de ordenar, acumule o tamanho do texto e pare ao passar de `knobs.limite_prompt` (o top-k fica limitado pelo orçamento).
2. Cenário "fato_antigo_sobrevive": um fato antigo importante tem de sobreviver à poda; use `usar(id)` nele (uso recente) ou faça dele uma decisão, e preencha `ids_sobreviventes` com o id dele.
3. Teste `casamento_palavra_inteira` falha (left [1,2], right [1]): o distrator empata e o desempate por id o põe na frente. Dê ao distrator pontuação claramente menor (dia mais antigo e tipo fato) e afirme que o item certo vem primeiro e que o distrator com "login" NÃO pontua por palavra ("log" não casa "login").
4. Teste `guardrail_rejeita_knobs_extremo` falha (rejeitado None): use um knob que estoure de fato os tokens (ex.: limite_prompt enorme com cenário de muito ruído, garantindo > 1.5x do padrão) e afirme que foi rejeitado.
5. paridade_restart: recupere com a memória original, `salvar()`, `carregar()` numa instância nova, recupere de novo e compare os vetores (hoje compara antes/depois da poda na mesma instância).
6. A suíte não discrimina os knobs (sweep: nota 0.9833 inicial e final, nada muda). Ajuste os cenários para que cada knob importe: muitos itens longos (limite_prompt), tipos variados com fato novo e preferência antiga competindo (peso_tipo), datas variadas (peso_recencia), descoberta com 2 usos (usos_para_promover) e itens com 10-40 dias (dias_para_podar). O padrão não precisa ser o ótimo.

=== PROBLEMAS A CORRIGIR (decisões de desenho já tomadas, siga-as) ===
1. `recuperar(consulta, k)`: item sem nenhuma palavra inteira em comum com a consulta NÃO é devolvido (recência e tipo só desempatam entre itens que casam). Hoje o teste `casamento_palavra_inteira` falha porque o distrator "tela de login pronta" volta para a consulta "log".
2. Separe dois conceitos: (a) `recuperar` devolve o ranking completo dos que casam; (b) nova `fn montar_prompt(&self, consulta) -> (Vec<Id>, usize /*chars*/)`: pega o ranking e inclui itens enquanto a soma dos textos couber em `limite_prompt`. recall_at_5 mede se os ids esperados estão entre os 5 primeiros do ranking E dentro do prompt montado; tokens_prompt_medio = chars do prompt / 4, média nas consultas. Assim limite_prompt maior gasta mais tokens e limite menor pode cortar o item certo.
3. O padrão (limite_prompt 4000) precisa ficar abaixo do teto de 1.5x: garanta que a suíte tenha consultas cujo ranking passe de 6000 chars se não houver limite (muito ruído casando a palavra da consulta), para que `limite_prompt = usize::MAX` estoure 1.5x os tokens do padrão e seja rejeitado — o teste `guardrail_rejeita_knobs_extremo` hoje falha.
4. O sweep hoje não muda nada (nota 0.9833 igual do começo ao fim). Com 1-3 resolvidos, confira que pelo menos um knob muda a nota (ex.: limite_prompt 3000 economiza tokens sem perder recall, ou peso_tipo 0.0 perde a preferência). Acrescente o teste `suite_discrimina`: existe pelo menos um valor de cada um de limite_prompt e peso_tipo na grade do sweep (2000/3000/4000/6000 e 0.0/0.15/0.3/0.6) cuja nota é diferente da nota do padrão.

Resultado: 8 testes passam; sweep: nota inicial 0.9, final 0.947, limite_prompt mudou, 40 tentativas, 4 rejeitadas.
=== crates/zylos-memgym/src/lib.rs ===
pub mod sweep;

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ErroMemoria {
    #[error("item nao encontrado")]
    NaoEncontrado,
    #[error("erro de serializacao: {0}")]
    Serializacao(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Knobs {
    pub limite_prompt: usize,
    pub peso_recencia: f64,
    pub peso_tipo: f64,
    pub usos_para_promover: u32,
    pub dias_para_podar: u32,
}

impl Default for Knobs {
    fn default() -> Self {
        Self {
            limite_prompt: 4000,
            peso_recencia: 0.5,
            peso_tipo: 0.3,
            usos_para_promover: 3,
            dias_para_podar: 30,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TipoItem {
    Preferencia,
    Decisao,
    Descoberta,
    Problema,
    Fato,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub dia: u32,
    pub tipo: TipoItem,
    pub topico: String,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct EntradaMemoria {
    item: Item,
    camada: Camada,
    usos: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Camada {
    Bruto,
    Wiki,
    Skill,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memoria {
    entradas: HashMap<u64, EntradaMemoria>,
    knobs: Knobs,
}

impl Memoria {
    pub fn nova(knobs: Knobs) -> Self {
        Self {
            entradas: HashMap::new(),
            knobs,
        }
    }

    pub fn gravar(&mut self, item: Item) {
        let entrada = EntradaMemoria {
            item,
            camada: Camada::Bruto,
            usos: 0,
        };
        self.entradas.insert(entrada.item.id, entrada);
    }

    fn palavras(texto: &str) -> HashSet<String> {
        texto
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_lowercase())
            .collect()
    }

    pub fn recuperar(&self, consulta: &str, k: usize) -> Vec<u64> {
        let pal_consulta = Self::palavras(consulta);
        if pal_consulta.is_empty() {
            return Vec::new();
        }

        let mut pontuacoes: Vec<(u64, f64)> = self
            .entradas
            .values()
            .filter_map(|e| {
                let pal_item = Self::palavras(&e.item.texto);
                let sobreposicao = pal_consulta.intersection(&pal_item).count() as f64;
                if sobreposicao == 0.0 {
                    return None;
                }

                // recência normalizada por 1000 para manter escala comparável
                let recencia = e.item.dia as f64 / 1000.0;

                let peso_tipo = match e.item.tipo {
                    TipoItem::Preferencia | TipoItem::Decisao => 1.0,
                    _ => 0.0,
                };

                let bonus_camada = match e.camada {
                    Camada::Skill => 1.0,
                    Camada::Wiki => 0.5,
                    Camada::Bruto => 0.0,
                };

                let pontuacao = sobreposicao
                    + self.knobs.peso_recencia * recencia
                    + self.knobs.peso_tipo * peso_tipo
                    + bonus_camada;

                Some((e.item.id, pontuacao))
            })
            .collect();

        // ordenação descendente por pontuação, ascendente por id em empate
        pontuacoes.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        pontuacoes.into_iter().take(k).map(|(id, _)| id).collect()
    }

    pub fn montar_prompt(&self, consulta: &str) -> (Vec<u64>, usize) {
        let ranking = self.recuperar(consulta, usize::MAX);
        let mut ids = Vec::new();
        let mut acumulado = 0usize;
        for id in ranking {
            if let Some(e) = self.entradas.get(&id) {
                let len = e.item.texto.len();
                if !ids.is_empty() && acumulado + len > self.knobs.limite_prompt {
                    break;
                }
                acumulado += len;
                ids.push(id);
            }
        }
        (ids, acumulado)
    }

    pub fn usar(&mut self, id: u64) -> Result<(), ErroMemoria> {
        let entrada = self.entradas.get_mut(&id).ok_or(ErroMemoria::NaoEncontrado)?;
        entrada.usos += 1;
        if entrada.usos >= self.knobs.usos_para_promover && entrada.camada == Camada::Bruto {
            entrada.camada = Camada::Skill;
        }
        Ok(())
    }

    pub fn podar(&mut self, dia_atual: u32) {
        self.entradas.retain(|_, e| {
            if e.camada == Camada::Skill {
                return true;
            }
            if e.item.tipo == TipoItem::Preferencia || e.item.tipo == TipoItem::Decisao {
                return true;
            }
            dia_atual.saturating_sub(e.item.dia) <= self.knobs.dias_para_podar
        });
    }

    pub fn salvar(&self) -> Result<String, ErroMemoria> {
        serde_json::to_string(self).map_err(|e| ErroMemoria::Serializacao(e.to_string()))
    }

    pub fn carregar(dados: &str) -> Result<Self, ErroMemoria> {
        serde_json::from_str(dados).map_err(|e| ErroMemoria::Serializacao(e.to_string()))
    }

    fn contar_tokens(&self) -> usize {
        self.entradas.values().map(|e| e.item.texto.len()).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cenario {
    pub nome: String,
    pub itens: Vec<Item>,
    pub consultas: Vec<String>,
    pub esperados: Vec<Vec<u64>>,
    pub usos: Vec<(u64, u32)>,
    pub dia_poda: u32,
    pub ids_sobreviventes: Vec<u64>,
}

struct Xorshift64 {
    estado: u64,
}

impl Xorshift64 {
    fn novo(semente: u64) -> Self {
        Self {
            estado: if semente == 0 { 1 } else { semente },
        }
    }

    fn proximo(&mut self) -> u64 {
        self.estado ^= self.estado << 13;
        self.estado ^= self.estado >> 7;
        self.estado ^= self.estado << 17;
        self.estado
    }

    fn ruido(&mut self) -> String {
        format!("palavra{}", self.proximo() % 1000)
    }
}

pub fn suite() -> Vec<Cenario> {
    let mut prng = Xorshift64::novo(42);
    let mut cenarios = Vec::new();

    // 1. fato antigo importante sobrevive a poda via promocao a skill
    let id_fato = 1;
    cenarios.push(Cenario {
        nome: "fato_antigo_sobrevive".into(),
        itens: vec![Item {
            id: id_fato,
            dia: 1,
            tipo: TipoItem::Fato,
            topico: "geral".into(),
            texto: "configuracao base do sistema".into(),
        }],
        consultas: vec!["configuracao base".into()],
        esperados: vec![vec![id_fato]],
        usos: vec![(id_fato, 3)],
        dia_poda: 31,
        ids_sobreviventes: vec![id_fato],
    });

    // 2. preferencia antiga compete com fato novo, peso_tipo e peso_recencia importam
    let id_pref = 2;
    let mut itens_pref = vec![Item {
        id: id_pref,
        dia: 1,
        tipo: TipoItem::Preferencia,
        topico: "ux".into(),
        texto: "tema escuro sempre".into(),
    }];
    for i in 0..400 {
        itens_pref.push(Item {
            id: 100 + i,
            dia: 50 + i as u32,
            tipo: TipoItem::Fato,
            topico: "ruido".into(),
            texto: format!("tema escuro ruido longo {} {}", prng.ruido(), prng.ruido()),
        });
    }
    cenarios.push(Cenario {
        nome: "preferencia_com_ruido".into(),
        itens: itens_pref,
        consultas: vec!["tema escuro".into()],
        esperados: vec![vec![id_pref]],
        usos: vec![],
        dia_poda: 100,
        ids_sobreviventes: vec![id_pref],
    });

    // 3. descoberta com 2 usos previos, usos_para_promover importa
    let id_desc = 3;
    cenarios.push(Cenario {
        nome: "descoberta_vira_skill".into(),
        itens: vec![Item {
            id: id_desc,
            dia: 20,
            tipo: TipoItem::Descoberta,
            topico: "perf".into(),
            texto: "cache local acelera leitura".into(),
        }],
        consultas: vec!["cache local".into()],
        esperados: vec![vec![id_desc]],
        usos: vec![(id_desc, 2)],
        dia_poda: 50,
        ids_sobreviventes: vec![id_desc],
    });

    // 4. distratores com substring nao casam, dias variados para peso_recencia
    let id_log = 4;
    cenarios.push(Cenario {
        nome: "distrator_substring".into(),
        itens: vec![
            Item {
                id: id_log,
                dia: 40,
                tipo: TipoItem::Problema,
                topico: "debug".into(),
                texto: "verificar log do servidor".into(),
            },
            Item {
                id: 5,
                dia: 10,
                tipo: TipoItem::Fato,
                topico: "auth".into(),
                texto: "tela de login atualizada".into(),
            },
        ],
        consultas: vec!["log".into()],
        esperados: vec![vec![id_log]],
        usos: vec![],
        dia_poda: 100,
        ids_sobreviventes: vec![],
    });

    // 5. valor que mudou, datas muito separadas para peso_recencia discriminar
    cenarios.push(Cenario {
        nome: "valor_mais_novo_primeiro".into(),
        itens: vec![
            Item {
                id: 6,
                dia: 10,
                tipo: TipoItem::Fato,
                topico: "cfg".into(),
                texto: "limite maximo de conexoes".into(),
            },
            Item {
                id: 7,
                dia: 80,
                tipo: TipoItem::Fato,
                topico: "cfg".into(),
                texto: "limite maximo de conexoes".into(),
            },
        ],
        consultas: vec!["limite maximo conexoes".into()],
        esperados: vec![vec![7, 6]],
        usos: vec![],
        dia_poda: 100,
        ids_sobreviventes: vec![],
    });

    // 6. paridade de restart, itens com 10-40 dias para dias_para_podar importar
    cenarios.push(Cenario {
        nome: "paridade_restart".into(),
        itens: vec![
            Item {
                id: 8,
                dia: 15,
                tipo: TipoItem::Decisao,
                topico: "arq".into(),
                texto: "usar formato binario".into(),
            },
            Item {
                id: 9,
                dia: 10,
                tipo: TipoItem::Fato,
                topico: "arq".into(),
                texto: "formato binario antigo".into(),
            },
            Item {
                id: 10,
                dia: 40,
                tipo: TipoItem::Fato,
                topico: "arq".into(),
                texto: "formato binario recente".into(),
            },
        ],
        consultas: vec!["formato binario".into()],
        esperados: vec![vec![8]],
        usos: vec![],
        dia_poda: 35,
        ids_sobreviventes: vec![8],
    });

    cenarios
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scorecard {
    pub recall_at_5: f64,
    pub tokens_prompt_medio: f64,
    pub sobreviveu_poda: f64,
    pub paridade_restart: bool,
    pub nota: f64,
    pub rejeitado: Option<String>,
}

fn medir(k: &Knobs) -> Scorecard {
    let cenarios = suite();

    let mut total_recall = 0.0;
    let mut total_consultas = 0;
    let mut total_tokens = 0.0;
    let mut total_sobreviventes = 0;
    let mut sobreviventes_encontrados = 0;
    let mut paridade_ok = true;

    for c in &cenarios {
        let mut mem = Memoria::nova(k.clone());
        for item in &c.itens {
            mem.gravar(item.clone());
        }

        for (id, vezes) in &c.usos {
            for _ in 0..*vezes {
                let _ = mem.usar(*id);
            }
        }

        if c.nome == "paridade_restart" {
            let antes = mem.recuperar(&c.consultas[0], 5);
            let json = mem.salvar().unwrap_or_default();
            if let Ok(carregada) = Memoria::carregar(&json) {
                let depois = carregada.recuperar(&c.consultas[0], 5);
                if antes != depois {
                    paridade_ok = false;
                }
            } else {
                paridade_ok = false;
            }
        }

        for (i, consulta) in c.consultas.iter().enumerate() {
            let (resultado, chars_prompt) = mem.montar_prompt(consulta);
            let top5: Vec<u64> = resultado.iter().copied().take(5).collect();
            total_tokens += chars_prompt as f64 / 4.0;
            total_consultas += 1;

            if i < c.esperados.len() {
                let esperado = &c.esperados[i];
                if !esperado.is_empty() {
                    let acertos = esperado
                        .iter()
                        .filter(|id| top5.contains(id) && resultado.contains(id))
                        .count();
                    total_recall += acertos as f64 / esperado.len() as f64;
                }
            }
        }

        mem.podar(c.dia_poda);
        total_sobreviventes += c.ids_sobreviventes.len();
        for id in &c.ids_sobreviventes {
            if mem.entradas.contains_key(id) {
                sobreviventes_encontrados += 1;
            }
        }
    }

    let recall_at_5 = if total_consultas > 0 {
        total_recall / total_consultas as f64
    } else {
        0.0
    };
    let tokens_prompt_medio = if total_consultas > 0 {
        total_tokens / total_consultas as f64
    } else {
        0.0
    };
    let sobreviveu_poda = if total_sobreviventes > 0 {
        sobreviventes_encontrados as f64 / total_sobreviventes as f64
    } else {
        1.0
    };

    Scorecard {
        recall_at_5,
        tokens_prompt_medio,
        sobreviveu_poda,
        paridade_restart: paridade_ok,
        nota: 0.0,
        rejeitado: None,
    }
}

pub fn avaliar(k: &Knobs) -> Scorecard {
    let score_ref = medir(&Knobs::default());
    let tokens_ref = if score_ref.tokens_prompt_medio == 0.0 {
        1.0
    } else {
        score_ref.tokens_prompt_medio
    };

    let mut score = medir(k);
    let razao_tokens = score.tokens_prompt_medio / tokens_ref;
    score.nota = score.recall_at_5 - 0.1 * razao_tokens;

    if !score.paridade_restart {
        score.rejeitado = Some("paridade de restart falhou".into());
    } else if score.sobreviveu_poda < 1.0 {
        score.rejeitado = Some("itens importantes perdidos na poda".into());
    } else if razao_tokens > 1.5 {
        score.rejeitado = Some("tokens medios excedem 1.5x o padrao".into());
    }

    score
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn determinismo_na_avaliacao() {
        let k = Knobs::default();
        let s1 = avaliar(&k);
        let s2 = avaliar(&k);
        let j1 = serde_json::to_string(&s1).unwrap_or_default();
        let j2 = serde_json::to_string(&s2).unwrap_or_default();
        assert_eq!(j1, j2);
    }

    #[test]
    fn casamento_palavra_inteira() {
        let mut mem = Memoria::nova(Knobs::default());
        mem.gravar(Item {
            id: 1,
            dia: 100,
            tipo: TipoItem::Preferencia,
            topico: "t".into(),
            texto: "verificar log agora".into(),
        });
        mem.gravar(Item {
            id: 2,
            dia: 1,
            tipo: TipoItem::Fato,
            topico: "t".into(),
            texto: "tela de login pronta".into(),
        });
        let res = mem.recuperar("log", 5);
        assert_eq!(res[0], 1, "item com palavra inteira log deve vir primeiro");
        assert!(!res.contains(&2), "distrator com login nao deve casar palavra log");
    }

    #[test]
    fn empate_mantem_default() {
        let k1 = Knobs::default();
        let s1 = avaliar(&k1);
        let mut k2 = Knobs::default();
        k2.usos_para_promover = 999;
        let s2 = avaliar(&k2);
        assert!((s1.nota - s2.nota).abs() < 1e-9, "knob que nao muda a nota deve manter o default");
        assert_eq!(s1.rejeitado, s2.rejeitado);
    }

    #[test]
    fn guardrail_rejeita_knobs_extremo() {
        let mut k = Knobs::default();
        k.limite_prompt = usize::MAX;
        let score = avaliar(&k);
        assert!(score.rejeitado.is_some(), "knob extremo que estoura tokens deve ser rejeitado");
    }

    #[test]
    fn suite_discrimina() {
        let nota_padrao = avaliar(&Knobs::default()).nota;
        let mut achou_limite = false;
        for limite in [2000usize, 3000, 4000, 6000] {
            let mut k = Knobs::default();
            k.limite_prompt = limite;
            if (avaliar(&k).nota - nota_padrao).abs() > 1e-9 {
                achou_limite = true;
                break;
            }
        }
        assert!(achou_limite, "nenhum valor de limite_prompt discriminou a nota");
        let mut achou_tipo = false;
        for peso in [0.0f64, 0.15, 0.3, 0.6] {
            let mut k = Knobs::default();
            k.peso_tipo = peso;
            if (avaliar(&k).nota - nota_padrao).abs() > 1e-9 {
                achou_tipo = true;
                break;
            }
        }
        assert!(achou_tipo, "nenhum valor de peso_tipo discriminou a nota");
    }
}
=== crates/zylos-memgym/src/sweep.rs ===
use serde::Serialize;

use crate::{avaliar, Knobs, Scorecard};

#[derive(Serialize)]
pub struct Tentativa {
    pub knob: String,
    pub valor: String,
    pub scorecard: Scorecard,
    pub aceita: bool,
}

#[derive(Serialize)]
pub struct ResultadoSweep {
    pub inicial: Knobs,
    pub final_: Knobs,
    pub scorecard_inicial: Scorecard,
    pub scorecard_final: Scorecard,
    pub tentativas: Vec<Tentativa>,
}

fn grades_limite() -> Vec<usize> { vec![2000, 3000, 4000, 6000] }
fn grades_recencia() -> Vec<f64> { vec![0.0, 0.25, 0.5, 0.75, 1.0] }
fn grades_tipo() -> Vec<f64> { vec![0.0, 0.15, 0.3, 0.6] }
fn grades_usos() -> Vec<u32> { vec![2, 3, 5] }
fn grades_dias() -> Vec<u32> { vec![7, 14, 30, 60] }

fn aplicar(k: &Knobs, knob: &str, val: &str) -> Option<Knobs> {
    let mut c = k.clone();
    match knob {
        "limite_prompt" => c.limite_prompt = val.parse().ok()?,
        "peso_recencia" => c.peso_recencia = val.parse().ok()?,
        "peso_tipo" => c.peso_tipo = val.parse().ok()?,
        "usos_para_promover" => c.usos_para_promover = val.parse().ok()?,
        "dias_para_podar" => c.dias_para_podar = val.parse().ok()?,
        _ => return None,
    }
    Some(c)
}

pub fn sweep(inicial: Knobs, passadas: usize) -> ResultadoSweep {
    let scorecard_inicial = avaliar(&inicial);
    let mut atual = inicial.clone();
    let mut nota_atual = scorecard_inicial.nota;
    let mut tentativas = Vec::new();

    for _ in 0..passadas {
        let mut mudou = false;

        for (nome, vals) in [
            ("limite_prompt", grades_limite().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("peso_recencia", grades_recencia().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("peso_tipo", grades_tipo().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("usos_para_promover", grades_usos().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ("dias_para_podar", grades_dias().iter().map(|v| v.to_string()).collect::<Vec<_>>()),
        ] {
            for val in &vals {
                if let Some(cand) = aplicar(&atual, nome, val) {
                    let sc = avaliar(&cand);
                    let rejeitada = sc.rejeitado.is_some();
                    let aceita = !rejeitada && sc.nota > nota_atual;
                    if aceita {
                        nota_atual = sc.nota;
                        atual = cand;
                        mudou = true;
                    }
                    tentativas.push(Tentativa {
                        knob: nome.to_string(),
                        valor: val.clone(),
                        scorecard: sc,
                        aceita,
                    });
                }
            }
        }

        if !mudou {
            break;
        }
    }

    let scorecard_final = avaliar(&atual);
    ResultadoSweep {
        inicial,
        final_: atual,
        scorecard_inicial,
        scorecard_final,
        tentativas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nota_final_maior_ou_igual_inicial() {
        let ini = Knobs::default();
        let res = sweep(ini.clone(), 3);
        assert!(res.scorecard_final.nota >= res.scorecard_inicial.nota);
    }

    #[test]
    fn empate_mantem_atual() {
        let ini = Knobs::default();
        let r1 = sweep(ini.clone(), 3);
        let r2 = sweep(ini, 3);
        assert_eq!(r1.final_, r2.final_);
        // nenhuma tentativa aceita tem nota <= a nota vigente no momento
        let mut nota_vigente = r1.scorecard_inicial.nota;
        for t in &r1.tentativas {
            if t.aceita {
                assert!(t.scorecard.nota > nota_vigente);
                nota_vigente = t.scorecard.nota;
            }
        }
    }

    #[test]
    fn deterministico_json_identico() {
        let ini = Knobs::default();
        let r1 = sweep(ini.clone(), 2);
        let r2 = sweep(ini, 2);
        let j1 = serde_json::to_string(&r1).unwrap_or_default();
        let j2 = serde_json::to_string(&r2).unwrap_or_default();
        assert_eq!(j1, j2);
    }
}
=== crates/zylos-memgym/src/main.rs ===
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use zylos_memgym::{avaliar, Knobs};
use zylos_memgym::sweep::sweep;

fn uso() {
    eprintln!("uso: zylos-memgym <comando> [opcoes]");
    eprintln!("  sweep [--saida DIR] [--passadas N]");
    eprintln!("  avaliar");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        uso();
        process::exit(2);
    }

    match args[0].as_str() {
        "sweep" => cmd_sweep(&args[1..]),
        "avaliar" => cmd_avaliar(),
        _ => {
            uso();
            process::exit(2);
        }
    }
}

fn cmd_avaliar() {
    let k = Knobs::default();
    let sc = avaliar(&k);
    match serde_json::to_string_pretty(&sc) {
        Ok(j) => println!("{j}"),
        Err(e) => {
            eprintln!("erro serializando: {e}");
            process::exit(1);
        }
    }
}

fn cmd_sweep(args: &[String]) {
    let mut dir_saida: PathBuf = PathBuf::from("target/memgym");
    let mut passadas: usize = 3;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--saida" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("erro: --saida requer argumento");
                    process::exit(1);
                }
                dir_saida = PathBuf::from(&args[i]);
            }
            "--passadas" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("erro: --passadas requer argumento");
                    process::exit(1);
                }
                match args[i].parse::<usize>() {
                    Ok(v) => passadas = v,
                    Err(_) => {
                        eprintln!("erro: --passadas invalido");
                        process::exit(1);
                    }
                }
            }
            _ => {
                uso();
                process::exit(2);
            }
        }
        i += 1;
    }

    let ini = Knobs::default();
    let resultado = sweep(ini, passadas);

    if let Err(e) = fs::create_dir_all(&dir_saida) {
        eprintln!("erro criando diretorio: {e}");
        process::exit(1);
    }

    let caminho = dir_saida.join("sweep-summary.json");
    match serde_json::to_string_pretty(&resultado) {
        Ok(json) => {
            if let Err(e) = fs::write(&caminho, json) {
                eprintln!("erro escrevendo arquivo: {e}");
                process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("erro serializando: {e}");
            process::exit(1);
        }
    }

    let mut mudados = Vec::new();
    if resultado.inicial.limite_prompt != resultado.final_.limite_prompt { mudados.push("limite_prompt"); }
    if (resultado.inicial.peso_recencia - resultado.final_.peso_recencia).abs() > f64::EPSILON { mudados.push("peso_recencia"); }
    if (resultado.inicial.peso_tipo - resultado.final_.peso_tipo).abs() > f64::EPSILON { mudados.push("peso_tipo"); }
    if resultado.inicial.usos_para_promover != resultado.final_.usos_para_promover { mudados.push("usos_para_promover"); }
    if resultado.inicial.dias_para_podar != resultado.final_.dias_para_podar { mudados.push("dias_para_podar"); }

    let rejeitadas = resultado.tentativas.iter().filter(|t| t.scorecard.rejeitado.is_some()).count();

    println!("nota inicial: {}", resultado.scorecard_inicial.nota);
    println!("nota final: {}", resultado.scorecard_final.nota);
    println!("knobs mudados: {}", if mudados.is_empty() { "nenhum".to_string() } else { mudados.join(", ") });
    println!("tentativas: {}", resultado.tentativas.len());
    println!("rejeitadas: {rejeitadas}");
}
