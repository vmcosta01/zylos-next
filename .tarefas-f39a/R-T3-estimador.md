Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T3 (F39.17): arquivo `crates/zylos-agente/src/estimador.rs`

Contexto: quando o contexto enche, o laço do agente poda/compacta resultados de ferramentas antigos na ordem em que aparecem (do mais velho ao mais novo). Queremos escolher melhor o que sair primeiro: um estimador heurístico de relevância de cada resultado para a tarefa atual (inspirado no lightrsi: estado da tarefa com lookahead). Se o estimador falhar, o laço usa a ordem antiga (bypass).

Dependências permitidas: serde (Serialize). Nada mais.

Especificação:
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Relevancia { pub indice: usize, pub id_chamada: String, pub nota: f64, pub motivos: Vec<&'static str> }` (indice = posição em `mensagens`).
- `pub fn estimar(mensagens: &[Mensagem], preservar_ultimas: usize) -> Result<Vec<Relevancia>, String>`: avalia cada `ResultadoFerramenta` que esteja FORA das últimas `preservar_ultimas` mensagens. Devolve em ordem de remoção: menor nota primeiro; empate = mais velho primeiro. Err se `mensagens` estiver vazio (sinal de bypass) — nunca entra em pânico.
- Nota em [0, 1], soma ponderada de sinais:
  - recência (peso 0.35): posição relativa i / n.
  - referência futura (peso 0.35): fração dos "termos-chave" do resultado (palavras com 5+ caracteres alfanuméricos ou com dígito, ou que contenham '/', '.', '_' como caminhos e nomes de função; até 50 termos, os mais longos) que aparecem em mensagens POSTERIORES do assistente (texto ou argumentos das chamadas) ou do usuário. Motivo "citado_depois".
  - turno ativo (peso 0.2): fração dos termos-chave que aparecem na ÚLTIMA mensagem de usuário ou nos argumentos das chamadas da última mensagem de assistente (lookahead). Motivo "turno_ativo".
  - erro (peso 0.1): resultado com `erro: true` ganha 1.0 neste sinal (erros reais não devem sumir antes). Motivo "erro".
  - releitura: se a MESMA chamada (mesmo nome e mesmos argumentos) foi repetida mais tarde, o resultado antigo é redundante: nota multiplicada por 0.5, motivo "relido_depois". Para achar a chamada de um resultado, procure a `ChamadaFerramenta` com `id == id_chamada` nas mensagens de assistente anteriores.
- `pub fn ordem_de_remocao(mensagens: &[Mensagem], preservar_ultimas: usize) -> Vec<usize>`: chama `estimar`; em Err devolve os índices dos ResultadoFerramenta fora das últimas `preservar_ultimas` em ordem crescente (bypass). Sempre devolve os mesmos índices (como conjunto) que o bypass, só muda a ordem.
- Determinístico.

Critério de aceite (testes): resultado citado depois sai depois de um não citado da mesma idade; resultado com erro sai depois de um igual sem erro; leitura repetida sai antes; vazio = bypass sem pânico; ordem_de_remocao é uma permutação dos índices do bypass (teste com 30 conversas geradas por LCG); preservar_ultimas é respeitado.

Tipos existentes (crate zylos_pensar::conversa), não redefina, importe com `use zylos_pensar::conversa::{Mensagem, Parte, ChamadaFerramenta};`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parte {
    Texto { texto: String },
    Imagem { mime: String, base64: String },
    Raciocinio { texto: String, assinatura: Option<String>, cifrado: Option<String> },
}
impl Parte { pub fn texto(t: impl Into<String>) -> Self }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChamadaFerramenta { pub id: String, pub nome: String, pub argumentos: serde_json::Value }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "papel", rename_all = "snake_case")]
pub enum Mensagem {
    Usuario { partes: Vec<Parte> },
    Assistente { partes: Vec<Parte>, chamadas: Vec<ChamadaFerramenta> },
    ResultadoFerramenta { id_chamada: String, partes: Vec<Parte>, erro: bool },
}
impl Mensagem { pub fn usuario(t: impl Into<String>) -> Self }
```
O laço estima tokens como caracteres / 4.

## Resultado dos testes
Resultado de `cargo test` neste arquivo (compilou após restaurar 5 linhas perdidas no transporte):
- T3 estimador: FALHOU `erro_sai_depois_de_sem_erro` (panicked: "sem erro deve ser removido antes", estimador.rs:309). Demais testes passaram.
- T2 minificar: FALHOU `idempotencia_tres_textos`: entrada "  ola   mundo  \n\n\n\n  teste  " nível Alto: 1ª passada " ola mundo\n teste", 2ª passada "ola mundo\nteste" (não é idempotente).
- T1 e T4: todos os testes passaram.

## Arquivo crates/zylos-agente/src/estimador.rs
```rust
use serde::Serialize;
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Relevancia {
    pub indice: usize,
    pub id_chamada: String,
    pub nota: f64,
    pub motivos: Vec<&'static str>,
}

