//! Decisor em modo sombra: registra o que teria decidido, sem aplicar.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::{Caso, Decisor, Distribuicao};

/// Capacidade da fila de observações em espera.
pub const CAPACIDADE: usize = 256;

/// Tempo máximo de espera pela decisão do decisor em sombra.
pub const TEMPO_LIMITE: Duration = Duration::from_secs(60);
/// Quantos casos podem estar com o decisor ao mesmo tempo.
pub const PARALELO: usize = 8;

/// Uma observação de decisão: o caso e a escolha já feita pelas regras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observacao {
    /// O caso observado.
    pub caso: Caso,
    /// A escolha feita pelas regras.
    pub escolha_da_regra: String,
}

/// Registro de uma observação processada em modo sombra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Registro {
    /// O caso observado.
    pub caso: Caso,
    /// A escolha feita pelas regras.
    pub escolha_da_regra: String,
    /// Nome do decisor em sombra.
    pub decisor: String,
    /// Distribuição devolvida pelo decisor, se houver.
    pub sombra: Option<Distribuicao>,
    /// Erro ocorrido, se houver.
    pub erro: Option<String>,
    /// Tempo gasto em milissegundos.
    pub ms: u64,
}

/// Gravador de registros de sombra.
pub trait Gravador: Send + Sync {
    /// Grava um registro.
    fn gravar(&self, r: &Registro);

    /// Anota o desfecho de um caso já gravado.
    fn desfecho(&self, _caso_id: &str, _opcao_certa: &str, _fonte: &str) {}
}

static FILA: OnceLock<mpsc::Sender<Observacao>> = OnceLock::new();
static GRAVADOR: OnceLock<Arc<dyn Gravador>> = OnceLock::new();
static DESCARTES: AtomicU64 = AtomicU64::new(0);

/// A sombra está instalada? Os pontos de decisão perguntam antes de montar o
/// [`Caso`], para não gastar nada quando o decisor está desligado.
pub fn ativa() -> bool {
    FILA.get().is_some()
}

/// Observa uma decisão das regras, sem bloquear e sem devolver erro.
///
/// Se não há fila instalada, não faz nada. Se o caso é inválido,
/// descarta. Se a fila está cheia ou fechada, soma 1 em descartes.
pub fn observar(caso: Caso, escolha_da_regra: &str) {
    let Some(fila) = FILA.get() else {
        return;
    };
    if caso.validar().is_err() {
        return;
    }
    let observacao = Observacao {
        caso,
        escolha_da_regra: escolha_da_regra.to_string(),
    };
    if fila.try_send(observacao).is_err() {
        DESCARTES.fetch_add(1, Ordering::Relaxed);
    }
}

/// Quantidade de observações descartadas.
pub fn descartes() -> u64 {
    DESCARTES.load(Ordering::Relaxed)
}

/// Anota o desfecho de um caso, sem travar quem chamou.
///
/// Sem gravador instalado, não faz nada. Com runtime tokio ativo, grava
/// numa tarefa de bloqueio; sem runtime, grava direto. Um pânico do
/// gravador não sobe para quem chamou.
pub fn anotar(caso_id: &str, opcao_certa: &str, fonte: &str) {
    let Some(gravador) = GRAVADOR.get() else {
        return;
    };
    let (caso_id, opcao_certa, fonte) = (
        caso_id.to_string(),
        opcao_certa.to_string(),
        fonte.to_string(),
    );
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        let gravador = gravador.clone();
        handle.spawn_blocking(move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                gravador.desfecho(&caso_id, &opcao_certa, &fonte)
            }));
        });
    } else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            gravador.desfecho(&caso_id, &opcao_certa, &fonte)
        }));
    }
}

/// Função que tira dado pessoal do estado antes de ele sair da máquina (o daemon passa o
/// anonimizador do zylos-egress).
pub type Mascarar = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// Instala o decisor e o gravador em modo sombra.
///
/// Devolve `false` se não há runtime tokio ativo ou se já havia uma
/// instalação. Em caso de sucesso, dispara uma tarefa que processa
/// as observações em segundo plano.
pub fn instalar(
    decisor: Arc<dyn Decisor>,
    gravador: Arc<dyn Gravador>,
    mascarar: Mascarar,
) -> bool {
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        return false;
    };
    let (tx, mut rx) = mpsc::channel::<Observacao>(CAPACIDADE);
    if FILA.set(tx).is_err() {
        return false;
    }
    let _ = GRAVADOR.set(gravador.clone());
    let nome: Arc<str> = Arc::from(decisor.nome());
    // Cada caso roda na sua própria tarefa, com no máximo PARALELO ao mesmo tempo:
    // um caso lento não trava a fila, e um pânico do decisor só derruba aquele caso.
    let vagas = Arc::new(tokio::sync::Semaphore::new(PARALELO));
    handle.spawn(async move {
        while let Some(observacao) = rx.recv().await {
            let Ok(vaga) = vagas.clone().acquire_owned().await else {
                break;
            };
            let (decisor, gravador, mascarar, nome) = (
                decisor.clone(),
                gravador.clone(),
                mascarar.clone(),
                nome.clone(),
            );
            tokio::spawn(async move {
                let _vaga = vaga;
                processar(observacao, &*decisor, &*gravador, &mascarar, &nome).await;
            });
        }
    });
    true
}

