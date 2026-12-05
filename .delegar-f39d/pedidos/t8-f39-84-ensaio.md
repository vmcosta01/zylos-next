Você é um engenheiro Rust sênior escrevendo código para o zylos-next (workspace Rust, edição 2021, rust-version 1.82). Regras obrigatórias:
- Só Rust. Identificadores, comentários e mensagens em português do Brasil (sem acento em identificadores). Comentários curtos, só onde o porquê não é óbvio.
- Sem `unsafe`, sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` ou `Result<_, String>` simples.
- Use só as dependências que a crate zylos-exemplos já tem (zylos-agente, zylos-ferramentas, zylos-pensar, serde_json, tokio, tokio-util, tempfile, async-trait).
- Determinístico e sem rede: testes não podem depender de internet, relógio real (injete o tempo) nem de chave de API.
- Nada de dados pessoais, nomes de pessoas reais, caminhos de máquina, e-mails ou chaves no código ou nos testes (o repositório é público).
- O código tem de compilar sem avisos do clippy (`clippy::all`).
- Responda SÓ com os arquivos completos, cada um assim:
### ARQUIVO: caminho/relativo/ao/repo.rs
```rust
...conteúdo completo...
```
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~450 linhas no total.

TAREFA:
Item F39.84 (inspirado no ordewell): menos noites pagas perdidas. Antes da rodada noturna paga (modelo real), um ENSAIO sem internet e sem chave percorre os caminhos de orquestração com um cérebro falso roteirizado e pega erro de driver/orquestração, não de modelo.

Escreva `examples/tests/ensaio.rs` (teste de integração da crate `zylos-exemplos`, que já tem o `src/lib.rs` abaixo). Conteúdo:
1. `fn chaves_reais(ambiente: &[(String, String)]) -> Vec<String>`: nomes de variáveis com valor não vazio que pareçam chave real de provedor: termina em `_API_KEY`, `_KEY` de provedores conhecidos (ANTHROPIC, OPENAI, OPENAI_CHATGPT, GHOSTCLI, OPENROUTER, GEMINI, GOOGLE, GROQ, DEEPSEEK, MISTRAL, XAI, ZAI), `ZYLOS_TESTE_GHOSTCLI_KEY`, `ANTHROPIC_API_KEY_GUARDADA`, e `ZYLOS_BOT` não vazio (indicaria modelo real). Valores de mentira aceitos: "falsa", "x", "teste" (não contam). Teste `#[test] fn recusa_com_chave_real()` usa um ambiente sintético. E um guarda `fn sem_chave_real()` chamado no começo de CADA cenário: lê `std::env::vars()` e dá panic com a lista de NOMES (nunca os valores) se houver chave real — o ensaio se recusa a rodar.
2. Cinco cenários `#[tokio::test]`, todos com o cérebro falso (nada de rede):
   a. `falha_do_provedor`: um `Cerebro` próprio do teste cujo `pensar` devolve `Err(ErroProvedor::Rede{motivo:"ensaio".into()})` sempre; a execução termina em `EstadoExecucao::Falhou` com `erro` preenchido, sem pânico, e o número de chamadas ao cérebro é finito (≤ 5).
   b. `checkpoint_e_retomada`: como o exemplo 05 abaixo: para em AguardandoAprovacao, salva no `Banco` (arquivo em tempdir), larga o agente, reabre o banco, carrega, `retomar` com aprovação e termina Concluida com "1024" na resposta.
   c. `edicao_de_plano`: roteiro chama `zylos_ferramentas::PLANO_ESCREVER` com itens [{"id":"1","descricao":"ler"},{"id":"2","descricao":"escrever"}], depois `zylos_ferramentas::PLANO_ATUALIZAR` marcando o "1" como "feito" (argumentos: {"id":"1","estado":"feito"} — se o formato do atualizar for outro, confira pelo texto do resultado da ferramenta), depois responde texto; a execução termina Concluida e `e.plano` tem 2 itens com o "1" em "feito".
   d. `espera_estruturada`: com `QuadroCoordenacao::novo()`, dois agentes "a" e "b" `entrar` na mesma raiz (tempdir); `esperar("b", 50ms)` sem mensagem devolve false; uma tarefa tokio chama `enviar` de "a" para "b" depois de 20 ms e `esperar("b", 2s)` devolve true; `drenar("b")` traz 1 aviso. Assinaturas do quadro abaixo; se `enviar` pedir outros argumentos, adapte lendo a assinatura.
   e. `bloqueio_em_trabalho_pousado`: "a" e "b" leem o mesmo arquivo (registrar_leitura com o mesmo conteúdo); "a" grava (conferir_escrita Ok, registrar_escrita); "b" tenta gravar sem reler: `conferir_escrita` devolve Err (gravação desfaria trabalho pousado de "a"); depois de "b" registrar a nova leitura, Ok.
