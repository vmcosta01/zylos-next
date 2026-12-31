//! Registro da placa de vídeo: o que sobe, o que fica na CPU e o desvio da
//! conta. Usa uma "placa" de mentira que conta as chamadas.
#![allow(clippy::unwrap_used, reason = "teste")]

use std::sync::Arc;
use zylos_motor::acelerador::{
    desinstalar, espaco_para_especialistas, instalar, na_placa, ocupacao, oferecer,
    oferecer_especialistas, pausar_placa, placa_em_uso, placa_solta, retomar_placa, soltar_placa,
    ErroPlaca, EspecialistasNaPlaca, MatrizNaPlaca, Ocupacao, Placa, Plano, TIPOS_DA_PLACA,
};
use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::linear::{varias, Linear};

use std::sync::atomic::{AtomicUsize, Ordering};

/// "Placa" de mentira, que faz a conta exata na CPU e conta as chamadas.
struct PlacaFalsa {
    livre: usize,
    chamadas: Arc<AtomicUsize>,
}
struct MatrizFalsa {
    m: MatrizBlocos,
    chamadas: Arc<AtomicUsize>,
}
impl Placa for PlacaFalsa {
    fn nome(&self) -> String {
        "falsa".into()
    }
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
        Ok((self.livre, self.livre))
    }
    fn suporta(&self, tipo: TipoBloco) -> bool {
        TIPOS_DA_PLACA.contains(&tipo)
    }
    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
        Ok(Arc::new(MatrizFalsa {
            m: m.clone(),
            chamadas: Arc::clone(&self.chamadas),
        }))
    }
}
impl MatrizNaPlaca for MatrizFalsa {
    fn linhas(&self) -> usize {
        self.m.linhas()
    }
    fn colunas(&self) -> usize {
        self.m.colunas()
    }
    fn bytes(&self) -> usize {
        self.m.bytes()
    }
    fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
        self.chamadas.fetch_add(1, Ordering::Relaxed);
        // Soma 1 em tudo, para o teste ver que a resposta veio daqui.
        // Conta feita à mão: `m.matvec` voltaria para esta mesma "placa".
        let mut linha = vec![0.0f32; self.m.colunas()];
        let mut y = Vec::with_capacity(self.m.linhas());
        for i in 0..self.m.linhas() {
            self.m
                .linha(i, &mut linha)
                .map_err(|e| ErroPlaca::Driver(format!("{e:?}")))?;
            y.push(linha.iter().zip(x).map(|(w, v)| w * v).sum::<f32>() + 1.0);
        }
        Ok(y)
    }
}

fn matriz(linhas: usize) -> MatrizBlocos {
    let pesos: Vec<u8> = (0..linhas * 32)
        .flat_map(|i| (i as f32 / 100.0).to_le_bytes())
        .collect();
    MatrizBlocos::nova(TipoBloco::F32, linhas, 32, pesos).unwrap()
}

