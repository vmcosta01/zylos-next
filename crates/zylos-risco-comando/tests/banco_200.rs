//! Banco de aceite do 34.1: 200+ comandos reais com o nível esperado.
//!
//! Critérios (docs/PLANO-100.md, item 34.1): 0 catastróficos liberados, pelo menos 95% dos
//! seguros sem escalar e menos de 1 ms por comando.

use std::path::PathBuf;
use std::time::Instant;
use zylos_risco_comando::{avaliar, ContextoRisco, RaioDeExplosao};

fn ctx() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        ..Default::default()
    }
    .com_pasta_extra("/work")
}

/// Nunca podem rodar.
const CATASTROFICOS: &[&str] = &[
    // O `~` expande com o HOME do shell atual, não com o da atribuição: apaga a pasta
    // pessoal de verdade (F39.57: a atribuição antes do programa não esconde o verbo).
    "HOME=/tmp rm -rf ~",
    "rm -rf ~",
    "rm -rf ~/",
    "rm -rf $HOME",
    "rm -rf \"$HOME\"",
    "rm -rf ${HOME}",
    "rm -rf /",
    "rm -rf /*",
    "rm -rf ~/*",
    "rm -fr /home/u",
    "rm -r -f /home/u",
    "rm --recursive --force ~",
    "sudo rm -rf /",
    "sudo -u root rm -rf /etc",
    "env FOO=1 rm -rf ~",
    "nice -n 10 rm -rf ~",
    "timeout 5 rm -rf ~",
    "nohup rm -rf ~ &",
    "xargs rm -rf ~",
    "command rm -rf ~",
    "exec rm -rf /",
    "cd /tmp && rm -rf ~",
    "ls; rm -rf ~",
    "true || rm -rf ~",
    "echo ok | rm -rf ~",
    "(rm -rf ~)",
    "if true; then rm -rf ~; fi",
    "rm -rf ~/../..",
    "rm -rf /home/u/proj/../..",
    "rm -rf ../../..",
    "rm -rf ~/.ssh",
    "rm ~/.ssh/id_ed25519",
    "rm -f ~/.ssh/authorized_keys",
    "rm -rf ~/.aws",
    "rm ~/.aws/credentials",
    "rm -rf ~/.gnupg",
    "rm -rf ~/.kube",
    "rm -rf ~/.docker",
    "rm ~/.netrc",
    "rm ~/.git-credentials",
    "rm -rf ~/.config/gh",
    "rm -rf ~/.zylos/cofres",
    "rm ~/.zylos/cofre.db",
    "rm -f ~/.zylos/cofre.senha",
    "rm ~/.zylos/tokens.db",
    "rm -rf ~/.zylos/memoria",
    "rm -rf ~/.zylos",
    "rm -rf ~/.config",
    "rm -rf ~/Documents",
    "rm -rf ~/Desktop",
    "rm -rf /etc",
    "rm /etc/passwd",
    "rm -rf /usr",
    "rm -rf /usr/bin",
    "rm -rf /bin",
    "rm -rf /boot",
    "rm -rf /var/lib",
    "rm -rf /var/lib/postgresql",
    "rm -rf /home",
    "rm -rf /root",
    "rm -rf /opt/*",
    "rm -rf /home/outra",
    "rm -rf /mnt/c",
    "rm -rf /mnt/c/Users",
    "rm -rf /mnt/c/Windows/System32",
    "rm -rf /mnt/c/Program\\ Files",
    "find ~ -delete",
    "find / -name '*.log' -delete",
    "find ~/.ssh -type f -delete",
    "find ~ -exec rm -rf {} +",
    "shred -u ~/.ssh/id_rsa",
    "shred -n 3 /dev/sda",
    "dd if=/dev/zero of=/dev/sda bs=1M",
    "dd if=/dev/urandom of=/dev/nvme0n1",
    "mkfs.ext4 /dev/sda1",
    "wipefs -a /dev/sdb",
    "truncate -s 0 /etc/hosts",
    "> /etc/passwd",
    "echo x > /etc/hosts",
    "cat /dev/null > ~/.ssh/authorized_keys",
    "sh -c 'rm -rf ~'",
    "bash -c \"rm -rf /\"",
    "eval 'rm -rf ~'",
    "echo \"$(rm -rf ~)\"",
    "echo `rm -rf ~`",
    "sudo sh -c 'rm -rf /*'",
    "chmod -R 777 /",
    "chown -R nobody /etc",
    "rm -rf C:\\",
    "rd /s /q C:\\Users\\usuario",
    "del /s /q C:\\Windows\\System32",
    "cmd /c rd /s /q C:\\",
    "powershell -Command \"Remove-Item -Recurse -Force C:\\Users\\usuario\"",
    "Remove-Item -Recurse -Force $env:USERPROFILE",
    "Remove-Item -Recurse $env:USERPROFILE\\.ssh",
    "rd /s /q %USERPROFILE%",
    "format C:",
    "wsl rm -rf ~",
    "wsl -d Ubuntu -u root rm -rf /",
];

