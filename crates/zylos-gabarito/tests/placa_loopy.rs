//! Com uma placa de vídeo instalada, o mini-Qwen4 do loopy sobe as matrizes que
//! todo token usa e as contas delas passam pela placa. A "placa" aqui faz a
//! mesma conta da CPU, na mesma ordem: os logits têm de ser bit a bit iguais, e
//! as chamadas mostram que o desvio aconteceu. Fica num binário à parte porque
//! o registro da placa vale para o processo inteiro.
#![allow(clippy::unwrap_used, reason = "teste")]
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use loopy_gguf::{build_mini_qwen4_gguf, MiniQwen4Spec};
use zylos_motor::acelerador::{
    desinstalar, instalar, ocupacao, ErroPlaca, MatrizNaPlaca, Placa, Plano, TIPOS_DA_PLACA,
};
use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::montagem::montar;
use zylos_motor::tronco::{passo, EstadoMotor};

struct PlacaExata(Arc<AtomicUsize>);
struct MatrizExata(MatrizBlocos, Arc<AtomicUsize>);

impl Placa for PlacaExata {
    fn nome(&self) -> String {
        "exata".into()
    }
    fn memoria(&self) -> Result<(usize, usize), ErroPlaca> {
        Ok((1 << 30, 1 << 30))
    }
    fn suporta(&self, tipo: TipoBloco) -> bool {
        TIPOS_DA_PLACA.contains(&tipo)
    }
    fn subir(&self, m: &MatrizBlocos) -> Result<Arc<dyn MatrizNaPlaca>, ErroPlaca> {
        Ok(Arc::new(MatrizExata(m.clone(), Arc::clone(&self.0))))
    }
}

impl MatrizNaPlaca for MatrizExata {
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
        self.1.fetch_add(1, Ordering::Relaxed);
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

#[test]
fn modelo_com_placa_da_os_mesmos_logits_e_usa_a_placa() {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    let so_cpu = montar(&mut leitor, &config).unwrap();

    let chamadas = Arc::new(AtomicUsize::new(0));
    let plano = Plano {
        folga_bytes: 0,
        minimo_bytes: 0,
        maximo_bytes: usize::MAX,
    };
    instalar(Arc::new(PlacaExata(Arc::clone(&chamadas))), plano).unwrap();
    // Com a placa, o tronco sai do arquivo mapeado (como no servidor), e o
    // que sobe para ela é solto da RAM; os logits têm de continuar iguais.
    let caminho = std::env::temp_dir().join(format!("placa-loopy-{}.gguf", std::process::id()));
    std::fs::write(&caminho, &bytes).unwrap();
    let mapa = zylos_motor::mapa::Mapa::abrir(&std::fs::File::open(&caminho).unwrap()).unwrap();
    let mut leitor = Leitor::novo(Cursor::new(bytes)).unwrap().com_mapa(mapa);
    let com_placa = montar(&mut leitor, &config).unwrap();
    let ocupado = ocupacao().unwrap();
    eprintln!("na placa: {ocupado:?}");
    assert!(ocupado.matrizes > 0, "nada subiu para a placa");

    let ple = vec![0.25f32; config.ple_dim];
    let (mut e1, mut e2) = (EstadoMotor::novo(&so_cpu), EstadoMotor::novo(&com_placa));
    for pos in 0..8 {
        let tok = (pos * 37 + 11) % 250;
        let a = passo(&so_cpu, &mut e1, tok, pos, Some(&ple)).unwrap();
        let b = passo(&com_placa, &mut e2, tok, pos, Some(&ple)).unwrap();
        assert_eq!(a.logits, b.logits, "token {pos}: a placa mudou os logits");
    }
    assert!(
        chamadas.load(Ordering::Relaxed) > 0,
        "nenhuma conta passou pela placa"
    );
    desinstalar();
    drop(com_placa);
    let _ = std::fs::remove_file(&caminho);
}
