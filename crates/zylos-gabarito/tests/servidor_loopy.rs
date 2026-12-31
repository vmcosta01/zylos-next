//! Servidor do motor de ponta a ponta no mini-Qwen4 do loopy: o tokenizador
//! do arquivo bate com o do loopy, e uma conversa enviada por HTTP volta no
//! formato do llama-server com as mesmas palavras de um laço feito à mão.

use loopy_gguf::{build_mini_qwen4_gguf, GgufFile, MiniQwen4Spec, Tokenizer};
use serde_json::{json, Value};
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::guarda::Guarda;
use zylos_motor::http;
use zylos_motor::montagem::montar;
use zylos_motor::servidor::{
    codificar_conversa, responder, ErroServidor, FontePle, Gerador, GeradorTronco, Limites,
    Mensagem, PedidoChat,
};
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::{passo, EstadoMotor};

fn abrir() -> (Vec<u8>, ConfigQwen4, Tokenizador) {
    let bytes = build_mini_qwen4_gguf(&MiniQwen4Spec::default());
    let leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
    let config = ConfigQwen4::do_gguf(leitor.gguf()).unwrap();
    let tok = Tokenizador::do_gguf(leitor.gguf()).unwrap();
    (bytes, config, tok)
}

#[test]
fn tokenizador_do_mini_qwen4_bate_com_o_loopy() {
    let (bytes, _, tok) = abrir();
    let gabarito = Tokenizer::from_gguf(&GgufFile::from_bytes(bytes).unwrap()).unwrap();
    assert_eq!(tok.vocabulario(), gabarito.vocab_size());
    for texto in [
        "Olá, mundo!",
        "<|im_start|>user\nOi 123<|im_end|>\n",
        "  fn x() {}\n",
        "ação é 😀",
    ] {
        assert_eq!(
            tok.codificar(texto, true).unwrap(),
            gabarito.encode(texto, false).unwrap(),
            "{texto:?}"
        );
    }
}

fn post(porta: u16, caminho: &str, corpo: &Value) -> (u16, Value) {
    let (codigo, corpo) = post_cru(porta, caminho, corpo);
    (codigo, serde_json::from_str(&corpo).unwrap())
}

fn post_cru(porta: u16, caminho: &str, corpo: &Value) -> (u16, String) {
    let mut c = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    let texto = corpo.to_string();
    write!(
        c,
        "POST {caminho} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{texto}",
        texto.len()
    )
    .unwrap();
    let mut resposta = String::new();
    c.read_to_string(&mut resposta).unwrap();
    let codigo: u16 = resposta[9..12].parse().unwrap();
    let (_, corpo) = resposta.split_once("\r\n\r\n").unwrap();
    (codigo, corpo.to_string())
}

