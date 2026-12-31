//! Memória de recompensa do roteador de modelos (F32.16).
//!
//! Ideia emprestada do KNNModelRouter do raven: cada tarefa vira um vetor barato
//! (palavras jogadas em caixas por hash) e o roteador olha as tarefas parecidas do
//! passado para escolher o modelo mais barato que costuma acertar. Abaixo da
//! confiança 0,6 ele se abstém e a escolha cai na ordem normal ("exploração"). De tempos em
//! tempos ele experimenta um modelo mais barato ainda sem histórico, e muda para ele se a nota
//! for igual.
//!
//! Persistência em JSONL: um `Caso` por linha, gravado por arquivo temporário + rename.

use std::io::Write;
use std::path::Path;

/// Tamanho do vetor de assinatura da tarefa.
pub const DIMENSOES: usize = 256;
/// Quantos casos parecidos (vizinhos) são olhados em cada escolha.
pub const VIZINHOS: usize = 8;
/// Menos vizinhos parecidos que isso não dá base: a escolha cai na exploração.
pub const VIZINHOS_MINIMOS: usize = 3;
/// Abaixo disso o roteador se abstém e devolve a escolha para a ordem normal.
pub const CONFIANCA_MINIMA: f32 = 0.6;
/// Janela de memória: passados deste limite, os casos mais antigos saem.
pub const LIMITE_CASOS: usize = 2000;
/// Folga de nota: um modelo mais barato vence se a nota esperada dele for >= melhor - FOLGA.
pub const FOLGA: f32 = 0.05;

/// Uma em cada quantas escolhas experimenta um modelo mais barato ainda pouco visto.
pub const PASSO_EXPLORACAO: usize = 8;

/// FNV-1a de 64 bits, escrito à mão para ser estável entre execuções.
fn fnv1a(texto: &str) -> u64 {
    const BASE: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIMO: u64 = 0x0000_0100_0000_01b3;
    let mut h = BASE;
    for byte in texto.as_bytes() {
        h ^= *byte as u64;
        h = h.wrapping_mul(PRIMO);
    }
    h
}

/// Vetor da tarefa: minúsculas, palavras = sequências alfanuméricas de 2+ letras,
/// cada palavra soma 1.0 em `hash(palavra) % DIMENSOES`, normalizado L2.
/// Texto sem palavras → vetor de zeros.
pub fn assinatura(texto: &str) -> Vec<f32> {
    let mut vetor = vec![0.0f32; DIMENSOES];
    let mut somar = |palavra: &str| {
        if palavra.chars().count() >= 2 {
            vetor[(fnv1a(palavra) % DIMENSOES as u64) as usize] += 1.0;
        }
    };
    let minusculo = texto.to_lowercase();
    for palavra in minusculo.split(|c: char| !c.is_alphanumeric()) {
        somar(palavra);
    }
    let norma = vetor.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norma > 0.0 {
        for x in vetor.iter_mut() {
            *x /= norma;
        }
    }
    vetor
}

/// Um caso do histórico: vetor da tarefa, modelo usado, nota obtida e custo da volta.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Caso {
    pub vetor: Vec<f32>,
    pub modelo: String,
    pub nota: f32,
    pub custo: Option<f64>,
}

/// De onde veio a escolha do roteador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fonte {
    Historico,
    Exploracao,
}

/// Resultado do roteador: `None` em modelo significa "me abstive".
#[derive(Debug, Clone, PartialEq)]
pub struct Escolha {
    pub modelo: Option<String>,
    pub confianca: f32,
    pub fonte: Fonte,
}

impl Escolha {
    fn exploracao(confianca: f32) -> Self {
        Escolha {
            modelo: None,
            confianca,
            fonte: Fonte::Exploracao,
        }
    }
}

/// Memória de casos passados, com limite de idade.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Memoria {
    casos: Vec<Caso>,
}

impl Memoria {
    pub fn nova() -> Self {
        Self::default()
    }

