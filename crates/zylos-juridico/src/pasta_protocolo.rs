//! F86.1: a pasta de um protocolo no PJe. A petição e os anexos na ordem, cada um com tipo,
//! descrição e a marca (sha256) do arquivo. A conferência vale para um conteúdo exato: qualquer
//! mudança depois dela troca o selo e a derruba.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::hashes::sha256_hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Peticao,
    Anexo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Especie {
    Pdf,
    Audio,
    Video,
}

/// Um arquivo pronto para subir ao PJe. Áudio e vídeo têm uma parte só, sem páginas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parte {
    pub nome: String,
    pub sha256: String,
    pub bytes: u64,
    pub paginas: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arquivo {
    pub id: u32,
    pub papel: Papel,
    pub especie: Especie,
    pub tipo_documento: String,
    pub descricao: String,
    pub nome_original: String,
    /// Do original guardado em `originais/<id>.<extensao>`.
    pub sha256: String,
    pub bytes: u64,
    pub extensao: String,
    /// Texto de cada página do PDF (vazio se a página é imagem). Áudio e vídeo: vazio.
    #[serde(skip)]
    pub texto: Vec<String>,
    pub partes: Vec<Parte>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conferido {
    pub quem: String,
    pub quando: String,
    pub selo: String,
    /// Por que a pessoa seguiu mesmo com um achado que impede.
    pub motivo: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Preparando,
    Conferido,
    NaoConfirmado,
    Protocolado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evento {
    pub quando: String,
    pub quem: String,
    pub o_que: String,
}

/// O que a pessoa informa. `prazo: None` com `sem_prazo: false` quer dizer "não informado".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dados {
    pub numero: String,
    pub grau: u8,
    /// De quem é o advogado.
    pub representado: String,
    /// As outras partes.
    pub partes: Vec<String>,
    pub prazo: Option<NaiveDate>,
    #[serde(default)]
    pub sem_prazo: bool,
    #[serde(default)]
    pub procuracao_nos_autos: bool,
    #[serde(default)]
    pub gratuidade: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protocolo {
    pub versao: u32,
    pub id: String,
    pub dados: Dados,
    pub arquivos: Vec<Arquivo>,
    pub conferido: Option<Conferido>,
    pub situacao: Situacao,
    pub recibo: Option<ReciboGuardado>,
    pub historico: Vec<Evento>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReciboGuardado {
    pub sha256: String,
    /// `None` quando o recibo não deu para ler e a pessoa confirmou olhando o processo.
    pub lido: Option<crate::recibo_pje::Recibo>,
    pub confirmado_por: String,
    pub quando: String,
}

impl Protocolo {
    pub fn peticao(&self) -> Option<&Arquivo> {
        self.arquivos.iter().find(|a| a.papel == Papel::Peticao)
    }

    pub fn anexos(&self) -> impl Iterator<Item = &Arquivo> {
        self.arquivos.iter().filter(|a| a.papel == Papel::Anexo)
    }

    /// A marca do que vai ser protocolado: os dados e os arquivos, na ordem.
    pub fn selo(&self) -> String {
        // JSON, e não texto colado: "ab"+"c" e "a"+"bc" não podem dar o mesmo selo.
        let conteudo = serde_json::json!([self.dados, self.arquivos]);
        sha256_hex(conteudo.to_string().as_bytes())
    }

    pub fn conferencia_vale(&self) -> bool {
        self.conferido
            .as_ref()
            .is_some_and(|c| c.selo == self.selo())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arquivo(id: u32, papel: Papel) -> Arquivo {
        Arquivo {
            id,
            papel,
            especie: Especie::Pdf,
            tipo_documento: "Petição".into(),
            descricao: "Manifestação".into(),
            nome_original: "peca.pdf".into(),
            sha256: "aa".into(),
            bytes: 10,
            extensao: "pdf".into(),
            texto: vec![],
            partes: vec![Parte {
                nome: "01_peca.pdf".into(),
                sha256: "bb".into(),
                bytes: 10,
                paginas: Some((1, 1)),
            }],
            avisos: vec![],
        }
    }

    fn conferido() -> Protocolo {
        let mut p = Protocolo {
            versao: 1,
            id: "0123456789ab".into(),
            dados: Dados {
                numero: "0001234-56.2024.8.08.0001".into(),
                grau: 1,
                representado: "Maria Exemplo".into(),
                partes: vec![],
                prazo: None,
                sem_prazo: true,
                procuracao_nos_autos: true,
                gratuidade: false,
            },
            arquivos: vec![arquivo(1, Papel::Peticao), arquivo(2, Papel::Anexo)],
            conferido: None,
            situacao: Situacao::Conferido,
            recibo: None,
            historico: vec![],
        };
        p.conferido = Some(Conferido {
            quem: "pessoa".into(),
            quando: "2026-12-25".into(),
            selo: p.selo(),
            motivo: None,
        });
        p
    }

    #[test]
    fn qualquer_mudanca_derruba_a_conferencia() {
        assert!(conferido().conferencia_vale());
        let mudancas: [fn(&mut Protocolo); 6] = [
            |p| p.arquivos[1].sha256 = "cc".into(),
            |p| p.arquivos[1].partes[0].sha256 = "cc".into(),
            |p| p.arquivos.swap(0, 1),
            |p| p.arquivos[0].descricao.push('x'),
            |p| p.dados.grau = 2,
            |p| {
                p.arquivos.pop();
            },
        ];
        for muda in mudancas {
            let mut p = conferido();
            muda(&mut p);
            assert!(!p.conferencia_vale());
        }
    }

    #[test]
    fn historico_e_situacao_nao_mexem_no_selo() {
        let mut p = conferido();
        p.situacao = Situacao::NaoConfirmado;
        p.historico.push(Evento {
            quando: "agora".into(),
            quem: "pessoa".into(),
            o_que: "enviou".into(),
        });
        assert!(p.conferencia_vale());
    }
}
