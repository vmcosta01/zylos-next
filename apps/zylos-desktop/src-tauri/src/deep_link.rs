//! Links `zylos://` (F19.B5).
//!
//! Rotas aceitas (lista fechada; qualquer outra coisa é ignorada):
//! - `zylos://chat/<bot>`: abre o chat com esse bot;
//! - `zylos://execucao/<id>`: abre a execução;
//! - `zylos://aprovacao/<id>`: abre o painel de aprovações;
//! - `zylos://fluxo/<id>`: abre o fluxo;
//! - `zylos://sessao/<id>`: abre a sessão (conversa guardada) no chat (F37.21);
//! - `zylos://instalar-persona/<id>`: abre a tela de personas para a pessoa confirmar;
//! - `zylos://projeto/<nome>`: abre o projeto na aba Projetos (F31).
//!
//! O identificador só aceita letras, dígitos, `.`, `_` e `-` (até 128). Query, fragmento,
//! usuário, porta e segmentos a mais fazem o link ser recusado: nenhum pedaço do link vira
//! comando, caminho de arquivo ou argumento. O link só troca de tela no cockpit.
//!
//! Com o app fechado, o link chega como argumento da primeira instância e fica guardado
//! em [`Pendente`] até o cockpit carregar e pedir (`pedido_pendente`). Com o app aberto,
//! a segunda instância repassa o link e ele vira o evento `zylos:abrir` na hora.

use std::sync::RwLock;

/// Para onde o link leva.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destino {
    Chat(String),
    Execucao(String),
    Aprovacao(String),
    Fluxo(String),
    Sessao(String),
    InstalarPersona(String),
    Projeto(String),
}

impl Destino {
    /// `(destino, id)` no formato do evento `zylos:abrir` que o cockpit entende.
    pub fn para_evento(&self) -> (&'static str, &str) {
        match self {
            Destino::Chat(b) => ("chat", b),
            Destino::Execucao(i) => ("execucao", i),
            Destino::Aprovacao(i) => ("aprovacoes", i),
            Destino::Fluxo(i) => ("fluxo", i),
            Destino::Sessao(i) => ("sessao", i),
            Destino::InstalarPersona(i) => ("instalar-persona", i),
            Destino::Projeto(n) => ("projeto", n),
        }
    }
}

fn id_valido(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && s != "."
        && s != ".."
}

/// Lê um link `zylos://rota/id`. `None` para qualquer coisa fora da lista.
pub fn ler(link: &str) -> Option<Destino> {
    let resto = link.trim().strip_prefix("zylos://")?;
    if resto.contains(['?', '#', '@', ':', '\\', '%']) {
        return None;
    }
    let resto = resto.strip_suffix('/').unwrap_or(resto);
    let (rota, id) = resto.split_once('/')?;
    if !id_valido(id) {
        return None;
    }
    let id = id.to_string();
    Some(match rota.to_ascii_lowercase().as_str() {
        "chat" => Destino::Chat(id),
        "execucao" => Destino::Execucao(id),
        "aprovacao" => Destino::Aprovacao(id),
        "fluxo" => Destino::Fluxo(id),
        "sessao" | "sessão" => Destino::Sessao(id),
        "instalar-persona" => Destino::InstalarPersona(id),
        "projeto" => Destino::Projeto(id),
        _ => return None,
    })
}

/// O primeiro link válido de uma lista (argumentos do processo ou URLs do plugin).
pub fn primeiro<'a>(links: impl IntoIterator<Item = &'a str>) -> Option<Destino> {
    links.into_iter().find_map(ler)
}

/// Link recebido antes de o cockpit carregar.
#[derive(Default)]
pub struct Pendente(RwLock<Option<Destino>>);

impl Pendente {
    pub fn guardar(&self, d: Destino) {
        if let Ok(mut g) = self.0.write() {
            *g = Some(d);
        }
    }

    /// Entrega uma vez só.
    pub fn tirar(&self) -> Option<Destino> {
        self.0.write().ok().and_then(|mut g| g.take())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotas_da_lista() {
        assert_eq!(
            ler("zylos://chat/pesquisador"),
            Some(Destino::Chat("pesquisador".into()))
        );
        assert_eq!(
            ler("zylos://execucao/595d6ae7-c4a4-4a06-8842-9f382a6afcf9/"),
            Some(Destino::Execucao(
                "595d6ae7-c4a4-4a06-8842-9f382a6afcf9".into()
            ))
        );
        assert_eq!(
            ler("zylos://aprovacao/x1").unwrap().para_evento(),
            ("aprovacoes", "x1")
        );
        assert_eq!(ler("zylos://fluxo/f_2"), Some(Destino::Fluxo("f_2".into())));
        assert_eq!(
            ler("zylos://projeto/site").unwrap().para_evento(),
            ("projeto", "site")
        );
        assert!(ler("zylos://projeto/../x").is_none());
        assert_eq!(
            ler("zylos://sessao/s-1").unwrap().para_evento(),
            ("sessao", "s-1")
        );
        assert!(ler("ZYLOS://chat/b").is_none());
        assert_eq!(ler("zylos://Chat/b"), Some(Destino::Chat("b".into())));
        assert_eq!(
            ler("zylos://instalar-persona/revisor")
                .unwrap()
                .para_evento(),
            ("instalar-persona", "revisor")
        );
    }

    #[test]
    fn recusa_o_que_nao_e_rota_simples() {
        for ruim in [
            "",
            "zylos://",
            "zylos://chat",
            "zylos://chat/",
            "zylos://desconhecida/x",
            "zylos://chat/a/b",
            "zylos://chat/../etc",
            "zylos://chat/..",
            "zylos://chat/a?cmd=rm",
            "zylos://chat/a#x",
            "zylos://user@chat/a",
            "zylos://chat:80/a",
            "zylos://chat/a%2Fb",
            "zylos://chat/a b",
            "zylos://chat/C:\\x",
            "http://chat/a",
            "zylos:chat/a",
        ] {
            assert_eq!(ler(ruim), None, "{ruim}");
        }
        assert_eq!(ler(&format!("zylos://chat/{}", "a".repeat(129))), None);
        assert!(ler(&format!("zylos://chat/{}", "a".repeat(128))).is_some());
    }

    #[test]
    fn primeiro_valido_dos_argumentos_e_pendente_entrega_uma_vez() {
        let args = [
            "zylos-desktop",
            "--flag",
            "zylos://chat/b",
            "zylos://fluxo/f",
        ];
        assert_eq!(primeiro(args), Some(Destino::Chat("b".into())));
        let p = Pendente::default();
        p.guardar(Destino::Fluxo("f".into()));
        assert_eq!(p.tirar(), Some(Destino::Fluxo("f".into())));
        assert_eq!(p.tirar(), None);
    }
}