/// Mascara, pergunta ao decisor e grava um caso. Roda numa tarefa própria.
async fn processar(
    mut observacao: Observacao,
    decisor: &dyn Decisor,
    gravador: &dyn Gravador,
    mascarar: &Mascarar,
    nome: &str,
) {
    // O estado é mascarado ANTES de sair para o modelo: dado pessoal não vai à GhostCLI.
    // Se a máscara falhar, o caso não sai da máquina (nada vai sem máscara).
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mascarar(&observacao.caso.estado)
    })) {
        Ok(mascarado) => observacao.caso.estado = mascarado,
        Err(_) => {
            eprintln!("decisor/sombra: a máscara entrou em pânico; caso descartado");
            return;
        }
    }
    let inicio = Instant::now();
    let resultado = tokio::time::timeout(TEMPO_LIMITE, decisor.decidir(&observacao.caso)).await;
    let (sombra, erro) = match resultado {
        Ok(Ok(distribuicao)) => (Some(distribuicao), None),
        Ok(Err(e)) => (None, Some(e.to_string())),
        Err(_) => (None, Some("tempo esgotado".to_string())),
    };
    let registro = Registro {
        caso: observacao.caso,
        escolha_da_regra: observacao.escolha_da_regra,
        decisor: nome.to_string(),
        sombra,
        erro,
        ms: inicio.elapsed().as_millis() as u64,
    };
    // Um gravador que entra em pânico não pode matar a sombra.
    let gravou =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| gravador.gravar(&registro)));
    if gravou.is_err() {
        eprintln!("decisor/sombra: o gravador entrou em pânico; registro perdido");
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;

    use crate::{ErroDecisor, Opcao, Ponto};
    use async_trait::async_trait;

    fn opcao(id: &str) -> Opcao {
        Opcao {
            id: id.to_string(),
            descricao: format!("descrição de {id}"),
        }
    }

    fn caso_valido() -> Caso {
        Caso {
            id: "caso-1".to_string(),
            ponto: Ponto::Roteador,
            estado: "estado curto".to_string(),
            opcoes: vec![opcao("a"), opcao("b")],
        }
    }

    struct DecisorFalso;

    #[async_trait]
    impl Decisor for DecisorFalso {
        fn nome(&self) -> &str {
            "falso"
        }

        async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor> {
            Distribuicao::nova(
                vec![("a".to_string(), 1.0), ("b".to_string(), 0.0)],
                &caso.opcoes,
            )
        }
    }

    struct GravadorMemoria {
        registros: Mutex<Vec<Registro>>,
    }

    impl GravadorMemoria {
        fn novo() -> Self {
            Self {
                registros: Mutex::new(Vec::new()),
            }
        }
    }

    impl Gravador for GravadorMemoria {
        fn gravar(&self, r: &Registro) {
            self.registros.lock().unwrap().push(r.clone());
        }
    }

    #[tokio::test]
    async fn cenarios_de_instalacao() {
        // Sem runtime ativo, instalar devolve false.
        // (Este teste roda dentro de um runtime, então o caso de
        // "sem runtime" é coberto pela chamada fora do runtime
        // abaixo, feita em um thread comum.)
        let sem_runtime = std::thread::spawn(|| {
            let decisor: Arc<dyn Decisor> = Arc::new(DecisorFalso);
            let gravador: Arc<dyn Gravador> = Arc::new(GravadorMemoria::novo());
            instalar(decisor, gravador, Arc::new(|t: &str| t.to_string()))
        })
        .join()
        .unwrap();
        assert!(!sem_runtime);

        // Observar sem instalar não faz nada e não entra em pânico.
        observar(caso_valido(), "a");

        let gravador = Arc::new(GravadorMemoria::novo());
        let decisor: Arc<dyn Decisor> = Arc::new(DecisorFalso);
        let gravador_para_instalar: Arc<dyn Gravador> = gravador.clone();
        assert!(instalar(
            decisor,
            gravador_para_instalar,
            Arc::new(|t: &str| t.to_string())
        ));

        // Segunda instalação devolve false sem trocar nada.
        let decisor2: Arc<dyn Decisor> = Arc::new(DecisorFalso);
        let gravador2: Arc<dyn Gravador> = Arc::new(GravadorMemoria::novo());
        assert!(!instalar(
            decisor2,
            gravador2,
            Arc::new(|t: &str| t.to_string())
        ));

        // Caso inválido é descartado.
        let mut caso_invalido = caso_valido();
        caso_invalido.opcoes = vec![opcao("a")];
        observar(caso_invalido, "a");

        // Caso válido grava um registro com a escolha da regra intacta.
        observar(caso_valido(), "b");

        // Espera o registro chegar.
        let mut tentativas = 0;
        loop {
            {
                let registros = gravador.registros.lock().unwrap();
                if !registros.is_empty() {
                    break;
                }
            }
            tentativas += 1;
            if tentativas > 100 {
                panic!("registro não chegou");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        let registros = gravador.registros.lock().unwrap();
        assert_eq!(registros.len(), 1);
        let registro = &registros[0];
        assert_eq!(registro.escolha_da_regra, "b");
        assert_eq!(registro.decisor, "falso");
        assert!(registro.erro.is_none());
        let sombra = registro.sombra.as_ref().expect("deve ter sombra");
        assert_eq!(sombra.escolha(), "a");
    }
}
