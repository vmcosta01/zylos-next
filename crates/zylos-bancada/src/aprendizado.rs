//! Item 84.4, segunda metade: julgar se a versão nova aprendeu a ideia das
//! correções ou só decorou a pergunta. Ideia de MakazhanAlpamys/Soup
//! (Apache-2.0), escrita do zero.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::aula::{palavras, perguntas_das_mensagens};
use crate::conversa_qwen4::Mensagem;
use crate::corpus::{Tarefa, Verificador};
use crate::correcoes::{correcao, Plano, Resposta};
use crate::estatistica::mcnemar_exato;
use crate::medicao::Medida;

// Palavras vazias: não contam como conteúdo da correção. "não", "nem",
// "sem" e "nunca" ficam de fora de propósito: são o ponto da correção.
const VAZIAS: &[&str] = &[
    "a", "o", "os", "as", "um", "uma", "de", "do", "da", "dos", "das", "e", "ou", "em", "no", "na",
    "nos", "nas", "por", "para", "com", "que", "se", "é", "ser", "foi", "ao", "à", "aos", "às",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Aprendizado {
    pub iguais: Placar,
    pub reescritas: Placar,
    pub guardadas: Placar,
    pub conclusao: Conclusao,
    /// Sem vereditos de um juiz, a conta é só pelas palavras da correção.
    pub pelas_palavras: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placar {
    pub correcoes: usize,
    pub antes: f64,
    pub depois: f64,
    pub melhoraram: usize,
    pub pioraram: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conclusao {
    Aprendeu,
    Decorou,
    NaoAprendeu,
    PiorouNasGuardadas,
    NaoMedido { motivo: String },
}

impl Aprendizado {
    pub fn aprovado(&self) -> bool {
        self.conclusao == Conclusao::Aprendeu
    }

    pub fn em_markdown(&self) -> String {
        let mut s = String::from(
            "| tipo | correções | acerto antes | acerto depois | melhoraram | pioraram |\n\
             |---|---|---|---|---|---|\n",
        );
        for (rotulo, p) in [
            ("perguntas iguais às da aula", &self.iguais),
            ("com outras palavras", &self.reescritas),
            ("guardadas", &self.guardadas),
        ] {
            s.push_str(&format!(
                "| {} | {} | {:.0}% | {:.0}% | {} | {} |\n",
                rotulo,
                p.correcoes,
                p.antes * 100.0,
                p.depois * 100.0,
                p.melhoraram,
                p.pioraram
            ));
        }
        s.push('\n');
        s.push_str(&frase_final(&self.conclusao));
        if self.pelas_palavras {
            s.push_str(
                "\n\nJulgado só pelas palavras, que recusa respostas certas e curtas. Para decidir, \
                 use um juiz: `correcoes para-o-juiz` e depois `julgar --vereditos`.",
            );
        }
        s
    }
}

fn frase_final(c: &Conclusao) -> String {
    match c {
        Conclusao::Aprendeu => String::from(
            "A versão nova aprendeu a ideia das correções: acerta também com outras palavras.",
        ),
        Conclusao::Decorou => String::from(
            "A versão nova só decorou: acerta a pergunta igual, mas erra a mesma pergunta com outras palavras.",
        ),
        Conclusao::NaoAprendeu => String::from(
            "A versão nova não mostrou melhora clara nas correções.",
        ),
        Conclusao::PiorouNasGuardadas => String::from(
            "A versão nova piorou nas correções guardadas, que não foram usadas no treino.",
        ),
        Conclusao::NaoMedido { motivo } => {
            format!("Não deu para julgar: {motivo}.")
        }
    }
}

/// O lado `a` ganhou mais do que a sorte explica (teste do sinal unilateral, 5%).
fn claro(a: usize, b: usize) -> bool {
    a + b >= 5 && a > b && mcnemar_exato(a as u64, b as u64) / 2.0 < 0.05
}

// Tira o pensamento: blocos fechados somem; sobrando só `</think>`, vale o
// que vem depois do último; sobrando só `<think>` aberto, vale o que vem antes.
fn sem_pensamento(texto: &str) -> String {
    let mut s = texto.to_string();
    while let Some(ab) = s.find("<think>") {
        let Some(fe) = s[ab..].find("</think>") else {
            // `<think>` sem fechamento: vale o que vem antes dele.
            s.truncate(ab);
            break;
        };
        let fim = ab + fe + "</think>".len();
        s.replace_range(ab..fim, "");
    }
    if let Some(pos) = s.rfind("</think>") {
        s = s[pos + "</think>".len()..].to_string();
    }
    s
}

fn palavras_uteis(texto: &str) -> HashSet<String> {
    palavras(texto)
        .into_iter()
        .filter(|p| !VAZIAS.contains(&p.as_str()))
        .collect()
}

/// Como saber, pelas palavras, se uma resposta traz o que a correção ensinou.
struct Criterio {
    acrescentadas: HashSet<String>,
    todas: HashSet<String>,
}

impl Criterio {
    /// `None` quando a correção só tirou palavras ou mudou a ordem: aí não há o que procurar.
    fn da(resposta: &Resposta) -> Option<Self> {
        let todas = palavras_uteis(correcao(resposta)?);
        let originais = palavras_uteis(&resposta.resposta);
        let acrescentadas: HashSet<String> = todas.difference(&originais).cloned().collect();
        (!acrescentadas.is_empty()).then_some(Criterio {
            acrescentadas,
            todas,
        })
    }

    /// Metade das palavras acrescentadas. Com uma só ("não"), também metade da correção
    /// toda, senão qualquer resposta com essa palavra passaria.
    fn acerta(&self, texto: &str) -> bool {
        let ditas = palavras_uteis(&sem_pensamento(texto));
        let metade = |esperadas: &HashSet<String>| {
            ditas.intersection(esperadas).count() * 2 >= esperadas.len()
        };
        metade(&self.acrescentadas) && (self.acrescentadas.len() > 1 || metade(&self.todas))
    }
}

fn eh_instrucao(m: &Mensagem) -> bool {
    m.role == "system" || m.role == "developer"
}

fn sistema(mensagens: &[Mensagem]) -> Option<String> {
    let partes: Vec<&str> = mensagens
        .iter()
        .filter(|m| eh_instrucao(m))
        .filter_map(|m| m.content.as_deref())
        .collect();
    (!partes.is_empty()).then(|| partes.join("\n\n"))
}

/// A conversa num texto só, com `pergunta` no lugar da última mensagem.
fn montar_pedido(mensagens: &[Mensagem], pergunta: &str) -> String {
    let anteriores: String = mensagens[..mensagens.len().saturating_sub(1)]
        .iter()
        .filter(|m| !eh_instrucao(m))
        .map(|m| {
            let quem = match m.role.as_str() {
                "user" => "Pessoa",
                "assistant" => "Assistente",
                _ => "Ferramenta",
            };
            format!("{quem}: {}\n", m.content.as_deref().unwrap_or_default())
        })
        .collect();
    if anteriores.is_empty() {
        return pergunta.to_string();
    }
    format!(
        "Conversa até aqui:\n{anteriores}Pessoa: {pergunta}\nResponda à última mensagem da pessoa."
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    Igual,
    Reescrita,
    Guardada,
}

struct Questao {
    tipo: Tipo,
    criterio: Criterio,
    corrigida: String,
    tarefas: Vec<Tarefa>,
}

fn montar_questoes(plano: &Plano, respostas: &[Resposta]) -> Result<Vec<Questao>, String> {
    let por_id: HashMap<&str, &Resposta> = respostas.iter().map(|r| (r.id.as_str(), r)).collect();
    let buscar = |id: &String| {
        if id.contains('#') {
            return Err(format!("id com # não pode entrar na prova: {id}"));
        }
        por_id
            .get(id.as_str())
            .copied()
            .ok_or_else(|| format!("a rodada cita {id}, que não está nas respostas"))
    };
    let mut questoes = Vec::new();
    let mut incluir = |r: &Resposta, tipo: Tipo, perguntas: Vec<(String, String)>| {
        let (Some(criterio), Some(corrigida)) = (Criterio::da(r), correcao(r)) else {
            return;
        };
        if perguntas.is_empty() {
            return;
        }
        let tarefas = perguntas
            .into_iter()
            .map(|(sufixo, pergunta)| Tarefa {
                id: format!("{}#{sufixo}", r.id),
                categoria: match tipo {
                    Tipo::Guardada => "guardada".to_string(),
                    Tipo::Igual | Tipo::Reescrita => "treino".to_string(),
                },
                sistema: sistema(&r.mensagens),
                pedido: montar_pedido(&r.mensagens, &pergunta),
                max_tokens: 512,
                // o corpus exige um verificador; quem julga de verdade é o juiz ou o `Criterio`
                verificador: Verificador::Contem {
                    termos: vec![corrigida.to_string()],
                },
            })
            .collect();
        questoes.push(Questao {
            tipo,
            criterio,
            corrigida: corrigida.to_string(),
            tarefas,
        });
    };
    for id in &plano.treino {
        let r = buscar(id)?;
        let pergunta = ultima_pergunta(r);
        incluir(r, Tipo::Igual, vec![("igual".to_string(), pergunta)]);
        incluir(r, Tipo::Reescrita, reescritas_validas(r));
    }
    for id in &plano.reservadas {
        let r = buscar(id)?;
        let pergunta = ultima_pergunta(r);
        incluir(r, Tipo::Guardada, vec![("guardada".to_string(), pergunta)]);
    }
    Ok(questoes)
}

fn ultima_pergunta(r: &Resposta) -> String {
    perguntas_das_mensagens(&r.mensagens)
        .pop()
        .unwrap_or_default()
}

/// Reescritas que servem de prova: diferentes entre si e da pergunta da aula, sem entregar a resposta.
fn reescritas_validas(r: &Resposta) -> Vec<(String, String)> {
    let Some(criterio) = Criterio::da(r) else {
        return Vec::new();
    };
    let mut usadas = HashSet::from([palavras(&ultima_pergunta(r))]);
    r.reescritas
        .iter()
        .filter(|reescrita| {
            let ditas = palavras(reescrita);
            !ditas.is_empty() && !criterio.acerta(reescrita) && usadas.insert(ditas)
        })
        .enumerate()
        .map(|(i, reescrita)| (format!("r{}", i + 1), reescrita.clone()))
        .collect()
}

/// A prova da rodada, no formato que o comando `medir` lê.
pub fn prova_das_correcoes(plano: &Plano, respostas: &[Resposta]) -> Result<Vec<Tarefa>, String> {
    Ok(montar_questoes(plano, respostas)?
        .into_iter()
        .flat_map(|questao| questao.tarefas)
        .collect())
}

/// Medidas que valem, por tarefa e rodada. Medida repetida: vale a última.
type PorTarefa<'a> = HashMap<&'a str, BTreeMap<u32, &'a Medida>>;

fn agrupar<'a>(medidas: &'a [Medida], prova: &HashSet<&str>) -> PorTarefa<'a> {
    let mut grupos = PorTarefa::new();
    for m in medidas {
        if !m.aquecimento && m.enchimento_tokens == 0 && prova.contains(m.tarefa.as_str()) {
            grupos.entry(&m.tarefa).or_default().insert(m.rodada, m);
        }
    }
    grupos
}

/// Uma resposta para o juiz. Nenhum campo diz se ela é da versão de antes ou da nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParaJulgar {
    pub id: String,
    pub pergunta: String,
    pub corrigida: String,
    pub resposta: String,
}

/// O que o juiz disse de cada resposta, por `ParaJulgar::id`.
pub type Vereditos = HashMap<String, bool>;

#[derive(Deserialize)]
struct Veredito {
    id: String,
    acertou: bool,
}

pub fn ler_vereditos(jsonl: &str) -> Result<Vereditos, String> {
    let mut vereditos = Vereditos::new();
    for (indice, linha) in jsonl.lines().enumerate() {
        if linha.trim().is_empty() {
            continue;
        }
        let numero = indice + 1;
        let Veredito { id, acertou } =
            serde_json::from_str(linha).map_err(|e| format!("linha {numero} inválida: {e}"))?;
        if vereditos.get(&id).is_some_and(|&antes| antes != acertou) {
            return Err(format!(
                "linha {numero}: {id} tem dois vereditos contrários"
            ));
        }
        vereditos.insert(id, acertou);
    }
    Ok(vereditos)
}

/// A mesma resposta à mesma pergunta tem o mesmo id nas duas versões.
fn id_para_juiz(tarefa: &str, resposta: &str) -> String {
    // 16 letras bastam para não repetir, e o juiz tem de copiar o id sem errar
    let resumo = format!("{:x}", Sha256::digest(format!("{tarefa}\0{resposta}")));
    resumo[..16].to_string()
}

/// Fração das rodadas certas, em média, nas tarefas da questão.
fn acerto(
    questao: &Questao,
    medidas: &PorTarefa,
    vereditos: Option<&Vereditos>,
) -> Result<f64, String> {
    let mut soma = 0.0;
    for tarefa in &questao.tarefas {
        let rodadas = &medidas[tarefa.id.as_str()];
        let mut certas = 0;
        for m in rodadas.values() {
            let certa = match vereditos {
                None => questao.criterio.acerta(&m.tempos.texto),
                Some(v) => {
                    let id = id_para_juiz(&tarefa.id, &sem_pensamento(&m.tempos.texto));
                    *v.get(&id)
                        .ok_or_else(|| format!("falta o veredito de {id} ({})", tarefa.id))?
                }
            };
            certas += usize::from(certa);
        }
        soma += certas as f64 / rodadas.len() as f64;
    }
    Ok(soma / questao.tarefas.len() as f64)
}

/// Os dois lados fizeram a mesma prova: mesmas tarefas, rodadas e temperatura, sem erro.
fn conferir_medidas(
    prova: &HashSet<&str>,
    antes: &PorTarefa,
    depois: &PorTarefa,
) -> Result<(), String> {
    let mut temperatura = None;
    for tarefa in prova {
        let (Some(a), Some(d)) = (antes.get(tarefa), depois.get(tarefa)) else {
            return Err(format!("falta medida de {tarefa}"));
        };
        if !a.keys().eq(d.keys()) {
            return Err(format!("{tarefa} tem rodadas diferentes nos dois modelos"));
        }
        for m in a.values().chain(d.values()) {
            if let Some(erro) = &m.erro {
                return Err(format!("a medida de {tarefa} deu erro: {erro}"));
            }
            if *temperatura.get_or_insert(m.temperatura) != m.temperatura {
                return Err("os dois modelos precisam ser medidos na mesma temperatura".to_string());
            }
        }
    }
    Ok(())
}

/// As duas versões na mesma prova, já conferidas.
struct Comparacao<'a> {
    questoes: Vec<Questao>,
    antes: PorTarefa<'a>,
    depois: PorTarefa<'a>,
}

