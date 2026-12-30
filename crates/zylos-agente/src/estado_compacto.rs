//! Estado de 2 KB depois da compactação, sem modelo (F44.5, detalha o C10).
//!
//! Ao compactar, monta um bloco determinístico com o último pedido (sempre), os erros ainda
//! abertos (por chave canônica da chamada: o erro some quando a mesma chamada passa depois),
//! os arquivos editados com contagem, as decisões reconhecidas pela forma (F57.10, a última
//! vence) e as fontes arquivadas. Nota inteira: erro 900, pedido 500, edição e decisão 400,
//! fonte 200, caindo pela metade a cada 4 turnos, com bônus por repetição. Seleção gulosa até
//! 2048 bytes; linha maior que 640 bytes vira ponteiro, nada é cortado no meio. O mesmo
//! histórico gera o mesmo bloco byte a byte.
//!
//! Ligado de fábrica desde que passou na medição de mudança da régua 57.7 (960 perguntas por
//! ponta, "não piora"); `ZYLOS_ESTADO_COMPACTO=0` desliga.

use std::collections::BTreeMap;

use serde_json::Value;
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

use crate::arquivo_contexto::ArquivoContexto;
use crate::decisao_forma::{Escolha, Oferta};

/// Primeira linha do bloco (nota interna: não conta como pedido).
pub const NOTA_ESTADO: &str = "[estado antes da compactação, sem modelo]";
/// Bytes do bloco inteiro, com a nota, os cabeçalhos e as quebras de linha.
pub const ORCAMENTO: usize = 2048;
/// Linha maior que isso vira ponteiro.
pub const MAX_LINHA: usize = 640;
/// Turnos (respostas do modelo) para a nota cair pela metade.
pub const MEIA_VIDA: u32 = 4;

/// Ligado de fábrica; `ZYLOS_ESTADO_COMPACTO=0` (ou `desligado`, `nao`, `off`) desliga.
pub fn ligado() -> bool {
    !desliga(&std::env::var("ZYLOS_ESTADO_COMPACTO").unwrap_or_default())
}

fn desliga(valor: &str) -> bool {
    matches!(
        valor.trim().to_lowercase().as_str(),
        "0" | "desligado" | "nao" | "não" | "off" | "false"
    )
}

/// Seções do bloco, na ordem em que aparecem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Secao {
    Pedido,
    Erro,
    Arquivo,
    Decisao,
    Fonte,
}

impl Secao {
    fn nome(self) -> &'static str {
        match self {
            Secao::Pedido => "pedido",
            Secao::Erro => "erro",
            Secao::Arquivo => "arquivo",
            Secao::Decisao => "decisão",
            Secao::Fonte => "fonte",
        }
    }

    fn cabecalho(self) -> &'static str {
        match self {
            Secao::Pedido => "pedido:",
            Secao::Erro => "erros abertos:",
            Secao::Arquivo => "arquivos editados:",
            Secao::Decisao => "decisões:",
            Secao::Fonte => "fontes:",
        }
    }
}

/// Um fato que pode entrar no bloco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidato {
    pub secao: Secao,
    pub chave: String,
    pub texto: String,
    /// `u32::MAX` = fixado (o último pedido).
    pub nota: u32,
    /// Índice da mensagem de onde veio (a última ocorrência).
    pub ordem: usize,
}

/// Chave canônica de uma chamada: `nome#<16 hex>` do sha256 de `nome|argumentos`, com os
/// objetos em ordem de chave, espaços repetidos juntados e caminhos sem `./` e com `/`.
pub fn chave_canonica(c: &ChamadaFerramenta) -> String {
    let base = format!("{}|{}", c.nome, estavel(&c.argumentos, None));
    format!("{}#{}", c.nome, sha16(&base))
}

