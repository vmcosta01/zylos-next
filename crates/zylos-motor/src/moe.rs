//! Camada Mixture-of-Experts (MoE) do motor, com pesos quantizados em Q4_K (tarefa 7b).
//!
//! O roteador e o portão compartilhado ficam em f32 (são pequenos); os
//! especialistas são matrizes `MatrizQ4k` e são avaliados com a mesma
//! matemática do gabarito `zylos_gabarito::especialistas::CamadaMoe`.
use crate::acelerador::EspecialistasNaPlaca;
use crate::blocos::MatrizBlocos;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

use crate::feixe;
use crate::linear::Linear;
use crate::paralelo;
use crate::passada::{ErroPassada, MatrizQ4k};

/// Linhas do roteador que uma linha de execução calcula por vez.
const LINHAS_DO_ROTEADOR: usize = 4 * feixe::FEIXE;

/// Quantos especialistas que faltam são pedidos ao disco de cada vez.
const ADIANTAR_POR_VEZ: usize = 8;

/// Quem faz as contas de especialistas de um bloco de leitura fora da CPU (a placa, ou um
/// falso nos testes). `None`: a CPU faz.
type NaPlacaDoBloco<'f> =
    dyn Fn(&[crate::acelerador::ContaDoBloco<'_>], &[&[f32]]) -> Option<Vec<Vec<Vec<f32>>>> + 'f;

/// Corte de especialistas (arXiv 2609.04575): `(k1, k2)` empacotados; 0 = desligado.
static CORTE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Liga, para o processo inteiro, o corte sem treino de especialistas ativos:
/// cada camada usa só os `k1` de maior peso (em vez dos `k` do modelo) e
/// divide os pesos pela soma dos `k2` maiores. No Qwen3.6-35B-A3B, `(4, 16)`
/// custou 0,35 ponto no MMLU e 0,60 no GSM8K. Muda as respostas: vem
/// desligado e só deve ser ligado depois de medido no nosso Qwen4. `None` desliga.
pub fn cortar_especialistas_em(corte: Option<(usize, usize)>) {
    let v = corte.map_or(0, |(k1, k2)| {
        ((k1 as u64) << 32) | (k2 as u64 & 0xFFFF_FFFF)
    });
    CORTE.store(v, std::sync::atomic::Ordering::Relaxed);
}

/// O corte ligado agora, se houver.
pub fn cortar_especialistas() -> Option<(usize, usize)> {
    let v = CORTE.load(std::sync::atomic::Ordering::Relaxed);
    let (k1, k2) = ((v >> 32) as usize, (v & 0xFFFF_FFFF) as usize);
    (k1 > 0).then_some((k1, k2))
}

/// Menos especialistas quando o roteador está seguro (68.7, ideia do MoBiLE,
/// arXiv 2510.12357): `(k_min, massa)` empacotados; 0 = desligado.
static CONFIANCA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Liga, para o processo inteiro, a escolha de quantos especialistas usar
/// palavra a palavra: dos `k` do modelo, usa só os primeiros que somam
/// `massa` (de 0 a 1) do peso dos `k`, e nunca menos de `k_min`. Os pesos
/// continuam divididos pela soma dos `k`. Como a pré-busca usa a mesma
/// escolha, ela também pede menos ao disco quando o roteador está seguro.
/// Muda as respostas: vem desligado. O [`cortar_especialistas_em`], se
/// ligado, vale no lugar deste. `None` desliga.
pub fn especialistas_por_confianca_em(opcao: Option<(usize, f32)>) {
    let v = opcao
        .filter(|&(k_min, massa)| k_min > 0 && massa > 0.0 && massa <= 1.0)
        .map_or(0, |(k_min, massa)| {
            ((k_min.min(u32::MAX as usize) as u64) << 32) | u64::from(massa.to_bits())
        });
    CONFIANCA.store(v, std::sync::atomic::Ordering::Relaxed);
}

/// A escolha por confiança ligada agora, se houver.
pub fn especialistas_por_confianca() -> Option<(usize, f32)> {
    let v = CONFIANCA.load(std::sync::atomic::Ordering::Relaxed);
    let k_min = (v >> 32) as usize;
    (k_min > 0).then(|| (k_min, f32::from_bits((v & 0xFFFF_FFFF) as u32)))
}

/// Quantos dos primeiros (em ordem de peso) usar: o menor número, entre
/// `k_min` e `k`, cujos pesos somam ao menos `massa` da soma dos `k`.
fn quantos_pela_confianca(probs_ordenadas: &[f32], k: usize, k_min: usize, massa: f32) -> usize {
    let k = k.min(probs_ordenadas.len());
    let alvo = massa * probs_ordenadas[..k].iter().sum::<f32>();
    let mut soma = 0.0f32;
    for (i, &p) in probs_ordenadas[..k].iter().enumerate() {
        soma += p;
        if i + 1 >= k_min && soma >= alvo {
            return i + 1;
        }
    }
    k
}

/// Pré-busca desligada (para medir quanto ela ganha, 68.6).
static SEM_PREBUSCA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Leitura na placa desligada (para medir quanto ela ganha).
static LEITURA_NA_PLACA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Contas de especialistas de blocos feitas na placa, e o total de contas de blocos.
static BLOCO_NA_PLACA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BLOCO_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Liga ou desliga, para o processo inteiro, a leitura de blocos na placa.
pub fn leitura_na_placa_em(ligada: bool) {
    LEITURA_NA_PLACA.store(ligada, std::sync::atomic::Ordering::Relaxed);
}

/// `(na placa, total)`: contas de especialistas de blocos feitas na placa e o total.
pub fn especialistas_do_bloco_na_placa() -> (u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (BLOCO_NA_PLACA.load(Relaxed), BLOCO_TOTAL.load(Relaxed))
}

/// Quantas palavras um bloco precisa para valer a pena subir para a placa.
const PALAVRAS_PARA_A_PLACA: usize = 32;

/// Liga ou desliga, para o processo inteiro, a pré-busca dos especialistas
/// da camada seguinte. Não muda resultado, só o tempo; vem ligada.
pub fn prebusca_em(ligada: bool) {
    SEM_PREBUSCA.store(!ligada, std::sync::atomic::Ordering::Relaxed);
}

/// Palavras e especialistas roteados usados desde o último zerar (só nas
/// contas de verdade, não na pré-busca), para medir a média por palavra.
static PALAVRAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static USADOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Palpites da pré-busca (68.6) conferidos e quantos deles foram escolhidos.
static PREVISTOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PREVISTOS_CERTOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Escolhas feitas com a placa à disposição, e quantas delas a placa fez.
static POSSIVEIS: AtomicU64 = AtomicU64::new(0);
static DA_PLACA: AtomicU64 = AtomicU64::new(0);

/// `(possíveis, feitos)`: das escolhas que podiam ir para a placa, quantas moravam nela.
pub fn acerto_da_placa() -> (u64, u64) {
    (POSSIVEIS.load(Relaxed), DA_PLACA.load(Relaxed))
}

/// `(palavras, especialistas)` usados nas contas desde o último
/// [`zerar_contagem_de_especialistas`], somando todas as camadas.
pub fn contagem_de_especialistas() -> (u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (PALAVRAS.load(Relaxed), USADOS.load(Relaxed))
}

/// `(previstos, certos)` da pré-busca: dos especialistas que ela adivinhou
/// para a camada seguinte, quantos o roteador escolheu de fato.
pub fn acerto_da_prebusca() -> (u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (PREVISTOS.load(Relaxed), PREVISTOS_CERTOS.load(Relaxed))
}

/// Zera [`contagem_de_especialistas`] e [`acerto_da_prebusca`].
pub fn zerar_contagem_de_especialistas() {
    use std::sync::atomic::Ordering::Relaxed;
    for c in [&PALAVRAS, &USADOS, &PREVISTOS, &PREVISTOS_CERTOS] {
        c.store(0, Relaxed);
    }
}

/// Especialista SwiGLU; as matrizes podem estar em Q4_K ou no bloco em
/// que vieram do GGUF (por exemplo IQ4_XS na porta e Q4_K no baixo).
///
/// `porta` e `cima` têm forma `interno × dim`; `baixo` tem forma
/// `dim × interno`.
#[derive(Clone, Debug)]
pub struct EspecialistaQ4k {
    porta: Linear,
    cima: Linear,
    baixo: Linear,
}

impl EspecialistaQ4k {
    /// As três matrizes em blocos, se porta, cima e baixo forem `Linear::Blocos`.
    pub(crate) fn matrizes(&self) -> Option<[&MatrizBlocos; 3]> {
        let porta = match &self.porta {
            Linear::Blocos(m) => m,
            _ => return None,
        };
        let cima = match &self.cima {
            Linear::Blocos(m) => m,
            _ => return None,
        };
        let baixo = match &self.baixo {
            Linear::Blocos(m) => m,
            _ => return None,
        };
        Some([porta, cima, baixo])
    }
    /// Cria um especialista a partir das três matrizes quantizadas.
    ///
    /// Confere que `porta` e `cima` têm as mesmas linhas (`interno`) e
    /// colunas (`dim`), e que `baixo` tem `dim` linhas e `interno`
    /// colunas; caso contrário, devolve `ErroPassada::Tamanho`.
    pub fn novo(porta: MatrizQ4k, cima: MatrizQ4k, baixo: MatrizQ4k) -> Result<Self, ErroPassada> {
        Self::de_lineares(Linear::Q4k(porta), Linear::Q4k(cima), Linear::Q4k(baixo))
    }

    /// Cria um especialista a partir de três projeções de qualquer formato,
    /// com as mesmas conferências de forma de [`Self::novo`].
    pub fn de_lineares(porta: Linear, cima: Linear, baixo: Linear) -> Result<Self, ErroPassada> {
        let interno = porta.linhas();
        let dim = porta.colunas();
        if cima.linhas() != interno || cima.colunas() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: interno * dim,
                recebido: cima.linhas() * cima.colunas(),
            });
        }
        if baixo.linhas() != dim || baixo.colunas() != interno {
            return Err(ErroPassada::Tamanho {
                esperado: dim * interno,
                recebido: baixo.linhas() * baixo.colunas(),
            });
        }
        Ok(Self { porta, cima, baixo })
    }

    /// Confere que o especialista entra e sai com `dim`.
    pub fn conferir_dim(&self, dim: usize) -> Result<(), ErroPassada> {
        if self.porta.colunas() != dim || self.baixo.linhas() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: self.porta.colunas(),
            });
        }
        Ok(())
    }

    /// Avalia o especialista em `x` (de tamanho `dim`).
    ///
    /// Calcula `baixo   (silu(porta x) ⊙ (cima x))`, onde
    /// `silu(v) = v / (1 + e^-v)`.
    pub fn aplicar(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        let dim = self.porta.colunas();
        if x.len() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: x.len(),
            });
        }
        let porta = self.porta.matvec(x)?;
        let cima = self.cima.matvec(x)?;
        if porta.len() != cima.len() {
            return Err(ErroPassada::Tamanho {
                esperado: porta.len(),
                recebido: cima.len(),
            });
        }
        let mut ativacao = Vec::with_capacity(porta.len());
        for (p, c) in porta.iter().zip(cima.iter()) {
            let silu = p / (1.0 + (-p).exp());
            ativacao.push(silu * c);
        }
        self.baixo.matvec(&ativacao)
    }

    /// Avalia o especialista em vários `xs`, lendo cada matriz uma vez só.
    ///
    /// Cada resultado é idêntico, bit a bit, ao de [`Self::aplicar`] com o mesmo `x`.
    pub fn aplicar_lote(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada> {
        let portas = self.porta.matmat(xs)?;
        let cimas = self.cima.matmat(xs)?;
        let ativacoes = ativar(&portas, &cimas)?;
        let refs: Vec<&[f32]> = ativacoes.iter().map(Vec::as_slice).collect();
        self.baixo.matmat(&refs)
    }
}