3. Um teste `ensaio_completo_resume` que não roda nada novo, só documenta no topo do arquivo (comentário //!) como rodar: `cargo test -p zylos-exemplos --test ensaio` e que o noturno roda isso antes do passo pago.
Limites do agente: use `zylos_exemplos::limites()` (sem modelo real, padrão).

=== examples/src/lib.rs (já existe) ===
//! Peças comuns dos exemplos.
//!
//! Os exemplos rodam sem chave de API: por padrão usam um **cérebro de roteiro**, que
//! responde como um modelo responderia (pede uma ferramenta, depois responde com o
//! resultado). Assim cada exemplo roda no CI e mostra o fluxo inteiro.
//!
//! Para usar um modelo de verdade, defina `ZYLOS_BOT=<nome>` com um bot configurado em
//! `~/.zylos/bots/<nome>/bot.toml` (e a chave no `.env` do Hermes): [`cerebro`] passa a
//! devolver o provedor real desse bot.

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

/// Texto do último resultado de ferramenta, se houver.
pub fn ultimo_resultado(mensagens: &[Mensagem]) -> Option<String> {
    mensagens.iter().rev().find_map(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => Some(
            partes
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.as_str()),
                    _ => None,
                })
                .collect::<String>(),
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
    match std::env::var("ZYLOS_BOT") {
        Ok(nome) if !nome.trim().is_empty() => {
            let cfg = zylos_pensar::Config::do_ambiente();
            let bot = zylos_pensar::preparar(&cfg, &|n| std::env::var(n).ok(), nome.trim())
                .unwrap_or_else(|e| panic!("não preparou o bot {nome}: {e}"));
            println!(
                "(usando o modelo real {}/{})",
                bot.provedor.nome, bot.modelo
            );
            Arc::new(CerebroProvedor::novo(reqwest::Client::new(), &bot))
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
    let a = zylos_agente::Agente::novo(cerebro(roteiro), registro);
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
        l.max_segundos = 120;
        l.max_custo_usd = Some(numero("ZYLOS_TETO_CUSTO_USD", 0.10));
    }
    l
}

=== examples/05_retomar_execucao.rs (já existe) ===
//! 05 — Execução durável: grava no SQLite, o programa "cai" e outro processo continua.
//!
//! `cargo run -p zylos-exemplos --example 05_retomar_execucao`

use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::duravel::Banco;
use zylos_agente::{Agente, Decisao, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;

fn montar() -> Agente {
    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: json!({"expressao": "2 ^ 10"}),
        },
        Some(r) => Volta::Texto(format!("São {r}.")),
    });
    agente(roteiro, Registro::com_embutidas())
}

