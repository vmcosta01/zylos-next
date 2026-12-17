//! F49.14: gravação da reunião com uma trilha por pessoa, alinhadas no tempo.
//!
//! O SFU entrega cada pacote de mídia como chegou (Opus no áudio; quadro VP8/VP9/H.264 no
//! vídeo). Cada pessoa vira uma trilha de áudio (`.opus`, Ogg Opus) e uma de vídeo (`.ivf`
//! para VP8/VP9, `.h264` em Annex B para H.264). O tempo de dentro de cada trilha vem do
//! relógio RTP (pausas de silêncio ficam no lugar certo); o `manifesto` diz quando cada
//! trilha começou, em ms desde o início da gravação, para tocar todas alinhadas.
//!
//! Só grava com o consentimento de todos (F49.5, `Salas::pode_gravar`) e só no modo SFU (na
//! malha P2P a mídia não passa pelo servidor). Os arquivos ficam soltos na pasta da sala,
//! junto das atas, e seguem o mesmo prazo de guarda (F49.13: por padrão, para sempre).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio::sync::mpsc::UnboundedReceiver;

/// Teto de uma gravação inteira, somadas as trilhas (padrão 4 GB).
pub const MAX_BYTES_PADRAO: u64 = 4 * 1024 * 1024 * 1024;
/// Teto de trilhas numa gravação (gente que entra e sai várias vezes).
pub const MAX_TRILHAS: usize = 64;

/// Que tipo de mídia é o pacote, com o codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    Opus,
    Vp8,
    Vp9,
    H264,
}

impl Codec {
    fn video(self) -> bool {
        !matches!(self, Codec::Opus)
    }

    fn extensao(self) -> &'static str {
        match self {
            Codec::Opus => "opus",
            Codec::Vp8 | Codec::Vp9 => "ivf",
            Codec::H264 => "h264",
        }
    }
}

/// Um pacote de mídia de alguém da sala, como o SFU recebeu.
#[derive(Debug, Clone)]
pub struct PacoteDeMidia {
    /// Id da pessoa na sala.
    pub pessoa: String,
    /// `None` = a pessoa saiu (fecha as trilhas dela).
    pub codec: Option<Codec>,
    /// Faixa de origem (mid + rid), para gravar uma só camada do simulcast.
    pub faixa: String,
    /// Tempo RTP estendido, na frequência do codec.
    pub tempo: u64,
    /// Frequência do relógio do codec (48000 no Opus, 90000 no vídeo).
    pub freq: u32,
    /// Quando chegou ao servidor.
    pub chegada: Instant,
    /// Carga: pacote Opus ou quadro de vídeo inteiro.
    pub dados: Arc<[u8]>,
    /// Quadro chave de vídeo (só nele a trilha troca de camada do simulcast).
    pub chave: bool,
}

/// Uma trilha no manifesto.
#[derive(Debug, Clone, Serialize)]
pub struct TrilhaNoManifesto {
    pub pessoa: String,
    pub nome: String,
    pub tipo: &'static str,
    pub codec: Codec,
    pub arquivo: String,
    /// Quando a trilha começou, em ms desde o início da gravação.
    pub inicio_ms: u64,
    /// Duração pelo relógio da mídia, em ms.
    pub duracao_ms: u64,
}

/// O manifesto da gravação (`gravacao-<data>.json`).
#[derive(Debug, Clone, Serialize)]
pub struct Manifesto {
    pub sala: String,
    pub inicio: DateTime<Utc>,
    pub fim: Option<DateTime<Utc>>,
    /// Parou antes por ter chegado ao teto de tamanho.
    pub cortada: bool,
    pub trilhas: Vec<TrilhaNoManifesto>,
}

/// Duração de um pacote Opus em amostras a 48 kHz, pelo cabeçalho (RFC 6716, 3.1).
pub fn amostras_opus(pacote: &[u8]) -> u64 {
    let Some(&toc) = pacote.first() else {
        return 0;
    };
    let config = toc >> 3;
    // Duração de um quadro em décimos de ms.
    let decimos: u64 = match config {
        0..=11 => [100, 200, 400, 600][usize::from(config % 4)],
        12..=15 => [100, 200][usize::from(config % 2)],
        _ => [25, 50, 100, 200][usize::from(config % 4)],
    };
    let quadros: u64 = match toc & 3 {
        0 => 1,
        1 | 2 => 2,
        _ => pacote.get(1).map_or(0, |b| u64::from(b & 0x3F)),
    };
    // 48 amostras por ms = 4,8 por décimo.
    (decimos * quadros * 48) / 10
}

