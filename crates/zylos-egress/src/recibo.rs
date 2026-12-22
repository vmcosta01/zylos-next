//! Recibo de saída (F54.3): antes de qualquer byte deixar a máquina, um
//! recibo é gravado de forma durável e encadeado ao recibo anterior. A
//! cadeia é conferida na partida; qualquer adulteração quebra a partida
//! (falha fechada em destinos sensíveis).

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Tipos
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoDestino {
    ProvedorIa,
    Conector,
    Web,
    Telemetria,
}

impl TipoDestino {
    /// Destinos que carregam dados da pessoa (provedor de IA e conectores de
    /// integração) exigem consentimento e gravação obrigatória.
    pub fn sensivel(self) -> bool {
        matches!(self, TipoDestino::ProvedorIa | TipoDestino::Conector)
    }

    fn como_str(self) -> &'static str {
        match self {
            TipoDestino::ProvedorIa => "provedor_ia",
            TipoDestino::Conector => "conector",
            TipoDestino::Web => "web",
            TipoDestino::Telemetria => "telemetria",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Consentimento {
    /// A pessoa habilitou esse destino via chave de configuração.
    Configuracao { chave: String },
    /// Aprovação explícita (prompt, botão etc.).
    Aprovacao { id: String },
    /// Nenhum consentimento registrado.
    Nenhum,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destino {
    pub tipo: TipoDestino,
    pub endereco: String,
}

impl Destino {
    /// Guarda apenas `esquema://host[:porta]`, descartando caminho, query,
    /// usuário e senha. URL que não se reconhece vira `<endereço inválido>`: o
    /// texto original poderia levar credencial para o recibo.
    pub fn de_url(tipo: TipoDestino, url: &str) -> Destino {
        static URL: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(?P<esq>[a-zA-Z][a-zA-Z0-9+.\-]*)://(?:[^@/?#]*@)?(?P<host>[^/?#]+)")
                .expect("regex de URL estática")
        });
        let endereco = match URL.captures(url) {
            Some(caps) => format!("{}://{}", &caps["esq"], &caps["host"]),
            None => "<endereço inválido>".to_string(),
        };
        Destino { tipo, endereco }
    }
}

// ---------------------------------------------------------------------------
// Recibo
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recibo {
    pub seq: u64,
    pub quando_ms: u64,
    pub tipo: TipoDestino,
    pub destino: String,
    pub bytes: u64,
    pub sha256: String,
    pub consentimento: Consentimento,
    pub anterior: String,
    pub hash: String,
}

impl Recibo {
    /// SHA-256 hex da forma canônica:
    /// `seq|quando_ms|tipo|destino|bytes|sha256|consentimento_json|anterior`
    pub fn calcular_hash(&self) -> String {
        let consentimento_json =
            serde_json::to_string(&self.consentimento).expect("Consentimento sempre serializa");
        let mut linha = String::new();
        write!(
            &mut linha,
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.seq,
            self.quando_ms,
            self.tipo.como_str(),
            self.destino,
            self.bytes,
            self.sha256,
            consentimento_json,
            self.anterior
        )
        .expect("escrever em String nunca falha");
        sha256_hex(linha.as_bytes())
    }

    /// Confere se o hash armazenado bate com o cálculo atual.
    pub fn confere(&self) -> bool {
        self.hash == self.calcular_hash()
    }
}

// ---------------------------------------------------------------------------
// Livro
// ---------------------------------------------------------------------------

pub trait Livro: Send {
    /// Grava de forma durável (antes do envio). Erro = não gravou.
    fn gravar(&mut self, r: &Recibo) -> Result<(), String>;
    /// (seq, hash) do último recibo gravado, se houver.
    fn ultimo(&self) -> Option<(u64, String)>;
}

#[derive(Default)]
pub struct LivroMemoria {
    pub recibos: Vec<Recibo>,
}

impl Livro for LivroMemoria {
    fn gravar(&mut self, r: &Recibo) -> Result<(), String> {
        self.recibos.push(r.clone());
        Ok(())
    }