#[tokio::main]
async fn main() {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join("execucoes.db");

    // Primeiro "processo": roda até parar esperando aprovação e grava.
    let id = {
        let banco = Banco::abrir(&caminho).unwrap();
        let e = montar()
            .executar(
                PedidoExecucao {
                    bot: "duravel".into(),
                    sistema: "Faça contas.".into(),
                    tarefa: "Quanto é 2 elevado a 10?".into(),
                    historico: vec![],
                    limites: limites(),
                    aprovacao: SecaoAprovacao {
                        sempre: vec!["matematica.calcular".into()],
                        nunca: vec![],
                        ..Default::default()
                    },
                    conversa_id: None,
                },
                CancellationToken::new(),
            )
            .await;
        assert_eq!(
            e.estado,
            EstadoExecucao::AguardandoAprovacao,
            "erro: {:?}",
            e.erro
        );
        banco.salvar(&e).unwrap();
        println!(
            "gravada {} em {:?}; o processo termina aqui",
            e.id, e.estado
        );
        e.id
        // agente e banco somem aqui, como numa queda
    };

    // Segundo "processo": abre o mesmo banco, acha a execução e continua.
    let banco = Banco::abrir(&caminho).unwrap();
    let mut e = banco
        .carregar(10)
        .unwrap()
        .into_iter()
        .map(|g| g.execucao)
        .find(|e| e.id == id)
        .expect("a execução está no banco");
    println!("recarregada {} em {:?}", e.id, e.estado);
    montar()
        .retomar(
            &mut e,
            Decisao {
                aprovar: true,
                motivo: None,
                quem: Some("bruno".into()),
                resposta: None,
            },
            CancellationToken::new(),
        )
        .await
        .unwrap();
    banco.salvar(&e).unwrap();
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("1024"));
    }
}

=== crates/zylos-agente/src/plano.rs ===
//! `plano.escrever` e `plano.atualizar`: a lista de passos da execução (fase F6).

use serde_json::Value;

use crate::ItemPlano;

/// O plano em texto, como volta ao modelo.
pub fn texto(plano: &[ItemPlano]) -> String {
    let mut s = String::from("Plano:\n");
    for i in plano {
        let marca = match i.estado.as_str() {
            "feito" => "[x]",
            "fazendo" => "[>]",
            "cancelado" => "[-]",
            _ => "[ ]",
        };
        s.push_str(&format!("{marca} {} {}\n", i.id, i.descricao));
    }
    s
}

/// Aplica a chamada ao plano e devolve o plano em texto.
pub fn aplicar(plano: &mut Vec<ItemPlano>, nome: &str, a: &Value) -> Result<String, String> {
    if nome == zylos_ferramentas::PLANO_ESCREVER {
        let itens = a["itens"].as_array().ok_or("faltou itens")?;
        let mut novo = Vec::with_capacity(itens.len());
        for (n, it) in itens.iter().enumerate() {
            let id = it["id"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| (n + 1).to_string());
            if novo.iter().any(|x: &ItemPlano| x.id == id) {
                return Err(format!("id repetido no plano: {id}"));
            }
            novo.push(ItemPlano {
                id,
                descricao: it["descricao"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                estado: it["estado"].as_str().unwrap_or("pendente").to_string(),
            });
        }
        *plano = novo;
    } else {
        let id = a["id"].as_str().unwrap_or_default();
        let Some(it) = plano.iter_mut().find(|i| i.id == id) else {
            let ids: Vec<&str> = plano.iter().map(|i| i.id.as_str()).collect();
            return Err(if ids.is_empty() {
                "ainda não há plano; use plano.escrever primeiro".into()
            } else {
                format!("o plano não tem o item {id} (tem: {})", ids.join(", "))
            });
        };
        if let Some(e) = a["estado"].as_str() {
            it.estado = e.to_string();
        }
        if let Some(d) = a["descricao"].as_str() {
            it.descricao = d.trim().to_string();
        }
    }
    Ok(texto(plano))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn escreve_e_atualiza() {
        let mut p = Vec::new();
        assert!(aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "1", "estado": "feito"})
        )
        .is_err());
        let t = aplicar(
            &mut p,
            "plano.escrever",
            &json!({"itens": [{"descricao": "pesquisar"}, {"id": "b", "descricao": "escrever", "estado": "fazendo"}]}),
        )
        .unwrap();
        assert!(t.contains("[ ] 1 pesquisar"));
        assert!(t.contains("[>] b escrever"));
        aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "1", "estado": "feito"}),
        )
        .unwrap();
        assert_eq!(p[0].estado, "feito");
        let e = aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "z", "estado": "feito"}),
        )
        .unwrap_err();
        assert!(e.contains("1, b"));
        assert!(aplicar(
            &mut p,
            "plano.escrever",
            &json!({"itens": [{"id": "a", "descricao": "x"}, {"id": "a", "descricao": "y"}]})
        )
        .is_err());
    }
}

