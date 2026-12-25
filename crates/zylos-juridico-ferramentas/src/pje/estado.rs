//! O que o leitor do PJe guarda fora do espaço de trabalho do bot, por tenant: a trava da senha
//! recusada e as liberações de processo sigiloso. Só a pessoa mexe nelas, pelo cockpit.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use zylos_juridico::cnj::{ler, Numero};

const MOTIVO_MAX: usize = 300;

#[derive(Debug, Clone)]
pub struct Estado {
    pasta: PathBuf,
}

/// Quem liberou a leitura de um processo sigiloso, quando e por quê.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Liberacao {
    pub numero: String,
    pub quem: String,
    pub quando: String,
    pub motivo: String,
}

/// O tribunal recusou a senha: nada sai até a pessoa mandar tentar de novo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trava {
    pub quando: String,
    pub grau: u8,
}

/// A vez de falar com o tribunal: uma leitura por vez em cada tenant. Solta ao cair.
pub struct Vez(#[expect(dead_code, reason = "guardado só para soltar a trava ao cair")] File);

/// Os 20 dígitos do número, que são o nome da pasta do processo.
pub fn numero20(n: &Numero) -> String {
    n.formatado().chars().filter(char::is_ascii_digit).collect()
}

/// O número conferido (formato e dígito verificador).
pub fn conferir_numero(texto: &str) -> Result<Numero> {
    ler(texto)
        .filter(Numero::valido)
        .context("número de processo inválido: confira os 20 dígitos")
}

/// A pasta de um tenant numa área da casa: `casa/area/nome`.
pub(crate) fn pasta_do_tenant(casa: &Path, area: &str, tenant: &str) -> PathBuf {
    let simples = (1..=64).contains(&tenant.len())
        && tenant
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    // O ponto não cabe num nome simples, então um tenant não cai na pasta de outro.
    let nome = if simples {
        tenant.to_owned()
    } else {
        let hex: String = tenant.bytes().map(|b| format!("{b:02x}")).collect();
        format!("x.{hex}")
    };
    casa.join(area).join(nome)
}

impl Estado {
    pub fn novo(casa: &Path, tenant: &str) -> Self {
        Self {
            pasta: pasta_do_tenant(casa, "pje", tenant),
        }
    }

    /// Os nomes de 20 dígitos em `processos/`, em ordem; pasta ausente é lista vazia.
    pub fn processos(&self) -> Result<Vec<String>> {
        let pasta = self.pasta.join("processos");
        let mut nomes = Vec::new();
        let mut entradas = match fs::read_dir(&pasta) {
            Ok(e) => e,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(nomes),
            Err(e) => {
                return Err(e).with_context(|| format!("não consegui ler {}", pasta.display()))
            }
        };
        while let Some(entrada) = entradas.next() {
            let entrada = entrada?;
            let nome = entrada.file_name().to_string_lossy().into_owned();
            if nome.len() == 20 && nome.bytes().all(|b| b.is_ascii_digit()) {
                nomes.push(nome);
            }
        }
        nomes.sort();
        Ok(nomes)
    }

    pub fn pasta_do_processo(&self, numero20: &str) -> PathBuf {
        self.pasta.join("processos").join(numero20)
    }

    pub fn trava(&self) -> Result<Option<Trava>> {
        ler_json(&self.pasta.join("trava.json"))
    }

    pub fn travar(&self, grau: u8) -> Result<()> {
        gravar_json(
            &self.pasta.join("trava.json"),
            &Trava {
                quando: agora(),
                grau,
            },
        )
    }

    /// `true` se havia trava.
    pub fn destravar(&self) -> Result<bool> {
        match fs::remove_file(self.pasta.join("trava.json")) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    pub fn liberacoes(&self) -> Result<Vec<Liberacao>> {
        Ok(ler_json(&self.pasta.join("liberacoes.json"))?.unwrap_or_default())
    }

    pub fn liberado(&self, numero20: &str) -> Result<bool> {
        Ok(self.liberacoes()?.iter().any(|l| l.numero == numero20))
    }

    pub fn liberar(&self, numero: &str, quem: &str, motivo: &str) -> Result<Liberacao> {
        let numero = numero20(&conferir_numero(numero)?);
        let motivo = motivo.trim();
        if motivo.is_empty() || motivo.chars().count() > MOTIVO_MAX {
            bail!("escreva o motivo da liberação (até {MOTIVO_MAX} caracteres)");
        }
        let liberacao = Liberacao {
            numero,
            quem: quem.to_owned(),
            quando: agora(),
            motivo: motivo.to_owned(),
        };
        let _trava = self.arquivo_de_trava("estado.lock")?;
        let mut lista = self.liberacoes()?;
        lista.retain(|l| l.numero != liberacao.numero);
        lista.push(liberacao.clone());
        // O registro vem antes: liberação que vale sem registro não pode existir.
        self.registrar("liberar", &liberacao)?;
        gravar_json(&self.pasta.join("liberacoes.json"), &lista)?;
        Ok(liberacao)
    }

    /// `true` se havia liberação.
    pub fn revogar(&self, numero: &str, quem: &str) -> Result<bool> {
        let numero = numero20(&conferir_numero(numero)?);
        let _trava = self.arquivo_de_trava("estado.lock")?;
        let mut lista = self.liberacoes()?;
        let antes = lista.len();
        lista.retain(|l| l.numero != numero);
        if lista.len() == antes {
            return Ok(false);
        }
        gravar_json(&self.pasta.join("liberacoes.json"), &lista)?;
        self.registrar(
            "revogar",
            &Liberacao {
                numero,
                quem: quem.to_owned(),
                quando: agora(),
                motivo: String::new(),
            },
        )?;
        Ok(true)
    }

    /// Espera a vez de consultar o tribunal.
    pub async fn vez(&self) -> Result<Vez> {
        let estado = self.clone();
        tokio::task::spawn_blocking(move || estado.arquivo_de_trava("consulta.lock"))
            .await?
            .map(Vez)
    }

    /// Abre e tranca um arquivo de trava; espera quem estiver com ele.
    fn arquivo_de_trava(&self, nome: &str) -> Result<File> {
        criar_pasta(&self.pasta)?;
        let arquivo = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.pasta.join(nome))?;
        arquivo
            .lock()
            .context("não consegui trancar o estado do PJe")?;
        Ok(arquivo)
    }

    fn registrar(&self, acao: &str, l: &Liberacao) -> Result<()> {
        let mut linha = serde_json::json!({
            "acao": acao, "numero": l.numero, "quem": l.quem, "quando": l.quando, "motivo": l.motivo,
        })
        .to_string();
        linha.push('\n');
        let mut arquivo = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join("liberacoes.log.jsonl"))?;
        arquivo.write_all(linha.as_bytes())?;
        arquivo.sync_all()?;
        Ok(())
    }
}

