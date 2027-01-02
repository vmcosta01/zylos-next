//! Comandos com barra do chat (`/projetos`, `/aprovacoes`, …): um registro só, usado pela
//! caixa de mensagem e pelo painel de atalhos. Ideia trazida do Hermes Agent, onde os
//! comandos também saem de uma lista única.
//!
//! Um comando nunca vai para o modelo: ele só abre uma tela ou uma ação do próprio cockpit.

use crate::tabs::Tab;

/// O tutorial, com fotos, escrito para quem abre o zylos pela primeira vez.
pub const TUTORIAL: &str =
    "https://github.com/vmcosta01/zylos-next/blob/master/docs/tutorial/README.md";

/// O que um comando faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Abre a tela.
    Tela(Tab),
    /// Limpa a caixa e começa uma conversa nova.
    NovaConversa,
    /// Começa uma conversa nova herdando o resumo da atual.
    ContinuarEmNova,
    /// Abre a busca (Ctrl+K).
    Buscar,
    /// Abre o painel de atalhos (Ctrl+/).
    Atalhos,
    /// Abre o tutorial, fora do cockpit.
    Tutorial,
    /// Pedido ao bot: põe o comando na caixa, para completar e enviar.
    Escrever,
}

/// Um comando com barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comando {
    /// Nome sem a barra, em minúsculas e sem acento (é o que se digita).
    pub nome: &'static str,
    pub descricao_pt: &'static str,
    pub descricao_en: &'static str,
    pub acao: Acao,
}

impl Comando {
    pub fn descricao(&self, en: bool) -> &'static str {
        if en {
            self.descricao_en
        } else {
            self.descricao_pt
        }
    }
}

const fn c(nome: &'static str, pt: &'static str, en: &'static str, acao: Acao) -> Comando {
    Comando {
        nome,
        descricao_pt: pt,
        descricao_en: en,
        acao,
    }
}

/// Todos os comandos, na ordem em que aparecem na lista.
pub const COMANDOS: &[Comando] = &[
    c(
        "nova",
        "Começa uma conversa nova",
        "Starts a new conversation",
        Acao::NovaConversa,
    ),
    c(
        "continuar",
        "Começa uma conversa nova com o resumo desta",
        "Starts a new conversation with a summary of this one",
        Acao::ContinuarEmNova,
    ),
    c(
        "buscar",
        "Procura qualquer tela pelo nome",
        "Finds any screen by name",
        Acao::Buscar,
    ),
    c(
        "atalhos",
        "Mostra os atalhos de teclado",
        "Shows the keyboard shortcuts",
        Acao::Atalhos,
    ),
    c(
        "tutorial",
        "Abre o tutorial do zylos",
        "Opens the zylos tutorial (in Portuguese)",
        Acao::Tutorial,
    ),
    c(
        "aprovacoes",
        "Abre as aprovações pendentes",
        "Opens pending approvals",
        Acao::Tela(Tab::HitlApproval),
    ),
    c(
        "entrada",
        "Abre a caixa de entrada",
        "Opens the inbox",
        Acao::Tela(Tab::Inbox),
    ),
    c(
        "projetos",
        "Abre os projetos",
        "Opens projects",
        Acao::Tela(Tab::Empresas),
    ),
    c(
        "agentes",
        "Abre a visão geral dos agentes",
        "Opens the agents overview",
        Acao::Tela(Tab::Agents),
    ),
    c(
        "execucoes",
        "Abre as execuções",
        "Opens runs",
        Acao::Tela(Tab::Execucoes),
    ),
    c(
        "dia",
        "Abre o painel do dia",
        "Opens today's panel",
        Acao::Tela(Tab::PainelDia),
    ),
    c(
        "tarefas",
        "Abre as tarefas",
        "Opens tasks",
        Acao::Tela(Tab::Tasks),
    ),
    c(
        "fluxos",
        "Abre os fluxos",
        "Opens flows",
        Acao::Tela(Tab::Fluxos),
    ),
    c(
        "memoria",
        "Abre a memória",
        "Opens memory",
        Acao::Tela(Tab::Memory),
    ),
    c(
        "caderno",
        "Abre as suas notas",
        "Opens your notes",
        Acao::Tela(Tab::Caderno),
    ),
    c(
        "documentos",
        "Abre os documentos",
        "Opens documents",
        Acao::Tela(Tab::Documentos),
    ),
    c(
        "habilidades",
        "Abre as habilidades",
        "Opens skills",
        Acao::Tela(Tab::Skills),
    ),
    c(
        "evolucao",
        "Abre a evolução das habilidades",
        "Opens skill evolution",
        Acao::Tela(Tab::SkillEvolution),
    ),
    c(
        "tokens",
        "Abre o uso de tokens e custos",
        "Opens token usage and costs",
        Acao::Tela(Tab::Tokens),
    ),
    c("logs", "Abre os logs", "Opens logs", Acao::Tela(Tab::Logs)),
    c(
        "preferencias",
        "Abre as preferências",
        "Opens preferences",
        Acao::Tela(Tab::Preferencias),
    ),
    c(
        "enviar",
        "Faz o commit, abre o PR e leva até o merge",
        "Commits, opens the PR and takes it to the merge",
        Acao::Escrever,
    ),
    c(
        "vigiar",
        "Vigia um PR já aberto (diga o número)",
        "Watches an open PR (give its number)",
        Acao::Escrever,
    ),
    c(
        "conselheiro",
        "Faz a tarefa com outro modelo de conselheiro (diga o modelo e a tarefa)",
        "Does the task with another model as adviser (give the model and the task)",
        Acao::Escrever,
    ),
];

