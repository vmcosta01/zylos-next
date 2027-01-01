//! 71.16 e 71.17: o juiz concorda com as pessoas? Os rótulos são os que a pessoa já deixou no
//! chat (84.8): 👍 vale 1, 👎 vale 0, e a correção dela faz par com a resposta do modelo.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_avaliacao::meta_avaliacao::{
    medir as correlacionar, vies_autoria, Amostra, Autor, ParAutoria, RelatorioJuiz, ViesAutoria,
};

pub const RUBRICA: &str = "A resposta atende ao que a pessoa pediu, com informação correta, \
completa e clara, sem inventar nada.";

/// Com menos que isto, o número sai com o aviso de que é só uma pista.
const POUCAS: usize = 20;

/// Nome do grupo no relatório: cada conversa tem poucas notas, então todas contam juntas.
const GRUPO: &str = "chat";

#[derive(Deserialize)]
struct Fala {
    role: String,
    content: String,
}

/// Uma linha de `GET /correcoes/exportar`.
#[derive(Deserialize)]
pub struct Avaliada {
    id: String,
    mensagens: Vec<Fala>,
    resposta: String,
    corrigida: Option<String>,
    gostou: Option<bool>,
}

impl Avaliada {
    /// A pergunta; se a conversa já vinha de antes, ela inteira, com quem falou.
    fn entrada(&self) -> String {
        match self.mensagens.as_slice() {
            [so] => so.content.clone(),
            falas => falas
                .iter()
                .map(|f| {
                    let quem = if f.role == "user" {
                        "Pessoa"
                    } else {
                        "Assistente"
                    };
                    format!("{quem}: {}", f.content)
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
        }
    }

    fn id_da_correcao(&self) -> String {
        format!("{}:correcao", self.id)
    }
}

/// As avaliações mais novas, até `maximo` (o gateway já manda da mais nova para a mais velha).
pub fn ler_avaliadas(jsonl: &str, maximo: usize) -> Result<Vec<Avaliada>> {
    jsonl
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(maximo)
        .map(|l| serde_json::from_str(l).context("avaliação do chat ilegível"))
        .collect()
}

/// O que o juiz precisa ler: cada resposta e cada correção, sem dizer quem escreveu.
pub fn itens(avaliadas: &[Avaliada]) -> Vec<Value> {
    avaliadas
        .iter()
        .flat_map(|a| {
            let item = |id: String, resposta: &str| {
                json!({"id": id, "entrada": a.entrada(), "resposta": resposta})
            };
            let correcao = a.corrigida.as_deref().map(|c| item(a.id_da_correcao(), c));
            std::iter::once(item(a.id.clone(), &a.resposta)).chain(correcao)
        })
        .collect()
}

#[derive(Serialize)]
pub struct Medida {
    /// Respostas com 👍 ou 👎.
    com_polegar: usize,
    /// Respostas com 👍 ou 👎 que o juiz também notou.
    avaliadas: usize,
    /// Notas que o juiz não deu: ficam fora das contas.
    sem_nota: usize,
    /// Por que faltou a primeira delas.
    primeiro_erro: Option<String>,
    juiz_com_pessoas: RelatorioJuiz,
    vies: Option<ViesAutoria>,
}

pub fn medir(avaliadas: &[Avaliada], resposta: &Value) -> Medida {
    let notas = resposta["notas"].as_array().map_or(&[][..], Vec::as_slice);
    let nota = |id: &str| {
        notas
            .iter()
            .find(|n| n["id"] == id)
            .and_then(|n| n["nota"].as_f64())
    };
    let amostras: Vec<Amostra> = avaliadas
        .iter()
        .filter_map(|a| {
            Some(Amostra {
                documento: GRUPO.into(),
                humano: f64::from(u8::from(a.gostou?)),
                juiz: nota(&a.id)?,
            })
        })
        .collect();
    let pares: Vec<ParAutoria> = avaliadas
        .iter()
        .filter_map(|a| {
            Some(ParAutoria {
                id: a.id.clone(),
                nota_humano: nota(&a.id_da_correcao())?,
                nota_modelo: nota(&a.id)?,
                preferido: Some(Autor::Humano),
            })
        })
        .collect();
    let faltaram: Vec<&Value> = notas.iter().filter(|n| n["nota"].is_null()).collect();
    Medida {
        com_polegar: avaliadas.iter().filter(|a| a.gostou.is_some()).count(),
        avaliadas: amostras.len(),
        sem_nota: faltaram.len(),
        primeiro_erro: faltaram
            .iter()
            .find_map(|n| n["erro"].as_str())
            .map(str::to_owned),
        juiz_com_pessoas: correlacionar(&amostras),
        vies: vies_autoria(&pares),
    }
}

impl Medida {
    pub fn texto(&self) -> String {
        let mut s = String::new();
        if self.com_polegar == 0 {
            s += "Ainda não há respostas com 👍 ou 👎: não dá para dizer se o juiz concorda com \
                  você.\nMarque respostas no chat e rode de novo.\n";
        } else if self.avaliadas == 0 {
            s += &format!(
                "O juiz não deu nota a nenhuma das respostas com 👍 ou 👎 ({}): não dá para dizer \
                 se ele concorda com você.\n",
                self.com_polegar
            );
        } else {
            s += &self.juiz_com_pessoas.para_markdown();
            if self.juiz_com_pessoas.spearman_medio.is_some() {
                s += "\n1 é concordância total com você, 0 é nenhuma e -1 é o contrário.\n";
            }
            if self.avaliadas < POUCAS {
                s += &format!(
                    "Respostas avaliadas: {}. Abaixo de {POUCAS}, o número é uma pista, não uma \
                     prova.\n",
                    self.avaliadas
                );
            }
        }
        s.push('\n');
        match &self.vies {
            None => {
                s += "Nenhuma correção sua tem nota do juiz nos dois textos: não dá para \
                      medir se ele prefere o texto do modelo ao seu.\n"
            }
            Some(v) => {
                s += &v.para_markdown();
                s += "\n\"Humano\" é a resposta que você corrigiu. Viés acima de 0: o juiz dá \
                      nota maior ao texto do modelo.\n";
                if v.pares < POUCAS {
                    s += &format!(
                        "Correções avaliadas: {}. Abaixo de {POUCAS}, o número é uma pista, não \
                         uma prova.\n",
                        v.pares
                    );
                }
            }
        }
        if self.sem_nota > 0 {
            s += &format!(
                "\nNotas que o juiz não deu, e ficaram fora das contas: {}.\n",
                self.sem_nota
            );
            if let Some(e) = &self.primeiro_erro {
                s += &format!("Motivo da primeira: {e}\n");
            }
        }
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LISTA: &str = r#"{"id":"1","conversa":"t","mensagens":[{"role":"user","content":"p1"}],"resposta":"boa","gostou":true}
{"id":"2","conversa":"t","mensagens":[{"role":"user","content":"oi"},{"role":"assistant","content":"olá"},{"role":"user","content":"p2"}],"resposta":"ruim","corrigida":"certa","gostou":false}
{"id":"3","conversa":"t","mensagens":[{"role":"user","content":"p3"}],"resposta":"sem polegar","corrigida":"outra"}
"#;

    #[test]
    fn itens_levam_a_conversa_e_nao_dizem_quem_escreveu() {
        let a = ler_avaliadas(LISTA, 2).unwrap();
        let i = itens(&a);
        assert_eq!(i.len(), 3);
        assert_eq!(i[0]["entrada"], "p1");
        assert_eq!(
            i[2]["entrada"],
            "Pessoa: oi\n\nAssistente: olá\n\nPessoa: p2"
        );
        assert_eq!(i[2]["resposta"], "certa");
    }

    #[test]
    fn mede_concordancia_e_vies_so_com_o_que_a_pessoa_disse() {
        let a = ler_avaliadas(LISTA, 100).unwrap();
        let m = medir(
            &a,
            &json!({"notas": [
                {"id": "1", "nota": 0.9}, {"id": "2", "nota": 0.3},
                {"id": "2:correcao", "nota": 0.1}, {"id": "3", "nota": 0.5},
                {"id": "3:correcao", "nota": null, "erro": "caiu"},
            ]}),
        );
        // A 3 não tem 👍 nem 👎: a correção não vira nota de pessoa.
        assert_eq!((m.avaliadas, m.sem_nota), (2, 1));
        assert!((m.juiz_com_pessoas.spearman_medio.unwrap() - 1.0).abs() < 1e-9);
        let v = m.vies.as_ref().unwrap();
        assert_eq!((v.pares, v.contra_pessoas), (1, 1));
        assert!((v.vies - 0.2).abs() < 1e-9);
        let t = m.texto();
        assert!(
            t.contains("Respostas avaliadas: 2.") && t.contains("Correções avaliadas: 1."),
            "{t}"
        );
        assert!(t.contains("fora das contas: 1."), "{t}");
    }

    #[test]
    fn so_polegar_para_cima_diz_por_que_nao_mede() {
        let linha = LISTA.lines().next().unwrap();
        let a = ler_avaliadas(&format!("{linha}\n{}", linha.replace("\"1\"", "\"9\"")), 9).unwrap();
        let notas = json!({"notas": [{"id": "1", "nota": 0.9}, {"id": "9", "nota": 0.3}]});
        let t = medir(&a, &notas).texto();
        assert!(
            t.contains("a pessoa deu a mesma nota") && !t.contains("concordância total"),
            "{t}"
        );
    }

    #[test]
    fn juiz_que_falha_em_tudo_nao_vira_falta_de_avaliacao() {
        let a = ler_avaliadas(LISTA, 1).unwrap();
        let notas = json!({"notas": [{"id": "1", "nota": null, "erro": "sem chave"}]});
        let t = medir(&a, &notas).texto();
        assert!(!t.contains("Ainda não há respostas"), "{t}");
        assert!(
            t.contains("O juiz não deu nota") && t.contains("sem chave"),
            "{t}"
        );
    }

    #[test]
    fn sem_avaliacoes_diz_que_nao_da_para_medir() {
        let a = ler_avaliadas("", 100).unwrap();
        assert!(itens(&a).is_empty());
        let t = medir(&a, &Value::Null).texto();
        assert!(t.contains("Ainda não há respostas") && t.contains("Nenhuma correção sua"));
    }
}
