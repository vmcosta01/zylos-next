//! Avaliadores nomeados sobre execuções gravadas do zylos e um portão tipado
//! que explica por que a execução noturna falhou.

#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use zylos_agente::{Execucao, TipoPasso};

pub mod compactacao_dura;
pub mod compactacao_fatos;
pub mod compactacao_mudanca;
pub mod curva;
pub mod matriz;
pub mod meta_avaliacao;
pub mod nota_economia;
pub mod receita_ab;

/// Uma nota de 0.0 (ruim) a 1.0 (ótimo) com o valor medido e o porquê.
pub struct Nota {
    pub avaliador: &'static str,
    pub valor: f64,
    pub medido: serde_json::Value,
    pub detalhe: String,
    /// Não havia o que medir: o `valor` não quer dizer nada e o portão só avisa.
    pub nao_medido: bool,
}

/// Um avaliador produz uma nota para uma execução.
pub trait Avaliador: Send + Sync {
    fn nome(&self) -> &'static str;
    fn avaliar(&self, e: &Execucao) -> Nota;
    /// A falha tipada quando a nota `n` (deste avaliador) fica abaixo do piso.
    fn falha(&self, e: &Execucao, n: &Nota, piso: f64) -> FalhaGate {
        FalhaGate::NotaBaixa {
            execucao: e.id.clone(),
            avaliador: self.nome().to_string(),
            valor: n.valor,
            piso,
        }
    }
}

/// Nomes dos avaliadores padrão (os mesmos da [`Politica`]).
pub const CUSTO: &str = "custo";
pub const TRABALHO_REPETIDO: &str = "trabalho_repetido";
pub const SEM_PROGRESSO: &str = "sem_progresso";
pub const SUCESSO_FERRAMENTAS: &str = "sucesso_ferramentas";

/// Custo da execução: 1.0 até o teto, cai linear até 0 em 2x o teto.
pub struct Custo {
    pub teto_usd: f64,
    pub teto_tokens: u64,
}

impl Avaliador for Custo {
    fn nome(&self) -> &'static str {
        CUSTO
    }

    fn falha(&self, e: &Execucao, _: &Nota, _: f64) -> FalhaGate {
        FalhaGate::CustoAlto {
            execucao: e.id.clone(),
            usd: e.gasto.custo_usd,
            tokens: e.gasto.tokens_entrada + e.gasto.tokens_saida,
            teto_usd: self.teto_usd,
            teto_tokens: self.teto_tokens,
        }
    }

    fn avaliar(&self, e: &Execucao) -> Nota {
        let (valor, detalhe) = match e.gasto.custo_usd {
            Some(usd) => {
                let n = nota_linear(usd, self.teto_usd);
                (
                    n,
                    format!("custo US$ {:.2} com teto US$ {:.2}", usd, self.teto_usd),
                )
            }
            None => {
                let tokens = e.gasto.tokens_entrada + e.gasto.tokens_saida;
                let teto = self.teto_tokens as f64;
                let n = nota_linear(tokens as f64, teto);
                (
                    n,
                    format!(
                        "{} tokens (sem custo em USD) com teto {}",
                        tokens, self.teto_tokens
                    ),
                )
            }
        };
        Nota {
            avaliador: self.nome(),
            valor,
            medido: serde_json::json!({
                "custo_usd": e.gasto.custo_usd,
                "teto_usd": self.teto_usd,
                "teto_tokens": self.teto_tokens,
                "tokens_entrada": e.gasto.tokens_entrada,
                "tokens_saida": e.gasto.tokens_saida,
            }),
            detalhe,
            nao_medido: false,
        }
    }
}

/// Valor com duas casas e vírgula decimal ("0,84").
fn numero_pt(v: f64) -> String {
    format!("{v:.2}").replace('.', ",")
}

