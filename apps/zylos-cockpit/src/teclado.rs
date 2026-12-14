//! Teclado por padrão nos componentes interativos do cockpit (F56.17).
//!
//! Os padrões do WAI-ARIA Authoring Practices, num lugar só, para todo componente agir igual:
//!
//! | Padrão | Teclas |
//! |---|---|
//! | lista (`listbox`, paleta, sugestões) | ↓ ↑ andam (dão a volta), Home/End vão às pontas, letras buscam pelo começo do rótulo |
//! | abas (`tablist`) | → ← andam (dão a volta), Home/End; só a aba atual fica no Tab (`tabindex` 0, as outras −1) |
//!
//! Tudo aqui é cálculo puro (testado sem navegador); os componentes só aplicam o índice. A
//! jornada de teclado do `zylos-cockpit-navegador` confere o comportamento no Chrome.

/// Direção em que as setas andam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eixo {
    /// Listas: ↓ e ↑.
    Vertical,
    /// Abas: → e ←.
    Horizontal,
}

/// O índice depois da tecla, ou `None` se a tecla não é de navegação (ou não há itens).
///
/// # Examples
///
/// ```
/// use zylos_cockpit::teclado::{proximo, Eixo};
/// assert_eq!(proximo("ArrowDown", Eixo::Vertical, 2, 3), Some(0));
/// assert_eq!(proximo("End", Eixo::Horizontal, 0, 3), Some(2));
/// assert_eq!(proximo("ArrowDown", Eixo::Horizontal, 0, 3), None);
/// ```
pub fn proximo(tecla: &str, eixo: Eixo, atual: usize, total: usize) -> Option<usize> {
    if total == 0 {
        return None;
    }
    let atual = atual.min(total - 1);
    let (frente, tras) = match eixo {
        Eixo::Vertical => ("ArrowDown", "ArrowUp"),
        Eixo::Horizontal => ("ArrowRight", "ArrowLeft"),
    };
    match tecla {
        t if t == frente => Some((atual + 1) % total),
        t if t == tras => Some(if atual == 0 { total - 1 } else { atual - 1 }),
        "Home" => Some(0),
        "End" => Some(total - 1),
        _ => None,
    }
}

fn simples(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

/// Digitar para buscar: o primeiro rótulo depois de `atual` (dando a volta) que começa com
/// `busca`, sem diferenciar maiúsculas nem acentos. A mesma letra repetida passa ao próximo
/// que começa com ela.
///
/// # Examples
///
/// ```
/// use zylos_cockpit::teclado::por_digitacao;
/// let r = ["Chat", "Caixa", "Atividade"];
/// assert_eq!(por_digitacao("a", &r, 0), Some(2));
/// assert_eq!(por_digitacao("c", &r, 0), Some(1));
/// ```
pub fn por_digitacao(busca: &str, rotulos: &[&str], atual: usize) -> Option<usize> {
    let b = simples(busca.trim());
    if b.is_empty() || rotulos.is_empty() {
        return None;
    }
    let n = rotulos.len();
    let atual = atual.min(n - 1);
    (1..=n)
        .map(|d| (atual + d) % n)
        .find(|&i| simples(rotulos[i].trim()).starts_with(&b))
}

/// `tabindex` do item `i` num grupo com foco móvel: só o atual entra no Tab.
pub fn tabindex(i: usize, atual: usize) -> &'static str {
    if i == atual {
        "0"
    } else {
        "-1"
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn setas_dao_a_volta_e_pontas() {
        for (t, a, esperado) in [
            ("ArrowDown", 0, Some(1)),
            ("ArrowDown", 2, Some(0)),
            ("ArrowUp", 0, Some(2)),
            ("ArrowUp", 2, Some(1)),
            ("Home", 2, Some(0)),
            ("End", 0, Some(2)),
            ("ArrowRight", 0, None),
            ("a", 0, None),
        ] {
            assert_eq!(proximo(t, Eixo::Vertical, a, 3), esperado, "{t} de {a}");
        }
        assert_eq!(proximo("ArrowRight", Eixo::Horizontal, 2, 3), Some(0));
        assert_eq!(proximo("ArrowLeft", Eixo::Horizontal, 0, 3), Some(2));
        assert_eq!(proximo("ArrowDown", Eixo::Horizontal, 0, 3), None);
        assert_eq!(proximo("ArrowDown", Eixo::Vertical, 0, 0), None);
        // Índice fora (a lista encolheu): vale o último.
        assert_eq!(proximo("ArrowUp", Eixo::Vertical, 9, 3), Some(1));
    }

    #[test]
    fn digitar_busca_pelo_comeco_sem_acento_e_repete() {
        let r = ["Chat", "Caixa de entrada", "Átividade", "Configuração"];
        assert_eq!(por_digitacao("a", &r, 0), Some(2));
        assert_eq!(por_digitacao("C", &r, 0), Some(1));
        assert_eq!(por_digitacao("c", &r, 1), Some(3));
        assert_eq!(por_digitacao("c", &r, 3), Some(0));
        assert_eq!(por_digitacao("conf", &r, 0), Some(3));
        assert_eq!(por_digitacao("z", &r, 0), None);
        assert_eq!(por_digitacao(" ", &r, 0), None);
    }

    #[test]
    fn so_o_atual_entra_no_tab() {
        assert_eq!(tabindex(1, 1), "0");
        assert_eq!(tabindex(0, 1), "-1");
    }
}