#[test]
fn conversa_por_http_da_as_mesmas_palavras_do_laco_feito_a_mao() {
    let (bytes, config, tok) = abrir();
    let ple = vec![0.25f32; config.ple_dim];
    let mensagens = vec![Mensagem {
        role: "user".into(),
        content: "Oi, tudo bem?".into(),
        reasoning_content: None,
    }];

    // Laço feito à mão: a mais provável a cada passo, 6 palavras.
    let m = montar(
        &mut Leitor::novo(Cursor::new(bytes.clone())).unwrap(),
        &config,
    )
    .unwrap();
    let mut e = EstadoMotor::novo(&m);
    let prompt = codificar_conversa(&tok, &mensagens, false).unwrap();
    let mut logits = Vec::new();
    for (pos, &t) in prompt.iter().enumerate() {
        logits = passo(&m, &mut e, t as usize, pos, Some(&ple))
            .unwrap()
            .logits;
    }
    let fim = tok.id("<|im_end|>");
    let mut esperado = Vec::new();
    for k in 0..6 {
        let id = (0..logits.len())
            .max_by(|&a, &b| logits[a].total_cmp(&logits[b]).then(b.cmp(&a)))
            .unwrap() as u32;
        if id == tok.eos() || Some(id) == fim {
            break;
        }
        esperado.push(id);
        logits = passo(&m, &mut e, id as usize, prompt.len() + k, Some(&ple))
            .unwrap()
            .logits;
    }

    assert!(
        !esperado.is_empty(),
        "o mini-Qwen4 parou na primeira palavra"
    );
    // O mesmo pelo servidor.
    let modelo = montar(&mut Leitor::novo(Cursor::new(bytes)).unwrap(), &config).unwrap();
    let escuta = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let atendente = std::thread::spawn(move || {
        let mut gerador = GeradorTronco::novo(modelo, FontePle::Constante(ple), 0).unwrap();
        let mut atendidos = 0;
        http::servir(&escuta, &mut gerador, &tok, &Limites::default(), || {
            atendidos += 1;
            atendidos == 5
        })
        .unwrap();
        tok
    });

    let pedido = json!({
        "messages": [{"role": "user", "content": "Oi, tudo bem?"}],
        "max_tokens": 6,
        "temperature": 0,
        "logprobs": true,
        "top_logprobs": 3,
        "enable_thinking": false,
    });
    let (codigo, r) = post(porta, "/v1/chat/completions", &pedido);
    assert_eq!(codigo, 200, "{r}");
    let conteudo = r["choices"][0]["logprobs"]["content"].as_array().unwrap();
    let ids: Vec<u32> = conteudo
        .iter()
        .map(|c| c["id"].as_u64().unwrap() as u32)
        .collect();
    assert_eq!(ids, esperado);
    for c in conteudo {
        let alternativas = c["top_logprobs"].as_array().unwrap();
        assert_eq!(alternativas.len(), 3);
        // Na escolha gulosa, a palavra escolhida é a primeira alternativa.
        assert_eq!(alternativas[0]["id"], c["id"]);
        assert!(c["logprob"].as_f64().unwrap() <= 0.0);
    }
    let t = &r["timings"];
    assert_eq!(t["prompt_n"].as_u64().unwrap() as usize, prompt.len());
    assert_eq!(t["predicted_n"].as_u64().unwrap() as usize, esperado.len());
    assert!(t["predicted_ms"].as_f64().unwrap() >= 0.0);
    assert_eq!(t["draft_n"], 0);
    assert_eq!(t["draft_n_accepted"], 0);
    assert_eq!(
        r["usage"]["completion_tokens"].as_u64().unwrap() as usize,
        esperado.len()
    );

    // A mesma conversa de novo dá o mesmo texto (o estado é zerado).
    let (_, r2) = post(porta, "/chat/completions", &pedido);
    assert_eq!(r2["choices"][0]["message"], r["choices"][0]["message"]);
    // Aos pedaços, a soma é a mesma resposta, e o fim traz o motivo e as medidas.
    let mut em_fluxo = pedido.clone();
    em_fluxo["stream"] = true.into();
    em_fluxo["logprobs"] = false.into();
    let (codigo, cru) = post_cru(porta, "/v1/chat/completions", &em_fluxo);
    assert_eq!(codigo, 200, "{cru}");
    let mut eventos: Vec<&str> = cru
        .split_terminator("\n\n")
        .map(|e| e.strip_prefix("data: ").unwrap())
        .collect();
    assert_eq!(eventos.pop(), Some("[DONE]"));
    let eventos: Vec<Value> = eventos
        .iter()
        .map(|e| serde_json::from_str(e).unwrap())
        .collect();
    let soma: String = eventos
        .iter()
        .filter_map(|e| e["choices"][0]["delta"]["content"].as_str())
        .collect();
    assert_eq!(soma, r["choices"][0]["message"]["content"]);
    let fim = eventos.last().unwrap();
    assert_eq!(
        fim["choices"][0]["finish_reason"],
        r["choices"][0]["finish_reason"]
    );
    assert_eq!(fim["usage"], r["usage"]);
    // Pedido ruim é 400, rota desconhecida é 404, e o servidor continua de pé.
    let (codigo, _) = post(porta, "/v1/chat/completions", &json!({"messages": []}));
    assert_eq!(codigo, 400);
    let (codigo, _) = post(porta, "/v1/outra", &json!({}));
    assert_eq!(codigo, 404);
    atendente.join().unwrap();
}

