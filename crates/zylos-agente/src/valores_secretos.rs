//! O que foi digitado em campo de senha, cartão ou código não fica na execução gravada (F78.7).
//!
//! Enquanto a execução anda, só a memória guarda o valor: o modelo pode precisar dele no
//! "confirme a senha", e a chamada que espera aprovação precisa dele para digitar. O banco,
//! os eventos gravados e a caixa de aprovações recebem [`VALOR_ESCONDIDO`] no lugar, e no fim
//! a própria execução é limpa.

use std::borrow::Cow;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use zylos_egress::varredura::segredos_de_tela;
use zylos_ferramentas::VALOR_ESCONDIDO;
use zylos_ferramentas::{programa::PROGRAMA, Saida};
use zylos_pensar::conversa::ChamadaFerramenta;

use crate::{programa::Filho, resumo::texto_de, Execucao};

/// Chaves cujo texto é do próprio zylos: trocar ali quebraria a leitura do JSON. Dentro dos
/// argumentos de uma chamada, que são livres, elas não valem.
const FIXAS: [&str; 9] = [
    "type",
    "tipo",
    "papel",
    "mime",
    "id",
    "id_chamada",
    "nome",
    "messageId",
    "toolCallId",
];

/// Abaixo disto, o valor só é trocado quando aparece como palavra inteira ("12" não estraga
/// "2012").
const MINIMO_EM_QUALQUER_LUGAR: usize = 6;

fn trocar_um(texto: &str, segredo: &str) -> String {
    if segredo.chars().count() >= MINIMO_EM_QUALQUER_LUGAR {
        return texto.replace(segredo, VALOR_ESCONDIDO);
    }
    let mut novo = String::with_capacity(texto.len());
    let mut feito = 0;
    for (i, _) in texto.match_indices(segredo) {
        let fim = i + segredo.len();
        let colado = texto[..i]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
            || texto[fim..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if !colado {
            novo.push_str(&texto[feito..i]);
            novo.push_str(VALOR_ESCONDIDO);
            feito = fim;
        }
    }
    novo.push_str(&texto[feito..]);
    novo
}

/// Troca cada segredo do texto, como veio e como fica dentro de um JSON escrito em texto.
pub fn trocar(texto: &str, segredos: &[String]) -> String {
    let mut novo = texto.to_string();
    for s in segredos {
        let escrito = Value::String(s.clone()).to_string();
        let dentro = &escrito[1..escrito.len() - 1];
        if dentro != s {
            novo = trocar_um(&novo, dentro);
        }
        novo = trocar_um(&novo, s);
    }
    novo
}

/// Junta um valor à lista: o maior primeiro, para "abc123" não sobrar pela metade quando
/// "abc" também é segredo.
pub fn juntar(segredos: &mut Vec<String>, novo: String) {
    if novo.trim().is_empty() || novo.contains(VALOR_ESCONDIDO) || segredos.contains(&novo) {
        return;
    }
    segredos.push(novo);
    segredos.sort_by_key(|s| std::cmp::Reverse(s.len()));
}

/// 96.2: as chaves e senhas que uma página mostrou. A foto dela é recusada e o modelo recebe um
/// rótulo no lugar, mas o texto lido também não pode ficar inteiro no registro da execução.
pub(crate) fn da_pagina(chamada: &ChamadaFerramenta, saida: &Saida) -> Vec<String> {
    let da_navegacao = |nome: &str| nome.starts_with("navegador.");
    let mut textos = Vec::new();
    if da_navegacao(&chamada.nome) {
        textos.push(texto_de(&saida.partes));
        textos.extend(saida.completa.clone());
    } else if chamada.nome == PROGRAMA {
        let filhos = saida.dados.as_ref().map(|d| d["filhos"].clone());
        let filhos: Vec<Filho> = filhos
            .and_then(|f| serde_json::from_value(f).ok())
            .unwrap_or_default();
        textos.extend(
            filhos
                .iter()
                .filter(|f| da_navegacao(&f.chamada.nome))
                .map(|f| texto_de(&f.partes)),
        );
    }
    textos
        .iter()
        .flat_map(|t| segredos_de_tela(t))
        .map(str::to_string)
        .collect()
}

pub fn no_json(v: &mut Value, segredos: &[String]) {
    percorrer(v, segredos, false);
}

fn percorrer(v: &mut Value, segredos: &[String], livre: bool) {
    match v {
        Value::String(t) => *t = trocar(t, segredos),
        Value::Array(l) => l.iter_mut().for_each(|x| percorrer(x, segredos, livre)),
        Value::Object(m) => {
            for (k, x) in m.iter_mut() {
                if livre || !(x.is_string() && FIXAS.contains(&k.as_str())) {
                    percorrer(x, segredos, livre || k == "argumentos");
                }
            }
        }
        _ => {}
    }
}

/// Passa `x` pelo JSON trocando os segredos. Se não voltar a ser lido, fica o padrão do tipo:
/// melhor perder o campo do que gravar a senha.
fn em<T: Serialize + DeserializeOwned + Default>(x: &mut T, segredos: &[String]) {
    let novo = serde_json::to_value(&*x).and_then(|mut v| {
        no_json(&mut v, segredos);
        serde_json::from_value(v)
    });
    *x = novo.unwrap_or_else(|erro| {
        tracing::warn!(%erro, "campo da execução apagado: não deu para esconder só a senha");
        T::default()
    });
}

/// As chamadas como a pessoa e o banco podem ver.
pub fn chamadas(l: &[ChamadaFerramenta], segredos: &[String]) -> Vec<ChamadaFerramenta> {
    let mut l = l.to_vec();
    if !segredos.is_empty() {
        for c in &mut l {
            percorrer(&mut c.argumentos, segredos, true);
        }
    }
    l
}

impl Execucao {
    /// A execução como alguém de fora pode ver: sem o que foi digitado em campo de senha.
    /// Quem mostra um campo dela (API, canal, rastro) parte daqui; quem continua a execução
    /// usa a original.
    pub fn escondida(&self) -> Cow<'_, Execucao> {
        if self.valores_secretos.is_empty() {
            return Cow::Borrowed(self);
        }
        let mut e = self.clone();
        na_execucao(&mut e);
        // Já está limpa: escrever em JSON não precisa passar de novo.
        e.valores_secretos.clear();
        Cow::Owned(e)
    }
}