impl<'a> Comparacao<'a> {
    fn nova(
        plano: &Plano,
        respostas: &[Resposta],
        antes: &'a [Medida],
        depois: &'a [Medida],
    ) -> Result<Self, String> {
        let questoes = montar_questoes(plano, respostas)?;
        let prova: HashSet<&str> = questoes
            .iter()
            .flat_map(|questao| &questao.tarefas)
            .map(|tarefa| tarefa.id.as_str())
            .collect();
        let (antes, depois) = (agrupar(antes, &prova), agrupar(depois, &prova));
        conferir_medidas(&prova, &antes, &depois)?;
        Ok(Self {
            questoes,
            antes,
            depois,
        })
    }

    fn placar(&self, tipo: Tipo, vereditos: Option<&Vereditos>) -> Result<Placar, String> {
        let pares = self
            .questoes
            .iter()
            .filter(|questao| questao.tipo == tipo)
            .map(|questao| {
                Ok((
                    acerto(questao, &self.antes, vereditos)?,
                    acerto(questao, &self.depois, vereditos)?,
                ))
            })
            .collect::<Result<Vec<(f64, f64)>, String>>()?;
        let total = pares.len().max(1) as f64;
        Ok(Placar {
            correcoes: pares.len(),
            antes: pares.iter().map(|p| p.0).sum::<f64>() / total,
            depois: pares.iter().map(|p| p.1).sum::<f64>() / total,
            melhoraram: pares.iter().filter(|p| p.1 > p.0 + 1e-9).count(),
            pioraram: pares.iter().filter(|p| p.0 > p.1 + 1e-9).count(),
        })
    }
}

