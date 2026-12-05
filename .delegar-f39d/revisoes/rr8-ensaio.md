Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Esta é a SEGUNDA revisão de uma tarefa: confira (1) se cada problema da lista abaixo foi de fato corrigido e (2) se as correções criaram problemas novos (bugs, casos de borda, testes frágeis, clippy).
Responda em português: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois a lista numerada de pendências, cada uma com arquivo, trecho e correção curta. Só problemas reais, nada de estilo. No máximo 40 linhas.

=== PROBLEMAS A CORRIGIR ===
1. Em `edicao_de_plano` use as constantes `zylos_ferramentas::PLANO_ESCREVER` e `zylos_ferramentas::PLANO_ATUALIZAR` em vez de "plano.escrever"/"plano.atualizar".
2. Em `falha_do_provedor`, conte as chamadas ao cérebro (AtomicUsize compartilhado com o teste via Arc) e afirme `<= 5`.
(O arquivo atual compila e os 6 testes passam; não mude o resto.)
Correções já feitas antes: fechamentos de bloco que faltavam. Resultado: 6 testes passam.

=== examples/tests/ensaio.rs ===
//! Ensaio noturno: percorre orquestração sem rede nem chave real.
//!
//! Rode com: `cargo test -p zylos-exemplos --test ensaio`
//! O noturno roda isto antes do passo pago.

use std::env;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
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
struct CerebroFalha {
    chamadas: Arc<AtomicUsize>,
}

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
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        Err(ErroProvedor::Rede {
            motivo: "ensaio".into(),
        })
    }
}

#[tokio::test]
async fn falha_do_provedor() {
    sem_chave_real();
    let registro = Registro::com_embutidas();
    let contador = Arc::new(AtomicUsize::new(0));
    let cerebro = CerebroFalha { chamadas: Arc::clone(&contador) };
    let a = Agente::novo(Arc::new(cerebro), registro);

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
    assert!(contador.load(Ordering::SeqCst) <= 5);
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
    });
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
                nome: zylos_ferramentas::PLANO_ESCREVER.into(),
                argumentos: json!({
                    "itens": [
                        {"id": "1", "descricao": "ler"},
                        {"id": "2", "descricao": "escrever"}
                    ]
                }),
            },
            1 => Volta::Ferramenta {
                nome: zylos_ferramentas::PLANO_ATUALIZAR.into(),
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
    });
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
