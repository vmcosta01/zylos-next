//! Atalhos por contexto (F62.5): o mesmo atalho pode valer diferente conforme onde está o
//! foco. A pilha de contextos vai do mais raso ao mais fundo (`[Global, Editor]`); o mais
//! fundo ganha, e dentro de um contexto o atalho da pessoa vem antes do de fábrica. Uma
//! ligação sem ação desliga o atalho naquele contexto (é assim que o editor de texto devolve
//! Ctrl+K e Ctrl+1…9 para a digitação).
//!
//! Os atalhos da pessoa ficam no `localStorage` (chave `zylos-atalhos`) como JSON:
//! `[{"tecla": "Ctrl+J", "contexto": "global", "acao": "buscar"}]` (`"acao": null` desliga).

use serde::Deserialize;

use crate::tabs::{Shortcut, Tab};

/// Chave do `localStorage` com os atalhos da pessoa.
pub const CHAVE: &str = "zylos-atalhos";

/// Onde o foco está. A ordem das variantes não importa: quem diz a profundidade é a pilha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contexto {
    /// Qualquer lugar do cockpit.
    Global,
    /// Campo de texto, área de texto ou `contenteditable` em foco.
    Editor,
}

/// A pilha de contextos de agora: `[Global]`, ou `[Global, Editor]` com o foco num campo.
pub fn pilha(foco_em_campo: bool) -> &'static [Contexto] {
    if foco_em_campo {
        &[Contexto::Global, Contexto::Editor]
    } else {
        &[Contexto::Global]
    }
}

/// Uma combinação de teclas. `Ctrl` vale também para ⌘ no Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tecla {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Em minúsculas (`"k"`, `"/"`, `"f5"`).
    pub nome: String,
}

impl Tecla {
    /// Lê `"Ctrl+Shift+A"`. `None` se faltar a tecla ou houver modificador desconhecido.
    pub fn ler(texto: &str) -> Option<Tecla> {
        let mut tecla = Tecla {
            ctrl: false,
            alt: false,
            shift: false,
            nome: String::new(),
        };
        let partes: Vec<&str> = texto.split('+').map(str::trim).collect();
        let (nome, modificadores) = partes.split_last()?;
        for m in modificadores {
            match m.to_ascii_lowercase().as_str() {
                "ctrl" | "cmd" | "⌘" | "meta" => tecla.ctrl = true,
                "alt" | "option" => tecla.alt = true,
                "shift" => tecla.shift = true,
                _ => return None,
            }
        }
        if nome.is_empty() {
            return None;
        }
        tecla.nome = nome.to_lowercase();
        Some(tecla)
    }

    /// A tecla de um keydown. Com Shift, `?` vira `/` (mesma tecla física no ABNT e no US).
    pub fn do_evento(ctrl_ou_meta: bool, alt: bool, shift: bool, key: &str) -> Tecla {
        let nome = match key {
            "?" => "/".to_string(),
            k => k.to_lowercase(),
        };
        Tecla {
            ctrl: ctrl_ou_meta,
            alt,
            shift,
            nome,
        }
    }

    /// Como aparece no painel (`Ctrl+Shift+A`).
    pub fn texto(&self, modificador: &str) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str(modificador);
            s.push('+');
        }
        if self.alt {
            s.push_str("Alt+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        match self.nome.as_str() {
            n if n.chars().count() == 1 => s.push_str(&n.to_uppercase()),
            "f5" => s.push_str("F5"),
            n => s.push_str(n),
        }
        s
    }
}

/// Tecla + contexto → ação (`None` desliga o atalho nesse contexto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligacao {
    pub tecla: Tecla,
    pub contexto: Contexto,
    pub acao: Option<Shortcut>,
}

fn liga(tecla: &str, contexto: Contexto, acao: Option<Shortcut>) -> Option<Ligacao> {
    Some(Ligacao {
        tecla: Tecla::ler(tecla)?,
        contexto,
        acao,
    })
}

/// Os atalhos de fábrica.
pub fn de_fabrica() -> Vec<Ligacao> {
    use Contexto::{Editor, Global};
    let mut v = vec![
        liga("Ctrl+K", Global, Some(Shortcut::OpenPalette)),
        liga("Ctrl+/", Global, Some(Shortcut::Atalhos)),
        liga("Ctrl+Shift+/", Global, Some(Shortcut::Atalhos)),
        liga("Ctrl+Shift+A", Global, Some(Shortcut::Aprovacoes)),
        liga("Ctrl+,", Global, Some(Shortcut::Preferencias)),
        liga("Ctrl+N", Global, Some(Shortcut::NovaConversa)),
        liga("F5", Global, Some(Shortcut::Recarregar)),
        // No editor, Ctrl+K e Ctrl+1…9 ficam com a digitação.
        liga("Ctrl+K", Editor, None),
    ];
    for i in 0..Tab::ALL.len().min(9) {
        let tecla = format!("Ctrl+{}", i + 1);
        v.push(liga(&tecla, Global, Some(Shortcut::SwitchTab(i))));
        v.push(liga(&tecla, Editor, None));
    }
    v.into_iter().flatten().collect()
}

