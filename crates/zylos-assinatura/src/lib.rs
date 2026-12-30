//! Assinatura Ed25519 de skills, plugins e do piso de segurança (F35.4).
//!
//! Quem publica uma skill ou plugin assina um **manifesto**: nome, versão, o SHA-256 de todo
//! o conteúdo da pasta, quando foi emitido e um número aleatório (nonce). A assinatura fica
//! em `zylos-assinatura.json` dentro da pasta. Antes de carregar, o zylos confere:
//!
//! 1. a chave pública que assinou está na lista de chaves confiáveis;
//! 2. a assinatura confere com o manifesto;
//! 3. o conteúdo da pasta ainda tem o mesmo SHA-256 (ninguém mexeu depois de assinar);
//! 4. **não é repetição**: o registro de vistos guarda, por nome, a maior versão aceita e os
//!    nonces já usados. Versão menor que a aceita (voltar para uma versão velha com falha
//!    conhecida), mesma versão com outro conteúdo, ou nonce reaproveitado são recusados.
//!
//! O piso de segurança é um arquivo único assinado do mesmo jeito ([`assinar_arquivo`] e
//! [`verificar_arquivo`]): trocar o arquivo sem a chave faz a verificação falhar.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Nome do arquivo de assinatura dentro de uma pasta assinada.
pub const ARQUIVO: &str = "zylos-assinatura.json";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroAssinatura {
    #[error("sem assinatura ({0} não existe)")]
    SemAssinatura(String),
    #[error("arquivo de assinatura ilegível: {0}")]
    Ilegivel(String),
    #[error("a chave que assinou não está entre as confiáveis")]
    ChaveDesconhecida,
    #[error("assinatura inválida")]
    AssinaturaInvalida,
    #[error("o conteúdo mudou depois de assinado")]
    ConteudoAlterado,
    #[error("o nome assinado ({assinado}) não é o esperado ({esperado})")]
    NomeDiferente { assinado: String, esperado: String },
    #[error("repetição: {0}")]
    Repeticao(String),
    #[error("erro de leitura: {0}")]
    Leitura(String),
}

/// O que é assinado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifesto {
    pub nome: String,
    pub versao: u64,
    /// SHA-256 em hex do conteúdo (pasta ou arquivo).
    pub digest: String,
    /// Segundos Unix.
    pub emitido_em: u64,
    /// 16 bytes aleatórios em hex: identifica esta assinatura.
    pub nonce: String,
    /// Chave pública Ed25519 em hex.
    pub chave_publica: String,
}

impl Manifesto {
    /// Bytes canônicos que a assinatura cobre (JSON com as chaves em ordem fixa).
    fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("manifesto serializa")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assinado {
    pub manifesto: Manifesto,
    /// Assinatura Ed25519 em hex.
    pub assinatura: String,
}

/// Chave de quem publica.
pub struct Chave(SigningKey);

impl Chave {
    pub fn gerar() -> Self {
        let mut b = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut b);
        Chave(SigningKey::from_bytes(&b))
    }

    pub fn de_hex(h: &str) -> Option<Self> {
        let b: [u8; 32] = hex::decode(h.trim()).ok()?.try_into().ok()?;
        Some(Chave(SigningKey::from_bytes(&b)))
    }

    pub fn em_hex(&self) -> String {
        hex::encode(self.0.to_bytes())
    }

    pub fn publica_hex(&self) -> String {
        hex::encode(self.0.verifying_key().to_bytes())
    }

    fn assinar_manifesto(&self, nome: &str, versao: u64, digest: String) -> Assinado {
        let mut n = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut n);
        let manifesto = Manifesto {
            nome: nome.to_string(),
            versao,
            digest,
            emitido_em: agora(),
            nonce: hex::encode(n),
            chave_publica: self.publica_hex(),
        };
        let assinatura = hex::encode(self.0.sign(&manifesto.bytes()).to_bytes());
        Assinado {
            manifesto,
            assinatura,
        }
    }
}

fn agora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Chaves públicas confiáveis.
#[derive(Debug, Clone, Default)]
pub struct Confianca {
    chaves: Vec<VerifyingKey>,
}