/// O cartão que a pessoa vê não mostra a senha.
pub fn no_pedido(e: &mut Execucao) {
    if !e.valores_secretos.is_empty() {
        em(&mut e.pedido, &e.valores_secretos);
    }
}

/// Esconde os valores em tudo o que a execução guarda de texto.
pub fn na_execucao(e: &mut Execucao) {
    let s = std::mem::take(&mut e.valores_secretos);
    if !s.is_empty() {
        e.tarefa = trocar(&e.tarefa, &s);
        e.sistema = trocar(&e.sistema, &s);
        em(&mut e.resposta, &s);
        em(&mut e.erro, &s);
        em(&mut e.mensagens, &s);
        for p in &mut e.passos {
            no_json(&mut p.detalhe, &s);
        }
        e.pendentes = chamadas(&e.pendentes, &s);
        em(&mut e.pedido, &s);
        em(&mut e.trava, &s);
        em(&mut e.plano, &s);
        em(&mut e.motivos_aprovacao, &s);
        em(&mut *e.previas, &s);
        em(&mut e.aviso_circulo, &s);
        em(&mut e.ultima_assinatura, &s);
        em(&mut e.aprovadas, &s);
        em(&mut e.negadas_gancho, &s);
        em(&mut e.negadas_risco, &s);
        em(&mut e.estado_cliente, &s);
        em(&mut e.resposta_estruturada, &s);
        em(&mut e.condicao_termino, &s);
        em(&mut e.arquivo_contexto, &s);
        em(&mut e.dobras, &s);
        em(&mut e.grafo_trabalho, &s);
    }
    e.valores_secretos = s;
}

/// Esconde os valores nos eventos já emitidos e devolve as posições que mudaram. O texto sai
/// aos pedaços, então a senha pode estar partida entre eventos seguidos: junta antes de olhar.
pub fn nos_eventos(eventos: &mut [Value], segredos: &[String]) -> Vec<usize> {
    let mut mudaram = Vec::new();
    if segredos.is_empty() {
        return mudaram;
    }
    let grupo = |v: &Value| {
        v["delta"].is_string().then(|| {
            (
                v["type"].clone(),
                v["messageId"].clone(),
                v["toolCallId"].clone(),
            )
        })
    };
    let mut i = 0;
    while i < eventos.len() {
        let g = grupo(&eventos[i]);
        let mut fim = i + 1;
        while g.is_some() && fim < eventos.len() && grupo(&eventos[fim]) == g {
            fim += 1;
        }
        let inteiro: String = eventos[i..fim]
            .iter()
            .filter_map(|v| v["delta"].as_str())
            .collect();
        let limpo = trocar(&inteiro, segredos);
        if limpo != inteiro {
            eventos[i]["delta"] = json!(limpo);
            for v in &mut eventos[i + 1..fim] {
                *v = json!({"type": "CUSTOM", "name": "zylos.escondido", "value": {}});
            }
            mudaram.extend(i..fim);
        } else {
            for (n, v) in eventos[i..fim].iter_mut().enumerate() {
                let mut novo = v.clone();
                no_json(&mut novo, segredos);
                if novo != *v {
                    *v = novo;
                    mudaram.push(i + n);
                }
            }
        }
        i = fim;
    }
    mudaram
}

