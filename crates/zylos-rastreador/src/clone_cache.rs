//! Refazer o clone de um site não carrega o original de novo (F39.103): a foto do original e
//! cada arquivo baixado ficam em disco por 2 dias. Um arquivo por pedido: a primeira linha é o
//! cabeçalho em JSON, o resto são os bytes como vieram.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;
use zylos_visual_qa::NoEstilo;

use crate::clonar::{Baixado, Baixador};
use crate::clone_fotos::{Foto, Fotografo};
use crate::clone_igual::vazia;

/// Mudar o formato invalida o que está guardado.
const VERSAO: u32 = 1;
const VALIDADE: Duration = Duration::from_secs(2 * 24 * 60 * 60);
const TETO_BYTES: u64 = 500 * 1024 * 1024;
const PODAR_A_CADA: u64 = 100 * 1024 * 1024;
const HORA_MS: u64 = 60 * 60 * 1000;

#[derive(Serialize, Deserialize)]
struct Cabecalho<T> {
    /// Milissegundos Unix.
    quando: u64,
    tamanho: u64,
    dados: T,
}

#[derive(Serialize, Deserialize)]
struct DadosArquivo {
    url: String,
    tipo: String,
}

#[derive(Serialize, Deserialize)]
struct DadosFoto {
    cortada: bool,
    nos: Vec<NoEstilo>,
    marcas: Vec<String>,
    html: String,
    url: String,
}

pub struct CacheClone {
    pasta: PathBuf,
    dono: String,
    aberto: u64,
    /// O que foi guardado antes disto não vale.
    desde: u64,
    gravados: AtomicU64,
    /// O acerto mais antigo que já estava guardado antes desta execução.
    mais_antigo: AtomicU64,
}

/// `cache-clone` na pasta de dados.
pub fn pasta_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    zylos_pensar::casa_zylos(ambiente).join("cache-clone")
}

impl CacheClone {
    /// `atualizar` ignora o que já estava guardado, mas aproveita o que esta execução guardar.
    /// Sem poder criar a pasta, segue sem guardar.
    pub fn abrir(pasta: PathBuf, dono: &str, atualizar: bool) -> Self {
        let aberto = agora_ms();
        if let Err(e) = fs::create_dir_all(&pasta) {
            tracing::warn!(erro = %e, "cache do clone desligado: não criei a pasta");
        }
        let cache = CacheClone {
            pasta,
            dono: dono.to_string(),
            aberto,
            desde: if atualizar {
                aberto
            } else {
                aberto.saturating_sub(VALIDADE.as_millis() as u64)
            },
            gravados: AtomicU64::new(0),
            mais_antigo: AtomicU64::new(u64::MAX),
        };
        cache.podar(TETO_BYTES);
        cache
    }

    /// O que dizer à pessoa quando o original veio do que estava guardado.
    pub fn aviso(&self) -> Option<String> {
        let quando = self.mais_antigo.load(Ordering::Relaxed);
        if quando == u64::MAX {
            return None;
        }
        let idade = match agora_ms().saturating_sub(quando) / HORA_MS {
            0 => "menos de 1 h".to_string(),
            h => format!("{h} h"),
        };
        Some(format!(
            "Usei a cópia do original guardada há {idade}; se o site mudou, peça para atualizar."
        ))
    }

    fn caminho(&self, tipo: &str, url: &str, largura: u32) -> PathBuf {
        let chave = serde_json::json!([VERSAO, self.dono, tipo, url, largura]).to_string();
        self.pasta
            .join(format!("{:x}.cache", Sha256::digest(chave.as_bytes())))
    }

