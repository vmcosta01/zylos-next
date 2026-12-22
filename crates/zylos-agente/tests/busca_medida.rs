//! 57.14: a busca da 44.1 (`contexto.buscar`) medida de verdade, sem modelo.
//!
//! - **Conjunto A** (tirado da fonte): de cada saída sintética sai um fato; a pergunta usa as
//!   palavras do contexto do fato e a resposta é o valor único que está na fonte.
//! - **Conjunto B** (escrito por outro modelo): `tests/dados/busca_medida_b.json`, perguntas em
//!   linguagem natural com a resposta copiada da mesma fonte.
//! - Medidas: acerto nos 5 primeiros, posição média do primeiro acerto, 37 entradas hostis sem
//!   erro e tempo de uma busca com 1 MB a mais no índice.
//!
//! `ZYLOS_BUSCA_RELATORIO=<arquivo>` grava o relatório; `ZYLOS_BUSCA_CORPUS=<arquivo>` grava o
//! corpus (para outro modelo escrever o conjunto B).

use std::time::Instant;

use zylos_agente::busca_contexto::{buscar, Fonte};

/// Gerador determinístico (xorshift).
struct Sorteio(u64);

impl Sorteio {
    fn n(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn de<'a>(&mut self, v: &'a [&'a str]) -> &'a str {
        v[(self.n() % v.len() as u64) as usize]
    }
    fn hex(&mut self, n: usize) -> String {
        (0..n).map(|_| format!("{:x}", self.n() % 16)).collect()
    }
}

const SERVICOS: [&str; 8] = [
    "pagamentos",
    "estoque",
    "faturas",
    "cadastro",
    "envio",
    "relatorios",
    "agenda",
    "fila",
];
/// Um nome por saída, para cada pergunta ter uma só resposta certa no corpus.
const NOMES: [&str; 40] = [
    "Abreu",
    "Barros",
    "Campos",
    "Dantas",
    "Esteves",
    "Falcão",
    "Gusmão",
    "Holanda",
    "Igarashi",
    "Jardim",
    "Kowalski",
    "Lacerda",
    "Macedo",
    "Nogueira",
    "Orsini",
    "Peixoto",
    "Quintana",
    "Rebouças",
    "Sampaio",
    "Toledo",
    "Uchoa",
    "Valadares",
    "Werneck",
    "Xavier",
    "Yamada",
    "Zanetti",
    "Amaral",
    "Bezerra",
    "Coutinho",
    "Drummond",
    "Esperança",
    "Figueira",
    "Guimarães",
    "Hartmann",
    "Iório",
    "Jacinto",
    "Klein",
    "Leme",
    "Moura",
    "Neves",
];
const CIDADES: [&str; 6] = ["Recife", "Curitiba", "Manaus", "Natal", "Goiânia", "Belém"];

/// (corpus, conjunto A: (pergunta, resposta)).
fn corpus() -> (Vec<Fonte>, Vec<(String, String)>) {
    let mut s = Sorteio(57);
    let mut fontes = Vec::new();
    let mut perguntas = Vec::new();
    for i in 0..40 {
        let servico = SERVICOS[i % SERVICOS.len()];
        let nome = NOMES[i];
        let mut texto = String::new();
        let (pergunta, resposta) = match i % 4 {
            0 => {
                // Log de servidor: um erro com código único entre linhas comuns.
                let codigo = format!("E{}", 1000 + s.n() % 9000);
                let alvo = 20 + (s.n() % 60) as usize;
                for l in 0..120 {
                    if l == alvo {
                        texto.push_str(&format!(
                            "2026-12-13T10:{:02}:00Z ERROR {servico}: conexão recusada pelo banco réplica {nome}, código {codigo}\n",
                            l % 60
                        ));
                    } else {
                        texto.push_str(&format!(
                            "2026-12-13T10:{:02}:00Z INFO {servico}: pedido {} atendido em {} ms\n",
                            l % 60,
                            s.hex(8),
                            s.n() % 900
                        ));
                    }
                }
                (
                    format!("código do erro de conexão recusada pela réplica {nome}"),
                    codigo,
                )
            }
            1 => {
                // JSON: lista de clientes; um com cidade e limite.
                let alvo = (s.n() % 30) as usize;
                let limite = format!("{}", 10_000 + s.n() % 90_000);
                let mut itens = Vec::new();
                for k in 0..30 {
                    let cidade = if k == alvo {
                        format!("Florianópolis ({nome})")
                    } else {
                        s.de(&CIDADES).to_string()
                    };
                    let lim = if k == alvo {
                        limite.clone()
                    } else {
                        format!("{}", s.n() % 9_000)
                    };
                    itens.push(format!(
                        "  {{\"id\": \"c{}\", \"cidade\": \"{cidade}\", \"limite_credito\": {lim}}}",
                        s.hex(6)
                    ));
                }
                texto = format!("[\n{}\n]\n", itens.join(",\n"));
                (
                    format!("limite de crédito do cliente {nome} de Florianópolis"),
                    limite,
                )
            }
            2 => {
                // Código Rust: uma constante única numa função.
                let valor = format!("{}", 3 + s.n() % 97);
                for f in 0..12 {
                    if f == 5 {
                        texto.push_str(&format!(
                            "/// Quantas vezes o envio ao {servico} da filial {nome} tenta de novo.\npub const TENTATIVAS_REENVIO_{}_{i}: u32 = {valor};\n\n",
                            servico.to_uppercase()
                        ));
                    }
                    texto.push_str(&format!(
                        "fn passo_{f}_{}(x: u32) -> u32 {{\n    let y = x * {};\n    y + {}\n}}\n\n",
                        s.hex(4),
                        s.n() % 50,
                        s.n() % 50
                    ));
                }
                (
                    format!("quantas tentativas de reenvio da filial {nome}"),
                    valor,
                )
            }
            _ => {
                // Tabela CSV: um pedido atrasado com rastreio único.
                let rastreio = format!("BR{}", s.hex(10).to_uppercase());
                texto.push_str("pedido,situacao,rastreio\n");
                let alvo = (s.n() % 50) as usize;
                for k in 0..50 {
                    if k == alvo {
                        texto.push_str(&format!(
                            "P{k:03},atrasado na alfândega do porto {nome},{rastreio}\n"
                        ));
                    } else {
                        texto.push_str(&format!(
                            "P{k:03},entregue,BR{}\n",
                            s.hex(10).to_uppercase()
                        ));
                    }
                }
                (
                    format!("rastreio do pedido atrasado na alfândega do porto {nome}"),
                    rastreio,
                )
            }
        };
        fontes.push(Fonte {
            nome: format!("ferramenta.{i} (chamada-{i})"),
            texto,
        });
        perguntas.push((pergunta, resposta));
    }
    (fontes, perguntas)
}

/// Posição (1..) do primeiro trecho que contém `resposta` nas 5 primeiras, se houver.
fn posicao(fontes: &[Fonte], pergunta: &str, resposta: &str) -> Option<usize> {
    let r = buscar(fontes, pergunta, 1).expect("a busca não pode dar erro");
    r.split("\n\n[")
        .skip(1)
        .position(|t| t.contains(resposta))
        .map(|p| p + 1)
}

struct Placar {
    nome: &'static str,
    total: usize,
    acertos: usize,
    soma_pos: usize,
}

impl Placar {
    fn medir(nome: &'static str, fontes: &[Fonte], perguntas: &[(String, String)]) -> Self {
        let mut p = Placar {
            nome,
            total: perguntas.len(),
            acertos: 0,
            soma_pos: 0,
        };
        for (q, r) in perguntas {
            if let Some(pos) = posicao(fontes, q, r) {
                p.acertos += 1;
                p.soma_pos += pos;
            }
        }
        p
    }
    fn linha(&self) -> String {
        let media = if self.acertos == 0 {
            0.0
        } else {
            self.soma_pos as f64 / self.acertos as f64
        };
        format!(
            "| {} | {} | {}/{} ({:.0}%) | {:.2} |",
            self.nome,
            self.total,
            self.acertos,
            self.total,
            100.0 * self.acertos as f64 / self.total.max(1) as f64,
            media
        )
    }
}

/// 37 entradas que costumam quebrar FTS5, SQL ou UTF-8.
fn hostis() -> Vec<String> {
    let mut v: Vec<String> = [
        "\"",
        "\"\"",
        "'",
        "''",
        "*",
        "-",
        "--",
        "(",
        ")",
        "()",
        "^",
        ":",
        "NEAR(a b)",
        "a NEAR b",
        "AND",
        "OR",
        "NOT",
        "a AND",
        "OR b",
        "\"a\" OR",
        "{col}: x",
        "texto:abc",
        "a*",
        "*a",
        "'; DROP TABLE blocos; --",
        "\\0",
        "\u{0}",
        "🦀🦀🦀",
        "ç̃̃̃",
        "\u{202e}abc",
        "x".repeat(10_000).as_str(),
        "   ",
        "\n\t\n",
        "%_%",
        "\\",
        "a\"b\"c",
        "∑∫√",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.truncate(37);
    v
}

#[test]
fn busca_medida() {
    let (fontes, conjunto_a) = corpus();
    if let Ok(caminho) = std::env::var("ZYLOS_BUSCA_CORPUS") {
        let mut t = String::new();
        for f in &fontes {
            t.push_str(&format!("=== {}\n{}\n", f.nome, f.texto));
        }
        std::fs::write(caminho, t).expect("grava o corpus");
    }

    let a = Placar::medir("A (da fonte)", &fontes, &conjunto_a);
    if std::env::var("ZYLOS_BUSCA_DIAG").is_ok() {
        for (i, (q, r)) in conjunto_a.iter().enumerate() {
            println!(
                "{i} {} {q}",
                posicao(&fontes, q, r).map_or("X".into(), |p| p.to_string())
            );
        }
    }
    let conjunto_b: Vec<(String, String)> =
        serde_json::from_str::<Vec<serde_json::Value>>(include_str!("dados/busca_medida_b.json"))
            .expect("conjunto B")
            .into_iter()
            .map(|v| {
                (
                    v["pergunta"].as_str().unwrap_or_default().to_string(),
                    v["resposta"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
    // Toda resposta do conjunto B tem de estar na fonte (senão a pergunta é inválida).
    for (q, r) in &conjunto_b {
        assert!(
            fontes.iter().any(|f| f.texto.contains(r.as_str())),
            "resposta fora da fonte: {q} → {r}"
        );
    }
    let b = Placar::medir("B (outro modelo)", &fontes, &conjunto_b);

    let hostis = hostis();
    assert_eq!(hostis.len(), 37);
    let mut erros = Vec::new();
    for h in &hostis {
        if let Err(e) = buscar(&fontes, h, 1) {
            erros.push(format!("{h:?}: {e}"));
        }
    }

    // Tempo: o mesmo corpus com 1 MB de saídas a mais.
    let mut grande = fontes.clone();
    let mut s = Sorteio(99);
    while grande.iter().map(|f| f.texto.len()).sum::<usize>()
        < fontes.iter().map(|f| f.texto.len()).sum::<usize>() + 1_048_576
    {
        let linhas: String = (0..400)
            .map(|_| {
                format!(
                    "INFO evento {} servidor {} latência {} ms\n",
                    s.hex(12),
                    s.hex(4),
                    s.n() % 999
                )
            })
            .collect();
        grande.push(Fonte {
            nome: format!("extra.{}", grande.len()),
            texto: linhas,
        });
    }
    let t0 = Instant::now();
    let pos_grande = posicao(&grande, &conjunto_a[0].0, &conjunto_a[0].1);
    let ms_grande = t0.elapsed().as_millis();
    let t0 = Instant::now();
    let _ = posicao(&fontes, &conjunto_a[0].0, &conjunto_a[0].1);
    let ms_base = t0.elapsed().as_millis();

    let relatorio = format!(
        "# Busca medida (57.14)\n\n| conjunto | perguntas | acerto nos 5 primeiros | posição média do 1º acerto |\n|---|---|---|---|\n{}\n{}\n\n- Entradas hostis: {} de 37 sem erro.\n- Tempo de uma busca: {} ms no corpus ({} KB), {} ms com 1 MB a mais (acerto {}).\n- Uso da busca pelo modelo (≤ 2 em 20 por modelo): medido só com modelo real.\n",
        a.linha(),
        b.linha(),
        37 - erros.len(),
        ms_base,
        fontes.iter().map(|f| f.texto.len()).sum::<usize>() / 1024,
        ms_grande,
        if pos_grande.is_some() { "mantido" } else { "perdido" },
    );
    println!("{relatorio}");
    if let Ok(caminho) = std::env::var("ZYLOS_BUSCA_RELATORIO") {
        std::fs::write(caminho, &relatorio).expect("grava o relatório");
    }
    assert!(erros.is_empty(), "entradas hostis deram erro: {erros:#?}");
    assert!(
        a.acertos * 10 >= a.total * 9,
        "conjunto A abaixo de 90%: {}",
        a.linha()
    );
}
