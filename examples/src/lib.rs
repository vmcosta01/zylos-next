//! Peças comuns dos exemplos.
//!
//! Os exemplos rodam sem chave de API: por padrão usam um **cérebro de roteiro**, que
//! responde como um modelo responderia (pede uma ferramenta, depois responde com o
//! resultado). Assim cada exemplo roda no CI e mostra o fluxo inteiro.
//!
//! Para usar um modelo de verdade, defina `ZYLOS_BOT=<nome>` com um bot configurado em
//! `~/.zylos/bots/<nome>/bot.toml` (e a chave no `.env` do Hermes): [`cerebro`] passa a
//! devolver o provedor real desse bot.

#![forbid(unsafe_code)]

pub mod tarefas_celular;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::Value;
use zylos_agente::{Cerebro, CerebroProvedor};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Uma resposta do roteiro.
pub enum Volta {
    /// O modelo responde com texto e termina.
    Texto(String),
    /// O modelo pede uma ferramenta.
    Ferramenta { nome: String, argumentos: Value },
}

/// Monta a próxima volta a partir das mensagens até aqui.
pub type Roteiro = dyn Fn(&[Mensagem]) -> Volta + Send + Sync;

/// Cérebro que segue um roteiro, sem rede.
pub struct CerebroRoteiro {
    roteiro: Box<Roteiro>,
    voltas: Mutex<u32>,
}

impl CerebroRoteiro {
    pub fn novo(roteiro: impl Fn(&[Mensagem]) -> Volta + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(CerebroRoteiro {
            roteiro: Box::new(roteiro),
            voltas: Mutex::new(0),
        })
    }

    /// Quantas vezes o laço chamou o modelo.
    pub fn voltas(&self) -> u32 {
        *self.voltas.lock().unwrap()
    }
}

#[async_trait]
impl Cerebro for CerebroRoteiro {
    fn provedor(&self) -> &str {
        "roteiro"
    }
    fn modelo(&self) -> &str {
        "roteiro"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let n = {
            let mut v = self.voltas.lock().unwrap();
            *v += 1;
            *v
        };
        Ok(match (self.roteiro)(mensagens) {
            Volta::Texto(t) => RespostaConversa {
                partes: vec![Parte::texto(t)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            },
            Volta::Ferramenta { nome, argumentos } => RespostaConversa {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: format!("chamada-{n}"),
                    nome,
                    argumentos,
                }],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            },
        })
    }
}

/// Texto do último resultado de ferramenta, se houver, sem a parte do recibo (F35.1).
pub fn ultimo_resultado(mensagens: &[Mensagem]) -> Option<String> {
    mensagens.iter().rev().find_map(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => Some(
            partes
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } if !texto.starts_with("recibo zylos: ") => {
                        Some(texto.as_str())
                    }
                    _ => None,
                })
                .collect::<String>()
                .trim_end()
                .to_string(),
        ),
        _ => None,
    })
}

/// Quantos resultados de ferramenta já voltaram.
pub fn resultados(mensagens: &[Mensagem]) -> usize {
    mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }))
        .count()
}

/// O cérebro do exemplo: o provedor real do bot `ZYLOS_BOT`, se definido, senão o roteiro.
pub fn cerebro(roteiro: Arc<CerebroRoteiro>) -> Arc<dyn Cerebro> {
    cerebro_com_saida(roteiro, None)
}

/// Como [`cerebro`], pedindo até `max_tokens` de saída por volta (`None` = padrão do provedor).
pub fn cerebro_com_saida(
    roteiro: Arc<CerebroRoteiro>,
    max_tokens: Option<u32>,
) -> Arc<dyn Cerebro> {
    match std::env::var("ZYLOS_BOT") {
        Ok(nome) if !nome.trim().is_empty() => {
            let cfg = zylos_pensar::Config::do_ambiente();
            let bot = zylos_pensar::preparar(&cfg, &|n| std::env::var(n).ok(), nome.trim())
                .unwrap_or_else(|e| panic!("não preparou o bot {nome}: {e}"));
            println!(
                "(usando o modelo real {}/{})",
                bot.provedor.nome, bot.modelo
            );
            let c = CerebroProvedor::novo(
                zylos_pensar::cliente_provedor().expect("cliente HTTP do provedor"),
                &bot,
            );
            match max_tokens {
                Some(n) => c.com_max_tokens(n).em_arc(),
                None => c.em_arc(),
            }
        }
        _ => roteiro,
    }
}

