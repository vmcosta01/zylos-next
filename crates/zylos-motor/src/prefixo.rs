//! Começo de texto compartilhado entre conversas (pontos de parada do prefixo).
//!
//! Os agentes do zylos começam as conversas com o mesmo texto de instruções. Em vez de
//! reler esse começo a cada conversa, o motor guarda "pontos de parada": o estado inteiro
//! da conversa (GDN, convolução, PLE, cache KV e índice do QSA) depois de ler um pedaço do
//! texto. Uma conversa nova procura o ponto mais fundo cujo texto é começo exato do seu,
//! retoma dali e só lê o resto.
//!
//! Um ponto custa uns 60 MB de estado do GDN no Qwen4, mais o cache KV, cujas páginas
//! fechadas são divididas com os outros pontos e com as conversas. Por isso os pontos são
//! poucos e ficam onde servem ([`CachePrefixo::paradas`]).
//!
//! Regras:
//! - um ponto só vale para o começo **exato** (as mesmas palavras, na mesma ordem),
//!   porque o estado do GDN depende de todo o texto anterior;
//! - um ponto só serve ao dono dele (perfil, cliente): um começo igual de outro dono é
//!   lido de novo;
//! - sobra sempre pelo menos 1 palavra para ler, para a conversa ter os logits do fim;
//! - os pontos do meio de um texto só entram em múltiplos de `passo`; o do fim de uma
//!   resposta entra onde ela acabou, para a próxima pergunta não reler a resposta, e há um
//!   só por conversa;
//! - acima do teto de bytes, sai o ponto usado há mais tempo, nunca o que acabou de entrar.
//!
//! Ideia do `prefix_cache.cuh` do qwen4_fast (Apache-2.0) e da árvore de prefixos do
//! SGLang (Apache-2.0), escrita do zero.

use std::collections::{HashSet, VecDeque};
use std::ops::Range;
use std::sync::Arc;

use crate::leitura::{self, FimDaLeitura, Opcoes};
use crate::paginas::Paginas;
use crate::passada::ErroPassada;
use crate::tronco::{EstadoMotor, ModeloMotor};

/// Os pontos ficam em múltiplos disto, em palavras.
pub const PASSO_PADRAO: usize = 64;
/// Num texto longo, um ponto a cada tantas palavras.
pub const ESPACO_PADRAO: usize = 4096;
/// Quantos textos lidos são lembrados (só as palavras) para achar os começos comuns.
const LEMBRADOS: usize = 64;

/// Um ponto de parada: o texto lido até ali e o estado da conversa naquele ponto.
pub(crate) struct Ponto {
    pub(crate) dono: String,
    pub(crate) tokens: Vec<u32>,
    pub(crate) estado: EstadoMotor,
    uso: u64,
    /// Fica no fim de uma resposta, à espera da próxima pergunta.
    fim_de_resposta: bool,
    /// Nome da conversa, quando ela pode ir para o SSD.
    pub(crate) conversa: Option<String>,
    /// O SSD já tem este ponto.
    pub(crate) no_ssd: bool,
}

/// De quem é o estado no fim de uma resposta.
#[derive(Debug, Clone, Default)]
pub struct Fim {
    /// Nome da conversa, quando ela pode ir para o SSD.
    pub conversa: Option<String>,
    /// O estado acabou de vir do SSD.
    pub no_ssd: bool,
}

/// Cache de pontos de parada do começo das conversas.
pub struct CachePrefixo {
    passo: usize,
    espaco: usize,
    teto_bytes: usize,
    pontos: Vec<Ponto>,
    /// Dono e texto, do mais antigo para o mais novo.
    lembrados: VecDeque<(String, Vec<u32>)>,
    relogio: u64,
    /// Fins de resposta que o teto tirou, à espera de `tirados`.
    tirados: Vec<Ponto>,
}

