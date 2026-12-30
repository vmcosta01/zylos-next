//! Quando as conversas vão para o SSD e quando voltam dele.
//!
//! O estado de uma conversa fica na RAM (`prefixo`) e só é gravado quando sai dela ou
//! quando o motor fica parado. Gravar a cada resposta gastaria o SSD à toa: o ponto de uma
//! resposta é trocado pelo da seguinte.
//!
//! Uma falha ao gravar nunca atrapalha a resposta. Sem o ponto, o motor relê o texto.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::{fs, io};

use serde_json::{json, Value};
use sysinfo::Disks;

use crate::conversas::ArmazemConversas;
use crate::foto::{sha256_hex, ChaveFoto, ErroFoto};
use crate::prefixo::Ponto;
use crate::tronco::EstadoMotor;

/// Versão do formato da conversa (`servidor::codificar_conversa`).
const MODELO_CONVERSA: &str = "qwen4-1";

/// O armazém de conversas ligado ao servidor.
pub struct Guarda {
    armazem: ArmazemConversas,
    pasta: PathBuf,
    modelo: String,
    /// Por que a última gravação falhou, se falhou.
    aviso: Option<String>,
}

impl Guarda {
    /// Abre a pasta das conversas do modelo com a identidade `modelo`. `teto` limita o que
    /// a pasta ocupa e `por_dia`, o que se grava num dia, em bytes.
    pub fn abrir(pasta: &Path, modelo: String, teto: u64, por_dia: u64) -> Result<Self, ErroFoto> {
        Ok(Self {
            armazem: ArmazemConversas::abrir(pasta, teto, por_dia)?,
            pasta: std::path::absolute(pasta)?,
            modelo,
            aviso: None,
        })
    }

    fn chave(&self, dono: &str, conversa: &str) -> ChaveFoto {
        ChaveFoto {
            dono: dono.to_string(),
            conversa: conversa.to_string(),
            modelo: self.modelo.clone(),
            contexto: 0,
            formato: "motor".to_string(),
            modelo_conversa: MODELO_CONVERSA.to_string(),
        }
    }

    /// Grava o ponto, se ele tem conversa e ainda não está no SSD. Devolve `true` se ele
    /// está no SSD agora.
    pub(crate) fn gravar(&mut self, ponto: &Ponto) -> bool {
        let Some(conversa) = &ponto.conversa else {
            return false;
        };
        if ponto.no_ssd {
            return true;
        }
        let resultado = self.armazem.guardar(
            &self.chave(&ponto.dono, conversa),
            &ponto.tokens,
            &ponto.estado,
            livre_em(&self.pasta),
        );
        self.aviso = resultado.err().map(|e| e.to_string());
        self.aviso.is_none()
    }

    /// O ponto do SSD que cobre mais de `mais_que` palavras de `novos`, se houver.
    pub(crate) fn buscar(
        &self,
        dono: &str,
        novos: &[u32],
        mais_que: usize,
        molde: &EstadoMotor,
    ) -> Option<(EstadoMotor, usize)> {
        self.armazem
            .buscar_comeco(&self.chave(dono, ""), novos, mais_que, molde)
            .ok()
            .flatten()
    }

    /// Apaga do SSD uma conversa do dono, ou todas.
    pub(crate) fn apagar(&self, dono: &str, conversa: Option<&str>) -> Result<usize, ErroFoto> {
        match conversa {
            Some(conversa) => self.armazem.apagar_conversa(dono, conversa),
            None => self.armazem.apagar_dono(dono),
        }
    }

    /// Quanto foi gravado hoje e o último aviso.
    pub(crate) fn situacao(&self) -> Value {
        json!({ "gravados_hoje": self.armazem.gravados_hoje(), "aviso": self.aviso })
    }
}

/// Bytes livres no disco da pasta; zero se não der para saber.
fn livre_em(pasta: &Path) -> u64 {
    Disks::new_with_refreshed_list()
        .iter()
        .filter(|d| pasta.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map_or(0, |d| d.available_space())
}

/// Identidade dos arquivos do modelo: tamanho, data e os primeiros 32 MB de cada um, onde
/// ficam as configurações e a lista dos pesos. Somar os 30 GB inteiros levaria minutos.
pub fn identidade_dos_arquivos(arquivos: &[&Path]) -> io::Result<String> {
    const COMECO: u64 = 32 << 20;
    let mut dados = Vec::new();
    for caminho in arquivos {
        let arquivo = fs::File::open(caminho)?;
        let sobre = arquivo.metadata()?;
        let data = sobre
            .modified()?
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        dados.extend_from_slice(&sobre.len().to_le_bytes());
        dados.extend_from_slice(&data.to_le_bytes());
        arquivo.take(COMECO).read_to_end(&mut dados)?;
    }
    Ok(sha256_hex(&dados))
}
