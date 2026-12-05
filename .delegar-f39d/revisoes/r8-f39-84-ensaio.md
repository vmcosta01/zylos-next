Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Revise SÓ esta tarefa, em duas partes:
1. CUMPRE O PEDIDO? Compare item por item com a especificação abaixo. Liste o que falta ou foi feito diferente.
2. QUALIDADE: bugs reais, casos de borda, segurança (testes frágeis, chaves no log), testes frágeis, clippy.
Responda em português, no formato: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois uma lista numerada de problemas, cada um com arquivo, trecho e correção sugerida (código curto). Não reescreva os arquivos inteiros. Sem elogios. No máximo 60 linhas.

=== ESPECIFICAÇÃO DA TAREFA ===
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

=== examples/tests/ensaio.rs ===
//! Ensaio noturno: percorre orquestração sem rede nem chave real.
//!
//! Rode com: `cargo test -p zylos-exemplos --test ensaio`
//! O noturno roda isto antes do passo pago.

use std::env;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

use zylos_agente::duravel::Banco;
use zylos_agente::{Agente, Decisao, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa};
use zylos_pensar::linguas::ErroProvedor;

/// Nomes de variáveis com valor não vazio que pareçam chave real de provedor.
fn chaves_reais(ambiente: &[(String, String)]) -> Vec<String> {
    const PROVEDORES: &[&str] = &[
        "ANTHROPIC",
        "OPENAI",
        "OPENAI_CHATGPT",
        "GHOSTCLI",
        "OPENROUTER",
        "GEMINI",
        "GOOGLE",
        "GROQ",
        "DEEPSEEK",
        "MISTRAL",
        "XAI",
        "ZAI",
    ];
    const VALORES_FALSOS: &[&str] = &["falsa", "x", "teste"];

    let mut nomes = Vec::new();
    for (nome, valor) in ambiente {
        if valor.trim().is_empty() {
            continue;
        }
        if VALORES_FALSOS.contains(&valor.trim().to_lowercase().as_str()) {
            continue;
        }

        if nome == "ZYLOS_BOT" || nome == "ZYLOS_TESTE_GHOSTCLI_KEY" || nome == "ANTHROPIC_API_KEY_GUARDADA" {
            nomes.push(nome.clone());
            continue;
        }

        if nome.ends_with("_API_KEY") {
            nomes.push(nome.clone());
            continue;
        }

        if nome.ends_with("_KEY") {
            for prov in PROVEDORES {
                if nome.starts_with(prov) {
                    nomes.push(nome.clone());
                    break;
                }
            }
        }
    }
    nomes.sort();
    nomes
}

/// Guarda: dá panic com a lista de nomes se houver chave real no ambiente.
fn sem_chave_real() {
    let vars: Vec<(String, String)> = env::vars().collect();
    let nomes = chaves_reais(&vars);
    if !nomes.is_empty() {
        panic!(
            "ensaio se recusa a rodar com chave real: {}",
            nomes.join(", ")
        );
    }
}

#[test]
fn recusa_com_chave_real() {
    let sintetic = vec![
        ("ANTHROPIC_API_KEY".to_string(), "sk-real".to_string()),
        ("OPENAI_KEY".to_string(), "sk-test".to_string()),
        ("ZYLOS_BOT".to_string(), "gpt-4".to_string()),
        ("GEMINI_KEY".to_string(), "falsa".to_string()),
        ("GROQ_KEY".to_string(), "x".to_string()),
        ("DEEPSEEK_KEY".to_string(), "teste".to_string()),
        ("MINHA_VAR".to_string(), "valor".to_string()),
    ];
    let nomes = chaves_reais(&sintetic);
    assert_eq!(
        nomes,
        vec!["ANTHROPIC_API_KEY", "OPENAI_KEY", "ZYLOS_BOT"]
    );
}

/// Cérebro que sempre falha com erro de rede.
struct CerebroFalha;

#[async_trait]
impl zylos_agente::Cerebro for CerebroFalha {
    fn provedor(&self) -> &str {
        "falha"
    }
    fn modelo(&self) -> &str {
        "falha"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Err(ErroProvedor::Rede {
            motivo: "ensaio".into(),
        })
    }
}