/// O começo já lido volta na conversa seguinte do mesmo dono, com a resposta idêntica à de
/// ler tudo; nunca passa para outro dono nem para pedido sem dono, e `/esquecer` o apaga.
#[test]
fn comeco_lido_so_serve_ao_mesmo_dono_e_nao_muda_a_resposta() {
    let (bytes, config, tok) = abrir();
    let novo = |teto| {
        let modelo = montar(
            &mut Leitor::novo(Cursor::new(bytes.clone())).unwrap(),
            &config,
        )
        .unwrap();
        let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
        GeradorTronco::novo(modelo, ple, teto).unwrap()
    };
    let mut com_cache = novo(usize::MAX);
    let mut sem_cache = novo(0);
    let limites = Limites::default();
    let post = |caminho: &str, corpo: Value| http::PedidoHttp {
        metodo: "POST".into(),
        caminho: caminho.into(),
        corpo: corpo.to_string().into_bytes(),
    };
    let chat = |dono: Option<&str>| {
        post(
            "/v1/chat/completions",
            json!({
                "messages": [
                    {"role": "system", "content": "Responda em português, com calma, sem inventar."},
                    {"role": "user", "content": "Oi, tudo bem?"},
                ],
                "max_tokens": 3,
                "temperature": 0,
                "logprobs": true,
                "top_logprobs": 5,
                "user": dono,
            }),
        )
    };
    let (_, tudo) = http::atender(&chat(Some("ana")), &mut sem_cache, &tok, &limites);
    assert_eq!(tudo["timings"]["cache_n"], 0);
    // Pede, confere a resposta com a de ler tudo e devolve quantas palavras vieram do cache.
    let mut pedir = |dono: Option<&str>| {
        let (codigo, r) = http::atender(&chat(dono), &mut com_cache, &tok, &limites);
        assert_eq!(codigo, 200, "{r}");
        assert_eq!(r["choices"], tudo["choices"]);
        let t = &r["timings"];
        let do_cache = t["cache_n"].as_u64().unwrap();
        assert_eq!(
            do_cache + t["prompt_n"].as_u64().unwrap(),
            r["usage"]["prompt_tokens"].as_u64().unwrap()
        );
        do_cache
    };
    assert_eq!(pedir(Some("ana")), 0);
    assert!(pedir(Some("ana")) >= 64);
    // Outro dono e pedido sem dono leem tudo, mesmo com o texto igual.
    assert_eq!(pedir(Some("bia")), 0);
    assert_eq!(pedir(None), 0);
    assert_eq!(pedir(Some("")), 0);
    assert_eq!(pedir(None), 0);
    let esquecer = post("/esquecer", json!({ "user": "ana" }));
    let (codigo, _) = http::atender(&esquecer, &mut com_cache, &tok, &limites);
    assert_eq!(codigo, 200);
    let mut pedir = |dono: &str| {
        let (_, r) = http::atender(&chat(Some(dono)), &mut com_cache, &tok, &limites);
        r["timings"]["cache_n"].as_u64().unwrap()
    };
    assert_eq!(pedir("ana"), 0);
    assert!(pedir("bia") >= 64);
}