    fn ultimo(&self) -> Option<(u64, String)> {
        self.recibos.last().map(|r| (r.seq, r.hash.clone()))
    }
}

#[derive(Debug)]
pub struct LivroArquivo {
    caminho: PathBuf,
    ultimo_seq: u64,
    ultimo_hash: String,
}

impl LivroArquivo {
    /// Abre (cria pastas) um JSONL. Se já existe conteúdo, lê tudo, confere
    /// a cadeia inteira e carrega o último (seq, hash). Cadeia quebrada gera
    /// `Err` — falha fechada na partida.
    pub fn abrir(caminho: impl Into<PathBuf>) -> Result<Self, String> {
        let caminho: PathBuf = caminho.into();
        if let Some(pai) = caminho.parent() {
            if !pai.as_os_str().is_empty() {
                fs::create_dir_all(pai).map_err(|e| format!("nao criou pasta {:?}: {e}", pai))?;
            }
        }
        let recibos = if caminho.exists() {
            let texto =
                fs::read_to_string(&caminho).map_err(|e| format!("nao leu {:?}: {e}", caminho))?;
            ler_jsonl(&texto)?
        } else {
            Vec::new()
        };
        verificar_cadeia(&recibos)?;
        let (ultimo_seq, ultimo_hash) = recibos
            .last()
            .map(|r| (r.seq, r.hash.clone()))
            .unwrap_or((0, String::new()));
        Ok(Self {
            caminho,
            ultimo_seq,
            ultimo_hash,
        })
    }
}

impl Livro for LivroArquivo {
    fn gravar(&mut self, r: &Recibo) -> Result<(), String> {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.caminho)
            .map_err(|e| format!("nao abriu {:?}: {e}", self.caminho))?;
        let mut linha = serde_json::to_string(r).map_err(|e| format!("json falhou: {e}"))?;
        linha.push('\n');
        f.write_all(linha.as_bytes())
            .map_err(|e| format!("nao escreveu {:?}: {e}", self.caminho))?;
        f.sync_data()
            .map_err(|e| format!("sync falhou em {:?}: {e}", self.caminho))?;
        self.ultimo_seq = r.seq;
        self.ultimo_hash = r.hash.clone();
        Ok(())
    }

    fn ultimo(&self) -> Option<(u64, String)> {
        if self.ultimo_seq == 0 {
            None
        } else {
            Some((self.ultimo_seq, self.ultimo_hash.clone()))
        }
    }
}

// ---------------------------------------------------------------------------
// Utilidades de cadeia
// ---------------------------------------------------------------------------

/// Lê um JSONL (uma linha por recibo, linhas vazias ignoradas).
pub fn ler_jsonl(texto: &str) -> Result<Vec<Recibo>, String> {
    let mut recibos = Vec::new();
    for (idx, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let r: Recibo = serde_json::from_str(linha)
            .map_err(|e| format!("linha {} malformada: {e}", idx + 1))?;
        recibos.push(r);
    }
    Ok(recibos)
}

