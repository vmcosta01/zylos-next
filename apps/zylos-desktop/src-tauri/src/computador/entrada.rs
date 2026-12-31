//! Diário de entrada (76.2): cada evento de entrada (clicar, digitar, tecla) fica
//! anotado como `enviado`, `nao_enviado` ou `incerto`, com número de ordem, num
//! arquivo JSONL `entradas.jsonl` dentro da pasta de prints da execução.
//!
//! O `incerto` NUNCA é repetido sem o agente olhar a tela antes: o diário grava
//! `olhou` quando uma captura com sucesso limpa a pendência.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// O que aconteceu com um evento de entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoEntrada {
    Enviado,
    NaoEnviado,
    Incerto,
}

/// Falha de uma entrada, já com o estado dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalhaEntrada {
    pub erro: String,
    pub estado: EstadoEntrada,
}

impl FalhaEntrada {
    /// Nada saiu: pode tentar de novo sem olhar a tela.
    pub fn nao_enviado(erro: impl Into<String>) -> Self {
        Self {
            erro: erro.into(),
            estado: EstadoEntrada::NaoEnviado,
        }
    }

    /// Talvez saiu: o agente precisa olhar a tela antes de repetir.
    pub fn incerto(erro: impl Into<String>) -> Self {
        Self {
            erro: erro.into(),
            estado: EstadoEntrada::Incerto,
        }
    }
}

/// Erro sem estado declarado aconteceu antes do evento: nada saiu.
impl From<String> for FalhaEntrada {
    fn from(erro: String) -> Self {
        Self::nao_enviado(erro)
    }
}

/// Uma linha do diário. `Enviando` é a intenção, escrita antes de mandar o evento; o
/// desfecho vem depois com a mesma ordem. `Olhou`: o agente viu a tela depois da dúvida.
#[derive(Debug, Serialize, Deserialize)]
struct Linha {
    ordem: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    acao: Option<String>,
    estado: Marca,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Marca {
    Enviando,
    Olhou,
    #[serde(untagged)]
    Desfecho(EstadoEntrada),
}

impl Marca {
    /// Fica a dúvida se o evento chegou ao computador?
    fn em_duvida(self) -> bool {
        matches!(
            self,
            Marca::Enviando | Marca::Desfecho(EstadoEntrada::Incerto)
        )
    }
}

/// O diário de uma execução. Não guarda o texto digitado, a tecla nem as
/// coordenadas: só a ordem, a ação e o estado.
pub struct Diario {
    arquivo: PathBuf,
    /// Última ordem usada (0 = diário vazio).
    ultima: u64,
    /// Ordem de que não se sabe o desfecho.
    pendente: Option<u64>,
}

impl Diario {
    /// Abre o diário da pasta (criada se preciso) e relê o que já está gravado.
    pub fn abrir(pasta: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(pasta)?;
        let arquivo = pasta.join("entradas.jsonl");
        let texto = match std::fs::read(&arquivo) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let (mut ultima, mut pendente) = (0u64, None);
        for linha in texto.lines().filter(|l| !l.trim().is_empty()) {
            match serde_json::from_str::<Linha>(linha) {
                Ok(l) => {
                    ultima = ultima.max(l.ordem);
                    pendente = l.estado.em_duvida().then_some(l.ordem);
                }
                // Linha cortada por uma queda: algo pode ter sido enviado.
                Err(_) => {
                    ultima += 1;
                    pendente = Some(ultima);
                }
            }
        }
        // A próxima linha não pode grudar numa cortada.
        if !texto.is_empty() && !texto.ends_with('\n') {
            acrescentar(&arquivo, "\n")?;
        }
        Ok(Self {
            arquivo,
            ultima,
            pendente,
        })
    }

    /// A ordem pendente, se houver.
    pub fn pendente(&self) -> Option<u64> {
        self.pendente
    }

    /// Grava a intenção e devolve a ordem. Se não der para gravar, a entrada não
    /// acontece: o chamador recebe `Err` e não manda nada.
    pub fn enviando(&mut self, acao: &str) -> io::Result<u64> {
        let ordem = self.ultima + 1;
        self.gravar(ordem, Some(acao.to_string()), Marca::Enviando)?;
        self.ultima = ordem;
        Ok(ordem)
    }

