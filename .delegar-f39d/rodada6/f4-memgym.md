Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.4 (inspirado no ginásio de memória do manifold): avaliar políticas de memória com testes objetivos, repetíveis e sem custo de modelo, para comparar opções com números.

Crie a crate `crates/zylos-memgym` (eu registro no workspace; Cargo.toml usa `version.workspace = true` etc., deps: serde, serde_json, thiserror; lints.workspace = true; `[[bin]] name = "zylos-memgym" path = "src/main.rs"`). Arquivos: `Cargo.toml`, `src/lib.rs`, `src/main.rs`.
lib.rs:
- `pub struct Knobs { pub limite_prompt: usize /*chars no prompt, padrão 4000*/, pub peso_recencia: f64 /*0.5*/, pub peso_tipo: f64 /*0.3*/, pub usos_para_promover: u32 /*3*/, pub dias_para_podar: u32 /*30*/ }` com `Default` (esses são os valores atuais do 34.20).
- Simulador determinístico de memória em três camadas (bruto, wiki por tópico, skills promovidas): `Memoria::gravar(item)`, `recuperar(consulta, k) -> Vec<Id>` (pontuação = sobreposição de palavras inteiras + peso_recencia*recência + peso_tipo*(tipo prioritário)), `usar(id)` (contador de usos; ao chegar em usos_para_promover vira skill), `podar(dia_atual)` (remove bruto não usado há mais de dias_para_podar, nunca remove preferência/decisão nem skill), `salvar()->String` / `carregar(&str)` em JSON (restart). Itens têm: id, dia, tipo (preferencia, decisao, descoberta, problema, fato), topico, texto.
- Suíte fixa `pub fn suite() -> Vec<Cenario>`, gerada por um PRNG próprio simples (xorshift64 com semente fixa, nada de rand), com pelo menos 6 cenários: fato antigo importante que precisa sobreviver à poda; preferência que deve aparecer no prompt mesmo com muito ruído novo; descoberta usada várias vezes que vira skill; distratores com substring (consulta "log" não pode casar "login": casamento por palavra inteira); valor que mudou (o mais novo tem de vir antes); paridade de restart (salvar+carregar no meio dá o mesmo resultado).
- `pub struct Scorecard { recall_at_5: f64, tokens_prompt_medio: f64, sobreviveu_poda: f64, paridade_restart: bool, nota: f64, rejeitado: Option<String> }`. Guardrails que REJEITAM o candidato: paridade_restart falsa, sobreviveu_poda < 1.0, ou tokens médios > 1.5x os do padrão. nota = recall_at_5 - 0.1 * (tokens/tokens_padrao).
- `pub fn avaliar(k: &Knobs) -> Scorecard`.
- `pub fn sweep(inicial: Knobs, passadas: usize) -> ResultadoSweep`: descida coordenada — para cada knob, testa uma grade fixa de valores, troca só se a nota for ESTRITAMENTE maior (empate mantém o valor atual), registra cada tentativa. `ResultadoSweep { inicial, final_, scorecard_inicial, scorecard_final, tentativas: Vec<Tentativa> }` serializável.
main.rs: `zylos-memgym sweep [--saida DIR] [--passadas N]` grava `DIR/sweep-summary.json` (padrão DIR=target/memgym) mesmo se alguma tentativa for rejeitada, imprime resumo de 5 linhas; `zylos-memgym avaliar` imprime o scorecard do padrão em JSON. Parse de argumentos à mão (sem clap). Código de saída 0.
Testes: suíte é determinística (avaliar 2x dá JSON idêntico); casamento por palavra inteira; empate mantém o default (knob que não muda a nota não muda); guardrail rejeita knobs que podam preferência (dias_para_podar irrelevante pois nunca poda preferência — teste com um knob extremo que estoura tokens); sweep nunca termina com nota menor que a inicial.

=== PROBLEMAS A CORRIGIR ===
1. `recuperar` ignora `limite_prompt`: depois de ordenar, acumule o tamanho do texto e pare ao passar de `knobs.limite_prompt` (o top-k fica limitado pelo orçamento).
2. Cenário "fato_antigo_sobrevive": um fato antigo importante tem de sobreviver à poda; use `usar(id)` nele (uso recente) ou faça dele uma decisão, e preencha `ids_sobreviventes` com o id dele.
3. Teste `casamento_palavra_inteira` falha (left [1,2], right [1]): o distrator empata e o desempate por id o põe na frente. Dê ao distrator pontuação claramente menor (dia mais antigo e tipo fato) e afirme que o item certo vem primeiro e que o distrator com "login" NÃO pontua por palavra ("log" não casa "login").
4. Teste `guardrail_rejeita_knobs_extremo` falha (rejeitado None): use um knob que estoure de fato os tokens (ex.: limite_prompt enorme com cenário de muito ruído, garantindo > 1.5x do padrão) e afirme que foi rejeitado.
5. paridade_restart: recupere com a memória original, `salvar()`, `carregar()` numa instância nova, recupere de novo e compare os vetores (hoje compara antes/depois da poda na mesma instância).
6. A suíte não discrimina os knobs (sweep: nota 0.9833 inicial e final, nada muda). Ajuste os cenários para que cada knob importe: muitos itens longos (limite_prompt), tipos variados com fato novo e preferência antiga competindo (peso_tipo), datas variadas (peso_recencia), descoberta com 2 usos (usos_para_promover) e itens com 10-40 dias (dias_para_podar). O padrão não precisa ser o ótimo.

