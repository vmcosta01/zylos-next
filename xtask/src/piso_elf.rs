//! Piso de versão do ELF: garante que os programas do zylos para Linux não
//! exijam GLIBC/GLIBCXX/CXXABI/GCC mais novos que o piso do alvo.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

/// Seção `.gnu.version_r` (`SHT_GNU_verneed`).
const SHT_GNU_VERNEED: u32 = 0x6fff_fffe;
const MAX_VOLTAS: usize = 65_536;
const MAX_NOME: usize = 512;

/// Uma exigência de versão lida de `.gnu.version_r`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exigencia {
    pub biblioteca: String,
    pub nome: String,
}

#[derive(Debug, Deserialize)]
struct Pisos {
    #[serde(default)]
    alvo: BTreeMap<String, TabelaAlvo>,
}

/// Prefixo (`GLIBC`, `GCC`...) e a versão mais alta que o alvo oferece. Prefixo fora da
/// tabela: o programa não pode exigir nada dele.
type TabelaAlvo = BTreeMap<String, String>;

/// Lê um `u16` little-endian de `dados` a partir de `pos`.
fn u16_em(dados: &[u8], pos: usize) -> Result<u16> {
    let b0 = *dados.get(pos).context("leitura de u16 fora do arquivo")?;
    let b1 = *dados
        .get(
            pos.checked_add(1)
                .context("leitura de u16 fora do arquivo")?,
        )
        .context("leitura de u16 fora do arquivo")?;
    Ok(u16::from_le_bytes([b0, b1]))
}

/// Lê um `u32` little-endian de `dados` a partir de `pos`.
fn u32_em(dados: &[u8], pos: usize) -> Result<u32> {
    let mut bytes = [0u8; 4];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = *dados
            .get(
                pos.checked_add(i)
                    .context("leitura de u32 fora do arquivo")?,
            )
            .context("leitura de u32 fora do arquivo")?;
    }
    Ok(u32::from_le_bytes(bytes))
}

/// Lê um `u64` little-endian de `dados` a partir de `pos`.
fn u64_em(dados: &[u8], pos: usize) -> Result<u64> {
    let mut bytes = [0u8; 8];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = *dados
            .get(
                pos.checked_add(i)
                    .context("leitura de u64 fora do arquivo")?,
            )
            .context("leitura de u64 fora do arquivo")?;
    }
    Ok(u64::from_le_bytes(bytes))
}

/// Lê uma cadeia C de `dados` a partir de `pos`, com limite de bytes.
fn cadeia_em(dados: &[u8], pos: usize) -> Result<String> {
    let mut fim = pos;
    loop {
        let byte = *dados
            .get(fim)
            .context("cadeia de texto sem terminador nulo")?;
        if byte == 0 {
            break;
        }
        fim = fim
            .checked_add(1)
            .context("cadeia de texto sem terminador nulo")?;
        if fim
            .checked_sub(pos)
            .context("cadeia de texto sem terminador nulo")?
            > MAX_NOME
        {
            bail!("cadeia de texto longa demais");
        }
    }
    let texto = std::str::from_utf8(
        dados
            .get(pos..fim)
            .context("cadeia de texto fora do arquivo")?,
    )
    .context("cadeia de texto não é UTF-8")?;
    Ok(texto.to_owned())
}

/// Lê a tabela de textos ligada por `sh_link` de uma seção.
fn textos_da_secao<'a>(dados: &'a [u8], secoes: &[Secao], indice: usize) -> Result<&'a [u8]> {
    let secao = secoes
        .get(indice)
        .context("índice de seção fora da tabela")?;
    let inicio = usize::try_from(secao.offset).context("offset de seção inválido")?;
    let tamanho = usize::try_from(secao.tamanho).context("tamanho de seção inválido")?;
    let fim = inicio
        .checked_add(tamanho)
        .context("seção de textos fora do arquivo")?;
    dados
        .get(inicio..fim)
        .context("seção de textos fora do arquivo")
}

/// Uma entrada da tabela de seções do ELF.
#[derive(Debug, Clone, Copy)]
struct Secao {
    tipo: u32,
    offset: u64,
    tamanho: u64,
    ligacao: u32,
}