    /// Ilegível, cortado ou velho conta como ausente.
    fn ler<T: DeserializeOwned>(
        &self,
        tipo: &str,
        url: &str,
        largura: u32,
    ) -> Option<(T, Vec<u8>)> {
        let caminho = self.caminho(tipo, url, largura);
        let mut bytes = fs::read(&caminho).ok()?;
        let quebra = bytes.iter().position(|b| *b == b'\n')?;
        let corpo = bytes.split_off(quebra + 1);
        let c: Cabecalho<T> = serde_json::from_slice(&bytes).ok()?;
        if c.quando < self.desde {
            // Sai já: se o novo não puder ser guardado, o velho não pode voltar na próxima vez.
            let _ = fs::remove_file(&caminho);
            return None;
        }
        if c.tamanho != corpo.len() as u64 || c.quando > agora_ms() {
            return None;
        }
        if c.quando < self.aberto {
            self.mais_antigo.fetch_min(c.quando, Ordering::Relaxed);
        }
        Some((c.dados, corpo))
    }

    /// Falhar aqui só custa carregar de novo na próxima vez.
    fn guardar<T: Serialize>(&self, tipo: &str, url: &str, largura: u32, dados: T, corpo: &[u8]) {
        static NUMERO: AtomicU64 = AtomicU64::new(0);
        let destino = self.caminho(tipo, url, largura);
        let n = NUMERO.fetch_add(1, Ordering::Relaxed);
        let temporario = destino.with_extension(format!("{}-{n}.tmp", std::process::id()));
        let cabecalho = Cabecalho {
            quando: agora_ms(),
            tamanho: corpo.len() as u64,
            dados,
        };
        let gravar = || -> std::io::Result<u64> {
            let mut bytes = serde_json::to_vec(&cabecalho)?;
            bytes.push(b'\n');
            bytes.extend_from_slice(corpo);
            fs::write(&temporario, &bytes)?;
            fs::rename(&temporario, &destino)?;
            Ok(bytes.len() as u64)
        };
        match gravar() {
            Ok(n) => {
                if self.gravados.fetch_add(n, Ordering::Relaxed) + n > PODAR_A_CADA {
                    self.gravados.store(0, Ordering::Relaxed);
                    self.podar(TETO_BYTES);
                }
            }
            Err(e) => {
                let _ = fs::remove_file(&temporario);
                tracing::warn!(erro = %e, "cache do clone: não gravei {url}");
            }
        }
    }

    /// Apaga o vencido e, se ainda passar do teto, do mais velho ao mais novo.
    fn podar(&self, teto: u64) {
        let Ok(entradas) = fs::read_dir(&self.pasta) else {
            return;
        };
        let mut arquivos: Vec<(SystemTime, u64, PathBuf)> = entradas
            .flatten()
            .filter(|e| {
                let caminho = e.path();
                caminho
                    .extension()
                    .is_some_and(|x| x == "cache" || x == "tmp")
            })
            .filter_map(|e| {
                let m = e.metadata().ok()?;
                Some((m.modified().ok()?, m.len(), e.path()))
            })
            .collect();
        arquivos.sort();
        let mut total: u64 = arquivos.iter().map(|(_, n, _)| n).sum();
        let agora = SystemTime::now();
        for (modificado, tamanho, caminho) in arquivos {
            let vencido = agora
                .duration_since(modificado)
                .is_ok_and(|idade| idade > VALIDADE);
            if !vencido && total <= teto {
                break;
            }
            if fs::remove_file(&caminho).is_ok() {
                total -= tamanho;
            }
        }
    }
}

fn agora_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Baixa só o que não está guardado.
pub struct BaixadorComCache<'a> {
    pub cache: &'a CacheClone,
    pub dentro: &'a dyn Baixador,
}

#[async_trait]
impl Baixador for BaixadorComCache<'_> {
    async fn baixar(&self, url: &Url) -> Result<Baixado, String> {
        if let Some((d, corpo)) = self.cache.ler::<DadosArquivo>("arquivo", url.as_str(), 0) {
            if let Ok(url) = Url::parse(&d.url) {
                return Ok(Baixado {
                    url,
                    tipo: d.tipo,
                    corpo,
                });
            }
        }
        let b = self.dentro.baixar(url).await?;
        let dados = DadosArquivo {
            url: b.url.to_string(),
            tipo: b.tipo.clone(),
        };
        self.cache
            .guardar("arquivo", url.as_str(), 0, dados, &b.corpo);
        Ok(b)
    }
}

