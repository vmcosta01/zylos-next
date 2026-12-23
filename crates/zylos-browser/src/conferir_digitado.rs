//! Conferir o que foi digitado num campo (F78.7): a comparação, sem navegador.
//!
//! O site que formata sozinho (CPF com pontos, maiúsculas, limite de tamanho) não é erro e
//! ninguém mexe. Só letra perdida ou fora de ordem é defeito que vale redigitar.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conferencia {
    Igual,
    Formatado,
    Embaralhado,
    Diferente,
}

/// Só letras e números, sem diferença de caixa: o que sobra quando o site formata.
fn essencia(texto: &str) -> Vec<char> {
    texto
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `parte` aparece em `todo` na mesma ordem, com ou sem buracos.
fn na_mesma_ordem(parte: &[char], todo: &[char]) -> bool {
    let mut resto = todo.iter();
    parte.iter().all(|c| resto.any(|t| t == c))
}

fn ordenada(mut v: Vec<char>) -> Vec<char> {
    v.sort_unstable();
    v
}

/// Compara o texto pedido com o valor que ficou no campo; `maximo` é o `maxlength` dele.
pub fn conferir(pedido: &str, lido: &str, maximo: Option<usize>) -> Conferencia {
    let (pedido, lido) = (pedido.replace("\r\n", "\n"), lido.replace("\r\n", "\n"));
    if pedido == lido {
        return Conferencia::Igual;
    }
    if lido.is_empty() {
        return Conferencia::Embaralhado;
    }
    let cortado = maximo == Some(lido.chars().count()) && pedido.starts_with(&lido);
    let (p, l) = (essencia(&pedido), essencia(&lido));
    let digitos: Vec<char> = p.iter().copied().filter(char::is_ascii_digit).collect();
    let so_filtrou = !digitos.is_empty() && l == digitos;
    if cortado || p == l || so_filtrou {
        return Conferencia::Formatado;
    }
    let perdeu_letras = l.len() < p.len() && l.len() * 2 >= p.len() && na_mesma_ordem(&l, &p);
    if perdeu_letras || ordenada(p) == ordenada(l) {
        return Conferencia::Embaralhado;
    }
    Conferencia::Diferente
}

/// O que dizer ao agente. Nunca traz o texto digitado: pode ser senha.
pub fn aviso(c: Conferencia, corrigido: bool) -> Option<&'static str> {
    match (c, corrigido) {
        (Conferencia::Igual, false) => None,
        (Conferencia::Igual | Conferencia::Formatado, true) => {
            Some("As letras tinham saído embaralhadas; digitei de novo e agora conferem.")
        }
        (Conferencia::Formatado, false) => Some("O site formatou o valor sozinho."),
        (Conferencia::Embaralhado, _) => Some(
            "ATENÇÃO: o campo ficou com letras faltando ou fora de ordem, mesmo digitando de novo. \
             Confira antes de enviar.",
        ),
        (Conferencia::Diferente, _) => {
            Some("ATENÇÃO: o campo mostra um valor diferente do digitado. Confira antes de enviar.")
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn iguais() {
        assert_eq!(conferir("ola", "ola", None), Conferencia::Igual);
    }

    #[test]
    fn quebra_de_linha_normalizada() {
        assert_eq!(
            conferir("linha1\r\nlinha2", "linha1\nlinha2", None),
            Conferencia::Igual
        );
    }

    #[test]
    fn cpf_formatado() {
        assert_eq!(
            conferir("52998224725", "529.982.247-25", None),
            Conferencia::Formatado
        );
    }

    #[test]
    fn telefone_formatado() {
        assert_eq!(
            conferir("11987654321", "(11) 98765-4321", None),
            Conferencia::Formatado
        );
    }

    #[test]
    fn maiusculas() {
        assert_eq!(conferir("abc123", "ABC123", None), Conferencia::Formatado);
    }

    #[test]
    fn campo_so_digitos() {
        assert_eq!(conferir("abc123def", "123", None), Conferencia::Formatado);
    }

    #[test]
    fn corte_no_limite() {
        assert_eq!(
            conferir("abcdefghij", "abcde", Some(5)),
            Conferencia::Formatado
        );
    }

    #[test]
    fn letras_trocadas() {
        assert_eq!(conferir("abc", "acb", None), Conferencia::Embaralhado);
    }

    #[test]
    fn letras_perdidas() {
        assert_eq!(
            conferir("abcdefgh", "abdegh", None),
            Conferencia::Embaralhado
        );
    }

    #[test]
    fn vazio() {
        assert_eq!(conferir("abc", "", None), Conferencia::Embaralhado);
    }

    #[test]
    fn sugestao_diferente() {
        assert_eq!(
            conferir("maria", "maria silva", None),
            Conferencia::Diferente
        );
    }

    #[test]
    fn so_avisa_quando_ha_o_que_dizer() {
        assert_eq!(aviso(Conferencia::Igual, false), None);
        let ainda_ruim = aviso(Conferencia::Embaralhado, true).unwrap_or_default();
        assert!(ainda_ruim.starts_with("ATENÇÃO"));
        let corrigido = aviso(Conferencia::Igual, true).unwrap_or_default();
        assert!(corrigido.contains("agora conferem"));
    }
}