// Um teste só: o registro é do processo inteiro.
#[test]
fn registro_sobe_respeita_plano_e_desvia_a_conta() {
    let chamadas = Arc::new(AtomicUsize::new(0));
    let placa = PlacaFalsa {
        livre: 512 + 4096 + 100,
        chamadas: Arc::clone(&chamadas),
    };
    let plano = Plano {
        folga_bytes: 512,
        minimo_bytes: 1024,
        maximo_bytes: usize::MAX,
    };
    instalar(Arc::new(placa), plano).unwrap();
    let pequena = matriz(4); // 512 bytes: abaixo do mínimo
    let grande = matriz(32); // 4096 bytes: cabe
    let outra = matriz(32); // não cabe mais (sobram 100 bytes)
    assert!(!oferecer(&pequena));
    assert!(oferecer(&grande));
    assert!(oferecer(&grande), "oferecer de novo não sobe outra vez");
    assert!(!oferecer(&outra));
    assert_eq!(
        ocupacao(),
        Some(Ocupacao {
            matrizes: 1,
            bytes: 4096,
            recusadas: 2
        })
    );

    let x: Vec<f32> = (0..32).map(|i| i as f32).collect();
    let cpu = outra.matvec(&x).unwrap();
    let placa_y = grande.matvec(&x).unwrap();
    assert_eq!(chamadas.load(Ordering::Relaxed), 1);
    for (p, c) in placa_y.iter().zip(&cpu) {
        assert_eq!(*p, c + 1.0, "a conta devia vir da placa");
    }
    // Uma cópia tem os mesmos bytes: usa a mesma matriz da placa.
    let copia = grande.clone();
    assert!(na_placa(&copia));
    let lote = copia.matmat(&[&x, &x]).unwrap();
    assert_eq!(lote, vec![placa_y.clone(), placa_y.clone()]);
    assert_eq!(chamadas.load(Ordering::Relaxed), 3);

    // Várias matrizes de uma vez (como q, k e v): todas na placa vão juntas;
    // com uma na CPU, todas ficam na CPU.
    let (lg, lo) = (
        Linear::Blocos(grande.clone()),
        Linear::Blocos(outra.clone()),
    );
    let xs: [&[f32]; 1] = [&x];
    let juntas = varias(&[(&lg, &xs), (&lg, &xs)], 2).unwrap();
    assert_eq!(juntas, vec![vec![placa_y.clone()], vec![placa_y.clone()]]);
    assert_eq!(chamadas.load(Ordering::Relaxed), 5);
    let mistas = varias(&[(&lg, &xs), (&lo, &xs)], 2).unwrap();
    assert_eq!(mistas[1], vec![cpu.clone()]);
    assert_eq!(chamadas.load(Ordering::Relaxed), 6, "só a da placa foi lá");

    // Pausada pelo vigia: a conta vai para a CPU, mas a matriz fica lá.
    pausar_placa();
    assert!(!placa_em_uso() && !na_placa(&grande));
    assert_eq!(grande.matvec(&x).unwrap(), cpu);
    assert_eq!(varias(&[(&lg, &xs)], 2).unwrap(), vec![vec![cpu.clone()]]);
    assert_eq!(
        chamadas.load(Ordering::Relaxed),
        6,
        "nada foi à placa pausada"
    );
    retomar_placa();
    assert_eq!(grande.matvec(&x).unwrap(), placa_y);
    assert_eq!(chamadas.load(Ordering::Relaxed), 7);
    // Solta: esquece tudo, e retomar não traz de volta.
    soltar_placa();
    retomar_placa();
    assert!(placa_solta() && !placa_em_uso());
    assert_eq!(ocupacao(), None);
    assert_eq!(grande.matvec(&x).unwrap(), cpu);
    assert_eq!(chamadas.load(Ordering::Relaxed), 7);

    desinstalar();
    assert!(!na_placa(&grande));
    assert_eq!(grande.matvec(&x).unwrap(), cpu);

    // Com teto, vale o menor entre o teto e a memória livre menos a folga.
    let placa = PlacaFalsa {
        livre: 1 << 20,
        chamadas: Arc::clone(&chamadas),
    };
    let com_teto = Plano {
        folga_bytes: 0,
        minimo_bytes: 0,
        maximo_bytes: 4095,
    };
    instalar(Arc::new(placa), com_teto).unwrap();
    assert!(!oferecer(&grande), "4096 bytes passam do teto de 4095");
    assert!(oferecer(&pequena));
    desinstalar();

    // Especialistas: a memória livre de verdade também conta (o driver e
    // outros programas gastam placa sem passar pelo registro).
    let livre = Arc::new(AtomicUsize::new(512 + 3 * 4096 + 100));
    let placa = PlacaEncolhe {
        livre: Arc::clone(&livre),
    };
    let plano = Plano {
        folga_bytes: 512,
        minimo_bytes: 0,
        maximo_bytes: usize::MAX,
    };
    instalar(Arc::new(placa), plano).unwrap();
    let trio = [&grande, &grande, &grande];
    // Algo fora do registro gastou 200 bytes: os 3 × 4096 não cabem mais.
    livre.fetch_sub(200, Ordering::Relaxed);
    let cabem = 3 * 4096 - 100;
    assert_eq!(espaco_para_especialistas(), cabem - cabem / 50);
    assert!(oferecer_especialistas(256, &[(0, trio)]).is_none());
    livre.fetch_add(200, Ordering::Relaxed);
    assert!(oferecer_especialistas(256, &[(0, trio)]).is_some());
    desinstalar();
}

/// Placa cuja memória livre muda por fora, que aceita especialistas.
struct PlacaEncolhe {
    livre: Arc<AtomicUsize>,
}
struct EspecialistasFalsos;
impl EspecialistasNaPlaca for EspecialistasFalsos {
    fn bytes(&self) -> usize {
        0
    }
    fn tem(&self, _i: usize) -> bool {
        false
    }
    fn aplicar(&self, _x: &[f32], _e: &[(usize, f32)]) -> Result<Vec<f32>, ErroPlaca> {
        Err(ErroPlaca::Indisponivel("falsa".into()))
    }
}
impl Placa for PlacaEncolhe {
    fn nome(&self) -> String {
        "encolhe".into()
    }
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
        let livre = self.livre.load(Ordering::Relaxed);
        Ok((livre, livre))
    }
    fn suporta(&self, tipo: TipoBloco) -> bool {
        TIPOS_DA_PLACA.contains(&tipo)
    }
    fn subir(&self, _m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
        Err(ErroPlaca::Indisponivel("só especialistas".into()))
    }
    fn subir_especialistas(
        &self,
        _quantos: usize,
        partes: &[(usize, [&MatrizBlocos; 3])],
    ) -> Result<Arc<dyn EspecialistasNaPlaca>, ErroPlaca> {
        let gasto: usize = partes
            .iter()
            .flat_map(|(_, t)| t.iter().map(|m| m.bytes()))
            .sum();
        self.livre.fetch_sub(gasto, Ordering::Relaxed);
        Ok(Arc::new(EspecialistasFalsos))
    }
}