    /// Lê um JSONL (um Caso por linha). Arquivo ausente → memória vazia.
    /// Linha ruim (ou vetor de tamanho errado) é pulada.
    pub fn abrir(caminho: &Path) -> std::io::Result<Self> {
        let texto = match std::fs::read_to_string(caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut casos: Vec<Caso> = texto
            .lines()
            .filter_map(|l| serde_json::from_str::<Caso>(l.trim()).ok())
            .filter(|c| c.vetor.len() == DIMENSOES)
            .collect();
        if casos.len() > LIMITE_CASOS {
            casos.drain(0..casos.len() - LIMITE_CASOS);
        }
        Ok(Self { casos })
    }

    /// Grava o JSONL inteiro (arquivo temporário + rename, para nunca corromper).
    pub fn gravar(&self, caminho: &Path) -> std::io::Result<()> {
        if let Some(pasta) = caminho.parent() {
            if !pasta.as_os_str().is_empty() {
                std::fs::create_dir_all(pasta)?;
            }
        }
        let nome = caminho
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("memoria");
        let temporario = caminho.with_file_name(format!("{}.tmp.{}", nome, std::process::id()));
        let escrever = || -> std::io::Result<()> {
            let mut escritor = std::io::BufWriter::new(std::fs::File::create(&temporario)?);
            for caso in &self.casos {
                let linha = serde_json::to_string(caso)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
                writeln!(escritor, "{linha}")?;
            }
            escritor.flush()
        };
        let r = escrever().and_then(|()| std::fs::rename(&temporario, caminho));
        if r.is_err() {
            let _ = std::fs::remove_file(&temporario);
        }
        r
    }

    /// Guarda um caso; nota presa em 0..=1; passou do LIMITE_CASOS, tira os mais antigos.
    pub fn registrar(&mut self, vetor: Vec<f32>, modelo: &str, nota: f32, custo: Option<f64>) {
        if vetor.len() != DIMENSOES {
            return;
        }
        self.casos.push(Caso {
            vetor,
            modelo: modelo.to_string(),
            nota: if nota.is_nan() {
                0.0
            } else {
                nota.clamp(0.0, 1.0)
            },
            custo,
        });
        if self.casos.len() > LIMITE_CASOS {
            let sobra = self.casos.len() - LIMITE_CASOS;
            self.casos.drain(0..sobra);
        }
    }

    pub fn len(&self) -> usize {
        self.casos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.casos.is_empty()
    }

    /// Escolhe um candidato olhando os VIZINHOS casos mais parecidos. Uma em cada
    /// [`PASSO_EXPLORACAO`] escolhas vai para um modelo mais barato ainda pouco visto em tarefas
    /// assim; senão ele nunca teria histórico e o principal ficaria para sempre.
    /// Sem base (confiança < CONFIANCA_MINIMA ou menos de VIZINHOS_MINIMOS vizinhos) → Exploracao.
    pub fn escolher(&self, vetor: &[f32], candidatos: &[(String, Option<f64>)]) -> Escolha {
        if vetor.len() != DIMENSOES || vetor.iter().all(|x| *x == 0.0) {
            return Escolha::exploracao(0.0);
        }
        // Similaridade = produto escalar (vetores normalizados); ignora sim <= 0.
        let mut pareados: Vec<(&Caso, f32)> = self
            .casos
            .iter()
            .map(|c| {
                (
                    c,
                    c.vetor.iter().zip(vetor).map(|(a, b)| a * b).sum::<f32>(),
                )
            })
            .filter(|(_, s)| *s > 0.0)
            .collect();
        pareados.sort_by(|a, b| b.1.total_cmp(&a.1));
        let normal = Self::pelo_historico(&pareados, candidatos);
        if (self.casos.len() + 1).is_multiple_of(PASSO_EXPLORACAO) {
            let atual = normal
                .modelo
                .as_ref()
                .and_then(|m| candidatos.iter().find(|(nome, _)| nome == m))
                .or(candidatos.first());
            if let Some(modelo) = atual.and_then(|a| pouco_visto(&pareados, candidatos, a)) {
                return Escolha {
                    modelo: Some(modelo),
                    ..Escolha::exploracao(normal.confianca)
                };
            }
        }
        normal
    }

    /// O mais barato entre os que costumam acertar nos casos parecidos (`pareados`, do mais ao
    /// menos parecido).
    fn pelo_historico(pareados: &[(&Caso, f32)], candidatos: &[(String, Option<f64>)]) -> Escolha {
        let vizinhos = &pareados[..pareados.len().min(VIZINHOS)];
        if vizinhos.is_empty() {
            return Escolha::exploracao(0.0);
        }
        let confianca = vizinhos.iter().map(|(_, s)| *s).sum::<f32>() / vizinhos.len() as f32;
        if confianca < CONFIANCA_MINIMA || vizinhos.len() < VIZINHOS_MINIMOS {
            return Escolha::exploracao(confianca);
        }
        // Nota esperada de cada candidato pelos vizinhos dele (os do modelo mais usado não
        // escondem os do outro), ponderada pela similaridade.
        let mut esperadas: Vec<(f32, &str, f64)> = Vec::new();
        for (nome, custo) in candidatos {
            let dele: Vec<_> = parecidos(pareados, nome).take(VIZINHOS).collect();
            if dele.len() < VIZINHOS_MINIMOS {
                continue;
            }
            let peso: f32 = dele.iter().map(|(_, sim)| sim).sum();
            let soma: f32 = dele.iter().map(|(c, sim)| sim * c.nota).sum();
            esperadas.push((soma / peso, nome.as_str(), custo.unwrap_or(f64::INFINITY)));
        }
        let Some(topo) = esperadas.iter().map(|(n, _, _)| *n).reduce(f32::max) else {
            return Escolha::exploracao(confianca);
        };
        // Entre os que cabem na folga, o mais barato (empate: o primeiro da lista).
        let mut escolhido: Option<(&str, f64)> = None;
        for (nota, nome, custo) in &esperadas {
            if *nota >= topo - FOLGA && escolhido.is_none_or(|(_, mc)| *custo < mc) {
                escolhido = Some((nome, *custo));
            }
        }
        Escolha {
            modelo: escolhido.map(|(n, _)| n.to_string()),
            confianca,
            fonte: Fonte::Historico,
        }
    }
}

/// Os casos de `modelo` parecidos o bastante com a tarefa.
fn parecidos<'a>(
    pareados: &'a [(&'a Caso, f32)],
    modelo: &'a str,
) -> impl Iterator<Item = &'a (&'a Caso, f32)> {
    pareados
        .iter()
        .filter(move |(c, sim)| c.modelo == modelo && *sim >= CONFIANCA_MINIMA)
}

