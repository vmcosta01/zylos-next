//! Troca do binário do gateway que sobrevive a queda no meio (F57.3).
//!
//! A troca passa por duas renomeações (atual → `.anterior`, novo → atual). Antes de cada uma o
//! supervisor anota a fase no diário `troca.json` da pasta de atualização. Se o processo
//! morrer no meio, `arrumar_troca_pela_metade` (chamada ao subir) deixa no lugar o binário
//! anterior ou o novo inteiro, nunca nenhum. `conferir_somas` confere a pasta de atualização
//! contra `SHA256SUMS` e recusa link simbólico.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const DIARIO: &str = "troca.json";
const SOMAS: &str = "SHA256SUMS";

/// Até onde a troca chegou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fase {
    GuardandoAnterior,
    InstalandoNovo,
}

/// Diário da troca, gravado na pasta de atualização.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diario {
    pub fase: Fase,
    pub sha256_novo: String,
    pub iniciado_em: String,
}

/// Como ficou a arrumação ao subir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrumacao {
    Nada,
    VoltouAnterior,
    ManteveNovo,
    SemBinario,
}

pub fn caminho_diario(pasta: &Path) -> PathBuf {
    pasta.join(DIARIO)
}

pub fn caminho_anterior(binario: &Path) -> PathBuf {
    PathBuf::from(format!("{}.anterior", binario.display()))
}

/// Grava o diário de uma vez: escreve `troca.json.tmp`, sincroniza e renomeia.
pub fn anotar(pasta: &Path, d: &Diario) -> io::Result<()> {
    let tmp = pasta.join(format!("{DIARIO}.tmp"));
    let json = serde_json::to_vec_pretty(d).map_err(io::Error::other)?;
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&json)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, caminho_diario(pasta))
}

/// Apaga o diário (não existir não é erro).
pub fn concluir(pasta: &Path) {
    let _ = fs::remove_file(caminho_diario(pasta));
    let _ = fs::remove_file(pasta.join(format!("{DIARIO}.tmp")));
}

