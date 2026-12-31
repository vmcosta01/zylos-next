//! Trava de um processo por vez e controle da placa (tarefa 6 da Fase 3): placa
//! desligada por padrão; depois de uma falha, fica na CPU até reiniciar.

use std::path::{Path, PathBuf};

use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::time::Duration;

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
/// Usa a trava exclusiva do sistema operacional sobre o arquivo
/// (`File::try_lock`): ela some sozinha se o processo morrer, então uma trava
/// esquecida por uma queda nunca bloqueia o próximo processo, e um processo
/// vivo nunca perde a sua. O arquivo fica no lugar ao soltar; só a trava sai.
#[derive(Debug)]
pub struct Trava {
    /// Caminho do arquivo da trava.
    caminho: PathBuf,
    /// Arquivo aberto que segura a trava enquanto existir.
    _arquivo: File,
}

impl Trava {
    /// Adquire a trava exclusiva sobre o arquivo em `caminho`, criando-o se
    /// preciso, e grava nele o pid do processo atual.
    ///
    /// Se outro processo (ou outro objeto `Trava` neste processo) já a
    /// segura, devolve [`ErroTrava::Ocupada`] com o pid lido do arquivo.
    pub fn adquirir(caminho: &Path) -> Result<Trava, ErroTrava> {
        let mut arquivo = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(caminho)
            .map_err(ErroTrava::Io)?;
        match arquivo.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let pid = fs::read_to_string(caminho)
                    .ok()
                    .and_then(|texto| texto.trim().parse::<u32>().ok());
                return Err(ErroTrava::Ocupada { pid });
            }
            Err(TryLockError::Error(e)) => return Err(ErroTrava::Io(e)),
        }
        arquivo.set_len(0).map_err(ErroTrava::Io)?;
        arquivo
            .write_all(std::process::id().to_string().as_bytes())
            .map_err(ErroTrava::Io)?;
        arquivo.flush().map_err(ErroTrava::Io)?;
        Ok(Trava {
            caminho: caminho.to_path_buf(),
            _arquivo: arquivo,
        })
    }

    // peça solta: trava da placa, ainda não ligada ao servidor
    /// Igual a [`Trava::adquirir`]. Mantida para quem pensa em "trava velha":
    /// com a trava do sistema, a de um processo morto já está solta, e a de um
    /// processo vivo nunca é tirada, qualquer que seja a idade do arquivo.
    pub fn adquirir_ou_limpar_velha(
        caminho: &Path,
        _idade_maxima: Duration,
    ) -> Result<Trava, ErroTrava> {
        Self::adquirir(caminho)
    }

    /// Devolve o caminho do arquivo da trava.
    pub fn caminho(&self) -> &Path {
        &self.caminho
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

    // peça solta: trava da placa, ainda não ligada ao servidor
    /// Registra uma falha da placa, caindo para a CPU.
    ///
    /// Vale a partir de qualquer estado: uma falha antes de ligar também deixa
    /// o processo na CPU até reiniciar. Se já tiver caído, mantém o primeiro motivo.
    pub fn registrar_falha(&mut self, motivo: &str) {
        if !matches!(self.estado, EstadoPlaca::CaiuParaCpu { .. }) {
            self.estado = EstadoPlaca::CaiuParaCpu {
                motivo: motivo.to_string(),
            };
        }
    }

    // peça solta: trava da placa, ainda não ligada ao servidor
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
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let caminho = std::env::temp_dir().join(format!(
                "zylos-motor-trava-{}-{nanos}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&caminho).unwrap();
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
    fn arquivo_esquecido_por_queda_nao_bloqueia() {
        // Um processo que caiu deixa o arquivo com o pid dele, mas sem trava.
        let pasta = PastaTemp::nova();
        let caminho = pasta.arquivo("trava.lock");
        fs::write(&caminho, "999999").unwrap();
        let trava = Trava::adquirir(&caminho).unwrap();
        assert_eq!(
            fs::read_to_string(trava.caminho()).unwrap(),
            std::process::id().to_string()
        );
    }

    #[test]
    fn trava_viva_nunca_e_tirada_pela_idade() {
        let pasta = PastaTemp::nova();
        let caminho = pasta.arquivo("trava.lock");
        let _primeira = Trava::adquirir(&caminho).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        assert!(matches!(
            Trava::adquirir_ou_limpar_velha(&caminho, Duration::ZERO),
            Err(ErroTrava::Ocupada { .. })
        ));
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
