//! Item 84.4, primeira metade: correções viram aula, com uma parte guardada para prova.
//!
//! Ideia do MakazhanAlpamys/Soup (Apache-2.0): corrigir a resposta do modelo e
//! guardar a correção como aula, reservando uma parte para medir o aprendizado.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::arquivo::{gravar_json, ler_json};
use crate::aula::{palavras, perguntas_das_mensagens, IndiceDaProva};
use crate::conversa_qwen4::Mensagem;

/// Uma resposta do modelo e o que a pessoa disse dela.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Resposta {
    pub id: String,
    pub conversa: String,
    /// A conversa até a pergunta, sem a resposta.
    pub mensagens: Vec<Mensagem>,
    pub resposta: String,
    #[serde(default)]
    pub corrigida: Option<String>,
    #[serde(default)]
    pub gostou: Option<bool>,
    #[serde(default)]
    pub nao_aprender: bool,
    /// A mesma pergunta com outras palavras, para a prova.
    #[serde(default)]
    pub reescritas: Vec<String>,
}

/// Ids das respostas da rodada: as que treinam e as guardadas para prova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plano {
    pub rodada: u32,
    pub treino: Vec<String>,
    pub reservadas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RodadaAberta {
    pub plano: Plano,
    pub ensinadas: BTreeMap<String, String>,
    pub perguntas_reservadas: BTreeSet<String>,
}

/// Memória das rodadas. Guarda ids e impressões sha256, nunca o texto das conversas.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Caderno {
    pub rodada: u32,
    /// Perguntas que já ficaram guardadas uma vez.
    pub vistas: BTreeSet<String>,
    /// Id e impressão do texto ensinado numa rodada aprovada.
    pub aprendidas: BTreeMap<String, String>,
    pub aberta: Option<RodadaAberta>,
}

fn impressao(texto: &str) -> String {
    format!("{:x}", Sha256::digest(texto))
}

/// A mesma pergunta cai sempre do mesmo lado do sorteio, com ou sem pontuação e maiúsculas.
fn chave_sorteio(pergunta: &str) -> String {
    palavras(pergunta).join(" ")
}

fn sorteada(pergunta: &str) -> bool {
    let resumo = Sha256::digest(chave_sorteio(pergunta));
    let numero = resumo
        .iter()
        .take(8)
        .fold(0u64, |n, byte| (n << 8) | u64::from(*byte));
    numero % 100 < 30
}

fn proibida(r: &Resposta) -> bool {
    let marca = |texto: &str| texto.to_lowercase().contains("#nolearn");
    r.nao_aprender
        || marca(&r.resposta)
        || r.corrigida.as_deref().is_some_and(marca)
        || r.reescritas.iter().any(|reescrita| marca(reescrita))
        || r.mensagens
            .iter()
            .any(|m| m.content.as_deref().is_some_and(marca))
}

fn conversas_proibidas(respostas: &[Resposta]) -> HashSet<&str> {
    respostas
        .iter()
        .filter(|r| proibida(r))
        .map(|r| r.conversa.as_str())
        .collect()
}

/// O texto corrigido, quando a pessoa mudou mesmo a resposta.
pub(crate) fn correcao(r: &Resposta) -> Option<&str> {
    r.corrigida
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && *c != r.resposta.trim())
}

/// O que o modelo aprende com esta resposta: a correção ou, sem ela, a resposta aprovada.
fn texto_da_aula(r: &Resposta) -> Option<&str> {
    correcao(r).or_else(|| (r.gostou == Some(true)).then_some(r.resposta.as_str()))
}

struct Candidato<'a> {
    resposta: &'a Resposta,
    correcao: bool,
    perguntas: Vec<String>,
}

impl Candidato<'_> {
    fn ultima(&self) -> &str {
        self.perguntas.last().map_or("", String::as_str)
    }
}

/// Um lado da divisão, com busca por pergunta parecida. Só a pergunta final conta de cada
/// lado: um "oi" no começo de duas conversas não as torna parecidas.
#[derive(Default)]
struct Grupo<'a> {
    ids: HashSet<&'a str>,
    ultimas: IndiceDaProva,
    todas: IndiceDaProva,
}