/// CRC do Ogg (polinômio 0x04C11DB7, sem reflexão, começa em 0).
fn crc_ogg(dados: &[u8]) -> u32 {
    static TABELA: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = TABELA.get_or_init(|| {
        let mut t = [0u32; 256];
        for (i, v) in t.iter_mut().enumerate() {
            let mut r = (i as u32) << 24;
            for _ in 0..8 {
                r = if r & 0x8000_0000 != 0 {
                    (r << 1) ^ 0x04C1_1DB7
                } else {
                    r << 1
                };
            }
            *v = r;
        }
        t
    });
    dados.iter().fold(0u32, |crc, &b| {
        (crc << 8) ^ t[usize::from(((crc >> 24) as u8) ^ b)]
    })
}

/// Escreve um arquivo Ogg Opus, um pacote por página.
pub struct OggOpus<W: Write> {
    saida: W,
    serie: u32,
    pagina: u32,
}

impl<W: Write> OggOpus<W> {
    /// Abre com os cabeçalhos `OpusHead` (mono, 48 kHz) e `OpusTags`.
    pub fn novo(saida: W, serie: u32) -> std::io::Result<Self> {
        let mut o = Self {
            saida,
            serie,
            pagina: 0,
        };
        let mut head = b"OpusHead".to_vec();
        head.push(1); // versão
        head.push(1); // canais
        head.extend_from_slice(&0u16.to_le_bytes()); // pre-skip
        head.extend_from_slice(&48_000u32.to_le_bytes());
        head.extend_from_slice(&0i16.to_le_bytes()); // ganho
        head.push(0); // mapa de canais
        o.pagina_ogg(&head, 0, 0x02)?;
        let fornecedor = b"zylos";
        let mut tags = b"OpusTags".to_vec();
        tags.extend_from_slice(&(fornecedor.len() as u32).to_le_bytes());
        tags.extend_from_slice(fornecedor);
        tags.extend_from_slice(&0u32.to_le_bytes());
        o.pagina_ogg(&tags, 0, 0)?;
        Ok(o)
    }

    /// Um pacote Opus que termina na amostra `granulo` (a 48 kHz, desde o início da trilha).
    pub fn pacote(&mut self, opus: &[u8], granulo: u64) -> std::io::Result<()> {
        self.pagina_ogg(opus, granulo, 0)
    }

    /// Última página vazia marcando o fim da trilha.
    pub fn fechar(mut self, granulo: u64) -> std::io::Result<W> {
        self.pagina_ogg(&[], granulo, 0x04)?;
        self.saida.flush()?;
        Ok(self.saida)
    }

    fn pagina_ogg(&mut self, dados: &[u8], granulo: u64, tipo: u8) -> std::io::Result<()> {
        // Pacotes de até 255*255 bytes cabem numa página; Opus nunca chega perto.
        if dados.len() >= 255 * 255 {
            return Err(std::io::Error::other(
                "pacote grande demais para uma página Ogg",
            ));
        }
        // Página sem pacote (a do fim) não tem segmentos: um segmento 0 seria um pacote
        // Opus vazio, que os leitores recusam.
        let mut segmentos = vec![255u8; dados.len() / 255];
        if !dados.is_empty() {
            segmentos.push((dados.len() % 255) as u8);
        }
        let mut p = Vec::with_capacity(27 + segmentos.len() + dados.len());
        p.extend_from_slice(b"OggS");
        p.push(0);
        p.push(tipo);
        p.extend_from_slice(&granulo.to_le_bytes());
        p.extend_from_slice(&self.serie.to_le_bytes());
        p.extend_from_slice(&self.pagina.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes()); // CRC, preenchido abaixo
        p.push(segmentos.len() as u8);
        p.extend_from_slice(&segmentos);
        p.extend_from_slice(dados);
        let crc = crc_ogg(&p);
        p[22..26].copy_from_slice(&crc.to_le_bytes());
        self.pagina += 1;
        self.saida.write_all(&p)
    }
}

