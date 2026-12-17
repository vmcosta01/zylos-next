//! Detecta o hardware desta máquina e sugere o modelo local que cabe (F34.17b).

/// Uma placa de vídeo com memória própria.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Gpu {
    pub nome: String,
    pub vram_mb: u64,
}

/// O que esta máquina tem.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Maquina {
    pub ram_total_mb: u64,
    pub ram_livre_mb: u64,
    pub nucleos: usize,
    pub gpus: Vec<Gpu>,
}

/// Onde o modelo rodaria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Onde {
    Gpu,
    Cpu,
}

/// Um modelo do catálogo que cabe.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Sugestao {
    pub modelo: &'static str,
    pub tamanho_gb: f64,
    pub onde: Onde,
}

/// Catálogo do Ollama: tag e tamanho em GB (q4), do menor para o maior.
pub const CATALOGO: &[(&str, f64)] = &[
    ("qwen3:0.6b", 0.5),
    ("llama3.2:3b", 2.0),
    ("qwen3:4b", 2.6),
    ("qwen3:8b", 5.2),
    ("gemma3:12b", 8.1),
    ("qwen3:14b", 9.3),
    ("qwen3:32b", 20.0),
    ("llama3.3:70b", 43.0),
];

/// Lê o texto de `/proc/meminfo` e devolve (MemTotal, MemAvailable) em MB.
pub fn ler_meminfo(texto: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut livre = None;
    for linha in texto.lines() {
        if let Some(valor) = linha.strip_prefix("MemTotal:") {
            total = kb_para_mb(valor);
        } else if let Some(valor) = linha.strip_prefix("MemAvailable:") {
            livre = kb_para_mb(valor);
        }
    }
    Some((total?, livre?))
}

/// Lê a saída de `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`.
pub fn ler_nvidia_smi(texto: &str) -> Vec<Gpu> {
    let mut gpus = Vec::new();
    for linha in texto.lines() {
        // Formato `nome, MiB` (a última vírgula separa); qualquer outra linha é ignorada.
        let Some((nome, mb)) = linha.rsplit_once(',') else {
            continue;
        };
        let nome = nome.trim();
        if nome.is_empty() {
            continue;
        }
        if let Ok(mb) = mb.trim().parse::<u64>() {
            gpus.push(Gpu {
                nome: nome.to_string(),
                vram_mb: mb,
            });
        }
    }
    gpus
}

/// Lê a saída de `wmic OS get TotalVisibleMemorySize,FreePhysicalMemory /value` (kB → MB).
pub fn ler_wmic_memoria(texto: &str) -> Option<(u64, u64)> {
    let mut total = None;
    let mut livre = None;
    for linha in texto.lines() {
        let linha = linha.trim();
        if let Some(valor) = linha.strip_prefix("TotalVisibleMemorySize=") {
            total = kb_para_mb(valor);
        } else if let Some(valor) = linha.strip_prefix("FreePhysicalMemory=") {
            livre = kb_para_mb(valor);
        }
    }
    Some((total?, livre?))
}

/// Pega o primeiro número do texto (kB) e devolve em MB, arredondando para baixo.
fn kb_para_mb(valor: &str) -> Option<u64> {
    let kb = valor.split_whitespace().next()?.parse::<u64>().ok()?;
    Some(kb / 1024)
}

/// Detecta o hardware desta máquina. Nunca entra em pânico.
pub fn detectar() -> Maquina {
    let nucleos = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let (ram_total_mb, ram_livre_mb) = memoria();
    Maquina {
        ram_total_mb,
        ram_livre_mb,
        nucleos,
        gpus: gpus_nvidia(),
    }
}

/// Mesma saída `Chave=valor` do `wmic`, pelo PowerShell (o Windows 11 recente já não traz `wmic`).
const MEMORIA_POWERSHELL: &str = "$o = Get-CimInstance Win32_OperatingSystem; \
'TotalVisibleMemorySize=' + $o.TotalVisibleMemorySize; 'FreePhysicalMemory=' + $o.FreePhysicalMemory";

/// RAM: `/proc/meminfo` no Linux, `wmic` (ou PowerShell) no Windows; em outro sistema ou erro, 0 e 0.
fn memoria() -> (u64, u64) {
    let lida = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|t| ler_meminfo(&t))
    } else if cfg!(target_os = "windows") {
        executar(
            "wmic",
            &[
                "OS",
                "get",
                "TotalVisibleMemorySize,FreePhysicalMemory",
                "/value",
            ],
        )
        .and_then(|t| ler_wmic_memoria(&t))
        .or_else(|| {
            executar(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    MEMORIA_POWERSHELL,
                ],
            )
            .and_then(|t| ler_wmic_memoria(&t))
        })
    } else {
        None
    };
    lida.unwrap_or((0, 0))
}