/// `silu(porta) ⊙ cima`, uma saída por palavra.
fn ativar(portas: &[Vec<f32>], cimas: &[Vec<f32>]) -> Result<Vec<Vec<f32>>, ErroPassada> {
    let uma = |(porta, cima): (&Vec<f32>, &Vec<f32>)| {
        if porta.len() != cima.len() {
            return Err(ErroPassada::Tamanho {
                esperado: porta.len(),
                recebido: cima.len(),
            });
        }
        let silu = |p: f32| p / (1.0 + (-p).exp());
        Ok(porta.iter().zip(cima).map(|(&p, &c)| silu(p) * c).collect())
    };
    portas.iter().zip(cimas).map(uma).collect()
}

/// De onde vêm os especialistas roteados de uma camada: da memória ou do
/// disco, lidos só quando escolhidos (os ~19 GB do Qwen4 real não cabem na RAM).
pub trait FonteEspecialistas: Send + Sync + std::fmt::Debug {
    /// Número de especialistas da camada.
    fn quantos(&self) -> usize;
    /// Especialista `i`, já pronto para `aplicar`; erro se `i` não existe
    /// ou se a leitura falhar.
    fn especialista(&self, i: usize) -> Result<Arc<EspecialistaQ4k>, ErroPassada>;
    /// Aviso de que os especialistas `indices` devem ser pedidos em breve: a
    /// fonte pode lê-los antes, sem bloquear quem chama. O padrão não faz
    /// nada (especialistas já na memória).
    fn adiantar(&self, _indices: &[usize]) {}
    /// Lê já, e espera terminar, os especialistas `indices`, sem contá-los
    /// como pedidos (aquecimento ao abrir o modelo). O padrão não faz nada.
    fn aquecer(&self, _indices: &[usize]) {}
    /// Se o especialista `i` já pode ser entregue sem ler nada. O padrão diz
    /// que sim (especialistas na memória).
    fn pronto(&self, _i: usize) -> bool {
        true
    }
    /// Conta um pedido de cada especialista de `indices` sem lê-lo (os que
    /// a placa calculou), para o perfil dos mais usados. O padrão não faz
    /// nada.
    fn contar_usos(&self, _indices: &[usize]) {}
}

/// Trocas por camada em cada [`CamadaMoeQ4k::revezar`].
const TROCAS: usize = 4;

/// Quantas vezes mais usado tem de ser quem entra, para a troca pagar a cópia.
const FOLGA_DA_TROCA: f32 = 1.25;

/// Um contador zerado por especialista.
fn zerados(n: usize) -> Vec<AtomicU32> {
    (0..n).map(|_| AtomicU32::new(0)).collect()
}

/// Saída do compartilhado e parciais dos escolhidos (`None` nos da placa).
type ParteDaCpu = (Vec<f32>, Vec<Option<Vec<f32>>>);

/// Especialistas todos na memória.
#[derive(Debug)]
pub struct NaMemoria(Vec<Arc<EspecialistaQ4k>>);

impl FonteEspecialistas for NaMemoria {
    fn quantos(&self) -> usize {
        self.0.len()
    }

    fn especialista(&self, i: usize) -> Result<Arc<EspecialistaQ4k>, ErroPassada> {
        self.0.get(i).cloned().ok_or(ErroPassada::Tamanho {
            esperado: self.0.len(),
            recebido: i,
        })
    }
}

/// Camada MoE do motor: roteador e portão em f32, especialistas de uma
/// [`FonteEspecialistas`] (memória ou disco).
pub struct CamadaMoeQ4k {
    roteador: Vec<f32>,
    especialistas: Arc<dyn FonteEspecialistas>,
    k: usize,
    compartilhado: EspecialistaQ4k,
    portao: Vec<f32>,
    dim: usize,
    na_placa: Arc<std::sync::RwLock<Option<Arc<dyn EspecialistasNaPlaca>>>>,
    /// Quantas palavras escolheram cada especialista desde o último [`Self::revezar`].
    recentes: Vec<AtomicU32>,
    /// Último palpite da pré-busca para esta camada, conferido na conta.
    palpite: std::sync::Mutex<Vec<usize>>,
}

impl std::fmt::Debug for CamadaMoeQ4k {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CamadaMoeQ4k")
            .field("roteador", &self.roteador.len())
            .field("k", &self.k)
            .field("dim", &self.dim)
            .field("na_placa", &self.na_placa.read().map(|p| p.is_some()))
            .finish()
    }
}

impl Clone for CamadaMoeQ4k {
    fn clone(&self) -> Self {
        Self {
            roteador: self.roteador.clone(),
            especialistas: Arc::clone(&self.especialistas),
            k: self.k,
            compartilhado: self.compartilhado.clone(),
            portao: self.portao.clone(),
            dim: self.dim,
            na_placa: Arc::clone(&self.na_placa),
            recentes: zerados(self.recentes.len()),
            palpite: std::sync::Mutex::default(),
        }
    }
}