fn extrair_termos(texto: &str) -> Vec<String> {
    let mut termos = Vec::new();
    let mut atual = String::new();
    for c in texto.chars() {
        if c.is_alphanumeric() || c == '/' || c == '.' || c == '_' {
            atual.push(c);
        } else {
            if !atual.is_empty() {
                termos.push(atual.clone());
                atual.clear();
            }
        }
    }
    if !atual.is_empty() {
        termos.push(atual);
    }
    termos.retain(|t| {
        t.len() >= 5
            && (t.chars().any(|c| c.is_alphanumeric())
                || t.contains('/')
                || t.contains('.')
                || t.contains('_'))
    });
    termos.sort_by(|a, b| b.len().cmp(&a.len()));
    termos.dedup();
    termos.truncate(50);
    termos
}

fn texto_de_parte(parte: &Parte) -> Option<&str> {
    match parte {
        Parte::Texto { texto } => Some(texto.as_str()),
        Parte::Raciocinio { texto, .. } => Some(texto.as_str()),
        _ => None,
    }
}

fn coletar_textos(mensagens: &[Mensagem], inicio: usize, fim: usize) -> Vec<String> {
    let mut textos = Vec::new();
    for msg in mensagens.iter().take(fim).skip(inicio) {
        match msg {
            Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => {
                for p in partes {
                    if let Some(t) = texto_de_parte(p) {
                        textos.push(t.to_string());
                    }
                }
            }
            Mensagem::Assistente { partes, chamadas } => {
                for p in partes {
                    if let Some(t) = texto_de_parte(p) {
                        textos.push(t.to_string());
                    }
                }
                for ch in chamadas {
                    textos.push(ch.argumentos.to_string());
                }
            }
        }
    }
    textos
}

fn encontrar_chamada(mensagens: &[Mensagem], id_chamada: &str, ate: usize) -> Option<ChamadaFerramenta> {
    for msg in mensagens.iter().take(ate) {
        if let Mensagem::Assistente { chamadas, .. } = msg {
            for ch in chamadas {
                if ch.id == id_chamada {
                    return Some(ch.clone());
                }
            }
        }
    }
    None
}

