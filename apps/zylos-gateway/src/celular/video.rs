//! F95 95.3: a tela do PC em vídeo H.264, quando o celular sabe abrir e o PC sabe comprimir.
//! Fora disso, quem manda os quadros é o `Comparador`, em JPEG.

use zylos_tela::quadro::reduzir;
use zylos_tela::{video, RgbaImage};

/// Quem comprime a tela: a placa de vídeo no PC, ou um de mentira nos testes.
pub trait Compressor: Send {
    /// Um quadro em H.264 Annex B; vazio quando o compressor ainda não soltou nada.
    fn comprimir(&mut self, nv12: Vec<u8>, chave: bool) -> Result<Vec<u8>, String>;
    fn taxa(&mut self, bits: u32);
}

pub type AbrirCompressor<'a> = &'a dyn Fn(u32, u32, u32) -> Result<Box<dyn Compressor>, String>;

/// Depois da última mudança, repete a tela estas vezes: o primeiro quadro de uma mudança grande
/// sai borrado, e os seguintes acertam o texto.
const REPETIR: u8 = 6;

#[derive(Debug, PartialEq, Eq)]
pub struct Imagem {
    pub largura: u16,
    pub altura: u16,
    pub chave: bool,
    pub h264: Vec<u8>,
}

#[derive(Default)]
pub struct Video {
    aberto: Option<Aberto>,
}

struct Aberto {
    compressor: Box<dyn Compressor>,
    lados: (u32, u32),
    bits: u32,
    anterior: RgbaImage,
    repetir: u8,
    /// Até sair o primeiro quadro, todo pedido é de quadro-chave.
    saiu: bool,
    /// Pedidos sem resposta antes do primeiro quadro.
    vazios: u8,
}

impl Video {
    /// `None` quando a tela não mudou ou o compressor segurou o quadro. Erro: volte ao JPEG.
    pub fn quadro(
        &mut self,
        foto: RgbaImage,
        qualidade: u8,
        abrir: AbrirCompressor<'_>,
    ) -> Result<Option<Imagem>, String> {
        let foto = reduzir(foto);
        let (largura, altura) = foto.dimensions();
        let lados = video::lados(largura, altura).ok_or("tamanho de tela sem vídeo")?;
        let bits = video::taxa(lados.0, lados.1, qualidade);

        let mesma_tela = |a: &Aberto| a.anterior.dimensions() == foto.dimensions();
        let a = match self.aberto.take().filter(mesma_tela) {
            Some(mut a) => {
                if a.anterior.as_raw() == foto.as_raw() {
                    a.repetir = a.repetir.saturating_sub(1);
                } else {
                    a.repetir = REPETIR;
                    a.anterior = foto;
                }
                if a.bits != bits {
                    a.bits = bits;
                    a.compressor.taxa(bits);
                }
                self.aberto.insert(a)
            }
            None => self.aberto.insert(Aberto {
                compressor: abrir(lados.0, lados.1, bits)?,
                lados,
                bits,
                anterior: foto,
                repetir: REPETIR,
                saiu: false,
                vazios: 0,
            }),
        };
        if a.repetir == 0 {
            return Ok(None);
        }
        let mut nv12 = vec![0; video::tamanho_nv12(lados.0, lados.1)];
        if !video::rgba_para_nv12(a.anterior.as_raw(), largura, lados.0, lados.1, &mut nv12) {
            return Err("a foto da tela veio com tamanho errado".into());
        }
        let h264 = a.compressor.comprimir(nv12, !a.saiu)?;
        if h264.is_empty() {
            // Compressor que nunca solta nada deixaria o celular sem imagem.
            a.vazios = a.vazios.saturating_add(1);
            if !a.saiu && a.vazios >= REPETIR {
                return Err("o compressor não soltou nenhum quadro".into());
            }
            return Ok(None);
        }
        a.saiu = true;
        Ok(Some(Imagem {
            // Cabem em u16: `reduzir` limita os lados.
            largura: a.lados.0 as u16,
            altura: a.lados.1 as u16,
            chave: video::tem_chave(&h264),
            h264,
        }))
    }
}

#[cfg(windows)]
impl Compressor for zylos_tela::placa::Placa {
    fn comprimir(&mut self, nv12: Vec<u8>, chave: bool) -> Result<Vec<u8>, String> {
        zylos_tela::placa::Placa::comprimir(self, nv12, chave)
    }