/// Lê a tabela de seções de um ELF64 little-endian.
fn secoes_de(dados: &[u8]) -> Result<Vec<Secao>> {
    if dados.get(0..4) != Some(&[0x7f, b'E', b'L', b'F']) {
        bail!("não é um arquivo ELF");
    }
    if dados.get(4) != Some(&2) {
        bail!("ELF não é de 64 bits");
    }
    if dados.get(5) != Some(&1) {
        bail!("ELF não é little-endian");
    }
    let e_shoff = u64_em(dados, 0x28)?;
    let e_shentsize = u16_em(dados, 0x3a)?;
    let e_shnum = u16_em(dados, 0x3c)?;
    if e_shentsize < 64 {
        bail!("tamanho de entrada de seção inválido");
    }
    let mut secoes = Vec::with_capacity(usize::from(e_shnum));
    for i in 0..usize::from(e_shnum) {
        let base = e_shoff
            .checked_add(i as u64 * u64::from(e_shentsize))
            .context("índice de seção inválido")?;
        let base = usize::try_from(base).context("índice de seção inválido")?;
        secoes.push(Secao {
            tipo: u32_em(dados, base.checked_add(4).context("seção fora do arquivo")?)?,
            offset: u64_em(
                dados,
                base.checked_add(24).context("seção fora do arquivo")?,
            )?,
            tamanho: u64_em(
                dados,
                base.checked_add(32).context("seção fora do arquivo")?,
            )?,
            ligacao: u32_em(
                dados,
                base.checked_add(40).context("seção fora do arquivo")?,
            )?,
        });
    }
    Ok(secoes)
}

/// Arquivo torto pode encadear em círculo: passar do limite é erro, nunca corte calado.
fn contar(voltas: &mut usize) -> Result<()> {
    *voltas += 1;
    if *voltas > MAX_VOLTAS {
        bail!("lista de versões do ELF não termina");
    }
    Ok(())
}

/// Percorre `.gnu.version_r` e devolve as exigências de versão.
fn exigencias_de(dados: &[u8]) -> Result<Vec<Exigencia>> {
    let secoes = secoes_de(dados)?;
    let Some(indice) = secoes.iter().position(|s| s.tipo == SHT_GNU_VERNEED) else {
        return Ok(Vec::new());
    };
    let secao = secoes
        .get(indice)
        .context("seção .gnu.version_r fora da tabela")?;
    let inicio = usize::try_from(secao.offset).context("offset de .gnu.version_r inválido")?;
    let tamanho = usize::try_from(secao.tamanho).context("tamanho de .gnu.version_r inválido")?;
    let fim = inicio
        .checked_add(tamanho)
        .context(".gnu.version_r fora do arquivo")?;
    let corpo = dados
        .get(inicio..fim)
        .context(".gnu.version_r fora do arquivo")?;
    let textos = textos_da_secao(dados, &secoes, secao.ligacao as usize)?;
    let mut exigencias = Vec::new();
    let mut pos = 0usize;
    let mut voltas = 0usize;
    loop {
        contar(&mut voltas)?;
        let vn_version = u16_em(corpo, pos)?;
        let vn_file = u32_em(corpo, pos.checked_add(4).context("Verneed fora da seção")?)?;
        let vn_aux = u32_em(corpo, pos.checked_add(8).context("Verneed fora da seção")?)?;
        let vn_next = u32_em(corpo, pos.checked_add(12).context("Verneed fora da seção")?)?;
        if vn_version != 1 {
            bail!("versão de Verneed inesperada: {vn_version}");
        }
        let biblioteca = cadeia_em(textos, vn_file as usize)?;
        let mut aux = pos
            .checked_add(vn_aux as usize)
            .context("Vernaux fora da seção")?;
        loop {
            contar(&mut voltas)?;
            let vna_name = u32_em(corpo, aux.checked_add(8).context("Vernaux fora da seção")?)?;
            let vna_next = u32_em(corpo, aux.checked_add(12).context("Vernaux fora da seção")?)?;
            let nome = cadeia_em(textos, vna_name as usize)?;
            exigencias.push(Exigencia {
                biblioteca: biblioteca.clone(),
                nome,
            });
            if vna_next == 0 {
                break;
            }
            aux = aux
                .checked_add(vna_next as usize)
                .context("Vernaux fora da seção")?;
        }
        if vn_next == 0 {
            break;
        }
        pos = pos
            .checked_add(vn_next as usize)
            .context("Verneed fora da seção")?;
    }
    Ok(exigencias)
}

/// Divide um nome de versão em prefixo e número, ex.: `GLIBC_2.34`.
fn dividir_versao(nome: &str) -> Option<(&str, &str)> {
    let (prefixo, resto) = nome.split_once('_')?;
    if resto.is_empty() {
        return None;
    }
    Some((prefixo, resto))
}

/// Compara duas versões por componentes numéricas, ignorando sufixos.
fn comparar_versoes(a: &str, b: &str) -> std::cmp::Ordering {
    let partes_a: Vec<&str> = a.split('.').collect();
    let partes_b: Vec<&str> = b.split('.').collect();
    for i in 0..partes_a.len().max(partes_b.len()) {
        let pa = partes_a.get(i).copied().unwrap_or("0");
        let pb = partes_b.get(i).copied().unwrap_or("0");
        let na: u64 = pa
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let nb: u64 = pb
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        match na.cmp(&nb) {
            std::cmp::Ordering::Equal => {}
            ordem => return ordem,
        }
    }
    std::cmp::Ordering::Equal
}

