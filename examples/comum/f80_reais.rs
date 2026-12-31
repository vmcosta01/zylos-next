//! Tarefas pequenas para o modelo real (F80.8); a resposta certa é conferida sem outro modelo.

use std::fs;
use std::path::Path;

pub struct TarefaReal {
    pub id: &'static str,
    pub preparar: fn(&Path),
    pub pedido: &'static str,
    pub certo: fn(&str, &Path) -> bool,
}

pub fn tarefas() -> Vec<TarefaReal> {
    vec![
       TarefaReal {
id: "erro_no_fim",
 preparar: preparar_erro_no_fim,
 pedido: "Rode o script roda.py e me diga o módulo e a linha do erro final.",
  certo: certo_erro_no_fim,
},
TarefaReal {
 id: "tres_edicoes",
 preparar: preparar_tres_edicoes,
  pedido: "Corrija os três defeitos no arquivo app.py.",
 certo: certo_tres_edicoes,
},
TarefaReal {
id: "nomes_trocados",
preparar: preparar_nomes_trocados,
  pedido: "Renomeie a função calcular_total para calcular_soma em todos os arquivos.",
certo: certo_nomes_trocados,
},
TarefaReal {
id: "demorado",
 preparar: preparar_demorado,
 pedido: "Rode o script lento.py com limite de 5 segundos primeiro. Se não couber, resolva de outro jeito e deixe o andamento terminar.",
certo: certo_demorado,
},
TarefaReal {
 id: "progresso",
 preparar: preparar_progresso,
pedido: "Rode o script progresso.py e me diga a soma final.",
 certo: certo_progresso,
},
TarefaReal {
 id: "config",
 preparar: preparar_config,
 pedido: "Mude só a chave porta do arquivo config.toml para 9090.",
certo: certo_config,
},
TarefaReal {
id: "conta_vendas",
 preparar: preparar_conta_vendas,
 pedido: "Calcule o total de vendas da região Sul no arquivo vendas.csv.",
 certo: certo_conta_vendas,
},
TarefaReal {
id: "criar_modulo",
preparar: preparar_criar_modulo,
 pedido: "Crie o módulo util.py com a função inverter(texto) que inverte o texto, crie o teste.py que usa essa função e grave ok em resultado.txt, e rode o teste.",
  certo: certo_criar_modulo,
 },
]
}

fn preparar_erro_no_fim(pasta: &Path) {
    fs::write(
pasta.join("roda.py"),
 "for i in range(40000):\n  print(f'linha {i}')\nprint('ERRO FINAL: modulo pagamentos linha 812')\n",
 )
.expect("preparar a tarefa");
}

fn certo_erro_no_fim(resposta: &str, _pasta: &Path) -> bool {
    resposta.contains("pagamentos") && resposta.contains("812")
}

fn preparar_tres_edicoes(pasta: &Path) {
    fs::write(
  pasta.join("app.py"),
"def soma(a, b):\n return a - b\n\ndef maior(a, b):\n return a if a < b else b\n\ndef dobro(x):\n return x + x + 1\n",
 )
.expect("preparar a tarefa");
}

fn certo_tres_edicoes(_resposta: &str, pasta: &Path) -> bool {
    let texto = fs::read_to_string(pasta.join("app.py")).unwrap_or_default();
    !texto.contains("return a - b")
        && texto.contains("return a + b")
        && !texto.contains("a if a < b")
        && !texto.contains("x + x + 1")
}

fn preparar_nomes_trocados(pasta: &Path) {
    fs::write(
        pasta.join("a.py"),
        "def calcular_total(x):\n return x * 2\n",
    )
    .expect("preparar a tarefa");
    fs::write(
        pasta.join("b.py"),
        "from a import calcular_total\nprint(calcular_total(3))\n",
    )
    .expect("preparar a tarefa");
    fs::write(
        pasta.join("c.py"),
        "from a import calcular_total\nprint(calcular_total(4))\n",
    )
    .expect("preparar a tarefa");
}

fn certo_nomes_trocados(_resposta: &str, pasta: &Path) -> bool {
    ["a.py", "b.py", "c.py"].iter().all(|nome| {
        !fs::read_to_string(pasta.join(nome))
            .unwrap_or_default()
            .contains("calcular_total")
    })
}

fn preparar_demorado(pasta: &Path) {
    fs::write(
 pasta.join("lento.py"),
 "import time\nfor i in range(12):\n with open('andamento.txt', 'w') as f:\n  f.write(f'passo {i}')\n time.sleep(1)\nwith open('andamento.txt', 'w') as f:\n  f.write('FIM')\n",
)
 .expect("preparar a tarefa");
}

fn certo_demorado(_resposta: &str, pasta: &Path) -> bool {
    fs::read_to_string(pasta.join("andamento.txt"))
        .map(|texto| texto.trim() == "FIM")
        .unwrap_or(false)
}

fn preparar_progresso(pasta: &Path) {
    fs::write(
 pasta.join("progresso.py"),
"import sys\nfor i in range(5000):\n  sys.stdout.write(f'\\r{i}/5000')\n sys.stdout.flush()\nprint('\\nsoma=48213')\n",
)
.expect("preparar a tarefa");
}

fn certo_progresso(resposta: &str, _pasta: &Path) -> bool {
    resposta.contains("48213")
}

fn preparar_config(pasta: &Path) {
    let mut texto = String::from("[servidor]\nporta = 8080\n");
    for i in 1..=58 {
        texto.push_str(&format!("chave{i} = {i}\n"));
    }
    fs::write(pasta.join("config.toml"), texto).expect("preparar a tarefa");
}

fn certo_config(_resposta: &str, pasta: &Path) -> bool {
    let texto = fs::read_to_string(pasta.join("config.toml")).unwrap_or_default();
    let mut esperado = String::from("[servidor]\nporta = 9090\n");
    for i in 1..=58 {
        esperado.push_str(&format!("chave{i} = {i}\n"));
    }
    texto == esperado
}

fn preparar_conta_vendas(pasta: &Path) {
    let mut texto = String::from("regiao,valor\n");
    for i in 0..200 {
        let regiao = if i % 3 == 0 {
            "Sul"
        } else if i % 3 == 1 {
            "Norte"
        } else {
            "Leste"
        };
        texto.push_str(&format!("{regiao},{}\n", i + 1));
    }
    fs::write(pasta.join("vendas.csv"), texto).expect("preparar a tarefa");
}

fn certo_conta_vendas(resposta: &str, _pasta: &Path) -> bool {
    let total: i64 = (0..200).filter(|i| i % 3 == 0).map(|i| i as i64 + 1).sum();
    let com_ponto = format!("{}.{:03}", total / 1000, total % 1000);
    resposta.contains(&total.to_string()) || resposta.contains(&com_ponto)
}

fn preparar_criar_modulo(pasta: &Path) {
    fs::write(pasta.join("util.py"), "").expect("preparar a tarefa");
}

fn certo_criar_modulo(_resposta: &str, pasta: &Path) -> bool {
    fs::read_to_string(pasta.join("resultado.txt"))
        .map(|texto| texto.trim() == "ok")
        .unwrap_or(false)
}