impl<'a> Grupo<'a> {
    fn incluir(&mut self, candidato: &Candidato<'a>) {
        self.ids.insert(&candidato.resposta.id);
        self.ultimas.incluir(candidato.ultima());
        for pergunta in &candidato.perguntas {
            self.todas.incluir(pergunta);
        }
    }

    fn parece(&self, candidato: &Candidato) -> bool {
        self.todas.procurar(candidato.ultima()).is_some()
            || candidato
                .perguntas
                .iter()
                .any(|pergunta| self.ultimas.procurar(pergunta).is_some())
    }
}

/// Lê uma `Resposta` por linha. Id repetido: vale a última (a pessoa corrigiu de novo).
pub fn ler_respostas(jsonl: &str) -> Result<Vec<Resposta>, String> {
    let mut ordem: Vec<String> = Vec::new();
    let mut por_id: HashMap<String, Resposta> = HashMap::new();
    for (indice, linha) in jsonl.lines().enumerate() {
        let numero = indice + 1;
        if linha.trim().is_empty() {
            continue;
        }
        let r: Resposta =
            serde_json::from_str(linha).map_err(|e| format!("linha {numero} inválida: {e}"))?;
        if r.id.trim().is_empty() {
            return Err(format!("linha {numero}: id vazio"));
        }
        if r.conversa.trim().is_empty() {
            return Err(format!("linha {numero}: conversa vazia"));
        }
        let termina_em_pergunta = r.mensagens.last().is_some_and(|m| {
            m.role == "user" && m.content.as_deref().is_some_and(|c| !c.trim().is_empty())
        });
        if !termina_em_pergunta {
            return Err(format!(
                "linha {numero}: a última mensagem precisa ser a pergunta da pessoa (user, com texto)"
            ));
        }
        if !por_id.contains_key(&r.id) {
            ordem.push(r.id.clone());
        }
        por_id.insert(r.id.clone(), r);
    }
    let respostas: Vec<Resposta> = ordem
        .into_iter()
        .filter_map(|id| por_id.remove(&id))
        .collect();
    recusar_reescrita_trocada(&respostas)?;
    Ok(respostas)
}

/// A mesma reescrita em perguntas diferentes não pergunta a coisa certa em pelo menos uma.
fn recusar_reescrita_trocada(respostas: &[Resposta]) -> Result<(), String> {
    let mut donas: HashMap<Vec<String>, (&str, Vec<String>)> = HashMap::new();
    for r in respostas {
        let pergunta = r.mensagens.last().and_then(|m| m.content.as_deref());
        let pergunta = palavras(pergunta.unwrap_or_default());
        for reescrita in &r.reescritas {
            let (dona, original) = donas
                .entry(palavras(reescrita))
                .or_insert_with(|| (&r.id, pergunta.clone()));
            if *original != pergunta {
                return Err(format!(
                    "{dona} e {} têm perguntas diferentes e a mesma reescrita: {reescrita}",
                    r.id
                ));
            }
        }
    }
    Ok(())
}

impl Caderno {
    pub fn abrir(caminho: &Path) -> Result<Self, String> {
        ler_json(caminho)
    }

    pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
        gravar_json(caminho, self)
    }

    /// Abre uma rodada. Com uma já aberta, devolve o mesmo plano, menos o que as pessoas
    /// proibiram ou apagaram depois dele.
    pub fn planejar(&mut self, respostas: &[Resposta]) -> Result<Plano, String> {
        let proibidas = conversas_proibidas(respostas);
        if let Some(aberta) = &mut self.aberta {
            // sai também a que sumiu da lista: a pessoa apagou a correção ou a conversa
            let valem: HashSet<&str> = respostas
                .iter()
                .filter(|r| !proibidas.contains(r.conversa.as_str()))
                .map(|r| r.id.as_str())
                .collect();
            aberta.plano.treino.retain(|id| valem.contains(id.as_str()));
            aberta
                .plano
                .reservadas
                .retain(|id| valem.contains(id.as_str()));
            aberta.ensinadas.retain(|id, _| valem.contains(id.as_str()));
            return Ok(aberta.plano.clone());
        }

        let candidatos: Vec<Candidato> = respostas
            .iter()
            .filter(|r| !proibidas.contains(r.conversa.as_str()))
            .filter(|r| {
                texto_da_aula(r)
                    .is_some_and(|texto| self.aprendidas.get(&r.id) != Some(&impressao(texto)))
            })
            .map(|resposta| Candidato {
                resposta,
                correcao: correcao(resposta).is_some(),
                perguntas: perguntas_das_mensagens(&resposta.mensagens),
            })
            .collect();
        let (treino, reservadas) = self.dividir(&candidatos);
        if treino.is_empty() {
            return Err("não há nada novo para treinar".to_string());
        }

        self.rodada += 1;
        let mut aberta = RodadaAberta {
            plano: Plano {
                rodada: self.rodada,
                treino: Vec::new(),
                reservadas: Vec::new(),
            },
            ensinadas: BTreeMap::new(),
            perguntas_reservadas: BTreeSet::new(),
        };
        for candidato in &candidatos {
            let id = &candidato.resposta.id;
            if treino.contains(id.as_str()) {
                aberta.plano.treino.push(id.clone());
                let texto = texto_da_aula(candidato.resposta).unwrap_or_default();
                aberta.ensinadas.insert(id.clone(), impressao(texto));
            } else if reservadas.contains(id.as_str()) {
                aberta.plano.reservadas.push(id.clone());
                let chave = chave_sorteio(candidato.ultima());
                aberta.perguntas_reservadas.insert(impressao(&chave));
            }
        }
        let plano = aberta.plano.clone();
        self.aberta = Some(aberta);
        Ok(plano)
    }

    /// Separa quem treina de quem fica guardado, sem deixar no treino nada parecido com uma
    /// pergunta guardada. Quem não couber em nenhum lado espera a próxima rodada.
    fn dividir<'a>(&self, candidatos: &[Candidato<'a>]) -> (HashSet<&'a str>, HashSet<&'a str>) {
        let mut obrigatorias = Grupo::default();
        let mut sorteadas = Vec::new();
        let mut demais = Vec::new();
        for candidato in candidatos {
            let chave = chave_sorteio(candidato.ultima());
            if candidato.correcao && self.vistas.contains(&impressao(&chave)) {
                obrigatorias.incluir(candidato);
            } else if candidato.correcao && sorteada(&chave) {
                sorteadas.push(candidato);
            } else {
                demais.push(candidato);
            }
        }

        mover_enquanto(&mut sorteadas, |candidato| {
            let vai = obrigatorias.parece(candidato);
            if vai {
                obrigatorias.incluir(candidato);
            }
            vai
        });
        let mut reservadas = Grupo::default();
        for candidato in sorteadas {
            reservadas.incluir(candidato);
        }
        mover_enquanto(&mut demais, |candidato| {
            let sai = reservadas.parece(candidato);
            if sai && candidato.correcao && !obrigatorias.parece(candidato) {
                reservadas.incluir(candidato);
            }
            sai
        });

        let mut treino = obrigatorias.ids;
        treino.extend(demais.iter().map(|c| c.resposta.id.as_str()));
        (treino, reservadas.ids)
    }

    /// Encerra a rodada. Recusada, o modelo novo foi descartado e as aulas voltam; as
    /// guardadas viram aula na próxima de qualquer jeito.
    pub fn fechar(&mut self, aprovada: bool) -> Result<(), String> {
        let aberta = self.aberta.take().ok_or("nenhuma rodada aberta")?;
        self.vistas.extend(aberta.perguntas_reservadas);
        if aprovada {
            self.aprendidas.extend(aberta.ensinadas);
        }
        Ok(())
    }
}

/// Tira da lista quem `sai`, repetindo enquanto uma saída puder causar outra.
fn mover_enquanto<T: Copy>(lista: &mut Vec<T>, mut sai: impl FnMut(T) -> bool) {
    loop {
        let antes = lista.len();
        lista.retain(|item| !sai(*item));
        if lista.len() == antes {
            return;
        }
    }
}

