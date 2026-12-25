//! Ferramentas por texto, para modelos sem chamada de ferramentas nativa (muitos modelos
//! locais pequenos).
//!
//! As ferramentas vão descritas no prompt de sistema; o modelo responde com um bloco JSON
//! (`{"ferramenta": "...", "argumentos": {...}}`) que este módulo extrai e valida contra o
//! MESMO esquema da ferramenta. O histórico com chamadas e resultados é reescrito como texto,
//! porque o provedor não entende `tool_calls`. Menos confiável que o nativo, mas funciona.

use serde_json::{json, Value};
use zylos_pensar::conversa::{
    nome_de_dentro, ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte,
    RespostaConversa,
};

/// Prefixo dos ids das chamadas criadas aqui (o provedor não dá id).
pub const PREFIXO_ID: &str = "texto-";

/// O sistema do bot + a descrição das ferramentas e do formato de resposta.
pub fn sistema(sistema: &str, ferramentas: &[DefinicaoFerramenta]) -> String {
    let mut s = String::new();
    if !sistema.trim().is_empty() {
        s.push_str(sistema.trim_end());
        s.push_str("\n\n");
    }
    s.push_str(
        "## Ferramentas\n\
         Você pode usar as ferramentas abaixo. Para usar uma, responda SOMENTE com um bloco \
         JSON neste formato, sem mais nada:\n\
         ```json\n{\"ferramenta\": \"nome.da.ferramenta\", \"argumentos\": {}}\n```\n\
         Para usar várias ao mesmo tempo: \
         `{\"chamadas\": [{\"ferramenta\": \"...\", \"argumentos\": {}}, ...]}`.\n\
         Os argumentos seguem o esquema de cada ferramenta. O resultado volta na mensagem \
         seguinte. Quando tiver a resposta final, escreva em texto normal, sem bloco de \
         ferramenta.\n\n### Disponíveis\n",
    );
    for f in ferramentas {
        s.push_str(&format!(
            "- `{}`: {}\n  argumentos (JSON Schema): {}\n",
            f.nome,
            f.descricao.trim(),
            f.esquema
        ));
    }
    s
}

