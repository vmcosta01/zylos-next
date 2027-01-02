//! Personagem 3D feito por código (F112): da ficha ao `.glb` com corpo, roupa, esqueleto e
//! movimentos, sem abrir programa nenhum. Metros, Y para cima, o personagem olha para +Z e a
//! esquerda dele é +X. O chão é y = 0.
//!
//! Caminho: [`Ficha`] → [`corpo::montar`] (ossos e formas) → [`malha::gerar`] (superfície, cor e
//! pesos) → [`movimento::todos`] → [`confere::conferir`] → [`glb::escrever`].

pub mod compara;
pub mod confere;
pub mod conta;
pub mod corpo;
pub mod foto;
pub mod glb;
pub mod malha;
pub mod movimento;

use conta::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Cor em sRGB, de 0 a 1.
pub type Cor = [f32; 3];

/// Cor de uma camada, lisa ou com listras deitadas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tinta {
    pub cor: Cor,
    pub listras: Option<Cor>,
}

impl Tinta {
    /// Listras em cada altura do corpo.
    pub const LISTRAS: f32 = 22.0;

    /// A cor na altura dada, em fração da altura do corpo parado.
    pub fn em(self, altura: f32) -> Cor {
        match self.listras {
            Some(outra) if (altura * Self::LISTRAS).rem_euclid(1.0) >= 0.5 => outra,
            _ => self.cor,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Especie {
    Pessoa,
    /// Bicho de quatro patas.
    Quadrupede,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cabelo {
    Careca,
    Curto,
    Medio,
    Longo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParteDeCima {
    Nenhuma,
    Camiseta,
    MangaLonga,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParteDeBaixo {
    Nenhuma,
    Calca,
    Bermuda,
    Saia,
}

/// O que o bot escolhe. Todo campo tem valor padrão.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ficha {
    pub especie: Especie,
    /// Altura em metros, do chão ao alto da cabeça.
    pub altura: f32,
    /// Quantas cabeças cabem na altura: 7,5 é adulto realista, 4 é desenho animado.
    pub cabecas: f32,
    /// 0 é magro, 0,5 é médio, 1 é largo.
    pub largura: f32,
    pub pele: Cor,
    pub olhos: Cor,
    pub cabelo: Cabelo,
    pub cor_cabelo: Cor,
    pub cima: ParteDeCima,
    pub cor_cima: Cor,
    /// Segunda cor da peça de cima, em listras. Sem ela, a peça é lisa.
    pub listras_cima: Option<Cor>,
    pub baixo: ParteDeBaixo,
    pub cor_baixo: Cor,
    pub listras_baixo: Option<Cor>,
    pub cor_sapato: Cor,
}

impl Default for Ficha {
    fn default() -> Self {
        Self {
            especie: Especie::Pessoa,
            altura: 1.7,
            cabecas: 6.0,
            largura: 0.5,
            pele: [0.85, 0.64, 0.52],
            olhos: [0.12, 0.08, 0.06],
            cabelo: Cabelo::Curto,
            cor_cabelo: [0.18, 0.1, 0.07],
            cima: ParteDeCima::Camiseta,
            cor_cima: [0.2, 0.5, 0.75],
            listras_cima: None,
            baixo: ParteDeBaixo::Calca,
            cor_baixo: [0.24, 0.25, 0.34],
            listras_baixo: None,
            cor_sapato: [0.35, 0.17, 0.1],
        }
    }
}

/// Um osso na pose de descanso. O pai vem sempre antes do filho na lista; só o primeiro não tem.
#[derive(Clone, Debug, PartialEq)]
pub struct Osso {
    pub nome: &'static str,
    pub pai: Option<usize>,
    pub inicio: Vec3,
    pub fim: Vec3,
}

/// Camada da superfície. Cada uma vira uma malha com cor própria, e as de fora cobrem as de dentro.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Camada {
    Pele,
    Baixo,
    Cima,
    Sapato,
    Cabelo,
    Olho,
}

/// Cone de pontas redondas entre `a` (raio `ra`) e `b` (raio `rb`), achatado em cada eixo por
/// `escala` em torno de `a`. É a única forma que existe: corpo, dedo, manga e cabelo saem dela.
#[derive(Clone, Debug, PartialEq)]
pub struct Forma {
    pub camada: Camada,
    /// Osso que move a forma.
    pub osso: usize,
    pub a: Vec3,
    pub b: Vec3,
    pub ra: f32,
    pub rb: f32,
    pub escala: Vec3,
    /// Raio da fusão com as vizinhas da mesma camada. Zero encosta sem fundir.
    pub fusao: f32,
    /// Verdadeiro: tira em vez de somar.
    pub corta: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Corpo {
    pub ossos: Vec<Osso>,
    pub formas: Vec<Forma>,
    pub cores: Vec<(Camada, Tinta)>,
    pub altura: f32,
}

/// Malha de uma camada, presa a até quatro ossos por ponto. Os pesos somam 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Malha {
    pub camada: Camada,
    pub cor: Tinta,
    pub pontos: Vec<Vec3>,
    pub normais: Vec<Vec3>,
    pub ossos: Vec<[u16; 4]>,
    pub pesos: Vec<[f32; 4]>,
    pub triangulos: Vec<[u32; 3]>,
}

/// Giro de cada osso em relação ao descanso (nos eixos do mundo, em torno do início do osso e
/// depois do giro do pai) e deslocamento do osso raiz.
#[derive(Clone, Debug, PartialEq)]
pub struct Quadro {
    pub tempo: f32,
    pub giros: Vec<Quat>,
    pub raiz: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Movimento {
    pub nome: &'static str,
    /// Em laço, o último quadro repete o primeiro.
    pub laco: bool,
    pub quadros: Vec<Quadro>,
}

/// O personagem inteiro, pronto para conferir e gravar.
#[derive(Clone, Debug, PartialEq)]
pub struct Personagem {
    pub corpo: Corpo,
    pub malhas: Vec<Malha>,
    pub movimentos: Vec<Movimento>,
}

impl Personagem {
    /// Monta tudo a partir da ficha. Recusa medida fora do que o corpo aguenta.
    pub fn criar(ficha: &Ficha) -> Result<Self, String> {
        let corpo = corpo::montar(ficha)?;
        let malhas = malha::gerar(&corpo);
        let movimentos = movimento::todos(ficha.especie, &corpo);
        Ok(Self {
            corpo,
            malhas,
            movimentos,
        })
    }
}