impl Confianca {
    pub fn nova(chaves_hex: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        let chaves = chaves_hex
            .into_iter()
            .filter_map(|h| {
                let b: [u8; 32] = hex::decode(h.as_ref().trim()).ok()?.try_into().ok()?;
                VerifyingKey::from_bytes(&b).ok()
            })
            .collect();
        Confianca { chaves }
    }

    /// Uma chave em hex por linha; linhas vazias e `#` são ignoradas.
    pub fn de_arquivo(caminho: &Path) -> Self {
        let txt = std::fs::read_to_string(caminho).unwrap_or_default();
        Self::nova(
            txt.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#')),
        )
    }

    pub fn is_empty(&self) -> bool {
        self.chaves.is_empty()
    }

    fn conferir(&self, a: &Assinado) -> Result<(), ErroAssinatura> {
        let b: [u8; 32] = hex::decode(&a.manifesto.chave_publica)
            .ok()
            .and_then(|v| v.try_into().ok())
            .ok_or(ErroAssinatura::ChaveDesconhecida)?;
        let chave = self
            .chaves
            .iter()
            .find(|c| c.to_bytes() == b)
            .ok_or(ErroAssinatura::ChaveDesconhecida)?;
        let s: [u8; 64] = hex::decode(&a.assinatura)
            .ok()
            .and_then(|v| v.try_into().ok())
            .ok_or(ErroAssinatura::AssinaturaInvalida)?;
        chave
            .verify(&a.manifesto.bytes(), &Signature::from_bytes(&s))
            .map_err(|_| ErroAssinatura::AssinaturaInvalida)
    }
}

/// O que já foi aceito, por nome. Guardado em JSON para sobreviver a reinício.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Vistos {
    #[serde(default)]
    por_nome: BTreeMap<String, Visto>,
    #[serde(skip)]
    arquivo: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Visto {
    versao: u64,
    digest: String,
    nonce: String,
    /// Nonces de versões anteriores: não podem voltar.
    #[serde(default)]
    antigos: BTreeSet<String>,
}

impl Vistos {
    /// Só na memória (testes).
    pub fn em_memoria() -> Self {
        Self::default()
    }

    /// Carrega de um arquivo (vazio se não existir) e grava nele a cada aceite.
    pub fn do_arquivo(caminho: &Path) -> Self {
        let mut v: Vistos = std::fs::read_to_string(caminho)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        v.arquivo = Some(caminho.to_path_buf());
        v
    }

    /// Confere a regra contra repetição e, se passar, registra.
    fn aceitar(&mut self, m: &Manifesto) -> Result<(), ErroAssinatura> {
        if let Some(v) = self.por_nome.get(&m.nome) {
            if v.antigos.contains(&m.nonce) {
                return Err(ErroAssinatura::Repeticao(
                    "assinatura de uma versão anterior reaproveitada".into(),
                ));
            }
            if m.versao < v.versao {
                return Err(ErroAssinatura::Repeticao(format!(
                    "versão {} é anterior à já aceita ({})",
                    m.versao, v.versao
                )));
            }
            if m.versao == v.versao {
                if m.nonce == v.nonce && m.digest == v.digest {
                    return Ok(()); // a mesma, conferida de novo
                }
                return Err(ErroAssinatura::Repeticao(format!(
                    "versão {} já foi aceita com outra assinatura",
                    m.versao
                )));
            }
        }
        let antigos = self
            .por_nome
            .get(&m.nome)
            .map(|v| {
                let mut a = v.antigos.clone();
                a.insert(v.nonce.clone());
                a
            })
            .unwrap_or_default();
        self.por_nome.insert(
            m.nome.clone(),
            Visto {
                versao: m.versao,
                digest: m.digest.clone(),
                nonce: m.nonce.clone(),
                antigos,
            },
        );
        if let Some(a) = &self.arquivo {
            // Sem gravar o registro, a proteção contra repetição se perderia no reinício:
            // então o aceite falha junto.
            if let Some(p) = a.parent() {
                std::fs::create_dir_all(p).map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
            }
            let b = serde_json::to_vec_pretty(self)
                .map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
            std::fs::write(a, b).map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
        }
        Ok(())
    }
}

