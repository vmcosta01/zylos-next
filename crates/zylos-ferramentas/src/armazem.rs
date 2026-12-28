//! Armazém de arquivos: camada virtual sobre o espaço de trabalho.
//!
//! Dois modos:
//! - [`Disco`]: lê e escreve direto no disco (comportamento atual).
//! - [`Sobreposicao`]: lê do disco por baixo, guarda escritas em memória; nada toca o
//!   disco até [`Sobreposicao::aplicar`]. Útil para rascunhos que só viram realidade
//!   com aprovação humana.
//!
//! A proteção de caminho (sem `..`, sem absoluto, sem link para fora) vale nos dois
//! modos — a validação acontece antes de qualquer leitura ou escrita.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::arquivos;
use crate::ErroFerramenta;

/// Limite total da sobreposição em memória (64 MiB).
pub const LIMITE_TOTAL_SOBREPOSICAO: usize = 64 * 1024 * 1024;

/// O que o armazém sabe fazer. As ferramentas `arquivos.*` chamam isto em vez de
/// tocar o disco direto.
pub trait Armazem: Send + Sync {
    /// Downcast para tipos concretos (necessário para `arquivos.aplicar`).
    fn as_any(&self) -> &dyn std::any::Any;
    /// Lê o conteúdo de um arquivo (relativo à raiz do espaço).
    fn ler(&self, caminho: &str) -> Result<Vec<u8>, ErroFerramenta>;
    /// Escreve `conteudo` em `caminho` (cria pastas se preciso).
    fn escrever(&self, caminho: &str, conteudo: &[u8]) -> Result<(), ErroFerramenta>;
    /// Apaga um arquivo. No modo sobreposição, esconde o arquivo de baixo.
    fn apagar(&self, caminho: &str) -> Result<bool, ErroFerramenta>;
    /// Lista entradas relativas a `pasta` (vazia = raiz). `recursivo` desce subpastas.
    fn listar(&self, pasta: &str, recursivo: bool) -> Result<Vec<Entrada>, ErroFerramenta>;
    /// Metadados de um caminho. `None` = não existe.
    fn metadados(&self, caminho: &str) -> Result<Option<Metadados>, ErroFerramenta>;
    /// Procura `padrao` (regex já compilada) nos arquivos de texto.
    fn procurar(
        &self,
        base: &str,
        re: &regex::Regex,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroFerramenta>;
}

/// Uma entrada devolvida por [`Armazem::listar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    /// Caminho relativo à raiz do espaço, sempre com `/`.
    pub caminho: String,
    pub tipo: TipoEntrada,
    /// Tamanho em bytes (só para arquivos; `None` para pastas).
    pub bytes: Option<u64>,
}

/// Tipo de entrada listada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoEntrada {
    Arquivo,
    Pasta,
}

/// Metadados mínimos de um arquivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadados {
    pub eh_pasta: bool,
    pub tamanho: u64,
}

/// Um achado de busca: `caminho:linha: trecho`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub caminho: String,
    pub linha: usize,
    pub trecho: String,
}

// ---------------------------------------------------------------------------
// Disco
// ---------------------------------------------------------------------------

/// Armazém que opera direto no disco, reaproveitando a validação de caminho de
/// [`arquivos::resolver`]. É o comportamento padrão e idêntico ao anterior.
pub struct Disco {
    raiz: PathBuf,
}

impl Disco {
    pub fn novo(raiz: PathBuf) -> Self {
        Self { raiz }
    }

    fn resolver(&self, rel: &str) -> Result<PathBuf, ErroFerramenta> {
        arquivos::resolver(&self.raiz, rel)
    }
}

impl Armazem for Disco {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ler(&self, caminho: &str) -> Result<Vec<u8>, ErroFerramenta> {
        let p = self.resolver(caminho)?;
        std::fs::read(&p).map_err(|e| ErroFerramenta::falhou(e.to_string()))
    }

