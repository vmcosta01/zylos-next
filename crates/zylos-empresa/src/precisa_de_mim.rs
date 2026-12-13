//! F44.11 — Resumo "o que precisa de mim" em três listas (formato do 31.6 e da tela 43.11):
//! a quem devo resposta, o que espera minha decisão e o que mudou. Até 5 itens por lista,
//! o mais recente primeiro; cada item com a fonte (link); o que já foi feito não aparece; lista
//! vazia diz "nada nas fontes conferidas". Só monta o texto: nunca envia nada.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::projeto::{Aviso, EstadoConversa};

pub const POR_LISTA: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lista {
    /// Alguém escreveu e espera resposta da pessoa.
    Resposta,
    /// Aprovação, escolha ou revisão parada esperando a pessoa.
    Decisao,
    /// Terminou, falhou ou mudou de estado desde a última olhada.
    Mudanca,
}

impl Lista {
    pub fn titulo(self) -> &'static str {
        match self {
            Lista::Resposta => "A quem você deve resposta",
            Lista::Decisao => "O que espera sua decisão",
            Lista::Mudanca => "O que mudou",
        }
    }
}

/// Um item vindo de uma fonte (conversa, PR, canal, aprovação...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub lista: Lista,
    /// Identidade estável do item, para conferir se já foi feito.
    pub chave: String,
    pub titulo: String,
    /// Link ou caminho de onde veio. Item sem fonte não entra.
    pub fonte: String,
    /// Quando aconteceu (RFC 3339: a ordem de texto é a ordem do tempo).
    pub em: String,
}

/// As três listas, já cortadas.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resumo {
    pub resposta: Vec<Item>,
    pub decisao: Vec<Item>,
    pub mudanca: Vec<Item>,
    /// Quantos ficaram de fora por passar de 5, por lista (mesma ordem).
    pub a_mais: [usize; 3],
}

/// Monta as listas: tira o que está em `feitos` e o que não tem fonte, fica com o último de
/// cada chave, do mais recente para o mais antigo, até 5 por lista.
pub fn montar(itens: &[Item], feitos: &BTreeSet<String>) -> Resumo {
    let mut vistos = BTreeSet::new();
    let mut validos: Vec<&Item> = itens
        .iter()
        .filter(|i| !feitos.contains(&i.chave) && !i.fonte.trim().is_empty())
        .collect();
    validos.sort_by(|a, b| b.em.cmp(&a.em));
    validos.retain(|i| vistos.insert(i.chave.clone()));
    let mut r = Resumo::default();
    for (k, lista) in [Lista::Resposta, Lista::Decisao, Lista::Mudanca]
        .into_iter()
        .enumerate()
    {
        let todos: Vec<Item> = validos
            .iter()
            .filter(|i| i.lista == lista)
            .map(|i| (*i).clone())
            .collect();
        r.a_mais[k] = todos.len().saturating_sub(POR_LISTA);
        let corte = todos.into_iter().take(POR_LISTA).collect();
        match lista {
            Lista::Resposta => r.resposta = corte,
            Lista::Decisao => r.decisao = corte,
            Lista::Mudanca => r.mudanca = corte,
        }
    }
    r
}

/// O texto do resumo, sempre com as três listas.
pub fn texto(r: &Resumo) -> String {
    let mut s = String::new();
    for (k, (lista, itens)) in [
        (Lista::Resposta, &r.resposta),
        (Lista::Decisao, &r.decisao),
        (Lista::Mudanca, &r.mudanca),
    ]
    .into_iter()
    .enumerate()
    {
        s.push_str(&format!("{}:\n", lista.titulo()));
        if itens.is_empty() {
            s.push_str("- nada nas fontes conferidas\n");
        }
        for i in itens {
            s.push_str(&format!("- {} ({})\n", i.titulo, i.fonte));
        }
        if r.a_mais[k] > 0 {
            s.push_str(&format!("- e mais {}\n", r.a_mais[k]));
        }
        s.push('\n');
    }
    s.trim_end().to_string()
}