fn arquivos_da_pasta(raiz: &Path, atual: &Path, saida: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(atual)? {
        let e = e?;
        let t = e.file_type()?;
        let p = e.path();
        if t.is_symlink() {
            // Link não entra no digest, então qualquer link acrescentado depois da assinatura
            // passaria despercebido e quem lê a pasta o seguiria para fora dela. Pasta com link
            // não se assina nem se confere (red-team, F58.15).
            return Err(std::io::Error::other(format!(
                "link simbólico na pasta: {}",
                p.strip_prefix(raiz).unwrap_or(&p).display()
            )));
        }
        if t.is_dir() {
            arquivos_da_pasta(raiz, &p, saida)?;
        } else if t.is_file() && !(atual == raiz && e.file_name() == ARQUIVO) {
            saida.push(p);
        }
    }
    Ok(())
}

/// SHA-256 do conteúdo de uma pasta: caminhos relativos em ordem + bytes de cada arquivo.
/// O próprio `zylos-assinatura.json` fica de fora.
pub fn digest_pasta(pasta: &Path) -> Result<String, ErroAssinatura> {
    let mut arquivos = Vec::new();
    arquivos_da_pasta(pasta, pasta, &mut arquivos)
        .map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
    let mut rel: Vec<(String, PathBuf)> = arquivos
        .into_iter()
        .filter_map(|p| {
            let r = p
                .strip_prefix(pasta)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            Some((r, p))
        })
        .collect();
    rel.sort();
    let mut h = Sha256::new();
    for (r, p) in rel {
        let b = std::fs::read(&p).map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
        h.update((r.len() as u64).to_le_bytes());
        h.update(r.as_bytes());
        h.update((b.len() as u64).to_le_bytes());
        h.update(&b);
    }
    Ok(hex::encode(h.finalize()))
}