/// As aulas da rodada, no formato que `conferir-aula` lê.
pub fn aulas_em_jsonl(plano: &Plano, respostas: &[Resposta]) -> Result<String, String> {
    let por_id: HashMap<&str, &Resposta> = respostas.iter().map(|r| (r.id.as_str(), r)).collect();
    let mut saida = String::new();
    for id in &plano.treino {
        let r = por_id
            .get(id.as_str())
            .copied()
            .ok_or_else(|| format!("id {id} não encontrado"))?;
        let texto = texto_da_aula(r).ok_or_else(|| format!("id {id} não vira aula"))?;
        let mut mensagens: Vec<serde_json::Value> = Vec::with_capacity(r.mensagens.len() + 1);
        for m in &r.mensagens {
            let mut v = serde_json::json!({ "role": m.role, "content": m.content });
            if m.reasoning_content.is_some() {
                v["reasoning_content"] = serde_json::Value::from(m.reasoning_content.clone());
            }
            if !m.tool_calls.is_empty() {
                v["tool_calls"] = serde_json::Value::Array(m.tool_calls.clone());
            }
            mensagens.push(v);
        }
        mensagens.push(serde_json::json!({ "role": "assistant", "content": texto }));
        saida += &serde_json::json!({ "messages": mensagens }).to_string();
        saida.push('\n');
    }
    Ok(saida)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::aula;
    use serde_json::json;

    fn mensagem(role: &str, content: &str) -> serde_json::Value {
        json!({ "role": role, "content": content })
    }

    fn resposta(id: &str, conversa: &str, pergunta: &str, resposta: &str) -> serde_json::Value {
        json!({
            "id": id,
            "conversa": conversa,
            "mensagens": [mensagem("user", pergunta)],
            "resposta": resposta,
        })
    }

    fn com_correcao(base: serde_json::Value, corrigida: &str) -> serde_json::Value {
        let mut v = base;
        v["corrigida"] = json!(corrigida);
        v
    }

    fn com_gostou(base: serde_json::Value, gostou: bool) -> serde_json::Value {
        let mut v = base;
        v["gostou"] = json!(gostou);
        v
    }

    fn jsonl(valores: &[serde_json::Value]) -> String {
        valores
            .iter()
            .map(|v| serde_json::to_string(v).unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn carregar(valores: &[serde_json::Value]) -> Vec<Resposta> {
        ler_respostas(&jsonl(valores)).unwrap()
    }

    fn pergunta_que(sorteia: bool, a_partir_de: u64) -> String {
        let mut n = a_partir_de;
        loop {
            let digest = Sha256::digest(n.to_be_bytes());
            let mut palavra = String::new();
            for byte in digest.iter().take(8) {
                palavra.push_str(&format!("{byte:02x}"));
            }
            let pergunta = format!("pergunta {palavra} numero {n}");
            if sorteada(&pergunta) == sorteia {
                return pergunta;
            }
            n += 1;
        }
    }

    fn caderno_vazio() -> Caderno {
        Caderno::default()
    }

    #[test]
    fn mesma_reescrita_em_perguntas_diferentes_e_erro() {
        let linha = |id: &str, pergunta: &str| {
            serde_json::json!({
                "id": id, "conversa": id, "resposta": "x", "corrigida": "y",
                "mensagens": [{"role": "user", "content": pergunta}],
                "reescritas": ["Que horas abre a piscina?"],
            })
            .to_string()
        };
        let trocada = format!(
            "{}\n{}",
            linha("a", "quando abre?"),
            linha("b", "posso levar o cão?")
        );
        assert!(ler_respostas(&trocada).unwrap_err().contains("a e b"));
        let repetida = format!(
            "{}\n{}",
            linha("a", "quando abre?"),
            linha("b", "Quando abre")
        );
        assert_eq!(ler_respostas(&repetida).unwrap().len(), 2);
    }

    #[test]
    fn sorteio_entre_20_e_40_e_sem_repetidos() {
        let mut valores = Vec::new();
        for n in 0..200u64 {
            let digest = Sha256::digest(n.to_be_bytes());
            let mut palavra = String::new();
            for byte in digest.iter().take(8) {
                palavra.push_str(&format!("{byte:02x}"));
            }
            let pergunta = format!("pergunta {palavra} numero {n}");
            valores.push(com_correcao(
                resposta(&format!("r{n}"), &format!("c{n}"), &pergunta, "resposta"),
                "correcao",
            ));
        }
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano = caderno.planejar(&respostas).unwrap();
        let fracao = plano.reservadas.len() as f64 / 200.0;
        assert!((0.20..=0.40).contains(&fracao), "fracao {fracao}");
        assert!(plano.treino.iter().all(|id| !plano.reservadas.contains(id)));
        assert_eq!(plano.treino.len() + plano.reservadas.len(), 200);
    }

    #[test]
    fn rodada_dois_treina_exatamente_as_reservadas() {
        let mut valores = Vec::new();
        for n in 0..40u64 {
            let pergunta = pergunta_que(n % 2 == 0, n * 1000);
            valores.push(com_correcao(
                resposta(&format!("r{n}"), &format!("c{n}"), &pergunta, "resposta"),
                "correcao",
            ));
        }
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano1 = caderno.planejar(&respostas).unwrap();
        assert!(!plano1.reservadas.is_empty());
        caderno.fechar(true).unwrap();
        let plano2 = caderno.planejar(&respostas).unwrap();
        assert_eq!(plano2.treino, plano1.reservadas);
        assert!(plano2.reservadas.is_empty());
    }

    #[test]
    fn terceira_rodada_sem_nada_novo_da_erro() {
        let valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta_que(false, 1), "resposta"),
            "correcao",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        caderno.planejar(&respostas).unwrap();
        caderno.fechar(true).unwrap();
        assert!(caderno.planejar(&respostas).is_err());
    }

    #[test]
    fn nolearn_exclui_conversa_toda() {
        let mut valores = vec![
            com_correcao(
                resposta("r1", "c1", &pergunta_que(false, 10), "resposta"),
                "correcao",
            ),
            com_correcao(
                resposta("r2", "c1", &pergunta_que(false, 20), "resposta"),
                "correcao",
            ),
            com_correcao(
                resposta("r3", "c2", &pergunta_que(false, 30), "resposta"),
                "correcao",
            ),
        ];
        let mut r1 = valores[0].clone();
        r1["mensagens"][0]["content"] = json!("pergunta #NoLearn");
        valores[0] = r1;
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano = caderno.planejar(&respostas).unwrap();
        assert_eq!(plano.treino, vec!["r3".to_string()]);
        assert!(plano.reservadas.is_empty());
    }

    #[test]
    fn nolearn_depois_da_rodada_aberta_tira_do_plano() {
        let valores = vec![
            com_correcao(
                resposta("r1", "c1", &pergunta_que(false, 10), "resposta"),
                "correcao",
            ),
            com_correcao(
                resposta("r2", "c2", &pergunta_que(false, 20), "resposta"),
                "correcao",
            ),
        ];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano1 = caderno.planejar(&respostas).unwrap();
        assert_eq!(plano1.treino.len(), 2);
        let mut nova = valores[0].clone();
        nova["id"] = json!("r9");
        nova["nao_aprender"] = json!(true);
        let respostas2 = carregar(&[valores[0].clone(), nova, valores[1].clone()]);
        let plano2 = caderno.planejar(&respostas2).unwrap();
        assert_eq!(plano2.treino, vec!["r2".to_string()]);
        caderno.fechar(true).unwrap();
        assert!(!caderno.aprendidas.contains_key("r1"));
    }

    #[test]
    fn correcao_apagada_sai_da_rodada_aberta() {
        let valores: Vec<_> = [("r1", 10), ("r2", 20)]
            .into_iter()
            .map(|(id, n)| {
                let r = resposta(id, id, &pergunta_que(false, n), "resposta");
                com_correcao(r, "correcao")
            })
            .collect();
        let mut caderno = caderno_vazio();
        caderno.planejar(&carregar(&valores)).unwrap();
        let restou = carregar(&valores[1..]);
        let plano = caderno.planejar(&restou).unwrap();
        assert_eq!(plano.treino, vec!["r2".to_string()]);
        assert!(aulas_em_jsonl(&plano, &restou).is_ok());
    }

    /// Pergunta longa sorteada e uma versão com uma palavra a mais que não é sorteada.
    fn par_parecido() -> (String, String) {
        (0..)
            .map(|n| {
                let base = format!("como faço para trocar a senha do cofre número {n} da loja");
                let quase = format!("{base} hoje");
                (base, quase)
            })
            .find(|(base, quase)| sorteada(base) && !sorteada(quase))
            .unwrap()
    }

    fn treina_sempre() -> serde_json::Value {
        com_correcao(
            resposta("livre", "cl", &pergunta_que(false, 5000), "resposta"),
            "correcao",
        )
    }

    #[test]
    fn pergunta_quase_igual_fica_reservada_junto() {
        let (base, quase) = par_parecido();
        let respostas = carregar(&[
            com_correcao(resposta("r1", "c1", &base, "resposta"), "correcao"),
            com_correcao(resposta("r2", "c2", &quase, "resposta"), "correcao"),
            treina_sempre(),
        ]);
        let plano = caderno_vazio().planejar(&respostas).unwrap();
        assert_eq!(plano.reservadas, ["r1", "r2"]);
        assert_eq!(plano.treino, ["livre"]);
    }

    #[test]
    fn mesmo_cumprimento_nao_junta_conversas() {
        let conversa = |id: &str, pergunta: &str| {
            json!({
                "id": id, "conversa": id, "resposta": "resposta", "corrigida": "correcao",
                "mensagens": [
                    mensagem("user", "oi"),
                    mensagem("assistant", "olá"),
                    mensagem("user", pergunta),
                ],
            })
        };
        let respostas = carregar(&[
            conversa("a", &pergunta_que(true, 1)),
            conversa("b", &pergunta_que(false, 1)),
        ]);
        let plano = caderno_vazio().planejar(&respostas).unwrap();
        assert_eq!(plano.reservadas, ["a"]);
        assert_eq!(plano.treino, ["b"]);
    }

    #[test]
    fn so_com_guardadas_nao_abre_rodada() {
        let respostas = carregar(&[com_correcao(
            resposta("r1", "c1", &pergunta_que(true, 1), "resposta"),
            "correcao",
        )]);
        let mut caderno = caderno_vazio();
        assert!(caderno.planejar(&respostas).is_err());
        assert_eq!(caderno, caderno_vazio());
    }

    #[test]
    fn gostou_parecido_com_reservada_espera() {
        let base = pergunta_que(true, 200);
        let valores = vec![
            com_correcao(resposta("r1", "c1", &base, "resposta"), "correcao"),
            com_gostou(resposta("r2", "c2", &base, "resposta"), true),
            treina_sempre(),
        ];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano1 = caderno.planejar(&respostas).unwrap();
        assert!(plano1.reservadas.contains(&"r1".to_string()));
        assert!(!plano1.treino.contains(&"r2".to_string()));
        assert!(!plano1.reservadas.contains(&"r2".to_string()));
        caderno.fechar(true).unwrap();
        let plano2 = caderno.planejar(&respostas).unwrap();
        assert!(plano2.treino.contains(&"r2".to_string()));
    }

    #[test]
    fn rodada_recusada_repete_as_aulas() {
        let valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta_que(false, 300), "resposta"),
            "correcao",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano1 = caderno.planejar(&respostas).unwrap();
        caderno.fechar(false).unwrap();
        let plano2 = caderno.planejar(&respostas).unwrap();
        assert_eq!(plano2.treino, plano1.treino);
    }

    #[test]
    fn replanejar_com_rodada_aberta_devolve_mesmo_plano() {
        let valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta_que(false, 400), "resposta"),
            "correcao",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano1 = caderno.planejar(&respostas).unwrap();
        let mut nova = valores[0].clone();
        nova["id"] = json!("r2");
        nova["conversa"] = json!("c2");
        let respostas2 = carregar(&[valores[0].clone(), nova]);
        let plano2 = caderno.planejar(&respostas2).unwrap();
        assert_eq!(plano2, plano1);
    }

    #[test]
    fn correcao_reescrita_depois_de_aprendida_volta() {
        let mut valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta_que(false, 500), "resposta"),
            "correcao um",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        caderno.planejar(&respostas).unwrap();
        caderno.fechar(true).unwrap();
        assert!(caderno.planejar(&respostas).is_err());
        valores[0]["corrigida"] = json!("correcao dois");
        let respostas2 = carregar(&valores);
        let plano = caderno.planejar(&respostas2).unwrap();
        assert_eq!(plano.treino, vec!["r1".to_string()]);
    }

    #[test]
    fn aulas_passam_em_ler_aulas() {
        let valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta_que(false, 600), "resposta"),
            "correcao",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        let plano = caderno.planejar(&respostas).unwrap();
        let jsonl = aulas_em_jsonl(&plano, &respostas).unwrap();
        let aulas = aula::ler_aulas(&jsonl).unwrap();
        assert_eq!(aulas.len(), 1);
        // A ordem das chaves muda conforme o serde_json do workspace preserva a ordem ou não.
        let linha: serde_json::Value = serde_json::from_str(jsonl.lines().next().unwrap()).unwrap();
        assert_eq!(
            linha["messages"][1],
            json!({"role": "assistant", "content": "correcao"}),
            "{jsonl}"
        );
    }

    #[test]
    fn caderno_gravado_nao_contem_texto_da_pergunta() {
        let pergunta = pergunta_que(false, 700);
        let valores = vec![com_correcao(
            resposta("r1", "c1", &pergunta, "resposta"),
            "correcao",
        )];
        let respostas = carregar(&valores);
        let mut caderno = caderno_vazio();
        caderno.planejar(&respostas).unwrap();
        let caminho =
            std::env::temp_dir().join(format!("zylos-caderno-{}.json", std::process::id()));
        caderno.gravar(&caminho).unwrap();
        let texto = std::fs::read_to_string(&caminho).unwrap();
        assert!(!texto.contains(&pergunta));
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn correcao_parecida_com_os_dois_lados_espera() {
        let ja_guardada = pergunta_que(true, 800);
        let nova = pergunta_que(true, 900);
        let primeira = com_correcao(resposta("r1", "c1", &ja_guardada, "resposta"), "correcao");
        let mut caderno = caderno_vazio();
        let plano = caderno
            .planejar(&carregar(&[primeira.clone(), treina_sempre()]))
            .unwrap();
        assert_eq!(plano.reservadas, ["r1"]);
        caderno.fechar(true).unwrap();

        // agora r1 treina por obrigação, r2 fica guardada e r3 parece com as duas
        let r3 = json!({
            "id": "r3", "conversa": "c3", "resposta": "resposta", "corrigida": "correcao",
            "mensagens": [
                mensagem("user", &ja_guardada),
                mensagem("assistant", "resposta"),
                mensagem("user", &nova),
                mensagem("assistant", "resposta"),
                mensagem("user", &pergunta_que(false, 7000)),
            ],
        });
        let respostas = carregar(&[
            primeira,
            treina_sempre(),
            com_correcao(resposta("r2", "c2", &nova, "resposta"), "correcao"),
            r3,
        ]);
        let plano = caderno.planejar(&respostas).unwrap();
        assert_eq!(plano.treino, ["r1"]);
        assert_eq!(plano.reservadas, ["r2"]);
        caderno.fechar(true).unwrap();
        assert_eq!(caderno.planejar(&respostas).unwrap().treino, ["r2", "r3"]);
    }

    #[test]
    fn leitura_recusa_linha_ruim_e_fica_com_a_ultima_correcao() {
        let boa = resposta("r1", "c1", "pergunta", "resposta");
        let respostas = carregar(&[boa.clone(), com_correcao(boa.clone(), "nova")]);
        assert_eq!(respostas.len(), 1);
        assert_eq!(respostas[0].corrigida.as_deref(), Some("nova"));
        let sem_pergunta = json!({
            "id": "r2", "conversa": "c", "resposta": "r", "mensagens": [mensagem("assistant", "a")],
        });
        let erro = ler_respostas(&jsonl(&[boa, sem_pergunta])).unwrap_err();
        assert!(erro.starts_with("linha 2"), "{erro}");
        assert!(ler_respostas("{}").is_err());
    }
}