/// A segunda pergunta de uma conversa só lê o que veio depois da primeira resposta, com o
/// mesmo resultado de ler tudo.
#[test]
fn segunda_pergunta_nao_rele_a_primeira_resposta() {
    let (bytes, config, tok) = abrir();
    let novo = |teto| {
        let modelo = montar(
            &mut Leitor::novo(Cursor::new(bytes.clone())).unwrap(),
            &config,
        )
        .unwrap();
        let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
        GeradorTronco::novo(modelo, ple, teto).unwrap()
    };
    let (mut com_cache, mut sem_cache) = (novo(usize::MAX), novo(0));
    let mut conversa = tok.codificar("Oi, tudo bem?", false).unwrap();
    com_cache.comecar(Some("ana"), &conversa).unwrap();
    for palavra in tok.codificar("Tudo certo.", false).unwrap() {
        com_cache.avancar(palavra).unwrap();
        conversa.push(palavra);
    }
    com_cache.terminar("ana", None);
    let ate_a_resposta = conversa.len();
    conversa.extend(tok.codificar("E você?", false).unwrap());
    let logits = com_cache.comecar(Some("ana"), &conversa).unwrap();
    assert_eq!(com_cache.reaproveitadas(), ate_a_resposta);
    assert_eq!(logits, sem_cache.comecar(Some("ana"), &conversa).unwrap());
}

