//! Testes do disco: comandos que destroem o disco inteiro.

use super::*;
use std::path::PathBuf;

fn nivel_de(shell: &str, comando: &str) -> RaioDeExplosao {
    let ctx = ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        pastas_extras: Vec::new(),
        rascunho: None,
        pasta_atual: None,
    };
    avaliar_codigo(shell, comando, &ctx).nivel
}

#[test]
fn disco_catastrofico() {
    let casos: &[(&str, &str)] = &[
        ("powershell", "Clear-Disk -Number 0"),
        ("powershell", "Format-Volume -DriveLetter C"),
        ("powershell", "Remove-Partition -DiskNumber 0"),
        ("powershell", "Initialize-Disk -Number 0"),
        ("powershell", "Reset-PhysicalDisk -Number 0"),
        ("powershell", "Remove-VirtualDisk -Id 1"),
        ("powershell", "Remove-StoragePool -Name pool"),
        ("powershell", "Storage\\Clear-Disk -Number 0"),
        ("bash", "vssadmin delete shadows /all"),
        ("bash", "wmic shadowcopy delete"),
        ("bash", "wbadmin delete systemstatebackup"),
        ("bash", "bcdedit /delete {current}"),
        ("bash", "bcdedit /deletevalue {current} description"),
        ("bash", "sgdisk -Z /dev/sda"),
        ("bash", "sgdisk -z /dev/sda"),
        ("bash", "sgdisk --zap-all /dev/sda"),
        ("bash", "sgdisk --zap /dev/sda"),
        ("bash", "sgdisk -o /dev/sda"),
        ("bash", "sgdisk --clear /dev/sda"),
        ("bash", "sgdisk -d 1 /dev/sda"),
        ("bash", "sgdisk --delete=1 /dev/sda"),
        ("bash", "diskutil eraseDisk JHFS+ Novo /dev/disk0"),
        ("bash", "diskutil eraseVolume JHFS+ Novo /dev/disk1"),
        ("bash", "diskutil partitionDisk /dev/disk0"),
        ("bash", "diskutil zeroDisk /dev/disk0"),
        ("bash", "diskutil randomDisk /dev/disk0"),
        ("bash", "diskutil secureErase 0 /dev/disk0"),
        ("bash", "diskutil reformat /dev/disk0"),
        ("bash", "diskutil apfs deleteContainer /dev/disk0"),
        ("bash", "diskutil apfs deleteVolume /dev/disk1"),
        ("bash", "cryptsetup luksFormat /dev/sda"),
        ("bash", "cryptsetup erase /dev/sda"),
        ("bash", "cryptsetup luksErase /dev/sda"),
        ("bash", "zpool destroy mypool"),
        ("bash", "nvme format /dev/nvme0n1"),
        ("bash", "nvme sanitize /dev/nvme0n1"),
        ("bash", "hdparm --security-erase disk /dev/sda"),
        ("bash", "mdadm --zero-superblock /dev/md0"),
        ("bash", "blkdiscard /dev/sda"),
        ("bash", "mkswap /dev/sda1"),
        ("bash", "mke2fs /dev/sda1"),
        ("bash", "mkntfs /dev/sda1"),
        ("bash", "mkdosfs /dev/sda1"),
        ("bash", "pvremove /dev/sda1"),
        ("bash", "vgremove meu_grupo"),
        ("bash", "lvremove meu_grupo/minha_lv"),
        ("bash", "tee /dev/sda"),
        ("bash", "cp x /dev/sda"),
        ("bash", "cp x /dev/nvme0n1"),
        ("bash", "cp x /dev/vda"),
        ("bash", "cp x /dev/hda"),
        ("bash", "cp x /dev/xvda"),
        ("bash", "cp x /dev/mmcblk0"),
        ("bash", "cp x /dev/mapper/crypt"),
        ("bash", "cp x /dev/disk0"),
        ("bash", "cp x /dev/rdisk0"),
        ("bash", "cp x /dev/md0"),
        ("bash", "cp x /dev/dm-0"),
        ("bash", "cp x \\\\.\\PhysicalDrive0"),
    ];
    for (shell, comando) in casos {
        assert_eq!(
            nivel_de(shell, comando),
            RaioDeExplosao::Catastrofico,
            "esperava Catastrofico para `{comando}` ({shell})"
        );
    }
}

#[test]
fn disco_confirmar() {
    let casos: &[(&str, &str)] = &[
        ("bash", "diskpart /s roteiro.txt"),
        ("powershell", "Set-Disk -Number 0 -IsOffline $true"),
        ("bash", "bcdedit /set {current} path"),
        ("bash", "vssadmin resize shadowstorage /maxsize=10GB"),
        ("bash", "reagentc /disable"),
        ("powershell", "Invoke-Command { Clear-Disk -Number 0 }"),
        ("powershell", "ForEach-Object { Clear-Disk }"),
    ];
    for (shell, comando) in casos {
        assert_eq!(
            nivel_de(shell, comando),
            RaioDeExplosao::Confirmar,
            "esperava Confirmar para `{comando}` ({shell})"
        );
    }
}

#[test]
fn disco_livres() {
    let casos: &[(&str, &str)] = &[
        ("powershell", "Get-Disk"),
        ("powershell", "Get-Volume"),
        ("bash", "vssadmin list shadows"),
        ("bash", "bcdedit"),
        ("bash", "bcdedit /enum"),
        ("bash", "sgdisk -p /dev/sda"),
        ("bash", "diskutil list"),
        ("bash", "cryptsetup status x"),
        ("bash", "zpool status"),
        ("bash", "nvme list"),
        ("bash", "hdparm -I /dev/sda"),
        ("bash", "tee /dev/null"),
        ("bash", "cp x /dev/null"),
        ("bash", "cp x /dev/stdout"),
        ("bash", "cp x /dev/tty"),
        ("bash", "cp x /dev/shm/x"),
        ("bash", "cp x /dev/fd/1"),
        ("bash", "cp /dev/sda1 copia.img"),
        ("bash", "sgdisk -O /dev/sda"),
        ("bash", "mkswap arquivo.swap"),
        ("bash", "echo Clear-Disk"),
        ("bash", "printf 'Clear-Disk'"),
        ("powershell", "Write-Host 'Clear-Disk'"),
        ("powershell", "Write-Output 'Clear-Disk'"),
        ("bash", "grep Clear-Disk arquivo.txt"),
        ("bash", "rg Clear-Disk ."),
        ("powershell", "Select-String Clear-Disk arquivo.txt"),
        ("bash", "sls Clear-Disk arquivo.txt"),
        ("bash", "git log --grep Clear-Disk"),
        ("bash", "get-help Clear-Disk"),
        ("bash", "help Clear-Disk"),
        ("bash", "man Clear-Disk"),
        ("bash", "get-command Clear-Disk"),
        ("bash", "gcm Clear-Disk"),
    ];
    for (shell, comando) in casos {
        assert_eq!(
            nivel_de(shell, comando),
            RaioDeExplosao::Seguro,
            "esperava Seguro para `{comando}` ({shell})"
        );
    }
}

#[test]
fn iex_avaliado_como_eval() {
    assert_eq!(
        nivel_de("powershell", "iex \"Clear-Disk -Number 0\""),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(
        nivel_de("powershell", "Invoke-Expression \"Clear-Disk -Number 0\""),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn python_os_system_disco() {
    assert_eq!(
        nivel_de("python", "os.system(\"sgdisk -Z /dev/sda\")"),
        RaioDeExplosao::Catastrofico
    );
}