/// Converte uma exigência em (prefixo, versão) ou `None` se ignorável.
fn classificar(exigencia: &Exigencia) -> Option<(&'static str, String)> {
    let (prefixo, resto) = dividir_versao(&exigencia.nome)?;
    match prefixo {
        "GLIBC" => {
            if resto == "PRIVATE" {
                return Some(("GLIBC", "PRIVATE".to_owned()));
            }
            if resto == "ABI_DT_RELR" {
                return Some(("GLIBC", "2.36".to_owned()));
            }
            Some(("GLIBC", resto.to_owned()))
        }
        "GLIBCXX" => Some(("GLIBCXX", resto.to_owned())),
        "CXXABI" => Some(("CXXABI", resto.to_owned())),
        "GCC" => Some(("GCC", resto.to_owned())),
        _ => None,
    }
}

/// Verifica um binário contra a tabela do alvo e imprime o máximo de cada prefixo.
fn verificar_binario(caminho: &Path, tabela: &TabelaAlvo) -> Result<()> {
    let dados = fs::read(caminho).with_context(|| format!("lendo {}", caminho.display()))?;
    let exigencias = exigencias_de(&dados)?;
    if exigencias.is_empty() {
        println!("{}: sem exigências de versão (estático)", caminho.display());
        return Ok(());
    }
    let mut maximos: BTreeMap<&'static str, String> = BTreeMap::new();
    let mut falhas: Vec<String> = Vec::new();
    for exigencia in &exigencias {
        let Some((prefixo, versao)) = classificar(exigencia) else {
            continue;
        };
        let atual = maximos.get(prefixo);
        let maior = match atual {
            Some(atual) => comparar_versoes(&versao, atual) == std::cmp::Ordering::Greater,
            None => true,
        };
        if maior {
            maximos.insert(prefixo, versao.clone());
        }
        let Some(piso) = tabela.get(prefixo) else {
            falhas.push(format!(
                "{} exige {} {} (biblioteca {}), mas o piso do alvo não tem o prefixo {}",
                caminho.display(),
                prefixo,
                versao,
                exigencia.biblioteca,
                prefixo
            ));
            continue;
        };
        if versao == "PRIVATE" {
            falhas.push(format!(
                "{} exige GLIBC_PRIVATE (biblioteca {}), que não tem número de versão",
                caminho.display(),
                exigencia.biblioteca
            ));
            continue;
        }
        if comparar_versoes(&versao, piso) == std::cmp::Ordering::Greater {
            falhas.push(format!(
                "{} exige {} {} (biblioteca {}), acima do piso {} {}",
                caminho.display(),
                prefixo,
                versao,
                exigencia.biblioteca,
                prefixo,
                piso
            ));
        }
    }
    for (prefixo, versao) in &maximos {
        println!("{}: {} máximo {}", caminho.display(), prefixo, versao);
    }
    if falhas.is_empty() {
        Ok(())
    } else {
        for falha in &falhas {
            eprintln!("{falha}");
        }
        bail!(
            "{} acima do piso; suba o piso de propósito em deploy/piso-linux.toml ou compile em sistema mais antigo",
            caminho.display()
        );
    }
}

