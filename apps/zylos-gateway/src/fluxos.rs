//! Comandos de fluxo no chat (F50.11) e reconhecimento do pedido sem a barra.
//!
//! - `/ideia`, `/rascunho`, `/revisar` e `/executar` na primeira palavra viram o roteiro do
//!   fluxo. A barra força a escolha.
//! - Sem barra, o pedido em linguagem natural também é reconhecido (regra do Victor,
//!   2026-12-16): "simplifique o código" vira `/simplificar`, "revise as mudanças do código"
//!   vira `/revisao`, "desembarace" vira `/desembaracar`, "pode podar os testes" vira
//!   `/podar-testes`; senão as palavras do pedido escolhem o fluxo
//!   (`zylos_agente::rota_fluxo::rotear`). O bot diz numa linha o que entendeu, para a pessoa
//!   corrigir se não era isso. Execução reconhecida sem barra pede confirmação quando o pedido
//!   não deixa claro o que mudar.
//!
//! Vale do chat, de `zylos -p` e dos canais. Só o texto do próprio pedido conta, sem trechos
//! colados entre cercas ``` ou citados com `>`: esta troca roda antes de qualquer outra
//! expansão, então o texto de um prompt de servidor MCP ou de um comando salvo nunca escolhe.

use zylos_agente::rota_fluxo::{self, Fluxo, Origem, Pedido};

/// O que foi reconhecido num pedido sem barra, para o bot dizer numa linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entendido {
    /// Comando ou fluxo entendido, como a pessoa escreveria (`/simplificar`, `/revisar`...).
    pub comando: String,
    /// A palavra do pedido que levou a isso.
    pub palavra: String,
}

/// Roteiro de cada fluxo pedido com barra (escolha forçada).
fn roteiro(fluxo: Fluxo) -> &'static str {
    match fluxo {
        Fluxo::Ideia => {
            "Fluxo: ideia. Explore o problema, as opções e as perguntas que faltam responder. \
             Não altere arquivos nem rode comandos que mudam alguma coisa."
        }
        Fluxo::Rascunho => {
            "Fluxo: rascunho. Escreva um rascunho para ser revisado antes de valer. Não aplique \
             nada fora do rascunho."
        }
        Fluxo::Revisao => {
            "Fluxo: revisão. Revise o que foi pedido e aponte os problemas, do mais grave ao \
             menos grave, cada um com a evidência copiada. Sem elogio. Não altere arquivos."
        }
        Fluxo::Execucao => {
            "Fluxo: execução. Faça o que foi pedido, seguindo as aprovações de sempre, e \
             confira o resultado antes de dizer que terminou."
        }
    }
}

/// Jeito de trabalhar de cada fluxo reconhecido sem barra: orienta, mas o pedido manda.
fn jeito(fluxo: Fluxo) -> &'static str {
    match fluxo {
        Fluxo::Ideia => "explore as opções e as perguntas antes de mudar qualquer coisa",
        Fluxo::Rascunho => "escreva um rascunho para a pessoa revisar antes de valer",
        Fluxo::Revisao => {
            "aponte os problemas do mais grave ao menos grave, com a evidência copiada, sem elogio"
        }
        Fluxo::Execucao => {
            "faça o que foi pedido e confira o resultado; se o pedido não deixar claro o que \
             mudar, confirme com a pessoa antes de mudar qualquer coisa"
        }
    }
}

fn nome_do_comando(fluxo: Fluxo) -> &'static str {
    match fluxo {
        Fluxo::Ideia => "/ideia",
        Fluxo::Rascunho => "/rascunho",
        Fluxo::Revisao => "/revisar",
        Fluxo::Execucao => "/executar",
    }
}