/// A ação da tecla na pilha de contextos (do mais raso ao mais fundo). O contexto mais fundo
/// que tem a tecla decide; dentro dele, a ligação da pessoa vem antes da de fábrica.
pub fn resolver(
    pilha: &[Contexto],
    tecla: &Tecla,
    pessoa: &[Ligacao],
    fabrica: &[Ligacao],
) -> Option<Shortcut> {
    for ctx in pilha.iter().rev() {
        let achada = pessoa
            .iter()
            .chain(fabrica)
            .find(|l| l.contexto == *ctx && l.tecla == *tecla);
        if let Some(l) = achada {
            return l.acao;
        }
    }
    None
}

/// Os atalhos que valem na pilha, um por tecla, na ordem de fábrica e depois os da pessoa
/// (para o painel mostrar o que vale ali).
pub fn efetivos(
    pilha: &[Contexto],
    pessoa: &[Ligacao],
    fabrica: &[Ligacao],
) -> Vec<(Tecla, Shortcut)> {
    let mut vistas: Vec<&Tecla> = Vec::new();
    let mut v = Vec::new();
    for l in fabrica.iter().chain(pessoa) {
        if vistas.contains(&&l.tecla) {
            continue;
        }
        vistas.push(&l.tecla);
        if let Some(acao) = resolver(pilha, &l.tecla, pessoa, fabrica) {
            v.push((l.tecla.clone(), acao));
        }
    }
    v
}

/// Os atalhos salvos neste navegador (vazio fora do navegador ou sem nada salvo).
pub fn salvos() -> Vec<Ligacao> {
    let json = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(CHAVE).ok().flatten());
    let Some(json) = json else {
        return Vec::new();
    };
    let (ligacoes, ignoradas) = da_pessoa(&json);
    if !ignoradas.is_empty() {
        leptos::logging::warn!("atalhos ignorados em {CHAVE}: {ignoradas:?}");
    }
    ligacoes
}

#[derive(Deserialize)]
struct LigacaoTexto {
    tecla: String,
    contexto: Contexto,
    acao: Option<String>,
}

/// Nome de ação no JSON da pessoa → ação. `tela:N` vai para a N-ésima tela (1 = primeira).
fn acao_por_nome(nome: &str) -> Option<Shortcut> {
    Some(match nome {
        "buscar" => Shortcut::OpenPalette,
        "atalhos" => Shortcut::Atalhos,
        "aprovacoes" => Shortcut::Aprovacoes,
        "preferencias" => Shortcut::Preferencias,
        "nova_conversa" => Shortcut::NovaConversa,
        "recarregar" => Shortcut::Recarregar,
        outro => {
            let n: usize = outro.strip_prefix("tela:")?.parse().ok()?;
            (1..=Tab::ALL.len())
                .contains(&n)
                .then(|| Shortcut::SwitchTab(n - 1))?
        }
    })
}

/// Os atalhos da pessoa a partir do JSON salvo. Linha com erro é ignorada (e avisada em
/// `ignoradas`), para um erro de digitação não derrubar os outros atalhos.
pub fn da_pessoa(json: &str) -> (Vec<Ligacao>, Vec<String>) {
    let Ok(linhas) = serde_json::from_str::<Vec<serde_json::Value>>(json) else {
        return (Vec::new(), vec![json.chars().take(80).collect()]);
    };
    let mut ligacoes = Vec::new();
    let mut ignoradas = Vec::new();
    for linha in linhas {
        match ligacao(&linha) {
            Some(l) => ligacoes.push(l),
            None => ignoradas.push(linha.to_string().chars().take(80).collect()),
        }
    }
    (ligacoes, ignoradas)
}

