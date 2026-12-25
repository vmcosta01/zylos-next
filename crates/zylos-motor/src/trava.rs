//! Trava de um processo por vez e controle da placa (tarefa 6 da Fase 3): placa
//! desligada por padrão; depois de uma falha, fica na CPU até reiniciar.

use std::path::{Path, PathBuf};

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::time::{Duration, SystemTime};

/// Erro ao adquirir uma trava de arquivo.
#[derive(Debug)]
pub enum ErroTrava {
    /// A trava já existe e está ocupada por outro processo.
    Ocupada {
        /// O pid do processo que detém a trava, se puder ser lido.
        pid: Option<u32>,
    },
    /// Erro de entrada e saída ao criar, ler ou remover o arquivo da trava.
    Io(io::Error),
}

impl fmt::Display for ErroTrava {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroTrava::Ocupada { pid } => match pid {
                Some(pid) => write!(f, "trava já ocupada pelo processo {pid}"),
                None => write!(f, "trava já existe"),
            },
            ErroTrava::Io(e) => write!(f, "erro de E/S na trava: {e}"),
        }
    }
}

impl std::error::Error for ErroTrava {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroTrava::Ocupada { .. } => None,
            ErroTrava::Io(e) => Some(e),
        }
    }
}

/// Trava de arquivo que garante um processo por vez.
///
/// O arquivo da trava é criado ao adquirir e removido ao descartar.
#[derive(Debug)]
pub struct Trava {
    /// Caminho do arquivo da trava.
    caminho: PathBuf,
}

impl Trava {
    /// Adquire a trava criando o arquivo em `caminho` com `create_new`.
    ///
    /// Se o arquivo já existir, devolve [`ErroTrava::Ocupada`] com o pid
    /// lido do arquivo, quando possível.
    pub fn adquirir(caminho: &Path) -> Result<Trava, ErroTrava> {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(caminho)
        {
            Ok(mut arquivo) => {
                if let Err(e) = arquivo.write_all(std::process::id().to_string().as_bytes()) {
                    let _ = fs::remove_file(caminho);
                    return Err(ErroTrava::Io(e));
                }
                Ok(Trava {
                    caminho: caminho.to_path_buf(),
                })
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                let pid = fs::read_to_string(caminho)
                    .ok()
                    .and_then(|texto| texto.trim().parse::<u32>().ok());
                Err(ErroTrava::Ocupada { pid })
            }
            Err(e) => Err(ErroTrava::Io(e)),
        }
    }

    /// Adquire a trava, removendo antes uma trava cuja data de
    /// modificação seja mais velha que `idade_maxima`.
    ///
    /// Se a trava for removida, tenta adquirir uma única vez.
    pub fn adquirir_ou_limpar_velha(
        caminho: &Path,
        idade_maxima: Duration,
    ) -> Result<Trava, ErroTrava> {
        if let Ok(meta) = fs::metadata(caminho) {
            if let Ok(modificado) = meta.modified() {
                if let Ok(idade) = SystemTime::now().duration_since(modificado) {
                    if idade > idade_maxima {
                        let _ = fs::remove_file(caminho);
                        return Self::adquirir(caminho);
                    }
                }
            }
        }
        Self::adquirir(caminho)
    }

    /// Devolve o caminho do arquivo da trava.
    pub fn caminho(&self) -> &Path {
        &self.caminho
    }
}

impl Drop for Trava {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.caminho);
    }
}

/// Estado da placa de vídeo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EstadoPlaca {
    /// A placa está desligada.
    #[default]
    Desligada,
    /// A placa está ligada e pode ser usada.
    Ligada,
    /// A placa caiu para a CPU e não voltará até reiniciar o processo.
    CaiuParaCpu {
        /// O motivo da primeira falha registrada.
        motivo: String,
    },
}

/// Controle do estado da placa de vídeo.
#[derive(Debug, Default)]
pub struct ControlePlaca {
    /// Estado atual da placa.
    estado: EstadoPlaca,
}

impl ControlePlaca {
    /// Devolve o estado atual da placa.
    pub fn estado(&self) -> &EstadoPlaca {
        &self.estado
    }