pub fn estimar(mensagens: &[Mensagem], preservar_ultimas: usize) -> Result<Vec<Relevancia>, String> {
    if mensagens.is_empty() {
        return Err("mensagens vazias".to_string());
    }

    let n = mensagens.len();
    let limite = n.saturating_sub(preservar_ultimas);
    let mut resultados = Vec::new();

    for (i, msg) in mensagens.iter().enumerate().take(limite) {
        if let Mensagem::ResultadoFerramenta {
            id_chamada,
            partes,
            erro,
        } = msg
        {
            let mut texto_completo = String::new();
            for p in partes {
                if let Some(t) = texto_de_parte(p) {
                    texto_completo.push_str(t);
                    texto_completo.push(' ');
                }
            }
            let termos = extrair_termos(&texto_completo);

            let recencia = if n > 1 { i as f64 / (n - 1) as f64 } else { 0.0 };

            let textos_futuros = coletar_textos(mensagens, i + 1, n);
            let total_termos = termos.len().max(1) as f64;
            let citados = termos
                .iter()
                .filter(|t| textos_futuros.iter().any(|tf| tf.contains(t.as_str())))
                .count() as f64;
            let ref_futura = citados / total_termos;

            let ultima_usuario = mensagens
                .iter()
                .rev()
                .find_map(|m| match m {
                    Mensagem::Usuario { partes } => {
                        let mut s = String::new();
                        for p in partes {
                            if let Some(t) = texto_de_parte(p) {
                                s.push_str(t);
                                s.push(' ');
                            }
                        }
                        Some(s)
                    }
                    _ => None,
                })
                .unwrap_or_default();

            let ultimos_args_assistente = mensagens
                .iter()
                .rev()
                .find_map(|m| match m {
                    Mensagem::Assistente { chamadas, .. } => {
                        let mut s = String::new();
                        for ch in chamadas {
                            s.push_str(&ch.argumentos.to_string());
                            s.push(' ');
                        }
                        Some(s)
                    }
                    _ => None,
                })
                .unwrap_or_default();

            let ativos = termos
                .iter()
                .filter(|t| ultima_usuario.contains(t.as_str()) || ultimos_args_assistente.contains(t.as_str()))
                .count() as f64;
            let turno_ativo = ativos / total_termos;

            let sinal_erro = if *erro { 1.0 } else { 0.0 };

            let mut motivos = Vec::new();
            if ref_futura > 0.0 {
                motivos.push("citado_depois");
            }
            if turno_ativo > 0.0 {
                motivos.push("turno_ativo");
            }
            if *erro {
                motivos.push("erro");
            }

            let mut nota =
                recencia * 0.35 + ref_futura * 0.35 + turno_ativo * 0.2 + sinal_erro * 0.1;

            if let Some(chamada) = encontrar_chamada(mensagens, id_chamada, i) {
                let repetida = mensagens
                    .iter()
                    .skip(i + 1)
                    .any(|m| match m {
                        Mensagem::Assistente { chamadas, .. } => chamadas.iter().any(|c| {
                            c.nome == chamada.nome && c.argumentos == chamada.argumentos
                        }),
                        _ => false,
                    });
                if repetida {
                    nota *= 0.5;
                    motivos.push("relido_depois");
                }
            }

            nota = nota.clamp(0.0, 1.0);

            resultados.push(Relevancia {
                indice: i,
                id_chamada: id_chamada.clone(),
                nota,
                motivos,
            });
        }
    }

    resultados.sort_by(|a, b| {
        a.nota
            .partial_cmp(&b.nota)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.indice.cmp(&b.indice))
    });

    Ok(resultados)
}

