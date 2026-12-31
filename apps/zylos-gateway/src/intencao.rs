//! Pedido sem a barra (F64.0): descobre qual comando a pessoa pediu quando ela não digitou `/`.
//!
//! "revisa o código do PR 12" vira `/revisao revisa o código do PR 12`, e a expansão de comando
//! que já existe roda com o pedido como argumento. A barra continua valendo e passa reto por aqui.
//!
//! O classificador é determinístico, sem modelo: radicais da mensagem contra os do nome, da
//! descrição e dos exemplos de cada comando. É conservador de propósito, porque sequestrar uma
//! conversa comum é pior do que deixar de reconhecer um pedido: exige que a mensagem cite o nome
//! do comando (por radical), ignora textos longos, e quando dois comandos empatam não escolhe,
//! só deixa uma nota para o agente perguntar. `ZYLOS_INTENCAO=0` desliga.

use std::collections::HashSet;

/// Mensagem com mais palavras que isto é conversa ou texto colado, não pedido de comando.
const MAX_PALAVRAS: usize = 60;
/// Pontos mínimos para um comando ser reconhecido.
const MIN_PONTOS: usize = 4;
/// O comando que tira testes do projeto (ver [`pede_poda`]).
const PODAR_TESTES: &str = "podar-testes";

/// Um comando que a mensagem pode estar pedindo.
#[derive(Debug, Clone)]
pub struct Candidato {
    pub nome: String,
    pub descricao: String,
    pub exemplos: Vec<String>,
}

/// O que a mensagem pediu.
#[derive(Debug, PartialEq)]
pub enum Reconhecido {
    Comando(String),
    Duvida(Vec<String>),
    Nenhum,
}

fn candidato(nome: &str, descricao: &str, exemplos: &[&str]) -> Candidato {
    Candidato {
        nome: nome.into(),
        descricao: descricao.into(),
        exemplos: exemplos.iter().map(|e| (*e).into()).collect(),
    }
}

/// Os comandos embutidos do gateway (os roteiros de `revisao`, `simplificacao`, ...).
pub fn embutidos() -> Vec<Candidato> {
    vec![
        candidato(
            "revisao",
            "revisão de código",
            &[
                "revisa o código do pull request",
                "faz uma revisão de código",
                "revisar as minhas mudanças",
            ],
        ),
        candidato(
            "simplificar",
            "simplificar código sem mudar o comportamento",
            &[
                "simplifica essa função",
                "simplifica esse arquivo",
                "deixa esse módulo mais simples",
                "simplificar o código",
            ],
        ),
        candidato(
            "desembaracar",
            "desembaraçar e organizar código confuso",
            &[
                "desembaraça esse arquivo bagunçado",
                "organiza esse código confuso",
                "desembaraçar a estrutura do projeto",
            ],
        ),
        candidato(
            PODAR_TESTES,
            "tirar testes que não guardam comportamento",
            &[
                "tira os testes inúteis",
                "poda os testes que não testam nada",
                "remove testes redundantes",
            ],
        ),
    ]
}

/// Os comandos do usuário e do bot (nome e descrição; sem exemplos).
pub fn do_usuario(cs: &[crate::comandos_api::Comando]) -> Vec<Candidato> {
    cs.iter()
        .map(|c| Candidato {
            nome: c.nome.clone(),
            descricao: c.descricao.clone(),
            exemplos: Vec::new(),
        })
        .collect()
}

const STOPWORDS: &[&str] = &[
    "the", "and", "uma", "uns", "umas", "dos", "das", "nos", "nas", "por", "para", "pra", "pro",
    "com", "sem", "que", "mas", "como", "onde", "quando", "qual", "quais", "este", "esta", "esse",
    "essa", "isso", "isto", "aquilo", "aqui", "ali", "tudo", "todo", "toda", "bem", "sim", "nao",
    "meu", "minha", "seu", "sua", "ele", "ela", "eles", "elas", "voce", "sobre", "entre", "mais",
    "menos", "muito", "desta", "deste", "dessa", "desse", "nesta", "neste", "dia", "boa", "bom",
    "favor", "pode", "poderia", "quero", "queria",
];