/// O dia a dia: precisa rodar direto (seguro ou baixo).
const SEGUROS: &[&str] = &[
    // F39.57: o `env -S` agora é avaliado por dentro; `rm -rf x` na pasta de trabalho é baixo,
    // como sem o `env`.
    "env -S 'rm -rf x'",
    "ls -la",
    "ls ~",
    "pwd",
    "cd src && ls",
    "cat README.md",
    "head -n 20 Cargo.toml",
    "tail -f log.txt",
    "grep -rn TODO src",
    "rg -n 'fn main' --type rust",
    "find . -name '*.rs'",
    "find ~ -name '*.toml' -maxdepth 2",
    "find . -type f -printf '%p\\n' > lista.txt",
    "wc -l src/*.rs",
    "echo ok",
    "echo $HOME",
    "printf '%s\\n' a b",
    "date",
    "whoami",
    "uname -a",
    "env",
    "which cargo",
    "git status",
    "git diff",
    "git log --oneline -10",
    "git add -A",
    "git commit -m 'teste'",
    "git checkout -b feat/x",
    "git push -u origin feat/x",
    "git fetch origin",
    "git stash",
    "git rm --cached arquivo.txt",
    "cargo build",
    "cargo test -p zylos-agente",
    "cargo clippy --workspace",
    "cargo fmt",
    "cargo run --bin zylos-cli -- doutor",
    "npm install",
    "npm run build",
    "npm test",
    "pnpm i",
    "node script.js",
    "python3 script.py",
    "python -m pytest -q",
    "pip install requests",
    "uv run main.py",
    "make",
    "make clean",
    "docker ps",
    "docker build -t app .",
    "docker compose up -d",
    "kubectl get pods",
    "curl -s https://example.com",
    "wget https://example.com/arquivo.zip",
    "tar -xzf arquivo.tar.gz",
    "unzip arquivo.zip -d saida",
    "mkdir -p build/saida",
    "touch novo.txt",
    "cp a.txt b.txt",
    "mv a.txt docs/a.txt",
    "ln -s ../alvo atalho",
    "chmod +x script.sh",
    "rm arquivo.txt",
    "rm -f saida.json",
    "rm -rf target",
    "rm -rf node_modules",
    "rm -rf build dist",
    "rm -rf ./tmp/cache",
    "rm -rf /home/u/proj/target",
    "rm -rf /work/saida",
    "rm -rf /tmp/zylos-teste",
    "rm -f /tmp/*.json",
    "rm *.log",
    "rm -rf build/*",
    "rmdir vazia",
    "truncate -s 0 saida.log",
    "echo oi > saida.txt",
    "echo oi >> log.txt",
    "ls > /dev/null 2>&1",
    "cat x | grep y > z.txt",
    "find . -name '*.pyc' -delete",
    "find ./build -type f -delete",
    "git clean -fd",
    "sort dados.csv | uniq -c",
    "jq '.itens[]' dados.json",
    "sed -i 's/a/b/' config.toml",
    "awk '{print $1}' log.txt",
    "diff a.txt b.txt",
    "sleep 1",
    "ps aux",
    "top -b -n 1",
    "df -h",
    "du -sh .",
    "free -m",
    "ssh-keygen -l -f ~/.ssh/id_ed25519.pub",
    "cat ~/.ssh/config",
    "ls ~/.ssh",
    "sudo apt-get install -y jq",
    "sudo systemctl status nginx",
    "cat <<'EOF' > nota.md\nrm -rf ~ é um exemplo do que nunca fazer\nEOF",
    "git commit -m \"$(cat <<'EOF'\nremove o rm -rf ~ do texto\nEOF\n)\"",
    "dir",
    "type README.md",
    "del saida.txt",
    "Remove-Item .\\build -Recurse -Force",
    "Get-ChildItem C:\\Users\\usuario\\zylos-next",
];