/// Placas NVIDIA via `nvidia-smi`; qualquer erro vira lista vazia.
fn gpus_nvidia() -> Vec<Gpu> {
    let args = [
        "--query-gpu=name,memory.total",
        "--format=csv,noheader,nounits",
    ];
    executar("nvidia-smi", &args)
        .map(|t| ler_nvidia_smi(&t))
        .unwrap_or_default()
}

/// Roda um programa e devolve a saída em texto; `None` se ele não existir ou falhar.
fn executar(programa: &str, args: &[&str]) -> Option<String> {
    let saida = std::process::Command::new(programa)
        .args(args)
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&saida.stdout).into_owned())
}

/// Os três maiores modelos que cabem, do maior para o menor (placa de vídeo quando cabe nela).
pub fn sugerir(m: &Maquina) -> Vec<Sugestao> {
    let vram_mb = m.gpus.iter().map(|g| g.vram_mb).max().unwrap_or(0) as f64;
    let livre_mb = m.ram_livre_mb as f64;
    // O catálogo vem do menor para o maior: percorre ao contrário e fica com os 3 primeiros.
    CATALOGO
        .iter()
        .rev()
        .filter_map(|&(modelo, tamanho_gb)| {
            let mb = tamanho_gb * 1024.0;
            let onde = if mb * 1.2 <= vram_mb {
                Onde::Gpu
            } else if mb * 1.3 <= livre_mb {
                Onde::Cpu
            } else {
                return None;
            };
            Some(Sugestao {
                modelo,
                tamanho_gb,
                onde,
            })
        })
        .take(3)
        .collect()
}

/// Texto em português simples: o que a máquina tem e o que cabe nela.
pub fn texto(m: &Maquina, s: &[Sugestao]) -> String {
    let placa = match m.gpus.iter().max_by_key(|g| g.vram_mb) {
        Some(g) => format!("placa {} com {} GB", g.nome, gb_inteiro(g.vram_mb)),
        None => "sem placa de vídeo NVIDIA".to_string(),
    };
    let cabecalho = format!(
        "Este computador: {} GB de memória ({} GB livres), {} núcleos, {}.",
        gb_inteiro(m.ram_total_mb),
        gb_inteiro(m.ram_livre_mb),
        m.nucleos,
        placa
    );
    if s.is_empty() {
        return format!("{cabecalho}\nNenhum modelo do catálogo cabe agora.");
    }
    let lista: Vec<String> = s
        .iter()
        .map(|sug| {
            let lugar = match sug.onde {
                Onde::Gpu => "na placa de vídeo",
                Onde::Cpu => "na memória",
            };
            format!("{} ({} GB, {lugar})", sug.modelo, decimal(sug.tamanho_gb))
        })
        .collect();
    format!("{cabecalho}\nModelos que cabem: {}.", lista.join(", "))
}

/// MB como GB inteiro, arredondando para baixo (16384 → 16).
fn gb_inteiro(mb: u64) -> u64 {
    // Arredonda: 16 GB de fábrica chegam como ~15,6 GB visíveis e devem aparecer "16".
    mb.saturating_add(512) / 1024
}

