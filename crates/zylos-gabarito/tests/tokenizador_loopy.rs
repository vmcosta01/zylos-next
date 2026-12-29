//! Tokenizador do motor contra o do loopy (gabarito), num GGUF pequeno com o
//! BPE de bytes e o divisor do Qwen4: os mesmos ids, ida e volta.

use loopy_gguf::{gpt2_bytes_to_unicode, GgufArray, GgufBuilder, GgufFile, Tokenizer};
use std::collections::HashMap;
use std::io::Cursor;
use zylos_motor::gguf::Gguf;
use zylos_motor::tokenizador::Tokenizador;

const TEXTOS: &[&str] = &[
    "Olá, mundo! O juiz decidiu em 29/12/2026 que o réu deve pagar R$ 1.234,56.",
    "Art. 5º, § 2º — ninguém será obrigado a fazer algo senão em virtude de lei.",
    "fn main() {\n    let x = vec![1, 2, 3];\r\n\tprintln!(\"{x:?}\");\n}\n",
    "it's we're they've I'm you'll he'd DON'T IT'S",
    "espaços   no meio  e no fim   ",
    "\n\n\n  linha depois de linhas\n \n",
    "e\u{301} cafe\u{301} ação coração pão",
    "中文测试，日本語のテスト、한국어 테스트",
    "emoji 😀👍🏽 e símbolos ∑∫√ ≠ ≤ ≥",
    "<|im_start|>user\nOi<|im_end|>\n<|im_start|>assistant\n<think>\n</think>\nOlá<|im_end|>",
    "<|im_start|<|im_end|>> meio <|im_endx",
    "números ١٢٣ ⅫⅢ ²³ 3.14159 0x1F",
    "  - item\n  * outro\n> citação",
    "",
    " ",
    "\t\t",
    "linha\rsolta e\r\nmais",
    "a \n \nb don'T WE'Re !hello",
];

const ESPECIAIS: &[&str] = &[
    "<|endoftext|>",
    "<|im_start|>",
    "<|im_end|>",
    "<think>",
    "</think>",
];

/// Vocabulário de bytes, fusões aprendidas nos próprios textos (sem respeitar
/// os pedaços do divisor, para que a divisão faça diferença) e alguns tokens
/// inteiros que só o atalho de pedaço inteiro alcança.
fn montar_gguf() -> Vec<u8> {
    let mut tokens: Vec<String> = (0..=255u8).map(|b| gpt2_bytes_to_unicode(&[b])).collect();
    let mut tipos = vec![1i32; tokens.len()];
    let mut palavras: Vec<Vec<String>> = TEXTOS
        .iter()
        .map(|t| {
            gpt2_bytes_to_unicode(t.as_bytes())
                .chars()
                .map(String::from)
                .collect()
        })
        .collect();
    let mut fusoes = Vec::new();
    for _ in 0..400 {
        let mut contagem: HashMap<(String, String), usize> = HashMap::new();
        for p in &palavras {
            for par in p.windows(2) {
                *contagem
                    .entry((par[0].clone(), par[1].clone()))
                    .or_default() += 1;
            }
        }
        let Some(((a, b), n)) = contagem
            .into_iter()
            .max_by(|x, y| x.1.cmp(&y.1).then_with(|| y.0.cmp(&x.0)))
        else {
            break;
        };
        if n < 2 {
            break;
        }
        let junto = format!("{a}{b}");
        if !tokens.contains(&junto) {
            tokens.push(junto.clone());
            tipos.push(1);
        }
        fusoes.push(format!("{a} {b}"));
        for p in &mut palavras {
            let mut nova = Vec::with_capacity(p.len());
            let mut i = 0;
            while i < p.len() {
                if i + 1 < p.len() && p[i] == a && p[i + 1] == b {
                    nova.push(junto.clone());
                    i += 2;
                } else {
                    nova.push(p[i].clone());
                    i += 1;
                }
            }
            *p = nova;
        }
    }
    for inteiro in [" mundo", "coração", " pagar", "ninguém"] {
        tokens.push(gpt2_bytes_to_unicode(inteiro.as_bytes()));
        tipos.push(1);
    }
    let eos = tokens.len() as u32;
    for e in ESPECIAIS {
        tokens.push((*e).to_string());
        tipos.push(3);
    }
    GgufBuilder::new()
        .kv_str("general.architecture", "qwen4")
        .kv_str("tokenizer.ggml.model", "gpt2")
        .kv_str("tokenizer.ggml.pre", "qwen4")
        .kv_array("tokenizer.ggml.tokens", GgufArray::String(tokens))
        .kv_array("tokenizer.ggml.token_type", GgufArray::I32(tipos))
        .kv_array("tokenizer.ggml.merges", GgufArray::String(fusoes))
        .kv_u32("tokenizer.ggml.eos_token_id", eos)
        .kv_u32("tokenizer.ggml.padding_token_id", eos)
        .kv_bool("tokenizer.ggml.add_bos_token", false)
        .build()
}

#[test]
fn mesmos_ids_do_loopy_com_e_sem_tokens_especiais() {
    let bytes = montar_gguf();
    let gabarito = Tokenizer::from_gguf(&GgufFile::from_bytes(bytes.clone()).unwrap()).unwrap();
    let nosso = Tokenizador::do_gguf(&Gguf::ler(&mut Cursor::new(bytes)).unwrap()).unwrap();
    assert_eq!(nosso.vocabulario(), gabarito.vocab_size());
    assert_eq!(nosso.eos(), gabarito.eos_token_id());
    let mut total = 0usize;
    for texto in TEXTOS {
        for especiais in [true, false] {
            let esperado = gabarito
                .encode_with_options(texto, false, especiais)
                .unwrap();
            let obtido = nosso.codificar(texto, especiais).unwrap();
            assert_eq!(obtido, esperado, "{texto:?} (especiais: {especiais})");
            total += obtido.len();
            assert_eq!(
                nosso.decodificar(&obtido, false),
                *texto,
                "volta de {texto:?}"
            );
            assert_eq!(
                nosso.decodificar(&obtido, true),
                gabarito.decode(&obtido, true).unwrap(),
                "volta sem especiais de {texto:?}"
            );
        }
    }
    // As fusões e o atalho de pedaço inteiro foram usados de verdade.
    let bytes_totais: usize = TEXTOS.iter().map(|t| t.len()).sum::<usize>() * 2;
    assert!(
        total < bytes_totais * 4 / 5,
        "{total} ids para {bytes_totais} bytes"
    );
    let mundo = nosso.id(&gpt2_bytes_to_unicode(b" mundo")).unwrap();
    assert!(nosso
        .codificar("Olá, mundo!", true)
        .unwrap()
        .contains(&mundo));
}