    fn escrever(&self, caminho: &str, conteudo: &[u8]) -> Result<(), ErroFerramenta> {
        let p = self.resolver(caminho)?;
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        }
        std::fs::write(&p, conteudo).map_err(|e| ErroFerramenta::falhou(e.to_string()))
    }

    fn apagar(&self, caminho: &str) -> Result<bool, ErroFerramenta> {
        let p = self.resolver(caminho)?;
        match std::fs::remove_file(&p) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(ErroFerramenta::falhou(e.to_string())),
        }
    }

    fn listar(&self, pasta: &str, recursivo: bool) -> Result<Vec<Entrada>, ErroFerramenta> {
        let base = self.resolver(if pasta.is_empty() { "." } else { pasta })?;
        let profundidade = if recursivo { 20 } else { 1 };
        let mut itens = Vec::new();
        for e in walkdir::WalkDir::new(&base)
            .min_depth(1)
            .max_depth(profundidade)
            .follow_links(false)
            .sort_by_file_name()
        {
            let e = e.map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
            let md = e.metadata().ok();
            let (tipo, bytes) = if e.file_type().is_dir() {
                (TipoEntrada::Pasta, None)
            } else {
                (
                    TipoEntrada::Arquivo,
                    md.filter(|m| m.is_file()).map(|m| m.len()),
                )
            };
            itens.push(Entrada {
                caminho: arquivos::relativo_a_pub(&self.raiz, e.path()),
                tipo,
                bytes,
            });
        }
        Ok(itens)
    }

    fn metadados(&self, caminho: &str) -> Result<Option<Metadados>, ErroFerramenta> {
        let p = self.resolver(caminho)?;
        match std::fs::metadata(&p) {
            Ok(m) => Ok(Some(Metadados {
                eh_pasta: m.is_dir(),
                tamanho: if m.is_file() { m.len() } else { 0 },
            })),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ErroFerramenta::falhou(e.to_string())),
        }
    }

    fn procurar(
        &self,
        base: &str,
        re: &regex::Regex,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroFerramenta> {
        let base_path = self.resolver(if base.is_empty() { "." } else { base })?;
        let mut achados = Vec::new();
        'fora: for e in walkdir::WalkDir::new(&base_path)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
        {
            if e.metadata()
                .map(|m| m.len() as usize > arquivos::MAX_BYTES)
                .unwrap_or(true)
            {
                continue;
            }
            let Ok(texto) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            for (i, linha) in texto.lines().enumerate() {
                if re.is_match(linha) {
                    let trecho: String = linha.chars().take(300).collect();
                    achados.push(Achado {
                        caminho: arquivos::relativo_a_pub(&self.raiz, e.path()),
                        linha: i + 1,
                        trecho,
                    });
                    if achados.len() >= limite {
                        break 'fora;
                    }
                }
            }
        }
        Ok(achados)
    }
}

// ---------------------------------------------------------------------------
// Sobreposição
// ---------------------------------------------------------------------------

/// Estado de um arquivo na sobreposição.
#[derive(Debug, Clone)]
enum Estado {
    /// Escrito/alterado nesta sessão.
    Modificado(Vec<u8>),
    /// Apagado nesta sessão (esconde o disco).
    Apagado,
}

/// Armazém overlay: lê do disco por baixo e guarda as mudanças em memória. Nada
/// toca o disco até [`aplicar`](Sobreposicao::aplicar).
pub struct Sobreposicao {
    /// O disco por baixo (leitura e listagem do que não foi mudado).
    disco: Disco,
    mudancas: Arc<Mutex<HashMap<String, Estado>>>,
    /// Bytes totais guardados em memória (soma dos `Modificado`).
    usados: Arc<Mutex<usize>>,
    /// Limite total em bytes.
    limite_total: usize,
}

impl Sobreposicao {
    pub fn novo(raiz: PathBuf) -> Self {
        Self::com_limite(raiz, LIMITE_TOTAL_SOBREPOSICAO)
    }

    pub fn com_limite(raiz: PathBuf, limite_total: usize) -> Self {
        Self {
            disco: Disco::novo(raiz),
            mudancas: Arc::new(Mutex::new(HashMap::new())),
            usados: Arc::new(Mutex::new(0)),
            limite_total,
        }
    }