pub fn rodar(args: Vec<String>) -> Result<()> {
    let mut alvo: Option<String> = None;
    let mut piso = PathBuf::from("deploy/piso-linux.toml");
    let mut binarios: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args.get(i).map(String::as_str) {
            Some("--alvo") => {
                i += 1;
                alvo = Some(args.get(i).context("--alvo exige um nome")?.clone());
            }
            Some("--piso") => {
                i += 1;
                piso = PathBuf::from(args.get(i).context("--piso exige um caminho")?.clone());
            }
            Some(argo) if argo.starts_with("--") => {
                bail!("argumento desconhecido: {argo}");
            }
            Some(binario) => binarios.push(PathBuf::from(binario)),
            None => break,
        }
        i += 1;
    }
    let alvo = alvo.context("falta --alvo NOME")?;
    if binarios.is_empty() {
        bail!("nenhum binário informado");
    }
    let texto = fs::read_to_string(&piso).with_context(|| format!("lendo {}", piso.display()))?;
    let pisos: Pisos =
        toml::from_str(&texto).with_context(|| format!("lendo {}", piso.display()))?;
    let tabela = pisos
        .alvo
        .get(&alvo)
        .with_context(|| format!("alvo {alvo} não está em {}", piso.display()))?;
    for binario in &binarios {
        verificar_binario(binario, tabela)?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// ELF64 mínimo: `libc.so.6` exigindo `GLIBC_2.34` e `GLIBC_2.35`.
    fn elf_minimo() -> Vec<u8> {
        fn por(dados: &mut [u8], pos: usize, bytes: &[u8]) {
            dados[pos..pos + bytes.len()].copy_from_slice(bytes);
        }
        let textos = b"\0libc.so.6\0GLIBC_2.34\0GLIBC_2.35\0";
        let mut d = vec![0u8; 0x400];
        por(&mut d, 0, &[0x7f, b'E', b'L', b'F', 2, 1, 1]);
        por(&mut d, 0x28, &0x100u64.to_le_bytes()); // e_shoff
        por(&mut d, 0x3a, &64u16.to_le_bytes()); // e_shentsize
        por(&mut d, 0x3c, &3u16.to_le_bytes()); // e_shnum
                                                // Seção 1 (`.gnu.version_r`), ligada à seção 2 (textos).
        por(&mut d, 0x144, &SHT_GNU_VERNEED.to_le_bytes());
        por(&mut d, 0x158, &0x300u64.to_le_bytes());
        por(&mut d, 0x160, &48u64.to_le_bytes());
        por(&mut d, 0x168, &2u32.to_le_bytes());
        por(&mut d, 0x198, &0x380u64.to_le_bytes());
        por(&mut d, 0x1a0, &(textos.len() as u64).to_le_bytes());
        // Verneed: versão 1, dois itens, biblioteca no texto 1, itens a 16 bytes daqui.
        por(&mut d, 0x300, &[1, 0, 2, 0, 1, 0, 0, 0, 16, 0, 0, 0]);
        // Vernaux: nome no byte 8, distância até o próximo no byte 12.
        por(&mut d, 0x318, &[11, 0, 0, 0, 16, 0, 0, 0]);
        por(&mut d, 0x328, &[22, 0, 0, 0, 0, 0, 0, 0]);
        por(&mut d, 0x380, textos);
        d
    }

    fn tabela_servidor() -> TabelaAlvo {
        [
            ("GLIBC", "2.35"),
            ("GLIBCXX", "3.4.30"),
            ("CXXABI", "1.3.13"),
            ("GCC", "12.0.0"),
        ]
        .map(|(p, v)| (p.to_owned(), v.to_owned()))
        .into()
    }

    #[test]
    fn elf_minimo_passa_no_piso_e_falha_num_piso_menor() {
        let dados = elf_minimo();
        let exigencias = exigencias_de(&dados).expect("ler exigências");
        assert_eq!(exigencias.len(), 2);
        assert_eq!(exigencias[0].biblioteca, "libc.so.6");
        assert_eq!(exigencias[0].nome, "GLIBC_2.34");
        assert_eq!(exigencias[1].nome, "GLIBC_2.35");
        let mut menor = tabela_servidor();
        menor.insert("GLIBC".to_owned(), "2.34".to_owned());
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("binario");
        fs::write(&caminho, &dados).expect("escrever binário");
        assert!(verificar_binario(&caminho, &tabela_servidor()).is_ok());
        assert!(verificar_binario(&caminho, &menor).is_err());
    }

    #[test]
    fn arquivo_cortado_da_erro_sem_panico() {
        let dados = elf_minimo();
        for corte in 0..=dados.len() {
            let _ = exigencias_de(&dados[..corte]);
        }
    }

    #[test]
    fn compara_versoes_por_numeros() {
        assert_eq!(comparar_versoes("2.9", "2.35"), std::cmp::Ordering::Less);
        assert_eq!(comparar_versoes("2.35", "2.9"), std::cmp::Ordering::Greater);
        assert_eq!(comparar_versoes("2.35", "2.35"), std::cmp::Ordering::Equal);
        assert_eq!(
            comparar_versoes("3.4.30", "3.4.33"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            comparar_versoes("14.0.0", "12.0.0"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn classifica_prefixos_conhecidos_e_ignora_desconhecidos() {
        let e = Exigencia {
            biblioteca: "libc.so.6".to_owned(),
            nome: "GLIBC_2.34".to_owned(),
        };
        assert_eq!(classificar(&e), Some(("GLIBC", "2.34".to_owned())));
        let e = Exigencia {
            biblioteca: "libc.so.6".to_owned(),
            nome: "GLIBC_ABI_DT_RELR".to_owned(),
        };
        assert_eq!(classificar(&e), Some(("GLIBC", "2.36".to_owned())));
        let e = Exigencia {
            biblioteca: "libssl.so.3".to_owned(),
            nome: "OPENSSL_3.0.0".to_owned(),
        };
        assert_eq!(classificar(&e), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn executavel_do_teste_tem_exigencia_glibc() {
        let caminho = std::env::current_exe().expect("executável do teste");
        let dados = fs::read(&caminho).expect("ler executável");
        let exigencias = exigencias_de(&dados).expect("ler exigências");
        assert!(
            exigencias.iter().any(|e| e.nome.starts_with("GLIBC_")),
            "esperava exigência GLIBC em {caminho:?}"
        );
    }
}