fn agora() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub(crate) fn criar_pasta(pasta: &Path) -> Result<()> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(pasta)
        .with_context(|| format!("não consegui criar {}", pasta.display()))
}

/// Grava de uma vez só (arquivo temporário e troca), criando a pasta.
pub(super) fn gravar(caminho: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(pai) = caminho.parent() {
        criar_pasta(pai)?;
    }
    let mut temporario = caminho.as_os_str().to_owned();
    temporario.push(".tmp");
    let temporario = PathBuf::from(temporario);
    let mut o = OpenOptions::new();
    o.create(true).truncate(true).write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut arquivo = o.open(&temporario)?;
    arquivo.write_all(bytes)?;
    arquivo.sync_all()?;
    drop(arquivo);
    fs::rename(&temporario, caminho)?;
    Ok(())
}

pub(crate) fn gravar_json(caminho: &Path, valor: &impl Serialize) -> Result<()> {
    gravar(caminho, &serde_json::to_vec(valor)?)
}

/// `None` se o arquivo não existe; arquivo estragado é erro, nunca "vazio".
pub(crate) fn ler_json<T: DeserializeOwned>(caminho: &Path) -> Result<Option<T>> {
    let nome = caminho.file_name().unwrap_or_default().to_string_lossy();
    match fs::read(caminho) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .with_context(|| format!("{nome} está ilegível")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("não consegui ler {nome}")),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const NUMERO: &str = "0000001-75.2026.8.08.0001";

    fn estado() -> (tempfile::TempDir, Estado) {
        let dir = tempfile::tempdir().unwrap();
        let e = Estado::novo(dir.path(), "t1");
        (dir, e)
    }

    #[test]
    fn tenant_estranho_nao_sai_da_pasta() {
        let e = Estado::novo(Path::new("/casa"), "../b");
        assert_eq!(e.pasta, Path::new("/casa/pje/x.2e2e2f62"));
        let e = Estado::novo(Path::new("/casa"), "tenant-1_2");
        assert_eq!(e.pasta, Path::new("/casa/pje/tenant-1_2"));
    }

    #[test]
    fn trava_vale_ate_destravar_e_estragada_e_erro() {
        let (_dir, e) = estado();
        assert_eq!(e.trava().unwrap(), None);
        e.travar(2).unwrap();
        assert_eq!(e.trava().unwrap().unwrap().grau, 2);
        assert!(e.destravar().unwrap());
        assert!(!e.destravar().unwrap());
        fs::write(e.pasta.join("trava.json"), b"nao json").unwrap();
        assert!(e.trava().is_err());
    }

    #[test]
    fn liberar_registra_quem_e_quando_e_revogar_desfaz() {
        let (_dir, e) = estado();
        e.liberar(NUMERO, "ana", "primeiro").unwrap();
        let l = e.liberar(NUMERO, "bia", "  causa do cliente ").unwrap();
        assert_eq!(l.numero, "00000017520268080001");
        assert_eq!(l.motivo, "causa do cliente");
        assert!(!l.quando.is_empty());
        assert_eq!(e.liberacoes().unwrap(), vec![l.clone()]);
        assert!(e.liberado(&l.numero).unwrap());
        assert!(e.revogar(NUMERO, "bia").unwrap());
        assert!(!e.revogar(NUMERO, "bia").unwrap());
        assert!(!e.liberado(&l.numero).unwrap());
        let log = fs::read_to_string(e.pasta.join("liberacoes.log.jsonl")).unwrap();
        let acoes: Vec<serde_json::Value> = log
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(acoes.len(), 3);
        assert_eq!(acoes[2]["acao"], "revogar");
        assert_eq!(acoes[2]["quem"], "bia");
    }

    #[test]
    fn numero_errado_ou_motivo_ruim_nao_libera() {
        let (_dir, e) = estado();
        assert!(e.liberar("0000001-76.2026.8.08.0001", "ana", "x").is_err());
        assert!(e.liberar(NUMERO, "ana", " ").is_err());
        assert!(e.liberar(NUMERO, "ana", &"a".repeat(301)).is_err());
        assert!(e.liberacoes().unwrap().is_empty());
    }

    #[test]
    fn liberacoes_ao_mesmo_tempo_nao_se_perdem() {
        let (_dir, e) = estado();
        std::thread::scope(|s| {
            for i in 1..=8 {
                let e = &e;
                s.spawn(move || {
                    let digito =
                        zylos_juridico::cnj::digito(&format!("{i:07}"), "2026", 8, "08", "0001")
                            .unwrap();
                    e.liberar(&format!("{i:07}-{digito}.2026.8.08.0001"), "ana", "m")
                        .unwrap();
                });
            }
        });
        assert_eq!(e.liberacoes().unwrap().len(), 8);
    }

    #[tokio::test]
    async fn so_uma_vez_por_vez() {
        let (_dir, e) = estado();
        let primeira = e.vez().await.unwrap();
        let curto = std::time::Duration::from_millis(100);
        assert!(tokio::time::timeout(curto, e.vez()).await.is_err());
        drop(primeira);
        e.vez().await.unwrap();
    }
}