    fn resolver(&self, rel: &str) -> Result<PathBuf, ErroFerramenta> {
        self.disco.resolver(rel)
    }

    fn normalizar(rel: &str) -> String {
        rel.trim().replace('\\', "/")
    }

    /// Devolve o resumo das mudanças pendentes (para mostrar ao humano antes de
    /// aplicar). Cada entrada é `(caminho, ação)`.
    pub fn resumo(&self) -> Vec<(String, &'static str)> {
        let m = self.mudancas.lock().expect("mutex envenenado");
        let mut v: Vec<_> = m
            .iter()
            .map(|(c, e)| {
                let acao = match e {
                    Estado::Modificado(_) => "modificado",
                    Estado::Apagado => "apagado",
                };
                (c.clone(), acao)
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }

    /// Diffs das mudanças pendentes, em ordem de caminho, contra o disco.
    pub fn diffs(&self) -> Result<Vec<String>, ErroFerramenta> {
        let m = self.mudancas.lock().expect("mutex envenenado");
        let mut v: Vec<(&String, &Estado)> = m.iter().collect();
        v.sort_by(|a, b| a.0.cmp(b.0));
        let mut saida = Vec::new();
        for (caminho, estado) in v {
            match estado {
                Estado::Modificado(novo) => {
                    let p = self.resolver(caminho)?;
                    match std::fs::read(&p) {
                        Ok(antes) => {
                            match (String::from_utf8(antes), String::from_utf8(novo.clone())) {
                                (Ok(antes), Ok(depois)) => {
                                    if antes != depois {
                                        saida.push(crate::diff::unificado(
                                            caminho,
                                            Some(&antes),
                                            &depois,
                                        ));
                                    }
                                }
                                _ => saida.push(format!("{caminho}: arquivo binário mudou")),
                            }
                        }
                        Err(_) => saida.push(crate::diff::unificado(
                            caminho,
                            None,
                            &String::from_utf8_lossy(novo),
                        )),
                    }
                }
                Estado::Apagado => {
                    let p = self.resolver(caminho)?;
                    if p.exists() {
                        saida.push(format!("apagado: {caminho}"));
                    }
                }
            }
        }
        Ok(saida)
    }

    /// Aplica todas as mudanças pendentes ao disco. Sem chamada = nada sai da memória.
    pub fn aplicar(&self) -> Result<ResumoAplicacao, ErroFerramenta> {
        let mut m = self.mudancas.lock().expect("mutex envenenado");
        let mut criados = 0usize;
        let mut alterados = 0usize;
        let mut apagados = 0usize;
        // Ordena para garantir que pastas são criadas antes dos filhos.
        let mut entradas: Vec<_> = m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        entradas.sort_by(|a, b| a.0.cmp(&b.0));
        // Cada mudança sai do mapa só depois de gravada: se algo falhar no meio, o que
        // faltou continua pendente (e `usados` volta a refletir o que sobrou).
        let mut resultado = Ok(());
        for (rel, estado) in entradas {
            let feito = (|| -> Result<(), ErroFerramenta> {
                let p = self.resolver(&rel)?;
                let falhou = |e: std::io::Error| ErroFerramenta::falhou(e.to_string());
                match estado {
                    Estado::Modificado(bytes) => {
                        if let Some(pai) = p.parent() {
                            std::fs::create_dir_all(pai).map_err(falhou)?;
                        }
                        let existia = p.exists();
                        std::fs::write(&p, &bytes).map_err(falhou)?;
                        if existia {
                            alterados += 1;
                        } else {
                            criados += 1;
                        }
                    }
                    Estado::Apagado => match std::fs::remove_file(&p) {
                        Ok(()) => apagados += 1,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                        Err(e) => return Err(falhou(e)),
                    },
                }
                Ok(())
            })();
            match feito {
                Ok(()) => {
                    m.remove(&rel);
                }
                Err(e) => {
                    resultado = Err(e);
                    break;
                }
            }
        }
        *self.usados.lock().expect("mutex envenenado") = m
            .values()
            .map(|e| match e {
                Estado::Modificado(b) => b.len(),
                Estado::Apagado => 0,
            })
            .sum();
        resultado?;
        Ok(ResumoAplicacao {
            criados,
            alterados,
            apagados,
        })
    }
}

/// Resultado de [`Sobreposicao::aplicar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumoAplicacao {
    pub criados: usize,
    pub alterados: usize,
    pub apagados: usize,
}

impl Armazem for Sobreposicao {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ler(&self, caminho: &str) -> Result<Vec<u8>, ErroFerramenta> {
        let chave = Self::normalizar(caminho);
        {
            let m = self.mudancas.lock().expect("mutex envenenado");
            if let Some(e) = m.get(&chave) {
                return match e {
                    Estado::Modificado(b) => Ok(b.clone()),
                    Estado::Apagado => Err(ErroFerramenta::falhou(
                        "arquivo apagado nesta sessão (não existe mais)",
                    )),
                };
            }
        }
        // Cai pro disco.
        let p = self.resolver(caminho)?;
        std::fs::read(&p).map_err(|e| ErroFerramenta::falhou(e.to_string()))
    }