/// Os avisos do projeto (31.6) como itens: "precisa de você" e "pronta para revisão" esperam
/// decisão; "falhou" e "concluída" mudaram. `link` monta a fonte de cada conversa.
pub fn de_avisos(avisos: &[Aviso], link: &dyn Fn(Option<u64>) -> String) -> Vec<Item> {
    avisos
        .iter()
        .filter_map(|a| {
            let lista = match a.estado {
                EstadoConversa::PrecisaDeVoce | EstadoConversa::ProntaParaRevisao => Lista::Decisao,
                EstadoConversa::Falhou | EstadoConversa::Concluida => Lista::Mudanca,
                _ => return None,
            };
            let titulo = match (a.titulo.is_empty(), a.texto.is_empty()) {
                (false, false) => format!("{}: {}", a.titulo, a.texto),
                (false, true) => a.titulo.clone(),
                _ => a.texto.clone(),
            };
            Some(Item {
                lista,
                chave: a
                    .tarefa
                    .map(|t| format!("conversa:{t}"))
                    .unwrap_or_else(|| format!("aviso:{}", a.em)),
                titulo,
                fonte: link(a.tarefa),
                em: a.em.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(lista: Lista, chave: &str, em: &str) -> Item {
        Item {
            lista,
            chave: chave.into(),
            titulo: format!("item {chave}"),
            fonte: format!("https://exemplo/{chave}"),
            em: em.into(),
        }
    }

    #[test]
    fn feito_nao_aparece_e_lista_vazia_diz_que_nao_ha_nada() {
        let itens = vec![
            item(Lista::Resposta, "msg-1", "2026-12-12T10:00:00Z"),
            item(Lista::Resposta, "msg-2", "2026-12-12T11:00:00Z"),
            item(Lista::Decisao, "pr-9", "2026-12-12T09:00:00Z"),
        ];
        let feitos: BTreeSet<String> = ["msg-1".to_string()].into();
        let r = montar(&itens, &feitos);
        assert_eq!(r.resposta.len(), 1);
        assert_eq!(r.resposta[0].chave, "msg-2");
        let t = texto(&r);
        assert!(!t.contains("msg-1"), "{t}");
        assert!(
            t.contains("O que mudou:\n- nada nas fontes conferidas"),
            "{t}"
        );
        assert!(t.contains("(https://exemplo/pr-9)"), "{t}");
    }

    #[test]
    fn ate_cinco_por_lista_mais_recente_primeiro_e_sem_fonte_nao_entra() {
        let mut itens: Vec<Item> = (0..8)
            .map(|i| {
                item(
                    Lista::Mudanca,
                    &format!("c{i}"),
                    &format!("2026-12-12T0{i}:00:00Z"),
                )
            })
            .collect();
        itens.push(Item {
            fonte: " ".into(),
            ..item(Lista::Mudanca, "sem-fonte", "2026-12-12T23:00:00Z")
        });
        // A mesma chave duas vezes: vale a mais recente.
        itens.push(item(Lista::Mudanca, "c0", "2026-12-12T09:30:00Z"));
        let r = montar(&itens, &BTreeSet::new());
        let chaves: Vec<&str> = r.mudanca.iter().map(|i| i.chave.as_str()).collect();
        assert_eq!(chaves, ["c0", "c7", "c6", "c5", "c4"]);
        assert_eq!(r.a_mais[2], 3);
        assert!(texto(&r).contains("- e mais 3"));
    }

    #[test]
    fn avisos_viram_itens_com_link() {
        let a = |t: u64, estado| Aviso {
            em: format!("2026-12-12T1{t}:00:00Z"),
            tarefa: Some(t),
            titulo: format!("conversa {t}"),
            estado,
            texto: String::new(),
        };
        let avisos = vec![
            a(1, EstadoConversa::PrecisaDeVoce),
            a(2, EstadoConversa::Falhou),
            a(3, EstadoConversa::Trabalhando),
        ];
        let itens = de_avisos(&avisos, &|t| {
            format!("/projeto/conversa/{}", t.unwrap_or(0))
        });
        assert_eq!(itens.len(), 2);
        assert_eq!(
            (itens[0].lista, itens[0].fonte.as_str()),
            (Lista::Decisao, "/projeto/conversa/1")
        );
        assert_eq!(itens[1].lista, Lista::Mudanca);
    }
}