/// Bytes de vários estados, com cada página dividida entre eles contada uma vez só.
pub fn bytes_dos_estados<'a>(estados: impl IntoIterator<Item = &'a EstadoMotor>) -> usize {
    let mut vistas = HashSet::new();
    let mut f32s = 0;
    let mut posicoes = 0;
    let mut contar = |paginas: &Paginas| -> usize {
        let novas = paginas
            .cheias()
            .iter()
            .filter(|p| vistas.insert(Arc::as_ptr(p).cast::<f32>()));
        novas.map(|p| p.len()).sum::<usize>() + paginas.fim().len()
    };
    for e in estados {
        for g in e.gdn.iter().flatten() {
            f32s += g.conv().len() + g.s().len();
        }
        for kv in e.kv.iter().flatten() {
            let (k, v) = kv.paginas();
            let (indice, _) = kv.indexador();
            f32s += contar(k) + contar(v) + contar(indice.paginas()) + indice.blocos().len();
            posicoes += indice.posicoes().len();
        }
        for p in e.ple.iter().flatten() {
            f32s += p.historico.len();
        }
    }
    f32s * size_of::<f32>() + posicoes * size_of::<usize>()
}

impl CachePrefixo {
    /// Cria um cache vazio, com pontos em múltiplos de `passo`, um a cada `espaco`
    /// palavras de um texto longo, até `teto_bytes`.
    ///
    /// `espaco` tem de ser múltiplo de `passo`, e nenhum dos dois pode ser zero.
    pub fn novo(passo: usize, espaco: usize, teto_bytes: usize) -> Result<Self, ErroPassada> {
        if passo == 0 || espaco == 0 || !espaco.is_multiple_of(passo) {
            return Err(ErroPassada::Tamanho {
                esperado: passo.max(1),
                recebido: espaco,
            });
        }
        Ok(Self {
            passo,
            espaco,
            teto_bytes,
            pontos: Vec::new(),
            lembrados: VecDeque::new(),
            relogio: 0,
            tirados: Vec::new(),
        })
    }

    /// Quantos pontos estão guardados.
    pub fn len(&self) -> usize {
        self.pontos.len()
    }

    /// `true` quando não há ponto guardado.
    pub fn is_empty(&self) -> bool {
        self.pontos.is_empty()
    }

    /// Bytes ocupados pelos pontos guardados.
    pub fn bytes(&self) -> usize {
        let palavras: usize = self.pontos.iter().map(|p| p.tokens.len()).sum();
        bytes_dos_estados(self.pontos.iter().map(|p| &p.estado)) + palavras * size_of::<u32>()
    }

    /// Esquece tudo (por exemplo, ao trocar de modelo).
    pub fn limpar(&mut self) {
        self.pontos.clear();
        self.tirados.clear();
        self.lembrados.clear();
    }

    /// Esquece tudo de um dono. É o que tira da memória o texto de uma conversa apagada.
    pub fn esquecer(&mut self, dono: &str) {
        self.pontos.retain(|p| p.dono != dono);
        self.tirados.retain(|p| p.dono != dono);
        self.lembrados.retain(|(de, _)| de != dono);
    }

    fn tique(&mut self) -> u64 {
        self.relogio = self.relogio.saturating_add(1);
        self.relogio
    }

    /// Onde a leitura de `prompt`, retomada em `inicio`, deve parar para guardar um
    /// ponto, em ordem:
    ///
    /// 1. onde ele se separa de cada texto lembrado do mesmo dono (o fim das instruções comuns);
    /// 2. a cada `espaco` palavras, para um texto longo que mude no meio;
    /// 3. no último múltiplo de `passo` antes do fim, para continuar a conversa.
    pub fn paradas(&self, dono: &str, prompt: &[u32], inicio: usize) -> Vec<usize> {
        let Some(limite) = prompt.len().checked_sub(1) else {
            return Vec::new();
        };
        let mut paradas: Vec<usize> = self
            .lembrados
            .iter()
            .filter(|(de, _)| de == dono)
            .map(|(_, texto)| comeco_igual(texto, prompt).min(limite))
            .chain([limite])
            .map(|n| n - n % self.passo)
            .chain((self.espaco..=limite).step_by(self.espaco))
            .filter(|&n| n > inicio)
            .collect();
        paradas.sort_unstable();
        paradas.dedup();
        paradas
    }