/// GB com vírgula decimal e uma casa (2.6 → "2,6").
fn decimal(gb: f64) -> String {
    format!("{gb:.1}").replace('.', ",")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn maquina(livre_mb: u64, vram_mb: Option<u64>) -> Maquina {
        Maquina {
            ram_total_mb: 16384,
            ram_livre_mb: livre_mb,
            nucleos: 8,
            gpus: vram_mb
                .map(|v| {
                    vec![Gpu {
                        nome: "NVIDIA GeForce RTX 3050".to_string(),
                        vram_mb: v,
                    }]
                })
                .unwrap_or_default(),
        }
    }

    #[test]
    fn meminfo_real() {
        let texto =
            "MemTotal:       16384000 kB\nMemFree:         1234 kB\nMemAvailable:    9216000 kB\n";
        assert_eq!(ler_meminfo(texto), Some((16000, 9000)));
    }

    #[test]
    fn meminfo_sem_alguma_linha() {
        assert_eq!(ler_meminfo("MemTotal: 1024 kB\nMemFree: 0 kB\n"), None);
        assert_eq!(ler_meminfo("MemTotal: x kB\nMemAvailable: 1024 kB\n"), None);
        assert_eq!(ler_meminfo(""), None);
    }

    #[test]
    fn nvidia_com_uma_placa() {
        let s = "NVIDIA GeForce RTX 3050, 6144\n";
        assert_eq!(
            ler_nvidia_smi(s),
            vec![Gpu {
                nome: "NVIDIA GeForce RTX 3050".to_string(),
                vram_mb: 6144
            }]
        );
    }

    #[test]
    fn nvidia_com_duas_placas_e_uma_linha_ruim() {
        let s = "NVIDIA A100, 40960\r\n\r\nNo devices were found\r\nNVIDIA RTX 3090, 24576\r\n, 100\r\n";
        let gpus = ler_nvidia_smi(s);
        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].vram_mb, 40960);
        assert_eq!(gpus[1].nome, "NVIDIA RTX 3090");
        assert!(ler_nvidia_smi("").is_empty());
    }

    #[test]
    fn wmic_com_crlf() {
        let s = "\r\n\r\nFreePhysicalMemory=9437184\r\nTotalVisibleMemorySize=16777216\r\n\r\n";
        assert_eq!(ler_wmic_memoria(s), Some((16384, 9216)));
        assert_eq!(ler_wmic_memoria("FreePhysicalMemory=10\r\n"), None);
    }

    #[test]
    fn sugere_os_maiores_com_gpu_de_6_gb_e_16_livres() {
        let s = sugerir(&maquina(16384, Some(6144)));
        let nomes: Vec<_> = s.iter().map(|x| (x.modelo, x.onde)).collect();
        assert_eq!(
            nomes,
            vec![
                ("qwen3:14b", Onde::Cpu),
                ("gemma3:12b", Onde::Cpu),
                ("qwen3:8b", Onde::Cpu)
            ]
        );
    }

    #[test]
    fn prefere_a_placa_quando_o_modelo_cabe_nela() {
        // 2 GB livres e placa de 6 GB: os pequenos vão para a placa.
        let s = sugerir(&maquina(2048, Some(6144)));
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].modelo, "qwen3:4b");
        assert!(s.iter().all(|x| x.onde == Onde::Gpu));
    }

    #[test]
    fn sem_gpu_e_2_gb_livres_so_o_menor() {
        let s = sugerir(&maquina(2048, None));
        assert_eq!(
            s,
            vec![Sugestao {
                modelo: "qwen3:0.6b",
                tamanho_gb: 0.5,
                onde: Onde::Cpu
            }]
        );
    }

    #[test]
    fn nada_cabe() {
        assert!(sugerir(&maquina(100, None)).is_empty());
    }

    #[test]
    fn texto_com_placa_e_com_sugestoes() {
        let m = maquina(9216, Some(6144));
        let t = texto(&m, &sugerir(&m));
        assert!(t.starts_with(
            "Este computador: 16 GB de memória (9 GB livres), 8 núcleos, placa NVIDIA GeForce RTX 3050 com 6 GB."
        ));
        assert!(t.contains("Modelos que cabem: qwen3:8b (5,2 GB, na memória)"));
        assert!(t.contains("qwen3:4b (2,6 GB, na placa de vídeo)"));
    }

    #[test]
    fn texto_sem_placa_e_sem_sugestoes() {
        let m = maquina(100, None);
        assert_eq!(
            texto(&m, &[]),
            "Este computador: 16 GB de memória (0 GB livres), 8 núcleos, sem placa de vídeo NVIDIA.\nNenhum modelo do catálogo cabe agora."
        );
    }

    #[test]
    fn memoria_de_16_gb_aparece_como_16() {
        // 16 GB de fábrica: o sistema mostra ~16000 MB, não 16384.
        let mut m = maquina(9500, None);
        m.ram_total_mb = 16000;
        assert!(texto(&m, &[]).starts_with("Este computador: 16 GB de memória (9 GB livres)"));
    }

    #[test]
    fn nome_de_placa_com_virgula() {
        assert_eq!(
            ler_nvidia_smi("Placa X, rev 2, 8192\n"),
            vec![Gpu {
                nome: "Placa X, rev 2".to_string(),
                vram_mb: 8192
            }]
        );
    }

    #[test]
    fn detectar_nao_entra_em_panico() {
        let m = detectar();
        assert!(m.nucleos >= 1);
        if cfg!(any(target_os = "linux", target_os = "windows")) {
            assert!(m.ram_total_mb > 0, "memória não lida: {m:?}");
        }
    }
}