fn texto(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            Parte::Imagem { .. } => Some("[imagem]"),
            Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// O histórico sem `tool_calls`: as chamadas viram o bloco JSON que o modelo teria escrito, e
/// os resultados viram mensagens do usuário que dizem de qual ferramenta são.
pub fn mensagens(mensagens: &[Mensagem]) -> Vec<Mensagem> {
    let mut nomes: Vec<(String, String)> = Vec::new();
    let mut saida = Vec::with_capacity(mensagens.len());
    for m in mensagens {
        match m {
            Mensagem::Usuario { .. } => saida.push(m.clone()),
            Mensagem::Assistente { partes, chamadas } if chamadas.is_empty() => {
                saida.push(Mensagem::Assistente {
                    partes: partes.clone(),
                    chamadas: vec![],
                })
            }
            Mensagem::Assistente { partes, chamadas } => {
                let lista: Vec<Value> = chamadas
                    .iter()
                    .map(|c| json!({"ferramenta": c.nome, "argumentos": c.argumentos}))
                    .collect();
                for c in chamadas {
                    nomes.push((c.id.clone(), c.nome.clone()));
                }
                let bloco = if lista.len() == 1 {
                    lista[0].to_string()
                } else {
                    json!({ "chamadas": lista }).to_string()
                };
                let antes = texto(partes);
                let t = if antes.trim().is_empty() {
                    format!("```json\n{bloco}\n```")
                } else {
                    format!("{antes}\n```json\n{bloco}\n```")
                };
                saida.push(Mensagem::Assistente {
                    partes: vec![Parte::texto(t)],
                    chamadas: vec![],
                });
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                let nome = nomes
                    .iter()
                    .find(|(id, _)| id == id_chamada)
                    .map(|(_, n)| n.as_str())
                    .unwrap_or("?");
                let cabeca = if *erro {
                    format!("ERRO da ferramenta `{nome}`:")
                } else {
                    format!("Resultado da ferramenta `{nome}`:")
                };
                let mut novas = vec![Parte::texto(format!("{cabeca}\n{}", texto(partes)))];
                // A imagem vai junto: quem chama já a tirou se o modelo não vê.
                novas.extend(
                    partes
                        .iter()
                        .filter(|p| matches!(p, Parte::Imagem { .. }))
                        .cloned(),
                );
                saida.push(Mensagem::Usuario { partes: novas });
            }
        }
    }
    saida
}

/// Lembrete do formato no fim do pedido do usuário. Alguns provedores põem um prompt de
/// sistema próprio por cima do nosso, e o modelo conclui que não há ferramentas ("No tools
/// listed; just answer", DeepSeek pela GhostCLI). Só entra quando a última mensagem é do
/// usuário (não um resultado de ferramenta) e há ferramentas.
pub fn lembrar_formato(
    original: &[Mensagem],
    msgs: &mut [Mensagem],
    ferramentas: &[DefinicaoFerramenta],
) {
    if ferramentas.is_empty() || !matches!(original.last(), Some(Mensagem::Usuario { .. })) {
        return;
    }
    if let Some(Mensagem::Usuario { partes }) = msgs.last_mut() {
        partes.push(Parte::texto(LEMBRETE));
    }
}

/// O texto do lembrete (o mesmo formato do prompt de sistema).
pub const LEMBRETE: &str = "(Lembrete: você TEM ferramentas, descritas na seção \"Ferramentas\" \
     do sistema. Para usar uma, responda SOMENTE com o bloco ```json {\"ferramenta\": \"nome\", \
     \"argumentos\": {...}} ```. Sem ferramenta, responda em texto normal.)";

/// Acha o bloco JSON de ferramenta no texto: cerca ```json, cerca ``` ou o primeiro objeto
/// `{...}` balanceado que menciona `ferramenta`/`chamadas`. Devolve (bloco, texto sem ele).
fn achar_bloco(t: &str) -> Option<(String, String)> {
    for abre in ["```json", "```JSON", "```"] {
        if let Some(i) = t.find(abre) {
            let depois = &t[i + abre.len()..];
            if let Some(f) = depois.find("```") {
                let bloco = depois[..f].trim();
                if bloco.starts_with('{') {
                    let resto = format!("{}{}", &t[..i], &depois[f + 3..]);
                    return Some((bloco.to_string(), resto.trim().to_string()));
                }
            }
        }
    }
    // Objeto solto: do primeiro `{` até o `}` que fecha, contando aspas e escapes.
    let ini = t.find('{')?;
    let mut prof = 0i32;
    let mut em_aspas = false;
    let mut escape = false;
    for (k, ch) in t[ini..].char_indices() {
        if em_aspas {
            match (escape, ch) {
                (true, _) => escape = false,
                (false, '\\') => escape = true,
                (false, '"') => em_aspas = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => em_aspas = true,
            '{' => prof += 1,
            '}' => {
                prof -= 1;
                if prof == 0 {
                    let fim = ini + k + 1;
                    let bloco = &t[ini..fim];
                    let resto = format!("{}{}", &t[..ini], &t[fim..]);
                    return Some((bloco.to_string(), resto.trim().to_string()));
                }
            }
            _ => {}
        }
    }
    // Abriu e não fechou: devolve o pedaço para o erro explicar.
    Some((t[ini..].to_string(), t[..ini].trim().to_string()))
}

fn parece_ferramenta(bloco: &str) -> bool {
    ["\"ferramenta\"", "\"chamadas\"", "\"tool\"", "\"name\""]
        .iter()
        .any(|k| bloco.contains(k))
}

fn uma_chamada(
    v: &Value,
    ferramentas: &[DefinicaoFerramenta],
    id: String,
) -> Result<ChamadaFerramenta, String> {
    let nome = ["ferramenta", "tool", "name", "nome"]
        .iter()
        .find_map(|k| v[*k].as_str())
        .ok_or("falta o campo \"ferramenta\" com o nome da ferramenta")?;
    let nome = nome_de_dentro(nome.trim());
    // Com a economia de tokens (F25.2) o modelo vê "calcular", mas às vezes escreve o nome
    // inteiro ("matematica.calcular"): vale o nome curto que ele recebeu.
    let def = ferramentas
        .iter()
        .find(|f| f.nome == nome)
        .or_else(|| {
            let (_, curto) = nome.rsplit_once('.')?;
            ferramentas.iter().find(|f| f.nome == curto)
        })
        .ok_or_else(|| {
            format!(
                "a ferramenta \"{nome}\" não existe; as disponíveis são: {}",
                ferramentas
                    .iter()
                    .map(|f| f.nome.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let mut argumentos = ["argumentos", "arguments", "args", "parameters", "input"]
        .iter()
        .map(|k| &v[*k])
        .find(|a| !a.is_null())
        .cloned()
        .unwrap_or_else(|| json!({}));
    if let Some(s) = argumentos.as_str() {
        argumentos = serde_json::from_str(s)
            .map_err(|_| format!("os argumentos de \"{nome}\" vieram como texto que não é JSON"))?;
    }
    if !argumentos.is_object() {
        return Err(format!(
            "os argumentos de \"{nome}\" precisam ser um objeto JSON"
        ));
    }
    // Modelos menores às vezes embrulham duas vezes: {"argumentos": {"argumentos": {...}}}.
    // Desembrulha quando o esquema da ferramenta não tem um campo com esse nome.
    while let Some(dentro) = embrulho(&argumentos, &def.esquema) {
        argumentos = dentro;
    }
    if let Ok(esq) = jsonschema::JSONSchema::compile(&def.esquema) {
        if let Err(erros) = esq.validate(&argumentos) {
            let msgs: Vec<String> = erros.take(3).map(|e| e.to_string()).collect();
            return Err(format!(
                "os argumentos de \"{nome}\" não seguem o esquema: {}",
                msgs.join("; ")
            ));
        }
    }
    Ok(ChamadaFerramenta {
        id,
        nome: def.nome.clone(),
        argumentos,
    })
}

/// `{"argumentos": {...}}` (ou um dos apelidos) como único campo, sem esse campo no
/// esquema: devolve o objeto de dentro.
fn embrulho(argumentos: &Value, esquema: &Value) -> Option<Value> {
    let m = argumentos.as_object()?;
    if m.len() != 1 {
        return None;
    }
    let (k, dentro) = m.iter().next()?;
    let apelido = ["argumentos", "arguments", "args", "parameters", "input"].contains(&k.as_str());
    let no_esquema = esquema["properties"].get(k).is_some();
    (apelido && !no_esquema && dentro.is_object()).then(|| dentro.clone())
}

/// Lê a resposta em texto do modelo. Sem bloco de ferramenta = resposta final. Bloco que
/// parece de ferramenta mas está quebrado (JSON ruim, ferramenta que não existe, argumento
/// fora do esquema) = `Err` com a explicação para o modelo tentar de novo.
///
/// `ja_feitas` é quantas chamadas já existem no histórico (os ids continuam a contagem).
pub fn extrair(
    resposta: RespostaConversa,
    ferramentas: &[DefinicaoFerramenta],
    ja_feitas: usize,
) -> Result<RespostaConversa, String> {
    let t = resposta.texto();
    let Some((bloco, resto)) = achar_bloco(&t) else {
        return Ok(resposta);
    };
    if !parece_ferramenta(&bloco) {
        return Ok(resposta);
    }
    let v: Value = serde_json::from_str(&bloco)
        .map_err(|e| format!("o bloco de ferramenta não é um JSON válido ({e})"))?;
    let itens: Vec<Value> = match v.get("chamadas").and_then(Value::as_array) {
        Some(a) if !a.is_empty() => a.clone(),
        Some(_) => return Err("a lista \"chamadas\" veio vazia".into()),
        None => vec![v],
    };
    let mut chamadas = Vec::with_capacity(itens.len());
    for (i, item) in itens.iter().enumerate() {
        chamadas.push(uma_chamada(
            item,
            ferramentas,
            format!("{PREFIXO_ID}{}", ja_feitas + i + 1),
        )?);
    }
    Ok(RespostaConversa {
        partes: if resto.is_empty() {
            vec![]
        } else {
            vec![Parte::texto(resto)]
        },
        chamadas,
        motivo_parada: MotivoParada::Ferramenta,
        uso: resposta.uso,
    })
}

/// Quantas chamadas de ferramenta o histórico já tem.
pub fn chamadas_no_historico(mensagens: &[Mensagem]) -> usize {
    mensagens
        .iter()
        .map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => chamadas.len(),
            _ => 0,
        })
        .sum()
}

/// A mensagem que pede ao modelo para consertar o bloco.
pub fn pedido_de_conserto(erro: &str) -> String {
    format!(
        "Seu bloco de ferramenta veio com problema: {erro}. Responda de novo SOMENTE com o \
         bloco JSON corrigido no formato {{\"ferramenta\": \"nome\", \"argumentos\": {{...}}}}, \
         ou com a resposta final em texto se não precisar de ferramenta."
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    fn defs() -> Vec<DefinicaoFerramenta> {
        vec![DefinicaoFerramenta {
            nome: "matematica.calcular".into(),
            descricao: "Calcula uma expressão".into(),
            esquema: json!({
                "type": "object",
                "properties": {"expressao": {"type": "string"}},
                "required": ["expressao"],
                "additionalProperties": false
            }),
        }]
    }

    fn resp(t: &str) -> RespostaConversa {
        RespostaConversa {
            partes: vec![Parte::texto(t)],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: None,
        }
    }

    #[test]
    fn extrai_cerca_json() {
        let r = extrair(
            resp("Vou calcular.\n```json\n{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"expressao\": \"2+2\"}}\n```"),
            &defs(),
            0,
        )
        .unwrap();
        assert_eq!(r.chamadas.len(), 1);
        assert_eq!(r.chamadas[0].nome, "matematica.calcular");
        assert_eq!(r.chamadas[0].argumentos["expressao"], "2+2");
        assert_eq!(r.chamadas[0].id, "texto-1");
        assert_eq!(r.texto(), "Vou calcular.");
        assert_eq!(r.motivo_parada, MotivoParada::Ferramenta);
    }

    #[test]
    fn extrai_objeto_solto_nome_no_fio_e_aliases() {
        let r = extrair(
            resp("{\"name\": \"matematica__calcular\", \"arguments\": \"{\\\"expressao\\\": \\\"3*3\\\"}\"}"),
            &defs(),
            4,
        )
        .unwrap();
        assert_eq!(r.chamadas[0].nome, "matematica.calcular");
        assert_eq!(r.chamadas[0].argumentos["expressao"], "3*3");
        assert_eq!(r.chamadas[0].id, "texto-5");
    }

    #[test]
    fn desembrulha_argumentos_duplos() {
        let r = extrair(
            resp("{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"argumentos\": {\"expressao\": \"0.15*1200\"}}}"),
            &defs(),
            0,
        )
        .unwrap();
        assert_eq!(r.chamadas[0].argumentos, json!({"expressao": "0.15*1200"}));
    }

    #[test]
    fn varias_chamadas() {
        let r = extrair(
            resp("{\"chamadas\": [{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"expressao\": \"1\"}}, {\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"expressao\": \"2\"}}]}"),
            &defs(),
            0,
        )
        .unwrap();
        assert_eq!(r.chamadas.len(), 2);
        assert_ne!(r.chamadas[0].id, r.chamadas[1].id);
    }

    #[test]
    fn resposta_final_sem_bloco() {
        let r = extrair(resp("A resposta é 4 {sem ferramenta}."), &defs(), 0).unwrap();
        assert!(r.chamadas.is_empty());
        assert_eq!(r.texto(), "A resposta é 4 {sem ferramenta}.");
    }

    #[test]
    fn erros_explicam() {
        let e = extrair(
            resp("{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {"),
            &defs(),
            0,
        )
        .unwrap_err();
        assert!(e.contains("JSON válido"), "{e}");
        let e = extrair(
            resp("{\"ferramenta\": \"web.ler\", \"argumentos\": {}}"),
            &defs(),
            0,
        )
        .unwrap_err();
        assert!(
            e.contains("não existe") && e.contains("matematica.calcular"),
            "{e}"
        );
        let e = extrair(
            resp("{\"ferramenta\": \"matematica.calcular\", \"argumentos\": {\"x\": 1}}"),
            &defs(),
            0,
        )
        .unwrap_err();
        assert!(e.contains("esquema"), "{e}");
    }

    #[test]
    fn lembrete_so_no_pedido_do_usuario() {
        let original = vec![Mensagem::usuario("Quanto é `17 * 23`?")];
        let mut msgs = mensagens(&original);
        lembrar_formato(&original, &mut msgs, &defs());
        let Mensagem::Usuario { partes } = &msgs[0] else {
            panic!("esperava usuário")
        };
        assert_eq!(partes.len(), 2);
        assert!(texto(partes).contains("\"ferramenta\""));
        // Sem ferramentas, ou depois de um resultado de ferramenta, não muda nada.
        let mut sem = mensagens(&original);
        lembrar_formato(&original, &mut sem, &[]);
        assert_eq!(sem, mensagens(&original));
        let com_resultado = vec![
            Mensagem::usuario("x"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "texto-1".into(),
                    nome: "matematica.calcular".into(),
                    argumentos: json!({}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "texto-1".into(),
                partes: vec![Parte::texto("391")],
                erro: false,
            },
        ];
        let mut m = mensagens(&com_resultado);
        lembrar_formato(&com_resultado, &mut m, &defs());
        assert_eq!(m, mensagens(&com_resultado));
    }

    /// 142: a captura de tela chegava ao modelo que vê só como "[imagem]".
    #[test]
    fn imagem_de_ferramenta_vai_com_o_resultado() {
        let imagem = Parte::Imagem {
            mime: "image/png".into(),
            base64: "QUJD".into(),
        };
        let saida = mensagens(&[Mensagem::ResultadoFerramenta {
            id_chamada: "c1".into(),
            partes: vec![Parte::texto("captura"), imagem.clone()],
            erro: false,
        }]);
        let Mensagem::Usuario { partes } = &saida[0] else {
            panic!("{saida:?}")
        };
        assert!(texto(partes).contains("captura"));
        assert_eq!(partes.last(), Some(&imagem));
    }

    #[test]
    fn historico_vira_texto() {
        let h = vec![
            Mensagem::usuario("quanto é 2+2?"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "texto-1".into(),
                    nome: "matematica.calcular".into(),
                    argumentos: json!({"expressao": "2+2"}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "texto-1".into(),
                partes: vec![Parte::texto("4")],
                erro: false,
            },
        ];
        let t = mensagens(&h);
        assert_eq!(t.len(), 3);
        match &t[1] {
            Mensagem::Assistente { partes, chamadas } => {
                assert!(chamadas.is_empty());
                assert!(texto(partes).contains("\"ferramenta\":\"matematica.calcular\""));
            }
            _ => panic!(),
        }
        match &t[2] {
            Mensagem::Usuario { partes } => {
                assert_eq!(
                    texto(partes),
                    "Resultado da ferramenta `matematica.calcular`:\n4"
                )
            }
            _ => panic!(),
        }
        assert_eq!(chamadas_no_historico(&h), 1);
        let s = sistema("Você é útil.", &defs());
        assert!(s.starts_with("Você é útil.") && s.contains("`matematica.calcular`"));
    }
}
