use crate::quadro::Quadro;
use std::collections::VecDeque;

const TAMANHO_MAXIMO: u32 = 16 * 1024 * 1024;

pub fn vazia() -> Vec<u8> {
    let mut v = Vec::with_capacity(5);
    v.extend_from_slice(&1u32.to_le_bytes());
    v.push(0);
    v
}

pub fn quadro(numero: u32, q: &Quadro) -> Vec<u8> {
    let mut corpo = Vec::new();
    corpo.extend_from_slice(&numero.to_le_bytes());
    corpo.extend_from_slice(&q.largura.to_le_bytes());
    corpo.extend_from_slice(&q.altura.to_le_bytes());
    corpo.extend_from_slice(&(q.pedacos.len() as u16).to_le_bytes());
    for p in &q.pedacos {
        corpo.extend_from_slice(&p.x.to_le_bytes());
        corpo.extend_from_slice(&p.y.to_le_bytes());
        corpo.extend_from_slice(&p.largura.to_le_bytes());
        corpo.extend_from_slice(&p.altura.to_le_bytes());
        corpo.extend_from_slice(&(p.jpeg.len() as u32).to_le_bytes());
        corpo.extend_from_slice(&p.jpeg);
    }
    let mut v = Vec::with_capacity(5 + corpo.len());
    v.extend_from_slice(&(corpo.len() as u32 + 1).to_le_bytes());
    v.push(1);
    v.extend_from_slice(&corpo);
    v
}

pub fn video(numero: u32, largura: u16, altura: u16, chave: bool, h264: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(14 + h264.len());
    v.extend_from_slice(&(h264.len() as u32 + 10).to_le_bytes());
    v.push(4);
    v.extend_from_slice(&numero.to_le_bytes());
    v.extend_from_slice(&largura.to_le_bytes());
    v.extend_from_slice(&altura.to_le_bytes());
    v.push(u8::from(chave));
    v.extend_from_slice(h264);
    v
}

pub fn cursor(x: u16, y: u16) -> Vec<u8> {
    let mut v = Vec::with_capacity(9);
    v.extend_from_slice(&5u32.to_le_bytes());
    v.push(2);
    v.extend_from_slice(&x.to_le_bytes());
    v.extend_from_slice(&y.to_le_bytes());
    v
}