/// Se o texto da caixa é um comando sendo digitado (`/` no começo, sem espaço nem quebra de
/// linha), devolve o que vem depois da barra.
pub fn prefixo_digitado(texto: &str) -> Option<&str> {
    let resto = texto.strip_prefix('/')?;
    (!resto.contains(char::is_whitespace)).then_some(resto)
}

/// Comandos que começam com o prefixo (sem diferença de maiúsculas nem acentos); se nenhum
/// começa, os que o contêm.
pub fn filtrar(prefixo: &str) -> Vec<&'static Comando> {
    let p = sem_acento(&prefixo.to_lowercase());
    let comeca: Vec<_> = COMANDOS.iter().filter(|c| c.nome.starts_with(&p)).collect();
    if !comeca.is_empty() {
        return comeca;
    }
    COMANDOS.iter().filter(|c| c.nome.contains(&p)).collect()
}

/// O comando de tela cujo nome é exatamente o texto (ex.: `/projetos` digitado inteiro e Enter).
/// Os [`Acao::Escrever`] vão para o bot.
pub fn exato(texto: &str) -> Option<&'static Comando> {
    let nome = sem_acento(&prefixo_digitado(texto.trim())?.to_lowercase());
    COMANDOS
        .iter()
        .find(|c| c.nome == nome && c.acao != Acao::Escrever)
}

fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            o => o,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_unicos_minusculos_sem_acento() {
        let mut vistos = std::collections::HashSet::new();
        for c in COMANDOS {
            assert!(vistos.insert(c.nome), "repetido: {}", c.nome);
            assert_eq!(c.nome, sem_acento(&c.nome.to_lowercase()));
            assert!(c.nome.chars().all(|ch| ch.is_ascii_lowercase()));
            assert!(!c.descricao_pt.is_empty() && !c.descricao_en.is_empty());
        }
    }

    #[test]
    fn so_conta_como_comando_sem_espaco() {
        assert_eq!(prefixo_digitado("/pro"), Some("pro"));
        assert_eq!(prefixo_digitado("/"), Some(""));
        assert_eq!(prefixo_digitado("/projetos agora"), None);
        assert_eq!(prefixo_digitado("oi /projetos"), None);
        assert_eq!(prefixo_digitado("/a\nb"), None);
    }

    #[test]
    fn filtra_por_comeco_e_depois_por_trecho() {
        let nomes = |p| filtrar(p).iter().map(|c| c.nome).collect::<Vec<_>>();
        assert_eq!(nomes("pro"), vec!["projetos"]);
        assert_eq!(nomes("a"), vec!["atalhos", "aprovacoes", "agentes"]);
        assert_eq!(nomes("Aprovações"), vec!["aprovacoes"]);
        assert_eq!(nomes("cuc"), vec!["execucoes"]);
        assert_eq!(nomes("").len(), COMANDOS.len());
        // 47.10: os atalhos de PR e o conselheiro também aparecem.
        assert_eq!(nomes("env"), vec!["enviar"]);
        assert_eq!(nomes("vig"), vec!["vigiar"]);
        assert_eq!(nomes("cons"), vec!["conselheiro"]);
        assert!(nomes("xyz").is_empty());
    }

    #[test]
    fn exato_acha_o_comando_inteiro() {
        assert_eq!(
            exato("/projetos").map(|c| c.acao),
            Some(Acao::Tela(Tab::Empresas))
        );
        assert_eq!(
            exato(" /Memória ").map(|c| c.acao),
            Some(Acao::Tela(Tab::Memory))
        );
        assert_eq!(exato("/proj"), None);
        // Vai para o bot: não pode ficar preso na caixa.
        assert_eq!(exato("/enviar "), None);
        assert_eq!(exato("projetos"), None);
    }
}