    fn escrever(&self, caminho: &str, conteudo: &[u8]) -> Result<(), ErroFerramenta> {
        if conteudo.len() > arquivos::MAX_BYTES {
            return Err(ErroFerramenta::falhou(format!(
                "arquivo de {} bytes passa do limite de {}",
                conteudo.len(),
                arquivos::MAX_BYTES
            )));
        }
        let chave = Self::normalizar(caminho);
        // Validação de caminho (mesma regra do disco).
        let _ = self.resolver(caminho)?;
        let mut usados = self.usados.lock().expect("mutex envenenado");
        let mut m = self.mudancas.lock().expect("mutex envenenado");
        // Subtrai o tamanho anterior desta chave, se houver.
        if let Some(Estado::Modificado(antigo)) = m.get(&chave) {
            *usados = usados.saturating_sub(antigo.len());
        }
        let novo_total = *usados + conteudo.len();
        if novo_total > self.limite_total {
            return Err(ErroFerramenta::falhou(format!(
                "sobreposição passaria de {} MiB (limite {} MiB)",
                novo_total / (1024 * 1024),
                self.limite_total / (1024 * 1024)
            )));
        }
        *usados = novo_total;
        m.insert(chave, Estado::Modificado(conteudo.to_vec()));
        Ok(())
    }

    fn apagar(&self, caminho: &str) -> Result<bool, ErroFerramenta> {
        let chave = Self::normalizar(caminho);
        let _ = self.resolver(caminho)?;
        let mut usados = self.usados.lock().expect("mutex envenenado");
        let mut m = self.mudancas.lock().expect("mutex envenenado");
        if let Some(Estado::Modificado(antigo)) = m.get(&chave) {
            *usados = usados.saturating_sub(antigo.len());
        }
        let ja_apagado = matches!(m.get(&chave), Some(Estado::Apagado));
        if !ja_apagado {
            m.insert(chave, Estado::Apagado);
        }
        // Se nunca esteve no disco nem na memória, ainda marcamos como apagado
        // (idempotente). O caller decide se quer tratar como "não existia".
        Ok(!ja_apagado)
    }