/// Fotografa o original só quando a foto dele não está guardada; o clone, sempre.
pub struct FotografoComCache<'a> {
    pub cache: &'a CacheClone,
    pub dentro: &'a dyn Fotografo,
}

#[async_trait]
impl Fotografo for FotografoComCache<'_> {
    async fn fotografar(
        &self,
        url: &str,
        local: Option<&str>,
        largura: u32,
    ) -> Result<Foto, String> {
        if local.is_some() {
            return self.dentro.fotografar(url, local, largura).await;
        }
        if let Some((d, png)) = self.cache.ler::<DadosFoto>("foto", url, largura) {
            return Ok(Foto {
                png,
                cortada: d.cortada,
                mudando: false,
                nos: d.nos,
                marcas: d.marcas,
                html: d.html,
                url: d.url,
            });
        }
        let f = self.dentro.fotografar(url, local, largura).await?;
        // Página que não terminou de se montar não serve de original para as próximas cópias.
        if !f.mudando && !f.png.is_empty() && !vazia(&f) {
            let dados = DadosFoto {
                cortada: f.cortada,
                nos: f.nos.clone(),
                marcas: f.marcas.clone(),
                html: f.html.clone(),
                url: f.url.clone(),
            };
            self.cache.guardar("foto", url, largura, dados, &f.png);
        }
        Ok(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Mutex;

    fn url(s: &str) -> Url {
        Url::parse(s).expect("url válida")
    }

    struct BaixadorDuble {
        chamadas: AtomicUsize,
        erro: Mutex<bool>,
    }

    impl BaixadorDuble {
        fn novo() -> Self {
            Self {
                chamadas: AtomicUsize::new(0),
                erro: Mutex::new(false),
            }
        }
        fn chamadas(&self) -> usize {
            self.chamadas.load(Ordering::SeqCst)
        }
        fn com_erro(&self, v: bool) {
            *self.erro.lock().expect("mutex") = v;
        }
    }

    #[async_trait]
    impl Baixador for BaixadorDuble {
        async fn baixar(&self, url: &Url) -> Result<Baixado, String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            if *self.erro.lock().expect("mutex") {
                return Err("falhou".to_string());
            }
            Ok(Baixado {
                url: url.join("/final").expect("url final"),
                tipo: "text/html".to_string(),
                corpo: vec![0xff, 0xfe, b'\n', 0x00, b'a', b'\n', 0x80],
            })
        }
    }

    struct FotografoDuble {
        chamadas: AtomicUsize,
        mudando: Mutex<bool>,
        vazio: Mutex<bool>,
    }

    impl FotografoDuble {
        fn novo() -> Self {
            Self {
                chamadas: AtomicUsize::new(0),
                mudando: Mutex::new(false),
                vazio: Mutex::new(false),
            }
        }
        fn chamadas(&self) -> usize {
            self.chamadas.load(Ordering::SeqCst)
        }
        fn com_mudando(&self, v: bool) {
            *self.mudando.lock().expect("mutex") = v;
        }
        fn com_vazio(&self, v: bool) {
            *self.vazio.lock().expect("mutex") = v;
        }
    }

    #[async_trait]
    impl Fotografo for FotografoDuble {
        async fn fotografar(
            &self,
            url: &str,
            _: Option<&str>,
            largura: u32,
        ) -> Result<Foto, String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            let png = if *self.vazio.lock().expect("mutex") {
                Vec::new()
            } else {
                vec![0x89, b'P', b'N', b'G', b'\n', 0xff, 0x00, largura as u8]
            };
            Ok(Foto {
                png,
                cortada: true,
                mudando: *self.mudando.lock().expect("mutex"),
                nos: vec![NoEstilo {
                    caminho: "/html/body".to_string(),
                    tag: "body".to_string(),
                    texto: "olá".to_string(),
                    caixa: [1.0, 2.0, 3.0, 4.0],
                    estilos: BTreeMap::from([("cor".to_string(), "azul".to_string())]),
                }],
                marcas: vec!["marca".to_string()],
                html: "<html>olá</html>".to_string(),
                url: url.to_string(),
            })
        }
    }

    fn cache_em(pasta: &Path, dono: &str, atualizar: bool) -> CacheClone {
        // Garante que o guardado pela execução anterior tenha outro milissegundo.
        std::thread::sleep(Duration::from_millis(3));
        CacheClone::abrir(pasta.to_path_buf(), dono, atualizar)
    }

    fn arquivos_cache(pasta: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(pasta)
            .map(|rd| {
                rd.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|e| e == "cache"))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn reescrever_quando(pasta: &Path, quando: u64) {
        for arq in arquivos_cache(pasta) {
            let bytes = std::fs::read(&arq).expect("ler cache");
            let pos = bytes.iter().position(|b| *b == b'\n').expect("cabeçalho");
            let mut cab: serde_json::Value =
                serde_json::from_slice(&bytes[..pos]).expect("cabeçalho json");
            cab["quando"] = serde_json::json!(quando);
            let mut novo = serde_json::to_vec(&cab).expect("json");
            novo.push(b'\n');
            novo.extend_from_slice(&bytes[pos + 1..]);
            std::fs::write(&arq, novo).expect("reescrever");
        }
    }

    #[tokio::test]
    async fn segunda_execucao_nao_chama_o_site_e_avisa() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");

        let c1 = cache_em(&pasta, "dono", false);
        let b1 = BaixadorComCache {
            cache: &c1,
            dentro: &duble,
        };
        let primeira = b1.baixar(&u).await.expect("primeira");
        assert_eq!(duble.chamadas(), 1);
        assert_eq!(c1.aviso(), None);

        // segunda execução: novo CacheClone na mesma pasta
        let c2 = cache_em(&pasta, "dono", false);
        let b2 = BaixadorComCache {
            cache: &c2,
            dentro: &duble,
        };
        let segunda = b2.baixar(&u).await.expect("segunda");
        assert_eq!(duble.chamadas(), 1, "não deve chamar o site de novo");
        assert_eq!(segunda.url, primeira.url);
        assert_eq!(segunda.tipo, primeira.tipo);
        assert_eq!(segunda.corpo, primeira.corpo);
        assert!(c2.aviso().is_some());
    }

    #[tokio::test]
    async fn primeira_execucao_sem_aviso_mesmo_repetindo() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c = cache_em(&pasta, "dono", false);
        let b = BaixadorComCache {
            cache: &c,
            dentro: &duble,
        };
        b.baixar(&u).await.expect("primeira");
        b.baixar(&u).await.expect("segunda");
        assert_eq!(duble.chamadas(), 1);
        assert_eq!(c.aviso(), None);
    }

    #[tokio::test]
    async fn dono_diferente_busca_de_novo() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c1 = cache_em(&pasta, "dono-a", false);
        let b1 = BaixadorComCache {
            cache: &c1,
            dentro: &duble,
        };
        b1.baixar(&u).await.expect("dono a");
        let c2 = cache_em(&pasta, "dono-b", false);
        let b2 = BaixadorComCache {
            cache: &c2,
            dentro: &duble,
        };
        b2.baixar(&u).await.expect("dono b");
        assert_eq!(duble.chamadas(), 2);
    }

    #[tokio::test]
    async fn atualizar_busca_de_novo_uma_vez_e_grava_por_cima() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c1 = cache_em(&pasta, "dono", false);
        let b1 = BaixadorComCache {
            cache: &c1,
            dentro: &duble,
        };
        b1.baixar(&u).await.expect("primeira");
        assert_eq!(duble.chamadas(), 1);

        let c2 = cache_em(&pasta, "dono", true);
        let b2 = BaixadorComCache {
            cache: &c2,
            dentro: &duble,
        };
        b2.baixar(&u).await.expect("atualizar");
        assert_eq!(duble.chamadas(), 2);
        b2.baixar(&u).await.expect("depois de atualizar");
        assert_eq!(
            duble.chamadas(),
            2,
            "segunda chamada usa o que acabou de gravar"
        );
    }

    #[tokio::test]
    async fn entrada_com_mais_de_dois_dias_busca_de_novo() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c1 = cache_em(&pasta, "dono", false);
        let b1 = BaixadorComCache {
            cache: &c1,
            dentro: &duble,
        };
        b1.baixar(&u).await.expect("primeira");
        assert_eq!(duble.chamadas(), 1);

        let antigo = agora_ms().saturating_sub(3 * 24 * 60 * 60 * 1000);
        reescrever_quando(&pasta, antigo);

        let c2 = cache_em(&pasta, "dono", false);
        let b2 = BaixadorComCache {
            cache: &c2,
            dentro: &duble,
        };
        b2.baixar(&u).await.expect("depois de expirar");
        assert_eq!(duble.chamadas(), 2);
    }

    #[tokio::test]
    async fn arquivo_corrompido_ou_cortado_busca_de_novo() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c1 = cache_em(&pasta, "dono", false);
        let b1 = BaixadorComCache {
            cache: &c1,
            dentro: &duble,
        };
        b1.baixar(&u).await.expect("primeira");
        assert_eq!(duble.chamadas(), 1);

        for arq in arquivos_cache(&pasta) {
            std::fs::write(&arq, b"nao-e-json\n\xff\xfe").expect("corromper");
        }
        let c2 = cache_em(&pasta, "dono", false);
        let b2 = BaixadorComCache {
            cache: &c2,
            dentro: &duble,
        };
        b2.baixar(&u).await.expect("corrompido");
        assert_eq!(duble.chamadas(), 2);

        for arq in arquivos_cache(&pasta) {
            let bytes = std::fs::read(&arq).expect("ler");
            std::fs::write(&arq, &bytes[..bytes.len() / 2]).expect("cortar");
        }
        let c3 = cache_em(&pasta, "dono", false);
        let b3 = BaixadorComCache {
            cache: &c3,
            dentro: &duble,
        };
        b3.baixar(&u).await.expect("cortado");
        assert_eq!(duble.chamadas(), 3);
    }

    #[tokio::test]
    async fn erro_nao_fica_guardado() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = BaixadorDuble::novo();
        let u = url("https://exemplo.com/pagina");
        let c = cache_em(&pasta, "dono", false);
        let b = BaixadorComCache {
            cache: &c,
            dentro: &duble,
        };
        duble.com_erro(true);
        assert!(b.baixar(&u).await.is_err());
        duble.com_erro(false);
        b.baixar(&u).await.expect("depois do erro");
        assert_eq!(duble.chamadas(), 2, "erro não pode ser guardado");
    }

    #[tokio::test]
    async fn foto_igual_em_todos_os_campos_e_largura_diferente_fotografa_de_novo() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = FotografoDuble::novo();
        let c1 = cache_em(&pasta, "dono", false);
        let f1 = FotografoComCache {
            cache: &c1,
            dentro: &duble,
        };
        let primeira = f1
            .fotografar("https://exemplo.com", None, 800)
            .await
            .expect("primeira foto");
        assert_eq!(duble.chamadas(), 1);

        let c2 = cache_em(&pasta, "dono", false);
        let f2 = FotografoComCache {
            cache: &c2,
            dentro: &duble,
        };
        let segunda = f2
            .fotografar("https://exemplo.com", None, 800)
            .await
            .expect("segunda foto");
        assert_eq!(duble.chamadas(), 1, "não deve fotografar de novo");
        assert_eq!(segunda.png, primeira.png);
        assert_eq!(segunda.cortada, primeira.cortada);
        assert_eq!(segunda.mudando, primeira.mudando);
        assert_eq!(segunda.nos, primeira.nos);
        assert_eq!(segunda.marcas, primeira.marcas);
        assert_eq!(segunda.html, primeira.html);
        assert_eq!(segunda.url, primeira.url);

        f2.fotografar("https://exemplo.com", None, 1200)
            .await
            .expect("largura diferente");
        assert_eq!(duble.chamadas(), 2, "largura diferente fotografa de novo");
    }

    #[tokio::test]
    async fn foto_mudando_ou_png_vazio_nao_fica_guardada() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = FotografoDuble::novo();
        let c = cache_em(&pasta, "dono", false);
        let f = FotografoComCache {
            cache: &c,
            dentro: &duble,
        };

        duble.com_mudando(true);
        f.fotografar("https://exemplo.com", None, 800)
            .await
            .expect("mudando");
        duble.com_mudando(false);
        f.fotografar("https://exemplo.com", None, 800)
            .await
            .expect("depois de mudando");
        assert_eq!(duble.chamadas(), 2, "foto mudando não fica guardada");

        duble.com_vazio(true);
        f.fotografar("https://exemplo.com/outra", None, 800)
            .await
            .expect("vazio");
        duble.com_vazio(false);
        f.fotografar("https://exemplo.com/outra", None, 800)
            .await
            .expect("depois de vazio");
        assert_eq!(duble.chamadas(), 4, "foto com png vazio não fica guardada");
    }

    #[tokio::test]
    async fn atualizar_sem_poder_guardar_nao_deixa_o_velho_voltar() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let duble = FotografoDuble::novo();
        for (atualizar, mudando, chamadas) in
            [(false, false, 1), (true, true, 2), (false, false, 3)]
        {
            duble.com_mudando(mudando);
            let c = cache_em(tmp.path(), "dono", atualizar);
            let f = FotografoComCache {
                cache: &c,
                dentro: &duble,
            };
            f.fotografar("https://exemplo.com", None, 800)
                .await
                .expect("foto");
            assert_eq!(duble.chamadas(), chamadas);
            assert_eq!(c.aviso(), None);
        }
    }

    #[tokio::test]
    async fn foto_do_clone_nunca_vem_do_cache() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let pasta = tmp.path().join("cache");
        let duble = FotografoDuble::novo();
        let c = cache_em(&pasta, "dono", false);
        let f = FotografoComCache {
            cache: &c,
            dentro: &duble,
        };
        f.fotografar("https://exemplo.com", None, 800)
            .await
            .expect("original");
        assert_eq!(duble.chamadas(), 1);
        f.fotografar("https://exemplo.com", Some("prévia"), 800)
            .await
            .expect("clone");
        assert_eq!(duble.chamadas(), 2, "local Some passa direto");
        f.fotografar("https://exemplo.com", Some("prévia"), 800)
            .await
            .expect("clone de novo");
        assert_eq!(duble.chamadas(), 3, "clone nunca vem do cache");
    }

    #[test]
    fn poda_tira_o_vencido_e_o_mais_velho_e_poupa_o_resto() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let criar = |nome: &str, horas: u64| {
            let caminho = tmp.path().join(nome);
            std::fs::write(&caminho, [0; 100]).expect("criar");
            let f = std::fs::File::options().write(true).open(&caminho);
            let quando = SystemTime::now() - Duration::from_secs(horas * 3600);
            f.expect("abrir").set_modified(quando).expect("data");
        };
        for (nome, horas) in [
            ("vencido.cache", 49),
            ("esquecido.1-2.tmp", 49),
            ("velho.cache", 5),
            ("novo.cache", 1),
            ("nota.txt", 99),
        ] {
            criar(nome, horas);
        }
        let nomes = || {
            let mut v: Vec<String> = std::fs::read_dir(tmp.path())
                .expect("pasta")
                .map(|e| e.expect("entrada").file_name().into_string().expect("nome"))
                .collect();
            v.sort();
            v
        };
        let c = cache_em(tmp.path(), "dono", false);
        assert_eq!(nomes(), ["nota.txt", "novo.cache", "velho.cache"]);
        c.podar(150);
        assert_eq!(nomes(), ["nota.txt", "novo.cache"]);
    }
}