    fn taxa(&mut self, bits: u32) {
        zylos_tela::placa::Placa::taxa(self, bits);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Falso(Arc<Mutex<Vec<String>>>);

    impl Compressor for Falso {
        fn comprimir(&mut self, _: Vec<u8>, chave: bool) -> Result<Vec<u8>, String> {
            self.0.lock().unwrap().push(format!("quadro {chave}"));
            Ok(vec![0, 0, 1, if chave { 0x65 } else { 0x41 }])
        }
        fn taxa(&mut self, _: u32) {
            self.0.lock().unwrap().push("taxa".into());
        }
    }

    fn tela(cor: u8) -> RgbaImage {
        RgbaImage::from_pixel(641, 360, [cor, 0, 0, 255].into())
    }

    #[test]
    fn chave_no_primeiro_repete_ate_acertar_e_para() {
        let falso = Falso::default();
        let f = falso.clone();
        let abrir = move |l: u32, a: u32, _: u32| {
            f.0.lock().unwrap().push(format!("abrir {l}x{a}"));
            Ok(Box::new(f.clone()) as Box<dyn Compressor>)
        };
        let mut v = Video::default();
        let q = v.quadro(tela(1), 70, &abrir).unwrap().unwrap();
        assert_eq!((q.largura, q.altura, q.chave), (640, 360, true));
        let mut iguais = 0;
        while v.quadro(tela(1), 70, &abrir).unwrap().is_some() {
            iguais += 1;
        }
        assert_eq!(iguais, u32::from(REPETIR) - 1);
        // Mudou a tela e a qualidade: segue no mesmo vídeo, sem chave nova.
        let q = v.quadro(tela(2), 60, &abrir).unwrap().unwrap();
        assert!(!q.chave);
        let feito = falso.0.lock().unwrap();
        assert_eq!(feito[..2], ["abrir 640x360", "quadro true"]);
        assert_eq!(feito[feito.len() - 2..], ["taxa", "quadro false"]);
        assert_eq!(feito.iter().filter(|f| f.starts_with("abrir")).count(), 1);
    }

    #[test]
    fn tela_de_outro_tamanho_abre_outro_video() {
        let abrir = |_: u32, _: u32, _: u32| Ok(Box::new(Falso::default()) as Box<dyn Compressor>);
        let mut v = Video::default();
        assert!(v.quadro(tela(1), 70, &abrir).unwrap().unwrap().chave);
        let outra = RgbaImage::from_pixel(800, 600, [1, 0, 0, 255].into());
        assert!(v.quadro(outra, 70, &abrir).unwrap().unwrap().chave);
    }

    #[test]
    fn compressor_mudo_vira_erro_com_a_tela_parada_ou_mudando() {
        struct Mudo;
        impl Compressor for Mudo {
            fn comprimir(&mut self, _: Vec<u8>, _: bool) -> Result<Vec<u8>, String> {
                Ok(Vec::new())
            }
            fn taxa(&mut self, _: u32) {}
        }
        let abrir = |_: u32, _: u32, _: u32| Ok(Box::new(Mudo) as Box<dyn Compressor>);
        for mudando in [false, true] {
            let mut v = Video::default();
            for i in 1..REPETIR {
                let cor = if mudando { i } else { 1 };
                assert_eq!(v.quadro(tela(cor), 70, &abrir), Ok(None));
            }
            assert!(v.quadro(tela(1), 70, &abrir).is_err());
        }
    }

    #[test]
    fn sem_compressor_da_erro() {
        let abrir = |_: u32, _: u32, _: u32| Err("sem placa".to_string());
        assert_eq!(
            Video::default().quadro(tela(1), 70, &abrir),
            Err("sem placa".into())
        );
    }

    /// Fica aqui, e não no `zylos-tela`, porque o CI do Windows testa o gateway.
    #[cfg(windows)]
    #[test]
    fn placa_comprime_trinta_quadros() {
        use zylos_tela::placa::Placa;

        let (l, a) = (640, 360);
        let placa = match Placa::abrir(l, a, 2_000_000) {
            Ok(p) => p,
            // Há Windows sem Media Foundation (as edições N e alguns servidores).
            Err(e) => return eprintln!("sem vídeo neste Windows: {e}"),
        };
        println!("na placa: {}", placa.na_placa());
        let mut saidos = Vec::new();
        for i in 0..30 {
            let mut nv12 = vec![128; video::tamanho_nv12(l, a)];
            let brilho = &mut nv12[..(l * a) as usize];
            for linha in brilho.chunks_exact_mut(l as usize).take(40) {
                linha[i * 10..i * 10 + 40].fill(235);
            }
            if i == 15 {
                placa.taxa(4_000_000);
            }
            saidos.push(placa.comprimir(nv12, i == 0).unwrap());
        }
        saidos.retain(|q| !q.is_empty());
        assert!(saidos.len() >= 25, "só {} quadros", saidos.len());
        assert!(video::tem_chave(&saidos[0]));
        assert!(video::codec(&saidos[0]).is_some());
    }
}