impl CamadaMoeQ4k {
    /// Cria a camada conferindo todos os tamanhos.
    ///
    /// `roteador` deve ter `especialistas.len() × dim` elementos e `portao`
    /// deve ter `dim` elementos; `k` deve ser maior que zero e não maior
    /// que o número de especialistas; todo especialista (e o compartilhado)
    /// tem de entrar e sair com `dim`.
    pub fn nova(
        roteador: Vec<f32>,
        especialistas: Vec<EspecialistaQ4k>,
        k: usize,
        compartilhado: EspecialistaQ4k,
        portao: Vec<f32>,
        dim: usize,
    ) -> Result<Self, ErroPassada> {
        if especialistas.is_empty() || dim == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        if k == 0 || k > especialistas.len() {
            return Err(ErroPassada::Tamanho {
                esperado: especialistas.len(),
                recebido: k,
            });
        }
        let esperado = especialistas.len() * dim;
        if roteador.len() != esperado {
            return Err(ErroPassada::Tamanho {
                esperado,
                recebido: roteador.len(),
            });
        }
        if portao.len() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: portao.len(),
            });
        }
        // Todo especialista entra e sai com `dim`.
        for e in &especialistas {
            e.conferir_dim(dim)?;
        }
        let fonte = NaMemoria(especialistas.into_iter().map(Arc::new).collect());
        Self::com_fonte(roteador, Arc::new(fonte), k, compartilhado, portao, dim)
    }

    /// Cria a camada com especialistas de uma fonte qualquer (por exemplo,
    /// lidos do disco sob demanda). Confere os mesmos tamanhos de [`Self::nova`];
    /// cada especialista da fonte tem de entrar e sair com `dim` (a fonte do
    /// disco confere isso ao ler).
    pub fn com_fonte(
        roteador: Vec<f32>,
        especialistas: Arc<dyn FonteEspecialistas>,
        k: usize,
        compartilhado: EspecialistaQ4k,
        portao: Vec<f32>,
        dim: usize,
    ) -> Result<Self, ErroPassada> {
        let n = especialistas.quantos();
        if n == 0 || dim == 0 {
            return Err(ErroPassada::Tamanho {
                esperado: 1,
                recebido: 0,
            });
        }
        if k == 0 || k > n {
            return Err(ErroPassada::Tamanho {
                esperado: n,
                recebido: k,
            });
        }
        let esperado = n.saturating_mul(dim);
        if roteador.len() != esperado {
            return Err(ErroPassada::Tamanho {
                esperado,
                recebido: roteador.len(),
            });
        }
        if portao.len() != dim {
            return Err(ErroPassada::Tamanho {
                esperado: dim,
                recebido: portao.len(),
            });
        }
        compartilhado.conferir_dim(dim)?;
        Ok(Self {
            roteador,
            especialistas,
            k,
            compartilhado,
            portao,
            dim,
            na_placa: Arc::default(),
            recentes: zerados(n),
            palpite: std::sync::Mutex::default(),
        })
    }

    /// Escolhe os `k` especialistas com maior probabilidade do softmax.
    ///
    /// Devolve os pares `(índice, peso)` na ordem de `p` decrescente,
    /// com empates resolvidos pelo menor índice. Os pesos são
    /// `p_i / max(soma dos p escolhidos, 2^-14)`. `x` de tamanho diferente de `dim`
    /// dá erro.
    pub fn escolher(&self, x: &[f32]) -> Result<Vec<(usize, f32)>, ErroPassada> {
        self.escolher_com(x, 1)
    }

    /// [`Self::escolher`] com até `tarefas` linhas de execução e o mesmo resultado, bit a bit.
    fn escolher_com(&self, x: &[f32], tarefas: usize) -> Result<Vec<(usize, f32)>, ErroPassada> {
        if x.len() != self.dim {
            return Err(ErroPassada::Tamanho {
                esperado: self.dim,
                recebido: x.len(),
            });
        }
        let n = self.especialistas.quantos();
        let logits = paralelo::por_indice(n.div_ceil(LINHAS_DO_ROTEADOR), tarefas, |parte| {
            let inicio = parte * LINHAS_DO_ROTEADOR;
            let linhas = &self.roteador[inicio * self.dim..];
            let mut logits = vec![0.0f32; LINHAS_DO_ROTEADOR.min(n - inicio)];
            feixe::produtos(x, |i| &linhas[i * self.dim..], &mut logits);
            Ok(logits)
        })?
        .concat();
        let maximo = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut probs: Vec<f32> = logits.iter().map(|l| (l - maximo).exp()).collect();
        let soma = probs.iter().sum::<f32>();
        for p in &mut probs {
            *p /= soma;
        }
        let corte = cortar_especialistas().filter(|&(k1, _)| k1 < self.k);
        let (mut k, k_soma) = match corte {
            Some((k1, k2)) => (k1, k2.max(k1).min(n)),
            None => (self.k, self.k),
        };
        // Basta ordenar os primeiros: ninguém olha o resto.
        let mut ordem: Vec<usize> = (0..n).collect();
        let antes = |&a: &usize, &b: &usize| probs[b].total_cmp(&probs[a]).then(a.cmp(&b));
        if k_soma < n {
            ordem.select_nth_unstable_by(k_soma, antes);
        }
        ordem[..k_soma].sort_unstable_by(antes);
        if let (None, Some((k_min, massa))) = (corte, especialistas_por_confianca()) {
            let ordenadas: Vec<f32> = ordem[..k_soma].iter().map(|&i| probs[i]).collect();
            k = quantos_pela_confianca(&ordenadas, k_soma, k_min, massa);
        }
        let escolhidos = &ordem[..k];
        let soma_escolhidos: f32 = ordem[..k_soma].iter().map(|&i| probs[i]).sum();
        let denominador = soma_escolhidos.max(2f32.powi(-14));
        Ok(escolhidos
            .iter()
            .map(|&i| (i, probs[i] / denominador))
            .collect())
    }

    /// Lê já para o cache os especialistas `indices` desta camada (por
    /// exemplo, os mais usados de um perfil salvo). Não muda resultado.
    pub fn aquecer(&self, indices: &[usize]) {
        self.especialistas.aquecer(indices);
    }

    /// Adivinha os especialistas desta camada a partir de `x` (o estado da
    /// camada anterior, como o RouterLookahead do Tundra) e pede à fonte que
    /// os leia antes. Não muda nenhum resultado: só o que já está no cache.
    pub fn adiantar(&self, x: &[f32], tarefas: usize) -> Result<(), ErroPassada> {
        if SEM_PREBUSCA.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(());
        }
        let escolhidos = self.escolher_com(x, tarefas)?;
        *self
            .palpite
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) =
            escolhidos.iter().map(|&(i, _)| i).collect();
        let placa = self.placa();
        let na_placa = |i: usize| placa.as_ref().is_some_and(|p| p.tem(i));
        let indices: Vec<usize> = escolhidos
            .iter()
            .map(|&(i, _)| i)
            .filter(|&i| !na_placa(i))
            .collect();
        self.especialistas.adiantar(&indices);
        Ok(())
    }

    /// Avalia a camada em `x` (de tamanho `dim`).
    ///
    /// Soma as saídas dos especialistas escolhidos ponderadas pelos
    /// pesos de `escolher`, mais a saída do especialista compartilhado
    /// ponderada por `sigmoid(portao   x)`.
    pub fn aplicar(&self, x: &[f32]) -> Result<Vec<f32>, ErroPassada> {
        if x.len() != self.dim {
            return Err(ErroPassada::Tamanho {
                esperado: self.dim,
                recebido: x.len(),
            });
        }
        let escolhidos = self.escolher(x)?;
        self.contar_escolha(&escolhidos);
        // Os escolhidos que moram na placa vão para ela numa thread, enquanto
        // a CPU faz o compartilhado e os outros. Se a placa falhar, a CPU
        // refaz os dela na ordem de `escolher` (a resposta nunca cai). Sem
        // placa, o resultado é idêntico, bit a bit, ao de calcular em ordem.
        let placa = self.placa();
        let da_placa: Vec<(usize, f32)> = match &placa {
            Some(p) => escolhidos
                .iter()
                .copied()
                .filter(|&(i, _)| p.tem(i))
                .collect(),
            None => Vec::new(),
        };
        if placa.is_some() {
            POSSIVEIS.fetch_add(escolhidos.len() as u64, Relaxed);
            DA_PLACA.fetch_add(da_placa.len() as u64, Relaxed);
        }
        if !da_placa.is_empty() {
            let dela: Vec<usize> = da_placa.iter().map(|&(i, _)| i).collect();
            self.especialistas.contar_usos(&dela);
        }
        let (compartilhado, parciais, soma_placa) = match &placa {
            Some(p) if !da_placa.is_empty() => {
                let tarefa = {
                    let (p, x, dela) = (Arc::clone(p), x.to_vec(), da_placa.clone());
                    crate::acelerador::na_linha_da_placa(move || {
                        crate::acelerador::contar_se(
                            |r: &Option<Vec<f32>>| u64::from(r.is_some()),
                            || p.aplicar(&x, &dela).ok(),
                        )
                    })
                };
                let (c, parc) = self.parte_da_cpu(x, &escolhidos, |i| p.tem(i))?;
                // Sem resposta da placa, a CPU refaz os dela.
                (c, parc, tarefa.recv().ok().flatten())
            }
            _ => {
                let (c, parc) = self.parte_da_cpu(x, &escolhidos, |_| false)?;
                (c, parc, None)
            }
        };
        let mut saida = vec![0.0f32; self.dim];
        for (parcial, &(indice, peso)) in parciais.iter().zip(escolhidos.iter()) {
            let refeito;
            let parcial = match (parcial, &soma_placa) {
                (Some(v), _) => v,
                // Na placa, e ela respondeu: entra na soma dela, logo abaixo.
                (None, Some(_)) => continue,
                (None, None) => {
                    refeito = self.especialistas.especialista(indice)?.aplicar(x)?;
                    &refeito
                }
            };
            for (s, &v) in saida.iter_mut().zip(parcial.iter()) {
                *s += peso * v;
            }
        }
        if let Some(soma) = &soma_placa {
            for (s, &v) in saida.iter_mut().zip(soma.iter()) {
                *s += v;
            }
        }
        let mut logit = 0.0f32;
        for (&p, &v) in self.portao.iter().zip(x.iter()) {
            logit += p * v;
        }
        let peso = 1.0 / (1.0 + (-logit).exp());
        for (s, &v) in saida.iter_mut().zip(compartilhado.iter()) {
            *s += peso * v;
        }
        Ok(saida)
    }

    /// Compartilhado e os escolhidos fora da placa (`na_placa(i)` falso), na
    /// ordem de `escolhidos`; os da placa ficam `None`. Os que faltam vão
    /// para a leitura adiantada; enquanto ela corre, calcula o compartilhado
    /// e os que já estão prontos, depois os outros.
    fn parte_da_cpu(
        &self,
        x: &[f32],
        escolhidos: &[(usize, f32)],
        na_placa: impl Fn(usize) -> bool,
    ) -> Result<ParteDaCpu, ErroPassada> {
        let faltam: Vec<usize> = escolhidos
            .iter()
            .map(|&(i, _)| i)
            .filter(|&i| !na_placa(i) && !self.especialistas.pronto(i))
            .collect();
        if !faltam.is_empty() {
            self.especialistas.adiantar(&faltam);
        }
        let compartilhado = self.compartilhado.aplicar(x)?;
        let mut parciais: Vec<Option<Vec<f32>>> = vec![None; escolhidos.len()];
        for (j, &(indice, _)) in escolhidos.iter().enumerate() {
            if !na_placa(indice) && !faltam.contains(&indice) {
                parciais[j] = Some(self.especialistas.especialista(indice)?.aplicar(x)?);
            }
        }
        for (j, &(indice, _)) in escolhidos.iter().enumerate() {
            if !na_placa(indice) && parciais[j].is_none() {
                parciais[j] = Some(self.especialistas.especialista(indice)?.aplicar(x)?);
            }
        }
        Ok((compartilhado, parciais))
    }

    /// Soma uma palavra à [`contagem_de_especialistas`] e confere o palpite da
    /// pré-busca, se houver um (ele vale só para a primeira palavra que chega).
    fn contar_escolha(&self, escolhidos: &[(usize, f32)]) {
        use std::sync::atomic::Ordering::Relaxed;
        PALAVRAS.fetch_add(1, Relaxed);
        USADOS.fetch_add(escolhidos.len() as u64, Relaxed);
        for &(i, _) in escolhidos {
            if let Some(n) = self.recentes.get(i) {
                n.fetch_add(1, Relaxed);
            }
        }
        let palpite = std::mem::take(
            &mut *self
                .palpite
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        if !palpite.is_empty() {
            let certos = palpite
                .iter()
                .filter(|i| escolhidos.iter().any(|(e, _)| e == *i))
                .count();
            PREVISTOS.fetch_add(palpite.len() as u64, Relaxed);
            PREVISTOS_CERTOS.fetch_add(certos as u64, Relaxed);
        }
    }

    /// Larga a peça desta camada na placa (os especialistas fixos lá), se houver.
    pub fn soltar_da_placa(&self) {
        self.na_placa
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
    }

    /// A peça desta camada na placa, se houver. Com a placa pausada, nenhuma;
    /// com a placa solta, a peça é largada aqui, para a memória dela voltar.
    fn placa(&self) -> Option<Arc<dyn EspecialistasNaPlaca>> {
        if !crate::acelerador::placa_em_uso() {
            if crate::acelerador::placa_solta() {
                self.na_placa
                    .write()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take();
            }
            return None;
        }
        self.na_placa
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Instala a peça desta camada na placa.
    fn instalar_placa(&self, peca: Arc<dyn EspecialistasNaPlaca>) {
        *self
            .na_placa
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(peca);
    }

    /// Fonte atual dos especialistas roteados.
    pub fn fonte(&self) -> Arc<dyn FonteEspecialistas> {
        Arc::clone(&self.especialistas)
    }

    /// Troca a fonte dos especialistas roteados (por exemplo, pelos pesos do LookAtMyQuant,
    /// para medir a qualidade deles). Erro se o número de especialistas for outro.
    pub fn trocar_fonte(&mut self, fonte: Arc<dyn FonteEspecialistas>) -> Result<(), ErroPassada> {
        if fonte.quantos() != self.especialistas.quantos() {
            return Err(ErroPassada::Tamanho {
                esperado: self.especialistas.quantos(),
                recebido: fonte.quantos(),
            });
        }
        self.especialistas = fonte;
        Ok(())
    }

    /// Bytes das três matrizes do especialista 0 (no GGUF, todos têm a
    /// mesma forma e tipo). `None` se ele não estiver em blocos.
    pub fn bytes_por_especialista(&self) -> Option<usize> {
        let e = self.especialistas.especialista(0).ok()?;
        Some(e.matrizes()?.iter().map(|m| m.bytes()).sum())
    }

    /// Fixa na placa os especialistas `indices` (os que estiverem em blocos),
    /// se a placa estiver instalada e eles couberem. Devolve quantos subiram.
    pub fn fixar_na_placa(&self, indices: &[usize]) -> usize {
        let guardados: Vec<(usize, Arc<EspecialistaQ4k>)> = indices
            .iter()
            .filter_map(|&i| Some((i, self.especialistas.especialista(i).ok()?)))
            .collect();
        let partes: Vec<(usize, [&MatrizBlocos; 3])> = guardados
            .iter()
            .filter_map(|(i, e)| Some((*i, e.matrizes()?)))
            .collect();
        if partes.is_empty() {
            return 0;
        }
        match crate::acelerador::oferecer_especialistas(self.especialistas.quantos(), &partes) {
            Some(peca) => {
                self.instalar_placa(peca);
                partes.len()
            }
            None => 0,
        }
    }

    /// Quantos especialistas cada palavra escolhe, no máximo.
    pub fn escolhidos_por_palavra(&self) -> usize {
        self.k
    }

    /// Troca os especialistas da placa que ficaram sem uso pelos mais usados há pouco
    /// (108.3). `notas` tem o uso recente de cada especialista: encolhe por `decaimento` e
    /// ganha as escolhas feitas desde a última chamada. Só entra quem já está na RAM, para
    /// a escrita não esperar o disco. Devolve quantos trocou. Só entre duas passadas.
    pub fn revezar(&self, notas: &mut [f32], decaimento: f32) -> usize {
        for (nota, n) in notas.iter_mut().zip(&self.recentes) {
            *nota = *nota * decaimento + n.swap(0, Relaxed) as f32;
        }
        let Some(placa) = self.placa() else {
            return 0;
        };
        let (mut saem, mut entram): (Vec<usize>, Vec<usize>) =
            (0..notas.len()).partition(|&i| placa.tem(i));
        saem.sort_by(|&a, &b| notas[a].total_cmp(&notas[b]));
        entram.sort_by(|&a, &b| notas[b].total_cmp(&notas[a]));
        let prontos = entram
            .into_iter()
            .filter(|&i| self.especialistas.pronto(i))
            .take(TROCAS);
        let mut trocas = 0;
        for (sai, entra) in saem.into_iter().zip(prontos) {
            if notas[entra] <= FOLGA_DA_TROCA * notas[sai] {
                break;
            }
            let Ok(especialista) = self.especialistas.especialista(entra) else {
                break;
            };
            let trocou = especialista
                .matrizes()
                .is_some_and(|pesos| placa.trocar(sai, entra, pesos).is_ok());
            if !trocou {
                break;
            }
            trocas += 1;
        }
        trocas
    }

    /// Avalia a camada em vários `xs` (tokens seguidos de um lote), sem dividir o
    /// trabalho. Igual a [`Self::aplicar_lote_com`] com uma tarefa.
    pub fn aplicar_lote(&self, xs: &[&[f32]]) -> Result<Vec<Vec<f32>>, ErroPassada> {
        self.aplicar_lote_com(xs, 1)
    }

    /// Avalia a camada em vários `xs`, com até `tarefas` linhas de execução.
    ///
    /// Agrupa os tokens por especialista escolhido e lê os pesos de cada especialista
    /// uma vez só para todos os tokens que o escolheram. As somas de cada token são
    /// feitas na mesma ordem de [`Self::aplicar`], então cada resultado é idêntico,
    /// bit a bit, ao de `aplicar` com o mesmo `x`.
    ///
    /// Com poucas palavras, os escolhidos que moram na placa vão para ela, uma ida e
    /// volta por palavra, enquanto a CPU faz os outros. Num bloco de leitura tudo fica
    /// na CPU, que divide as palavras entre os núcleos.
    pub fn aplicar_lote_com(
        &self,
        xs: &[&[f32]],
        tarefas: usize,
    ) -> Result<Vec<Vec<f32>>, ErroPassada> {
        // Bloco de leitura (mais palavras que tarefas) grande, com a chave ligada.
        let bloco = xs.len() >= tarefas.max(PALAVRAS_PARA_A_PLACA);
        if bloco && LEITURA_NA_PLACA.load(Relaxed) {
            self.aplicar_lote_com_placa(xs, tarefas, &crate::acelerador::especialistas_do_bloco)
        } else {
            self.aplicar_lote_com_placa(xs, tarefas, &|_, _| None)
        }
    }

    pub(crate) fn aplicar_lote_com_placa(
        &self,
        xs: &[&[f32]],
        tarefas: usize,
        na_placa: &NaPlacaDoBloco<'_>,
    ) -> Result<Vec<Vec<f32>>, ErroPassada> {
        // Com poucas palavras, divide a conta de cada uma; com muitas, as palavras.
        let na_fila = xs.len() < tarefas;
        let (por_palavra, na_conta) = if na_fila { (1, tarefas) } else { (tarefas, 1) };
        let escolhas = paralelo::em_partes(xs, por_palavra, |parte| {
            let escolher = |x: &&[f32]| self.escolher_com(x, na_conta);
            parte.iter().map(escolher).collect()
        })?;
        for escolhidos in &escolhas {
            self.contar_escolha(escolhidos);
        }
        let placa = self.placa().filter(|_| na_fila || xs.len() == 1);
        let mora_na_placa = |i: usize| placa.as_ref().is_some_and(|p| p.tem(i));
        if let Some(p) = &placa {
            // Como na CPU, um pedido por especialista por lote.
            let mut dela: Vec<usize> = escolhas
                .iter()
                .flatten()
                .map(|&(i, _)| i)
                .filter(|&i| p.tem(i))
                .collect();
            let possiveis: usize = escolhas.iter().map(Vec::len).sum();
            POSSIVEIS.fetch_add(possiveis as u64, Relaxed);
            DA_PLACA.fetch_add(dela.len() as u64, Relaxed);
            dela.sort_unstable();
            dela.dedup();
            if !dela.is_empty() {
                self.especialistas.contar_usos(&dela);
            }
        }
        // Para cada especialista, os tokens que o escolheram (em ordem).
        let n = self.especialistas.quantos();
        // A posição `n` é do compartilhado, que todos usam.
        let mut tokens_de: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        for (t, escolha) in escolhas.iter().enumerate() {
            for &(indice, _) in escolha {
                if !mora_na_placa(indice) {
                    tokens_de[indice].push(t);
                }
            }
        }
        // Com poucas palavras, o compartilhado é mais um na fila dos especialistas; com
        // muitas, seria a tarefa mais longa, então é dividido por palavra.
        if na_fila {
            tokens_de[n].extend(0..xs.len());
        }
        // Se nenhum dos escolhidos mora na placa, nem acorda a linha dela.
        let ha_da_placa = escolhas.iter().flatten().any(|&(i, _)| mora_na_placa(i));
        let tarefa = placa.as_ref().filter(|_| ha_da_placa).map(|p| {
            let p = Arc::clone(p);
            let xs: Vec<Vec<f32>> = xs.iter().map(|x| x.to_vec()).collect();
            let escolhas = escolhas.clone();
            crate::acelerador::na_linha_da_placa(move || {
                let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
                somas_da_placa(p.as_ref(), &refs, &escolhas)
            })
        });
        let parciais = self.parciais(xs, &tokens_de, tarefas, na_placa);
        // Sem resposta da placa, a CPU refaz os dela.
        let da_placa = tarefa
            .and_then(|t| t.recv().ok())
            .unwrap_or_else(|| vec![None; xs.len()]);
        let mut parciais = parciais?;
        let compartilhadas = if na_fila {
            std::mem::take(&mut parciais[n])
        } else {
            paralelo::em_partes(xs, tarefas, |parte| self.compartilhado.aplicar_lote(parte))?
        };
        // Quantas saídas de cada especialista já foram usadas.
        let mut usados = vec![0usize; n];
        let mut saidas = Vec::with_capacity(xs.len());
        for (((x, escolha), compartilhada), soma) in
            xs.iter().zip(&escolhas).zip(&compartilhadas).zip(&da_placa)
        {
            let mut saida = vec![0.0f32; self.dim];
            for &(indice, peso) in escolha {
                let refeito;
                let parcial = if !mora_na_placa(indice) {
                    usados[indice] += 1;
                    &parciais[indice][usados[indice] - 1]
                } else if soma.is_some() {
                    continue;
                } else {
                    refeito = self.especialistas.especialista(indice)?.aplicar(x)?;
                    &refeito
                };
                for (s, &v) in saida.iter_mut().zip(parcial.iter()) {
                    *s += peso * v;
                }
            }
            for (s, &v) in saida.iter_mut().zip(soma.iter().flatten()) {
                *s += v;
            }
            let mut logit = 0.0f32;
            for (&p, &v) in self.portao.iter().zip(x.iter()) {
                logit += p * v;
            }
            let peso = 1.0 / (1.0 + (-logit).exp());
            for (s, &v) in saida.iter_mut().zip(compartilhada.iter()) {
                *s += peso * v;
            }
            saidas.push(saida);
        }
        Ok(saidas)
    }

    /// `parciais[i][j]`: saída do especialista `i` no `j`-ésimo token de `tokens_de[i]`.
    /// O índice depois do último especialista é o compartilhado.
    ///
    /// Começa a ler os que faltam, calcula os que já estão prontos e só depois os
    /// outros, em grupos, sempre com o grupo seguinte já pedido.
    fn parciais(
        &self,
        xs: &[&[f32]],
        tokens_de: &[Vec<usize>],
        tarefas: usize,
        na_placa: &NaPlacaDoBloco<'_>,
    ) -> Result<Vec<Vec<Vec<f32>>>, ErroPassada> {
        let n = self.especialistas.quantos();
        let (mut prontos, faltam): (Vec<usize>, Vec<usize>) = (0..tokens_de.len())
            .filter(|&i| !tokens_de[i].is_empty())
            .partition(|&i| i == n || self.especialistas.pronto(i));
        // O compartilhado é o maior: começa primeiro.
        prontos.reverse();
        let mut parciais = vec![Vec::new(); tokens_de.len()];
        let mut calcular = |indices: &[usize]| -> Result<(), ErroPassada> {
            let entradas =
                |i: usize| -> Vec<&[f32]> { tokens_de[i].iter().map(|&t| xs[t]).collect() };
            // O compartilhado fica na CPU; os especialistas em blocos vão juntos para a placa,
            // e o que ela não fizer a CPU faz. Cada especialista é pedido à fonte uma vez.
            let mut pegos = Vec::with_capacity(indices.len());
            for &i in indices.iter().filter(|&&i| i != n) {
                pegos.push((i, self.especialistas.especialista(i)?));
            }
            let contas: Vec<crate::acelerador::ContaDoBloco<'_>> = pegos
                .iter()
                .filter_map(|(i, esp)| {
                    Some(crate::acelerador::ContaDoBloco {
                        pesos: esp.matrizes()?,
                        palavras: &tokens_de[*i],
                    })
                })
                .collect();
            // Todos em blocos, ou a CPU faz todos (a ordem de `pegos` é a de `contas`).
            let feitas = if contas.is_empty() || contas.len() != pegos.len() {
                None
            } else {
                BLOCO_TOTAL.fetch_add(contas.len() as u64, Relaxed);
                na_placa(&contas, xs).filter(|saidas| {
                    saidas.len() == contas.len()
                        && saidas
                            .iter()
                            .zip(&contas)
                            .all(|(s, c)| s.len() == c.palavras.len())
                })
            };
            drop(contas);
            let na_cpu: Vec<(usize, Option<Arc<EspecialistaQ4k>>)> = match feitas {
                Some(saidas) => {
                    BLOCO_NA_PLACA.fetch_add(pegos.len() as u64, Relaxed);
                    for ((i, _), saida) in pegos.iter().zip(saidas) {
                        parciais[*i] = saida;
                    }
                    Vec::new()
                }
                None => pegos.into_iter().map(|(i, e)| (i, Some(e))).collect(),
            };
            let na_cpu: Vec<(usize, Option<Arc<EspecialistaQ4k>>)> = indices
                .iter()
                .filter(|&&i| i == n)
                .map(|&i| (i, None))
                .chain(na_cpu)
                .collect();
            if !na_cpu.is_empty() {
                let saidas = paralelo::por_indice(na_cpu.len(), tarefas, |j| match &na_cpu[j] {
                    (i, Some(esp)) => esp.aplicar_lote(&entradas(*i)),
                    (i, None) => self.compartilhado.aplicar_lote(&entradas(*i)),
                })?;
                for ((i, _), saida) in na_cpu.iter().zip(saidas) {
                    parciais[*i] = saida;
                }
            }
            Ok(())
        };
        let mut grupos = faltam.chunks(ADIANTAR_POR_VEZ).peekable();
        if let Some(primeiro) = grupos.peek() {
            self.especialistas.adiantar(primeiro);
        }
        calcular(&prontos)?;
        while let Some(grupo) = grupos.next() {
            if let Some(seguinte) = grupos.peek() {
                self.especialistas.adiantar(seguinte);
            }
            calcular(grupo)?;
        }
        Ok(parciais)
    }
}

/// Para cada palavra, a soma pesada dos escolhidos que moram na placa; `None` onde ela
/// não tem nenhum deles ou falhou.
fn somas_da_placa(
    placa: &dyn EspecialistasNaPlaca,
    xs: &[&[f32]],
    escolhas: &[Vec<(usize, f32)>],
) -> Vec<Option<Vec<f32>>> {
    let uma = |(x, escolha): (&&[f32], &Vec<(usize, f32)>)| {
        let dela: Vec<(usize, f32)> = escolha
            .iter()
            .copied()
            .filter(|&(i, _)| placa.tem(i))
            .collect();
        if dela.is_empty() {
            return None;
        }
        crate::acelerador::contar_se(
            |r: &Option<Vec<f32>>| u64::from(r.is_some()),
            || placa.aplicar(x, &dela).ok(),
        )
    };
    xs.iter().zip(escolhas).map(uma).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::passada::ida_e_volta_q4k;
    use zylos_gabarito::especialistas::{CamadaMoe, Especialista};

    const DIM: usize = 256;
    const INTERNO: usize = 256;
    const N_ESPECIALISTAS: usize = 8;
    const K: usize = 2;

    /// Gerador linear congruencial determinístico (sem dependência `rand`).
    struct Lcg(u64);

    impl Lcg {
        fn novo(semente: u64) -> Self {
            Self(semente)
        }

        fn proximo(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let bits = (self.0 >> 33) as u32;
            (bits as f32) / (u32::MAX as f32) * 2.0 - 1.0
        }

        /// Peso uniforme em `[-1, 1] / 16` (escala `1/√256`).
        fn peso(&mut self) -> f32 {
            self.proximo() / 16.0
        }
    }

    fn matriz(lcg: &mut Lcg, linhas: usize, colunas: usize) -> Vec<f32> {
        (0..linhas * colunas).map(|_| lcg.peso()).collect()
    }

    fn especialista(lcg: &mut Lcg) -> Especialista {
        Especialista {
            porta: matriz(lcg, INTERNO, DIM),
            cima: matriz(lcg, INTERNO, DIM),
            baixo: matriz(lcg, DIM, INTERNO),
            interno: INTERNO,
        }
    }

    fn ida_e_volta(m: &mut [f32], colunas: usize) {
        let _ = ida_e_volta_q4k(m, colunas);
    }

    fn montar() -> (CamadaMoe, CamadaMoeQ4k) {
        let mut lcg = Lcg::novo(0x5eed_1234_5678_9abc);
        let mut especialistas = Vec::with_capacity(N_ESPECIALISTAS);
        for _ in 0..N_ESPECIALISTAS {
            especialistas.push(especialista(&mut lcg));
        }
        let mut compartilhado = especialista(&mut lcg);
        let roteador = matriz(&mut lcg, N_ESPECIALISTAS, DIM);
        let portao = matriz(&mut lcg, 1, DIM);
        // Gabarito e motor veem os mesmos pesos, os pesos já de volta dos 4 bits.
        for esp in especialistas
            .iter_mut()
            .chain(std::iter::once(&mut compartilhado))
        {
            ida_e_volta(&mut esp.porta, DIM);
            ida_e_volta(&mut esp.cima, DIM);
            ida_e_volta(&mut esp.baixo, INTERNO);
        }
        let gabarito = CamadaMoe {
            dim: DIM,
            roteador: roteador.clone(),
            especialistas: especialistas.clone(),
            k: K,
            compartilhado: compartilhado.clone(),
            portao_compartilhado: portao.clone(),
        };
        let para_q4k = |esp: &Especialista| {
            EspecialistaQ4k::novo(
                MatrizQ4k::de_f32(&esp.porta, INTERNO, DIM).unwrap(),
                MatrizQ4k::de_f32(&esp.cima, INTERNO, DIM).unwrap(),
                MatrizQ4k::de_f32(&esp.baixo, DIM, INTERNO).unwrap(),
            )
            .unwrap()
        };
        let motor = CamadaMoeQ4k::nova(
            roteador,
            (0..N_ESPECIALISTAS)
                .map(|i| para_q4k(&especialistas[i]))
                .collect(),
            K,
            para_q4k(&compartilhado),
            portao,
            DIM,
        )
        .unwrap();
        (gabarito, motor)
    }

    fn erro_relativo(a: &[f32], b: &[f32]) -> f32 {
        let mut num = 0.0f32;
        let mut den = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            num += (x - y) * (x - y);
            den += y * y;
        }
        num.sqrt() / den.sqrt()
    }

    fn escolher_gabarito(g: &CamadaMoe, x: &[f32]) -> Vec<usize> {
        let mut probs: Vec<(usize, f32)> = (0..g.especialistas.len())
            .map(|i| {
                let logit: f32 = g.roteador[i * g.dim..(i + 1) * g.dim]
                    .iter()
                    .zip(x.iter())
                    .map(|(&r, &v)| r * v)
                    .sum();
                (i, logit)
            })
            .collect();
        let maximo = probs
            .iter()
            .map(|&(_, l)| l)
            .fold(f32::NEG_INFINITY, f32::max);
        for (_, l) in &mut probs {
            *l = (*l - maximo).exp();
        }
        let soma: f32 = probs.iter().map(|&(_, p)| p).sum();
        for (_, p) in &mut probs {
            *p /= soma;
        }
        probs.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        probs[..g.k].iter().map(|&(i, _)| i).collect()
    }

    /// Placa falsa: faz a conta na CPU, com os mesmos especialistas, e
    /// conta as chamadas. Mora só nos índices pares.
    struct PlacaFalsa {
        fonte: Arc<dyn FonteEspecialistas>,
        chamadas: std::sync::atomic::AtomicUsize,
        falhar: bool,
    }

    impl EspecialistasNaPlaca for PlacaFalsa {
        fn bytes(&self) -> usize {
            0
        }
        fn tem(&self, i: usize) -> bool {
            i.is_multiple_of(2)
        }
        fn aplicar(
            &self,
            x: &[f32],
            escolhidos: &[(usize, f32)],
        ) -> Result<Vec<f32>, crate::acelerador::ErroPlaca> {
            self.chamadas
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if self.falhar {
                return Err(crate::acelerador::ErroPlaca::Indisponivel("falsa".into()));
            }
            let mut saida = vec![0.0f32; x.len()];
            for &(i, peso) in escolhidos {
                assert!(self.tem(i), "a camada mandou um especialista fora da placa");
                let y = self.fonte.especialista(i).unwrap().aplicar(x).unwrap();
                for (s, v) in saida.iter_mut().zip(y) {
                    *s += peso * v;
                }
            }
            Ok(saida)
        }
    }

    #[test]
    fn especialistas_na_placa_somam_igual_e_falha_volta_para_a_cpu() {
        let (_, sem_placa) = montar();
        let mut lcg = Lcg::novo(0x0123_4567_89ab_cdef);
        for falhar in [false, true] {
            let com_placa = sem_placa.clone();
            // O clone compartilha a peça da placa: esta camada começa sem nenhuma.
            let com_placa = CamadaMoeQ4k {
                na_placa: Arc::default(),
                recentes: zerados(N_ESPECIALISTAS),
                palpite: std::sync::Mutex::default(),
                ..com_placa
            };
            let falsa = Arc::new(PlacaFalsa {
                fonte: Arc::clone(&com_placa.especialistas),
                chamadas: std::sync::atomic::AtomicUsize::new(0),
                falhar,
            });
            com_placa.instalar_placa(Arc::clone(&falsa) as Arc<dyn EspecialistasNaPlaca>);
            let mut com_par = 0;
            for _ in 0..8 {
                let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
                if com_placa
                    .escolher(&x)
                    .unwrap()
                    .iter()
                    .any(|&(i, _)| i.is_multiple_of(2))
                {
                    com_par += 1;
                }
                let esperado = sem_placa.aplicar(&x).unwrap();
                let obtido = com_placa.aplicar(&x).unwrap();
                if falhar {
                    // A CPU refaz os da placa na ordem de sempre: bit a bit.
                    assert_eq!(obtido, esperado);
                } else {
                    assert!(erro_relativo(&obtido, &esperado) <= 1e-5);
                }
            }
            assert!(com_par > 0);
            let chamadas = falsa.chamadas.load(std::sync::atomic::Ordering::Relaxed);
            assert_eq!(
                chamadas, com_par,
                "uma ida à placa por palavra com especialista nela"
            );
        }
    }

    /// Placa que só anota quem mora nela e as trocas pedidas.
    struct PlacaDeTroca {
        moram: std::sync::Mutex<Vec<usize>>,
        falhar: bool,
    }

    impl EspecialistasNaPlaca for PlacaDeTroca {
        fn bytes(&self) -> usize {
            0
        }
        fn tem(&self, i: usize) -> bool {
            self.moram.lock().unwrap().contains(&i)
        }
        fn aplicar(
            &self,
            _x: &[f32],
            _escolhidos: &[(usize, f32)],
        ) -> Result<Vec<f32>, crate::acelerador::ErroPlaca> {
            Err(crate::acelerador::ErroPlaca::Indisponivel("falsa".into()))
        }
        fn trocar(
            &self,
            sai: usize,
            entra: usize,
            _pesos: [&MatrizBlocos; 3],
        ) -> Result<(), crate::acelerador::ErroPlaca> {
            if self.falhar {
                return Err(crate::acelerador::ErroPlaca::Indisponivel("falsa".into()));
            }
            let mut moram = self.moram.lock().unwrap();
            assert!(!moram.contains(&entra));
            let lugar = moram.iter().position(|&i| i == sai).unwrap();
            moram[lugar] = entra;
            Ok(())
        }
    }

    /// Especialistas em blocos, com alguns ainda no disco.
    #[derive(Debug)]
    struct FonteComDisco {
        quantos: usize,
        no_disco: Vec<usize>,
    }

    impl FonteEspecialistas for FonteComDisco {
        fn quantos(&self) -> usize {
            self.quantos
        }
        fn especialista(&self, i: usize) -> Result<Arc<EspecialistaQ4k>, ErroPassada> {
            assert!(!self.no_disco.contains(&i), "a troca não espera o disco");
            let m = || {
                let tipo = crate::blocos::TipoBloco::F32;
                let bytes = vec![0u8; DIM * DIM * 4];
                Linear::Blocos(MatrizBlocos::nova(tipo, DIM, DIM, bytes).unwrap())
            };
            Ok(Arc::new(EspecialistaQ4k {
                porta: m(),
                cima: m(),
                baixo: m(),
            }))
        }
        fn pronto(&self, i: usize) -> bool {
            !self.no_disco.contains(&i)
        }
    }

    /// Camada de 12 com 0 a 5 na placa, e os usos dados desde a última troca.
    fn camada_para_trocar(
        no_disco: Vec<usize>,
        falhar: bool,
        usos: &[u32],
    ) -> (CamadaMoeQ4k, Arc<PlacaDeTroca>) {
        let (_, base) = montar();
        let camada = CamadaMoeQ4k {
            especialistas: Arc::new(FonteComDisco {
                quantos: 12,
                no_disco,
            }),
            na_placa: Arc::default(),
            recentes: usos.iter().map(|&n| AtomicU32::new(n)).collect(),
            palpite: std::sync::Mutex::default(),
            ..base
        };
        let placa = Arc::new(PlacaDeTroca {
            moram: std::sync::Mutex::new((0..6).collect()),
            falhar,
        });
        camada.instalar_placa(Arc::clone(&placa) as Arc<dyn EspecialistasNaPlaca>);
        (camada, placa)
    }

    #[test]
    fn revezar_troca_os_sem_uso_pelos_mais_usados_que_estao_na_ram() {
        let usos = [9, 1, 9, 2, 3, 4, 0, 20, 30, 5, 10, 40];
        let (camada, placa) = camada_para_trocar(vec![8], false, &usos);
        let mut notas = vec![0.0; 12];
        // 11, 7 e 10 entram no lugar de 1, 3 e 4; o 9 só empata com a folga sobre o 5
        // (5 = 1,25 x 4); o 8 é muito usado, mas está no disco.
        assert_eq!(camada.revezar(&mut notas, 1.0), 3);
        assert_eq!(*placa.moram.lock().unwrap(), vec![0, 11, 2, 7, 10, 5]);
        // Os usos contam uma vez só, e os antigos vão perdendo valor.
        assert_eq!(camada.revezar(&mut notas, 0.5), 0);
        assert_eq!(notas[11], 20.0);
    }

    #[test]
    fn revezar_tem_limite_por_vez_e_para_se_a_placa_falhar() {
        let usos = [0, 0, 0, 0, 0, 0, 7, 7, 7, 7, 7, 7];
        let (camada, placa) = camada_para_trocar(vec![], false, &usos);
        assert_eq!(camada.revezar(&mut [0.0; 12], 1.0), TROCAS);
        assert_eq!(*placa.moram.lock().unwrap(), vec![6, 7, 8, 9, 4, 5]);
        let (camada, placa) = camada_para_trocar(vec![], true, &usos);
        assert_eq!(camada.revezar(&mut [0.0; 12], 1.0), 0);
        assert_eq!(*placa.moram.lock().unwrap(), (0..6).collect::<Vec<_>>());
    }

    #[test]
    fn cada_palavra_conta_os_escolhidos_dela_sozinha_ou_em_lote() {
        let (_, camada) = montar();
        let mut lcg = Lcg::novo(0x1357_9bdf_0246_8ace);
        let xs: Vec<Vec<f32>> = (0..5)
            .map(|_| (0..DIM).map(|_| lcg.proximo() / 4.0).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let mut esperado = vec![0.0f32; N_ESPECIALISTAS];
        for x in &refs {
            for (i, _) in camada.escolher(x).unwrap() {
                esperado[i] += 1.0;
            }
        }
        let mut notas = vec![0.0; N_ESPECIALISTAS];
        camada.aplicar_lote_com(&refs, 2).unwrap();
        camada.revezar(&mut notas, 1.0);
        assert_eq!(notas, esperado);
        let mut notas = vec![0.0; N_ESPECIALISTAS];
        for x in &refs {
            camada.aplicar(x).unwrap();
        }
        camada.revezar(&mut notas, 1.0);
        assert_eq!(notas, esperado);
    }

    /// O servidor passa por `aplicar_lote_com`, também com uma palavra só.
    #[test]
    fn lote_pequeno_usa_a_placa_e_bloco_de_leitura_nao() {
        let (_, sem_placa) = montar();
        let mut lcg = Lcg::novo(0x0f1e_2d3c_4b5a_6978);
        let xs: Vec<Vec<f32>> = (0..8)
            .map(|_| (0..DIM).map(|_| lcg.proximo() / 4.0).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let com_par = |xs: &[&[f32]]| {
            xs.iter()
                .filter(|x| {
                    let escolha = sem_placa.escolher(x).unwrap();
                    escolha.iter().any(|&(i, _)| i.is_multiple_of(2))
                })
                .count()
        };
        assert!(com_par(&refs[..3]) > 0);
        for falhar in [false, true] {
            // (palavras, tarefas, se a placa entra)
            for (n, tarefas, usa) in [(1, 1, true), (1, 4, true), (3, 4, true), (8, 4, false)] {
                let com_placa = CamadaMoeQ4k {
                    na_placa: Arc::default(),
                    recentes: zerados(N_ESPECIALISTAS),
                    palpite: std::sync::Mutex::default(),
                    ..sem_placa.clone()
                };
                let falsa = Arc::new(PlacaFalsa {
                    fonte: Arc::clone(&com_placa.especialistas),
                    chamadas: std::sync::atomic::AtomicUsize::new(0),
                    falhar,
                });
                com_placa.instalar_placa(Arc::clone(&falsa) as Arc<dyn EspecialistasNaPlaca>);
                let esperado = sem_placa.aplicar_lote_com(&refs[..n], tarefas).unwrap();
                let obtido = com_placa.aplicar_lote_com(&refs[..n], tarefas).unwrap();
                if falhar || !usa {
                    assert_eq!(obtido, esperado);
                }
                for (o, e) in obtido.iter().zip(&esperado) {
                    assert!(erro_relativo(o, e) <= 1e-5);
                }
                let chamadas = falsa.chamadas.load(std::sync::atomic::Ordering::Relaxed);
                assert_eq!(chamadas, if usa { com_par(&refs[..n]) } else { 0 });
            }
        }
    }

    #[test]
    fn aplicar_e_escolher_batem_com_gabarito() {
        let (gabarito, motor) = montar();
        let mut lcg = Lcg::novo(0xabcd_ef01_2345_6789);
        for _ in 0..5 {
            let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
            let esperado = escolher_gabarito(&gabarito, &x);
            let obtido: Vec<usize> = motor
                .escolher(&x)
                .unwrap()
                .iter()
                .map(|&(i, _)| i)
                .collect();
            assert_eq!(obtido, esperado);
            let esperado_saida = gabarito.aplicar(&x);
            let obtido_saida = motor.aplicar(&x).unwrap();
            assert!(
                erro_relativo(&obtido_saida, &esperado_saida) <= 0.01,
                "erro relativo acima de 0.01 (ruído da ativação em 8 bits)"
            );
        }
    }

    /// Matriz Q8_0 com d = 1/64 e q pseudo-aleatório, só para testes.
    fn q8_0(linhas: usize, colunas: usize, semente: &mut u64) -> Linear {
        let mut dados = Vec::new();
        for _ in 0..linhas * colunas / 32 {
            dados.extend_from_slice(&0x2400u16.to_le_bytes());
            for _ in 0..32 {
                *semente = semente
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                dados.push((*semente >> 56) as u8);
            }
        }
        let m = crate::blocos::MatrizBlocos::nova(
            crate::blocos::TipoBloco::Q8_0,
            linhas,
            colunas,
            dados,
        )
        .unwrap();
        Linear::Blocos(m)
    }

    #[test]
    fn especialista_com_blocos_do_gguf_confere_formas_e_lote() {
        let mut s = 3u64;
        let esp = EspecialistaQ4k::de_lineares(
            q8_0(64, 32, &mut s),
            q8_0(64, 32, &mut s),
            q8_0(32, 64, &mut s),
        )
        .unwrap();
        let x1: Vec<f32> = (0..32).map(|i| (i as f32 - 16.0) / 8.0).collect();
        let x2: Vec<f32> = (0..32).map(|i| (i as f32 * 0.3).sin()).collect();
        let lote = esp.aplicar_lote(&[&x1, &x2]).unwrap();
        assert_eq!(lote[0], esp.aplicar(&x1).unwrap());
        assert_eq!(lote[1], esp.aplicar(&x2).unwrap());
        // baixo com a forma trocada é recusado.
        assert!(EspecialistaQ4k::de_lineares(
            q8_0(64, 32, &mut s),
            q8_0(64, 32, &mut s),
            q8_0(64, 32, &mut s),
        )
        .is_err());
    }

    #[test]
    fn bloco_de_leitura_vai_para_a_placa_e_sem_ela_a_cpu_refaz() {
        // Especialistas em blocos (Q8_0), como os do GGUF: só eles vão para a placa.
        let mut semente = 0x2468_ace0_1357_9bdf_u64;
        let mut lcg = Lcg::novo(0x5eed_4321);
        let mut em_blocos = || {
            EspecialistaQ4k::de_lineares(
                q8_0(INTERNO, DIM, &mut semente),
                q8_0(INTERNO, DIM, &mut semente),
                q8_0(DIM, INTERNO, &mut semente),
            )
            .unwrap()
        };
        let especialistas = (0..N_ESPECIALISTAS).map(|_| em_blocos()).collect();
        let compartilhado = em_blocos();
        let camada = CamadaMoeQ4k::nova(
            matriz(&mut lcg, N_ESPECIALISTAS, DIM),
            especialistas,
            K,
            compartilhado,
            matriz(&mut lcg, 1, DIM),
            DIM,
        )
        .unwrap();
        let xs: Vec<Vec<f32>> = (0..40)
            .map(|_| (0..DIM).map(|_| lcg.proximo() / 4.0).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let cpu = camada.aplicar_lote_com(&refs, 1).unwrap();
        // A "placa" falsa faz a mesma conta na CPU, matriz por matriz.
        let chamadas = std::cell::Cell::new(0usize);
        let contas_vistas = std::cell::Cell::new(0usize);
        let falsa = |contas: &[crate::acelerador::ContaDoBloco<'_>], xs: &[&[f32]]| {
            chamadas.set(chamadas.get() + 1);
            contas_vistas.set(contas_vistas.get() + contas.len());
            let uma = |c: &crate::acelerador::ContaDoBloco<'_>, x: &[f32]| {
                let porta = c.pesos[0].matvec(x).ok()?;
                let cima = c.pesos[1].matvec(x).ok()?;
                let a: Vec<f32> = porta
                    .iter()
                    .zip(&cima)
                    .map(|(&g, &u)| g / (1.0 + (-g).exp()) * u)
                    .collect();
                c.pesos[2].matvec(&a).ok()
            };
            contas
                .iter()
                .map(|c| c.palavras.iter().map(|&t| uma(c, xs[t])).collect())
                .collect()
        };
        let na_placa = camada.aplicar_lote_com_placa(&refs, 1, &falsa).unwrap();
        assert!(chamadas.get() > 0);
        // Todo especialista escolhido foi para a placa, e o compartilhado não.
        let usados: std::collections::BTreeSet<usize> = refs
            .iter()
            .flat_map(|x| camada.escolher(x).unwrap().into_iter().map(|(i, _)| i))
            .collect();
        assert_eq!(contas_vistas.get(), usados.len());
        for (a, b) in cpu.iter().zip(&na_placa) {
            assert!(erro_relativo(a, b) < 1e-4, "{}", erro_relativo(a, b));
        }
        // Placa que falha: a CPU refaz, igual bit a bit.
        let falha = |_: &[crate::acelerador::ContaDoBloco<'_>], _: &[&[f32]]| None;
        assert_eq!(
            camada.aplicar_lote_com_placa(&refs, 1, &falha).unwrap(),
            cpu
        );
    }

    #[test]
    fn aplicar_lote_igual_a_aplicar_bit_a_bit() {
        let (_, motor) = montar();
        let mut lcg = Lcg::novo(0x1357_9bdf_2468_ace0);
        // 7 tokens: com 8 especialistas e k = 2, alguns especialistas recebem vários
        // tokens, e alguns nenhum.
        let xs: Vec<Vec<f32>> = (0..7)
            .map(|_| (0..DIM).map(|_| lcg.proximo() / 4.0).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let lote = motor.aplicar_lote(&refs).unwrap();
        assert_eq!(lote.len(), xs.len());
        for (x, y) in xs.iter().zip(&lote) {
            let um = motor.aplicar(x).unwrap();
            let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&um), bits(y));
        }
        // O mesmo token repetido usa o mesmo especialista várias vezes no lote.
        let repetido = vec![refs[0]; 3];
        let lote = motor.aplicar_lote(&repetido).unwrap();
        let um = motor.aplicar(refs[0]).unwrap();
        for y in &lote {
            assert_eq!(um, *y);
        }
        assert!(motor.aplicar_lote(&[]).unwrap().is_empty());
        let curto = vec![0.0f32; DIM - 1];
        assert!(motor.aplicar_lote(&[refs[0], &curto]).is_err());
    }

    #[test]
    fn quantos_pela_confianca_respeita_massa_e_minimo() {
        let iguais = [0.125f32; 8];
        assert_eq!(quantos_pela_confianca(&iguais, 8, 1, 1.0), 8);
        assert_eq!(quantos_pela_confianca(&iguais, 8, 1, 0.5), 4);
        let segura = [0.9f32, 0.05, 0.03, 0.02];
        assert_eq!(quantos_pela_confianca(&segura, 4, 1, 0.9), 1);
        assert_eq!(quantos_pela_confianca(&segura, 4, 2, 0.9), 2);
        assert_eq!(quantos_pela_confianca(&segura, 4, 1, 0.99), 4);
        assert_eq!(
            quantos_pela_confianca(&segura, 4, 9, 0.5),
            4,
            "k_min acima de k"
        );
    }

    /// Fonte com metade dos especialistas "prontos", que anota a ordem dos
    /// pedidos e dos avisos de adiantamento.
    #[derive(Debug)]
    struct MeioPronta {
        especialistas: Vec<Arc<EspecialistaQ4k>>,
        pedidos: std::sync::Mutex<Vec<usize>>,
        avisos: std::sync::Mutex<Vec<usize>>,
    }

    impl FonteEspecialistas for MeioPronta {
        fn quantos(&self) -> usize {
            self.especialistas.len()
        }
        fn especialista(&self, i: usize) -> Result<Arc<EspecialistaQ4k>, ErroPassada> {
            self.pedidos.lock().unwrap().push(i);
            Ok(Arc::clone(&self.especialistas[i]))
        }
        fn adiantar(&self, indices: &[usize]) {
            self.avisos.lock().unwrap().extend_from_slice(indices);
        }
        fn pronto(&self, i: usize) -> bool {
            i.is_multiple_of(2)
        }
    }

    #[test]
    fn prontos_primeiro_e_soma_na_ordem_da_escolha() {
        let (_, motor) = montar();
        let especialistas: Vec<Arc<EspecialistaQ4k>> = (0..N_ESPECIALISTAS)
            .map(|i| motor.especialistas.especialista(i).unwrap())
            .collect();
        let fonte = Arc::new(MeioPronta {
            especialistas: especialistas.clone(),
            pedidos: std::sync::Mutex::new(Vec::new()),
            avisos: std::sync::Mutex::new(Vec::new()),
        });
        // k = 5: com mais de dois termos, somar fora de ordem muda os bits.
        let camada = CamadaMoeQ4k::com_fonte(
            motor.roteador.clone(),
            Arc::clone(&fonte) as Arc<dyn FonteEspecialistas>,
            5,
            motor.compartilhado.clone(),
            motor.portao.clone(),
            DIM,
        )
        .unwrap();
        let mut lcg = Lcg::novo(0x0bad_cafe_0123_4567);
        for _ in 0..6 {
            let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
            fonte.pedidos.lock().unwrap().clear();
            fonte.avisos.lock().unwrap().clear();
            let y = camada.aplicar(&x).unwrap();
            // Referência: soma na ordem de `escolher`, compartilhado por último.
            let escolhidos = camada.escolher(&x).unwrap();
            let mut esperado = vec![0.0f32; DIM];
            for &(i, peso) in &escolhidos {
                let parcial = especialistas[i].aplicar(&x).unwrap();
                for (s, &v) in esperado.iter_mut().zip(parcial.iter()) {
                    *s += peso * v;
                }
            }
            let logit: f32 = motor
                .portao
                .iter()
                .zip(&x)
                .fold(0.0, |a, (&p, &v)| a + p * v);
            let peso = 1.0 / (1.0 + (-logit).exp());
            let parcial = motor.compartilhado.aplicar(&x).unwrap();
            for (s, &v) in esperado.iter_mut().zip(parcial.iter()) {
                *s += peso * v;
            }
            let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&y), bits(&esperado));
            // Os prontos (pares) são pedidos antes dos outros, e só os outros
            // viram aviso de adiantamento.
            let pedidos = fonte.pedidos.lock().unwrap().clone();
            let primeiro_impar = pedidos.iter().position(|i| i % 2 == 1);
            if let Some(p) = primeiro_impar {
                assert!(pedidos[p..].iter().all(|i| i % 2 == 1), "{pedidos:?}");
            }
            let avisos = fonte.avisos.lock().unwrap().clone();
            assert!(avisos.iter().all(|i| i % 2 == 1), "{avisos:?}");
            assert_eq!(avisos.len(), pedidos.iter().filter(|i| *i % 2 == 1).count());
        }
    }

    #[test]
    fn lote_com_varias_tarefas_igual_a_aplicar_e_prontos_primeiro() {
        let (_, motor) = montar();
        let fonte = Arc::new(MeioPronta {
            especialistas: (0..N_ESPECIALISTAS)
                .map(|i| motor.especialistas.especialista(i).unwrap())
                .collect(),
            pedidos: std::sync::Mutex::new(Vec::new()),
            avisos: std::sync::Mutex::new(Vec::new()),
        });
        // k = 5: com mais de dois termos, somar fora de ordem muda os bits.
        let camada = CamadaMoeQ4k::com_fonte(
            motor.roteador.clone(),
            Arc::clone(&fonte) as Arc<dyn FonteEspecialistas>,
            5,
            motor.compartilhado.clone(),
            motor.portao.clone(),
            DIM,
        )
        .unwrap();
        let mut lcg = Lcg::novo(0x1357_9bdf_2468_ace0);
        let xs: Vec<Vec<f32>> = (0..7)
            .map(|_| (0..DIM).map(|_| lcg.proximo() / 4.0).collect())
            .collect();
        let refs: Vec<&[f32]> = xs.iter().map(Vec::as_slice).collect();
        let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
        let um_a_um: Vec<Vec<u32>> = refs
            .iter()
            .map(|x| bits(&camada.aplicar(x).unwrap()))
            .collect();
        for tarefas in [1, 2, 5] {
            fonte.pedidos.lock().unwrap().clear();
            fonte.avisos.lock().unwrap().clear();
            let lote = camada.aplicar_lote_com(&refs, tarefas).unwrap();
            let lote: Vec<Vec<u32>> = lote.iter().map(|y| bits(y)).collect();
            assert_eq!(lote, um_a_um, "{tarefas} tarefas");
            // Ninguém escolheu o 2. Cada um dos outros é pedido uma vez só, os
            // prontos (pares) antes, e só os que faltam viram aviso.
            let mut pedidos = fonte.pedidos.lock().unwrap().clone();
            pedidos[..3].sort_unstable();
            pedidos[3..].sort_unstable();
            assert_eq!(pedidos, [0, 4, 6, 1, 3, 5, 7]);
            assert_eq!(*fonte.avisos.lock().unwrap(), [1, 3, 5, 7]);
        }
    }

    #[test]
    fn empate_escolhe_os_menores_indices() {
        let (mut gabarito, motor) = montar();
        gabarito.roteador.fill(0.0);
        let mut motor = motor.clone();
        motor.roteador.fill(0.0);
        let x = vec![0.0f32; DIM];
        assert_eq!(
            motor
                .escolher(&x)
                .unwrap()
                .iter()
                .map(|&(i, _)| i)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
    }

    #[test]
    fn formas_erradas_dao_erro_sem_panico() {
        let mut lcg = Lcg::novo(42);
        let porta = MatrizQ4k::de_f32(&matriz(&mut lcg, INTERNO, DIM), INTERNO, DIM).unwrap();
        let cima_errada =
            MatrizQ4k::de_f32(&matriz(&mut lcg, INTERNO + 1, DIM), INTERNO + 1, DIM).unwrap();
        let baixo = MatrizQ4k::de_f32(&matriz(&mut lcg, DIM, INTERNO), DIM, INTERNO).unwrap();
        assert!(EspecialistaQ4k::novo(porta, cima_errada, baixo).is_err());

        let (_, motor) = montar();
        assert!(motor.aplicar(&vec![0.0f32; DIM - 1]).is_err());

        // Especialista com dim 512 numa camada de dim 256 é recusado na montagem.
        let largo = |lcg: &mut Lcg| {
            EspecialistaQ4k::novo(
                MatrizQ4k::de_f32(&matriz(lcg, INTERNO, 2 * DIM), INTERNO, 2 * DIM).unwrap(),
                MatrizQ4k::de_f32(&matriz(lcg, INTERNO, 2 * DIM), INTERNO, 2 * DIM).unwrap(),
                MatrizQ4k::de_f32(&matriz(lcg, 2 * DIM, INTERNO), 2 * DIM, INTERNO).unwrap(),
            )
            .unwrap()
        };
        let a = largo(&mut lcg);
        let b = largo(&mut lcg);
        let roteador = vec![0.0f32; DIM];
        assert!(CamadaMoeQ4k::nova(roteador, vec![a], 1, b, vec![0.0; DIM], DIM).is_err());
    }

    #[test]
    fn mutacao_no_compartilhado_aumenta_o_erro() {
        let (gabarito, motor) = montar();
        let mut lcg = Lcg::novo(0x7777_8888_9999_aaaa);
        let x: Vec<f32> = (0..DIM).map(|_| lcg.proximo() / 4.0).collect();
        let esperado = gabarito.aplicar(&x);
        let mut mutada = motor.clone();
        // Soma 0,25 à 1ª linha de pesos de verdade do especialista compartilhado (os mesmos
        // pesos em 4 bits que o gabarito usa) e refaz a matriz do motor.
        let c = &gabarito.compartilhado;
        let mut porta = c.porta.clone();
        for v in &mut porta[..DIM] {
            *v += 0.25;
        }
        mutada.compartilhado = EspecialistaQ4k::novo(
            MatrizQ4k::de_f32(&porta, INTERNO, DIM).unwrap(),
            MatrizQ4k::de_f32(&c.cima, INTERNO, DIM).unwrap(),
            MatrizQ4k::de_f32(&c.baixo, DIM, INTERNO).unwrap(),
        )
        .unwrap();
        let obtido = mutada.aplicar(&x).unwrap();
        let normal = erro_relativo(&motor.aplicar(&x).unwrap(), &esperado);
        let mutado = erro_relativo(&obtido, &esperado);
        assert!(mutado > 3.0 * normal, "normal {normal}, mutado {mutado}");
    }
}
