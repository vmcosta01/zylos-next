//! Gera `cuda/matvec.ptx` a partir de `cuda/matvec.cu` com o NVRTC.
//!
//! ```text
//! zylos-motor-ptx <entrada.cu> <saida.ptx>
//! ```
//!
//! Precisa da biblioteca do NVRTC no caminho de bibliotecas (no Linux,
//! `libnvrtc.so.12`; o pacote `nvidia-cuda-nvrtc-cu12` do PyPI traz uma).
//! O PTX sai para compute_61 (GTX 10xx em diante, inclui a RTX 3050) e o
//! driver o traduz para a placa ao abrir: o PC não precisa do NVRTC.

use std::process::ExitCode;

use cudarc::nvrtc::{compile_ptx_with_opts, CompileOptions};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [entrada, saida] = args.as_slice() else {
        eprintln!("uso: zylos-motor-ptx <entrada.cu> <saida.ptx>");
        return ExitCode::FAILURE;
    };
    let fonte = match std::fs::read_to_string(entrada) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("ler {entrada}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let opcoes = CompileOptions {
        arch: Some("compute_61"),
        ..Default::default()
    };
    match compile_ptx_with_opts(fonte, opcoes) {
        Ok(ptx) => match std::fs::write(saida, ptx.to_src()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("gravar {saida}: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("NVRTC: {e:?}");
            ExitCode::FAILURE
        }
    }
}