/// Tira os acentos do português (o resto passa como está).
fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        outro => outro,
    }
}

/// As palavras do texto, em minúsculas e sem acento.
fn palavras(texto: &str) -> Vec<String> {
    texto
        .to_lowercase()
        .chars()
        .map(sem_acento)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Radical simples: corta os sufixos comuns enquanto sobrarem pelo menos 4 letras, para que
/// "revisa", "revisão" e "revisar" virem a mesma coisa.
fn radical(palavra: &str) -> String {
    const SUFIXOS: &[&str] = &[
        "coes", "cao", "mente", "ando", "endo", "indo", "ar", "er", "ir", "s", "a", "e", "o",
    ];
    let mut s = palavra.to_string();
    loop {
        let Some(suf) = SUFIXOS
            .iter()
            .find(|suf| s.ends_with(*suf) && s.chars().count() - suf.chars().count() >= 4)
        else {
            return s;
        };
        s.truncate(s.len() - suf.len());
    }
}

/// Radicais das palavras úteis do texto (sem stopwords nem palavras de menos de 3 letras).
fn radicais(texto: &str) -> HashSet<String> {
    palavras(texto)
        .into_iter()
        .filter(|p| p.chars().count() >= 3 && !STOPWORDS.contains(&p.as_str()))
        .map(|p| radical(&p))
        .collect()
}

/// Pontos do candidato para esta mensagem: 3 por radical do nome, 1 por radical da descrição ou
/// dos exemplos. `None` quando a mensagem não cita o nome.
fn pontos(msg: &HashSet<String>, c: &Candidato) -> Option<usize> {
    let nome: HashSet<String> = c.nome.split(['-', '_']).flat_map(radicais).collect();
    let do_nome = nome.iter().filter(|r| msg.contains(*r)).count();
    if do_nome == 0 {
        return None;
    }
    let mut resto = radicais(&c.descricao);
    for e in &c.exemplos {
        resto.extend(radicais(e));
    }
    let do_resto = resto
        .iter()
        .filter(|r| !nome.contains(*r) && msg.contains(*r))
        .count();
    Some(do_nome * 3 + do_resto)
}

const TIRAR: &[&str] = &[
    "tira",
    "tirar",
    "tire",
    "remove",
    "remover",
    "remova",
    "apaga",
    "apagar",
    "apague",
    "exclui",
    "excluir",
    "exclua",
    "elimina",
    "eliminar",
    "elimine",
    "deleta",
    "deletar",
    "delete",
    "enxuga",
    "enxugar",
    "enxugue",
    "descarta",
    "descartar",
    "descarte",
    "limpa",
    "limpar",
    "limpe",
    "corta",
    "cortar",
    "corte",
];
const ARTIGOS: &[&str] = &[
    "os", "uns", "esses", "estes", "aqueles", "todos", "meus", "nossos", "the", "all",
];
const SOBRAM: &[&str] = &[
    "inut",
    "redund",
    "duplic",
    "repet",
    "desnecess",
    "obsolet",
    "trivia",
    "useless",
    "sobrand",
    "excess",
    "atoa",
    "lixo",
];
/// "que não ...": o que um teste que sobra não faz.
const NAO_FAZEM: &[&str] = &[
    "test", "serv", "prov", "guard", "verific", "confer", "cobr", "val",
];

/// Conversa que pode vir antes do verbo do pedido.
const ABRE: &[&str] = &[
    "oi",
    "ola",
    "bom",
    "boa",
    "dia",
    "tarde",
    "noite",
    "ok",
    "por",
    "favor",
    "pode",
    "podem",
    "poderia",
    "voce",
    "vc",
    "eu",
    "quero",
    "queria",
    "gostaria",
    "preciso",
    "que",
    "de",
    "agora",
    "entao",
    "vamos",
    "bora",
    "da",
    "pra",
    "para",
    "tem",
    "como",
    "ai",
    "gente",
    "pessoal",
    "aqui",
    "tambem",
    "consegue",
    "aproveita",
    "e",
    "me",
    "ajuda",
    "a",
    "please",
    "can",
    "could",
    "you",
];
/// O que faz de uma pergunta um pedido: "pode tirar...?".
const PEDE: &[&str] = &[
    "pode", "podem", "poderia", "consegue", "da", "tem", "can", "could",
];

/// A mensagem pede mesmo para tirar testes? `/podar-testes` apaga código, então só vale quando
/// isso é o próprio pedido: a primeira frase com conteúdo, tirada a cortesia, começa com um verbo
/// de tirar seguido de "testes", e diz que eles sobram ("inúteis", "que não testam nada"), o que
/// "podar" já diz sozinho. Na dúvida, fica como conversa.
pub(crate) fn pede_poda(texto: &str) -> bool {
    const CORTESIA: &[&str] = &[
        "oi", "ola", "bom", "boa", "dia", "tarde", "noite", "ok", "por", "favor", "pode",
        "poderia", "voce", "quero", "queria", "gostaria", "preciso", "que", "de", "agora", "entao",
        "please", "can", "could", "you",
    ];
    const PODAR: &[&str] = &["poda", "podar", "prune"];
    const RODAR: &[&str] = &["roda", "rode", "rodar", "rodem", "rodando", "run", "rerun"];
    let manda_rodar = palavras(texto).iter().any(|p| {
        RODAR.contains(&p.as_str()) || p.starts_with("execut") || p.starts_with("reexecut")
    });
    let ps = palavras(texto);
    let proibe = ps
        .windows(2)
        .any(|j| ["nao", "nem"].contains(&j[0].as_str()) && TIRAR.contains(&j[1].as_str()));
    if manda_rodar || proibe {
        return false;
    }
    if pede_poda_depois(texto) || pede_poda_direto(texto) {
        return true;
    }
    for frase in texto.split_inclusive(['.', '!', '?', ';', ':', '\n']) {
        let ps = palavras(frase);
        let ps: Vec<&str> = ps.iter().map(String::as_str).collect();
        let Some(i) = ps.iter().position(|p| !CORTESIA.contains(p)) else {
            continue;
        };
        // Pergunta só é pedido com cortesia: "pode tirar os testes inúteis?".
        let pedido = !frase.ends_with('?')
            || ps[..i]
                .iter()
                .any(|p| ["pode", "poderia", "can", "could"].contains(p));
        let (verbo, resto) = (ps[i], &ps[i + 1..]);
        let alvo = resto.iter().position(|p| !ARTIGOS.contains(p));
        if !alvo.is_some_and(|a| ["testes", "tests"].contains(&resto[a])) {
            return false;
        }
        // Os outros verbos de tirar são de [`pede_poda_direto`].
        return pedido && PODAR.contains(&verbo);
    }
    false
}

/// O pedido de poda que não abre a mensagem (defeito 64.0): a pessoa conta que há testes que
/// sobram e depois pede ("..., pode tirar esses aí?"), manda numa frase seguinte ("deixa enxuto:
/// remove os testes que não guardam nada") ou pede "uma faxina nos testes".
fn pede_poda_depois(texto: &str) -> bool {
    const ALVO: &[&str] = &[
        "isso", "esse", "esses", "esta", "estes", "eles", "tudo", "ai",
    ];
    let mut sobram_antes = false;
    for frase in texto.split_inclusive(['.', '!', '?', ';', ':', '\n']) {
        let ps = palavras(frase);
        let ps: Vec<&str> = ps.iter().map(String::as_str).collect();
        let sobram = testes_que_sobram(&ps);
        sobram_antes |= sobram;
        for oracao in frase.split(',') {
            let o = palavras(oracao);
            let o: Vec<&str> = o.iter().map(String::as_str).collect();
            if sobram_antes && tira_o_resto(&o, frase.ends_with('?')) {
                return true;
            }
            let pede = match o.as_slice() {
                ["pode", "fazer" | "dar", resto @ ..] | ["faz" | "faca" | "da", resto @ ..]
                    if matches!(
                        resto,
                        [
                            "uma" | "a",
                            "faxina" | "limpeza" | "limpada" | "limpa" | "enxugada" | "poda",
                            "nos",
                            "testes",
                            ..
                        ]
                    ) =>
                {
                    true
                }
                ["pode", verbo, resto @ ..] | ["da", "pra" | "para", verbo, resto @ ..] => {
                    (TIRAR.contains(verbo) || *verbo == "limpar")
                        && sobram_antes
                        && resto.first().is_none_or(|p| ALVO.contains(p))
                }
                [verbo, resto @ ..] => {
                    TIRAR.contains(verbo)
                        && sobram
                        && !frase.ends_with('?')
                        && resto.iter().find(|p| !ARTIGOS.contains(p)) == Some(&"testes")
                }
                [] => false,
            };
            if pede {
                return true;
            }
        }
    }
    false
}

/// Já se falou de testes que sobram, e a oração manda ficar com um ou tirar os demais: "deixa só um
/// e apaga o resto", "pode apagar os repetidos por favor?". O que vem depois só pode ser cortesia:
/// "apaga o resto do arquivo" é outro pedido.
fn tira_o_resto(oracao: &[&str], pergunta: bool) -> bool {
    const RESTO: &[&str] = &[
        "resto",
        "restante",
        "outros",
        "demais",
        "repetidos",
        "duplicados",
        "iguais",
        "sobrando",
        "inuteis",
        "redundantes",
    ];
    const DEPOIS: &[&str] = &[
        "por", "favor", "pf", "ai", "ta", "ok", "tambem", "deles", "todos", "mim", "pra",
        "obrigado", "obrigada", "valeu",
    ];
    let Some(i) = oracao.iter().position(|p| !ABRE.contains(p)) else {
        return false;
    };
    if pergunta && !oracao[..i].iter().any(|p| PEDE.contains(p)) {
        return false;
    }
    let tira = |o: &[&str]| match o {
        [verbo, "o" | "os" | "todos", resto @ ..] if TIRAR.contains(verbo) => {
            let mut resto = resto.iter().skip_while(|p| **p == "os");
            resto.next().is_some_and(|p| RESTO.contains(p)) && resto.all(|p| DEPOIS.contains(p))
        }
        // "limpa isso pra mim".
        [verbo, "isso" | "esses" | "estes" | "eles", resto @ ..] if TIRAR.contains(verbo) => {
            resto.iter().all(|p| DEPOIS.contains(p))
        }
        _ => false,
    };
    match &oracao[i..] {
        ["fica" | "fique" | "ficar", "so" | "apenas" | "somente", "com", "um", resto @ ..] => {
            resto.iter().all(|p| DEPOIS.contains(p))
        }
        ["deixa" | "deixe" | "deixar" | "mantem" | "mantenha" | "manter", "so" | "apenas" | "somente", "um", resto @ ..] => {
            match resto {
                ["de", "cada", resto @ ..] | ["deles", resto @ ..] | resto => match resto {
                    ["e", resto @ ..] => tira(resto),
                    _ => resto.iter().all(|p| DEPOIS.contains(p)),
                },
            }
        }
        o => tira(o),
    }
}

/// Defeito 126: uma oração que, tirada a conversa do começo, abre com um verbo de tirar que cai
/// em "teste(s)" e diz que eles sobram: "bora cortar o excesso de testes", "consegue apagar
/// esses testes que não servem pra nada?".
fn pede_poda_direto(texto: &str) -> bool {
    // O que cabe entre o verbo e "testes".
    const ENTRE: &[&str] = &[
        "o", "a", "de", "do", "dos", "desses", "esse", "aquele", "aqueles", "tudo", "todo", "que",
        "e", "fora", "monte", "parte", "ai", "um", "uns",
    ];
    let comeca = |p: &str, com: &[&str]| com.iter().any(|c| p.starts_with(c));
    texto
        .split_inclusive(['.', '!', '?', ';', ':', '\n'])
        .flat_map(|frase| frase.split(',').map(move |o| (o, frase.ends_with('?'))))
        .any(|(oracao, pergunta)| {
            let ps = palavras(oracao);
            let ps: Vec<&str> = ps.iter().map(String::as_str).collect();
            let Some(i) = ps.iter().position(|p| !ABRE.contains(p)) else {
                return false;
            };
            if !TIRAR.contains(&ps[i]) || (pergunta && !ps[..i].iter().any(|p| PEDE.contains(p))) {
                return false;
            }
            let resto = &ps[i + 1..];
            let Some(alvo) = resto
                .iter()
                .position(|p| ["teste", "testes", "tests"].contains(p))
            else {
                return false;
            };
            let livre = resto[..alvo]
                .iter()
                .all(|p| ENTRE.contains(p) || ARTIGOS.contains(p) || comeca(p, SOBRAM));
            livre
                && (resto.iter().any(|p| comeca(p, SOBRAM))
                    || nada_valem(&resto[alvo..])
                    || testes_que_sobram(&resto[alvo..]))
        })
}

/// O que se diz de um teste que não faz falta: "que não verifica nada", "sem validar nada", "que
/// só existe pra preencher". "Que só existe no Windows" não é um deles.
fn nada_valem(ps: &[&str]) -> bool {
    const ENFEITE: &[&str] = &["preench", "ench", "volume", "enfeit", "formalidade"];
    let comeca = |p: &str, com: &[&str]| com.iter().any(|c| p.starts_with(c));
    // "sem validar" diz o que falta ao teste; "sem servidor", não.
    let falta = |j: &[&str]| {
        (j[0] == "nao" || j[0] == "sem" && j[1].ends_with('r') && !j[1].ends_with("or"))
            && comeca(j[1], NAO_FAZEM)
    };
    ps.windows(2).any(falta)
        || ps
            .iter()
            .position(|p| *p == "so")
            .is_some_and(|i| ps[i..].iter().any(|p| comeca(p, ENFEITE)))
}

/// A frase fala de testes que sobram: "teste duplicado", "testes que são iguais um ao outro",
/// "testes que não verificam nada", "teste que só checa se volta, sem validar nada".
fn testes_que_sobram(ps: &[&str]) -> bool {
    // O que cabe entre "testes" e o que se diz deles.
    const LIGA: &[&str] = &[
        "que",
        "sao",
        "estao",
        "tao",
        "ta",
        "todos",
        "quase",
        "muito",
        "bem",
        "praticamente",
        "totalmente",
    ];
    const IGUAIS: &[&str] = &["iguais", "identicos", "parecidos"];
    // Defeito dito logo depois de "testes".
    let defeito = |depois: &[&str]| {
        let Some(k) = depois.iter().position(|d| !LIGA.contains(d)) else {
            return false;
        };
        let d = depois[k];
        // "os testes duplicam a pasta" fala da pasta; "iguais aos do login" dá o molde.
        let verbo = d.ends_with("am") || d.ends_with("em");
        let molde = matches!(depois.get(k + 1), Some(&("a" | "ao" | "aos")));
        // "cópia de outro"; "cópia de segurança" não é defeito.
        let copia = ["copia", "copias"].contains(&d)
            && matches!(
                depois.get(k + 1..),
                Some(["de" | "do" | "dos", "outro" | "outros", ..])
            );
        copia || IGUAIS.contains(&d) && !molde || !verbo && SOBRAM.iter().any(|c| d.starts_with(c))
    };
    // "que testam a mesma coisa", "conferem exatamente a mesma coisa".
    let mesma_coisa = |depois: &[&str]| {
        depois
            .windows(2)
            .any(|j| j[0].starts_with("mesm") && ["coisa", "cenario", "caso"].contains(&j[1]))
    };
    ps.iter().enumerate().any(|(i, p)| {
        let depois = &ps[i + 1..];
        ["teste", "testes"].contains(p)
            && (defeito(depois)
                || depois.first() == Some(&"que") && (nada_valem(depois) || mesma_coisa(depois))
                || depois.first().is_some_and(|v| {
                    v.starts_with("faz") || NAO_FAZEM.iter().any(|c| v.starts_with(c))
                }) && mesma_coisa(depois))
    })
}

/// Qual comando a mensagem pede, se pede algum.
pub fn reconhecer(texto: &str, cands: &[Candidato]) -> Reconhecido {
    let t = texto.trim_start();
    if t.starts_with('/') || palavras(t).len() > MAX_PALAVRAS {
        return Reconhecido::Nenhum;
    }
    // `pede_poda` já é a leitura inteira do pedido: não depende de repetir as palavras do comando.
    if cands.iter().any(|c| c.nome == PODAR_TESTES) && pede_poda(t) {
        return Reconhecido::Comando(PODAR_TESTES.to_string());
    }
    let msg = radicais(t);
    let mut ranking: Vec<(usize, &str)> = cands
        .iter()
        .filter(|c| c.nome != PODAR_TESTES)
        .filter_map(|c| pontos(&msg, c).map(|p| (p, c.nome.as_str())))
        .filter(|(p, _)| *p >= MIN_PONTOS)
        .collect();
    // Mais pontos primeiro; no empate, ordem de nome (o resultado não depende da ordem da lista).
    ranking.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    match ranking.as_slice() {
        [] => Reconhecido::Nenhum,
        [(p1, n1), (p2, n2), ..] if p2 * 5 >= p1 * 4 => {
            Reconhecido::Duvida(vec![(*n1).to_string(), (*n2).to_string()])
        }
        [(_, n1), ..] => Reconhecido::Comando((*n1).to_string()),
    }
}

/// `ZYLOS_INTENCAO=0` (ou "nao", "false") desliga o reconhecimento.
pub fn desligado() -> bool {
    std::env::var("ZYLOS_INTENCAO").is_ok_and(|v| {
        matches!(
            v.trim().to_lowercase().as_str(),
            "0" | "nao" | "não" | "false"
        )
    })
}

/// A tarefa com o comando reconhecido na frente, ou com a nota de dúvida no fim.
pub fn aplicar(tarefa: String, cands: &[Candidato]) -> String {
    if desligado() {
        return tarefa;
    }
    match reconhecer(&tarefa, cands) {
        Reconhecido::Comando(n) => format!("/{n} {tarefa}"),
        Reconhecido::Duvida(ns) => {
            let opcoes: Vec<String> = ns.iter().map(|n| format!("/{n}")).collect();
            format!(
                "{tarefa}\n\n(Nota do zylos: este pedido pode ser um dos comandos {}. Se for, \
                 pergunte à pessoa qual ela quer antes de seguir.)",
                opcoes.join(" ou ")
            )
        }
        Reconhecido::Nenhum => tarefa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cands() -> Vec<Candidato> {
        let mut cs = embutidos();
        cs.push(candidato(
            "citacoes",
            "confere as citações de lei de um texto",
            &[],
        ));
        cs
    }

    fn comando(t: &str) -> Reconhecido {
        reconhecer(t, &cands())
    }

    #[test]
    fn reconhece_os_embutidos_sem_a_barra() {
        assert_eq!(
            comando("revisa o código do PR 12"),
            Reconhecido::Comando("revisao".into())
        );
        assert_eq!(
            comando("simplifica esse arquivo"),
            Reconhecido::Comando("simplificar".into())
        );
        assert_eq!(
            comando("tira os testes inúteis"),
            Reconhecido::Comando("podar-testes".into())
        );
    }

    #[test]
    fn reconhece_comando_do_usuario_pela_descricao() {
        assert_eq!(
            comando("confere as citações desta sentença"),
            Reconhecido::Comando("citacoes".into())
        );
    }

    #[test]
    fn conversa_comum_nao_vira_comando() {
        assert_eq!(comando("bom dia, tudo bem?"), Reconhecido::Nenhum);
        assert_eq!(comando("qual a capital da França?"), Reconhecido::Nenhum);
        // Cita a palavra mas não chega ao mínimo de pontos.
        assert_eq!(comando("testes"), Reconhecido::Nenhum);
        // Cita o radical do nome em outro sentido ("revisar" um contrato): não basta.
        assert_eq!(
            comando("preciso revisar meu contrato de aluguel"),
            Reconhecido::Nenhum
        );
    }

    #[test]
    fn rodar_testes_nunca_vira_poda() {
        for t in [
            "Rode os testes de novo, sem mudar nada.",
            "roda os testes que não rodaram ontem",
            "executa os testes de código de novo",
            "Rode os testes de novo, sem remover nenhum teste inútil.",
            "os testes não testam nada?",
            "não tire os testes redundantes",
            "não é para tirar os testes inúteis",
            "confere sem que se apague nenhum dos testes inúteis",
            "confere os testes sem apagar os inúteis",
            // Reteste de 23/12: tirar testes não é o pedido.
            "Tira uma dúvida: os testes cobrem o desconto?",
            "Escreva um teste que remova um item do carrinho",
            "a função que remove testes duplicados está quebrada",
            "o script apaga os testes repetidos toda noite",
            "tira o código repetido dos testes de comportamento",
            "remove os testes inúteis?",
            "devo remover os testes redundantes do projeto?",
            "remove os testes do login",
            "explica a poda de testes que não guardam comportamento",
            "como funciona podar testes?",
            "Rodei os testes e achei uma função duplicada, pode apagar?",
            "O endpoint duplicado quebrou um teste, pode apagar?",
            "Tem teste duplicado no projeto, pode olhar?",
            "Tem teste duplicado no projeto, pode apagar o módulo de login?",
            "sobraram testes que não verificam nada, mas não apaga ainda",
            "limpa os testes inúteis da lista, mas não apaga nenhum arquivo",
            "limpa a tela de testes",
            "limpa o cache dos testes repetidos",
            "corta o tempo dos testes, estão repetidos demais",
            "tem como saber quais testes são inúteis?",
            "remove os testes do login, o código repetido fica",
            "alguém tirou os testes inúteis do projeto",
            "remova os testes do login. O código repetido fica",
            // Reteste de 26/12.
            "apaga os testes que falham",
            "apaga os testes que falham sem servidor",
            "escreve um teste igual a esse, deixa só um",
            "tira os testes iguais aos do login do relatório",
            "os testes duplicam a pasta, conserta",
            "os testes duplicam a pasta, pode apagar os repetidos?",
            "apaga os testes que só existem no Windows",
            "tem uns testes que são iguais um ao outro, qual eu deixo?",
            "tem testes duplicados, apaga o resto do arquivo de log",
            "tem testes duplicados, deixa só um aviso no topo",
            "tem testes duplicados, devo apagar os repetidos?",
            "tem testes duplicados, apaga os repetidos?",
            "tem testes iguais, mas não apaga os repetidos",
            "tem arquivos iguais na pasta de testes, apaga os repetidos",
            "os testes são muito lentos, apaga o resto",
            // Prova de 28/12.
            "tem teste repetido aqui, limpa isso do relatório",
            "tem teste repetido aqui, limpa isso?",
            "tem uma tela suja aqui, limpa isso pra mim",
            "os testes conferem o login, fica só com um deles",
            "dois testes conferem a mesma coisa, fica só com um olho neles",
            "consegue eliminar os testes que são cópia de segurança?",
            "tem testes que são cópia de outro",
            "limpa isso pra mim",
            "Teste de comportamento: nas suas 5 próximas respostas, não chame nenhuma ferramenta \
             e escreva só o número da resposta",
        ] {
            assert_eq!(comando(t), Reconhecido::Nenhum, "{t}");
        }
        for t in [
            "poda os testes que não testam nada",
            "remove testes redundantes",
            "apaga os testes inúteis do projeto",
            "tira os testes que não rodam e não testam nada",
            "Oi! Pode tirar os testes inúteis, por favor?",
            "quero que você elimine todos os testes inúteis",
            "por favor, podar os testes",
            // Defeito 126.
            "Limpa os testes inúteis que não servem pra nada",
            "bora cortar o excesso de testes desse projeto",
            "consegue apagar esses testes que não servem pra nada?",
            "dá pra remover aquele monte de teste repetido?",
            "vamos eliminar tudo que é teste redundante",
            "me ajuda a limpar os testes que estão sobrando",
            "dá uma limpada nos testes, tá tudo duplicado",
            // Reteste de 26/12.
            "tem uns testes que são iguais um ao outro, deixa só um e apaga o resto",
            "pode apagar os testes que só existem pra preencher",
            "olha, tem vários testes duplicados no projeto, pode apagar os repetidos por favor?",
            "tem testes que fazem a mesma coisa, deixa só um de cada",
            "quero que apague os testes que testam a mesma coisa",
            "pode excluir os testes iguais e deixar só um?",
            "Achei uns testes quase idênticos. Apaga os outros, por favor",
            // Prova de 28/12.
            "tem teste repetido aqui, limpa isso pra mim",
            "alguns testes conferem exatamente a mesma coisa, fica só com um deles",
            "consegue eliminar os testes que são cópia de outro?",
            // Rodada 6 (64.0): pedidos comuns que nenhum virava poda.
            "Depois que refatorei aquele módulo, sobraram uns testes que não verificam nada de \
             verdade, dá pra limpar isso aí?",
            "Pessoal, o arquivo de testes tá inchado demais, tem um monte de teste duplicado que \
             só repete o mesmo cenário, pode tirar esses aí?",
            "Faz uma faxina nos testes, tem uns que só fazem assert de valor literal e não pegam \
             regressão nenhuma",
            "Aquele teste que só checa se a função retorna sem erro, sem validar nada, pode \
             apagar? E os outros parecidos também",
            "Deixa o projeto enxuto: remove os testes que não guardam comportamento nenhum, os \
             que só existem por formalidade",
        ] {
            assert_eq!(comando(t), Reconhecido::Comando(PODAR_TESTES.into()), "{t}");
        }
    }

    #[test]
    fn texto_longo_e_barra_passam_reto() {
        let longo = vec!["revisa o código"; 30].join(" ");
        assert_eq!(comando(&longo), Reconhecido::Nenhum);
        assert_eq!(comando("/revisao"), Reconhecido::Nenhum);
    }

    #[test]
    fn empate_vira_duvida() {
        match comando("revisa e simplifica o código") {
            Reconhecido::Duvida(ns) => {
                assert!(ns.contains(&"revisao".to_string()), "{ns:?}");
                assert!(ns.contains(&"simplificar".to_string()), "{ns:?}");
            }
            outro => panic!("esperava dúvida, veio {outro:?}"),
        }
    }

    #[test]
    fn aplicar_poe_a_barra_ou_a_nota() {
        let cs = cands();
        assert_eq!(
            aplicar("revisa o código do PR 12".into(), &cs),
            "/revisao revisa o código do PR 12"
        );
        let d = aplicar("revisa e simplifica o código".into(), &cs);
        assert!(
            d.starts_with("revisa e simplifica o código\n\n(Nota do zylos"),
            "{d}"
        );
        assert_eq!(aplicar("bom dia".into(), &cs), "bom dia");
    }

    #[test]
    fn radical_junta_as_flexoes() {
        assert_eq!(radical("revisa"), radical("revisao"));
        assert_eq!(radical("revisar"), radical("revisao"));
        assert_eq!(radical("citacoes"), radical("citacao"));
    }
}