/// O candidato mais barato que `atual` com menos de [`VIZINHOS_MINIMOS`] casos parecidos (o
/// menos visto; empate: o mais barato). Sem custo conhecido não dá para dizer que é mais barato.
fn pouco_visto(
    pareados: &[(&Caso, f32)],
    candidatos: &[(String, Option<f64>)],
    atual: &(String, Option<f64>),
) -> Option<String> {
    let teto = atual.1?;
    candidatos
        .iter()
        .filter_map(|(nome, custo)| {
            let custo = custo.filter(|c| *c < teto)?;
            let vistos = parecidos(pareados, nome).count();
            (vistos < VIZINHOS_MINIMOS).then_some((vistos, custo, nome))
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, nome)| nome.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registrar_pares(
        memoria: &mut Memoria,
        texto: &str,
        repeticoes: usize,
        pares: &[(&str, f32)],
    ) {
        let vetor = assinatura(texto);
        for _ in 0..repeticoes {
            for (modelo, nota) in pares {
                memoria.registrar(vetor.clone(), modelo, *nota, None);
            }
        }
    }

    fn caminho_temporario(sufixo: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "zylos_recompensa_{}_{sufixo}_{nanos}.jsonl",
            std::process::id()
        ))
    }

    #[test]
    fn assinatura_estavel_e_normalizada() {
        let texto = "Resumir ESTE texto cUrto, repetindo palavras ao longo da frase";
        let um = assinatura(texto);
        let dois = assinatura(texto);
        assert_eq!(um, dois);
        assert_eq!(um.len(), DIMENSOES);
        let norma = um.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norma - 1.0).abs() < 1e-4, "norma = {norma}");
        let vazio = assinatura("");
        assert!(vazio.iter().all(|x| *x == 0.0));
        assert_eq!(vazio.len(), DIMENSOES);
    }

    #[test]
    fn historico_vazio_e_exploracao() {
        let memoria = Memoria::nova();
        assert!(memoria.is_empty());
        let escolha = memoria.escolher(
            &assinatura("resumir este texto curto"),
            &[("barato".to_string(), Some(0.001))],
        );
        assert_eq!(escolha.fonte, Fonte::Exploracao);
        assert_eq!(escolha.modelo, None);
        assert_eq!(escolha.confianca, 0.0);
    }

    #[test]
    fn escolhe_o_mais_barato_que_acerta() {
        let mut memoria = Memoria::nova();
        registrar_pares(
            &mut memoria,
            "resumir este texto curto",
            10,
            &[("barato", 1.0), ("caro", 1.0)],
        );
        let escolha = memoria.escolher(
            &assinatura("resumir este texto curto"),
            &[
                ("barato".to_string(), Some(0.001)),
                ("caro".to_string(), Some(0.01)),
            ],
        );
        assert_eq!(escolha.fonte, Fonte::Historico);
        assert_eq!(escolha.modelo.as_deref(), Some("barato"));
        assert!(escolha.confianca >= CONFIANCA_MINIMA);
    }

    /// Aceite de 23/12: 80 de 80 tarefas no modelo caro, porque a reserva nunca tinha histórico.
    fn oitenta_tarefas(nota_do_barato: f32) -> usize {
        let candidatos = [
            ("caro".to_string(), Some(0.01)),
            ("barato".to_string(), Some(0.001)),
        ];
        let mut memoria = Memoria::nova();
        (0..80)
            .filter(|_| {
                let vetor = assinatura("resumir este texto curto");
                let modelo = memoria.escolher(&vetor, &candidatos).modelo;
                let modelo = modelo.unwrap_or("caro".into());
                let nota = if modelo == "caro" {
                    1.0
                } else {
                    nota_do_barato
                };
                memoria.registrar(vetor, &modelo, nota, None);
                modelo == "barato"
            })
            .count()
    }

    #[test]
    fn experimenta_a_reserva_barata_e_migra_so_se_ela_acerta() {
        let acertou = oitenta_tarefas(1.0);
        assert!(acertou > 50, "barato em {acertou} de 80");
        let errou = oitenta_tarefas(0.0);
        assert_eq!(errou, VIZINHOS_MINIMOS, "só as experiências");
    }

    #[test]
    fn so_experimenta_quem_e_comprovadamente_mais_barato() {
        let mut memoria = Memoria::nova();
        let texto = "resumir este texto curto";
        registrar_pares(&mut memoria, texto, PASSO_EXPLORACAO - 1, &[("atual", 1.0)]);
        for outro in [None, Some(0.02)] {
            let escolha = memoria.escolher(
                &assinatura(texto),
                &[("atual".into(), Some(0.01)), ("outro".into(), outro)],
            );
            assert_eq!(escolha.modelo.as_deref(), Some("atual"));
        }
    }

    #[test]
    fn qualidade_vence_custo() {
        let mut memoria = Memoria::nova();
        registrar_pares(
            &mut memoria,
            "resumir este texto curto",
            10,
            &[("barato", 0.0), ("caro", 1.0)],
        );
        let escolha = memoria.escolher(
            &assinatura("resumir este texto curto"),
            &[
                ("barato".to_string(), Some(0.001)),
                ("caro".to_string(), Some(0.01)),
            ],
        );
        assert_eq!(escolha.fonte, Fonte::Historico);
        assert_eq!(escolha.modelo.as_deref(), Some("caro"));
    }

    #[test]
    fn tarefa_diferente_abstem() {
        let mut memoria = Memoria::nova();
        registrar_pares(
            &mut memoria,
            "resumir este texto curto",
            10,
            &[("barato", 1.0)],
        );
        let escolha = memoria.escolher(
            &assinatura("compilar projeto rust com cargo"),
            &[
                ("barato".to_string(), Some(0.001)),
                ("caro".to_string(), Some(0.01)),
            ],
        );
        assert_eq!(escolha.fonte, Fonte::Exploracao);
        assert_eq!(escolha.modelo, None);
        let vazia = memoria.escolher(&[0.0f32; DIMENSOES], &[("barato".to_string(), Some(0.001))]);
        assert_eq!(vazia.fonte, Fonte::Exploracao);
        assert_eq!(vazia.confianca, 0.0);
    }

    #[test]
    fn limite_tira_os_antigos() {
        let mut memoria = Memoria::nova();
        for i in 0..LIMITE_CASOS + 5 {
            memoria.registrar(
                assinatura(&format!("caso de numero {i}")),
                "barato",
                0.5,
                None,
            );
        }
        assert_eq!(memoria.len(), LIMITE_CASOS);
    }

    #[test]
    fn grava_e_abre() {
        let caminho = caminho_temporario("gravar");
        let mut memoria = Memoria::nova();
        for texto in [
            "resumir este texto curto",
            "escrever codigo rust",
            "traduzir esta frase",
        ] {
            memoria.registrar(assinatura(texto), "barato", 0.9, Some(0.002));
        }
        memoria.gravar(&caminho).unwrap();
        let lido = Memoria::abrir(&caminho).unwrap();
        let _ = std::fs::remove_file(&caminho);
        assert_eq!(lido, memoria);
    }

    #[test]
    fn arquivo_ausente_e_vazio() {
        let caminho = caminho_temporario("ausente");
        let memoria = Memoria::abrir(&caminho).unwrap();
        assert!(memoria.is_empty());
    }
}