/// As respostas das duas versões para outro modelo julgar, sem repetição. A ordem é a do
/// id, que mistura as versões.
pub fn para_o_juiz(
    plano: &Plano,
    respostas: &[Resposta],
    antes: &[Medida],
    depois: &[Medida],
) -> Result<Vec<ParaJulgar>, String> {
    let comparacao = Comparacao::nova(plano, respostas, antes, depois)?;
    let mut fila = BTreeMap::new();
    for questao in &comparacao.questoes {
        for tarefa in &questao.tarefas {
            let id = tarefa.id.as_str();
            let rodadas = comparacao.antes[id].values();
            for m in rodadas.chain(comparacao.depois[id].values()) {
                let resposta = sem_pensamento(&m.tempos.texto);
                let item = ParaJulgar {
                    id: id_para_juiz(id, &resposta),
                    pergunta: tarefa.pedido.clone(),
                    corrigida: questao.corrigida.clone(),
                    resposta,
                };
                fila.insert(item.id.clone(), item);
            }
        }
    }
    Ok(fila.into_values().collect())
}

/// Compara o modelo de antes com o treinado, na prova da rodada. Sem `vereditos`, a
/// resposta é julgada pelas palavras da correção.
pub fn julgar_aprendizado(
    plano: &Plano,
    respostas: &[Resposta],
    antes: &[Medida],
    depois: &[Medida],
    vereditos: Option<&Vereditos>,
) -> Result<Aprendizado, String> {
    let comparacao = Comparacao::nova(plano, respostas, antes, depois)?;
    let iguais = comparacao.placar(Tipo::Igual, vereditos)?;
    let reescritas = comparacao.placar(Tipo::Reescrita, vereditos)?;
    let guardadas = comparacao.placar(Tipo::Guardada, vereditos)?;
    let conclusao = concluir(&iguais, &reescritas, &guardadas);
    Ok(Aprendizado {
        iguais,
        reescritas,
        guardadas,
        conclusao,
        pelas_palavras: vereditos.is_none(),
    })
}

