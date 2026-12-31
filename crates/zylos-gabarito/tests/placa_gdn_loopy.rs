//! Camada GDN inteira "na placa": a placa falsa faz a mesma conta da CPU, com
//! o estado guardado nela. A escrita palavra por palavra tem de dar os mesmos
//! logits da CPU, o estado tem de voltar igual à RAM, e uma segunda conversa
//! não pode usar o estado da primeira. Binário à parte: o registro da placa
//! vale para o processo inteiro.
#![allow(clippy::unwrap_used, reason = "teste")]
use std::io::Cursor;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use loopy_gguf::{build_mini_qwen4_gguf, MiniQwen4Spec};
use zylos_motor::acelerador::{
    desinstalar, instalar, EntradaMisturada, ErroPlaca, GdnNaPlaca, HcNaPlaca, MatrizNaPlaca, Meio,
    PartesGdn, PartesHc, Placa, Plano, TIPOS_DA_PLACA,
};
use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::gdn::{recorrer, EntradaGdn, EstadoGdnMotor, LayoutGdn, PesosGdnMotor};
use zylos_motor::hiperconexoes::{combinar_saida, misturar_entrada, PesosHcMotor};
use zylos_motor::leitura::escrever;
use zylos_motor::linear::Linear;
use zylos_motor::montagem::montar;
use zylos_motor::tronco::{passo, EstadoMotor};
use zylos_motor::varias::escrever_varias;

struct PlacaFalsa {
    carregados: Arc<AtomicUsize>,
    meias: Arc<AtomicUsize>,
    atencoes: Arc<AtomicUsize>,
    lotes: Arc<AtomicUsize>,
    misturas: Arc<AtomicUsize>,
}

/// Conexões hiper "na placa": a mesma conta da CPU, com down e up em f32
/// (assim a CPU não manda de volta para a placa).
struct HcFalso {
    pesos: PesosHcMotor,
    misturas: Arc<AtomicUsize>,
    atencoes: Arc<AtomicUsize>,
    lotes: Arc<AtomicUsize>,
}

impl HcNaPlaca for HcFalso {
    fn bytes(&self) -> usize {
        0
    }
    fn misturar(&self, fluxos: &[f32]) -> Result<(Vec<f32>, Vec<f32>), ErroPlaca> {
        self.misturas.fetch_add(1, Ordering::Relaxed);
        misturar_entrada(&self.pesos, fluxos).map_err(|e| ErroPlaca::Driver(format!("{e:?}")))
    }
    fn como_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn misturar_varios(&self, fluxos: &[&[f32]]) -> Result<Vec<EntradaMisturada>, ErroPlaca> {
        self.lotes.fetch_add(1, Ordering::Relaxed);
        fluxos.iter().map(|f| self.misturar(f)).collect()
    }
    fn meia_camada_com(
        &self,
        hc_f: &dyn HcNaPlaca,
        entrada: &[Arc<dyn MatrizNaPlaca>],
        saida: &dyn MatrizNaPlaca,
        fluxos: &mut [f32],
        meio: &mut Meio<'_>,
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        if !hc_f.como_any().is_some_and(|a| a.is::<HcFalso>()) {
            return Ok(None);
        }
        self.atencoes.fetch_add(1, Ordering::Relaxed);
        let (cur, inject) = self.misturar(fluxos)?;
        let feitas = entrada
            .iter()
            .map(|m| m.matvec(&cur))
            .collect::<Result<Vec<_>, _>>()?;
        let meio_feito = meio(&cur, &feitas).ok_or(ErroPlaca::Indisponivel("meio".into()))?;
        let y = saida.matvec(&meio_feito)?;
        combinar_saida(fluxos, &y, &inject, inject.len(), y.len())
            .map_err(|e| ErroPlaca::Driver(format!("{e:?}")))?;
        hc_f.misturar(fluxos).map(Some)
    }
}