/// Escreve um arquivo IVF (VP8/VP9), com base de tempo de 1/90000 s.
pub struct Ivf<W: Write + Seek> {
    saida: W,
    quadros: u32,
    codec: Codec,
    /// Largura e altura do primeiro quadro chave VP8 (vão ao cabeçalho ao fechar).
    tamanho: Option<(u16, u16)>,
}

impl<W: Write + Seek> Ivf<W> {
    pub fn novo(mut saida: W, codec: Codec) -> std::io::Result<Self> {
        let fourcc = if codec == Codec::Vp9 {
            b"VP90"
        } else {
            b"VP80"
        };
        let mut h = Vec::with_capacity(32);
        h.extend_from_slice(b"DKIF");
        h.extend_from_slice(&0u16.to_le_bytes()); // versão
        h.extend_from_slice(&32u16.to_le_bytes()); // tamanho do cabeçalho
        h.extend_from_slice(fourcc);
        h.extend_from_slice(&0u16.to_le_bytes()); // largura: vem do próprio quadro
        h.extend_from_slice(&0u16.to_le_bytes()); // altura
        h.extend_from_slice(&90_000u32.to_le_bytes()); // denominador
        h.extend_from_slice(&1u32.to_le_bytes()); // numerador
        h.extend_from_slice(&0u32.to_le_bytes()); // quadros: preenchido ao fechar
        h.extend_from_slice(&0u32.to_le_bytes());
        saida.write_all(&h)?;
        Ok(Self {
            saida,
            quadros: 0,
            codec,
            tamanho: None,
        })
    }

    /// Um quadro no instante `tempo` (90 kHz, desde o início da trilha).
    pub fn quadro(&mut self, dados: &[u8], tempo: u64) -> std::io::Result<()> {
        let tamanho = u32::try_from(dados.len())
            .map_err(|_| std::io::Error::other("quadro grande demais"))?;
        self.saida.write_all(&tamanho.to_le_bytes())?;
        self.saida.write_all(&tempo.to_le_bytes())?;
        self.saida.write_all(dados)?;
        self.quadros += 1;
        // Quadro chave VP8 (RFC 6386, 9.1): código de início 9d 01 2a e, depois, largura e
        // altura em 14 bits.
        if self.tamanho.is_none()
            && self.codec == Codec::Vp8
            && dados.len() >= 10
            && dados[0] & 1 == 0
            && dados[3..6] == [0x9d, 0x01, 0x2a]
        {
            let l = u16::from_le_bytes([dados[6], dados[7]]) & 0x3FFF;
            let a = u16::from_le_bytes([dados[8], dados[9]]) & 0x3FFF;
            self.tamanho = Some((l, a));
        }
        Ok(())
    }

    pub fn fechar(mut self) -> std::io::Result<W> {
        if let Some((l, a)) = self.tamanho {
            self.saida.seek(SeekFrom::Start(12))?;
            self.saida.write_all(&l.to_le_bytes())?;
            self.saida.write_all(&a.to_le_bytes())?;
        }
        self.saida.seek(SeekFrom::Start(24))?;
        self.saida.write_all(&self.quadros.to_le_bytes())?;
        self.saida.seek(SeekFrom::End(0))?;
        self.saida.flush()?;
        Ok(self.saida)
    }
}

enum Escritor {
    Opus(OggOpus<BufWriter<File>>),
    Ivf(Ivf<BufWriter<File>>),
    /// H.264 em Annex B: o tempo de cada quadro não cabe no arquivo; fica só o início.
    Bruto(BufWriter<File>),
}

struct Trilha {
    no_manifesto: usize,
    faixa: String,
    codec: Codec,
    primeiro: u64,
    freq: u32,
    ultimo: u64,
    /// Quando o primeiro pacote chegou (para seguir o tempo ao trocar de camada).
    comeco: Instant,
    escritor: Escritor,
}

impl Trilha {
    fn por(&mut self, p: &PacoteDeMidia) -> std::io::Result<()> {
        // Tempo RTP que volta (reordenação) fica no último instante visto.
        let rel = p.tempo.saturating_sub(self.primeiro).max(self.ultimo);
        match &mut self.escritor {
            Escritor::Opus(o) => {
                let fim = rel + amostras_opus(&p.dados);
                o.pacote(&p.dados, fim)?;
                self.ultimo = fim;
            }
            Escritor::Ivf(v) => {
                v.quadro(&p.dados, rel)?;
                self.ultimo = rel;
            }
            Escritor::Bruto(b) => {
                b.write_all(&p.dados)?;
                self.ultimo = rel;
            }
        }
        Ok(())
    }