pub fn ordem_de_remocao(mensagens: &[Mensagem], preservar_ultimas: usize) -> Vec<usize> {
    match estimar(mensagens, preservar_ultimas) {
        Ok(relevancias) => relevancias.into_iter().map(|r| r.indice).collect(),
        Err(_) => {
            let limite = mensagens.len().saturating_sub(preservar_ultimas);
            mensagens
                .iter()
                .enumerate()
                .take(limite)
                .filter_map(|(i, m)| match m {
                    Mensagem::ResultadoFerramenta { .. } => Some(i),
                    _ => None,
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn citado_sai_depois_de_nao_citado_mesma_idade() {
        let mensagens = vec![
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "c1".into(),
                        nome: "ler".into(),
                        argumentos: json!({}),
                    },
                    ChamadaFerramenta {
                        id: "c2".into(),
                        nome: "ler".into(),
                        argumentos: json!({}),
                    },
                ],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("resultado sem referencia nenhuma")],
                erro: false,
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("contem_palavra_importante_aqui")],
                erro: false,
            },
            Mensagem::Usuario {
                partes: vec![Parte::texto("uso contem_palavra_importante_aqui agora")],
            },
        ];
        let res = estimar(&mensagens, 0).unwrap();
        let pos1 = res.iter().position(|r| r.id_chamada == "c1").unwrap();
        let pos2 = res.iter().position(|r| r.id_chamada == "c2").unwrap();
        assert!(pos1 < pos2, "nao citado deve ser removido antes");
    }

    #[test]
    fn erro_sai_depois_de_sem_erro() {
        let mensagens = vec![
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "c1".into(),
                        nome: "op".into(),
                        argumentos: json!({}),
                    },
                    ChamadaFerramenta {
                        id: "c2".into(),
                        nome: "op".into(),
                        argumentos: json!({}),
                    },
                ],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("dados normais de teste aqui")],
                erro: false,
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("dados normais de teste aqui")],
                erro: true,
            },
        ];
        let res = estimar(&mensagens, 0).unwrap();
        let pos1 = res.iter().position(|r| r.id_chamada == "c1").unwrap();
        let pos2 = res.iter().position(|r| r.id_chamada == "c2").unwrap();
        assert!(pos1 < pos2, "sem erro deve ser removido antes");
    }

    #[test]
    fn relido_sai_antes() {
        let mensagens = vec![
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "ler".into(),
                    argumentos: json!({"k": "v"}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("antigo resultado qualquer coisa")],
                erro: false,
            },
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "c2".into(),
                    nome: "ler".into(),
                    argumentos: json!({"k": "v"}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("novo resultado qualquer coisa")],
                erro: false,
            },
        ];
        let res = estimar(&mensagens, 0).unwrap();
        let antigo = res.iter().find(|r| r.id_chamada == "c1").unwrap();
        assert!(antigo.motivos.contains(&"relido_depois"));
        let pos1 = res.iter().position(|r| r.id_chamada == "c1").unwrap();
        let pos2 = res.iter().position(|r| r.id_chamada == "c2").unwrap();
        assert!(pos1 < pos2, "relido deve ser removido antes");
    }

    #[test]
    fn vazio_bypass_sem_panico() {
        assert!(estimar(&[], 0).is_err());
        assert!(ordem_de_remocao(&[], 0).is_empty());
    }

    #[test]
    fn permutacao_lcg_30_conversas() {
        let mut estado: u64 = 123456789;
        for _ in 0..30 {
            let mut msgs = Vec::new();
            let qtd = 5 + (estado % 10) as usize;
            for j in 0..qtd {
                estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
                if j % 3 == 0 {
                    msgs.push(Mensagem::Usuario {
                        partes: vec![Parte::texto("mensagem do usuario gerada por lcg")],
                    });
                } else if j % 3 == 1 {
                    let id = format!("ch_{j}");
                    msgs.push(Mensagem::Assistente {
                        partes: vec![],
                        chamadas: vec![ChamadaFerramenta {
                            id: id.clone(),
                            nome: "ferramenta_qualquer".into(),
                            argumentos: json!({"x": j}),
                        }],
                    });
                } else {
                    let id = format!("ch_{}", j - 1);
                    estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
                    msgs.push(Mensagem::ResultadoFerramenta {
                        id_chamada: id,
                        partes: vec![Parte::texto("resultado ferramenta lcg teste")],
                        erro: (estado % 4) == 0,
                    });
                }
            }
            let preservar = (estado % 3) as usize;
            let ordem = ordem_de_remocao(&msgs, preservar);
            let limite = msgs.len().saturating_sub(preservar);
            let mut bypass: Vec<usize> = msgs
                .iter()
                .enumerate()
                .take(limite)
                .filter_map(|(i, m)| match m {
                    Mensagem::ResultadoFerramenta { .. } => Some(i),
                    _ => None,
                })
                .collect();
            let mut ordem_mut = ordem.clone();
            bypass.sort();
            ordem_mut.sort();
            assert_eq!(ordem_mut, bypass, "deve ser permutacao dos indices do bypass");
        }
    }

    #[test]
    fn preservar_ultimas_respeitado() {
        let mensagens = vec![
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "c1".into(),
                        nome: "f".into(),
                        argumentos: json!({}),
                    },
                    ChamadaFerramenta {
                        id: "c2".into(),
                        nome: "f".into(),
                        argumentos: json!({}),
                    },
                ],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("primeiro resultado qualquer")],
                erro: false,
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("segundo resultado qualquer")],
                erro: false,
            },
        ];
        let ordem = ordem_de_remocao(&mensagens, 1);
        assert_eq!(ordem, vec![1]);
        assert!(!ordem.contains(&2));
    }
}
```