=== crates/zylos-memgym/src/lib.rs (atual) ===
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
            .map(|e| {
                let pal_item = Self::palavras(&e.item.texto);
                let sobreposicao = pal_consulta.intersection(&pal_item).count() as f64;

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

                (e.item.id, pontuacao)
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

    // 1. fato antigo importante sobrevive à poda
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
        usos: vec![],
        dia_poda: 31,
        ids_sobreviventes: vec![], // fato bruto sem uso é podado
    });

    // 2. preferência aparece mesmo com ruído novo
    let id_pref = 2;
    let mut itens_pref = vec![Item {
        id: id_pref,
        dia: 1,
        tipo: TipoItem::Preferencia,
        topico: "ux".into(),
        texto: "tema escuro sempre".into(),
    }];
    for i in 0..20 {
        itens_pref.push(Item {
            id: 100 + i,
            dia: 30 + i as u32,
            tipo: TipoItem::Fato,
            topico: "ruido".into(),
            texto: format!("tema escuro {}", prng.ruido()),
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

    // 3. descoberta promovida a skill
    let id_desc = 3;
    cenarios.push(Cenario {
        nome: "descoberta_vira_skill".into(),
        itens: vec![Item {
            id: id_desc,
            dia: 10,
            tipo: TipoItem::Descoberta,
            topico: "perf".into(),
            texto: "cache local acelera leitura".into(),
        }],
        consultas: vec!["cache local".into()],
        esperados: vec![vec![id_desc]],
        usos: vec![(id_desc, 3)],
        dia_poda: 50,
        ids_sobreviventes: vec![id_desc],
    });

    // 4. distratores com substring não casam
    let id_log = 4;
    cenarios.push(Cenario {
        nome: "distrator_substring".into(),
        itens: vec![
            Item {
                id: id_log,
                dia: 20,
                tipo: TipoItem::Problema,
                topico: "debug".into(),
                texto: "verificar log do servidor".into(),
            },
            Item {
                id: 5,
                dia: 21,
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

    // 5. valor que mudou (mais novo primeiro)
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
                dia: 20,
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

    // 6. paridade de restart
    cenarios.push(Cenario {
        nome: "paridade_restart".into(),
        itens: vec![Item {
            id: 8,
            dia: 15,
            tipo: TipoItem::Decisao,
            topico: "arq".into(),
            texto: "usar formato binario".into(),
        }],
        consultas: vec!["formato binario".into()],
        esperados: vec![vec![8]],
        usos: vec![],
        dia_poda: 100,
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

pub fn avaliar(k: &Knobs) -> Scorecard {
    let cenarios = suite();
    let padrao = Knobs::default();

    let mut total_recall = 0.0;
    let mut total_consultas = 0;
    let mut total_tokens = 0.0;
    let mut total_sobreviventes = 0;
    let mut sobreviventes_encontrados = 0;
    let mut paridade_ok = true;

    let mut mem_padrao = Memoria::nova(padrao.clone());
    for c in &cenarios {
        for item in &c.itens {
            mem_padrao.gravar(item.clone());
        }
    }
    let tokens_padrao = mem_padrao.contar_tokens() as f64;
    let tokens_padrao = if tokens_padrao == 0.0 { 1.0 } else { tokens_padrao };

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
            let json = mem.salvar().unwrap_or_default();
            if let Ok(mut carregada) = Memoria::carregar(&json) {
                let antes = carregada.recuperar(&c.consultas[0], 5);
                carregada.podar(c.dia_poda);
                let depois = carregada.recuperar(&c.consultas[0], 5);
                if antes != depois {
                    paridade_ok = false;
                }
            } else {
                paridade_ok = false;
            }
        }

        for (i, consulta) in c.consultas.iter().enumerate() {
            let resultado = mem.recuperar(consulta, 5);
            total_tokens += mem.contar_tokens() as f64;
            total_consultas += 1;

            if i < c.esperados.len() {
                let esperado = &c.esperados[i];
                if !esperado.is_empty() {
                    let acertos = esperado
                        .iter()
                        .filter(|id| resultado.contains(id))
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

    let razao_tokens = tokens_prompt_medio / tokens_padrao;
    let nota = recall_at_5 - 0.1 * razao_tokens;

    let mut rejeitado = None;
    if !paridade_ok {
        rejeitado = Some("paridade de restart falhou".into());
    } else if sobreviveu_poda < 1.0 {
        rejeitado = Some("itens importantes perdidos na poda".into());
    } else if razao_tokens > 1.5 {
        rejeitado = Some("tokens medios excedem 1.5x o padrao".into());
    }

    Scorecard {
        recall_at_5,
        tokens_prompt_medio,
        sobreviveu_poda,
        paridade_restart: paridade_ok,
        nota,
        rejeitado,
    }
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
            dia: 1,
            tipo: TipoItem::Fato,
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
        assert_eq!(res, vec![1]);
    }

    #[test]
    fn empate_mantem_default() {
        let mut k = Knobs::default();
        let s1 = avaliar(&k);
        k.limite_prompt = 9999; // não afeta pontuação de recuperação
        let s2 = avaliar(&k);
        assert_eq!(s1.nota, s2.nota);
    }

    #[test]
    fn guardrail_rejeita_knobs_extremo() {
        let mut k = Knobs::default();
        k.dias_para_podar = 0;
        k.limite_prompt = usize::MAX;
        // adicionamos cenário extra via avaliação direta para estourar tokens
        // como a suíte é fixa, testamos se a lógica de rejeição funciona com poda agressiva
        let score = avaliar(&k);
        // fatos antigos são podados, então sobreviveu_poda < 1.0 deve rejeitar
        assert!(score.rejeitado.is_some());
    }
}