pub fn estado(v: &serde_json::Value) -> Vec<u8> {
    let json = serde_json::to_string(v).unwrap_or_else(|_| "null".to_string());
    let mut v = Vec::with_capacity(5 + json.len());
    v.extend_from_slice(&((json.len() + 1) as u32).to_le_bytes());
    v.push(3);
    v.extend_from_slice(json.as_bytes());
    v
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mensagem {
    Vazia,
    Quadro {
        numero: u32,
        quadro: Quadro,
    },
    Cursor {
        x: u16,
        y: u16,
    },
    Estado(serde_json::Value),
    Video {
        numero: u32,
        largura: u16,
        altura: u16,
        chave: bool,
        h264: Vec<u8>,
    },
    Outra(u8),
}

#[derive(Default)]
pub struct Leitor {
    buffer: Vec<u8>,
    prontas: VecDeque<Mensagem>,
    erro: Option<&'static str>,
}

impl Leitor {
    pub fn juntar(&mut self, bytes: &[u8]) {
        if self.erro.is_some() {
            return;
        }
        self.buffer.extend_from_slice(bytes);
        self.extrair();
    }

    pub fn proxima(&mut self) -> Result<Option<Mensagem>, &'static str> {
        if let Some(e) = self.erro {
            return Err(e);
        }
        Ok(self.prontas.pop_front())
    }

    fn extrair(&mut self) {
        loop {
            if self.buffer.len() < 4 {
                return;
            }
            let tamanho = u32::from_le_bytes([
                self.buffer[0],
                self.buffer[1],
                self.buffer[2],
                self.buffer[3],
            ]) as usize;
            if tamanho == 0 {
                self.erro = Some("tamanho zero");
                return;
            }
            if tamanho > TAMANHO_MAXIMO as usize {
                self.erro = Some("mensagem maior que 16 MiB");
                return;
            }
            // Só consome quando o resto inteiro chegou; nunca reserva pelo tamanho.
            if self.buffer.len() < 4 + tamanho {
                return;
            }
            let tipo = self.buffer[4];
            let conteudo = self.buffer[5..4 + tamanho].to_vec();
            self.buffer.drain(..4 + tamanho);
            match self.decodificar(tipo, &conteudo) {
                Ok(m) => self.prontas.push_back(m),
                Err(e) => {
                    self.erro = Some(e);
                    return;
                }
            }
        }
    }

    fn decodificar(&self, tipo: u8, conteudo: &[u8]) -> Result<Mensagem, &'static str> {
        match tipo {
            0 => {
                if !conteudo.is_empty() {
                    return Err("conteúdo inesperado");
                }
                Ok(Mensagem::Vazia)
            }
            1 => {
                if conteudo.len() < 10 {
                    return Err("conteúdo curto");
                }
                let numero =
                    u32::from_le_bytes([conteudo[0], conteudo[1], conteudo[2], conteudo[3]]);
                let largura = u16::from_le_bytes([conteudo[4], conteudo[5]]);
                let altura = u16::from_le_bytes([conteudo[6], conteudo[7]]);
                let quantidade = u16::from_le_bytes([conteudo[8], conteudo[9]]) as usize;
                let mut pos = 10usize;
                let mut pedacos = Vec::new();
                for _ in 0..quantidade {
                    if conteudo.len() - pos < 12 {
                        return Err("conteúdo curto");
                    }
                    let x = u16::from_le_bytes([conteudo[pos], conteudo[pos + 1]]);
                    let y = u16::from_le_bytes([conteudo[pos + 2], conteudo[pos + 3]]);
                    let largura_p = u16::from_le_bytes([conteudo[pos + 4], conteudo[pos + 5]]);
                    let altura_p = u16::from_le_bytes([conteudo[pos + 6], conteudo[pos + 7]]);
                    let tamanho = u32::from_le_bytes([
                        conteudo[pos + 8],
                        conteudo[pos + 9],
                        conteudo[pos + 10],
                        conteudo[pos + 11],
                    ]) as usize;
                    pos += 12;
                    if conteudo.len() - pos < tamanho {
                        return Err("conteúdo curto");
                    }
                    let jpeg = conteudo[pos..pos + tamanho].to_vec();
                    pos += tamanho;
                    pedacos.push(crate::quadro::Pedaco {
                        x,
                        y,
                        largura: largura_p,
                        altura: altura_p,
                        jpeg,
                    });
                }
                if pos != conteudo.len() {
                    return Err("conteúdo com sobra");
                }
                Ok(Mensagem::Quadro {
                    numero,
                    quadro: Quadro {
                        largura,
                        altura,
                        pedacos,
                    },
                })
            }
            2 => {
                if conteudo.len() != 4 {
                    return Err("conteúdo curto");
                }
                let x = u16::from_le_bytes([conteudo[0], conteudo[1]]);
                let y = u16::from_le_bytes([conteudo[2], conteudo[3]]);
                Ok(Mensagem::Cursor { x, y })
            }
            3 => match serde_json::from_slice::<serde_json::Value>(conteudo) {
                Ok(v) => Ok(Mensagem::Estado(v)),
                Err(_) => Err("JSON inválido"),
            },
            4 => {
                let [n0, n1, n2, n3, l0, l1, a0, a1, chave, h264 @ ..] = conteudo else {
                    return Err("conteúdo curto");
                };
                Ok(Mensagem::Video {
                    numero: u32::from_le_bytes([*n0, *n1, *n2, *n3]),
                    largura: u16::from_le_bytes([*l0, *l1]),
                    altura: u16::from_le_bytes([*a0, *a1]),
                    chave: *chave != 0,
                    h264: h264.to_vec(),
                })
            }
            outro => Ok(Mensagem::Outra(outro)),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::quadro::{Pedaco, Quadro};
    use serde_json::json;

    fn quadro_exemplo() -> Quadro {
        Quadro {
            largura: 128,
            altura: 64,
            pedacos: vec![Pedaco {
                x: 0,
                y: 0,
                largura: 64,
                altura: 64,
                jpeg: vec![0xFF, 0xD8, 1, 2, 3],
            }],
        }
    }

    fn alimentar_um_por_um(leitor: &mut Leitor, bytes: &[u8]) {
        for b in bytes {
            leitor.juntar(&[*b]);
        }
    }

    #[test]
    fn ida_e_volta_vazia() {
        let mut l = Leitor::default();
        alimentar_um_por_um(&mut l, &vazia());
        assert_eq!(l.proxima().unwrap(), Some(Mensagem::Vazia));
        assert_eq!(l.proxima().unwrap(), None);
    }

    #[test]
    fn ida_e_volta_quadro() {
        let mut l = Leitor::default();
        alimentar_um_por_um(&mut l, &quadro(7, &quadro_exemplo()));
        match l.proxima().unwrap() {
            Some(Mensagem::Quadro { numero, quadro }) => {
                assert_eq!(numero, 7);
                assert_eq!(quadro.largura, 128);
                assert_eq!(quadro.altura, 64);
                assert_eq!(quadro.pedacos.len(), 1);
                assert_eq!(quadro.pedacos[0].jpeg, vec![0xFF, 0xD8, 1, 2, 3]);
            }
            outro => panic!("esperava Quadro, veio {outro:?}"),
        }
    }

    #[test]
    fn ida_e_volta_cursor() {
        let mut l = Leitor::default();
        alimentar_um_por_um(&mut l, &cursor(10, 20));
        assert_eq!(
            l.proxima().unwrap(),
            Some(Mensagem::Cursor { x: 10, y: 20 })
        );
    }

    #[test]
    fn ida_e_volta_estado() {
        let v = json!({"nome": "zylos", "n": 42});
        let mut l = Leitor::default();
        alimentar_um_por_um(&mut l, &estado(&v));
        assert_eq!(l.proxima().unwrap(), Some(Mensagem::Estado(v)));
    }

    #[test]
    fn tamanho_gigante_recusado() {
        let mut l = Leitor::default();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&((16 * 1024 * 1024 + 1) as u32).to_le_bytes());
        bytes.push(0);
        l.juntar(&bytes);
        assert!(l.proxima().is_err());
    }

    #[test]
    fn quantidade_mentirosa_recusada() {
        // Declara 2 pedaços, mas só traz 1.
        let mut corpo = Vec::new();
        corpo.extend_from_slice(&1u32.to_le_bytes());
        corpo.extend_from_slice(&64u16.to_le_bytes());
        corpo.extend_from_slice(&64u16.to_le_bytes());
        corpo.extend_from_slice(&2u16.to_le_bytes());
        corpo.extend_from_slice(&0u16.to_le_bytes());
        corpo.extend_from_slice(&0u16.to_le_bytes());
        corpo.extend_from_slice(&64u16.to_le_bytes());
        corpo.extend_from_slice(&64u16.to_le_bytes());
        corpo.extend_from_slice(&1u32.to_le_bytes());
        corpo.push(0xFF);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&((corpo.len() + 1) as u32).to_le_bytes());
        bytes.push(1);
        bytes.extend_from_slice(&corpo);
        let mut l = Leitor::default();
        l.juntar(&bytes);
        assert!(l.proxima().is_err());
    }

    #[test]
    fn duas_mensagens_juntas_em_ordem() {
        let mut bytes = cursor(1, 2);
        bytes.extend_from_slice(&vazia());
        let mut l = Leitor::default();
        l.juntar(&bytes);
        assert_eq!(l.proxima().unwrap(), Some(Mensagem::Cursor { x: 1, y: 2 }));
        assert_eq!(l.proxima().unwrap(), Some(Mensagem::Vazia));
        assert_eq!(l.proxima().unwrap(), None);
    }

    #[test]
    fn tipo_desconhecido_vira_outra() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.push(99);
        bytes.push(0xAB);
        let mut l = Leitor::default();
        l.juntar(&bytes);
        assert_eq!(l.proxima().unwrap(), Some(Mensagem::Outra(99)));
    }
}