    /// Lembra o texto; os repetidos só voltam a ser os mais novos.
    fn lembrar(&mut self, dono: &str, prompt: &[u32]) {
        self.lembrados
            .retain(|(de, texto)| de != dono || texto != prompt);
        if self.lembrados.len() == LEMBRADOS {
            self.lembrados.pop_front();
        }
        self.lembrados
            .push_back((dono.to_string(), prompt.to_vec()));
    }

    /// Guarda o estado `e` depois de ler `tokens`, se `tokens.len()` for múltiplo do
    /// passo (e não zero). Devolve `true` se guardou.
    ///
    /// Um ponto do mesmo dono e texto é trocado pelo novo. Se o ponto sozinho passa do teto,
    /// não é guardado. Depois, sai o ponto usado há mais tempo até caber no teto.
    pub fn guardar(&mut self, dono: &str, tokens: &[u32], e: &EstadoMotor) -> bool {
        tokens.len().is_multiple_of(self.passo) && self.por(dono, tokens, e, None)
    }

    /// Guarda o estado no fim de uma resposta, no lugar do fim anterior da mesma conversa.
    /// Devolve `true` se guardou.
    pub fn guardar_fim(&mut self, dono: &str, tokens: &[u32], e: &EstadoMotor, fim: Fim) -> bool {
        // O fim de outra conversa com o mesmo começo fica: ela ainda pode continuar.
        self.pontos.retain(|p| {
            let mesma = p.conversa.is_none() || p.conversa == fim.conversa;
            !(p.fim_de_resposta && mesma && p.dono == dono && tokens.starts_with(&p.tokens))
        });
        self.por(dono, tokens, e, Some(fim))
    }

    fn por(&mut self, dono: &str, tokens: &[u32], e: &EstadoMotor, fim: Option<Fim>) -> bool {
        if tokens.is_empty() {
            return false;
        }
        let uso = self.tique();
        let fim_de_resposta = fim.is_some();
        let Fim { conversa, no_ssd } = fim.unwrap_or_default();
        let ponto = Ponto {
            dono: dono.to_string(),
            tokens: tokens.to_vec(),
            estado: e.clone(),
            uso,
            fim_de_resposta,
            conversa,
            no_ssd,
        };
        if bytes_dos_estados([e]) + size_of_val(tokens) > self.teto_bytes {
            self.tirar(ponto);
            return false;
        }
        let repetidos: Vec<Ponto> = self
            .pontos
            .extract_if(.., |p| p.dono == dono && p.tokens == tokens)
            .collect();
        for repetido in repetidos {
            if repetido.conversa != ponto.conversa {
                self.tirar(repetido);
            }
        }
        self.pontos.push(ponto);
        // O recém-guardado tem o uso mais novo, então nunca é o que sai.
        while self.pontos.len() > 1 && self.bytes() > self.teto_bytes {
            if let Some(i) = (0..self.pontos.len()).min_by_key(|&i| self.pontos[i].uso) {
                let saiu = self.pontos.swap_remove(i);
                self.tirar(saiu);
            }
        }
        true
    }

    fn tirar(&mut self, ponto: Ponto) {
        if ponto.conversa.is_some() && !ponto.no_ssd {
            self.tirados.push(ponto);
        }
    }

    /// Entrega os fins de resposta com conversa que saíram da RAM sem ir para o SSD.
    pub(crate) fn tirados(&mut self) -> Vec<Ponto> {
        std::mem::take(&mut self.tirados)
    }

    /// Os pontos guardados.
    pub(crate) fn pontos_mut(&mut self) -> impl Iterator<Item = &mut Ponto> {
        self.pontos.iter_mut()
    }

    /// Quantas palavras de `novos` o ponto mais fundo do dono cobre.
    pub(crate) fn cobre(&self, dono: &str, novos: &[u32]) -> usize {
        self.mais_fundo(dono, novos)
            .map_or(0, |i| self.pontos[i].tokens.len())
    }