/// `true` quando o exemplo roda com um modelo real (as checagens exatas não valem).
pub fn modelo_real() -> bool {
    std::env::var("ZYLOS_BOT").is_ok_and(|n| !n.trim().is_empty())
}

/// Preço pessimista, em USD por milhão de tokens, para o teto de custo com modelo real.
/// `ZYLOS_TESTE_PRECO_ENTRADA` e `ZYLOS_TESTE_PRECO_SAIDA` trocam os padrões (15 e 75):
/// sem saber o preço do modelo, o teto vale como se ele fosse caro.
struct PrecoPessimista {
    entrada: f64,
    saida: f64,
}

impl zylos_agente::Precificador for PrecoPessimista {
    fn custo_usd(
        &self,
        _: &str,
        _: &str,
        uso: &zylos_pensar::conversa::UsoConversa,
    ) -> Option<f64> {
        Some((uso.entrada as f64 * self.entrada + uso.saida as f64 * self.saida) / 1_000_000.0)
    }
}

fn numero(nome: &str, padrao: f64) -> f64 {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

/// O agente do exemplo: com o roteiro, ou com o modelo real e um preço pessimista para o teto.
pub fn agente(
    roteiro: Arc<CerebroRoteiro>,
    registro: zylos_ferramentas::Registro,
) -> zylos_agente::Agente {
    agente_com(cerebro(roteiro), registro)
}

/// O agente do exemplo com um cérebro já montado (por exemplo, embrulhado num gravador).
pub fn agente_com(
    cerebro: Arc<dyn Cerebro>,
    registro: zylos_ferramentas::Registro,
) -> zylos_agente::Agente {
    let a = zylos_agente::Agente::novo(cerebro, registro);
    if modelo_real() {
        a.com_precificador(Arc::new(PrecoPessimista {
            entrada: numero("ZYLOS_TESTE_PRECO_ENTRADA", 15.0),
            saida: numero("ZYLOS_TESTE_PRECO_SAIDA", 75.0),
        }))
    } else {
        a
    }
}

/// Limites do exemplo. Com modelo real: no máximo 8 voltas, 120 s e
/// `ZYLOS_TETO_CUSTO_USD` (padrão 0,10) por execução.
pub fn limites() -> zylos_agente::Limites {
    let mut l = zylos_agente::Limites::default();
    if modelo_real() {
        l.max_passos = 8;
        // `ZYLOS_TESTE_MAX_SEGUNDOS` alonga o teto quando o provedor está lento.
        l.max_segundos = numero("ZYLOS_TESTE_MAX_SEGUNDOS", 120.0) as u64;
        l.max_custo_usd = Some(numero("ZYLOS_TETO_CUSTO_USD", 0.10));
    }
    l
}

/// F39.8: com `ZYLOS_NOTURNO_EXECUCOES=<pasta>`, grava a execução em JSON para o portão do
/// noturno (`zylos-portao <pasta>`) dar o motivo com nome quando a qualidade cair. Sem a
/// variável, não faz nada. Erro de gravação só avisa: o exemplo não falha por isso.
pub fn gravar_para_portao(e: &zylos_agente::Execucao) {
    let Some(pasta) = std::env::var_os("ZYLOS_NOTURNO_EXECUCOES") else {
        return;
    };
    let pasta = std::path::PathBuf::from(pasta);
    let nome: String =
        e.id.chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
    let nome = if nome.is_empty() {
        "sem-id".to_string()
    } else {
        nome
    };
    let r = std::fs::create_dir_all(&pasta).and_then(|()| {
        let json = serde_json::to_vec_pretty(e).map_err(std::io::Error::other)?;
        // Ids que viram o mesmo nome não se sobrescrevem: o portão vê todas as execuções.
        let mut destino = pasta.join(format!("{nome}.json"));
        let mut n = 2;
        while destino.exists() {
            destino = pasta.join(format!("{nome}-{n}.json"));
            n += 1;
        }
        std::fs::write(destino, json)
    });
    if let Err(err) = r {
        eprintln!("aviso: não gravei a execução para o portão do noturno: {err}");
    }
}