#[tokio::test]
async fn falha_do_provedor() {
    sem_chave_real();
    let registro = Registro::com_embutidas();
    let a = Agente::novo(Arc::new(CerebroFalha), registro);

    let e = a
        .executar(
            PedidoExecucao {
                bot: "falha".into(),
                sistema: "Teste de falha.".into(),
                tarefa: "Execute algo.".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert!(e.erro.is_some());
    assert!(e.erro.as_ref().unwrap().contains("ensaio"));
}

#[tokio::test]
async fn checkpoint_e_retomada() {
    sem_chave_real();
    let pasta = TempDir::new().unwrap();
    let caminho = pasta.path().join("execucoes.db");

    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "matematica.calcular".into(),
            argumentos: json!({"expressao": "2 ^ 10"}),
        },
        Some(r) => Volta::Texto(format!("São {r}.")),
    let id = {
        let banco = Banco::abrir(&caminho).unwrap();
        let a = agente(roteiro.clone(), Registro::com_embutidas());
        let e = a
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

        assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
        banco.salvar(&e).unwrap();
        e.id
    };

    let banco = Banco::abrir(&caminho).unwrap();
    let mut e = banco
        .carregar(10)
        .unwrap()
        .into_iter()
        .map(|g| g.execucao)
        .find(|e| e.id == id)
        .expect("execução no banco");

    let a = agente(roteiro, Registro::com_embutidas());
    a.retomar(
        &mut e,
        Decisao {
            aprovar: true,
            motivo: None,
            quem: Some("ensaio".into()),
            resposta: None,
        },
        CancellationToken::new(),
    )
    .await
    .unwrap();

    banco.salvar(&e).unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(e.resposta.as_ref().unwrap().contains("1024"));
}

#[tokio::test]
async fn edicao_de_plano() {
    sem_chave_real();
    let roteiro = CerebroRoteiro::novo(|msgs| {
        let resultados = zylos_exemplos::resultados(msgs);
        match resultados {
            0 => Volta::Ferramenta {
                nome: "plano.escrever".into(),
                argumentos: json!({
                    "itens": [
                        {"id": "1", "descricao": "ler"},
                        {"id": "2", "descricao": "escrever"}
                    ]
            },
            1 => Volta::Ferramenta {
                nome: "plano.atualizar".into(),
                argumentos: json!({"id": "1", "estado": "feito"}),
            },
            _ => Volta::Texto("Plano executado.".into()),
        }
    });

    let a = agente(roteiro, Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "plano".into(),
                sistema: "Use o plano.".into(),
                tarefa: "Execute o plano.".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(e.plano.len(), 2);
    assert_eq!(e.plano[0].id, "1");
    assert_eq!(e.plano[0].estado, "feito");
    assert_eq!(e.plano[1].id, "2");
}

#[tokio::test]
async fn espera_estruturada() {
    sem_chave_real();
    let pasta = TempDir::new().unwrap();
    let raiz = pasta.path();

    let quadro = zylos_agente::coordenacao::QuadroCoordenacao::novo();
    quadro.entrar("a", "bot-a", raiz);
    quadro.entrar("b", "bot-b", raiz);

    // Espera curta sem mensagem
    let tem = quadro.esperar("b", Duration::from_millis(50)).await;
    assert!(!tem);

    // Tarefa envia mensagem depois de 20ms
    let q = quadro.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(20)).await;
        q.enviar("a", Some("b"), "mensagem de teste", None).unwrap();
    // Espera mais longa recebe a mensagem
    let tem = quadro.esperar("b", Duration::from_secs(2)).await;
    assert!(tem);

    let avisos = quadro.drenar("b");
    assert_eq!(avisos.len(), 1);
}

#[tokio::test]
async fn bloqueio_em_trabalho_pousado() {
    sem_chave_real();
    let pasta = TempDir::new().unwrap();
    let arquivo = pasta.path().join("teste.txt");
    let conteudo = b"conteudo inicial";
    std::fs::write(&arquivo, conteudo).unwrap();

    let quadro = zylos_agente::coordenacao::QuadroCoordenacao::novo();
    quadro.entrar("a", "bot-a", pasta.path());
    quadro.entrar("b", "bot-b", pasta.path());

    // Ambos leem o mesmo conteúdo
    quadro.registrar_leitura("a", &arquivo, conteudo);
    quadro.registrar_leitura("b", &arquivo, conteudo);

    // "a" grava com sucesso
    let novo_a = b"modificado por a";
    std::fs::write(&arquivo, novo_a).unwrap();
    let resultado = quadro.conferir_escrita("a", &arquivo, "teste.txt", Some(conteudo));
    assert!(resultado.is_ok());
    quadro.registrar_escrita("a", &arquivo, "teste.txt", novo_a);

    // "b" tenta gravar sem reler: deve falhar
    let resultado = quadro.conferir_escrita("b", &arquivo, "teste.txt", Some(novo_a));
    assert!(resultado.is_err());
    assert!(resultado.unwrap_err().contains("mudou"));

    // "b" relê e agora pode gravar
    quadro.registrar_leitura("b", &arquivo, novo_a);
    let novo_b = b"modificado por b";
    let resultado = quadro.conferir_escrita("b", &arquivo, "teste.txt", Some(novo_a));
    assert!(resultado.is_ok());
    std::fs::write(&arquivo, novo_b).unwrap();
    quadro.registrar_escrita("b", &arquivo, "teste.txt", novo_b);
}
=== diff do noturno.yml ===
diff --git a/.github/workflows/noturno.yml b/.github/workflows/noturno.yml
index d53a05c..39f053b 100644
--- a/.github/workflows/noturno.yml
+++ b/.github/workflows/noturno.yml
@@ -182,6 +182,19 @@ jobs:
       - name: Rust do PC
         if: steps.pronto.outputs.rodar == 'sim'
         run: cargo --version && rustc --version
+      # F39.84: ensaio sem rede e sem chave antes da rodada paga. O cérebro falso percorre
+      # falha do provedor, checkpoint e retomada, edição de plano, espera estruturada e
+      # bloqueio em trabalho pousado; o teste se recusa a rodar se achar chave real no
+      # ambiente. Se cair, a noite paga não começa (erro de orquestração, não de modelo).
+      - name: Ensaio sem rede (F39.84)
+        if: steps.pronto.outputs.rodar == 'sim'
+        env:
+          CHAVE: ""
+        run: |
+          ws="$RUNNER_WORKSPACE"
+          command -v cygpath >/dev/null && ws="$(cygpath -m "$RUNNER_WORKSPACE")"
+          export CARGO_TARGET_DIR="$ws/target-noturno"
+          cargo test -q -p zylos-exemplos --test ensaio || cargo test -q -j 1 -p zylos-exemplos --test ensaio
       - name: Bot de teste
         if: steps.pronto.outputs.rodar == 'sim'
         run: |