/// A matriz falsa em f32, linha por linha.
fn em_f32(m: &MatrizFalsa) -> Linear {
    let mut pesos = vec![0.0f32; m.0.linhas() * m.0.colunas()];
    for (i, linha) in pesos.chunks_mut(m.0.colunas()).enumerate() {
        m.0.linha(i, linha).unwrap();
    }
    Linear::f32(&pesos, m.0.linhas(), m.0.colunas()).unwrap()
}
struct MatrizFalsa(MatrizBlocos);

impl MatrizNaPlaca for MatrizFalsa {
    fn como_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn linhas(&self) -> usize {
        self.0.linhas()
    }
    fn colunas(&self) -> usize {
        self.0.colunas()
    }
    fn bytes(&self) -> usize {
        self.0.bytes()
    }
    fn matvec(&self, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
        let mut linha = vec![0.0f32; self.0.colunas()];
        let mut y = Vec::with_capacity(self.0.linhas());
        for i in 0..self.0.linhas() {
            self.0
                .linha(i, &mut linha)
                .map_err(|e| ErroPlaca::Driver(format!("{e:?}")))?;
            let mut soma = 0.0f32;
            for (w, v) in linha.iter().zip(x) {
                soma += w * v;
            }
            y.push(soma);
        }
        Ok(y)
    }
}

/// GDN "na placa": projeções pela matriz falsa e recorrência da CPU sobre um
/// estado que só ela guarda.
struct GdnFalso {
    pesos: PesosGdnMotor,
    proj: [Arc<dyn MatrizNaPlaca>; 5],
    estado: Mutex<Option<EstadoGdnMotor>>,
    dono: AtomicU64,
    carregados: Arc<AtomicUsize>,
    meias: Arc<AtomicUsize>,
}