    fn duracao_ms(&self) -> u64 {
        self.ultimo * 1000 / u64::from(self.freq.max(1))
    }

    fn fechar(self) -> std::io::Result<()> {
        match self.escritor {
            Escritor::Opus(o) => o.fechar(self.ultimo).map(drop),
            Escritor::Ivf(v) => v.fechar().map(drop),
            Escritor::Bruto(mut b) => b.flush(),
        }
    }
}

/// Uma gravação em curso: recebe os pacotes e mantém as trilhas e o manifesto.
pub struct Gravacao {
    pasta: PathBuf,
    base: String,
    inicio: Instant,
    manifesto: Manifesto,
    /// (pessoa, é vídeo) → trilha aberta.
    abertas: HashMap<(String, bool), Trilha>,
    nomes: Box<dyn Fn(&str) -> String + Send>,
    bytes: u64,
    max_bytes: u64,
}

impl Gravacao {
    /// Começa uma gravação na `pasta` da sala. `nomes` dá o nome de exibição de cada id.
    pub fn nova(
        pasta: &Path,
        sala: &str,
        max_bytes: u64,
        nomes: Box<dyn Fn(&str) -> String + Send>,
    ) -> std::io::Result<Self> {
        std::fs::create_dir_all(pasta)?;
        let agora = Utc::now();
        let g = Self {
            pasta: pasta.to_path_buf(),
            base: format!("gravacao-{}", agora.format("%Y%m%dT%H%M%S%.3fZ")),
            inicio: Instant::now(),
            manifesto: Manifesto {
                sala: sala.to_string(),
                inicio: agora,
                fim: None,
                cortada: false,
                trilhas: Vec::new(),
            },
            abertas: HashMap::new(),
            nomes,
            bytes: 0,
            max_bytes,
        };
        g.gravar_manifesto()?;
        Ok(g)
    }

    /// Caminho do manifesto.
    pub fn arquivo_manifesto(&self) -> PathBuf {
        self.pasta.join(format!("{}.json", self.base))
    }

    /// Põe um pacote na trilha da pessoa (abre a trilha no primeiro).
    pub fn por(&mut self, p: &PacoteDeMidia) -> std::io::Result<()> {
        let Some(codec) = p.codec else {
            self.fechar_da_pessoa(&p.pessoa);
            return self.gravar_manifesto();
        };
        if self.manifesto.cortada || p.dados.is_empty() {
            return Ok(());
        }
        let tamanho = p.dados.len() as u64;
        if self.bytes + tamanho > self.max_bytes {
            tracing::warn!(sala = %self.manifesto.sala, "gravação chegou ao teto de tamanho; parou");
            self.manifesto.cortada = true;
            self.fechar_todas();
            return self.gravar_manifesto();
        }
        let chave = (p.pessoa.clone(), codec.video());
        if !self.abertas.contains_key(&chave) {
            if self.manifesto.trilhas.len() >= MAX_TRILHAS {
                return Ok(());
            }
            let trilha = self.abrir(p, codec)?;
            self.abertas.insert(chave.clone(), trilha);
            self.gravar_manifesto()?;
        }
        let Some(t) = self.abertas.get_mut(&chave) else {
            return Ok(());
        };
        // Um só codec por trilha. A camada do simulcast pode mudar (o navegador deixa de
        // mandar a escolhida quando a banda cai), mas só num quadro chave; o relógio RTP da
        // camada nova é outro, então o tempo segue pela chegada.
        if t.codec != codec {
            return Ok(());
        }
        if t.faixa != p.faixa {
            if !p.chave {
                return Ok(());
            }
            let decorrido = p.chegada.saturating_duration_since(t.comeco);
            let ticks = decorrido.as_micros() as u64 * u64::from(t.freq) / 1_000_000;
            t.faixa = p.faixa.clone();
            t.primeiro = p.tempo.saturating_sub(ticks.max(t.ultimo));
        }
        if let Err(e) = t.por(p) {
            // Disco cheio ou arquivo perdido: para a gravação inteira em vez de tentar de
            // novo a cada pacote.
            tracing::warn!(sala = %self.manifesto.sala, "gravação parou: {e}");
            self.manifesto.cortada = true;
            self.fechar_todas();
            return self.gravar_manifesto();
        }
        self.bytes += tamanho;
        let (i, d) = (t.no_manifesto, t.duracao_ms());
        self.manifesto.trilhas[i].duracao_ms = d;
        Ok(())
    }

