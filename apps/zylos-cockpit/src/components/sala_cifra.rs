//! F49.18: sala cifrada ponta a ponta no navegador. Cada pessoa tem um `Cifra`:
//! o grupo de chaves (MLS) anda pelas mensagens `mls` que o servidor só repassa,
//! e cada quadro de áudio e vídeo sai cifrado (SFrame). Sem chave, o quadro é
//! descartado: nunca sai em claro.

use std::collections::HashMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use zylos_sala_cripto::grupo::Membro;
use zylos_sala_cripto::sframe::{Cifrador, Decifrador};

const PACOTE: u8 = 1;
const COMMIT: u8 = 2;
const WELCOME: u8 = 3;

/// Mensagem a mandar pelo servidor: (para: `None` = todos os outros, dados em base64).
pub type Envio = (Option<String>, String);

fn embrulhar(tipo: u8, bytes: &[u8]) -> String {
    let mut dados = Vec::with_capacity(bytes.len() + 1);
    dados.push(tipo);
    dados.extend_from_slice(bytes);
    STANDARD.encode(dados)
}

fn desembrulhar(dados: &str) -> Option<(u8, Vec<u8>)> {
    let bytes = STANDARD.decode(dados).ok()?;
    let (tipo, resto) = bytes.split_first()?;
    Some((*tipo, resto.to_vec()))
}

/// Bytes do começo do quadro que ficam em claro (o servidor precisa deles para
/// achar quadros-chave): vídeo chave 10, vídeo delta 3, áudio 1.
pub fn em_claro(video: bool, chave: bool) -> usize {
    match (video, chave) {
        (true, true) => 10,
        (true, false) => 3,
        (false, _) => 1,
    }
}

pub struct Cifra {
    membro: Membro,
    dono: bool,
    id_dono: String,
    cifrador: Option<Cifrador>,
    decifrador: Decifrador,
    indice_de: HashMap<String, u32>,
}

impl Cifra {
    pub fn nova(nome: &str) -> Option<Cifra> {
        Some(Cifra {
            membro: Membro::novo(nome).ok()?,
            dono: false,
            id_dono: String::new(),
            cifrador: None,
            decifrador: Decifrador::default(),
            indice_de: HashMap::new(),
        })
    }

    /// Ao ser aprovado na sala cifrada: o dono cria o grupo (id = sala); os outros
    /// mandam o pacote de chaves ao dono.
    pub fn aprovado(&mut self, sala: &str, sou_dono: bool, id_dono: &str) -> Vec<Envio> {
        self.dono = sou_dono;
        self.id_dono = id_dono.to_string();
        if sou_dono {
            if self.membro.criar_grupo(sala.as_bytes()).is_ok() {
                self.atualizar();
            }
            return Vec::new();
        }
        match self.membro.pacote_de_chaves() {
            Ok(pacote) => vec![(Some(id_dono.to_string()), embrulhar(PACOTE, &pacote))],
            Err(_) => Vec::new(),
        }
    }

    /// Mensagem do grupo vinda de `de`. Só o dono adiciona; welcome só vale do dono.
    pub fn mensagem(&mut self, de: &str, dados: &str) -> Vec<Envio> {
        let Some((tipo, bytes)) = desembrulhar(dados) else {
            return Vec::new();
        };
        match tipo {
            PACOTE if self.dono => {
                let antes = self.membro.indices();
                let Ok((commit, welcome)) = self.membro.adicionar(&bytes) else {
                    return Vec::new();
                };
                if let Some(i) = self.membro.indices().into_iter().find(|i| !antes.contains(i)) {
                    self.indice_de.insert(de.to_string(), i);
                }
                self.atualizar();
                vec![
                    (Some(de.to_string()), embrulhar(WELCOME, &welcome)),
                    (None, embrulhar(COMMIT, &commit)),
                ]
            }
            COMMIT => {
                if self.membro.processar(&bytes).is_ok() {
                    self.atualizar();
                }
                Vec::new()
            }
            WELCOME if de == self.id_dono && self.membro.epoca().is_none() => {
                if self.membro.entrar(&bytes).is_ok() {
                    self.atualizar();
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Dono: quem saiu é tirado do grupo (todos ganham chave nova).
    pub fn saiu(&mut self, id: &str) -> Vec<Envio> {
        if !self.dono {
            return Vec::new();
        }
        let Some(indice) = self.indice_de.remove(id) else {
            return Vec::new();
        };
        let Ok(commit) = self.membro.remover(indice) else {
            return Vec::new();
        };
        self.atualizar();
        vec![(None, embrulhar(COMMIT, &commit))]
    }

    /// Chaves da época: cifrador com o meu índice; decifrador com todos os índices.
    /// As chaves das épocas anteriores ficam (o `kid` leva a época), para os quadros
    /// que ainda estavam a caminho na troca.
    fn atualizar(&mut self) {
        self.cifrador = self.membro.meu_indice().and_then(|i| {
            let kid = self.membro.kid(i)?;
            Some(Cifrador::novo(&self.membro.chave_base(i).ok()?, kid))
        });
        for i in self.membro.indices() {
            if let (Some(kid), Ok(chave)) = (self.membro.kid(i), self.membro.chave_base(i)) {
                self.decifrador.incluir(&chave, kid);
            }
        }
    }

    /// `None` = descartar o quadro (ainda sem chave: nunca manda em claro).
    pub fn cifrar(&mut self, video: bool, chave: bool, quadro: &[u8]) -> Option<Vec<u8>> {
        let (claro, resto) = quadro.split_at(em_claro(video, chave).min(quadro.len()));
        let sframe = self.cifrador.as_mut()?.cifrar(claro, resto).ok()?;
        let mut saida = claro.to_vec();
        saida.extend_from_slice(&sframe);
        Some(saida)
    }

    pub fn decifrar(&mut self, video: bool, chave: bool, quadro: &[u8]) -> Option<Vec<u8>> {
        let (claro, resto) = quadro.split_at(em_claro(video, chave).min(quadro.len()));
        let aberto = self.decifrador.decifrar(claro, resto).ok()?;
        let mut saida = claro.to_vec();
        saida.extend_from_slice(&aberto);
        Some(saida)
    }

    /// Código que todos devem ver igual (comparar em voz alta).
    pub fn codigo(&self) -> Option<String> {
        self.membro.codigo_de_seguranca()
    }
}