    /// Liga a placa, de `Desligada` para `Ligada`.
    ///
    /// Devolve `true` se a placa foi ligada. Se já estiver ligada,
    /// devolve `true` sem mudar. Se já tiver caído para a CPU, não muda
    /// e devolve `false`.
    pub fn ligar(&mut self) -> bool {
        match self.estado {
            EstadoPlaca::Desligada => {
                self.estado = EstadoPlaca::Ligada;
                true
            }
            EstadoPlaca::Ligada => true,
            EstadoPlaca::CaiuParaCpu { .. } => false,
        }
    }

    /// Registra uma falha da placa, caindo para a CPU.
    ///
    /// Se já tiver caído, mantém o primeiro motivo registrado.
    pub fn registrar_falha(&mut self, motivo: &str) {
        if !matches!(self.estado, EstadoPlaca::CaiuParaCpu { .. }) {
            self.estado = EstadoPlaca::CaiuParaCpu {
                motivo: motivo.to_string(),
            };
        }
    }

    /// Devolve `true` somente quando a placa está ligada.
    pub fn usar_placa(&self) -> bool {
        matches!(self.estado, EstadoPlaca::Ligada)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Contador para gerar nomes únicos de pastas temporárias.
    static CONTADOR: AtomicU32 = AtomicU32::new(0);

    /// Pasta temporária própria do teste, apagada ao descartar.
    struct PastaTemp(PathBuf);

    impl PastaTemp {
        fn nova() -> Self {
            let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
            let caminho =
                std::env::temp_dir().join(format!("zylos-motor-trava-{}-{n}", std::process::id()));
            let _ = fs::create_dir_all(&caminho);
            PastaTemp(caminho)
        }

        fn arquivo(&self, nome: &str) -> PathBuf {
            self.0.join(nome)
        }
    }

    impl Drop for PastaTemp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn segundo_adquirir_e_recusado_com_pid_certo() {
        let pasta = PastaTemp::nova();
        let caminho = pasta.arquivo("trava.lock");
        let primeira = Trava::adquirir(&caminho).unwrap();
        assert_eq!(primeira.caminho(), caminho.as_path());
        match Trava::adquirir(&caminho) {
            Err(ErroTrava::Ocupada { pid }) => {
                assert_eq!(pid, Some(std::process::id()));
            }
            outro => panic!("esperava Ocupada, recebeu {outro:?}"),
        }
    }

    #[test]
    fn apos_drop_adquirir_de_novo_funciona() {
        let pasta = PastaTemp::nova();
        let caminho = pasta.arquivo("trava.lock");
        {
            let _primeira = Trava::adquirir(&caminho).unwrap();
        }
        let segunda = Trava::adquirir(&caminho).unwrap();
        assert_eq!(segunda.caminho(), caminho.as_path());
    }

    #[test]
    fn trava_velha_e_limpa() {
        let pasta = PastaTemp::nova();
        let caminho = pasta.arquivo("trava.lock");
        let _primeira = Trava::adquirir(&caminho).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        let segunda = Trava::adquirir_ou_limpar_velha(&caminho, Duration::ZERO).unwrap();
        assert_eq!(segunda.caminho(), caminho.as_path());
    }

    #[test]
    fn placa_comeca_desligada() {
        let mut controle = ControlePlaca::default();
        assert_eq!(controle.estado(), &EstadoPlaca::Desligada);
        assert!(!controle.usar_placa());
        assert!(controle.ligar());
        assert_eq!(controle.estado(), &EstadoPlaca::Ligada);
        assert!(controle.usar_placa());
    }

    #[test]
    fn falha_cai_para_cpu_e_nao_religa() {
        let mut controle = ControlePlaca::default();
        assert!(controle.ligar());
        controle.registrar_falha("falha simulada");
        assert_eq!(
            controle.estado(),
            &EstadoPlaca::CaiuParaCpu {
                motivo: "falha simulada".to_string()
            }
        );
        assert!(!controle.usar_placa());
        assert!(!controle.ligar());
        assert_eq!(
            controle.estado(),
            &EstadoPlaca::CaiuParaCpu {
                motivo: "falha simulada".to_string()
            }
        );
    }

    #[test]
    fn primeiro_motivo_e_mantido() {
        let mut controle = ControlePlaca::default();
        controle.registrar_falha("primeiro");
        controle.registrar_falha("segundo");
        assert_eq!(
            controle.estado(),
            &EstadoPlaca::CaiuParaCpu {
                motivo: "primeiro".to_string()
            }
        );
    }
}