fn concluir(iguais: &Placar, reescritas: &Placar, guardadas: &Placar) -> Conclusao {
    if guardadas.correcoes < 5 {
        return Conclusao::NaoMedido {
            motivo: format!(
                "só {} correções guardadas podem ser julgadas, e são precisas 5",
                guardadas.correcoes
            ),
        };
    }
    if reescritas.correcoes < 5 {
        return Conclusao::NaoMedido {
            motivo: format!(
                "só {} correções têm a pergunta com outras palavras, e são precisas 5",
                reescritas.correcoes
            ),
        };
    }
    if claro(guardadas.pioraram, guardadas.melhoraram) {
        return Conclusao::PiorouNasGuardadas;
    }
    if claro(reescritas.melhoraram, reescritas.pioraram) {
        return Conclusao::Aprendeu;
    }
    if claro(iguais.melhoraram, iguais.pioraram) {
        return Conclusao::Decorou;
    }
    Conclusao::NaoAprendeu
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::leitura::Tempos;

    fn resposta(id: &str, pergunta: &str, corrigida: &str, reescritas: Vec<&str>) -> Resposta {
        Resposta {
            id: id.to_string(),
            conversa: String::new(),
            mensagens: vec![Mensagem::nova("user", pergunta)],
            resposta: String::from("resposta original"),
            corrigida: Some(corrigida.to_string()),
            gostou: None,
            nao_aprender: false,
            reescritas: reescritas.into_iter().map(str::to_string).collect(),
        }
    }

    fn medida(tarefa: &str, rodada: u32, texto: &str) -> Medida {
        Medida {
            tarefa: tarefa.to_string(),
            categoria: String::new(),
            rodada,
            aquecimento: false,
            enchimento_tokens: 0,
            tempos: Tempos {
                texto: texto.to_string(),
                raciocinio: String::new(),
                ..Default::default()
            },
            acertou: false,
            erro: None,
            temperatura: 0.0,
            semente: 0,
        }
    }

    fn plano(treino: Vec<&str>, reservadas: Vec<&str>) -> Plano {
        Plano {
            rodada: 1,
            treino: treino.into_iter().map(str::to_string).collect(),
            reservadas: reservadas.into_iter().map(str::to_string).collect(),
        }
    }

    // 5 correções de treino e 5 guardadas, cada uma com uma reescrita.
    fn cenario() -> (Plano, Vec<Resposta>) {
        let mut respostas = Vec::new();
        let mut treino = Vec::new();
        for i in 0..5 {
            let id = format!("t{i}");
            treino.push(id.clone());
            respostas.push(resposta(
                &id,
                &format!("pergunta {i} sobre gatos"),
                &format!("gatos dormem muito e gostam de carinho {i}"),
                vec![&format!("como os gatos {i} se comportam")],
            ));
        }
        let mut reservadas = Vec::new();
        for i in 0..5 {
            let id = format!("g{i}");
            reservadas.push(id.clone());
            respostas.push(resposta(
                &id,
                &format!("pergunta guardada {i} sobre pães"),
                &format!("pães fermentam devagar e ficam macios {i}"),
                vec![],
            ));
        }
        (
            plano(
                treino.iter().map(|s| s.as_str()).collect(),
                reservadas.iter().map(|s| s.as_str()).collect(),
            ),
            respostas,
        )
    }

    fn medidas_para(prova: &[Tarefa], texto: &str) -> Vec<Medida> {
        prova.iter().map(|t| medida(&t.id, 1, texto)).collect()
    }

    #[test]
    fn claro_basico() {
        assert!(claro(5, 0));
        assert!(!claro(4, 0));
        assert!(!claro(4, 1));
        assert!(!claro(0, 5));
        assert!(!claro(3000, 3000));
    }

    #[test]
    fn sem_pensamento_casos() {
        assert_eq!(sem_pensamento("antes<think>x</think>depois"), "antesdepois");
        assert_eq!(sem_pensamento("x</think>depois"), "depois");
        assert_eq!(sem_pensamento("antes<think>x"), "antes");
    }

    #[test]
    fn resposta_curta_e_certa_passa_com_o_juiz() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let depois: Vec<Medida> = prova
            .iter()
            .map(|t| {
                let texto = if t.id.ends_with("#igual") {
                    "gatos dormem muito e gostam de carinho"
                } else {
                    "<think>hum</think>é isso"
                };
                medida(&t.id, 1, texto)
            })
            .collect();
        let julgar = |v| julgar_aprendizado(&plano, &respostas, &antes, &depois, v).unwrap();
        let sem_juiz = julgar(None);
        assert_eq!(sem_juiz.conclusao, Conclusao::Decorou);
        assert!(sem_juiz.em_markdown().contains("--vereditos"));

        let vereditos: Vereditos = para_o_juiz(&plano, &respostas, &antes, &depois)
            .unwrap()
            .into_iter()
            .map(|p| {
                (
                    p.id,
                    p.resposta == "é isso" || p.resposta.starts_with("gatos"),
                )
            })
            .collect();
        let com_juiz = julgar(Some(&vereditos));
        assert_eq!(com_juiz.conclusao, Conclusao::Aprendeu);
        assert!(!com_juiz.em_markdown().contains("--vereditos"));
    }

    #[test]
    fn veredito_que_falta_e_erro() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let medidas = medidas_para(&prova, "nada");
        let mut vereditos: Vereditos = para_o_juiz(&plano, &respostas, &medidas, &medidas)
            .unwrap()
            .into_iter()
            .map(|p| (p.id, false))
            .collect();
        let um = vereditos.keys().next().unwrap().clone();
        vereditos.remove(&um);
        let erro = julgar_aprendizado(&plano, &respostas, &medidas, &medidas, Some(&vereditos))
            .unwrap_err();
        assert!(erro.contains(&um), "{erro}");
    }

    #[test]
    fn juiz_ve_todas_as_respostas_sem_saber_a_versao() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let mut depois = antes.clone();
        depois[0].tempos.texto = "outra".to_string();
        let ida = para_o_juiz(&plano, &respostas, &antes, &depois).unwrap();
        // repetida nas duas versões, a resposta é julgada uma vez só
        assert_eq!(ida.len(), prova.len() + 1);
        assert!(ida
            .iter()
            .all(|p| p.corrigida.contains("devagar") || p.corrigida.contains("dormem")));
        // trocar as versões de lado não muda nada do que o juiz vê
        assert_eq!(
            ida,
            para_o_juiz(&plano, &respostas, &depois, &antes).unwrap()
        );
    }

    #[test]
    fn vereditos_contrarios_sao_erro() {
        let bom = "{\"id\":\"a\",\"acertou\":true}\n\n{\"id\":\"a\",\"acertou\":true}\n";
        assert_eq!(
            ler_vereditos(bom).unwrap(),
            Vereditos::from([("a".into(), true)])
        );
        let ruim = format!("{bom}{{\"id\":\"a\",\"acertou\":false}}");
        assert!(ler_vereditos(&ruim).unwrap_err().contains("linha 4"));
        assert!(ler_vereditos("{\"id\":\"a\"}").is_err());
    }

    #[test]
    fn so_decorou() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let depois: Vec<Medida> = prova
            .iter()
            .map(|t| {
                let texto = if t.id.ends_with("#igual") {
                    "gatos dormem muito e gostam de carinho"
                } else {
                    "nada"
                };
                medida(&t.id, 1, texto)
            })
            .collect();
        let r = julgar_aprendizado(&plano, &respostas, &antes, &depois, None).unwrap();
        assert_eq!(r.conclusao, Conclusao::Decorou);
        assert!(!r.aprovado());
    }

    #[test]
    fn aprendeu() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let depois: Vec<Medida> = prova
            .iter()
            .map(|t| {
                let texto = if t.id.contains("#guardada") {
                    "pães fermentam devagar e ficam macios"
                } else {
                    "gatos dormem muito e gostam de carinho"
                };
                medida(&t.id, 1, texto)
            })
            .collect();
        let r = julgar_aprendizado(&plano, &respostas, &antes, &depois, None).unwrap();
        assert_eq!(r.conclusao, Conclusao::Aprendeu);
        assert!(r.aprovado());
    }

    #[test]
    fn piorou_nas_guardadas() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes: Vec<Medida> = prova
            .iter()
            .map(|t| {
                let texto = if t.id.contains("#guardada") {
                    "pães fermentam devagar e ficam macios"
                } else {
                    "nada"
                };
                medida(&t.id, 1, texto)
            })
            .collect();
        let depois = medidas_para(&prova, "nada");
        let r = julgar_aprendizado(&plano, &respostas, &antes, &depois, None).unwrap();
        assert_eq!(r.conclusao, Conclusao::PiorouNasGuardadas);
    }

    #[test]
    fn nada_mudou() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let depois = medidas_para(&prova, "nada");
        let r = julgar_aprendizado(&plano, &respostas, &antes, &depois, None).unwrap();
        assert_eq!(r.conclusao, Conclusao::NaoAprendeu);
    }

    #[test]
    fn quatro_guardadas_nao_medido() {
        let (mut plano, mut respostas) = cenario();
        plano.reservadas.pop();
        respostas.retain(|r| r.id != "g4");
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let medidas = medidas_para(&prova, "nada");
        let r = julgar_aprendizado(&plano, &respostas, &medidas, &medidas, None).unwrap();
        assert!(matches!(r.conclusao, Conclusao::NaoMedido { .. }));
    }

    #[test]
    fn quatro_melhoras_nao_bastam() {
        let (mut plano, respostas) = cenario();
        plano.treino.pop();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let medidas = medidas_para(&prova, "nada");
        let r = julgar_aprendizado(&plano, &respostas, &medidas, &medidas, None).unwrap();
        assert!(matches!(r.conclusao, Conclusao::NaoMedido { .. }));
    }

    #[test]
    fn medida_faltando_ou_com_erro() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let mut depois = medidas_para(&prova, "nada");
        depois.remove(0);
        assert!(julgar_aprendizado(&plano, &respostas, &antes, &depois, None).is_err());
        let mut depois = medidas_para(&prova, "nada");
        depois[0].erro = Some(String::from("falhou"));
        assert!(julgar_aprendizado(&plano, &respostas, &antes, &depois, None).is_err());
    }

    #[test]
    fn certa_so_dentro_do_pensamento_nao_conta() {
        let r = resposta("x", "pergunta", "gatos dormem muito", vec![]);
        assert!(!Criterio::da(&r)
            .unwrap()
            .acerta("<think>gatos dormem muito</think>nada"));
        assert!(Criterio::da(&r).unwrap().acerta("gatos dormem muito"));
    }

    #[test]
    fn reescrita_que_entrega_a_resposta_e_pulada() {
        let r = resposta(
            "x",
            "pergunta sobre gatos",
            "gatos dormem muito e gostam de carinho",
            vec![
                "gatos dormem muito e gostam de carinho",
                "como os gatos se comportam",
                "Como os gatos se comportam?",
            ],
        );
        let plano = plano(vec!["x"], vec![]);
        let prova = prova_das_correcoes(&plano, &[r]).unwrap();
        let ids: Vec<&str> = prova.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["x#igual", "x#r1"]);
    }

    #[test]
    fn correcao_que_so_acrescenta_nao() {
        let mut r = resposta("x", "pergunta", "não é verdade que gatos dormem", vec![]);
        r.resposta = "é verdade que gatos dormem".to_string();
        assert!(Criterio::da(&r)
            .unwrap()
            .acerta("não é verdade que gatos dormem"));
        assert!(!Criterio::da(&r)
            .unwrap()
            .acerta("é verdade que gatos dormem"));
        assert!(!Criterio::da(&r).unwrap().acerta("não"));
    }

    #[test]
    fn correcao_sem_palavra_acrescentada_fica_fora() {
        let r = resposta("x", "pergunta", "original", vec![]);
        let plano = plano(vec!["x"], vec![]);
        let prova = prova_das_correcoes(&plano, &[r]).unwrap();
        assert!(prova.is_empty());
    }

    #[test]
    fn markdown_tem_tabela_e_frase() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let depois = medidas_para(&prova, "nada");
        let r = julgar_aprendizado(&plano, &respostas, &antes, &depois, None).unwrap();
        let md = r.em_markdown();
        assert!(md.contains("perguntas iguais às da aula"));
        assert!(md.contains("com outras palavras"));
        assert!(md.contains("guardadas"));
        assert!(md.contains("não mostrou melhora clara"));
    }

    #[test]
    fn conversa_longa_vira_um_pedido_so() {
        let mut r = resposta(
            "x",
            "e no feriado?",
            "abre às dez horas",
            vec!["e em dia de festa?"],
        );
        r.mensagens = vec![
            Mensagem::nova("system", "Seja breve."),
            Mensagem::nova("user", "qual o horário?"),
            Mensagem::nova("assistant", "das oito às seis"),
            Mensagem::nova("user", "e no feriado?"),
        ];
        let prova = prova_das_correcoes(&plano(vec!["x"], vec![]), &[r]).unwrap();
        assert_eq!(prova[0].sistema.as_deref(), Some("Seja breve."));
        assert_eq!(
            prova[1].pedido,
            "Conversa até aqui:\nPessoa: qual o horário?\nAssistente: das oito às seis\n\
             Pessoa: e em dia de festa?\nResponda à última mensagem da pessoa."
        );
    }

    #[test]
    fn provas_diferentes_nao_se_comparam() {
        let (plano, respostas) = cenario();
        let prova = prova_das_correcoes(&plano, &respostas).unwrap();
        let antes = medidas_para(&prova, "nada");
        let mut quente = antes.clone();
        quente[0].temperatura = 1.0;
        assert!(julgar_aprendizado(&plano, &respostas, &antes, &quente, None).is_err());
        let mut outra_rodada = antes.clone();
        outra_rodada.push(medida(&prova[0].id, 2, "nada"));
        assert!(julgar_aprendizado(&plano, &respostas, &antes, &outra_rodada, None).is_err());
    }
}