/// A conversa com nome vai para o SSD quando sai da RAM ou quando o motor descansa, volta
/// de lá na pergunta seguinte, e `/esquecer` a apaga.
#[test]
fn conversa_vai_para_o_ssd_ao_sair_da_ram_e_volta_de_la() {
    let (bytes, config, tok) = abrir();
    let pasta = std::env::temp_dir().join(format!("zylos-guarda-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    let novo = |teto: usize, pasta: Option<&std::path::Path>| {
        let modelo = montar(
            &mut Leitor::novo(Cursor::new(bytes.clone())).unwrap(),
            &config,
        )
        .unwrap();
        let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
        let gerador = GeradorTronco::novo(modelo, ple, teto).unwrap();
        match pasta {
            Some(p) => {
                gerador.com_guarda(Guarda::abrir(p, "mini".into(), u64::MAX, 1 << 30).unwrap())
            }
            None => gerador,
        }
    };
    let gravados = |g: &GeradorTronco| g.conversas_no_ssd()["gravados_hoje"].as_u64().unwrap();
    let texto = |t: &str| tok.codificar(t, false).unwrap();
    let primeira = texto("Oi, tudo bem?");
    let segunda = [primeira.clone(), texto(" Tudo certo.")].concat();

    // Com a RAM folgada, só descansar grava, e uma vez só.
    let mut g = novo(usize::MAX, Some(&pasta));
    for conversa in [None, Some("c1")] {
        g.comecar(Some("ana"), &primeira).unwrap();
        g.terminar("ana", conversa);
        assert_eq!(gravados(&g), 0);
    }
    g.descansar();
    let um_ponto = gravados(&g);
    assert!(um_ponto > 0);
    g.descansar();
    assert_eq!(gravados(&g), um_ponto);
    drop(g);

    // Outro processo retoma do SSD; quem não é o dono, não.
    let mut g = novo(usize::MAX, Some(&pasta));
    g.comecar(Some("bia"), &segunda).unwrap();
    assert_eq!(g.reaproveitadas(), 0);
    let logits = g.comecar(Some("ana"), &segunda).unwrap();
    assert_eq!(g.reaproveitadas(), primeira.len());
    let certos = novo(0, None).comecar(None, &segunda).unwrap();
    let maior = certos.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    for (a, b) in logits.iter().zip(&certos) {
        assert!((a - b).abs() <= maior * 1e-2, "{a} e {b}");
    }
    g.esquecer("ana", Some("c1")).unwrap();
    g.comecar(Some("ana"), &segunda).unwrap();
    assert_eq!(g.reaproveitadas(), 0);
    drop(g);

    // Sem lugar na RAM, a conversa vai direto para o SSD.
    let mut g = novo(0, Some(&pasta));
    g.comecar(Some("ana"), &primeira).unwrap();
    g.terminar("ana", None);
    assert_eq!(gravados(&g), um_ponto);
    g.terminar("ana", Some("c2"));
    assert_eq!(gravados(&g), 2 * um_ponto);
    drop(g);
    std::fs::remove_dir_all(&pasta).unwrap();
}

/// Quem fecha a conexão no meio da resposta não deixa o motor escrevendo à toa.
#[test]
fn para_de_escrever_quando_ninguem_mais_espera() {
    let (_, _, tok) = abrir();
    struct Conta(usize, usize);
    impl Gerador for Conta {
        fn comecar(&mut self, _: Option<&str>, _: &[u32]) -> Result<Vec<f32>, ErroServidor> {
            self.avancar(0)
        }
        fn avancar(&mut self, _: u32) -> Result<Vec<f32>, ErroServidor> {
            self.0 += 1;
            let mut logits = vec![0.0; self.1];
            logits[usize::from(b'a')] = 1.0;
            Ok(logits)
        }
        fn esquecer(&mut self, _: &str, _: Option<&str>) -> Result<(), ErroServidor> {
            Ok(())
        }
    }
    let mut gerador = Conta(0, tok.vocabulario());
    let pedido: PedidoChat = serde_json::from_value(json!({
        "messages": [{"role": "user", "content": "Oi"}],
        "max_tokens": 50,
        "temperature": 0,
        "stream": true,
        "enable_thinking": false,
    }))
    .unwrap();
    let mut pedacos = 0;
    let mut enviar = |_: &Value| {
        pedacos += 1;
        if pedacos <= 3 {
            Ok(())
        } else {
            Err(std::io::Error::other("fechou"))
        }
    };
    responder(
        &mut gerador,
        &tok,
        &pedido,
        &Limites::default(),
        &mut enviar,
    )
    .unwrap();
    // A abertura e duas palavras saíram; a terceira falhou.
    assert_eq!(pedacos, 4);
    assert_eq!(gerador.0, 3);
}

/// Com o rascunho MTP ligado, o gerador devolve os mesmos logits a cada palavra, guarda o
/// mesmo fim de conversa e conta as propostas.
#[test]
fn rascunho_mtp_nao_muda_os_logits_nem_o_que_fica_guardado() {
    let (bytes, config, tok) = abrir();
    let novo = |rascunho: usize| {
        let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
        let modelo = montar(&mut leitor, &config).unwrap();
        let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
        let g = GeradorTronco::novo(modelo, ple, usize::MAX).unwrap();
        if rascunho == 0 {
            return g;
        }
        let mtp = zylos_motor::montagem::montar_mtp(&mut leitor, &config, None)
            .unwrap()
            .expect("o mini-Qwen4 tem camada MTP");
        g.com_rascunho(mtp, rascunho)
    };
    let (mut com, mut sem) = (novo(3), novo(0));
    let mut conversa = tok.codificar("Oi, tudo bem?", false).unwrap();
    let mut a = com.comecar(Some("ana"), &conversa).unwrap();
    let b = sem.comecar(Some("ana"), &conversa).unwrap();
    assert_eq!(a, b);
    for i in 0..12 {
        // Ora a maior (o rascunho costuma acertar), ora outra (erra).
        let maior = zylos_motor::especular::maior(&a);
        let palavra = if i % 4 == 3 {
            (maior + 5) % a.len()
        } else {
            maior
        } as u32;
        conversa.push(palavra);
        a = com.avancar(palavra).unwrap();
        assert_eq!(a, sem.avancar(palavra).unwrap(), "palavra {i}");
    }
    let (propostas, aceitas) = com.rascunho();
    assert!(propostas > 0 && aceitas <= propostas);
    // Fecha no meio de propostas abertas: o que fica guardado é igual.
    com.terminar("ana", None);
    sem.terminar("ana", None);
    conversa.extend(tok.codificar("E você?", false).unwrap());
    let a = com.comecar(Some("ana"), &conversa).unwrap();
    assert_eq!(a, sem.comecar(Some("ana"), &conversa).unwrap());
    assert_eq!(com.reaproveitadas(), sem.reaproveitadas());
}

/// Com o rascunho por repetição, o gerador devolve os mesmos logits num texto que se
/// repete, e retoma igual a conversa fechada no meio das propostas.
#[test]
fn rascunho_por_repeticao_nao_muda_os_logits_nem_a_retomada() {
    let (bytes, config, tok) = abrir();
    let novo = || {
        let mut leitor = Leitor::novo(Cursor::new(bytes.clone())).unwrap();
        let modelo = montar(&mut leitor, &config).unwrap();
        let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
        GeradorTronco::novo(modelo, ple, usize::MAX).unwrap()
    };
    let (mut com, mut sem) = (novo().com_repeticao(4).unwrap(), novo());
    let refrao = tok.codificar("um dois tres quatro ", false).unwrap();
    let mut conversa = refrao.repeat(3);
    let a = com.comecar(Some("ana"), &conversa).unwrap();
    assert_eq!(a, sem.comecar(Some("ana"), &conversa).unwrap());
    // Copia o refrão, erra uma palavra no meio e volta a copiar.
    for i in 0..2 * refrao.len() + 1 {
        let palavra = refrao[(i + usize::from(i == refrao.len())) % refrao.len()];
        conversa.push(palavra);
        let a = com.avancar(palavra).unwrap();
        assert_eq!(a, sem.avancar(palavra).unwrap(), "palavra {i}");
    }
    let (propostas, aceitas) = com.rascunho();
    assert!(aceitas > 0 && aceitas <= propostas);
    com.terminar("ana", None);
    sem.terminar("ana", None);
    conversa.extend(tok.codificar("E agora?", false).unwrap());
    let a = com.comecar(Some("ana"), &conversa).unwrap();
    assert_eq!(a, sem.comecar(Some("ana"), &conversa).unwrap());
    assert_eq!(com.reaproveitadas(), sem.reaproveitadas());
}

/// Pedidos ao mesmo tempo, mais que as vagas, recebem a mesma resposta que cada um teria
/// sozinho, com as mesmas probabilidades.
#[test]
fn pedidos_ao_mesmo_tempo_tem_a_mesma_resposta_de_um_por_vez() {
    let (bytes, config, tok) = abrir();
    let modelo = montar(&mut Leitor::novo(Cursor::new(bytes)).unwrap(), &config).unwrap();
    let ple = FontePle::Constante(vec![0.25f32; config.ple_dim]);
    let mut gerador = GeradorTronco::novo(modelo, ple, usize::MAX)
        .unwrap()
        .com_juntas(3);
    let escuta = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let longo = "uma frase que se repete e muda ".repeat(20);
    let textos = [
        "Oi",
        "Tudo bem?",
        "Qual a capital?",
        "Conte até dez",
        longo.as_str(),
    ];
    let pedir = |i: usize| {
        let pedido = json!({
            "messages": [{"role": "user", "content": textos[i]}],
            "user": format!("dono {i}"),
            "max_tokens": 12,
            "temperature": 0.7,
            "seed": i,
            "logprobs": true,
            "enable_thinking": false,
        });
        let (codigo, r) = post(porta, "/v1/chat/completions", &pedido);
        assert_eq!(codigo, 200, "{r}");
        r["choices"][0].clone()
    };
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut atendidos = 0;
            http::servir(&escuta, &mut gerador, &tok, &Limites::default(), || {
                atendidos += 1;
                atendidos == 3 * textos.len()
            })
            .unwrap();
        });
        let sozinhos: Vec<Value> = (0..textos.len()).map(pedir).collect();
        // Na segunda volta, o começo de cada um já está guardado.
        for _ in 0..2 {
            let juntos: Vec<_> = (0..textos.len())
                .map(|i| s.spawn(move || pedir(i)))
                .collect();
            for (junto, sozinho) in juntos.into_iter().zip(&sozinhos) {
                assert_eq!(&junto.join().unwrap(), sozinho);
            }
        }
    });
}