/// Nota linear: 1.0 até o teto, cai até 0.0 em 2x o teto.
fn nota_linear(medida: f64, teto: f64) -> f64 {
    if medida <= teto {
        1.0
    } else if medida >= 2.0 * teto {
        0.0
    } else {
        1.0 - (medida - teto) / teto
    }
}

/// Uma chamada de ferramenta da execução.
struct Chamada<'a> {
    nome: &'a str,
    assinatura: String,
    erro: bool,
    /// O passo em que o modelo decidiu a chamada (`Pensamento`): as da mesma volta foram pedidas
    /// juntas, sem ver o resultado umas das outras. O que um programa chama vai com ele.
    decisao: u64,
}

/// As chamadas de ferramenta, em ordem; passo sem nome é pulado. Chamada feita por dentro de um
/// programa (`pai`) leva junto o texto dele: um programa novo que relê as mesmas páginas não é
/// repetição, o mesmo programa rodado de novo é, e a chamada repetida dentro do mesmo programa
/// também (defeito 241).
fn chamadas(e: &Execucao) -> Vec<Chamada<'_>> {
    let ferramentas = e.passos.iter().filter(|p| p.tipo == TipoPasso::Ferramenta);
    // `pai` é o número do passo do programa.
    let programas: HashMap<u64, &serde_json::Value> = ferramentas
        .clone()
        .map(|p| (u64::from(p.numero), &p.detalhe["argumentos"]))
        .collect();
    let mut volta = None;
    let mut voltas: HashMap<u64, u64> = HashMap::new();
    for p in &e.passos {
        let numero = u64::from(p.numero);
        match p.tipo {
            TipoPasso::Pensamento => volta = Some(numero),
            // Execução gravada sem os passos do modelo: cada chamada é uma decisão.
            TipoPasso::Ferramenta => {
                voltas.insert(numero, volta.unwrap_or(numero));
            }
            _ => {}
        }
    }
    ferramentas
        .filter_map(|p| {
            let d = &p.detalhe;
            let nome = d["nome"].as_str()?;
            let mut sig = assinatura(nome, &d["argumentos"]);
            let pai = d["pai"].as_u64();
            if let Some(programa) = pai.and_then(|pai| programas.get(&pai)) {
                sig = assinatura(&sig, programa);
            }
            Some(Chamada {
                nome,
                assinatura: sig,
                erro: d["erro"].as_bool().unwrap_or(false),
                decisao: {
                    let quem = pai.unwrap_or(u64::from(p.numero));
                    voltas.get(&quem).copied().unwrap_or(quem)
                },
            })
        })
        .collect()
}

/// Trabalho repetido: mesma ferramenta com os mesmos argumentos várias vezes.
pub struct TrabalhoRepetido {
    pub max_repeticoes: u32,
}

/// Assinatura de uma chamada: sha256 do nome + argumentos canônicos (chaves ordenadas).
fn assinatura(nome: &str, argumentos: &serde_json::Value) -> String {
    let mut canonical = String::new();
    escrever_canonico(argumentos, &mut canonical);
    let mut h = Sha256::new();
    h.update(nome.as_bytes());
    h.update(canonical.as_bytes());
    format!("{:x}", h.finalize())
}

/// Escreve JSON canônico: objetos com chaves ordenadas.
fn escrever_canonico(v: &serde_json::Value, saida: &mut String) {
    match v {
        serde_json::Value::Object(map) => {
            saida.push('{');
            let mut chaves: Vec<&String> = map.keys().collect();
            chaves.sort();
            for (i, k) in chaves.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                saida.push_str(&serde_json::to_string(k).unwrap_or_default());
                saida.push(':');
                escrever_canonico(&map[*k], saida);
            }
            saida.push('}');
        }
        serde_json::Value::Array(a) => {
            saida.push('[');
            for (i, item) in a.iter().enumerate() {
                if i > 0 {
                    saida.push(',');
                }
                escrever_canonico(item, saida);
            }
            saida.push(']');
        }
        outro => {
            saida.push_str(&outro.to_string());
        }
    }
}