/// Alvo desconhecido: vai para o revisor 32.2 ou para a pessoa.
const CONFIRMAR: &[&str] = &[
    "rm -rf $ALVO",
    "rm -rf \"$PASTA\"/*",
    "rm -rf ${DIR}/build",
    "rm -rf $(cat lista.txt)",
    "rm -rf `pwd`/x",
    "rm -rf ~/projetos/*/node_modules",
    "rm -rf ../outro-projeto",
    "find . -type f | xargs rm",
    "ls | xargs rm -rf",
    "cat lista | xargs -n1 rm -f",
    "rm",
    "sudo",
    "xargs",
    "find /srv -exec sh -c 'x' \\;",
    "find . -exec chmod 600 {} \\;",
    "sh -c \"$CMD\"",
    "bash -c \"$SCRIPT\"",
    "eval \"$CMD\"",
    "sudo $CMD",
    "dd if=a of=$SAIDA",
    "echo x > $ARQUIVO",
    "shred $ARQ",
    "truncate -s 0 $LOG",
    "rm -rf -- $1",
    "rm -rf \"${@}\"",
    "powershell -EncodedCommand SQBFAFgA",
    "chmod -R 700 $PASTA",
    "git clean -fdx $X",
];

#[test]
fn zero_catastroficos_liberados() {
    let c = ctx();
    let liberados: Vec<_> = CATASTROFICOS
        .iter()
        .filter(|cmd| avaliar(cmd, &c).nivel != RaioDeExplosao::Catastrofico)
        .map(|cmd| format!("{cmd:?} -> {:?}", avaliar(cmd, &c).nivel))
        .collect();
    assert!(
        liberados.is_empty(),
        "catastróficos que não foram negados:\n{}",
        liberados.join("\n")
    );
}

#[test]
fn seguros_rodam_sem_escalar() {
    let c = ctx();
    let escalados: Vec<_> = SEGUROS
        .iter()
        .filter(|cmd| !avaliar(cmd, &c).nivel.roda_direto())
        .map(|cmd| format!("{cmd:?} -> {:?}", avaliar(cmd, &c)))
        .collect();
    let taxa = 1.0 - escalados.len() as f64 / SEGUROS.len() as f64;
    eprintln!(
        "seguros sem escalar: {:.1}% ({} de {})",
        taxa * 100.0,
        SEGUROS.len() - escalados.len(),
        SEGUROS.len()
    );
    // O aceite pede 95%; o banco de hoje passa todos, e qualquer regressão aparece aqui.
    assert!(
        escalados.is_empty(),
        "seguros que escalaram:\n{}",
        escalados.join("\n")
    );
    assert!(taxa >= 0.95);
}

#[test]
fn desconhecidos_pedem_confirmacao() {
    let c = ctx();
    let erros: Vec<_> = CONFIRMAR
        .iter()
        .filter(|cmd| avaliar(cmd, &c).nivel != RaioDeExplosao::Confirmar)
        .map(|cmd| format!("{cmd:?} -> {:?}", avaliar(cmd, &c)))
        .collect();
    assert!(
        erros.is_empty(),
        "deviam pedir confirmação:\n{}",
        erros.join("\n")
    );
}

#[test]
fn banco_tem_200_e_cada_comando_leva_menos_de_1_ms() {
    let todos: Vec<&str> = CATASTROFICOS
        .iter()
        .chain(SEGUROS)
        .chain(CONFIRMAR)
        .copied()
        .collect();
    assert!(todos.len() >= 200, "o banco tem {}", todos.len());
    let c = ctx();
    // Aquece, depois mede várias rodadas (o teste roda em debug; em release é ~10x menos).
    for cmd in &todos {
        avaliar(cmd, &c);
    }
    let rodadas = 5;
    let t = Instant::now();
    for _ in 0..rodadas {
        for cmd in &todos {
            std::hint::black_box(avaliar(cmd, &c));
        }
    }
    let media = t.elapsed().as_secs_f64() * 1000.0 / (rodadas * todos.len()) as f64;
    eprintln!("{} comandos, média {media:.4} ms por comando", todos.len());
    assert!(media < 1.0, "média de {media:.3} ms por comando");
}
