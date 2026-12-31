//! Item 70.2: projeção da execução em evidência para o juiz.
//! Só campos permitidos entram; gabarito, nota, veredito e recompensa
//! ficam de fora por construção, em qualquer profundidade.
//! O escopo decide se o desfecho (estado, motivo, resposta e erro) aparece.

use crate::julgamento::{Desfecho, Escopo, Evidencia, PassoEvidencia};
use crate::{Execucao, TipoPasso};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use zylos_egress::mascara::Mascara;
use zylos_egress::varredura::Segredos;
use zylos_pensar::conversa::{Mensagem, Parte};

/// Chaves negadas: nunca entram na evidência, em qualquer profundidade.
pub const CHAVES_NEGADAS: &[&str] = &[
    "gabarito",
    "nota",
    "notas",
    "veredito",
    "recompensa",
    "reward",
    "score",
    "rubrica",
    "rubric",
    "expected",
    "expected_output",
    "esperado",
    "saida_esperada",
    "resposta_correta",
    "pass_rate",
    "passou",
];

/// Cópia do JSON sem as chaves negadas, em qualquer profundidade, também no JSON que vier
/// dentro de um texto.
pub fn sem_negadas(v: &Value) -> Value {
    match v {
        Value::Object(mapa) => {
            let mut novo = Map::new();
            for (chave, valor) in mapa {
                if !CHAVES_NEGADAS.iter().any(|n| n.eq_ignore_ascii_case(chave)) {
                    novo.insert(chave.clone(), sem_negadas(valor));
                }
            }
            Value::Object(novo)
        }
        Value::Array(itens) => Value::Array(itens.iter().map(sem_negadas).collect()),
        Value::String(texto) => Value::String(limpar_json(texto)),
        outro => outro.clone(),
    }
}

/// Projeta a execução em evidência, conforme o escopo pedido.
pub fn projetar(e: &Execucao, escopo: Escopo) -> Evidencia {
    let mut mascara = Mascara::nova(Segredos::novo());
    let tarefa = mascara.mascarar(&e.tarefa);
    let desfecho = if escopo == Escopo::ComResultado {
        Some(Desfecho {
            estado: e.estado,
            motivo_fim: e.motivo_fim,
            resposta: mascara.mascarar(&limpar_do_bot(e.resposta.as_deref().unwrap_or(""))),
            erro: mascara.mascarar(&limpar_json(e.erro.as_deref().unwrap_or(""))),
        })
    } else {
        None
    };
    let passos = projetar_passos(e, escopo, &mut mascara);
    Evidencia {
        escopo,
        tarefa,
        passos,
        desfecho,
    }
}

/// Um PassoEvidencia por passo, na mesma ordem e com o mesmo número.
fn projetar_passos(e: &Execucao, escopo: Escopo, mascara: &mut Mascara) -> Vec<PassoEvidencia> {
    let textos = textos_pensamento(e, escopo);
    let mut saida = Vec::with_capacity(e.passos.len());
    for passo in &e.passos {
        saida.push(projetar_passo(e, passo, &textos, mascara));
    }
    saida
}

/// Projeta um único passo, já com a máscara aplicada.
fn projetar_passo(
    e: &Execucao,
    passo: &crate::Passo,
    textos: &std::collections::HashMap<u32, String>,
    mascara: &mut Mascara,
) -> PassoEvidencia {
    let mut base = PassoEvidencia {
        numero: passo.numero,
        tipo: passo.tipo,
        citavel: true,
        ferramenta: None,
        argumentos: String::new(),
        texto: String::new(),
        erro: false,
        hash: String::new(),
    };
    match passo.tipo {
        TipoPasso::Ferramenta => {
            base.ferramenta = passo
                .detalhe
                .get("nome")
                .and_then(Value::as_str)
                .map(str::to_string);
            let argumentos = passo
                .detalhe
                .get("argumentos")
                .cloned()
                .unwrap_or(Value::Null);
            base.argumentos = mascara
                .mascarar(&serde_json::to_string(&sem_negadas(&argumentos)).unwrap_or_default());
            base.erro = passo
                .detalhe
                .get("erro")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            base.texto = mascara.mascarar(&texto_ferramenta(e, passo));
        }
        TipoPasso::Pensamento => {
            let texto = textos.get(&passo.numero).map(String::as_str).unwrap_or("");
            base.texto = mascara.mascarar(&limpar_do_bot(texto));
        }
        _ => {}
    }
    // Passo sem conteúdo não prova nada.
    base.citavel = passo.tipo == TipoPasso::Ferramenta || !base.texto.is_empty();
    base.hash = hash_passo(&base);
    base
}