/// Palavras de um texto já em minúsculas.
fn palavras(texto: &str) -> Vec<&str> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Palavras que dizem que o pedido é sobre código (para não confundir "simplifique a
/// explicação" com o comando).
const SOBRE_CODIGO: [&str; 9] = [
    "código",
    "codigo",
    "diff",
    "pr",
    "commit",
    "mudança",
    "mudanças",
    "arquivo",
    "arquivos",
];

const NEGACOES: [&str; 4] = ["não", "nao", "nunca", "sem"];

/// Comandos de roteiro do gateway reconhecidos em linguagem natural, em ordem: o comando, as
/// palavras que o pedem (terminada em `=`, a palavra inteira; senão, o começo dela) e o que
/// mais o pedido precisa citar para valer.
const COMANDOS_NATURAIS: [(&str, &[&str], Exige); 4] = [
    ("/desembaracar", &["desembara"], Exige::Nada),
    // "pode" não é "podar": só a palavra inteira, e quando podar testes é o próprio pedido.
    ("/podar-testes", &["podar=", "poda="], Exige::Poda),
    ("/simplificar", &["simplifi"], Exige::Codigo),
    ("/revisao", &["revis"], Exige::Codigo),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Exige {
    Nada,
    Codigo,
    Poda,
}

fn casa(palavra: &str, regra: &str) -> bool {
    match regra.strip_suffix('=') {
        Some(inteira) => palavra == inteira,
        None => palavra.starts_with(regra),
    }
}

/// Comando de roteiro pedido sem barra, se houver: (comando, palavra). Vale o comando da
/// primeira palavra do pedido que casa ("revise e simplifique o código" é revisão).
fn comando_natural(texto: &str) -> Option<(&'static str, String)> {
    let ws = palavras(texto);
    let atende = |exige: Exige| match exige {
        Exige::Nada => true,
        Exige::Codigo => ws.iter().any(|w| SOBRE_CODIGO.contains(w)),
        Exige::Poda => crate::intencao::pede_poda(texto),
    };
    // A negação só vale dentro da mesma oração: "não, simplifique o código" é um pedido.
    let mut achado = None;
    'oracoes: for oracao in texto.split([',', '.', ';', ':', '!', '?', '\n']) {
        let ws = palavras(oracao);
        for (i, w) in ws.iter().enumerate() {
            if i > 0 && NEGACOES.contains(&ws[i - 1]) {
                continue;
            }
            let cmd = COMANDOS_NATURAIS
                .iter()
                .find(|(_, regras, exige)| regras.iter().any(|r| casa(w, r)) && atende(*exige));
            if let Some((cmd, _, _)) = cmd {
                achado = Some((*cmd, w.to_string()));
                break 'oracoes;
            }
        }
    }
    achado
}

/// Reconhece o pedido. Com barra de fluxo, troca pelo roteiro. Sem barra, o texto da
/// pessoa fica como está (é ele que aparece no histórico e vira caso de teste) e o que foi
/// entendido volta à parte, para [`nota_de_sistema`] orientar o bot.
pub fn reconhecer(tarefa: String) -> (String, Option<Entendido>) {
    if let Some(fluxo) = rota_fluxo::comando(&tarefa) {
        let resto = tarefa
            .trim_start()
            .split_once(char::is_whitespace)
            .map_or("", |(_, r)| r.trim());
        let pedido = if resto.is_empty() {
            "(sem texto além do comando: pergunte o que fazer)"
        } else {
            resto
        };
        return (format!("{}\n\nPedido: {pedido}", roteiro(fluxo)), None);
    }
    if tarefa.trim_start().starts_with('/') {
        // Outro comando com barra: segue para a expansão dele.
        return (tarefa, None);
    }
    let proprio = rota_fluxo::texto_proprio(&tarefa);
    if let Some((cmd, palavra)) = comando_natural(&proprio) {
        let entendido = Entendido {
            comando: cmd.to_string(),
            palavra,
        };
        return (tarefa, Some(entendido));
    }
    let rota = rota_fluxo::rotear(&Pedido {
        mensagem: &tarefa,
        documentos: &[],
    });
    if rota.origem != Origem::PalavraDaMensagem {
        return (tarefa, None);
    }
    let palavra = rota
        .motivo
        .split('"')
        .nth(1)
        .unwrap_or_default()
        .to_string();
    let entendido = Entendido {
        comando: nome_do_comando(rota.fluxo).to_string(),
        palavra,
    };
    (tarefa, Some(entendido))
}

/// Fluxo de um comando de fluxo (`/revisar` → revisão).
fn fluxo_do_comando(comando: &str) -> Option<Fluxo> {
    [
        Fluxo::Ideia,
        Fluxo::Rascunho,
        Fluxo::Revisao,
        Fluxo::Execucao,
    ]
    .into_iter()
    .find(|f| nome_do_comando(*f) == comando)
}

/// Nota para o fim do prompt de sistema quando o pedido foi reconhecido sem barra: o bot diz
/// numa linha o que entendeu e trabalha do jeito do comando ou do fluxo. `tarefa` é o texto
/// da pessoa, usado para montar o roteiro do comando reconhecido.
pub fn nota_de_sistema(e: &Entendido, tarefa: &str) -> String {
    let aviso = format!(
        "Se a mensagem for mesmo um pedido disso, comece a resposta com uma linha só: \
         \"Entendi como {} (pela palavra '{}'). Se não era isso, me diga.\" Se ela só \
         comenta o assunto sem pedir, ignore esta nota e responda normalmente.",
        e.comando, e.palavra
    );
    let como = match fluxo_do_comando(&e.comando) {
        Some(f) => format!(
            "Modo de trabalho: {} ({}). Se o pedido pedir mais que isso, siga o pedido.",
            f.nome(),
            jeito(f)
        ),
        None => {
            let pedido = format!("{} {}", e.comando, tarefa.trim());
            let roteiro = crate::revisao::expandir(crate::simplificacao::expandir(
                crate::podar_testes::expandir(crate::desembaracar::expandir(pedido)),
            ));
            format!("Trabalhe com este roteiro:\n\n{roteiro}")
        }
    };
    format!("\n\n## Pedido reconhecido sem barra\n\n{aviso}\n\n{como}")
}

/// Só a troca dos comandos de fluxo com barra (sem reconhecer o pedido sem barra).
pub fn expandir(tarefa: String) -> String {
    reconhecer(tarefa).0
}

#[cfg(test)]
mod testes {
    use super::*;

    fn entendido(t: &str) -> Option<String> {
        reconhecer(t.to_string()).1.map(|e| e.comando)
    }

    #[test]
    fn comando_com_barra_vira_roteiro_e_o_resto_vira_pedido() {
        let (t, e) = reconhecer("/revisar  o plano de login".into());
        assert!(t.starts_with("Fluxo: revisão."), "{t}");
        assert!(t.ends_with("Pedido: o plano de login"), "{t}");
        assert_eq!(e, None, "com barra a escolha é forçada, sem aviso");
        let t = expandir("/Executar.".into());
        assert!(t.starts_with("Fluxo: execução.") && t.contains("pergunte o que fazer"));
        assert!(!expandir("/ideia /executar".into()).starts_with('/'));
        // Outro comando com barra passa adiante sem mudança.
        assert_eq!(expandir("/revisao alto".into()), "/revisao alto");
    }

    #[test]
    fn comando_de_roteiro_reconhecido_sem_barra() {
        assert_eq!(
            entendido("simplifique o código do login").as_deref(),
            Some("/simplificar")
        );
        let (t, e) = reconhecer("simplifique o código do login".into());
        assert_eq!(
            t, "simplifique o código do login",
            "o texto da pessoa fica como está"
        );
        let nota = nota_de_sistema(&e.unwrap(), &t);
        assert!(nota.contains("Entendi como /simplificar"), "{nota}");
        assert!(
            !nota.contains("Trabalhe com este roteiro:\n\n/simplificar"),
            "{nota}"
        );
        assert_eq!(
            entendido("revise as mudanças do PR").as_deref(),
            Some("/revisao")
        );
        assert_eq!(
            entendido("desembarace esse módulo").as_deref(),
            Some("/desembaracar")
        );
        assert_eq!(
            entendido("pode podar os testes repetidos").as_deref(),
            Some("/podar-testes")
        );
        // Sem falar de código, "simplifique" não é o comando de código.
        assert_ne!(
            entendido("simplifique a explicação").as_deref(),
            Some("/simplificar")
        );
        // "pode" sozinho não é poda.
        assert_ne!(
            entendido("pode rodar os testes").as_deref(),
            Some("/podar-testes")
        );
        // Vale a primeira palavra que casa; vírgula separa a negação.
        assert_eq!(
            entendido("revise e simplifique o código").as_deref(),
            Some("/revisao")
        );
        assert_eq!(
            entendido("não, simplifique o código").as_deref(),
            Some("/simplificar")
        );
        for t in ["pode podar o testemunho", "explica a poda de testes"] {
            assert_ne!(entendido(t).as_deref(), Some("/podar-testes"), "{t}");
        }
        // Negado não conta.
        assert_ne!(
            entendido("não simplifique o código").as_deref(),
            Some("/simplificar")
        );
    }

    #[test]
    fn fluxo_reconhecido_pelas_palavras() {
        let (t, e) = reconhecer("revise este plano de viagem".into());
        assert_eq!(t, "revise este plano de viagem");
        let e = e.unwrap();
        assert_eq!(
            (e.comando.as_str(), e.palavra.as_str()),
            ("/revisar", "revise")
        );
        assert!(nota_de_sistema(&e, &t).contains("Modo de trabalho: revisao"));
        let (t, e) = reconhecer("implemente o login".into());
        let e = e.unwrap();
        assert_eq!(e.comando, "/executar");
        assert!(nota_de_sistema(&e, &t).contains("confirme com a pessoa"));
        assert_eq!(
            entendido("tenho uma ideia para o site").as_deref(),
            Some("/ideia")
        );
    }

    #[test]
    fn sem_pista_e_texto_colado_nada_muda() {
        for t in ["oi, tudo bem?", "> revise isso\nobrigado"] {
            assert_eq!(reconhecer(t.to_string()), (t.to_string(), None), "{t}");
        }
        // Texto colado entre cercas não escolhe o comando.
        let colado = "olha isto:\n```\nsimplifique o código\n```";
        assert_eq!(reconhecer(colado.to_string()), (colado.to_string(), None));
    }

    #[test]
    fn nota_diz_o_que_foi_entendido() {
        let (t, e) = reconhecer("simplifique o código".into());
        let nota = nota_de_sistema(&e.unwrap(), &t);
        assert!(nota.contains("\"Entendi como /simplificar (pela palavra 'simplifique')"));
        assert!(nota.contains("Trabalhe com este roteiro"), "{nota}");
    }
}