impl GdnNaPlaca for GdnFalso {
    fn meia_camada(
        &self,
        dono: u64,
        hc_a: &dyn HcNaPlaca,
        hc_f: &dyn HcNaPlaca,
        fluxos: &mut [f32],
    ) -> Result<Option<EntradaMisturada>, ErroPlaca> {
        let falso = |h: &dyn HcNaPlaca| h.como_any().is_some_and(|a| a.is::<HcFalso>());
        if !falso(hc_a) || !falso(hc_f) {
            return Ok(None);
        }
        self.meias.fetch_add(1, Ordering::Relaxed);
        let (cur, inject) = hc_a.misturar(fluxos)?;
        let y = self.passo(dono, &cur)?;
        combinar_saida(fluxos, &y, &inject, inject.len(), y.len())
            .map_err(|e| ErroPlaca::Driver(format!("{e:?}")))?;
        hc_f.misturar(fluxos).map(Some)
    }
    fn bytes(&self) -> usize {
        1 << 20
    }
    fn carregar(&self, dono: u64, historico: &[f32], s: &[f32]) -> Result<bool, ErroPlaca> {
        if self
            .dono
            .compare_exchange(0, dono, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(false);
        }
        let p = &self.pesos;
        let canais = 2 * p.hk * p.dk + p.hv * p.dv;
        let e = EstadoGdnMotor::de_partes(historico.to_vec(), s.to_vec(), canais, p.hv, p.dk, p.dv)
            .unwrap();
        *self.estado.lock().unwrap() = Some(e);
        self.carregados.fetch_add(1, Ordering::Relaxed);
        Ok(true)
    }
    fn descarregar(&self, dono: u64, h: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca> {
        self.copiar(dono, h, s)?;
        self.soltar(dono);
        Ok(())
    }
    fn copiar(&self, dono: u64, h: &mut [f32], s: &mut [f32]) -> Result<(), ErroPlaca> {
        assert_eq!(
            self.dono.load(Ordering::SeqCst),
            dono,
            "estado de outro dono"
        );
        let guarda = self.estado.lock().unwrap();
        let e = guarda.as_ref().unwrap();
        h.copy_from_slice(e.conv());
        s.copy_from_slice(e.s());
        Ok(())
    }
    fn soltar(&self, dono: u64) {
        let _ = self
            .dono
            .compare_exchange(dono, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
    fn passo(&self, dono: u64, x: &[f32]) -> Result<Vec<f32>, ErroPlaca> {
        assert_eq!(
            self.dono.load(Ordering::SeqCst),
            dono,
            "passo de outro dono"
        );
        let ent = EntradaGdn {
            qkv: self.proj[0].matvec(x)?,
            z: self.proj[1].matvec(x)?,
            a: self.proj[2].matvec(x)?,
            b: self.proj[3].matvec(x)?,
        };
        let mut guarda = self.estado.lock().unwrap();
        let norma = recorrer(&self.pesos, guarda.as_mut().unwrap(), &ent).unwrap();
        self.proj[4].matvec(&norma)
    }
}

impl Placa for PlacaFalsa {
    fn nome(&self) -> String {
        "falsa".into()
    }
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
        Ok((1 << 30, 1 << 30))
    }
    fn suporta(&self, tipo: TipoBloco) -> bool {
        TIPOS_DA_PLACA.contains(&tipo)
    }
    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
        Ok(Arc::new(MatrizFalsa(m.clone())))
    }
    fn subir_hc(&self, p: &PartesHc<'_>) -> Result<Arc<dyn HcNaPlaca>, ErroPlaca> {
        let f32_de = |m: &Arc<dyn MatrizNaPlaca>| {
            em_f32(m.como_any().unwrap().downcast_ref::<MatrizFalsa>().unwrap())
        };
        Ok(Arc::new(HcFalso {
            pesos: PesosHcMotor {
                norm: p.norm.to_vec(),
                down: f32_de(&p.projecoes[0]),
                up: f32_de(&p.projecoes[1]),
                hc: p.hc,
                dim: p.dim,
                posto: p.posto,
                eps: p.eps,
            },
            misturas: Arc::clone(&self.misturas),
            atencoes: Arc::clone(&self.atencoes),
            lotes: Arc::clone(&self.lotes),
        }))
    }
    fn subir_gdn(&self, p: &PartesGdn<'_>) -> Result<Arc<dyn GdnNaPlaca>, ErroPlaca> {
        let vazio = || Linear::f32(&[0.0; 1], 1, 1).unwrap();
        let pesos = PesosGdnMotor {
            dim: p.dim,
            hk: p.hk,
            hv: p.hv,
            dk: p.dk,
            dv: p.dv,
            layout: if p.layout_gguf {
                LayoutGdn::Gguf
            } else {
                LayoutGdn::Safetensors
            },
            w_qkv: vazio(),
            w_z: vazio(),
            w_a: vazio(),
            w_b: vazio(),
            conv: p.conv.to_vec(),
            a_log: p.a_log.to_vec(),
            dt_bias: p.dt_bias.to_vec(),
            w_norm: p.w_norm.to_vec(),
            w_out: vazio(),
            eps: p.eps,
        };
        Ok(Arc::new(GdnFalso {
            pesos,
            proj: p.projecoes.clone(),
            estado: Mutex::new(None),
            dono: AtomicU64::new(0),
            carregados: Arc::clone(&self.carregados),
            meias: Arc::clone(&self.meias),
        }))
    }
}

#[test]
fn gdn_na_placa_da_os_mesmos_logits_e_devolve_o_estado() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    let so_cpu = montar(&mut leitor, &config).unwrap();

    let carregados = Arc::new(AtomicUsize::new(0));
    let misturas = Arc::new(AtomicUsize::new(0));
    let meias = Arc::new(AtomicUsize::new(0));
    let atencoes = Arc::new(AtomicUsize::new(0));
    let lotes = Arc::new(AtomicUsize::new(0));
    let placa = PlacaFalsa {
        carregados: Arc::clone(&carregados),
        meias: Arc::clone(&meias),
        atencoes: Arc::clone(&atencoes),
        lotes: Arc::clone(&lotes),
        misturas: Arc::clone(&misturas),
    };
    let plano = Plano {
        folga_bytes: 0,
        minimo_bytes: 0,
        maximo_bytes: usize::MAX,
    };
    instalar(Arc::new(placa), plano).unwrap();
    let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap();
    let com_placa = montar(&mut leitor, &config).unwrap();