=== trechos de crates/zylos-agente/src/coordenacao.rs (assinaturas) ===
pub const GRAVAM: [&str; 3] = [
    "arquivos.escrever",
    "arquivos.editar",
    "arquivos.editar_varios",
];
/// Ferramenta de arquivo que lê.
pub const LE: &str = "arquivos.ler";
pub const LISTAR: &str = "agentes.listar";
pub const MENSAGEM: &str = "agentes.mensagem";

/// Maior arquivo guardado para fazer diff; acima disso o aviso diz só que mudou.
const MAX_GUARDADO: usize = 256 * 1024;
/// Maior diff entregue num aviso.
const MAX_DIFF: usize = 4_000;
/// Avisos guardados por agente; os mais antigos saem.
const MAX_CAIXA: usize = 50;

/// Briefing para passar trabalho a outro agente (DeskcommCRM: contexto, motivo e checkpoint).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Briefing {
    /// O que já se sabe: arquivos, decisões, estado.
    #[serde(default)]
    pub contexto: String,
    /// Por que está passando (o que falta, o que bloqueou).
    #[serde(default)]
    pub motivo: String,
    /// Onde retomar: commit, passo, teste que falha.
    #[serde(default)]
    pub checkpoint: String,
}

/// O que chega na caixa de um agente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    /// Outro agente gravou um arquivo que este conhecia.
    ArquivoMudou {
        autor: String,
        autor_bot: String,
        caminho: String,
        /// Diff da versão que este agente conhece para a atual.
        diff: String,
        /// Quantas gravações do autor este aviso junta.
        edicoes: u32,
    },
    /// Mensagem de outro agente.
    Mensagem {
        de: String,
        de_bot: String,
        para_todos: bool,
        texto: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        briefing: Option<Briefing>,
    },
}

