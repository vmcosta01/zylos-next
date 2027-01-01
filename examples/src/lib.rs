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
use tokio_util::sync::CancellationToken;
use zylos_agente::{
    Agente, Cerebro, CerebroProvedor, Decisao, ErroAgente, EstadoExecucao, Execucao,
};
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

/// USD por milhão de tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Preco {
    entrada: f64,
    cache_lido: f64,
    saida: f64,
}

/// Sem saber o preço do modelo, o teto vale como se ele fosse caro.
const PESSIMISTA: Preco = Preco {
    entrada: 15.0,
    cache_lido: 1.5,
    saida: 75.0,
};

/// O preço de tabela dos modelos do noturno (31/12/2026, páginas da Anthropic e da OpenAI), pelo
/// nome com ponto ou com hífen. Cobrar todos a 15 e 75 parava no teto execuções que custaram um
/// quarto disso (defeito 335).
fn preco_de(modelo: &str) -> Preco {
    let nome = modelo.rsplit('/').next().unwrap_or(modelo);
    let nome = nome.split('[').next().unwrap_or(nome).replace('.', "-");
    let (entrada, cache_lido, saida) = match nome.as_str() {
        "claude-opus-5-5" | "claude-opus-5-6" => (4.0, 0.2, 20.0),
        "claude-sonnet-5-5" | "claude-sonnet-5-6" => (2.0, 0.1, 10.0),
        "claude-fable-5-2" => (8.0, 0.2, 40.0),
        "gpt-6-astra" => (10.0, 1.0, 50.0),
        _ => return PESSIMISTA,
    };
    Preco {
        entrada,
        cache_lido,
        saida,
    }
}

/// Preço para o teto de custo com modelo real: o de tabela, ou o pessimista para modelo que a
/// tabela não conhece. `ZYLOS_TESTE_PRECO_ENTRADA` e `ZYLOS_TESTE_PRECO_SAIDA` trocam os dois.
struct PrecoDeTabela;

impl zylos_agente::Precificador for PrecoDeTabela {
    fn custo_usd(
        &self,
        _: &str,
        modelo: &str,
        uso: &zylos_pensar::conversa::UsoConversa,
    ) -> Option<f64> {
        let p = preco_de(modelo);
        let entrada = numero("ZYLOS_TESTE_PRECO_ENTRADA", p.entrada);
        let saida = numero("ZYLOS_TESTE_PRECO_SAIDA", p.saida);
        // Escrever no cache custa 25% a mais que a entrada comum.
        let total = uso.entrada as f64 * entrada
            + uso.cache_escrito as f64 * entrada * 1.25
            + uso.cache_lido as f64 * p.cache_lido
            + uso.saida as f64 * saida;
        Some(total / 1_000_000.0)
    }
}

fn numero(nome: &str, padrao: f64) -> f64 {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

/// O agente do exemplo: com o roteiro, ou com o modelo real e o preço dele para o teto.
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
        a.com_precificador(Arc::new(PrecoDeTabela))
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

/// Quantas vezes [`aprovar_ate_o_fim`] diz sim com um modelo de verdade.
const APROVACOES: usize = 3;

/// A pessoa aprova o que a execução parada pede e ela continua. O modelo de verdade pode pedir a
/// ferramenta de novo (conferir a conta, por exemplo), e cada pedido precisa de um sim: mostra
/// cada um e para no terceiro sim. O roteiro pede uma vez só, então ali um sim tem de bastar.
pub async fn aprovar_ate_o_fim(
    agente: &Agente,
    e: &mut Execucao,
    quem: &str,
) -> Result<(), ErroAgente> {
    let vezes = if modelo_real() { APROVACOES } else { 1 };
    for _ in 0..vezes {
        for c in &e.pendentes {
            println!("pedido de aprovação: {} {}", c.nome, c.argumentos);
        }
        let sim = Decisao {
            aprovar: true,
            motivo: Some("conferido".into()),
            quem: Some(quem.into()),
            resposta: None,
            valor_usd: None,
            pedido: None,
            automatica: false,
        };
        agente.retomar(e, sim, CancellationToken::new()).await?;
        if e.estado != EstadoExecucao::AguardandoAprovacao {
            break;
        }
    }
    Ok(())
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

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_agente::Precificador;
    use zylos_pensar::conversa::UsoConversa;

    #[test]
    fn preco_e_o_do_modelo_e_o_desconhecido_vale_caro() {
        assert_eq!(preco_de("claude-fable-5.2"), preco_de("claude-fable-5-2"));
        assert_eq!(
            preco_de("anthropic/claude-opus-5-6[1m]"),
            preco_de("claude-opus-5-6")
        );
        assert_eq!(preco_de("modelo-novo"), PESSIMISTA);

        // Uma rodada do `21_busca_entre_saidas` que parou no teto de 0,60 como se fosse cara.
        let uso = UsoConversa {
            entrada: 48_000,
            saida: 900,
            cache_lido: 6_000,
            ..Default::default()
        };
        let custo = |m: &str| PrecoDeTabela.custo_usd("p", m, &uso).unwrap();
        assert!(custo("modelo-novo") > 0.60);
        assert!((custo("claude-opus-5-6") - 0.2112).abs() < 1e-9);
        assert!(custo("gpt-6-astra") < 0.60);
    }
}