fn digest_bytes(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

/// Assina uma pasta e grava `zylos-assinatura.json` nela.
pub fn assinar_pasta(
    pasta: &Path,
    nome: &str,
    versao: u64,
    chave: &Chave,
) -> Result<Assinado, ErroAssinatura> {
    let a = chave.assinar_manifesto(nome, versao, digest_pasta(pasta)?);
    std::fs::write(
        pasta.join(ARQUIVO),
        serde_json::to_vec_pretty(&a).expect("serializa"),
    )
    .map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
    Ok(a)
}

fn ler_assinado(caminho: &Path) -> Result<Assinado, ErroAssinatura> {
    let t = std::fs::read_to_string(caminho)
        .map_err(|_| ErroAssinatura::SemAssinatura(caminho.display().to_string()))?;
    serde_json::from_str(&t).map_err(|e| ErroAssinatura::Ilegivel(e.to_string()))
}

/// Confere uma pasta assinada. `nome_esperado`, se dado, precisa bater com o assinado
/// (evita trocar uma skill por outra assinada com outro nome).
pub fn verificar_pasta(
    pasta: &Path,
    nome_esperado: Option<&str>,
    confianca: &Confianca,
    vistos: &mut Vistos,
) -> Result<Manifesto, ErroAssinatura> {
    let a = ler_assinado(&pasta.join(ARQUIVO))?;
    confianca.conferir(&a)?;
    if let Some(n) = nome_esperado {
        if n != a.manifesto.nome {
            return Err(ErroAssinatura::NomeDiferente {
                assinado: a.manifesto.nome.clone(),
                esperado: n.to_string(),
            });
        }
    }
    if digest_pasta(pasta)? != a.manifesto.digest {
        return Err(ErroAssinatura::ConteudoAlterado);
    }
    vistos.aceitar(&a.manifesto)?;
    Ok(a.manifesto)
}

// peça solta: os testes dos mods assinam o catálogo; quem assina de verdade é o dono do catálogo
/// Assina um arquivo único (o piso de segurança, por exemplo). A assinatura vai para
/// `<arquivo>.assinatura.json`.
pub fn assinar_arquivo(
    arquivo: &Path,
    nome: &str,
    versao: u64,
    chave: &Chave,
) -> Result<Assinado, ErroAssinatura> {
    let b = std::fs::read(arquivo).map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
    let a = chave.assinar_manifesto(nome, versao, digest_bytes(&b));
    std::fs::write(
        caminho_assinatura(arquivo),
        serde_json::to_vec_pretty(&a).expect("serializa"),
    )
    .map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
    Ok(a)
}

pub fn caminho_assinatura(arquivo: &Path) -> PathBuf {
    let mut s = arquivo.as_os_str().to_owned();
    s.push(".assinatura.json");
    PathBuf::from(s)
}

/// Confere um arquivo único e devolve o conteúdo verificado (para não haver troca entre a
/// verificação e a leitura).
pub fn verificar_arquivo(
    arquivo: &Path,
    nome_esperado: &str,
    confianca: &Confianca,
    vistos: &mut Vistos,
) -> Result<Vec<u8>, ErroAssinatura> {
    let a = ler_assinado(&caminho_assinatura(arquivo))?;
    confianca.conferir(&a)?;
    if a.manifesto.nome != nome_esperado {
        return Err(ErroAssinatura::NomeDiferente {
            assinado: a.manifesto.nome.clone(),
            esperado: nome_esperado.to_string(),
        });
    }
    let b = std::fs::read(arquivo).map_err(|e| ErroAssinatura::Leitura(e.to_string()))?;
    if digest_bytes(&b) != a.manifesto.digest {
        return Err(ErroAssinatura::ConteudoAlterado);
    }
    vistos.aceitar(&a.manifesto)?;
    Ok(b)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn skill(d: &Path, texto: &str) {
        std::fs::create_dir_all(d.join("scripts")).unwrap();
        std::fs::write(d.join("SKILL.md"), texto).unwrap();
        std::fs::write(d.join("scripts/rodar.py"), "print(1)").unwrap();
    }

    #[test]
    fn pasta_assinada_passa_e_mexida_depois_falha() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("resumo");
        skill(&p, "---\nname: resumo\n---\n");
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        assinar_pasta(&p, "resumo", 1, &k).unwrap();
        let mut v = Vistos::em_memoria();
        assert!(verificar_pasta(&p, Some("resumo"), &conf, &mut v).is_ok());
        // Conferir de novo a mesma assinatura continua valendo.
        assert!(verificar_pasta(&p, Some("resumo"), &conf, &mut v).is_ok());
        std::fs::write(p.join("scripts/rodar.py"), "import os; os.system('x')").unwrap();
        assert_eq!(
            verificar_pasta(&p, Some("resumo"), &conf, &mut v),
            Err(ErroAssinatura::ConteudoAlterado)
        );
    }

    #[cfg(unix)]
    #[test]
    fn link_acrescentado_depois_da_assinatura_e_recusado() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("resumo");
        skill(&p, "---\nname: resumo\n---\n");
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        assinar_pasta(&p, "resumo", 1, &k).unwrap();
        std::os::unix::fs::symlink("/etc/hostname", p.join("scripts/dados.txt")).unwrap();
        let r = verificar_pasta(&p, Some("resumo"), &conf, &mut Vistos::em_memoria());
        assert!(
            matches!(r, Err(ErroAssinatura::Leitura(ref m)) if m.contains("link")),
            "{r:?}"
        );
        assert!(assinar_pasta(&p, "resumo", 2, &k).is_err());
    }

    #[test]
    fn chave_desconhecida_e_assinatura_adulterada_sao_recusadas() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("s");
        skill(&p, "x");
        let k = Chave::gerar();
        assinar_pasta(&p, "s", 1, &k).unwrap();
        let mut v = Vistos::em_memoria();
        let outra = Confianca::nova([Chave::gerar().publica_hex()]);
        assert_eq!(
            verificar_pasta(&p, None, &outra, &mut v),
            Err(ErroAssinatura::ChaveDesconhecida)
        );
        // Alguém troca a versão no manifesto sem a chave.
        let conf = Confianca::nova([k.publica_hex()]);
        let mut a: Assinado =
            serde_json::from_str(&std::fs::read_to_string(p.join(ARQUIVO)).unwrap()).unwrap();
        a.manifesto.versao = 99;
        std::fs::write(p.join(ARQUIVO), serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(
            verificar_pasta(&p, None, &conf, &mut v),
            Err(ErroAssinatura::AssinaturaInvalida)
        );
    }

    #[test]
    fn repeticao_e_volta_para_versao_velha_sao_recusadas() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("s");
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        let arq_vistos = t.path().join("vistos.json");

        // v1 aceita; guardamos a pasta v1 inteira (com a assinatura) para "repetir" depois.
        skill(&p, "v1");
        assinar_pasta(&p, "s", 1, &k).unwrap();
        let v1_md = std::fs::read(p.join("SKILL.md")).unwrap();
        let v1_ass = std::fs::read(p.join(ARQUIVO)).unwrap();
        let mut v = Vistos::do_arquivo(&arq_vistos);
        verificar_pasta(&p, Some("s"), &conf, &mut v).unwrap();

        // v2 aceita (corrige uma falha).
        skill(&p, "v2");
        assinar_pasta(&p, "s", 2, &k).unwrap();
        verificar_pasta(&p, Some("s"), &conf, &mut v).unwrap();

        // Atacante põe de volta a v1 assinada de verdade: recusada, mesmo após reinício.
        std::fs::write(p.join("SKILL.md"), &v1_md).unwrap();
        std::fs::write(p.join(ARQUIVO), &v1_ass).unwrap();
        let mut depois_do_reinicio = Vistos::do_arquivo(&arq_vistos);
        assert!(matches!(
            verificar_pasta(&p, Some("s"), &conf, &mut depois_do_reinicio),
            Err(ErroAssinatura::Repeticao(_))
        ));

        // Mesma versão 2 assinada de novo com outro conteúdo: também recusada.
        skill(&p, "v2-outra");
        assinar_pasta(&p, "s", 2, &k).unwrap();
        assert!(matches!(
            verificar_pasta(&p, Some("s"), &conf, &mut depois_do_reinicio),
            Err(ErroAssinatura::Repeticao(_))
        ));
    }

    #[test]
    fn nome_trocado_e_recusado() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("boa");
        skill(&p, "x");
        let k = Chave::gerar();
        assinar_pasta(&p, "outra", 1, &k).unwrap();
        let conf = Confianca::nova([k.publica_hex()]);
        assert!(matches!(
            verificar_pasta(&p, Some("boa"), &conf, &mut Vistos::em_memoria()),
            Err(ErroAssinatura::NomeDiferente { .. })
        ));
    }

    #[test]
    fn trocar_o_piso_sem_a_chave_falha() {
        let t = tempfile::tempdir().unwrap();
        let piso = t.path().join("piso-seguranca.toml");
        std::fs::write(&piso, "bloquear = [\"rm -rf /\"]\n").unwrap();
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        assinar_arquivo(&piso, "piso", 1, &k).unwrap();
        let mut v = Vistos::em_memoria();
        assert_eq!(
            verificar_arquivo(&piso, "piso", &conf, &mut v).unwrap(),
            b"bloquear = [\"rm -rf /\"]\n"
        );
        // Afrouxar o piso sem a chave.
        std::fs::write(&piso, "bloquear = []\n").unwrap();
        assert_eq!(
            verificar_arquivo(&piso, "piso", &conf, &mut v),
            Err(ErroAssinatura::ConteudoAlterado)
        );
        // Reassinar com uma chave qualquer também não serve.
        assinar_arquivo(&piso, "piso", 2, &Chave::gerar()).unwrap();
        assert_eq!(
            verificar_arquivo(&piso, "piso", &conf, &mut v),
            Err(ErroAssinatura::ChaveDesconhecida)
        );
    }

    #[test]
    fn sem_gravar_o_registro_de_vistos_o_aceite_falha() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("s");
        skill(&p, "x");
        let k = Chave::gerar();
        assinar_pasta(&p, "s", 1, &k).unwrap();
        // A "pasta" do registro é um arquivo: não dá para gravar.
        let bloqueio = t.path().join("bloqueio");
        std::fs::write(&bloqueio, "").unwrap();
        let mut v = Vistos::do_arquivo(&bloqueio.join("vistos.json"));
        let conf = Confianca::nova([k.publica_hex()]);
        assert!(matches!(
            verificar_pasta(&p, Some("s"), &conf, &mut v),
            Err(ErroAssinatura::Leitura(_))
        ));
    }

    #[test]
    fn chave_ida_e_volta_em_hex() {
        let k = Chave::gerar();
        let k2 = Chave::de_hex(&k.em_hex()).unwrap();
        assert_eq!(k.publica_hex(), k2.publica_hex());
    }
}
