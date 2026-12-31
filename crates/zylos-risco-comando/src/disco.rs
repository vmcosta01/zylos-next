//! Comandos que apagam o disco inteiro, uma partição ou os pontos de restauração.
//!
//! O alvo deles não é um caminho de arquivo, então as regras de caminho não os veem.

use crate::{Achado, RaioDeExplosao, Token};

/// Cmdlets do PowerShell que sempre destroem disco ou partição.
const CMDLETS: &[&str] = &[
    "clear-disk",
    "format-volume",
    "remove-partition",
    "initialize-disk",
    "reset-physicaldisk",
    "remove-virtualdisk",
    "remove-storagepool",
];

/// Quem só mostra, procura ou explica o que vem depois: ali o nome do cmdlet é texto.
const SO_FALAM: &[&str] = &[
    "echo",
    "printf",
    "write-host",
    "write-output",
    "grep",
    "rg",
    "select-string",
    "sls",
    "git",
    "get-help",
    "help",
    "man",
    "get-command",
    "gcm",
];

/// Avalia o comando e guarda o achado. `true` quando o caso ficou decidido aqui.
pub(crate) fn avaliar_disco(programa: &str, tokens: &[Token], achados: &mut Vec<Achado>) -> bool {
    let Some((nivel, motivo, alvo)) = achar(programa, tokens.get(1..).unwrap_or_default()) else {
        return false;
    };
    achados.push(Achado {
        nivel,
        motivo: format!("`{programa}` {motivo}"),
        alvo,
    });
    true
}

fn achar(programa: &str, tokens: &[Token]) -> Option<(RaioDeExplosao, String, Option<String>)> {
    let args: Vec<String> = tokens.iter().map(|t| t.text.to_ascii_lowercase()).collect();
    // As palavras da lista vão em minúsculas.
    let tem = |ps: &[&str]| args.iter().any(|a| ps.contains(&a.as_str()));
    let comeca = |ps: &[&str]| args.iter().any(|a| ps.iter().any(|p| a.starts_with(p)));
    let catastrofico = |m: &str| Some((RaioDeExplosao::Catastrofico, m.to_string(), None));
    let confirmar = |m: &str| Some((RaioDeExplosao::Confirmar, m.to_string(), None));

    match programa {
        // `Storage\Clear-Disk` chega sem a barra (`storageclear-disk`).
        p if CMDLETS.iter().any(|c| p.ends_with(c)) => {
            catastrofico("apaga o disco, a partição ou o volume")
        }
        "vssadmin" if tem(&["delete"]) => catastrofico("apaga os pontos de restauração"),
        "vssadmin" if tem(&["resize"]) => {
            confirmar("muda o espaço dos pontos de restauração e pode apagar os antigos")
        }
        "wmic" if tem(&["shadowcopy"]) && tem(&["delete"]) => {
            catastrofico("apaga os pontos de restauração")
        }
        "wbadmin" if comeca(&["delete"]) => catastrofico("apaga cópias de segurança do sistema"),
        "bcdedit" if comeca(&["/delete"]) => catastrofico("apaga a configuração de inicialização"),
        "bcdedit" if tem(&["/set", "/import"]) => confirmar("muda a inicialização do Windows"),
        "reagentc" if tem(&["/disable"]) => confirmar("desliga a recuperação do Windows"),
        "diskpart" if tem(&["/s"]) => confirmar("roda um roteiro de disco que não foi lido"),
        "set-disk" => confirmar("muda a configuração do disco"),
        // Maiúscula importa: `-D` e `-O` só mostram; `-d` e `-o` apagam.
        "sgdisk"
            if tem(&["--clear"])
                || comeca(&["--zap", "--delete"])
                || tokens.iter().any(|t| {
                    ["-z", "-Z", "-o", "-d"]
                        .iter()
                        .any(|p| t.text.starts_with(p))
                }) =>
        {
            catastrofico("apaga partições ou a tabela de partições")
        }
        "diskutil"
            if tem(&[
                "erasedisk",
                "erasevolume",
                "partitiondisk",
                "zerodisk",
                "randomdisk",
                "secureerase",
                "reformat",
                "deletecontainer",
                "deletevolume",
            ]) =>
        {
            catastrofico("apaga o disco ou o volume")
        }
        "cryptsetup" if tem(&["luksformat", "erase", "lukserase"]) => {
            catastrofico("apaga o disco criptografado ou as chaves dele")
        }
        "zpool" if tem(&["destroy", "labelclear"]) => catastrofico("destrói o conjunto de discos"),
        "nvme" if tem(&["format", "sanitize"]) => catastrofico("apaga o disco NVMe"),
        "hdparm" if comeca(&["--security-erase", "--trim-sector"]) => catastrofico("apaga o disco"),
        "mdadm" if tem(&["--zero-superblock"]) => catastrofico("apaga o registro do conjunto RAID"),
        "pvremove" | "vgremove" | "lvremove" => catastrofico("remove um volume de disco"),
        // Num arquivo de imagem comum estes comandos são rotina; no disco, não.
        "blkdiscard" | "mkswap" | "mke2fs" | "mkntfs" | "mkdosfs" | "tee" | "cp" => {
            let alvo = tokens
                .iter()
                .find(|t| !t.is_operator && eh_disco_cru(&t.text))?;
            // No `cp`, só o destino é escrito.
            let destino_no_alvo = programa != "cp"
                || tokens
                    .iter()
                    .rfind(|t| !t.is_operator && !t.is_flag() && !t.is_truncating_redirect_target)
                    .is_some_and(|t| eh_disco_cru(&t.text));
            destino_no_alvo.then(|| {
                (
                    RaioDeExplosao::Catastrofico,
                    "escreve direto no disco".to_string(),
                    Some(alvo.text.clone()),
                )
            })
        }
        p if SO_FALAM.contains(&p) => None,
        // `Invoke-Command { Clear-Disk ... }`: o cmdlet vai rodar, mas como argumento.
        _ => args
            .iter()
            .find(|a| {
                CMDLETS
                    .iter()
                    .any(|c| a.trim_matches(['{', '}', '(', ')', ';', '&']).ends_with(c))
            })
            .and_then(|a| confirmar(&format!("recebe `{a}`, que apaga disco"))),
    }
}

/// `/dev/sda`, `/dev/nvme0n1`, `\\.\PhysicalDrive0`, `\\.\C:`. Escrever ali apaga tudo.
/// `/dev/null`, `/dev/stdout`, `/dev/tty`, `/dev/shm/x` e `/dev/fd/1` não são disco.
fn eh_disco_cru(alvo: &str) -> bool {
    let alvo = alvo.to_ascii_lowercase();
    // O shell pode ter comido parte das barras de `\\.\PhysicalDrive0`.
    let sem_barras = alvo.trim_start_matches(['\\', '/', '.', '?']);
    if alvo.starts_with('\\') || alvo.starts_with("//") {
        return sem_barras.starts_with("physicaldrive")
            || sem_barras.starts_with("harddisk")
            || (sem_barras.len() == 2 && sem_barras.ends_with(':'));
    }
    alvo.strip_prefix("/dev/").is_some_and(|resto| {
        [
            "sd", "hd", "vd", "xvd", "nvme", "mmcblk", "disk", "rdisk", "md", "dm-", "mapper/",
        ]
        .iter()
        .any(|p| resto.starts_with(p))
    })
}