/// Uma linha do JSON; `None` se a tecla, o contexto ou a ação não forem conhecidos.
fn ligacao(linha: &serde_json::Value) -> Option<Ligacao> {
    let l: LigacaoTexto = serde_json::from_value(linha.clone()).ok()?;
    let acao = match l.acao.as_deref() {
        None => None,
        Some(nome) => Some(acao_por_nome(nome)?),
    };
    Some(Ligacao {
        tecla: Tecla::ler(&l.tecla)?,
        contexto: l.contexto,
        acao,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t(s: &str) -> Tecla {
        Tecla::ler(s).unwrap()
    }

    const GLOBAL: &[Contexto] = &[Contexto::Global];
    const EDITOR: &[Contexto] = &[Contexto::Global, Contexto::Editor];

    #[test]
    fn le_e_escreve_teclas() {
        let k = t("Ctrl+Shift+A");
        assert!(k.ctrl && k.shift && !k.alt);
        assert_eq!(k.nome, "a");
        assert_eq!(k.texto("⌘"), "⌘+Shift+A");
        assert_eq!(t("cmd+k"), t("Ctrl+K"));
        assert_eq!(Tecla::ler("Hyper+K"), None);
        assert_eq!(Tecla::ler("Ctrl+"), None);
        assert_eq!(Tecla::do_evento(true, false, true, "?"), t("Ctrl+Shift+/"));
    }

    #[test]
    fn todo_atalho_de_fabrica_e_lido() {
        assert_eq!(de_fabrica().len(), 8 + 2 * Tab::ALL.len().min(9));
    }

    #[test]
    fn contexto_mais_fundo_ganha() {
        let f = de_fabrica();
        assert_eq!(
            resolver(GLOBAL, &t("Ctrl+K"), &[], &f),
            Some(Shortcut::OpenPalette)
        );
        // No editor, Ctrl+K fica com a digitação; Ctrl+Shift+A continua valendo.
        assert_eq!(resolver(EDITOR, &t("Ctrl+K"), &[], &f), None);
        assert_eq!(
            resolver(EDITOR, &t("Ctrl+Shift+A"), &[], &f),
            Some(Shortcut::Aprovacoes)
        );
        assert_eq!(resolver(EDITOR, &t("Ctrl+1"), &[], &f), None);
    }

    #[test]
    fn atalho_da_pessoa_vence_o_de_fabrica_no_mesmo_contexto() {
        let f = de_fabrica();
        let (pessoa, ignoradas) = da_pessoa(
            r#"[{"tecla":"Ctrl+K","contexto":"global","acao":"aprovacoes"},
                {"tecla":"Ctrl+J","contexto":"editor","acao":"buscar"},
                {"tecla":"Ctrl+,","contexto":"global","acao":null},
                {"tecla":"Ctrl+L","contexto":"global","acao":"voar"},
                {"tecla":"Ctrl+M","contexto":"janela","acao":"buscar"}]"#,
        );
        // Linha com ação ou contexto desconhecido sai sozinha; as outras valem.
        assert_eq!(ignoradas.len(), 2, "{ignoradas:?}");
        assert!(ignoradas[0].contains("Ctrl+L") && ignoradas[1].contains("Ctrl+M"));
        assert_eq!(pessoa.len(), 3);
        assert_eq!(
            resolver(GLOBAL, &t("Ctrl+K"), &pessoa, &f),
            Some(Shortcut::Aprovacoes)
        );
        // O desligamento de fábrica no editor (contexto mais fundo) ainda vence.
        assert_eq!(resolver(EDITOR, &t("Ctrl+K"), &pessoa, &f), None);
        assert_eq!(resolver(GLOBAL, &t("Ctrl+J"), &pessoa, &f), None);
        assert_eq!(
            resolver(EDITOR, &t("Ctrl+J"), &pessoa, &f),
            Some(Shortcut::OpenPalette)
        );
        assert_eq!(resolver(GLOBAL, &t("Ctrl+,"), &pessoa, &f), None);
    }

    #[test]
    fn json_quebrado_nao_derruba_nada() {
        let (pessoa, ignoradas) = da_pessoa("isto não é json");
        assert!(pessoa.is_empty());
        assert_eq!(ignoradas.len(), 1);
        assert_eq!(acao_por_nome("tela:1"), Some(Shortcut::SwitchTab(0)));
        assert_eq!(acao_por_nome("tela:0"), None);
        assert_eq!(acao_por_nome(&format!("tela:{}", Tab::ALL.len() + 1)), None);
    }

    #[test]
    fn painel_mostra_o_que_vale_em_cada_contexto() {
        let f = de_fabrica();
        let global = efetivos(GLOBAL, &[], &f);
        let editor = efetivos(EDITOR, &[], &f);
        assert!(global.iter().any(|(k, _)| *k == t("Ctrl+K")));
        assert!(!editor.iter().any(|(k, _)| *k == t("Ctrl+K")));
        assert!(editor
            .iter()
            .any(|(k, a)| *k == t("Ctrl+Shift+A") && *a == Shortcut::Aprovacoes));
        // Uma linha por tecla, mesmo com a tecla ligada em dois contextos.
        let mut teclas: Vec<_> = global.iter().map(|(k, _)| k.texto("Ctrl")).collect();
        let antes = teclas.len();
        teclas.dedup();
        assert_eq!(teclas.len(), antes);
    }
}