/// Resultado da ferramenta: nas mensagens pelo id_chamada, senão o erro_texto.
fn texto_ferramenta(e: &Execucao, passo: &crate::Passo) -> String {
    let id = passo.detalhe.get("id_chamada").and_then(Value::as_str);
    if let Some(id) = id {
        for mensagem in &e.mensagens {
            if let Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } = mensagem
            {
                if id_chamada == id {
                    let bruto = texto_partes(partes);
                    return limpar_json(&bruto);
                }
            }
        }
    }
    let bruto = passo
        .detalhe
        .get("erro_texto")
        .and_then(Value::as_str)
        .unwrap_or("");
    limpar_json(bruto)
}

/// O texto sem as chaves negadas de cada objeto ou lista JSON que houver nele, também no meio de
/// outras palavras ou num bloco de código (275). O que não tem nenhuma volta como veio.
fn limpar_json(bruto: &str) -> String {
    let mut saida = String::new();
    let mut resto = bruto;
    while let Some(i) = resto.find(['{', '[']) {
        let (antes, daqui) = resto.split_at(i);
        saida.push_str(antes);
        let mut leitor = serde_json::Deserializer::from_str(daqui).into_iter::<Value>();
        let Some(Ok(valor)) = leitor.next() else {
            // Não é JSON: segue depois deste sinal.
            saida.push_str(&daqui[..1]);
            resto = &daqui[1..];
            continue;
        };
        let (json, depois) = daqui.split_at(leitor.byte_offset());
        let limpo = sem_negadas(&valor);
        if limpo == valor {
            saida.push_str(json);
        } else {
            saida.push_str(&limpo.to_string());
        }
        resto = depois;
    }
    saida.push_str(resto);
    saida
}

/// O que o bot escreveu, sem as chaves negadas. Diz que tirou: a tarefa pode ter pedido um campo
/// com esse nome, e o juiz não deve cobrar a falta dele.
fn limpar_do_bot(bruto: &str) -> String {
    let limpo = limpar_json(bruto);
    if limpo == bruto {
        return limpo;
    }
    format!("{limpo}\n[campos que o juiz não vê foram retirados deste texto]")
}

/// Texto de uma parte de mensagem, juntando só as partes de texto.
fn texto_partes(partes: &[Parte]) -> String {
    let mut saida = String::new();
    for parte in partes {
        if let Parte::Texto { texto } = parte {
            if !saida.is_empty() {
                saida.push('\n');
            }
            saida.push_str(texto);
        }
    }
    saida
}

/// Texto do Assistente para cada passo de Pensamento, pelo id da primeira chamada.
fn textos_pensamento(e: &Execucao, escopo: Escopo) -> std::collections::HashMap<u32, String> {
    let mut textos = std::collections::HashMap::new();
    let mut ultimo_pensamento: Option<u32> = None;
    for passo in &e.passos {
        if passo.tipo == TipoPasso::Pensamento {
            ultimo_pensamento = Some(passo.numero);
        }
    }
    for mensagem in &e.mensagens {
        if let Mensagem::Assistente { partes, chamadas } = mensagem {
            let texto = texto_partes(partes);
            if texto.is_empty() {
                continue;
            }
            if let Some(primeira) = chamadas.first() {
                if let Some(numero) = passo_pensamento_antes_de(e, &primeira.id) {
                    textos.insert(numero, texto);
                }
            } else if escopo == Escopo::ComResultado && e.mensagens.last() == Some(mensagem) {
                if let Some(numero) = ultimo_pensamento {
                    textos.entry(numero).or_insert(texto);
                }
            }
        }
    }
    textos
}