    fn mais_fundo(&self, dono: &str, novos: &[u32]) -> Option<usize> {
        self.pontos
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.dono == dono && p.tokens.len() < novos.len() && novos.starts_with(&p.tokens)
            })
            .max_by_key(|(_, p)| p.tokens.len())
            .map(|(i, _)| i)
    }

    /// Procura o ponto mais fundo do dono cujo texto é começo exato de `novos`, deixando pelo
    /// menos 1 palavra para ler. Devolve quantas palavras ele cobre e uma cópia do estado.
    pub fn buscar(&mut self, dono: &str, novos: &[u32]) -> Option<(usize, EstadoMotor)> {
        let melhor = self.mais_fundo(dono, novos)?;
        let uso = self.tique();
        let ponto = &mut self.pontos[melhor];
        ponto.uso = uso;
        Some((ponto.tokens.len(), ponto.estado.clone()))
    }
}

/// Quantas palavras do começo os dois textos têm iguais.
fn comeco_igual(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// A leitura de um pedido, que pode ser feita em partes.
pub(crate) struct Leitura {
    /// De quem são os pontos guardados no caminho; sem dono, nada é guardado.
    dono: Option<String>,
    prompt: Vec<u32>,
    estado: EstadoMotor,
    lidas: usize,
    reaproveitadas: usize,
    /// Onde ainda guardar um ponto, em ordem.
    paradas: VecDeque<usize>,
}

impl Leitura {
    /// Estado da leitura em andamento (para trazê-lo da placa antes de soltá-la).
    pub(crate) fn estado_mut(&mut self) -> &mut EstadoMotor {
        &mut self.estado
    }

    /// Começa a ler `prompt`, retomando do ponto mais fundo do dono que serve. `molde` é um
    /// estado zerado do modelo.
    pub(crate) fn abrir(
        molde: &EstadoMotor,
        cache: &mut CachePrefixo,
        dono: Option<&str>,
        prompt: &[u32],
    ) -> Self {
        let (inicio, estado) = dono
            .and_then(|dono| cache.buscar(dono, prompt))
            .unwrap_or_else(|| (0, molde.clone()));
        let paradas = dono.map(|dono| cache.paradas(dono, prompt, inicio));
        Self {
            dono: dono.map(str::to_string),
            prompt: prompt.to_vec(),
            estado,
            lidas: inicio,
            reaproveitadas: inicio,
            paradas: paradas.into_iter().flatten().collect(),
        }
    }

    /// Lê até `max` palavras (pelo menos 1). Devolve o fim da leitura quando ela acaba.
    ///
    /// `ples` dá a entrada PLE de cada palavra de um trecho do prompt.
    pub(crate) fn continuar<E: From<ErroPassada>>(
        &mut self,
        m: &ModeloMotor,
        cache: &mut CachePrefixo,
        mut ples: impl FnMut(Range<usize>) -> Result<Vec<Option<Vec<f32>>>, E>,
        max: usize,
        opcoes: Opcoes,
    ) -> Result<Option<FimDaLeitura>, E> {
        let total = self.prompt.len();
        let parada = self.paradas.front().copied();
        let ate = parada
            .unwrap_or(total)
            .min(self.lidas.saturating_add(max.max(1)));
        let trecho = self.lidas..ate;
        let tokens: Vec<usize> = self.prompt[trecho.clone()]
            .iter()
            .map(|&t| t as usize)
            .collect();
        let embs = ples(trecho)?;
        let embs: Vec<Option<&[f32]>> = embs.iter().map(Option::as_deref).collect();
        let fim = leitura::ler(m, &mut self.estado, &tokens, self.lidas, &embs, opcoes)?;
        self.lidas = ate;
        if parada == Some(ate) {
            self.paradas.pop_front();
            if let Some(dono) = &self.dono {
                cache.guardar(dono, &self.prompt[..ate], &self.estado);
            }
        }
        // As paradas ficam antes do fim, então a última parte nunca é uma delas.
        if ate < total {
            return Ok(None);
        }
        if let Some(dono) = &self.dono {
            cache.lembrar(dono, &self.prompt);
        }
        Ok(Some(fim))
    }

    /// Não guarda mais nada para `dono`.
    pub(crate) fn esquecer(&mut self, dono: &str) {
        if self.dono.as_deref() == Some(dono) {
            self.dono = None;
        }
    }

    /// Palavras do pedido que já estão no estado.
    pub(crate) fn lidas(&self) -> usize {
        self.lidas
    }

    /// O estado, as palavras lidas e quantas vieram do cache.
    pub(crate) fn fechar(self) -> (EstadoMotor, Vec<u32>, usize) {
        (self.estado, self.prompt, self.reaproveitadas)
    }
}

// peça solta: leitura de uma vez só, para os testes e a medição; o servidor lê em partes com `Leitura`
/// Lê `prompt` numa conversa nova usando o cache: retoma do ponto mais fundo que serve,
/// lê o resto em blocos e guarda um ponto em cada parada.
///
/// `ples` dá a entrada PLE de cada palavra de um trecho do prompt. Só é chamada para o que
/// falta ler, um trecho por vez, porque num texto longo ela vem do disco e não cabe toda na
/// memória com folga. Devolve o estado depois do prompt, o fim
/// da leitura e quantas palavras vieram do cache. `molde` é um estado zerado do modelo
/// (usado quando nenhum ponto serve). O resultado é idêntico, bit a bit, ao de ler o
/// prompt inteiro do zero.
pub fn ler_com_prefixo<E: From<ErroPassada>>(
    m: &ModeloMotor,
    molde: &EstadoMotor,
    cache: &mut CachePrefixo,
    dono: &str,
    prompt: &[u32],
    mut ples: impl FnMut(Range<usize>) -> Result<Vec<Option<Vec<f32>>>, E>,
    opcoes: Opcoes,
) -> Result<(EstadoMotor, FimDaLeitura, usize), E> {
    let mut leitura = Leitura::abrir(molde, cache, Some(dono), prompt);
    let fim = loop {
        if let Some(fim) = leitura.continuar(m, cache, &mut ples, usize::MAX, opcoes)? {
            break fim;
        }
    };
    let (estado, _, reaproveitadas) = leitura.fechar();
    Ok((estado, fim, reaproveitadas))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::leitura::testes::{bits, bits_do_estado, modelo_com_qsa, ples, refs};
    use crate::tronco::passo;

    const DONO: &str = "dono";
    const OPCOES: Opcoes = Opcoes {
        bloco: 3,
        tarefas: 2,
    };
    type Ples = Result<Vec<Option<Vec<f32>>>, ErroPassada>;

    fn trechos<'a>(ples: &'a [Option<&[f32]>]) -> impl FnMut(Range<usize>) -> Ples + 'a {
        |trecho| {
            Ok(ples[trecho]
                .iter()
                .map(|p| p.map(<[f32]>::to_vec))
                .collect())
        }
    }

    fn do_zero(
        m: &ModeloMotor,
        prompt: &[u32],
        ples: &[Option<&[f32]>],
    ) -> (EstadoMotor, Vec<u32>) {
        let mut e = EstadoMotor::novo(m);
        let mut logits = Vec::new();
        for (pos, &t) in prompt.iter().enumerate() {
            logits = bits(&passo(m, &mut e, t as usize, pos, ples[pos]).unwrap().logits);
        }
        (e, logits)
    }

    fn tamanhos(cache: &CachePrefixo) -> Vec<usize> {
        let mut t: Vec<usize> = cache.pontos.iter().map(|p| p.tokens.len()).collect();
        t.sort_unstable();
        t
    }

    #[test]
    fn terceira_conversa_retoma_do_fim_das_instrucoes_comuns() {
        let m = modelo_com_qsa();
        let molde = EstadoMotor::novo(&m);
        let ples = ples(16);
        let ples = refs(&ples);
        let mut cache = CachePrefixo::novo(2, 100, usize::MAX).unwrap();
        let instrucoes: Vec<u32> = (0..10).map(|i| (i * 5 + 1) % 60).collect();
        let conversas = [vec![40, 2, 9, 11, 7], vec![33, 12, 8], vec![21, 5, 30, 31]];
        let mut vieram_do_cache = Vec::new();
        for fim in conversas {
            let prompt = [instrucoes.clone(), fim].concat();
            let embs = &ples[..prompt.len()];
            let (mut e, lido, inicio) =
                ler_com_prefixo(&m, &molde, &mut cache, DONO, &prompt, trechos(embs), OPCOES)
                    .unwrap();
            let (mut referencia, logits) = do_zero(&m, &prompt, embs);
            assert_eq!(bits(&lido.logits), logits);
            assert_eq!(bits_do_estado(&e), bits_do_estado(&referencia));
            // E continua igual depois de retomada.
            let pos = prompt.len();
            let x = passo(&m, &mut e, 7, pos, ples[pos]).unwrap();
            let y = passo(&m, &mut referencia, 7, pos, ples[pos]).unwrap();
            assert_eq!(bits(&x.logits), bits(&y.logits));
            vieram_do_cache.push(inicio);
        }
        // A primeira só deixou um ponto no fim dela (14). A segunda descobriu que as 10
        // primeiras são comuns e deixou o ponto que a terceira usa.
        assert_eq!(vieram_do_cache, [0, 0, 10]);
        assert_eq!(tamanhos(&cache), [10, 12, 12, 14]);
    }

    #[test]
    fn paradas_so_onde_servem() {
        let mut cache = CachePrefixo::novo(2, 6, usize::MAX).unwrap();
        let prompt: Vec<u32> = (0..15).collect();
        assert_eq!(cache.paradas(DONO, &prompt, 0), [6, 12, 14]);
        // Separa-se na palavra 9, que vira 8; e um texto que não tem nada igual.
        cache.lembrar(DONO, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 50, 51]);
        cache.lembrar(DONO, &[50, 51]);
        assert_eq!(cache.paradas(DONO, &prompt, 0), [6, 8, 12, 14]);
        assert_eq!(cache.paradas(DONO, &prompt, 8), [12, 14]);
        // Sobra sempre uma palavra: num texto de 12, a última parada é a 10.
        assert_eq!(cache.paradas(DONO, &prompt[..12], 0), [6, 8, 10]);
        assert_eq!(cache.paradas(DONO, &prompt[..2], 0), [0usize; 0]);
        assert_eq!(cache.paradas(DONO, &[], 0), [0usize; 0]);
    }

    #[test]
    fn so_o_comeco_exato_serve_e_sobra_uma_palavra() {
        let m = modelo_com_qsa();
        let molde = EstadoMotor::novo(&m);
        let mut cache = CachePrefixo::novo(4, 4, usize::MAX).unwrap();
        assert!(cache.guardar(DONO, &[1, 2, 3, 4], &molde));
        assert!(cache.guardar(DONO, &[1, 2, 3, 4, 5, 6, 7, 8], &molde));
        assert!(cache.buscar(DONO, &[9, 2, 3, 4, 5]).is_none());
        // O texto idêntico ao ponto de 8 não pode usar o ponto de 8.
        let achado = |r: Option<(usize, EstadoMotor)>| r.map(|(n, _)| n);
        assert_eq!(
            achado(cache.buscar(DONO, &[1, 2, 3, 4, 5, 6, 7, 8])),
            Some(4)
        );
        assert_eq!(
            achado(cache.buscar(DONO, &[1, 2, 3, 4, 5, 6, 7, 8, 9])),
            Some(8)
        );
        assert!(!cache.guardar(DONO, &[1, 2, 3], &molde));
        assert!(!cache.guardar(DONO, &[], &molde));
        for (passo, espaco) in [(0, 4), (4, 0), (4, 6)] {
            assert!(CachePrefixo::novo(passo, espaco, 10).is_err());
        }
        assert!(ler_com_prefixo(&m, &molde, &mut cache, DONO, &[], trechos(&[]), OPCOES).is_err());
        // Entradas PLE a menos do que as palavras do trecho.
        let faltando = |_| -> Ples { Ok(vec![None]) };
        assert!(ler_com_prefixo(&m, &molde, &mut cache, DONO, &[1, 2], faltando, OPCOES).is_err());
    }

    #[test]
    fn fim_da_resposta_entra_em_qualquer_tamanho_e_so_o_ultimo_fica() {
        let molde = EstadoMotor::novo(&modelo_com_qsa());
        let mut cache = CachePrefixo::novo(4, 4, usize::MAX).unwrap();
        assert!(cache.guardar(DONO, &[1, 2, 3, 4], &molde));
        assert!(cache.guardar_fim(DONO, &[1, 2, 3, 4, 5], &molde, Fim::default()));
        assert!(cache.guardar_fim(DONO, &[1, 2, 3, 4, 6, 7], &molde, Fim::default()));
        assert!(cache.guardar_fim("outro", &[1, 2, 3, 4, 5], &molde, Fim::default()));
        assert!(cache.guardar_fim(DONO, &[1, 2, 3, 4, 5, 8, 9], &molde, Fim::default()));
        // Saiu só o fim que a resposta nova continua: ficam o ponto do meio, a outra
        // conversa, o do outro dono e o novo.
        assert_eq!(tamanhos(&cache), [4, 5, 6, 7]);
        let achado = cache.buscar(DONO, &[1, 2, 3, 4, 5, 8, 9, 0]);
        assert_eq!(achado.map(|(n, _)| n), Some(7));
        assert!(!cache.guardar_fim(DONO, &[], &molde, Fim::default()));
    }

    #[test]
    fn so_fim_com_conversa_fora_do_ssd_e_entregue_ao_sair_da_ram() {
        let molde = EstadoMotor::novo(&modelo_com_qsa());
        // Cabe um ponto só.
        let teto = bytes_dos_estados([&molde]) + 16;
        let mut cache = CachePrefixo::novo(1, 4, teto).unwrap();
        let fim = |conversa: &str, no_ssd| Fim {
            conversa: Some(conversa.to_string()),
            no_ssd,
        };
        cache.guardar_fim(DONO, &[1], &molde, fim("a", false));
        cache.guardar_fim(DONO, &[2], &molde, fim("b", true));
        cache.guardar_fim(DONO, &[3], &molde, Fim::default());
        cache.guardar(DONO, &[4], &molde);
        cache.guardar(DONO, &[5], &molde);
        let nomes = |pontos: Vec<Ponto>| -> Vec<String> {
            pontos.into_iter().filter_map(|p| p.conversa).collect()
        };
        assert_eq!(nomes(cache.tirados()), ["a"]);
        assert!(cache.tirados().is_empty());
        // Um fim que sozinho não cabe na RAM também é entregue.
        let mut pequeno = CachePrefixo::novo(1, 4, 0).unwrap();
        assert!(!pequeno.guardar_fim(DONO, &[1], &molde, fim("c", false)));
        assert_eq!(nomes(pequeno.tirados()), ["c"]);
        // Esquecer o dono leva também o que ia para o SSD.
        pequeno.guardar_fim(DONO, &[1], &molde, fim("d", false));
        pequeno.esquecer(DONO);
        assert!(pequeno.tirados().is_empty());
    }

    #[test]
    fn teto_tira_o_usado_ha_mais_tempo_e_nunca_o_novo() {
        let m = modelo_com_qsa();
        let ples = ples(4);
        let (e4, _) = do_zero(&m, &[1, 2, 3, 4], &refs(&ples));
        let tamanho = bytes_dos_estados([&e4]) + 16;
        // Cabem 2 pontos de 4 palavras.
        let mut cache = CachePrefixo::novo(4, 4, 2 * tamanho + tamanho / 2).unwrap();
        assert!(cache.guardar(DONO, &[1, 2, 3, 4], &e4));
        assert!(cache.guardar(DONO, &[5, 6, 7, 8], &e4));
        // Usar o primeiro faz o segundo virar o mais antigo.
        assert!(cache.buscar(DONO, &[1, 2, 3, 4, 9]).is_some());
        assert!(cache.guardar(DONO, &[9, 9, 9, 9], &e4));
        assert!(cache.buscar(DONO, &[5, 6, 7, 8, 1]).is_none());
        assert!(cache.buscar(DONO, &[1, 2, 3, 4, 1]).is_some());
        assert!(cache.buscar(DONO, &[9, 9, 9, 9, 1]).is_some());
        assert_eq!(cache.bytes(), 2 * tamanho);
        // O mesmo texto guardado de novo troca o ponto, não duplica.
        assert!(cache.guardar(DONO, &[9, 9, 9, 9], &e4));
        assert_eq!(cache.len(), 2);
        cache.limpar();
        assert!(cache.is_empty());
        // Um ponto que sozinho passa do teto não entra.
        let mut pequeno = CachePrefixo::novo(4, 4, tamanho - 1).unwrap();
        assert!(!pequeno.guardar(DONO, &[1, 2, 3, 4], &e4));
        assert!(pequeno.is_empty());
    }

    #[test]
    fn fim_de_uma_conversa_nao_apaga_o_de_outra_com_o_mesmo_comeco() {
        let m = modelo_com_qsa();
        let molde = EstadoMotor::novo(&m);
        let fim = |conversa: &str| Fim {
            conversa: Some(conversa.into()),
            no_ssd: false,
        };
        let mut cache = CachePrefixo::novo(2, 100, usize::MAX).unwrap();
        cache.guardar_fim(DONO, &[1, 2], &molde, fim("a"));
        cache.guardar_fim(DONO, &[1, 2, 3], &molde, fim("b"));
        cache.guardar_fim(DONO, &[1, 2, 3, 4], &molde, Fim::default());
        assert_eq!(cache.len(), 3);
        // Só um ponto fica com cada texto: o que é trocado sai para o SSD.
        cache.guardar_fim(DONO, &[1, 2], &molde, fim("c"));
        let tirados = cache.tirados();
        assert_eq!(tirados.len(), 1);
        assert_eq!(tirados[0].conversa.as_deref(), Some("a"));
        // A mesma conversa que cresce fica só com o último fim.
        cache.guardar_fim(DONO, &[1, 2, 9], &molde, fim("c"));
        assert_eq!(cache.len(), 3);
        assert!(cache.tirados().is_empty());
    }

    #[test]
    fn pagina_dividida_conta_uma_vez_so() {
        let m = modelo_com_qsa();
        let ples = ples(130);
        let tokens: Vec<u32> = (0..130).map(|i| (i * 7 + 3) % 60).collect();
        let (a, _) = do_zero(&m, &tokens, &refs(&ples));
        let mut b = a.clone();
        passo(&m, &mut b, 5, 130, Some(&ples[0])).unwrap();
        let paginas_de_a: usize =
            a.kv.iter()
                .flatten()
                .map(|kv| {
                    let (k, v) = kv.paginas();
                    let indice = kv.indexador().0.paginas();
                    (k.cheias()[0].len() + v.cheias()[0].len() + indice.cheias()[0].len()) * 4
                })
                .sum();
        assert!(paginas_de_a > 0);
        let sozinhos = bytes_dos_estados([&a]) + bytes_dos_estados([&b]);
        assert_eq!(bytes_dos_estados([&a, &b]), sozinhos - paginas_de_a);
    }

    #[test]
    fn comeco_igual_de_outro_dono_nao_serve() {
        let m = modelo_com_qsa();
        let molde = EstadoMotor::novo(&m);
        let mut cache = CachePrefixo::novo(2, 100, usize::MAX).unwrap();
        let texto: Vec<u32> = (0..9).collect();
        assert!(cache.guardar("a", &texto[..4], &molde));
        cache.lembrar("a", &texto[..5]);
        assert!(cache.buscar("b", &texto).is_none());
        // Nem o lugar em que os textos se separam conta para outro dono.
        assert_eq!(cache.paradas("a", &texto, 0), [4, 8]);
        assert_eq!(cache.paradas("b", &texto, 0), [8]);
        // O mesmo texto de dois donos são dois pontos, e esquecer um não mexe no outro.
        assert!(cache.guardar("b", &texto[..4], &molde));
        assert_eq!(cache.len(), 2);
        cache.lembrar("b", &texto[..5]);
        cache.esquecer("a");
        assert!(cache.buscar("a", &texto).is_none());
        assert_eq!(cache.paradas("a", &texto, 0), [8]);
        assert!(cache.buscar("b", &texto).is_some());
        assert_eq!(cache.paradas("b", &texto, 0), [4, 8]);
    }
}