#[cfg(test)]
mod testes {
    use super::*;

    fn s(l: &[&str]) -> Vec<String> {
        let mut v = Vec::new();
        for x in l {
            juntar(&mut v, x.to_string());
        }
        v
    }

    #[test]
    fn da_pagina_so_pega_chave_e_senha_do_navegador() {
        let chave = format!("{}{}", "ghp_", "a1B2".repeat(9));
        let lido = format!("Sua chave: {chave}");
        let casos = [
            ("navegador.ler", lido.as_str(), vec![chave.clone()]),
            ("arquivos.ler", lido.as_str(), vec![]),
            ("navegador.ler", "Senha: Esqueci minha senha", vec![]),
            ("navegador.ler", "CPF 529.982.247-25", vec![]),
        ];
        let chamada = |nome: &str| ChamadaFerramenta {
            id: "c1".into(),
            nome: nome.into(),
            argumentos: json!({}),
        };
        for (nome, texto, esperado) in casos {
            assert_eq!(
                da_pagina(&chamada(nome), &Saida::texto(texto)),
                esperado,
                "{nome}"
            );
        }
        // Página lida de dentro de um programa.
        let filho = json!({"chamada": chamada("navegador.ler"), "decisao": crate::governanca::Decisao::liberar(),
            "partes": Saida::texto(lido).partes, "erro": false, "duracao_s": 0.1, "efeito": null});
        let mut programa = Saida::texto("pronto");
        programa.dados = Some(json!({"filhos": [filho]}));
        assert_eq!(da_pagina(&chamada(PROGRAMA), &programa), vec![chave]);
    }

    #[test]
    fn troca_inteiro_e_poupa_pedaco_de_palavra() {
        assert_eq!(
            trocar("em 2012, use 12.", &s(&["12"])),
            format!("em 2012, use {VALOR_ESCONDIDO}.")
        );
        assert_eq!(
            trocar("xSenha#99y", &s(&["Senha#99"])),
            format!("x{VALOR_ESCONDIDO}y")
        );
        // Dentro de um JSON escrito em texto, as aspas viram \".
        assert_eq!(
            trocar(r#"{"texto":"a\"b-c-d"}"#, &s(&["a\"b-c-d"])),
            format!(r#"{{"texto":"{VALOR_ESCONDIDO}"}}"#)
        );
        assert_eq!(
            trocar("segredo123", &s(&["segredo", "segredo123"])),
            VALOR_ESCONDIDO
        );
    }

    #[test]
    fn vazio_e_mascara_nao_viram_segredo() {
        assert!(s(&["", "  ", VALOR_ESCONDIDO]).is_empty());
    }

    #[test]
    fn json_guarda_as_chaves_do_zylos() {
        let mut v = json!({"tipo": "texto", "texto": "texto", "lista": ["o texto"]});
        no_json(&mut v, &s(&["texto"]));
        assert_eq!(
            v,
            json!({"tipo": "texto", "texto": VALOR_ESCONDIDO,
                   "lista": [format!("o {VALOR_ESCONDIDO}")]})
        );
        let mut v = json!({"nome": "x.y", "argumentos": {"nome": "texto"}});
        no_json(&mut v, &s(&["texto"]));
        assert_eq!(v["argumentos"]["nome"], VALOR_ESCONDIDO);
    }

    #[test]
    fn senha_partida_entre_eventos() {
        let ev = |d: &str| json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m", "delta": d});
        let mut l = vec![
            json!({"type": "RUN_STARTED"}),
            ev("a senha é Abr"),
            ev("ico#7"),
            json!({"type": "CUSTOM", "value": {"t": "Abrico#7"}}),
        ];
        assert_eq!(nos_eventos(&mut l, &s(&["Abrico#7"])), vec![1, 2, 3]);
        let tudo = json!(l).to_string();
        assert!(!tudo.contains("Abr") && !tudo.contains("ico#7"), "{tudo}");
        assert_eq!(l.len(), 4);
    }
}