impl Avaliador for TrabalhoRepetido {
    fn nome(&self) -> &'static str {
        TRABALHO_REPETIDO
    }

    fn falha(&self, e: &Execucao, n: &Nota, _: f64) -> FalhaGate {
        FalhaGate::TrabalhoRepetido {
            execucao: e.id.clone(),
            repeticoes: n.medido["repeticoes"].as_u64().unwrap_or(0) as u32,
            exemplo: n.medido["exemplo"].as_str().unwrap_or("").to_string(),
        }
    }

    fn avaliar(&self, e: &Execucao) -> Nota {
        let mut vistas: HashSet<String> = HashSet::new();
        let mut maior_repeticao: u32 = 0;
        let mut exemplo = String::new();
        for c in chamadas(e) {
            if !vistas.insert(c.assinatura) {
                maior_repeticao += 1;
                if exemplo.is_empty() {
                    exemplo = c.nome.to_string();
                }
            }
        }
        let valor = if maior_repeticao <= self.max_repeticoes {
            1.0
        } else {
            // Exceder o máximo fica sempre ESTRITAMENTE abaixo de 0,5 (o piso compara com `<`).
            (0.49 * self.max_repeticoes as f64 / maior_repeticao as f64).clamp(0.0, 0.49)
        };
        Nota {
            avaliador: self.nome(),
            valor,
            medido: serde_json::json!({
                "repeticoes": maior_repeticao,
                "exemplo": exemplo,
                "max_repeticoes": self.max_repeticoes,
            }),
            detalhe: format!(
                "{} chamadas repetidas (máximo {})",
                maior_repeticao, self.max_repeticoes
            ),
            nao_medido: false,
        }
    }
}

/// Sem progresso: maior sequência de decisões seguidas do modelo que não trazem nada novo. As
/// chamadas pedidas juntas numa volta contam uma vez (defeito 335), e um programa também, com
/// tudo o que chamou por dentro: um erro que derruba dez chamadas é um tropeço só (defeito 241).
pub struct SemProgresso {
    pub janela: usize,
}

impl Avaliador for SemProgresso {
    fn nome(&self) -> &'static str {
        SEM_PROGRESSO
    }

    fn falha(&self, e: &Execucao, n: &Nota, _: f64) -> FalhaGate {
        FalhaGate::SemProgresso {
            execucao: e.id.clone(),
            chamadas_seguidas: n.medido["chamadas_seguidas"].as_u64().unwrap_or(0) as usize,
            janela: self.janela,
        }
    }

    fn avaliar(&self, e: &Execucao) -> Nota {
        let mut vistas: HashSet<String> = HashSet::new();
        let mut seq_atual: usize = 0;
        let mut maior_seq: usize = 0;
        // Programas da mesma volta rodam juntos, e os passos de um entram no meio dos do outro.
        let mut decisoes: Vec<(u64, bool)> = Vec::new();
        for c in chamadas(e) {
            let novo = !c.erro && vistas.insert(c.assinatura);
            match decisoes.iter_mut().find(|(d, _)| *d == c.decisao) {
                Some((_, n)) => *n |= novo,
                None => decisoes.push((c.decisao, novo)),
            }
        }
        for (_, novo) in decisoes {
            if novo {
                seq_atual = 0;
            } else {
                seq_atual += 1;
                // Uma decisão sozinha (ex.: o primeiro erro) não é "sem progresso".
                if seq_atual >= 2 {
                    maior_seq = maior_seq.max(seq_atual);
                }
            }
        }
        let valor = if maior_seq >= self.janela {
            0.0
        } else {
            1.0 - maior_seq as f64 / self.janela as f64
        };
        Nota {
            avaliador: self.nome(),
            valor,
            medido: serde_json::json!({ "chamadas_seguidas": maior_seq, "janela": self.janela }),
            detalhe: format!(
                "{} decisões seguidas sem trazer nada novo (janela {})",
                maior_seq, self.janela
            ),
            nao_medido: false,
        }
    }
}