    fn listar(&self, pasta: &str, recursivo: bool) -> Result<Vec<Entrada>, ErroFerramenta> {
        let prefixo = if pasta.is_empty() || pasta == "." {
            String::new()
        } else {
            let mut p = Self::normalizar(pasta);
            if !p.ends_with('/') {
                p.push('/');
            }
            p
        };
        let m = self.mudancas.lock().expect("mutex envenenado");
        // Lista do disco primeiro. A pasta pode existir só aqui, por causa de um arquivo novo.
        let so_na_memoria = !prefixo.is_empty()
            && self.disco.metadados(pasta)?.is_none()
            && m.iter().any(|(chave, estado)| {
                matches!(estado, Estado::Modificado(_)) && chave.starts_with(&prefixo)
            });
        let base_disco = if so_na_memoria {
            Vec::new()
        } else {
            self.disco.listar(pasta, recursivo)?
        };
        // Remove entradas apagadas e substitui tamanhos dos modificados.
        let mut mapa: BTreeMap<String, Entrada> = BTreeMap::new();
        for e in base_disco {
            let chave = Self::normalizar(&e.caminho);
            match m.get(&chave) {
                Some(Estado::Apagado) => {}
                Some(Estado::Modificado(b)) => {
                    mapa.insert(
                        chave.clone(),
                        Entrada {
                            caminho: e.caminho,
                            tipo: TipoEntrada::Arquivo,
                            bytes: Some(b.len() as u64),
                        },
                    );
                }
                None => {
                    mapa.insert(chave, e);
                }
            }
        }
        // Adiciona arquivos novos (que não existem no disco).
        for (chave, estado) in m.iter() {
            if let Estado::Modificado(b) = estado {
                if !mapa.contains_key(chave) {
                    // Só entra se estiver dentro da pasta pedida.
                    let dentro = prefixo.is_empty()
                        || chave.starts_with(&prefixo)
                        || (!recursivo && chave_parent(chave) == prefixo.trim_end_matches('/'));
                    if dentro {
                        mapa.insert(
                            chave.clone(),
                            Entrada {
                                caminho: chave.clone(),
                                tipo: TipoEntrada::Arquivo,
                                bytes: Some(b.len() as u64),
                            },
                        );
                    }
                }
            }
        }
        // Pastas implícitas de arquivos novos na sobreposição.
        let chaves_novas: Vec<String> = mapa.keys().cloned().collect();
        for c in chaves_novas {
            let mut pai = chave_parent(&c);
            while !pai.is_empty() {
                if !mapa.contains_key(&pai) {
                    mapa.insert(
                        pai.clone(),
                        Entrada {
                            caminho: pai.clone(),
                            tipo: TipoEntrada::Pasta,
                            bytes: None,
                        },
                    );
                }
                pai = chave_parent(&pai);
            }
        }
        Ok(mapa.into_values().collect())
    }

    fn metadados(&self, caminho: &str) -> Result<Option<Metadados>, ErroFerramenta> {
        let chave = Self::normalizar(caminho);
        {
            let m = self.mudancas.lock().expect("mutex envenenado");
            if let Some(e) = m.get(&chave) {
                return Ok(match e {
                    Estado::Modificado(b) => Some(Metadados {
                        eh_pasta: false,
                        tamanho: b.len() as u64,
                    }),
                    Estado::Apagado => None,
                });
            }
        }
        // Disco.
        let p = self.resolver(caminho)?;
        match std::fs::metadata(&p) {
            Ok(m) => Ok(Some(Metadados {
                eh_pasta: m.is_dir(),
                tamanho: if m.is_file() { m.len() } else { 0 },
            })),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ErroFerramenta::falhou(e.to_string())),
        }
    }