    fn abrir(&mut self, p: &PacoteDeMidia, codec: Codec) -> std::io::Result<Trilha> {
        let n = self.manifesto.trilhas.len() + 1;
        let tipo = if codec.video() { "video" } else { "audio" };
        let arquivo = format!("{}-p{n}-{tipo}.{}", self.base, codec.extensao());
        let saida = BufWriter::new(File::create(self.pasta.join(&arquivo))?);
        let escritor = match codec {
            Codec::Opus => Escritor::Opus(OggOpus::novo(saida, n as u32)?),
            Codec::Vp8 | Codec::Vp9 => Escritor::Ivf(Ivf::novo(saida, codec)?),
            Codec::H264 => Escritor::Bruto(saida),
        };
        self.manifesto.trilhas.push(TrilhaNoManifesto {
            pessoa: p.pessoa.clone(),
            nome: (self.nomes)(&p.pessoa),
            tipo,
            codec,
            arquivo,
            inicio_ms: p.chegada.saturating_duration_since(self.inicio).as_millis() as u64,
            duracao_ms: 0,
        });
        Ok(Trilha {
            no_manifesto: n - 1,
            faixa: p.faixa.clone(),
            codec,
            primeiro: p.tempo,
            freq: p.freq,
            ultimo: 0,
            comeco: p.chegada,
            escritor,
        })
    }

    fn fechar_da_pessoa(&mut self, pessoa: &str) {
        for video in [false, true] {
            if let Some(t) = self.abertas.remove(&(pessoa.to_string(), video)) {
                if let Err(e) = t.fechar() {
                    tracing::warn!("gravação: trilha não fechou: {e}");
                }
            }
        }
    }

    fn fechar_todas(&mut self) {
        for (_, t) in self.abertas.drain() {
            if let Err(e) = t.fechar() {
                tracing::warn!("gravação: trilha não fechou: {e}");
            }
        }
    }

    fn gravar_manifesto(&self) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(&self.manifesto).map_err(std::io::Error::other)?;
        let tmp = self.pasta.join(format!("{}.json.tmp", self.base));
        std::fs::write(&tmp, json)?;
        std::fs::rename(tmp, self.arquivo_manifesto())
    }

    /// Fecha todas as trilhas e o manifesto; devolve o manifesto final.
    pub fn terminar(mut self) -> std::io::Result<Manifesto> {
        self.fechar_todas();
        self.manifesto.fim = Some(Utc::now());
        self.gravar_manifesto()?;
        Ok(self.manifesto)
    }
}

/// Grava numa thread própria (arquivos são E/S bloqueante) até o canal fechar; devolve o
/// manifesto final pelo `fim`.
pub fn gravar(
    mut gravacao: Gravacao,
    mut pacotes: UnboundedReceiver<PacoteDeMidia>,
    fim: tokio::sync::oneshot::Sender<Manifesto>,
) {
    let r = std::thread::Builder::new()
        .name("zylos-gravacao".into())
        .spawn(move || {
            while let Some(p) = pacotes.blocking_recv() {
                if let Err(e) = gravacao.por(&p) {
                    tracing::warn!("gravação: pacote perdido: {e}");
                }
            }
            match gravacao.terminar() {
                Ok(m) => {
                    let _ = fim.send(m);
                }
                Err(e) => tracing::warn!("gravação: o manifesto não fechou: {e}"),
            }
        });
    if let Err(e) = r {
        tracing::warn!("gravação: a thread não subiu: {e}");
    }
}