/// Fração de chamadas de ferramenta sem erro. `minimo` sobe o piso do portão para este
/// avaliador (vale o maior entre ele e o da política).
pub struct SucessoFerramentas {
    pub minimo: f64,
}

impl Avaliador for SucessoFerramentas {
    fn nome(&self) -> &'static str {
        SUCESSO_FERRAMENTAS
    }

    fn falha(&self, e: &Execucao, n: &Nota, _: f64) -> FalhaGate {
        FalhaGate::FerramentasFalhando {
            execucao: e.id.clone(),
            fracao_sucesso: n.valor,
        }
    }

    fn avaliar(&self, e: &Execucao) -> Nota {
        let mut total: usize = 0;
        let mut sem_erro: usize = 0;
        for p in &e.passos {
            if p.tipo != TipoPasso::Ferramenta {
                continue;
            }
            total += 1;
            if !p
                .detalhe
                .get("erro")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                sem_erro += 1;
            }
        }
        let (valor, detalhe, nao_medido) = if total == 0 {
            (
                0.0,
                "não medido: nenhuma chamada de ferramenta".to_string(),
                true,
            )
        } else {
            (
                sem_erro as f64 / total as f64,
                format!("{}/{} chamadas sem erro", sem_erro, total),
                false,
            )
        };
        Nota {
            avaliador: self.nome(),
            valor,
            medido: serde_json::json!({ "total": total, "sem_erro": sem_erro, "minimo": self.minimo }),
            detalhe,
            nao_medido,
        }
    }
}

/// Política do portão: piso por avaliador (nota abaixo disso falha).
pub struct Politica {
    pub pisos: Vec<(&'static str, f64)>,
}

impl Default for Politica {
    fn default() -> Self {
        Politica {
            pisos: vec![
                (CUSTO, 0.5),
                (TRABALHO_REPETIDO, 0.5),
                (SEM_PROGRESSO, 0.5),
                (SUCESSO_FERRAMENTAS, 0.5),
            ],
        }
    }
}

/// Falha tipada com nome.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum FalhaGate {
    CustoAlto {
        execucao: String,
        usd: Option<f64>,
        tokens: u64,
        teto_usd: f64,
        teto_tokens: u64,
    },
    TrabalhoRepetido {
        execucao: String,
        repeticoes: u32,
        exemplo: String,
    },
    SemProgresso {
        execucao: String,
        chamadas_seguidas: usize,
        janela: usize,
    },
    FerramentasFalhando {
        execucao: String,
        fracao_sucesso: f64,
    },
    ExecucaoComErro {
        execucao: String,
        erro: String,
    },
    /// 63.17: a política espera este avaliador e ele não deu nota. Não se decide com os que
    /// sobraram: o portão reprova.
    VerificadorAusente {
        execucao: String,
        avaliador: String,
    },
    /// Avaliador sem falha própria (ex.: um avaliador novo) abaixo do piso.
    NotaBaixa {
        execucao: String,
        avaliador: String,
        valor: f64,
        piso: f64,
    },
}