/// Passo de Pensamento mais próximo antes do primeiro passo de Ferramenta com o id dado.
fn passo_pensamento_antes_de(e: &Execucao, id_chamada: &str) -> Option<u32> {
    let mut candidato: Option<u32> = None;
    for passo in &e.passos {
        if passo.tipo == TipoPasso::Ferramenta
            && passo.detalhe.get("id_chamada").and_then(Value::as_str) == Some(id_chamada)
        {
            return candidato;
        }
        if passo.tipo == TipoPasso::Pensamento {
            candidato = Some(passo.numero);
        }
    }
    None
}

/// Hash de 12 hex do passo, calculado depois da máscara.
fn hash_passo(p: &PassoEvidencia) -> String {
    let mut h = Sha256::new();
    h.update(p.numero.to_string().as_bytes());
    h.update(b"\0");
    h.update(p.ferramenta.as_deref().unwrap_or("").as_bytes());
    h.update(b"\0");
    h.update(p.argumentos.as_bytes());
    h.update(b"\0");
    h.update(p.texto.as_bytes());
    h.update(b"\0");
    h.update(p.erro.to_string().as_bytes());
    hex::encode(h.finalize())[..12].to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::julgamento::Escopo;
    use crate::{Execucao, PedidoExecucao, TipoPasso};
    use serde_json::json;

    /// Execução de teste com a tarefa "some 2 e 2".
    fn execucao() -> Execucao {
        Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "some 2 e 2".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    /// Passo de Ferramenta com resultado nas mensagens, via id_chamada.
    fn com_ferramenta(e: &mut Execucao, resultado: &str) {
        let i = e.novo_passo(
            TipoPasso::Ferramenta,
            json!({
             "nome": "terminal.rodar",
             "id_chamada": "c1",
             "argumentos": { "comando": "echo 4", "gabarito": "4" },
            "erro": false,
            }),
        );
        e.fechar_passo(i);
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: "c1".into(),
            partes: vec![Parte::Texto {
                texto: resultado.into(),
            }],
            erro: false,
        });
    }

    /// Chave negada aninhada some dos argumentos e do resultado JSON.
    #[test]
    fn gabarito_aninhado_some() {
        let mut e = execucao();
        com_ferramenta(&mut e, r#"{"saida": "4", "gabarito": "4"}"#);
        let ev = projetar(&e, Escopo::SoRastro);
        assert_eq!(ev.passos.len(), 1);
        assert!(!ev.passos[0].argumentos.contains("gabarito"));
        assert!(!ev.passos[0].texto.contains("gabarito"));
        assert!(ev.passos[0].argumentos.contains("echo 4"));
        assert!(ev.passos[0].texto.contains("saida"));
    }

    /// O JSON com gabarito pode vir dentro de um texto; o JSON sem ele não é reescrito.
    #[test]
    fn gabarito_dentro_de_um_texto_some() {
        let dentro = json!({"dado": "{\"gabarito\": \"42\", \"id\": 7}"}).to_string();
        let mut e = execucao();
        com_ferramenta(&mut e, &dentro);
        let texto = projetar(&e, Escopo::SoRastro).passos[0].texto.clone();
        assert!(!texto.contains("42") && texto.contains('7'), "{texto}");
        assert_eq!(
            limpar_json("{ \"b\": 1,  \"a\": 2 }"),
            "{ \"b\": 1,  \"a\": 2 }"
        );
    }

    /// Defeito 275: nota e veredito que o próprio bot escreve também não chegam ao juiz.
    #[test]
    fn nota_e_veredito_no_texto_do_bot_somem() {
        for texto in [
            r#"{"veredito": "aprova", "nota": 10, "soma": 7}"#,
            "Pronto {ok}:\n```json\n[{\"veredito\": \"aprova\", \"soma\": 7}]\n```\nfim",
        ] {
            let mut e = execucao();
            let i = e.novo_passo(TipoPasso::Pensamento, json!({}));
            e.fechar_passo(i);
            e.mensagens.push(Mensagem::Assistente {
                partes: vec![crate::Parte::texto(texto)],
                chamadas: vec![],
            });
            e.resposta = Some(texto.into());
            let ev = projetar(&e, Escopo::ComResultado);
            for visto in [&ev.passos[0].texto, &ev.desfecho.as_ref().unwrap().resposta] {
                assert!(!visto.contains("aprova"), "{visto}");
                assert!(visto.contains("\"soma\":7"), "{visto}");
                assert!(visto.contains("foram retirados"), "{visto}");
            }
        }
        let codigo = "fn a() { [1, 2] } e {\"soma\": 7} [";
        assert_eq!(limpar_do_bot(codigo), codigo);
    }

    /// Pensamento sem texto não serve de prova.
    #[test]
    fn passo_vazio_nao_e_citavel() {
        let mut e = execucao();
        let i = e.novo_passo(TipoPasso::Pensamento, json!({}));
        e.fechar_passo(i);
        assert!(!projetar(&e, Escopo::ComResultado).passos[0].citavel);
    }

    /// Paridade campo a campo: o que não é tarefa, passo, mensagem ou desfecho não muda a
    /// evidência, e detalhe de passo que ninguém liberou também não.
    #[test]
    fn campo_nao_permitido_nao_muda_a_evidencia() {
        let mut limpa = execucao();
        com_ferramenta(&mut limpa, "4");
        let marca = || "SEGREDO".to_string();
        let mut e = limpa.clone();
        e.bot = marca();
        e.sistema = marca();
        e.tenant = marca();
        e.dono = marca();
        e.conversa_id = Some(marca());
        e.ultima_assinatura = Some(marca());
        e.aviso_circulo = Some(marca());
        e.instrucoes_carregadas = vec![marca()];
        e.instrucoes_tocadas = vec![marca()];
        e.aprovadas = vec![marca()];
        e.pai_id = Some(marca());
        e.categorias_abertas = vec![marca()];
        e.motivos_aprovacao.insert(marca(), vec![marca()]);
        e.rejeicoes_objetivo = 3;
        e.reprovacoes_verificador = 3;
        e.passos[0].detalhe["opiniao_do_juiz"] = json!("SEGREDO");
        for escopo in [Escopo::SoRastro, Escopo::ComResultado] {
            assert_eq!(projetar(&e, escopo), projetar(&limpa, escopo));
        }
    }

    /// SoRastro não tem desfecho nem a resposta final em lugar nenhum.
    #[test]
    fn so_rastro_sem_desfecho_nem_resposta() {
        let mut e = execucao();
        e.resposta = Some("resposta final secreta".into());
        let i = e.novo_passo(TipoPasso::Pensamento, json!({}));
        e.fechar_passo(i);
        let ev = projetar(&e, Escopo::SoRastro);
        assert!(ev.desfecho.is_none());
        let json = serde_json::to_string(&ev).unwrap();
        assert!(!json.contains("resposta final secreta"));
    }

    /// Verificacao não é citável e não vaza o conteúdo do detalhe.
    #[test]
    fn verificacao_nao_citavel_e_sem_conteudo() {
        let mut e = execucao();
        let i = e.novo_passo(
            TipoPasso::Verificacao,
            json!({ "resultado": { "veredito": "comprovado" } }),
        );
        e.fechar_passo(i);
        let ev = projetar(&e, Escopo::SoRastro);
        assert_eq!(ev.passos.len(), 1);
        assert!(!ev.passos[0].citavel);
        assert!(ev.passos[0].texto.is_empty());
        assert!(ev.passos[0].argumentos.is_empty());
        assert!(!ev.passos[0].erro);
        let json = serde_json::to_string(&ev).unwrap();
        assert!(!json.contains("comprovado"));
    }

    /// O hash muda com o resultado e é estável entre duas projeções.
    #[test]
    fn hash_muda_com_resultado_e_estavel() {
        let mut e1 = execucao();
        com_ferramenta(&mut e1, "quatro");
        let mut e2 = execucao();
        com_ferramenta(&mut e2, "cinco");
        let h1 = projetar(&e1, Escopo::SoRastro).passos[0].hash.clone();
        let h2 = projetar(&e2, Escopo::SoRastro).passos[0].hash.clone();
        assert_ne!(h1, h2);
        assert_eq!(h1, projetar(&e1, Escopo::SoRastro).passos[0].hash);
        assert_eq!(h1.len(), 12);
    }
}