fn sha16(s: &str) -> String {
    Sha256::digest(s.as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn normalizar_caminho(c: &str) -> String {
    let c = c.trim().replace('\\', "/");
    c.strip_prefix("./").unwrap_or(&c).to_string()
}

/// O valor com objetos ordenados (o `Map` do serde_json sem `preserve_order` já é ordenado;
/// a reconstrução garante isso mesmo se a feature for ligada) e strings normalizadas.
fn estavel(v: &Value, chave_pai: Option<&str>) -> Value {
    match v {
        Value::String(s) => {
            let s = if chave_pai == Some("caminho") {
                normalizar_caminho(s)
            } else {
                s.clone()
            };
            Value::String(s.split_whitespace().collect::<Vec<_>>().join(" "))
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| estavel(x, chave_pai)).collect()),
        Value::Object(m) => {
            let ordenado: BTreeMap<&String, Value> =
                m.iter().map(|(k, x)| (k, estavel(x, Some(k)))).collect();
            Value::Object(ordenado.into_iter().map(|(k, x)| (k.clone(), x)).collect())
        }
        outro => outro.clone(),
    }
}

/// `peso * 2^(-idade/4)` só com inteiros, mais `50 * floor(log2(n))`.
fn nota(peso: u32, idade: u32, n: u32) -> u32 {
    const FATOR: [u32; 4] = [1000, 841, 707, 595];
    let base = peso.checked_shr(idade / MEIA_VIDA).unwrap_or(0);
    let decaida = base * FATOR[(idade % MEIA_VIDA) as usize] / 1000;
    let log2n = u32::BITS - 1 - n.max(1).leading_zeros();
    decaida + 50 * log2n
}

/// As decisões reconhecidas pela forma (F57.10), com a posição da mensagem que decidiu.
pub(crate) fn decisoes(msgs: &[Mensagem]) -> Vec<(usize, Escolha)> {
    let mut v = Vec::new();
    // A oferta pendente e, se veio de `humano.perguntar`, o id da chamada cuja resposta vale.
    let mut oferta: Option<(Oferta, Option<String>)> = None;
    for (i, m) in msgs.iter().enumerate() {
        match m {
            Mensagem::Assistente { partes, chamadas } => {
                // Mais de uma pergunta na mesma resposta: vale a última.
                let pergunta = chamadas
                    .iter()
                    .rev()
                    .filter(|c| c.nome == "humano.perguntar")
                    .find_map(|c| {
                        Oferta::de_pergunta(&c.argumentos, &c.id).map(|o| (o, Some(c.id.clone())))
                    });
                oferta = pergunta.or_else(|| {
                    Oferta::de_texto(&texto_de(partes), &format!("msg{i}")).map(|o| (o, None))
                });
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
                ..
            } => {
                if matches!(&oferta, Some((_, Some(id))) if id == id_chamada) {
                    // Com erro, ninguém respondeu: o texto é do zylos.
                    let e = oferta.take().filter(|_| !erro).and_then(|(o, _)| {
                        o.reconhecer(crate::decisao_forma::so_a_resposta(&texto_de(partes)))
                    });
                    v.extend(e.map(|e| (i, e)));
                }
            }
            Mensagem::Usuario { partes } => {
                let t = texto_de(partes);
                if t.trim_start().starts_with('[') {
                    continue;
                }
                let e = oferta.take().and_then(|(o, _)| o.reconhecer(&t));
                v.extend(e.map(|e| (i, e)));
            }
        }
    }
    v
}

pub(crate) fn texto_decisao(e: &Escolha) -> String {
    match &e.pergunta {
        Some(p) => format!("decidido: {} (pergunta: {p}, origem {})", e.opcao, e.origem),
        None => format!("decidido: {} (origem {})", e.opcao, e.origem),
    }
}

/// A decisão como vai para a memória, onde outra conversa a lê: o texto e a origem.
pub(crate) fn decisao_para_memoria(e: &Escolha, m: &Mensagem) -> (String, &'static str) {
    let outro_agente = matches!(m, Mensagem::ResultadoFerramenta { partes, .. }
        if crate::decisao_forma::de_outro_agente(&texto_de(partes)));
    let (quem, origem) = if outro_agente {
        ("outro agente", "fonte")
    } else {
        ("a pessoa", "pessoa")
    };
    let texto = match &e.pergunta {
        Some(p) => format!("{quem} escolheu: {} (pergunta: {p})", e.opcao),
        None => format!("{quem} escolheu: {}", e.opcao),
    };
    (texto, origem)
}

/// Posição da última mensagem que a pessoa escreveu (as que começam com `[` são do zylos).
pub(crate) fn inicio_do_turno(msgs: &[Mensagem]) -> Option<usize> {
    msgs.iter().rposition(|m| {
        matches!(m, Mensagem::Usuario { partes } if !texto_de(partes).trim_start().starts_with('['))
    })
}

fn texto_de(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Todos os candidatos, sem ponteiros ainda. O último pedido vem com nota `u32::MAX`.
pub fn candidatos(msgs: &[Mensagem], arquivo: &ArquivoContexto) -> Vec<Candidato> {
    // Idade = respostas do modelo depois da mensagem `i`.
    let turnos: Vec<usize> = msgs
        .iter()
        .enumerate()
        .filter(|(_, m)| matches!(m, Mensagem::Assistente { .. }))
        .map(|(i, _)| i)
        .collect();
    let idade = |i: usize| (turnos.len() - turnos.partition_point(|&t| t <= i)) as u32;

    let mut chamadas: BTreeMap<&str, &ChamadaFerramenta> = BTreeMap::new();
    for m in msgs {
        if let Mensagem::Assistente { chamadas: cs, .. } = m {
            for c in cs {
                chamadas.insert(&c.id, c);
            }
        }
    }

    let mut v = Vec::new();

    // Pedidos: o último fixado, os dois anteriores com peso 500. Notas internas (`[...`) não
    // são pedidos.
    let pedidos: Vec<(usize, String)> = msgs
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            let Mensagem::Usuario { partes } = m else {
                return None;
            };
            let t = texto_de(partes);
            let t = t.trim();
            (!t.is_empty() && !t.starts_with('[')).then(|| (i, t.to_string()))
        })
        .collect();
    for (k, (i, t)) in pedidos.iter().rev().take(3).enumerate() {
        v.push(Candidato {
            secao: Secao::Pedido,
            chave: format!("pedido:{}", sha16(t)),
            texto: t.clone(),
            nota: if k == 0 {
                u32::MAX
            } else {
                nota(500, idade(*i), 1)
            },
            ordem: *i,
        });
    }

    // Erros abertos e arquivos editados, na ordem dos resultados.
    // chave canônica → (última ordem, vezes, nome, primeira linha do último erro)
    let mut erros: BTreeMap<String, (usize, u32, String, String)> = BTreeMap::new();
    // caminho → (última ordem, edições que deram certo)
    let mut editados: BTreeMap<String, (usize, u32)> = BTreeMap::new();
    for (i, m) in msgs.iter().enumerate() {
        let Mensagem::ResultadoFerramenta {
            id_chamada,
            partes,
            erro,
        } = m
        else {
            continue;
        };
        let Some(c) = chamadas.get(id_chamada.as_str()) else {
            continue;
        };
        let k = chave_canonica(c);
        if *erro {
            let linha = texto_de(partes)
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("")
                .to_string();
            let e = erros
                .entry(k)
                .or_insert_with(|| (i, 0, c.nome.clone(), String::new()));
            e.0 = i;
            e.1 += 1;
            e.3 = linha;
            continue;
        }
        erros.remove(&k);
        for caminho in caminhos_editados(&c.nome, &c.argumentos) {
            let e = editados.entry(caminho).or_insert((i, 0));
            e.0 = i;
            e.1 += 1;
        }
    }
    for (k, (i, n, nome, linha)) in erros {
        v.push(Candidato {
            secao: Secao::Erro,
            chave: format!("erro:{k}"),
            texto: format!("erro {nome}: {linha}"),
            nota: nota(900, idade(i), n),
            ordem: i,
        });
    }
    for (caminho, (i, n)) in editados {
        v.push(Candidato {
            secao: Secao::Arquivo,
            chave: format!("arquivo:{caminho}"),
            texto: format!("editado {caminho} ({n}x)"),
            nota: nota(400, idade(i), n),
            ordem: i,
        });
    }

    // Decisões (F57.10): a última vence por chave.
    let mut por_chave: BTreeMap<String, Candidato> = BTreeMap::new();
    for (i, e) in decisoes(msgs) {
        let chave = format!(
            "decisao:{}",
            e.pergunta.clone().unwrap_or_else(|| e.origem.clone())
        );
        por_chave.insert(
            chave.clone(),
            Candidato {
                secao: Secao::Decisao,
                chave,
                texto: texto_decisao(&e),
                nota: nota(400, idade(i), 1),
                ordem: i,
            },
        );
    }
    v.extend(por_chave.into_values());

    // Fontes: o que a compactação arquivou (F39.18).
    for item in &arquivo.itens {
        let i = msgs.iter().rposition(|m| {
            matches!(m, Mensagem::ResultadoFerramenta { id_chamada, .. } if *id_chamada == item.id_chamada)
        });
        v.push(Candidato {
            secao: Secao::Fonte,
            chave: format!("fonte:{}", item.chave),
            texto: format!(
                "fonte {} chave={} linhas={}",
                item.ferramenta, item.chave, item.linhas
            ),
            nota: nota(200, i.map_or(0, idade), 1),
            ordem: i.unwrap_or(0),
        });
    }
    v
}