pub fn sha256_arquivo(p: &Path) -> io::Result<String> {
    let mut h = Sha256::new();
    io::copy(&mut fs::File::open(p)?, &mut h)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn ler_diario(pasta: &Path) -> io::Result<Option<Diario>> {
    match fs::read(caminho_diario(pasta)) {
        // Diário ilegível (gravação cortada) vale como "não sei até onde foi".
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes).unwrap_or(Diario {
            fase: Fase::GuardandoAnterior,
            sha256_novo: String::new(),
            iniciado_em: String::new(),
        }))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Arruma uma troca que parou no meio. Sem diário só devolve o `.anterior` se o binário
/// sumiu. Com diário: binário com o hash do novo fica; senão volta o `.anterior` (o que
/// estiver no lugar está pela metade).
pub fn arrumar_troca_pela_metade(binario: &Path, pasta: &Path) -> io::Result<Arrumacao> {
    let anterior = caminho_anterior(binario);
    let diario = ler_diario(pasta)?;
    let novo_inteiro = |d: &Diario| {
        !d.sha256_novo.is_empty() && sha256_arquivo(binario).is_ok_and(|s| s == d.sha256_novo)
    };
    let resultado = match diario {
        _ if !binario.exists() && anterior.exists() => {
            fs::rename(&anterior, binario)?;
            Arrumacao::VoltouAnterior
        }
        _ if !binario.exists() => Arrumacao::SemBinario,
        None => Arrumacao::Nada,
        Some(d) if novo_inteiro(&d) => Arrumacao::ManteveNovo,
        Some(_) if anterior.exists() => {
            fs::remove_file(binario)?;
            fs::rename(&anterior, binario)?;
            Arrumacao::VoltouAnterior
        }
        Some(_) => Arrumacao::Nada,
    };
    concluir(pasta);
    Ok(resultado)
}

/// Confere a pasta de atualização. Com `SHA256SUMS` (`<hex64>  <nome>` ou `<hex64> *<nome>`):
/// cada nome listado existe, é arquivo comum e tem o hash; e a pasta não tem arquivo a mais.
/// Sem `SHA256SUMS` só recusa link simbólico. Devolve os nomes conferidos.
pub fn conferir_somas(pasta: &Path) -> Result<Vec<String>, String> {
    let mut na_pasta = Vec::new();
    for entrada in fs::read_dir(pasta).map_err(|e| format!("{}: {e}", pasta.display()))? {
        let entrada = entrada.map_err(|e| format!("{}: {e}", pasta.display()))?;
        let nome = entrada.file_name().to_string_lossy().into_owned();
        let tipo = entrada.file_type().map_err(|e| format!("{nome}: {e}"))?;
        if tipo.is_symlink() {
            return Err(format!("{nome} é um link simbólico"));
        }
        if tipo.is_file()
            && nome != SOMAS
            && !nome.starts_with(DIARIO)
            && !nome.ends_with(".recusado")
        {
            na_pasta.push(nome);
        }
    }
    let texto = match fs::read_to_string(pasta.join(SOMAS)) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{SOMAS}: {e}")),
    };
    let mut nomes: Vec<String> = Vec::new();
    for linha in texto.lines().map(str::trim) {
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let (hex, nome) = linha
            .split_once(char::is_whitespace)
            .map(|(h, n)| (h, n.trim_start().trim_start_matches('*')))
            .ok_or_else(|| format!("linha sem nome em {SOMAS}: {linha}"))?;
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("hash inválido em {SOMAS} para {nome}"));
        }
        if nome.is_empty() || nome.contains(['/', '\\']) || nome.contains("..") {
            return Err(format!("nome inválido em {SOMAS}: {nome}"));
        }
        if nomes.iter().any(|n| n == nome) {
            return Err(format!("{nome} aparece duas vezes em {SOMAS}"));
        }
        if !na_pasta.iter().any(|n| n == nome) {
            return Err(format!("{nome} está em {SOMAS} mas não na pasta"));
        }
        let real = sha256_arquivo(&pasta.join(nome)).map_err(|e| format!("{nome}: {e}"))?;
        if !real.eq_ignore_ascii_case(hex) {
            return Err(format!("o hash de {nome} não bate com {SOMAS}"));
        }
        nomes.push(nome.to_string());
    }
    if na_pasta.len() != nomes.len() {
        return Err(format!(
            "a pasta tem {} arquivos e {SOMAS} lista {}",
            na_pasta.len(),
            nomes.len()
        ));
    }
    Ok(nomes)
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::TempDir;

    fn diario(fase: Fase, sha: &str) -> Diario {
        Diario {
            fase,
            sha256_novo: sha.into(),
            iniciado_em: "agora".into(),
        }
    }

    #[test]
    fn morreu_entre_as_renomeacoes_volta_o_anterior() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        fs::write(caminho_anterior(&bin), b"antigo").unwrap();
        anotar(tmp.path(), &diario(Fase::GuardandoAnterior, "aa")).unwrap();
        let r = arrumar_troca_pela_metade(&bin, tmp.path()).unwrap();
        assert_eq!(r, Arrumacao::VoltouAnterior);
        assert_eq!(fs::read(&bin).unwrap(), b"antigo");
        assert!(!caminho_diario(tmp.path()).exists());
    }

    #[test]
    fn sem_diario_e_sem_binario_volta_o_anterior() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        fs::write(caminho_anterior(&bin), b"antigo").unwrap();
        assert_eq!(
            arrumar_troca_pela_metade(&bin, tmp.path()).unwrap(),
            Arrumacao::VoltouAnterior
        );
    }

    #[test]
    fn novo_inteiro_fica() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        fs::write(&bin, b"novo").unwrap();
        fs::write(caminho_anterior(&bin), b"antigo").unwrap();
        let sha = sha256_arquivo(&bin).unwrap();
        anotar(tmp.path(), &diario(Fase::InstalandoNovo, &sha)).unwrap();
        let r = arrumar_troca_pela_metade(&bin, tmp.path()).unwrap();
        assert_eq!(r, Arrumacao::ManteveNovo);
        assert_eq!(fs::read(&bin).unwrap(), b"novo");
    }

    #[test]
    fn novo_pela_metade_volta_o_anterior() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        fs::write(&bin, b"nov").unwrap();
        fs::write(caminho_anterior(&bin), b"antigo").unwrap();
        let sha = {
            let p = tmp.path().join("inteiro");
            fs::write(&p, b"novo").unwrap();
            sha256_arquivo(&p).unwrap()
        };
        anotar(tmp.path(), &diario(Fase::InstalandoNovo, &sha)).unwrap();
        let r = arrumar_troca_pela_metade(&bin, tmp.path()).unwrap();
        assert_eq!(r, Arrumacao::VoltouAnterior);
        assert_eq!(fs::read(&bin).unwrap(), b"antigo");
    }

    #[test]
    fn diario_cortado_volta_o_anterior() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        fs::write(&bin, b"qualquer").unwrap();
        fs::write(caminho_anterior(&bin), b"antigo").unwrap();
        fs::write(caminho_diario(tmp.path()), b"{\"fase\":").unwrap();
        let r = arrumar_troca_pela_metade(&bin, tmp.path()).unwrap();
        assert_eq!(r, Arrumacao::VoltouAnterior);
    }

    #[test]
    fn tudo_normal_nada_e_sem_nada_sem_binario() {
        let tmp = TempDir::new().unwrap();
        let bin = tmp.path().join("gateway");
        assert_eq!(
            arrumar_troca_pela_metade(&bin, tmp.path()).unwrap(),
            Arrumacao::SemBinario
        );
        fs::write(&bin, b"atual").unwrap();
        assert_eq!(
            arrumar_troca_pela_metade(&bin, tmp.path()).unwrap(),
            Arrumacao::Nada
        );
    }

    fn pasta_com(arquivos: &[(&str, &[u8])]) -> TempDir {
        let tmp = TempDir::new().unwrap();
        for (n, c) in arquivos {
            fs::write(tmp.path().join(n), c).unwrap();
        }
        tmp
    }

    fn somas(tmp: &TempDir, linhas: &[(&str, &str)]) {
        let texto: String = linhas.iter().map(|(n, h)| format!("{h}  {n}\n")).collect();
        fs::write(tmp.path().join(SOMAS), format!("# lista\n{texto}")).unwrap();
    }

    fn hash(tmp: &TempDir, n: &str) -> String {
        sha256_arquivo(&tmp.path().join(n)).unwrap()
    }

    #[test]
    fn somas_conferem() {
        let tmp = pasta_com(&[("zylos-gateway", b"bin"), ("leia.txt", b"x")]);
        let (a, b) = (hash(&tmp, "zylos-gateway"), hash(&tmp, "leia.txt"));
        somas(&tmp, &[("zylos-gateway", &a), ("*leia.txt", &b)]);
        let mut nomes = conferir_somas(tmp.path()).unwrap();
        nomes.sort();
        assert_eq!(nomes, ["leia.txt", "zylos-gateway"]);
    }

    #[test]
    fn somas_recusam_hash_errado_falta_a_mais_e_nome_ruim() {
        let tmp = pasta_com(&[("zylos-gateway", b"bin")]);
        somas(&tmp, &[("zylos-gateway", &"0".repeat(64))]);
        assert!(conferir_somas(tmp.path()).unwrap_err().contains("não bate"));

        let h = hash(&tmp, "zylos-gateway");
        somas(&tmp, &[("zylos-gateway", &h), ("falta", &h)]);
        assert!(conferir_somas(tmp.path())
            .unwrap_err()
            .contains("não na pasta"));

        fs::write(tmp.path().join("extra"), b"e").unwrap();
        somas(&tmp, &[("zylos-gateway", &h)]);
        assert!(conferir_somas(tmp.path()).unwrap_err().contains("lista 1"));

        somas(&tmp, &[("../fora", &h)]);
        assert!(conferir_somas(tmp.path()).unwrap_err().contains("inválido"));
    }

    #[test]
    fn sem_somas_passa_e_ignora_recusado_e_diario() {
        let tmp = pasta_com(&[("zylos-gateway", b"bin"), ("velho.recusado", b"r")]);
        assert!(conferir_somas(tmp.path()).unwrap().is_empty());
        let h = hash(&tmp, "zylos-gateway");
        anotar(tmp.path(), &diario(Fase::InstalandoNovo, &h)).unwrap();
        somas(&tmp, &[("zylos-gateway", &h)]);
        assert_eq!(conferir_somas(tmp.path()).unwrap(), ["zylos-gateway"]);
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_e_recusado() {
        let tmp = pasta_com(&[("zylos-gateway", b"bin")]);
        std::os::unix::fs::symlink("/etc/hostname", tmp.path().join("atalho")).unwrap();
        assert!(conferir_somas(tmp.path())
            .unwrap_err()
            .contains("link simbólico"));
    }
}