    /// Grava o desfecho da ordem; `Incerto` mantém a pendência até [`Diario::olhou`].
    pub fn desfecho(&mut self, ordem: u64, estado: EstadoEntrada) -> io::Result<()> {
        self.gravar(ordem, None, Marca::Desfecho(estado))
    }

    /// O agente viu a tela depois da ordem em dúvida: ela deixa de travar.
    pub fn olhou(&mut self, ordem: u64) -> io::Result<()> {
        self.gravar(ordem, None, Marca::Olhou)
    }

    fn gravar(&mut self, ordem: u64, acao: Option<String>, estado: Marca) -> io::Result<()> {
        let linha = Linha {
            ordem,
            acao,
            estado,
        };
        let texto = serde_json::to_string(&linha).map_err(io::Error::other)?;
        acrescentar(&self.arquivo, &format!("{texto}\n"))?;
        self.pendente = estado.em_duvida().then_some(ordem);
        Ok(())
    }
}

/// Acrescenta e só volta com os bytes no disco: a intenção tem de sobreviver a uma queda.
fn acrescentar(arquivo: &Path, texto: &str) -> io::Result<()> {
    let mut f = OpenOptions::new().create(true).append(true).open(arquivo)?;
    f.write_all(texto.as_bytes())?;
    f.sync_data()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diario_grava_enviando_e_desfecho_sem_texto() {
        let d = tempfile::tempdir().unwrap();
        let mut diario = Diario::abrir(d.path()).unwrap();
        let ordem = diario.enviando("digitar").unwrap();
        assert_eq!(ordem, 1);
        assert_eq!(diario.pendente(), Some(1));
        diario.desfecho(ordem, EstadoEntrada::Enviado).unwrap();
        assert_eq!(diario.pendente(), None);
        let texto = std::fs::read_to_string(d.path().join("entradas.jsonl")).unwrap();
        assert!(
            texto.contains(r#"{"ordem":1,"acao":"digitar","estado":"enviando"}"#),
            "{texto}"
        );
        assert!(
            texto.contains(r#"{"ordem":1,"estado":"enviado"}"#),
            "{texto}"
        );
        assert!(!texto.contains("segredo"), "{texto}");
    }

    #[test]
    fn incerto_fica_pendente_ate_olhar() {
        let d = tempfile::tempdir().unwrap();
        let mut diario = Diario::abrir(d.path()).unwrap();
        let ordem = diario.enviando("tecla").unwrap();
        diario.desfecho(ordem, EstadoEntrada::Incerto).unwrap();
        assert_eq!(diario.pendente(), Some(ordem));
        diario.olhou(ordem).unwrap();
        assert_eq!(diario.pendente(), None);
    }

    #[test]
    fn reabrir_com_enviando_sem_desfecho_e_pendencia() {
        let d = tempfile::tempdir().unwrap();
        let mut diario = Diario::abrir(d.path()).unwrap();
        let ordem = diario.enviando("clicar").unwrap();
        drop(diario);
        let diario = Diario::abrir(d.path()).unwrap();
        assert_eq!(diario.pendente(), Some(ordem));
    }

    #[test]
    fn reabrir_com_linha_cortada_no_fim_e_pendencia() {
        let d = tempfile::tempdir().unwrap();
        let mut diario = Diario::abrir(d.path()).unwrap();
        let ordem = diario.enviando("clicar").unwrap();
        diario.desfecho(ordem, EstadoEntrada::Enviado).unwrap();
        drop(diario);
        // Simula crash no meio da gravação da próxima linha.
        let mut f = OpenOptions::new()
            .append(true)
            .open(d.path().join("entradas.jsonl"))
            .unwrap();
        f.write_all(b"{\"ordem\":2,\"acao\":\"digi").unwrap();
        let mut diario = Diario::abrir(d.path()).unwrap();
        assert_eq!(diario.pendente(), Some(2));
        // A linha seguinte não gruda na cortada.
        diario.olhou(2).unwrap();
        assert_eq!(Diario::abrir(d.path()).unwrap().pendente(), None);
    }
}