/// Caminhos que uma chamada de edição grava.
pub fn caminhos_editados(nome: &str, argumentos: &Value) -> Vec<String> {
    match nome {
        "arquivos.escrever" | "arquivos.editar" => argumentos["caminho"]
            .as_str()
            .map(|p| vec![normalizar_caminho(p)])
            .unwrap_or_default(),
        "arquivos.editar_varios" => argumentos["edicoes"]
            .as_array()
            .map(|a| {
                let mut v: Vec<String> = a
                    .iter()
                    .filter_map(|e| e["caminho"].as_str().map(normalizar_caminho))
                    .collect();
                v.sort();
                v.dedup();
                v
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Linha longa ou com quebra vira ponteiro; nunca corta no meio.
fn ponteiro(c: &Candidato, arquivo: &ArquivoContexto) -> String {
    let arquivada = c
        .chave
        .strip_prefix("fonte:")
        .filter(|k| arquivo.itens.iter().any(|i| i.chave == *k));
    let onde = match arquivada {
        Some(k) => format!("use contexto.recuperar_faixa chave={k}"),
        None => format!(
            "use contexto.buscar com \"{}\"",
            c.texto
                .split_whitespace()
                .take(8)
                .collect::<Vec<_>>()
                .join(" ")
                .replace('"', "'")
        ),
    };
    format!(
        "{} ({} B, não cabe aqui): {onde}",
        c.secao.nome(),
        c.texto.len()
    )
}

fn renderizar(escolhidos: &[Candidato]) -> String {
    let mut por_secao: BTreeMap<Secao, Vec<&Candidato>> = BTreeMap::new();
    for c in escolhidos {
        por_secao.entry(c.secao).or_default().push(c);
    }
    let mut t = NOTA_ESTADO.to_string();
    for (secao, mut itens) in por_secao {
        itens.sort_by_key(|c| (c.ordem, c.chave.as_str()));
        t.push('\n');
        t.push_str(secao.cabecalho());
        for c in itens {
            t.push_str("\n- ");
            t.push_str(&c.texto);
        }
    }
    t
}

/// O bloco que entra na conversa depois da compactação; vazio se não houver nada.
pub fn bloco(msgs: &[Mensagem], arquivo: &ArquivoContexto) -> String {
    let mut lista: Vec<Candidato> = candidatos(msgs, arquivo)
        .into_iter()
        .map(|mut c| {
            if c.texto.len() > MAX_LINHA || c.texto.contains('\n') {
                c.texto = ponteiro(&c, arquivo);
            }
            c
        })
        .collect();
    if lista.is_empty() {
        return String::new();
    }
    // Fixado primeiro; depois nota maior, linha menor, mais antiga.
    lista.sort_by(|a, b| {
        b.nota
            .cmp(&a.nota)
            .then(a.texto.len().cmp(&b.texto.len()))
            .then(a.ordem.cmp(&b.ordem))
            .then(a.chave.cmp(&b.chave))
    });
    let mut escolhidos: Vec<Candidato> = Vec::new();
    // Bytes já usados e seções que já têm cabeçalho.
    let mut usados = NOTA_ESTADO.len();
    let mut com_cabecalho: Vec<Secao> = Vec::new();
    for c in lista {
        let cabecalho = if com_cabecalho.contains(&c.secao) {
            0
        } else {
            1 + c.secao.cabecalho().len()
        };
        let custo = cabecalho + 3 + c.texto.len();
        if usados + custo > ORCAMENTO {
            continue;
        }
        usados += custo;
        if cabecalho > 0 {
            com_cabecalho.push(c.secao);
        }
        escolhidos.push(c);
    }
    renderizar(&escolhidos)
}

/// Troca o bloco anterior pelo novo no fim da conversa (só com [`ligado`]). Chamado depois
/// da compactação, como a nota do grafo de trabalho (F56.4).
pub fn renovar(e: &mut crate::Execucao) {
    if !ligado() {
        return;
    }
    e.mensagens.retain(|m| {
        !matches!(m, Mensagem::Usuario { partes }
            if matches!(partes.as_slice(), [Parte::Texto { texto }] if texto.starts_with(NOTA_ESTADO)))
    });
    let b = bloco(&e.mensagens, &e.arquivo_contexto);
    if !b.is_empty() {
        e.mensagens.push(Mensagem::usuario(b));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn chamada(id: &str, nome: &str, args: Value) -> Mensagem {
        Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: id.into(),
                nome: nome.into(),
                argumentos: args,
            }],
        }
    }

    fn resultado(id: &str, texto: &str, erro: bool) -> Mensagem {
        Mensagem::ResultadoFerramenta {
            id_chamada: id.into(),
            partes: vec![Parte::texto(texto)],
            erro,
        }
    }

    fn sem_arquivo() -> ArquivoContexto {
        ArquivoContexto::default()
    }

    fn historico() -> Vec<Mensagem> {
        vec![
            Mensagem::usuario("arrume o teste de soma"),
            chamada("c1", "codigo.executar", json!({"comando": "cargo  test"})),
            resultado("c1", "\nerro: soma falhou\nmais", true),
            chamada(
                "c2",
                "arquivos.editar",
                json!({"caminho": "./src/a.rs", "antigo": "x", "novo": "y"}),
            ),
            resultado("c2", "ok", false),
            chamada("c3", "codigo.executar", json!({"comando": "ls"})),
            resultado("c3", "permissão negada", true),
            Mensagem::usuario("[estado do trabalho, mantido na compactação]\nnada"),
            Mensagem::usuario("agora rode de novo"),
        ]
    }

    #[test]
    fn mesmo_historico_mesmo_bloco_e_cabe() {
        let h = historico();
        let a = bloco(&h, &sem_arquivo());
        assert_eq!(a, bloco(&h, &sem_arquivo()));
        assert!(a.len() <= ORCAMENTO);
        assert!(a.starts_with(NOTA_ESTADO));
        assert!(a.contains("- agora rode de novo"), "{a}");
        assert!(a.contains("- arrume o teste de soma"), "{a}");
        assert!(
            !a.contains("mantido na compactação"),
            "nota interna não é pedido: {a}"
        );
    }

    #[test]
    fn erro_que_passou_some_e_o_outro_fica() {
        let mut h = historico();
        h.push(chamada(
            "c4",
            "codigo.executar",
            json!({"comando": "cargo test"}),
        ));
        h.push(resultado("c4", "ok", false));
        let b = bloco(&h, &sem_arquivo());
        assert!(!b.contains("soma falhou"), "{b}");
        assert!(b.contains("erro codigo.executar: permissão negada"), "{b}");
        let b0 = bloco(&historico(), &sem_arquivo());
        assert!(
            b0.contains("erro codigo.executar: erro: soma falhou"),
            "{b0}"
        );
    }

    #[test]
    fn caminho_relativo_tem_a_mesma_chave() {
        let c = |p: &str| ChamadaFerramenta {
            id: "x".into(),
            nome: "arquivos.ler".into(),
            argumentos: json!({"caminho": p, "b": 1}),
        };
        assert_eq!(
            chave_canonica(&c("./src/a.rs")),
            chave_canonica(&c("src\\a.rs"))
        );
        assert_ne!(
            chave_canonica(&c("src/a.rs")),
            chave_canonica(&c("src/b.rs"))
        );
    }

    #[test]
    fn edicoes_contam_e_erro_nao() {
        let mut h = vec![Mensagem::usuario("edite")];
        for i in 0..3 {
            h.push(chamada(
                &format!("e{i}"),
                "arquivos.escrever",
                json!({"caminho": "a.rs", "conteudo": "x"}),
            ));
            h.push(resultado(&format!("e{i}"), "ok", false));
        }
        h.push(chamada(
            "e9",
            "arquivos.editar",
            json!({"caminho": "a.rs", "antigo": "q", "novo": "w"}),
        ));
        h.push(resultado("e9", "trecho não achado", true));
        h.push(chamada("v", "arquivos.editar_varios", json!({"edicoes": [{"caminho": "b.rs", "conteudo": ""}, {"caminho": "./b.rs", "antigo": "a", "novo": "b"}]})));
        h.push(resultado("v", "ok", false));
        let b = bloco(&h, &sem_arquivo());
        assert!(b.contains("- editado a.rs (3x)"), "{b}");
        assert!(b.contains("- editado b.rs (1x)"), "{b}");
    }

    #[test]
    fn historico_enorme_cabe_sem_cortar_linha() {
        let mut h = vec![Mensagem::usuario("muitas edições")];
        for i in 0..300 {
            h.push(chamada(
                &format!("c{i}"),
                "arquivos.escrever",
                json!({"caminho": format!("pasta/arquivo_{i}.rs"), "conteudo": "x"}),
            ));
            h.push(resultado(&format!("c{i}"), "ok", false));
        }
        let b = bloco(&h, &sem_arquivo());
        assert!(b.len() <= ORCAMENTO, "{}", b.len());
        for l in b.lines() {
            assert!(
                l == NOTA_ESTADO || l.starts_with("- ") || l.ends_with(':'),
                "linha estranha: {l}"
            );
        }
        for l in b.lines().filter(|l| l.starts_with("- editado")) {
            assert!(l.ends_with("(1x)"), "linha cortada: {l}");
        }
        assert!(b.contains("arquivo_299.rs"), "o mais novo entra primeiro");
        assert!(
            !b.contains("arquivo_150.rs"),
            "do meio para trás não cabe: {b}"
        );
    }

    #[test]
    fn pedido_grande_vira_ponteiro() {
        let grande = "palavra ".repeat(400);
        let b = bloco(&[Mensagem::usuario(grande.clone())], &sem_arquivo());
        assert!(b.len() <= ORCAMENTO);
        assert!(
            b.contains("pedido (3199 B, não cabe aqui): use contexto.buscar"),
            "{b}"
        );
    }

    #[test]
    fn decisao_pela_forma() {
        let h = vec![
            Mensagem::usuario("qual caminho?"),
            chamada(
                "p",
                "humano.perguntar",
                json!({"pergunta": "Qual?", "opcoes": ["A", "B"]}),
            ),
            resultado("p", "Resposta de ana: 2", false),
            Mensagem::usuario("decidi fazer X"),
        ];
        let b = bloco(&h, &sem_arquivo());
        assert!(
            b.contains("- decidido: B (pergunta: Qual?, origem p)"),
            "{b}"
        );
        assert_eq!(b.matches("decidido").count(), 1, "{b}");
    }

    #[test]
    fn fonte_arquivada_aponta_para_a_faixa() {
        let mut a = ArquivoContexto::default();
        let k = a.arquivar("c1", "web.ler", "texto\nlongo", "limite");
        let h = vec![
            Mensagem::usuario("leia"),
            chamada("c1", "web.ler", json!({"url": "x"})),
            resultado("c1", "[arquivado]", false),
        ];
        let b = bloco(&h, &a);
        assert!(
            b.contains(&format!("- fonte web.ler chave={k} linhas=2")),
            "{b}"
        );
    }

    #[test]
    fn nota_cai_pela_metade_a_cada_quatro_turnos() {
        assert_eq!(nota(900, 0, 1), 900);
        assert_eq!(nota(900, 4, 1), 450);
        assert_eq!(nota(900, 8, 1), 225);
        assert!(nota(900, 2, 1) < 900 && nota(900, 2, 1) > 450);
        assert_eq!(nota(400, 0, 4), 500);
        assert_eq!(nota(400, 200, 1), 0);
    }

    #[test]
    fn ligado_de_fabrica_e_com_jeito_de_desligar() {
        for v in ["", "1", "ligado", "sim"] {
            assert!(!desliga(v), "{v:?}");
        }
        for v in ["0", " 0 ", "desligado", "Não", "nao", "off", "false"] {
            assert!(desliga(v), "{v:?}");
        }
    }
}