impl Aviso {
    /// O texto que o modelo lê.
    pub fn texto(&self) -> String {
        match self {
            Aviso::ArquivoMudou {
                autor,
                autor_bot,
                caminho,
                diff,
                edicoes,
            } => {
                let vezes = if *edicoes > 1 {
                    format!(" ({edicoes} gravações)")
                } else {
                    String::new()
                };
                format!(
                    "[coordenação] O agente {autor} ({autor_bot}) mudou {caminho}{vezes} depois \
pub struct QuadroCoordenacao {
    estado: Mutex<Estado>,
    sinos: Mutex<HashMap<String, Arc<Notify>>>,
    /// Uma trava por arquivo: conferir, gravar e registrar acontecem sem outro agente no meio.
    travas: Mutex<HashMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>,
}

impl QuadroCoordenacao {
    pub fn novo() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn com<R>(&self, f: impl FnOnce(&mut Estado) -> R) -> R {
        let mut g = self.estado.lock().unwrap_or_else(|p| p.into_inner());
        f(&mut g)
    }

    fn sino(&self, agente: &str) -> Arc<Notify> {
        let mut s = self.sinos.lock().unwrap_or_else(|p| p.into_inner());
        s.entry(agente.to_string()).or_default().clone()
    }

    /// Trava estes arquivos (em ordem, para não haver impasse) até as guardas caírem.
    pub async fn trancar(
        &self,
        mut arquivos: Vec<PathBuf>,
    ) -> Vec<tokio::sync::OwnedMutexGuard<()>> {
        arquivos.sort();
        arquivos.dedup();
        let travas: Vec<_> = {
            let mut t = self.travas.lock().unwrap_or_else(|p| p.into_inner());
            arquivos
                .into_iter()
                .map(|a| t.entry(a).or_default().clone())
                .collect()
        };
        let mut guardas = Vec::with_capacity(travas.len());
        for t in travas {
            guardas.push(t.lock_owned().await);
        }
        guardas
    }

    /// O agente passa a trabalhar em `raiz` (canônica). Chamar de novo é inofensivo.
    pub fn entrar(&self, agente: &str, bot: &str, raiz: &Path) {
        self.com(|e| {
            e.membros.insert(
                agente.to_string(),
                Membro {
                    bot: bot.to_string(),
                    raiz: raiz.to_path_buf(),
                },
            );
        });
    }

    /// O agente terminou: esquece o que ele conhecia e a caixa dele.
    pub fn sair(&self, agente: &str) {
        self.com(|e| {
            e.membros.remove(agente);
            e.caixas.remove(agente);
            // `ultimo_autor` fica: o aviso de versão velha ainda diz quem mudou.
            for a in e.arquivos.values_mut() {
                a.conhecem.remove(agente);
            }
            e.arquivos.retain(|_, a| !a.conhecem.is_empty());
        });
        if let Ok(mut s) = self.sinos.lock() {
            s.remove(agente);
        }
    }

    /// Quem está em `raiz`: (agente, bot), em ordem.
    pub fn membros(&self, raiz: &Path) -> Vec<(String, String)> {
        let mut v: Vec<_> = self.com(|e| {
            e.membros
                .iter()
                .filter(|(_, m)| m.raiz == raiz)
                .map(|(id, m)| (id.clone(), m.bot.clone()))
                .collect()
        });
        v.sort();
        v
    }

    /// `agente` leu `arquivo` (caminho absoluto) com este conteúdo.
    pub fn registrar_leitura(&self, agente: &str, arquivo: &Path, conteudo: &[u8]) {
        let v = Versao::de(conteudo);
        self.com(|e| {
            e.arquivos
                .entry(arquivo.to_path_buf())
                .or_default()
                .conhecem
                .insert(agente.to_string(), v);
        });
    }

    /// Antes de `agente` gravar `arquivo`: `Err` com o motivo se a gravação desfaria trabalho
    /// de outro agente que ele não viu. `no_disco` é o conteúdo atual (`None` se não existe).
    pub fn conferir_escrita(
        &self,
        agente: &str,
        arquivo: &Path,
        rel: &str,
        no_disco: Option<&[u8]>,
    ) -> Result<(), String> {
        self.com(|e| {
            let Some(a) = e.arquivos.get(arquivo) else {
                return Ok(());
            };
            let atual: Option<[u8; 32]> = no_disco.map(|c| Sha256::digest(c).into());
            match (a.conhecem.get(agente), atual) {
                (Some(v), Some(h)) if v.hash != h => {
                    let quem = a
                        .ultimo_autor
                        .as_deref()
                        .filter(|q| *q != agente)
                        .map(|q| format!(" pelo agente {q}"))
                        .unwrap_or_default();
                    Err(format!(
                        "{rel} mudou{quem} desde que você o leu. Leia de novo (arquivos.ler) e \
                         refaça a edição sobre a versão atual."
                    ))
                }
                (None, Some(_)) => match a.ultimo_autor.as_deref() {
                    Some(q) if q != agente && e.membros.contains_key(q) => Err(format!(
                        "{rel} foi gravado pelo agente {q} e você ainda não o leu. Leia antes \
                         de gravar para não desfazer o trabalho dele."
                    )),
                    _ => Ok(()),
                },
                _ => Ok(()),
            }
        })
    }

    /// `agente` gravou `arquivo`: guarda a versão nova e avisa quem conhecia outra.
    /// Devolve quantos agentes foram avisados.
    pub fn registrar_escrita(
        &self,
        agente: &str,
        arquivo: &Path,
        rel: &str,
        depois: &[u8],
    ) -> usize {
        let nova = Versao::de(depois);
        let avisados = self.com(|e| {
            let autor_bot = e
                .membros
                .get(agente)
                .map(|m| m.bot.clone())
                .unwrap_or_default();
            let a = e.arquivos.entry(arquivo.to_path_buf()).or_default();
            a.ultimo_autor = Some(agente.to_string());
            a.conhecem.insert(agente.to_string(), nova.clone());
            let alvos: Vec<(String, Versao)> = a
                .conhecem
                .iter()
                .filter(|(q, v)| q.as_str() != agente && v.hash != nova.hash)
                .map(|(q, v)| (q.clone(), v.clone()))
                .collect();
            let mut avisados = Vec::new();
            for (q, conhecida) in alvos {
                let diff = match (&conhecida.texto, &nova.texto) {
                    (Some(a), Some(b)) => diff_linhas(a, b, MAX_DIFF),
                    _ => "(arquivo grande ou binário: sem diff)".to_string(),
                };
                let caixa = e.caixas.entry(q.clone()).or_default();
                // Junta com um aviso ainda não lido do mesmo autor no mesmo arquivo.
                let existente = caixa.iter_mut().find(|x| {
                    matches!(x, Aviso::ArquivoMudou { autor, caminho, .. }
                        if autor == agente && caminho == rel)
                });
                match existente {
                    Some(Aviso::ArquivoMudou {
                        diff: d, edicoes, ..
                    }) => {
                        *d = diff;
                        *edicoes += 1;
                    }
                    _ => {
                        caixa.push(Aviso::ArquivoMudou {
                            autor: agente.to_string(),
                            autor_bot: autor_bot.clone(),
                            caminho: rel.to_string(),
                            diff,
                            edicoes: 1,
                        });
                        if caixa.len() > MAX_CAIXA {
                            caixa.remove(0);
                        }
                    }
                }
                avisados.push(q);
            }
            avisados
        });
        for q in &avisados {
            self.sino(q).notify_one();
        }
        avisados.len()
    }

    /// Manda uma mensagem de `de` para `para` (ou para todos da mesma pasta se `None`).
    /// Devolve quantos receberam.
    pub fn enviar(
        &self,
        de: &str,
        para: Option<&str>,
        texto: &str,
        briefing: Option<Briefing>,
    ) -> Result<usize, String> {
        let alvos = self.com(|e| {
            let eu =
                e.membros.get(de).cloned().ok_or_else(|| {
                    "esta execução não trabalha numa pasta compartilhada".to_string()
                })?;
            let alvos: Vec<String> = match para {
                Some(p) => {
                    let m = e.membros.get(p).ok_or_else(|| {
                        format!("agente {p} não está ativo (veja agentes.listar)")
                    })?;
                    if m.raiz != eu.raiz {
                        return Err(format!("agente {p} trabalha em outra pasta"));
                    }
                    if p == de {
                        return Err("não dá para mandar mensagem para si mesmo".into());
                    }
                    vec![p.to_string()]
                }
                None => e
                    .membros
                    .iter()
                    .filter(|(id, m)| id.as_str() != de && m.raiz == eu.raiz)
                    .map(|(id, _)| id.clone())
                    .collect(),
            };
            for q in &alvos {
                let caixa = e.caixas.entry(q.clone()).or_default();
                caixa.push(Aviso::Mensagem {
                    de: de.to_string(),
                    de_bot: eu.bot.clone(),
                    para_todos: para.is_none(),
                    texto: texto.to_string(),
                    briefing: briefing.clone(),
                });
                if caixa.len() > MAX_CAIXA {
                    caixa.remove(0);
                }
            }
            Ok(alvos)
        })?;
        for q in &alvos {
            self.sino(q).notify_one();
        }
        Ok(alvos.len())
    }

    /// Tira tudo da caixa do agente.
    pub fn drenar(&self, agente: &str) -> Vec<Aviso> {
        self.com(|e| e.caixas.remove(agente).unwrap_or_default())
    }

    /// Quantos avisos esperam o agente.
    pub fn pendentes(&self, agente: &str) -> usize {
        self.com(|e| e.caixas.get(agente).map_or(0, Vec::len))
    }

    /// Espera chegar algo na caixa (ou `limite`). `true` se há algo.
    pub async fn esperar(&self, agente: &str, limite: Duration) -> bool {
        if self.pendentes(agente) > 0 {
            return true;
        }
        let sino = self.sino(agente);
        let _ = tokio::time::timeout(limite, sino.notified()).await;
        self.pendentes(agente) > 0
    }
}


=== ErroProvedor (zylos_pensar::linguas) ===
/// Falha ao falar com o provedor. Nenhuma variante carrega a chave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroProvedor {
    TempoEsgotado { segundos: u64 },
    Recusou { status: u16, trecho: String },
    Rede { motivo: String },
    RespostaEstranha { motivo: String },
}