impl FalhaGate {
    /// Frase em português explicando a falha.
    pub fn explicar(&self) -> String {
        match self {
            FalhaGate::CustoAlto {
                execucao,
                usd,
                tokens,
                teto_usd,
                teto_tokens,
            } => match usd {
                Some(u) => format!(
                    "custo alto: US$ {} (teto US$ {}) na execução {}",
                    numero_pt(*u),
                    numero_pt(*teto_usd),
                    execucao
                ),
                None => format!(
                    "custo alto: {} tokens sem custo em USD (teto {} tokens) na execução {}",
                    tokens, teto_tokens, execucao
                ),
            },
            FalhaGate::TrabalhoRepetido { execucao, repeticoes, exemplo } => format!(
                "trabalho repetido: {} chamadas repetidas (exemplo: {}) na execução {}",
                repeticoes, exemplo, execucao
            ),
            FalhaGate::SemProgresso { execucao, chamadas_seguidas, janela } => format!(
                "sem progresso: {} decisões seguidas sem trazer nada novo (janela {}) na execução {}",
                chamadas_seguidas, janela, execucao
            ),
            FalhaGate::FerramentasFalhando { execucao, fracao_sucesso } => format!(
                "ferramentas falhando: {:.0}% de sucesso (abaixo do piso) na execução {}",
                fracao_sucesso * 100.0,
                execucao
            ),
            FalhaGate::ExecucaoComErro { execucao, erro } => format!(
                "execução com erro: {} na execução {}",
                erro, execucao
            ),
            FalhaGate::VerificadorAusente {
                execucao,
                avaliador,
            } => format!("verificador ausente: {avaliador} não deu nota na execução {execucao}"),
            FalhaGate::NotaBaixa {
                execucao,
                avaliador,
                valor,
                piso,
            } => format!(
                "nota baixa: {} ficou com {} (piso {}) na execução {}",
                avaliador,
                numero_pt(*valor),
                numero_pt(*piso),
                execucao
            ),
        }
    }
}

/// Resultado do portão sobre um lote de execuções.
pub struct Veredito {
    pub notas: Vec<(String, Vec<Nota>)>,
    pub falhas: Vec<FalhaGate>,
    /// (execução, avaliador) do que não pôde ser medido.
    pub nao_medidos: Vec<(String, &'static str)>,
}

impl Veredito {
    /// O portão passou?
    pub fn passou(&self) -> bool {
        self.falhas.is_empty()
    }