/// Valida a cadeia de recibos: o `anterior` de cada recibo deve bater com o
/// `hash` do recibo imediatamente anterior. Devolve `Err` apontando o `seq`
/// que quebrou.
pub fn verificar_cadeia(recibos: &[Recibo]) -> Result<(), String> {
    for (i, r) in recibos.iter().enumerate() {
        if !r.confere() {
            return Err(format!("recibo seq {} falhou no proprio hash", r.seq));
        }
        if i == 0 {
            if r.anterior != "0".repeat(64) {
                return Err(format!(
                    "recibo seq {} (o primeiro) tem anterior diferente de 64 zeros",
                    r.seq
                ));
            }
        } else {
            let esperado = &recibos[i - 1].hash;
            if r.anterior != *esperado {
                return Err(format!(
                    "cadeia quebrada no recibo seq {}: anterior '{}' nao bate com hash '{}' do recibo anterior",
                    r.seq, r.anterior, esperado
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Fluxo principal
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bloqueio {
    SemConsentimento,
    ProcessoParaRemoto(String),
    NaoGravou(String),
}

/// Monta o recibo (seq = último+1, anterior = hash do último), grava no
/// livro e devolve.
/// - Destino sensível + `Consentimento::Nenhum` → `Err(SemConsentimento)`
///   sem gravar nada.
/// - Provedor de IA remoto + número de processo (CNJ) no corpo →
///   `Err(ProcessoParaRemoto(motivo))` sem gravar nada (63.10).
/// - Sensível + falha de gravação → `Err(NaoGravou)`.
/// - Não sensível + falha de gravação → `Ok(recibo)` e aviso via `eprintln!`.
pub fn antes_de_enviar(
    livro: &mut dyn Livro,
    destino: &Destino,
    dados: &[u8],
    consentimento: Consentimento,
) -> Result<Recibo, Bloqueio> {
    if destino.tipo.sensivel() && matches!(consentimento, Consentimento::Nenhum) {
        return Err(Bloqueio::SemConsentimento);
    }

    // 63.10: número de processo (CNJ) não sai para provedor de IA remoto.
    if destino.tipo == TipoDestino::ProvedorIa {
        let corpo = String::from_utf8_lossy(dados);
        if let Err(motivo) = crate::processo::exigir_local(
            &corpo,
            crate::processo::endereco_local(&destino.endereco),
        ) {
            return Err(Bloqueio::ProcessoParaRemoto(motivo));
        }
    }

    let (seq, anterior) = livro
        .ultimo()
        .map(|(s, h)| (s + 1, h))
        .unwrap_or_else(|| (1, "0".repeat(64)));

    let mut recibo = Recibo {
        seq,
        quando_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64,
        tipo: destino.tipo,
        destino: destino.endereco.clone(),
        bytes: dados.len() as u64,
        sha256: sha256_hex(dados),
        consentimento,
        anterior,
        hash: String::new(),
    };
    recibo.hash = recibo.calcular_hash();

    match livro.gravar(&recibo) {
        Ok(()) => Ok(recibo),
        Err(e) => {
            if destino.tipo.sensivel() {
                Err(Bloqueio::NaoGravou(e))
            } else {
                eprintln!(
                    "aviso: falha ao gravar recibo para destino '{}' ({}): {}",
                    destino.endereco,
                    destino.tipo.como_str(),
                    e
                );
                Ok(recibo)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Livro global
// ---------------------------------------------------------------------------

static LIVRO_INSTALADO: OnceLock<Mutex<Box<dyn Livro>>> = OnceLock::new();
static LIVRO_MEMORIA_PADRAO: OnceLock<Mutex<LivroMemoria>> = OnceLock::new();

/// Livro que nunca grava: o gateway instala este quando o livro em disco não abre (cadeia
/// adulterada, disco sem acesso). Destino sensível fica sem envio até alguém olhar.
#[derive(Debug)]
pub struct LivroIndisponivel(pub String);

impl Livro for LivroIndisponivel {
    fn gravar(&mut self, _r: &Recibo) -> Result<(), String> {
        Err(format!("livro de recibos indisponível: {}", self.0))
    }
    fn ultimo(&self) -> Option<(u64, String)> {
        None
    }
}

/// Instala o livro global do processo (uma vez só). Devolve `false` se já
/// havia um livro instalado — a instalação é idempotente no efeito de não
/// substituir o que já está lá.
pub fn instalar(livro: Box<dyn Livro>) -> bool {
    LIVRO_INSTALADO.set(Mutex::new(livro)).is_ok()
}

/// Usa o livro global (ou um `LivroMemoria` interno se nenhum foi
/// instalado) para registrar uma saída antes do envio.
pub fn registrar(
    destino: &Destino,
    dados: &[u8],
    consentimento: Consentimento,
) -> Result<Recibo, Bloqueio> {
    if let Some(slot) = LIVRO_INSTALADO.get() {
        let mut guarda = slot.lock().unwrap_or_else(|e| e.into_inner());
        antes_de_enviar(&mut **guarda, destino, dados, consentimento)
    } else {
        let slot = LIVRO_MEMORIA_PADRAO.get_or_init(|| Mutex::new(LivroMemoria::default()));
        let mut guarda = slot.lock().unwrap_or_else(|e| e.into_inner());
        antes_de_enviar(&mut *guarda, destino, dados, consentimento)
    }
}

// ---------------------------------------------------------------------------
// Internos
// ---------------------------------------------------------------------------

fn sha256_hex(dados: &[u8]) -> String {
    let digest = Sha256::digest(dados);
    let mut s = String::with_capacity(digest.len() * 2);
    for b in digest.as_slice() {
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    /// Monta um número CNJ válido (dígito verificador por módulo 97).
    fn cnj(n: &str, a: &str, j: &str, tr: &str, o: &str) -> String {
        let dd = 98 - crate::processo::mod97(&format!("{n}{a}{j}{tr}{o}00"));
        format!("{n}-{dd:02}.{a}.{j}.{tr}.{o}")
    }

    /// CNJ válido para provedor remoto → `ProcessoParaRemoto` e nada gravado.
    #[test]
    fn cnj_para_provedor_remoto_bloqueia() {
        let numero = cnj("0001234", "2024", "8", "26", "0100");
        let corpo = format!("Ver o processo {numero} amanhã.");
        let mut livro = LivroMemoria::default();
        let remoto = Destino::de_url(TipoDestino::ProvedorIa, "https://api.exemplo.com/v1");
        let err = antes_de_enviar(
            &mut livro,
            &remoto,
            corpo.as_bytes(),
            Consentimento::Aprovacao { id: "t".into() },
        )
        .unwrap_err();
        assert!(
            matches!(err, Bloqueio::ProcessoParaRemoto(_)),
            "esperava ProcessoParaRemoto, veio: {err:?}"
        );
        assert!(livro.ultimo().is_none(), "não pode ter gravado recibo");
    }

    /// O mesmo corpo para provedor local passa.
    #[test]
    fn cnj_para_provedor_local_passa() {
        let numero = cnj("0001234", "2024", "8", "26", "0100");
        let corpo = format!("Ver o processo {numero} amanhã.");
        let mut livro = LivroMemoria::default();
        let local = Destino::de_url(TipoDestino::ProvedorIa, "http://127.0.0.1:11434/v1");
        antes_de_enviar(
            &mut livro,
            &local,
            corpo.as_bytes(),
            Consentimento::Aprovacao { id: "t".into() },
        )
        .expect("provedor local aceita o número");
        assert!(livro.ultimo().is_some(), "recibo deveria ter sido gravado");
    }

    /// A regra é só para provedor de IA: destino Web leva o número.
    #[test]
    fn cnj_para_web_passa() {
        let numero = cnj("0001234", "2024", "8", "26", "0100");
        let corpo = format!("Ver o processo {numero} amanhã.");
        let mut livro = LivroMemoria::default();
        let web = Destino::de_url(TipoDestino::Web, "https://exemplo.com");
        antes_de_enviar(&mut livro, &web, corpo.as_bytes(), Consentimento::Nenhum)
            .expect("web não é provedor de IA");
    }

    /// Corpo sem número de processo passa para provedor remoto.
    #[test]
    fn sem_cnj_para_provedor_remoto_passa() {
        let mut livro = LivroMemoria::default();
        let remoto = Destino::de_url(TipoDestino::ProvedorIa, "https://api.exemplo.com/v1");
        antes_de_enviar(
            &mut livro,
            &remoto,
            b"texto sem numero",
            Consentimento::Aprovacao { id: "t".into() },
        )
        .expect("sem número de processo, nada a bloquear");
    }

    /// Três envios encadeados num livro em memória.
    #[test]
    fn cadeia_de_tres_envios() {
        let mut livro = LivroMemoria::default();
        let dest_web = Destino {
            tipo: TipoDestino::Web,
            endereco: "https://exemplo.com".into(),
        };
        let r1 = antes_de_enviar(&mut livro, &dest_web, b"um", Consentimento::Nenhum).unwrap();
        let r2 = antes_de_enviar(&mut livro, &dest_web, b"dois", Consentimento::Nenhum).unwrap();
        let r3 = antes_de_enviar(&mut livro, &dest_web, b"tres", Consentimento::Nenhum).unwrap();

        assert_eq!(r1.seq, 1);
        assert_eq!(r2.seq, 2);
        assert_eq!(r3.seq, 3);
        assert_eq!(r1.anterior, "0".repeat(64));
        assert_eq!(r2.anterior, r1.hash);
        assert_eq!(r3.anterior, r2.hash);
        verificar_cadeia(&livro.recibos).expect("cadeia valida");

        // Adulterar o 2o. recibo deve quebrar a cadeia apontando seq 2.
        let mut adulterados = livro.recibos.clone();
        adulterados[1].bytes = 999;
        let erro = verificar_cadeia(&adulterados).unwrap_err();
        assert!(
            erro.contains("seq 2"),
            "esperava apontar seq 2, veio: {erro}"
        );
    }

    /// Sensível sem consentimento → `SemConsentimento` e nada gravado.
    #[test]
    fn sensivel_sem_consentimento_bloqueia() {
        let mut livro = LivroMemoria::default();
        let dest_ia = Destino {
            tipo: TipoDestino::ProvedorIa,
            endereco: "https://api.ia".into(),
        };
        let err = antes_de_enviar(&mut livro, &dest_ia, b"x", Consentimento::Nenhum).unwrap_err();
        assert_eq!(err, Bloqueio::SemConsentimento);
        assert!(livro.recibos.is_empty(), "nada deve ter sido gravado");

        // Telemetria (não sensível) grava mesmo sem consentimento.
        let dest_tel = Destino {
            tipo: TipoDestino::Telemetria,
            endereco: "https://tel".into(),
        };
        let _ = antes_de_enviar(&mut livro, &dest_tel, b"y", Consentimento::Nenhum).unwrap();
        assert_eq!(livro.recibos.len(), 1);
    }

    /// Livro que sempre falha.
    #[test]
    fn livro_que_falha() {
        struct LivroRuim;
        impl Livro for LivroRuim {
            fn gravar(&mut self, _: &Recibo) -> Result<(), String> {
                Err("disco cheio".into())
            }
            fn ultimo(&self) -> Option<(u64, String)> {
                None
            }
        }

        let mut livro = LivroRuim;

        let ia = Destino {
            tipo: TipoDestino::ProvedorIa,
            endereco: "https://api".into(),
        };
        let err = antes_de_enviar(
            &mut livro,
            &ia,
            b"x",
            Consentimento::Configuracao {
                chave: "provedor:x".into(),
            },
        )
        .unwrap_err();
        assert!(matches!(err, Bloqueio::NaoGravou(_)));

        // Web (não sensível): mesmo falhando, devolve Ok.
        let web = Destino {
            tipo: TipoDestino::Web,
            endereco: "https://web".into(),
        };
        let _ = antes_de_enviar(&mut livro, &web, b"x", Consentimento::Nenhum).unwrap();
    }

    /// LivroArquivo em pasta temporária.
    #[test]
    fn livro_arquivo_roundtrip() {
        let mut rng_seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        rng_seed = rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let nome = format!("zylos_recibo_{}.jsonl", rng_seed);
        let caminho = env::temp_dir().join(nome);
        let _ = fs::remove_file(&caminho);

        let dest = Destino {
            tipo: TipoDestino::Web,
            endereco: "https://a.b".into(),
        };

        {
            let mut livro = LivroArquivo::abrir(&caminho).unwrap();
            for i in 0..3u8 {
                let _ = antes_de_enviar(&mut livro, &dest, &[i], Consentimento::Nenhum).unwrap();
            }
            let (seq, _hash) = livro.ultimo().unwrap();
            assert_eq!(seq, 3);
        }

        // Reabre e encadeia o 4o.
        {
            let mut livro = LivroArquivo::abrir(&caminho).unwrap();
            let (seq, _) = livro.ultimo().unwrap();
            assert_eq!(seq, 3);
            let r4 = antes_de_enviar(&mut livro, &dest, b"quatro", Consentimento::Nenhum).unwrap();
            assert_eq!(r4.seq, 4);
            // O `anterior` do 4o. deve bater com o hash gravado do 3o.
            let texto = fs::read_to_string(&caminho).unwrap();
            let todos = ler_jsonl(&texto).unwrap();
            assert_eq!(r4.anterior, todos[2].hash);
        }

        // Adultera o arquivo e espera abrir falhar.
        {
            let mut texto = fs::read_to_string(&caminho).unwrap();
            texto.push_str("{\"seq\":99,\"quando_ms\":0,\"tipo\":\"web\",\"destino\":\"x\",\"bytes\":0,\"sha256\":\"0\",\"consentimento\":{\"tipo\":\"nenhum\"},\"anterior\":\"x\",\"hash\":\"x\"}\n");
            fs::write(&caminho, texto).unwrap();
            let err = LivroArquivo::abrir(&caminho).unwrap_err();
            assert!(err.contains("seq 99") || err.contains("cadeia"));
        }

        let _ = fs::remove_file(&caminho);
    }

    /// `Destino::de_url` preserva esquema, host e porta; descarta user,
    /// senha, caminho e query.
    #[test]
    fn destino_de_url() {
        let d = Destino::de_url(
            TipoDestino::ProvedorIa,
            "https://u:s@api.x.com:8443/v1/chat?k=1",
        );
        assert_eq!(d.endereco, "https://api.x.com:8443");
    }
}