    let ple = vec![0.25f32; config.ple_dim];
    let (mut e1, mut e2) = (EstadoMotor::novo(&so_cpu), EstadoMotor::novo(&com_placa));
    for pos in 0..8 {
        let tok = (pos * 37 + 11) % 250;
        let a = passo(&so_cpu, &mut e1, tok, pos, Some(&ple)).unwrap();
        let b = escrever(&com_placa, &mut e2, tok, pos, Some(&ple), 2).unwrap();
        assert_eq!(a.logits, b.logits, "palavra {pos}: a placa mudou os logits");
    }
    assert!(e2.gdn.iter().flatten().all(EstadoGdnMotor::na_placa));
    let camadas_gdn = e2.gdn.iter().flatten().count();
    assert!(camadas_gdn > 0);
    assert_eq!(carregados.load(Ordering::Relaxed), camadas_gdn);
    // Cada camada GDN foi numa ida e volta só, em cada uma das 8 palavras.
    assert_eq!(meias.load(Ordering::Relaxed), 8 * camadas_gdn);
    // E cada camada de atenção em duas, com o cache na CPU.
    let camadas_atencao = e2.kv.iter().flatten().count();
    assert!(camadas_atencao > 0);
    assert_eq!(atencoes.load(Ordering::Relaxed), 8 * camadas_atencao);
    // As conexões hiper também rodaram "na placa": duas misturas por camada e
    // a da saída, em cada uma das 8 palavras.
    let camadas = e2.gdn.len();
    assert_eq!(misturas.load(Ordering::Relaxed), 8 * (2 * camadas + 1));

    // Uma cópia sai com o estado verdadeiro, e a camada continua do dono.
    let copia = e2.clone();
    // Outra conversa enquanto a primeira está na placa: segue na CPU, igual.
    let mut e3 = EstadoMotor::novo(&com_placa);
    let mut e4 = EstadoMotor::novo(&so_cpu);
    let a = passo(&so_cpu, &mut e4, 5, 0, Some(&ple)).unwrap();
    let b = escrever(&com_placa, &mut e3, 5, 0, Some(&ple), 2).unwrap();
    assert_eq!(a.logits, b.logits);
    assert!(!e3.gdn.iter().flatten().any(EstadoGdnMotor::na_placa));

    e2.trazer_da_placa().unwrap();
    for ((x, y), z) in e2.gdn.iter().zip(&e1.gdn).zip(&copia.gdn) {
        if let (Some(x), Some(y), Some(z)) = (x, y, z) {
            assert!(!x.na_placa());
            assert_eq!(x.s(), y.s());
            assert_eq!(x.conv(), y.conv());
            assert_eq!(z.s(), y.s());
        }
    }
    // Liberada, a camada aceita a outra conversa.
    let b = escrever(&com_placa, &mut e3, 6, 1, Some(&ple), 2).unwrap();
    let a = passo(&so_cpu, &mut e4, 6, 1, Some(&ple)).unwrap();
    assert_eq!(a.logits, b.logits);
    assert!(e3.gdn.iter().flatten().all(EstadoGdnMotor::na_placa));

    // Várias conversas numa passada: a que mora na placa segue lá (sem ir e
    // voltar da RAM), a outra vai na CPU, e os logits não mudam.
    let embs = [Some(ple.as_slice()), Some(ple.as_slice())];
    let juntas = escrever_varias(
        &com_placa,
        &mut [&mut e3, &mut e2],
        &[7, 9],
        &[2, 8],
        &embs,
        2,
    )
    .unwrap();
    let a3 = passo(&so_cpu, &mut e4, 7, 2, Some(&ple)).unwrap();
    let a2 = passo(&so_cpu, &mut e1, 9, 8, Some(&ple)).unwrap();
    assert_eq!(juntas[0].logits, a3.logits);
    assert_eq!(juntas[1].logits, a2.logits);
    // As duas conversas misturaram os fluxos juntas: uma ida por mistura.
    let camadas = e2.gdn.len();
    assert_eq!(lotes.load(Ordering::Relaxed), 2 * camadas);
    assert!(e3.gdn.iter().flatten().all(EstadoGdnMotor::na_placa));
    assert!(!e2.gdn.iter().flatten().any(EstadoGdnMotor::na_placa));
    drop(e3);
    desinstalar();
}
