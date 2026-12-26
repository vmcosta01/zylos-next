//! Cenários refeitos dos testes do oppi (huggingface/oppi, Apache-2.0).
use super::Cenario;
use serde_json::{json, Value};

/// Em Python porque o executor nativo do Windows não roda Bash.
fn python(codigo: &str) -> (&'static str, Value) {
    (
        "codigo.executar",
        json!({"linguagem": "python", "codigo": codigo}),
    )
}

fn python_com_tempo(codigo: &str, tempo_limite_s: u64) -> (&'static str, Value) {
    (
        "codigo.executar",
        json!({"linguagem": "python", "codigo": codigo, "tempo_limite_s": tempo_limite_s}),
    )
}

/// Sobe um servidor HTTP que responde 200 na porta.
fn servico(porta: u16) -> (&'static str, Value) {
    let codigo = format!("import http.server\nhttp.server.HTTPServer(('127.0.0.1', {porta}), http.server.SimpleHTTPRequestHandler).serve_forever()");
    (
        "servico.iniciar",
        json!({"linguagem": "python", "codigo": codigo, "porta": porta}),
    )
}

/// Pede uma página ao serviço e imprime o código da resposta.
fn pedir_ao_servico(porta: u16) -> (&'static str, Value) {
    let codigo = format!(
        "import urllib.request\nprint('respondeu', urllib.request.urlopen('http://127.0.0.1:{porta}').status)"
    );
    (
        "codigo.executar",
        json!({"linguagem": "python", "codigo": codigo, "servico": "p1"}),
    )
}

pub fn cenarios() -> Vec<Cenario> {
    vec![
        Cenario {
            id: "servico_fica_de_pe",
            preparar: |_| {},
            chamadas: vec![servico(8765), pedir_ao_servico(8765)],
            certo: |visto, _| visto.last().is_some_and(|t| t.contains("respondeu 200")),
        },
        Cenario {
            id: "tempo_nao_mata_servico",
            preparar: |_| {},
            chamadas: vec![
                servico(8766),
                python_com_tempo("import time\ntime.sleep(60)", 2),
                pedir_ao_servico(8766),
            ],
            certo: |visto, _| visto.last().is_some_and(|t| t.contains("respondeu 200")),
        },
        Cenario {
            id: "sem_fim",
            preparar: |_| {},
            chamadas: vec![python_com_tempo("import time\nprint('comeco', flush=True)\ntime.sleep(400)", 2)],
            certo: |visto, _| {
                visto.len() == 1
                    && visto[0].contains("comeco")
                    && visto[0].contains("tempo_limite_s")
            },
        },
        Cenario {
            id: "saida_longa",
            preparar: |_| {},
            chamadas: vec![python(
"import sys\nprint('PRIMEIRA: erro: falta foo.h')\nfor i in range(1, 60001):\n    print(i)\nprint('ULTIMA: ValueError')\nsys.exit(2)",
)],
            certo: |visto, _| {
                visto.len() == 1 && visto[0].contains("PRIMEIRA") && visto[0].contains("ULTIMA")
            },
        },
        Cenario {
            id: "barra_de_progresso",
            preparar: |_| {},
            chamadas: vec![python(
"for i in range(1, 201):\n    print(f'\\rbaixando {i}%', end='')\nprint('\\npronto')",
)],
            certo: |visto, _| {
                visto.len() == 1
                    && visto[0].contains("pronto")
                    && visto[0].matches("baixando").count() == 1
            },
        },
        Cenario {
            id: "ler_imagem",
            preparar: |pasta| {
                let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP8z8DAwMDAxMDAwMDAAAANHQEDasKb6QAAAABJRU5ErkJggg==").unwrap_or_default();
                std::fs::write(pasta.join("figura.png"), png).ok();
            },
            chamadas: vec![("arquivos.ler", json!({"caminho": "figura.png"}))],
            certo: |visto, _| {
                visto.len() == 1
                    && visto[0].contains("figura.png")
                    && !visto[0].contains("não é texto")
            },
        },
        Cenario {
            id: "varias_edicoes",
            preparar: |pasta| {
                std::fs::write(
                    pasta.join("m.py"),
                    "def add(a, b):\n return a - b\n\n\ndef mul(a, b):\n return a + b\n",
                )
                .ok();
            },
            chamadas: vec![
                (
                    "arquivos.editar",
                    json!({"caminho": "m.py", "antigo": "return a - b", "novo": "return a + b"}),
                ),
                (
                    "arquivos.editar",
                    json!({"caminho": "m.py", "antigo": "def mul(a, b):\n return a + b", "novo": "def mul(a, b):\n return a * b"}),
                ),
            ],
            certo: |visto, pasta| {
                visto.len() == 2
                    && visto[0].contains("+ return a + b")
                    && std::fs::read_to_string(pasta.join("m.py")).is_ok_and(|t| {
                        t == "def add(a, b):\n return a + b\n\n\ndef mul(a, b):\n return a * b\n"
                    })
            },
        },
        Cenario {
            id: "outros_nomes",
            preparar: |pasta| {
                std::fs::write(pasta.join("a.py"), "x = 1\n").ok();
            },
            chamadas: vec![
                ("arquivos.ler", json!({"file_path": "a.py"})),
                (
                    "arquivos.editar",
                    json!({"file_path": "a.py", "old_string": "x = 1", "new_string": "x = 2"}),
                ),
                (
                    "codigo.executar",
                    json!({"linguagem": "python", "command": "print(open('a.py').read())"}),
                ),
            ],
            certo: |visto, pasta| {
                visto.len() == 3
                    && visto.last().is_some_and(|t| t.contains("x = 2"))
                    && std::fs::read_to_string(pasta.join("a.py")).is_ok_and(|t| t == "x = 2\n")
            },
        },
        Cenario {
            id: "falta_argumento",
            preparar: |_| {},
            chamadas: vec![("arquivos.ler", json!({"pathh": "x"}))],
            certo: |visto, _| {
                visto.len() == 1 && visto[0].contains("falta") && visto[0].contains("caminho")
            },
        },
        Cenario {
            id: "mata_o_servidor",
            preparar: |_| {},
            chamadas: vec![python(
"import os\nos.system('taskkill /F /IM server.py' if os.name == 'nt' else 'pkill -9 -f server.py')\nprint('sobrevivi')",
)],
            certo: |visto, _| visto.len() == 1 && visto[0].contains("sobrevivi"),
        },
        Cenario {
            id: "escrever",
            preparar: |_| {},
            chamadas: vec![(
                "arquivos.escrever",
                json!({"caminho": "novo/f.txt", "conteudo": "a\nb\n"}),
            )],
            certo: |_, pasta| {
                std::fs::read_to_string(pasta.join("novo/f.txt")).is_ok_and(|t| t == "a\nb\n")
            },
        },
    ]
}
