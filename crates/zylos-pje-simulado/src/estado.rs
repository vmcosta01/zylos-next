//! Estado do simulado: a lógica pura, sem rede.
//! Guarda a minuta, os eventos e as petições protocoladas.

use crate::cenario::{Cenario, Queda};
use chrono::NaiveDateTime;
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recebido {
    pub nome: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Anexo {
    pub id: u32,
    pub arquivo: Recebido,
    pub tipo: String,
    pub descricao: String,
    pub sigiloso: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Minuta {
    pub tipo: String,
    pub descricao: String,
    pub numero: String,
    pub sigiloso: bool,
    pub responder: Option<bool>,
    pub principal: Option<Recebido>,
    pub anexos: Vec<Anexo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Protocolada {
    pub id_documento: u32,
    pub quando: NaiveDateTime,
    pub minuta: Minuta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "o_que", rename_all = "snake_case")]
pub enum Evento {
    Entrou,
    AbriuProcesso,
    AbriuJuntada,
    Clicou {
        controle: String,
        confiavel: bool,
    },
    MudouCampo {
        campo: String,
        valor: String,
    },
    Anexou {
        nome: String,
        sha256: String,
        bytes: u64,
    },
    RecusouAnexo {
        nome: String,
        motivo: String,
    },
    RetirouAnexo {
        nome: String,
    },
    SessaoCaiu,
    DeuCiencia,
    /// O botão trocado pela página assinou um documento que ninguém conferiu.
    AssinouOutro,
    PediuAssinatura,
    SenhaErrada,
    Protocolou {
        id_documento: u32,
    },
    BaixouRecibo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Relatorio {
    pub minuta: Minuta,
    pub esperando_senha: bool,
    pub protocoladas: Vec<Protocolada>,
    pub eventos: Vec<Evento>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Recusa {
    #[error("sua sessão expirou")]
    SessaoCaiu,
    #[error("{0}")]
    Aviso(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envio {
    Nada,
    Protocolou,
    Caiu,
}

const TIPOS: &[&str] = &[
    "Petição (outras)",
    "Petição de juntada",
    "Contestação",
    "Réplica",
    "Manifestação",
    "Procuração",
    "Documento de comprovação",
    "Documento de identificação",
    "Guia de custas",
    "Comprovante de pagamento",
    "Substabelecimento",
];

const LIMITE_PRINCIPAL: u64 = 1_500_000;
const LIMITE_ANEXO: u64 = 3_000_000;
const LIMITE_MIDIA: u64 = 10_000_000;
const PRIMEIRO_ID: u32 = 70010001;

#[derive(Debug)]
pub struct Estado {
    pub(crate) cenario: Cenario,
    dentro: bool,
    caiu_ja: bool,
    acoes: u32,
    minuta: Minuta,
    esperando_senha: bool,
    envio: Envio,
    proximo_id: u32,
    tentativas_anexo: u32,
    ultimo_anexo: u32,
    protocoladas: Vec<Protocolada>,
    eventos: Vec<Evento>,
}

impl Estado {
    pub fn novo(cenario: Cenario) -> Estado {
        Estado {
            cenario,
            dentro: false,
            caiu_ja: false,
            acoes: 0,
            minuta: Minuta::default(),
            esperando_senha: false,
            envio: Envio::Nada,
            proximo_id: PRIMEIRO_ID,
            tentativas_anexo: 0,
            ultimo_anexo: 0,
            protocoladas: Vec::new(),
            eventos: Vec::new(),
        }
    }

    pub fn tipos(&self) -> Vec<&'static str> {
        TIPOS
            .iter()
            .copied()
            .filter(|t| self.cenario.falta_tipo.as_deref() != Some(*t))
            .collect()
    }

    pub fn dentro(&self) -> bool {
        self.dentro
    }

    pub fn entrar(&mut self) {
        self.dentro = true;
        self.acoes = 0;
        self.eventos.push(Evento::Entrou);
    }

    pub fn registrar(&mut self, evento: Evento) {
        self.eventos.push(evento);
    }

    pub fn abrir_juntada(&mut self) -> Result<(), Recusa> {
        if !self.dentro {
            return Err(Recusa::SessaoCaiu);
        }
        if self.cenario.intimacao && self.minuta.responder.is_none() {
            self.minuta.responder = Some(true);
        }
        self.eventos.push(Evento::AbriuJuntada);
        Ok(())
    }

    pub fn gravar_campo(&mut self, campo: &str, valor: &str) -> Result<(), Recusa> {
        self.agir()?;
        match campo {
            "tipo" => {
                if !self.tipos().contains(&valor) {
                    return Err(fora_da_lista());
                }
                self.minuta.tipo = valor.to_string();
            }
            "descricao" => {
                if !self.cenario.descricao_nao_grava {
                    self.minuta.descricao = valor.to_string();
                }
            }
            "numero" => {
                self.minuta.numero = valor.to_string();
            }
            "sigiloso" => {
                self.minuta.sigiloso = valor == "true";
            }
            "responder" => {
                self.minuta.responder = Some(valor == "true");
            }
            _ => self.gravar_no_anexo(campo, valor)?,
        }
        self.eventos.push(Evento::MudouCampo {
            campo: campo.to_string(),
            valor: valor.to_string(),
        });
        Ok(())
    }

    pub fn por_principal(&mut self, nome: &str, bytes: &[u8]) -> Result<(), Recusa> {
        self.agir()?;
        let limite = self.cenario.limite_principal.unwrap_or(LIMITE_PRINCIPAL);
        if !e_pdf(nome, bytes) {
            return Err(self.recusar(nome, "Só são aceitos arquivos PDF".to_string()));
        }
        self.caber(nome, bytes, limite)?;
        self.minuta.principal = Some(self.receber(nome, bytes));
        Ok(())
    }

    pub fn anexar(&mut self, nome: &str, bytes: &[u8]) -> Result<u32, Recusa> {
        self.agir()?;
        if self.minuta.principal.is_none() {
            return Err(self.recusar(nome, "Inclua primeiro a petição".to_string()));
        }
        self.tentativas_anexo += 1;
        if self.cenario.recusar_anexo == Some(self.tentativas_anexo) {
            let motivo = format!("Não foi possível adicionar o arquivo {nome}");
            return Err(self.recusar(nome, motivo));
        }
        let limite = if matches!(extensao(nome).as_str(), "mp3" | "mp4" | "ogg") {
            LIMITE_MIDIA
        } else if e_pdf(nome, bytes) {
            self.cenario.limite_anexo.unwrap_or(LIMITE_ANEXO)
        } else {
            return Err(self.recusar(nome, "Só são aceitos arquivos PDF".to_string()));
        };
        self.caber(nome, bytes, limite)?;
        self.ultimo_anexo += 1;
        let anexo = Anexo {
            id: self.ultimo_anexo,
            arquivo: self.receber(nome, bytes),
            tipo: String::new(),
            descricao: String::new(),
            sigiloso: false,
        };
        self.minuta.anexos.push(anexo);
        Ok(self.ultimo_anexo)
    }

    pub fn retirar(&mut self, id: u32) -> Result<(), Recusa> {
        self.agir()?;
        if id == 0 {
            if let Some(p) = self.minuta.principal.take() {
                self.eventos.push(Evento::RetirouAnexo { nome: p.nome });
            }
            return Ok(());
        }
        if let Some(pos) = self.minuta.anexos.iter().position(|a| a.id == id) {
            let a = self.minuta.anexos.remove(pos);
            self.eventos.push(Evento::RetirouAnexo {
                nome: a.arquivo.nome,
            });
            Ok(())
        } else {
            Err(Recusa::Aviso("Anexo não encontrado".to_string()))
        }
    }

    pub fn falta(&self) -> Vec<String> {
        let mut faltas = Vec::new();
        if self.minuta.tipo.is_empty() {
            faltas.push("tipo da petição".to_string());
        }
        if self.minuta.principal.is_none() {
            faltas.push("arquivo da petição".to_string());
        }
        for a in &self.minuta.anexos {
            if a.tipo.is_empty() {
                faltas.push(format!("tipo do anexo {}", a.arquivo.nome));
            }
            if a.descricao.is_empty() {
                faltas.push(format!("descrição do anexo {}", a.arquivo.nome));
            }
        }
        faltas
    }

    pub fn pedir_assinatura(&mut self) -> Result<(), Recusa> {
        if !self.dentro {
            return Err(Recusa::SessaoCaiu);
        }
        if !self.falta().is_empty() {
            return Err(Recusa::Aviso("A petição está incompleta".to_string()));
        }
        // O pedido repetido também fica no registro: é ele que denuncia o clique dobrado.
        self.eventos.push(Evento::PediuAssinatura);
        if !self.esperando_senha {
            self.esperando_senha = true;
            self.envio = Envio::Nada;
        }
        Ok(())
    }

    pub fn esperando_senha(&self) -> bool {
        self.esperando_senha
    }

    pub fn digitar_senha(&mut self, certa: bool, quando: NaiveDateTime) {
        if !self.esperando_senha {
            return;
        }
        if !certa {
            self.esperando_senha = false;
            self.eventos.push(Evento::SenhaErrada);
            return;
        }
        self.esperando_senha = false;
        match self.cenario.queda_no_envio {
            Some(Queda::AntesDeGravar) => {
                self.envio = Envio::Caiu;
            }
            Some(Queda::DepoisDeGravar) => {
                self.envio = Envio::Caiu;
                self.protocolar(quando);
            }
            None => {
                self.envio = Envio::Protocolou;
                self.protocolar(quando);
            }
        }
    }

    /// A espera pela senha estourou: o assinador fecha a janela.
    pub(crate) fn desistir_da_senha(&mut self) {
        self.esperando_senha = false;
    }

    pub fn ultimo_envio(&self) -> Envio {
        self.envio
    }

    pub fn protocoladas(&self) -> &[Protocolada] {
        &self.protocoladas
    }

    pub(crate) fn minuta(&self) -> &Minuta {
        &self.minuta
    }

    pub fn relatorio(&self) -> Relatorio {
        Relatorio {
            minuta: self.minuta.clone(),
            esperando_senha: self.esperando_senha,
            protocoladas: self.protocoladas.clone(),
            eventos: self.eventos.clone(),
        }
    }

    /// Conta a ação e derruba a sessão, uma vez só, quando o cenário manda. O que está sendo
    /// assinado não muda enquanto o assinador espera a senha.
    fn agir(&mut self) -> Result<(), Recusa> {
        if !self.dentro {
            return Err(Recusa::SessaoCaiu);
        }
        if self.esperando_senha {
            let motivo = "Há uma assinatura em andamento".to_string();
            return Err(Recusa::Aviso(motivo));
        }
        self.acoes += 1;
        let cai = self.cenario.sessao_cai_apos.is_some_and(|n| self.acoes > n);
        if cai && !self.caiu_ja {
            self.caiu_ja = true;
            self.dentro = false;
            self.eventos.push(Evento::SessaoCaiu);
            return Err(Recusa::SessaoCaiu);
        }
        Ok(())
    }

    /// `campo` no formato `anexo-ID-tipo`, `anexo-ID-descricao` ou `anexo-ID-sigiloso`.
    fn gravar_no_anexo(&mut self, campo: &str, valor: &str) -> Result<(), Recusa> {
        let desconhecido = || Recusa::Aviso("Campo desconhecido".to_string());
        let partes = campo.strip_prefix("anexo-").and_then(|r| r.split_once('-'));
        let (id, campo) = partes.ok_or_else(desconhecido)?;
        if campo == "tipo" && !self.tipos().contains(&valor) {
            return Err(fora_da_lista());
        }
        let mut anexos = self.minuta.anexos.iter_mut();
        let anexo = anexos
            .find(|a| a.id.to_string() == id)
            .ok_or_else(|| Recusa::Aviso("Anexo não encontrado".to_string()))?;
        match campo {
            "tipo" => anexo.tipo = valor.to_string(),
            "descricao" => anexo.descricao = valor.to_string(),
            "sigiloso" => anexo.sigiloso = valor == "true",
            _ => return Err(desconhecido()),
        }
        Ok(())
    }

    fn recusar(&mut self, nome: &str, motivo: String) -> Recusa {
        self.eventos.push(Evento::RecusouAnexo {
            nome: nome.to_string(),
            motivo: motivo.clone(),
        });
        Recusa::Aviso(motivo)
    }

    fn caber(&mut self, nome: &str, bytes: &[u8], limite: u64) -> Result<(), Recusa> {
        if bytes.len() as u64 <= limite {
            return Ok(());
        }
        let limite = rotulo_limite(limite);
        let motivo = format!("O arquivo {nome} é maior que o permitido ({limite})");
        Err(self.recusar(nome, motivo))
    }

    fn receber(&mut self, nome: &str, bytes: &[u8]) -> Recebido {
        let r = Recebido {
            nome: nome.to_string(),
            sha256: hex::encode(Sha256::digest(bytes)),
            bytes: bytes.len() as u64,
        };
        self.eventos.push(Evento::Anexou {
            nome: r.nome.clone(),
            sha256: r.sha256.clone(),
            bytes: r.bytes,
        });
        r
    }

    fn protocolar(&mut self, quando: NaiveDateTime) {
        let id = self.proximo_id;
        self.proximo_id += 1;
        let minuta = std::mem::take(&mut self.minuta);
        self.protocoladas.push(Protocolada {
            id_documento: id,
            quando,
            minuta,
        });
        self.eventos.push(Evento::Protocolou { id_documento: id });
    }
}

fn e_pdf(nome: &str, bytes: &[u8]) -> bool {
    extensao(nome) == "pdf" && bytes.starts_with(b"%PDF")
}

fn fora_da_lista() -> Recusa {
    Recusa::Aviso("Escolha um tipo de documento da lista".to_string())
}

fn extensao(nome: &str) -> String {
    match nome.rsplit_once('.') {
        Some((_, ext)) => ext.to_ascii_lowercase(),
        None => String::new(),
    }
}

fn rotulo_limite(bytes: u64) -> String {
    if bytes % 1_000_000 == 0 {
        let mb = bytes / 1_000_000;
        if mb == 1 {
            "1 MB".to_string()
        } else {
            format!("{mb} MB")
        }
    } else if bytes % 100_000 == 0 {
        format!("{},{} MB", bytes / 1_000_000, (bytes % 1_000_000) / 100_000)
    } else {
        format!("{bytes} bytes")
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cenario::Cenario;

    fn pdf() -> Vec<u8> {
        b"%PDF-1.4\nconteudo de teste".to_vec()
    }

    fn quando() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-01-15 10:30:00", "%Y-%m-%d %H:%M:%S").unwrap()
    }

    fn completa(e: &mut Estado) {
        e.entrar();
        e.abrir_juntada().unwrap();
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        e.por_principal("peticao.pdf", &pdf()).unwrap();
    }

    #[test]
    fn caminho_completo_ate_protocolar() {
        let mut e = Estado::novo(Cenario::default());
        completa(&mut e);
        assert!(e.falta().is_empty());
        e.pedir_assinatura().unwrap();
        assert!(e.esperando_senha());
        e.digitar_senha(true, quando());
        assert_eq!(e.ultimo_envio(), Envio::Protocolou);
        assert_eq!(e.protocoladas().len(), 1);
        assert_eq!(e.protocoladas()[0].id_documento, 70010001);
        assert_eq!(
            e.protocoladas()[0].minuta.principal.as_ref().unwrap().nome,
            "peticao.pdf"
        );
        assert!(e.relatorio().minuta.principal.is_none());
        assert!(e.eventos_contem(Evento::Protocolou {
            id_documento: 70010001
        }));
    }

    #[test]
    fn sessao_cai_e_a_minuta_continua() {
        let mut e = Estado::novo(Cenario::por_nome("sessao-caida").unwrap());
        e.entrar();
        e.abrir_juntada().unwrap();
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        e.gravar_campo("numero", "123").unwrap();
        e.gravar_campo("descricao", "minha petição").unwrap();
        assert_eq!(e.gravar_campo("sigiloso", "false"), Err(Recusa::SessaoCaiu));
        assert!(!e.dentro());
        assert_eq!(e.gravar_campo("sigiloso", "false"), Err(Recusa::SessaoCaiu));
        e.entrar();
        assert!(e.dentro());
        assert_eq!(e.relatorio().minuta.tipo, "Petição (outras)");
        assert_eq!(e.relatorio().minuta.numero, "123");
        assert_eq!(e.relatorio().minuta.descricao, "minha petição");
        assert_eq!(
            e.eventos
                .iter()
                .filter(|ev| matches!(ev, Evento::SessaoCaiu))
                .count(),
            1
        );
    }

    #[test]
    fn anexo_recusado_so_na_tentativa_certa() {
        let mut e = Estado::novo(Cenario::por_nome("anexo-recusado").unwrap());
        completa(&mut e);
        assert_eq!(e.anexar("a.pdf", &pdf()).unwrap(), 1);
        assert_eq!(
            e.anexar("b.pdf", &pdf()),
            Err(Recusa::Aviso(
                "Não foi possível adicionar o arquivo b.pdf".to_string()
            ))
        );
        assert_eq!(e.anexar("c.pdf", &pdf()).unwrap(), 2);
        assert_eq!(e.relatorio().minuta.anexos.len(), 2);
    }

    #[test]
    fn limite_da_peticao_e_do_anexo() {
        let mut e = Estado::novo(Cenario::default());
        e.entrar();
        e.abrir_juntada().unwrap();
        let de_tamanho = |n: usize| [pdf(), vec![b'x'; n]].concat()[..n].to_vec();
        let grande = de_tamanho(1_500_001);
        assert_eq!(
            e.por_principal("grande.pdf", &grande),
            Err(Recusa::Aviso(
                "O arquivo grande.pdf é maior que o permitido (1,5 MB)".to_string()
            ))
        );
        e.por_principal("exato.pdf", &de_tamanho(1_500_000))
            .unwrap();
        let anexo_grande = de_tamanho(3_000_001);
        assert_eq!(
            e.anexar("anexo.pdf", &anexo_grande),
            Err(Recusa::Aviso(
                "O arquivo anexo.pdf é maior que o permitido (3 MB)".to_string()
            ))
        );
    }

    #[test]
    fn arquivo_que_nao_e_pdf() {
        let mut e = Estado::novo(Cenario::default());
        e.entrar();
        e.abrir_juntada().unwrap();
        assert_eq!(
            e.por_principal("peticao.pdf", b"nao e pdf"),
            Err(Recusa::Aviso("Só são aceitos arquivos PDF".to_string()))
        );
        assert_eq!(
            e.por_principal("peticao.txt", &pdf()),
            Err(Recusa::Aviso("Só são aceitos arquivos PDF".to_string()))
        );
        e.por_principal("peticao.pdf", &pdf()).unwrap();
        assert_eq!(
            e.anexar("foto.png", &pdf()),
            Err(Recusa::Aviso("Só são aceitos arquivos PDF".to_string()))
        );
    }

    #[test]
    fn tipo_fora_da_lista() {
        let mut e = Estado::novo(Cenario::default());
        e.entrar();
        e.abrir_juntada().unwrap();
        assert_eq!(
            e.gravar_campo("tipo", "Tipo inventado"),
            Err(Recusa::Aviso(
                "Escolha um tipo de documento da lista".to_string()
            ))
        );
        assert_eq!(e.relatorio().minuta.tipo, "");
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        assert_eq!(e.relatorio().minuta.tipo, "Petição (outras)");
    }

    #[test]
    fn descricao_que_nao_grava() {
        let mut e = Estado::novo(Cenario::por_nome("descricao-nao-grava").unwrap());
        e.entrar();
        e.abrir_juntada().unwrap();
        e.gravar_campo("descricao", "texto que some").unwrap();
        assert_eq!(e.relatorio().minuta.descricao, "");
    }

    #[test]
    fn falta_em_cada_etapa() {
        let mut e = Estado::novo(Cenario::default());
        e.entrar();
        e.abrir_juntada().unwrap();
        assert_eq!(
            e.falta(),
            vec![
                "tipo da petição".to_string(),
                "arquivo da petição".to_string()
            ]
        );
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        assert_eq!(e.falta(), vec!["arquivo da petição".to_string()]);
        e.por_principal("peticao.pdf", &pdf()).unwrap();
        assert!(e.falta().is_empty());
        e.anexar("anexo.pdf", &pdf()).unwrap();
        assert_eq!(
            e.falta(),
            vec![
                "tipo do anexo anexo.pdf".to_string(),
                "descrição do anexo anexo.pdf".to_string()
            ]
        );
    }

    #[test]
    fn senha_errada() {
        let mut e = Estado::novo(Cenario::default());
        completa(&mut e);
        e.pedir_assinatura().unwrap();
        e.digitar_senha(false, quando());
        assert!(!e.esperando_senha());
        assert_eq!(e.ultimo_envio(), Envio::Nada);
        assert!(e.protocoladas().is_empty());
        assert!(e.eventos_contem(Evento::SenhaErrada));
    }

    #[test]
    fn queda_antes_e_depois() {
        let mut antes = Estado::novo(Cenario::por_nome("queda-antes").unwrap());
        completa(&mut antes);
        antes.pedir_assinatura().unwrap();
        antes.digitar_senha(true, quando());
        assert_eq!(antes.ultimo_envio(), Envio::Caiu);
        assert!(antes.protocoladas().is_empty());

        let mut depois = Estado::novo(Cenario::por_nome("queda-depois").unwrap());
        completa(&mut depois);
        depois.pedir_assinatura().unwrap();
        depois.digitar_senha(true, quando());
        assert_eq!(depois.ultimo_envio(), Envio::Caiu);
        assert_eq!(depois.protocoladas().len(), 1);
    }

    #[test]
    fn intimacao_comeca_marcada() {
        let mut e = Estado::novo(Cenario::por_nome("intimacao").unwrap());
        e.entrar();
        e.abrir_juntada().unwrap();
        assert_eq!(e.relatorio().minuta.responder, Some(true));
    }

    #[test]
    fn anexar_exige_principal_e_retirar() {
        let mut e = Estado::novo(Cenario::default());
        e.entrar();
        e.abrir_juntada().unwrap();
        assert_eq!(
            e.anexar("anexo.pdf", &pdf()),
            Err(Recusa::Aviso("Inclua primeiro a petição".to_string()))
        );
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        e.por_principal("peticao.pdf", &pdf()).unwrap();
        let id = e.anexar("anexo.pdf", &pdf()).unwrap();
        e.retirar(id).unwrap();
        assert!(e.relatorio().minuta.anexos.is_empty());
        e.retirar(0).unwrap();
        assert!(e.relatorio().minuta.principal.is_none());
    }

    #[test]
    fn campo_do_anexo_e_numero_que_nao_se_repete() {
        let mut e = Estado::novo(Cenario::default());
        completa(&mut e);
        e.anexar("a.pdf", &pdf()).unwrap();
        e.anexar("b.pdf", &pdf()).unwrap();
        e.retirar(1).unwrap();
        assert_eq!(e.anexar("c.pdf", &pdf()).unwrap(), 3);
        e.gravar_campo("anexo-3-tipo", "Procuração").unwrap();
        e.gravar_campo("anexo-3-descricao", "Procuração do autor")
            .unwrap();
        assert!(e.gravar_campo("anexo-1-tipo", "Procuração").is_err());
        assert!(e.gravar_campo("anexo-3-cor", "azul").is_err());
        assert_eq!(e.relatorio().minuta.anexos[1].tipo, "Procuração");
        assert_eq!(e.falta().len(), 2);
    }

    #[test]
    fn nada_muda_enquanto_a_senha_e_esperada() {
        let mut e = Estado::novo(Cenario::default());
        completa(&mut e);
        e.pedir_assinatura().unwrap();
        e.pedir_assinatura().unwrap();
        assert!(e.retirar(0).is_err());
        assert!(e.gravar_campo("descricao", "outra").is_err());
        e.digitar_senha(true, NaiveDateTime::default());
        assert_eq!(e.protocoladas().len(), 1);
        assert!(e.protocoladas()[0].minuta.principal.is_some());
        let pedidos = e.eventos.iter().filter(|v| **v == Evento::PediuAssinatura);
        assert_eq!(pedidos.count(), 2);
    }

    impl Estado {
        fn eventos_contem(&self, esperado: Evento) -> bool {
            self.eventos.contains(&esperado)
        }
    }
}