    fn procurar(
        &self,
        base: &str,
        re: &regex::Regex,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroFerramenta> {
        // Procura no disco e sobrepõe com os arquivos em memória.
        let disco = self.disco.procurar(base, re, limite)?;
        let m = self.mudancas.lock().expect("mutex envenenado");
        let prefixo = if base.is_empty() || base == "." {
            String::new()
        } else {
            let mut p = Self::normalizar(base);
            if !p.ends_with('/') {
                p.push('/');
            }
            p
        };
        let mut mapa: BTreeMap<(String, usize), Achado> = BTreeMap::new();
        for a in disco {
            let chave = Self::normalizar(&a.caminho);
            if !matches!(m.get(&chave), Some(Estado::Apagado)) {
                mapa.insert((chave, a.linha), a);
            }
        }
        // Busca nos modificados.
        for (chave, estado) in m.iter() {
            if let Estado::Modificado(bytes) = estado {
                if !prefixo.is_empty() && !chave.starts_with(&prefixo) {
                    continue;
                }
                if let Ok(texto) = std::str::from_utf8(bytes) {
                    for (i, linha) in texto.lines().enumerate() {
                        if re.is_match(linha) {
                            let trecho: String = linha.chars().take(300).collect();
                            mapa.insert(
                                (chave.clone(), i + 1),
                                Achado {
                                    caminho: chave.clone(),
                                    linha: i + 1,
                                    trecho,
                                },
                            );
                            if mapa.len() >= limite {
                                break;
                            }
                        }
                    }
                }
            }
        }
        Ok(mapa.into_values().take(limite).collect())
    }
}

fn chave_parent(chave: &str) -> String {
    match chave.rfind('/') {
        Some(i) => chave[..i].to_string(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raiz_canonica(d: &tempfile::TempDir) -> PathBuf {
        d.path().canonicalize().unwrap()
    }

    #[test]
    fn disco_escreve_le_apaga() {
        let d = tempfile::tempdir().unwrap();
        let a = Disco::novo(raiz_canonica(&d));
        a.escrever("a.txt", b"oi").unwrap();
        assert_eq!(a.ler("a.txt").unwrap(), b"oi");
        assert!(a.apagar("a.txt").unwrap());
        assert!(!a.apagar("a.txt").unwrap());
        assert!(a.metadados("a.txt").unwrap().is_none());
    }

    #[test]
    fn sobreposicao_nao_toca_o_disco() {
        let d = tempfile::tempdir().unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        a.escrever("novo.txt", b"x").unwrap();
        assert!(!d.path().join("novo.txt").exists());
        assert_eq!(a.ler("novo.txt").unwrap(), b"x");
    }

    #[test]
    fn sobreposicao_esconde_arquivo_de_baixo() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("velho.txt"), b"disco").unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        a.apagar("velho.txt").unwrap();
        assert!(a.metadados("velho.txt").unwrap().is_none());
        assert!(a.ler("velho.txt").is_err());
        // Disco continua intacto.
        assert!(d.path().join("velho.txt").exists());
    }

    #[test]
    fn sobreposicao_aplicar_grava_no_disco() {
        let d = tempfile::tempdir().unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        a.escrever("x.txt", b"memoria").unwrap();
        let r = a.aplicar().unwrap();
        assert_eq!(r.criados, 1);
        assert_eq!(std::fs::read(d.path().join("x.txt")).unwrap(), b"memoria");
    }

    #[test]
    fn sobreposicao_limite_de_memoria() {
        let d = tempfile::tempdir().unwrap();
        let a = Sobreposicao::com_limite(raiz_canonica(&d), 10);
        a.escrever("a.txt", b"12345").unwrap();
        let err = a.escrever("b.txt", b"123456").unwrap_err();
        assert!(err.to_string().contains("limite"));
    }

    #[test]
    fn sobreposicao_caminho_fora_recusado() {
        let d = tempfile::tempdir().unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        let err = a.escrever("../fora.txt", b"x").unwrap_err();
        assert!(matches!(err, ErroFerramenta::ArgumentosInvalidos(_)));
    }

    #[test]
    fn aplicar_com_falha_preserva_pendentes() {
        let d = tempfile::tempdir().unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        a.escrever("a.txt", b"ok").unwrap();
        a.escrever("b/c.txt", b"falha").unwrap();
        // Um arquivo comum chamado "b" no disco faz a criação da pasta "b" falhar.
        std::fs::write(d.path().join("b"), b"bloqueio").unwrap();
        assert!(a.aplicar().is_err());
        let resumo = a.resumo();
        assert!(resumo.iter().any(|(c, _)| c == "b/c.txt"), "{resumo:?}");
        assert!(!resumo.iter().any(|(c, _)| c == "a.txt"), "{resumo:?}");
        assert_eq!(std::fs::read(d.path().join("a.txt")).unwrap(), b"ok");
    }

    #[test]
    fn sobreposicao_listar_mistura_disco_e_memoria() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("disco.txt"), b"d").unwrap();
        let a = Sobreposicao::novo(raiz_canonica(&d));
        a.escrever("novo.txt", b"n").unwrap();
        a.apagar("disco.txt").unwrap();
        let lista = a.listar("", false).unwrap();
        let nomes: Vec<&str> = lista.iter().map(|e| e.caminho.as_str()).collect();
        assert!(nomes.contains(&"novo.txt"));
        assert!(!nomes.contains(&"disco.txt"));
    }
}