/// Teto de tamanho: `ZYLOS_SALA_GRAVACAO_MAX_MB` (padrão 4096).
pub fn max_bytes_de(valor: Option<String>) -> u64 {
    valor
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|mb| *mb > 0)
        .map_or(MAX_BYTES_PADRAO, |mb| mb.saturating_mul(1024 * 1024))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::time::Duration;

    #[test]
    fn duracao_do_pacote_opus_pelo_cabecalho() {
        // config 31 (CELT 20 ms), código 0 = 1 quadro → 960 amostras.
        assert_eq!(amostras_opus(&[31 << 3]), 960);
        // config 1 (SILK 20 ms), código 1 = 2 quadros → 1920.
        assert_eq!(amostras_opus(&[(1 << 3) | 1]), 1920);
        // código 3 com 3 quadros de 10 ms (config 14, híbrido 10 ms).
        assert_eq!(amostras_opus(&[(14 << 3) | 3, 3]), 1440);
        assert_eq!(amostras_opus(&[]), 0);
    }

    #[test]
    fn crc_do_ogg_bate_com_o_valor_conhecido() {
        // CRC-32/MPEG-2 sem inversão final: "123456789" → 0x89A1897F.
        assert_eq!(crc_ogg(b"123456789"), 0x89A1_897F);
    }

    #[test]
    fn ogg_opus_tem_cabecalhos_e_granulos_crescentes() {
        let mut o = OggOpus::novo(Vec::new(), 7).unwrap();
        o.pacote(&[31 << 3, 1, 2, 3], 960).unwrap();
        o.pacote(&[31 << 3, 4, 5, 6], 1920).unwrap();
        let bytes = o.fechar(1920).unwrap();
        let paginas: Vec<usize> = bytes
            .windows(4)
            .enumerate()
            .filter(|(_, w)| *w == b"OggS")
            .map(|(i, _)| i)
            .collect();
        assert_eq!(paginas.len(), 5);
        assert_eq!(&bytes[28..36], b"OpusHead");
        // Granulo da terceira página (primeiro áudio) = 960; CRC confere.
        let p3 = paginas[2];
        assert_eq!(
            u64::from_le_bytes(bytes[p3 + 6..p3 + 14].try_into().unwrap()),
            960
        );
        let fim = paginas[3];
        let mut pagina = bytes[p3..fim].to_vec();
        let crc = u32::from_le_bytes(pagina[22..26].try_into().unwrap());
        pagina[22..26].copy_from_slice(&[0; 4]);
        assert_eq!(crc_ogg(&pagina), crc);
        // Última página marca o fim e não leva pacote.
        assert_eq!(bytes[paginas[4] + 5], 0x04);
        assert_eq!(bytes[paginas[4] + 26], 0);
    }

    #[test]
    fn camada_nova_so_num_quadro_chave_e_o_tempo_segue() {
        let dir = tempfile::tempdir().unwrap();
        let mut g = Gravacao::nova(
            dir.path(),
            "ab12",
            MAX_BYTES_PADRAO,
            Box::new(|id: &str| id.to_string()),
        )
        .unwrap();
        let t0 = g.inicio;
        g.por(&pacote("a", Some(Codec::Vp8), 1_000, t0)).unwrap();
        let mut nova = pacote("a", Some(Codec::Vp8), 777_000, t0 + Duration::from_secs(2));
        nova.faixa = "0/h".into();
        g.por(&nova).unwrap();
        let m = g.terminar().unwrap();
        // 2 s depois, a 90 kHz.
        assert_eq!(m.trilhas[0].duracao_ms, 2000);
    }

    #[test]
    fn ivf_le_o_tamanho_do_quadro_chave_vp8() {
        let mut v = Ivf::novo(Cursor::new(Vec::new()), Codec::Vp8).unwrap();
        // Quadro chave: bit 0 = 0, código de início, 640x480.
        let mut q = vec![0x10, 0x02, 0x00, 0x9d, 0x01, 0x2a];
        q.extend_from_slice(&640u16.to_le_bytes());
        q.extend_from_slice(&480u16.to_le_bytes());
        v.quadro(&q, 0).unwrap();
        let bytes = v.fechar().unwrap().into_inner();
        assert_eq!(u16::from_le_bytes([bytes[12], bytes[13]]), 640);
        assert_eq!(u16::from_le_bytes([bytes[14], bytes[15]]), 480);
    }

    #[test]
    fn ivf_conta_os_quadros_ao_fechar() {
        let mut v = Ivf::novo(Cursor::new(Vec::new()), Codec::Vp8).unwrap();
        v.quadro(&[1, 2, 3], 0).unwrap();
        v.quadro(&[4, 5], 3000).unwrap();
        let bytes = v.fechar().unwrap().into_inner();
        assert_eq!(&bytes[0..4], b"DKIF");
        assert_eq!(&bytes[8..12], b"VP80");
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), 2);
        assert_eq!(bytes.len(), 32 + 12 + 3 + 12 + 2);
        assert_eq!(u64::from_le_bytes(bytes[51..59].try_into().unwrap()), 3000);
    }

    fn pacote(pessoa: &str, codec: Option<Codec>, tempo: u64, chegada: Instant) -> PacoteDeMidia {
        PacoteDeMidia {
            pessoa: pessoa.into(),
            codec,
            faixa: "0".into(),
            tempo,
            freq: if codec == Some(Codec::Opus) {
                48_000
            } else {
                90_000
            },
            chegada,
            dados: Arc::from(vec![31u8 << 3, 9, 9].as_slice()),
            chave: true,
        }
    }

    #[test]
    fn uma_trilha_por_pessoa_com_inicio_alinhado() {
        let dir = tempfile::tempdir().unwrap();
        let mut g = Gravacao::nova(
            dir.path(),
            "ab12",
            MAX_BYTES_PADRAO,
            Box::new(|id| format!("nome de {id}")),
        )
        .unwrap();
        let t0 = g.inicio;
        g.por(&pacote("a", Some(Codec::Opus), 1000, t0)).unwrap();
        g.por(&pacote("a", Some(Codec::Opus), 1960, t0)).unwrap();
        let depois = t0 + Duration::from_millis(1500);
        g.por(&pacote("b", Some(Codec::Opus), 50_000, depois))
            .unwrap();
        g.por(&pacote("b", Some(Codec::Vp8), 7, depois)).unwrap();
        // Outra camada do simulcast só entra num quadro chave.
        let mut outra = pacote("b", Some(Codec::Vp8), 9, depois);
        outra.faixa = "1".into();
        outra.chave = false;
        g.por(&outra).unwrap();
        g.por(&pacote("a", None, 0, depois)).unwrap();
        let m = g.terminar().unwrap();
        assert_eq!(m.trilhas.len(), 3);
        assert_eq!(m.trilhas[0].nome, "nome de a");
        assert_eq!(m.trilhas[0].inicio_ms, 0);
        assert_eq!(m.trilhas[0].duracao_ms, 40);
        assert_eq!(m.trilhas[1].inicio_ms, 1500);
        assert_eq!(m.trilhas[2].tipo, "video");
        assert!(m.fim.is_some());
        for t in &m.trilhas {
            assert!(dir.path().join(&t.arquivo).is_file(), "{}", t.arquivo);
        }
        let ivf = std::fs::read(dir.path().join(&m.trilhas[2].arquivo)).unwrap();
        assert_eq!(u32::from_le_bytes(ivf[24..28].try_into().unwrap()), 1);
        let json: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir.path().join(format!("{}.json", g_base(&m)))).unwrap(),
        )
        .unwrap();
        assert_eq!(json["trilhas"][1]["inicio_ms"], 1500);
    }

    fn g_base(m: &Manifesto) -> String {
        m.trilhas[0]
            .arquivo
            .split("-p1-")
            .next()
            .unwrap()
            .to_string()
    }

    #[test]
    fn para_no_teto_de_tamanho() {
        let dir = tempfile::tempdir().unwrap();
        let mut g =
            Gravacao::nova(dir.path(), "ab12", 4, Box::new(|id: &str| id.to_string())).unwrap();
        let t0 = g.inicio;
        g.por(&pacote("a", Some(Codec::Opus), 0, t0)).unwrap();
        g.por(&pacote("a", Some(Codec::Opus), 960, t0)).unwrap();
        let m = g.terminar().unwrap();
        assert!(m.cortada);
        assert_eq!(m.trilhas.len(), 1);
    }

    #[test]
    fn teto_vem_do_ambiente() {
        assert_eq!(max_bytes_de(None), MAX_BYTES_PADRAO);
        assert_eq!(max_bytes_de(Some("10".into())), 10 * 1024 * 1024);
        assert_eq!(max_bytes_de(Some("0".into())), MAX_BYTES_PADRAO);
        assert_eq!(max_bytes_de(Some("x".into())), MAX_BYTES_PADRAO);
    }
}