    /// Relatório em texto: uma linha por execução com as notas, depois as falhas.
    pub fn relatorio(&self) -> String {
        let mut s = String::new();
        for (id, notas) in &self.notas {
            let _ = write!(s, "{}:", id);
            for n in notas {
                if n.nao_medido {
                    let _ = write!(s, " {}=não medido", n.avaliador);
                } else {
                    let _ = write!(s, " {}={:.2}", n.avaliador, n.valor);
                }
            }
            s.push('\n');
        }
        for (id, avaliador) in &self.nao_medidos {
            let _ = writeln!(s, "- não medido: {avaliador} na execução {id}");
        }
        if self.falhas.is_empty() {
            let _ = writeln!(s, "portão: passou");
        } else {
            let _ = writeln!(s, "portão: falhou");
            for f in &self.falhas {
                let _ = writeln!(s, "- {}", f.explicar());
            }
        }
        s
    }
}

/// Os quatro avaliadores com os limites padrão.
pub fn avaliadores_padrao() -> Vec<Box<dyn Avaliador>> {
    vec![
        Box::new(Custo {
            teto_usd: 0.50,
            teto_tokens: 200_000,
        }),
        Box::new(TrabalhoRepetido { max_repeticoes: 2 }),
        Box::new(SemProgresso { janela: 6 }),
        Box::new(SucessoFerramentas { minimo: 0.5 }),
    ]
}

/// Avalia várias execuções e aplica a política do portão.
pub fn avaliar_portao(
    execs: &[Execucao],
    avaliadores: &[Box<dyn Avaliador>],
    politica: &Politica,
) -> Veredito {
    let mut notas = Vec::new();
    let mut falhas = Vec::new();
    let mut nao_medidos = Vec::new();
    for e in execs {
        let notas_exec: Vec<Nota> = avaliadores.iter().map(|a| a.avaliar(e)).collect();
        for (esperado, _) in &politica.pisos {
            if !notas_exec.iter().any(|n| n.avaliador == *esperado) {
                falhas.push(FalhaGate::VerificadorAusente {
                    execucao: e.id.clone(),
                    avaliador: esperado.to_string(),
                });
            }
        }
        for (a, n) in avaliadores.iter().zip(&notas_exec) {
            let nome = n.avaliador;
            if n.nao_medido {
                nao_medidos.push((e.id.clone(), nome));
                // Sem medida não há o que comparar com o piso: não reprova, mas aparece.
                continue;
            }
            if let Some((_, piso)) = politica.pisos.iter().find(|(k, _)| *k == nome) {
                // O avaliador pode subir o piso (campo "minimo" do medido), nunca baixar.
                let piso = n
                    .medido
                    .get("minimo")
                    .and_then(|v| v.as_f64())
                    .map_or(*piso, |m| m.max(*piso));
                // Nota NaN/infinita conta como falha.
                if !n.valor.is_finite() || n.valor < piso {
                    falhas.push(a.falha(e, n, piso));
                }
            }
        }
        if let Some(erro) = &e.erro {
            falhas.push(FalhaGate::ExecucaoComErro {
                execucao: e.id.clone(),
                erro: erro.clone(),
            });
        }
        notas.push((e.id.clone(), notas_exec));
    }
    Veredito {
        notas,
        falhas,
        nao_medidos,
    }
}

/// Lê todos os `*.json` de uma pasta como `Execucao`.
pub fn ler_pasta(pasta: &std::path::Path) -> Result<Vec<Execucao>, String> {
    let mut execs = Vec::new();
    let entradas = std::fs::read_dir(pasta)
        .map_err(|e| format!("não deu para ler a pasta {}: {}", pasta.display(), e))?;
    let mut caminhos: Vec<std::path::PathBuf> = Vec::new();
    for entrada in entradas {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let caminho = entrada.path();
        if caminho.extension().and_then(|e| e.to_str()) == Some("json") {
            caminhos.push(caminho);
        }
    }
    caminhos.sort();
    for caminho in caminhos {
        let texto = std::fs::read_to_string(&caminho)
            .map_err(|e| format!("arquivo ilegível {}: {}", caminho.display(), e))?;
        let exec: Execucao = serde_json::from_str(&texto)
            .map_err(|e| format!("arquivo ilegível {}: {}", caminho.display(), e))?;
        execs.push(exec);
    }
    Ok(execs)
}

/// Execução mínima usada nos testes internos.
#[cfg(test)]
pub(crate) fn exec_base() -> Execucao {
    serde_json::from_value(serde_json::json!({
        "id": "t0", "bot": "b", "tenant": "t", "dono": "d",
        "conversa_id": null, "tarefa": "tarefa", "estado": "concluida",
        "motivo_fim": null, "resposta": null, "erro": null,
        "sistema": "", "mensagens": [], "passos": [], "pendentes": [],
        "limites": zylos_agente::Limites::default(), "aprovacao": {},
        "gasto": zylos_agente::Gasto::default(),
        "criada_em": "2026-01-01T00:00:00Z", "atualizada_em": "2026-01-01T00:00:00Z",
        "ultima_assinatura": null, "repeticoes": 0, "rejeicoes_objetivo": 0
    }))
    .expect("execução base de teste")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assinatura_igual_para_argumentos_com_chaves_em_ordem_diferente() {
        let a = serde_json::json!({ "caminho": "/a", "modo": "r" });
        let b = serde_json::json!({ "modo": "r", "caminho": "/a" });
        assert_eq!(assinatura("ler_arquivo", &a), assinatura("ler_arquivo", &b));
    }

    #[test]
    fn nota_linear_cai_ate_zero_em_dois_tetos() {
        assert_eq!(nota_linear(0.25, 0.5), 1.0);
        assert_eq!(nota_linear(0.75, 0.5), 0.5);
        assert_eq!(nota_linear(1.0, 0.5), 0.0);
    }

    #[test]
    fn custo_com_valores_medidos() {
        let e = exec_base();
        let n = Custo {
            teto_usd: 0.5,
            teto_tokens: 200_000,
        }
        .avaliar(&e);
        assert!((n.valor - 1.0).abs() < f64::EPSILON);
    }
}
