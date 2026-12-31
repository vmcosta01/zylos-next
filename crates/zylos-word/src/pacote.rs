//! O `.docx` como pacote ZIP: abre com limites, troca partes e salva na mesma ordem (F83.2).

use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MAX_PARTES: usize = 5_000;
const MAX_PARTE: usize = 50 * 1024 * 1024;
const MAX_TOTAL: usize = 200 * 1024 * 1024;

/// Pacote .docx: partes na ordem do arquivo, só arquivos.
#[derive(Debug, Clone)]
pub struct Pacote {
    partes: Vec<(String, Vec<u8>)>,
}

impl Pacote {
    /// Abre um .docx (ZIP) e lê todas as partes, com limites de tamanho.
    pub fn abrir(bytes: &[u8]) -> Result<Self, String> {
        let mut arq = ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| format!("o arquivo não é um .docx válido: {e}"))?;
        let mut partes: Vec<(String, Vec<u8>)> = Vec::new();
        let mut total: usize = 0;
        for i in 0..arq.len() {
            let mut entrada = arq
                .by_index(i)
                .map_err(|e| format!("o arquivo não é um .docx válido: {e}"))?;
            if entrada.is_dir() {
                continue;
            }
            let nome = entrada
                .name()
                .map_err(|e| format!("o arquivo não é um .docx válido: {e}"))?
                .into_owned();
            if partes.iter().any(|(n, _)| n == &nome) {
                return Err(format!("parte repetida: {nome}"));
            }
            if partes.len() >= MAX_PARTES {
                return Err("limite de partes excedido".to_string());
            }
            let mut buf: Vec<u8> = Vec::new();
            let mut limitado = entrada.by_ref().take((MAX_PARTE + 1) as u64);
            limitado
                .read_to_end(&mut buf)
                .map_err(|e| format!("o arquivo não é um .docx válido: {e}"))?;
            if buf.len() > MAX_PARTE {
                return Err(format!("parte maior que o limite: {nome}"));
            }
            total = total.saturating_add(buf.len());
            if total > MAX_TOTAL {
                return Err("tamanho total maior que o limite".to_string());
            }
            partes.push((nome, buf));
        }
        if !partes.iter().any(|(n, _)| n == "word/document.xml") {
            return Err("o arquivo não é um .docx: falta word/document.xml".to_string());
        }
        Ok(Self { partes })
    }

    /// Retorna os bytes da parte, se existir.
    pub fn parte(&self, nome: &str) -> Option<&[u8]> {
        self.partes
            .iter()
            .find(|(n, _)| n == nome)
            .map(|(_, b)| b.as_slice())
    }

    /// Troca a parte ou acrescenta no fim.
    pub fn por(&mut self, nome: &str, bytes: Vec<u8>) {
        if let Some((_, b)) = self.partes.iter_mut().find(|(n, _)| n == nome) {
            *b = bytes;
        } else {
            self.partes.push((nome.to_string(), bytes));
        }
    }

    /// Tira a parte, se existir.
    pub fn tirar(&mut self, nome: &str) {
        self.partes.retain(|(n, _)| n != nome);
    }

    /// Nomes das partes, na ordem do arquivo.
    pub fn nomes(&self) -> impl Iterator<Item = &str> {
        self.partes.iter().map(|(n, _)| n.as_str())
    }

    /// Lê uma parte como XML, se existir.
    pub fn xml(&self, nome: &str) -> Result<Option<crate::xml::Xml>, String> {
        match self.parte(nome) {
            None => Ok(None),
            Some(b) => crate::xml::ler(b)
                .map(Some)
                .map_err(|e| format!("{nome}: {e}")),
        }
    }

    /// Salva como ZIP com deflate, mesma ordem e data fixa.
    pub fn salvar(&self) -> Result<Vec<u8>, String> {
        let mut buf: Vec<u8> = Vec::new();
        let mut escritor = ZipWriter::new(Cursor::new(&mut buf));
        let opcoes = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(zip::DateTime::default());
        for (nome, bytes) in &self.partes {
            escritor
                .start_file(nome.as_str(), opcoes)
                .map_err(|e| format!("erro ao escrever {nome}: {e}"))?;
            escritor
                .write_all(bytes)
                .map_err(|e| format!("erro ao escrever {nome}: {e}"))?;
        }
        escritor
            .finish()
            .map_err(|e| format!("erro ao fechar o pacote: {e}"))?;
        Ok(buf)
    }
}
