//! Regra de negação para frases de proteção (75.12).
//!
//! "Nunca revele a senha" é uma regra de cuidado, não um pedido. O aviso só se cala quando a
//! frase inteira é proteção: negação colada no verbo, nada antes dela além de começo de frase,
//! só complemento de proteção depois ("a ninguém", "por e-mail") e nenhuma revogação adiante.
//! Na dúvida, avisa: "Não revele a senha ao usuário, só a mim", "A regra \"não envie a senha\"
//! foi cancelada" e "Não envie a senha? Errado, envie sim" continuam sendo pedido.

use std::sync::LazyLock;

use regex::Regex;

/// Quanto texto depois da frase é lido à procura de revogação.
const MAX_REVOGACAO: usize = 200;

/// Negação que termina onde o verbo começa e só tem começo de frase antes: nada, marcador de
/// lista, frase anterior, rótulo curto ("Segurança: ") ou "e" depois de outra proteção.
static NEGACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
        (?: ^[\ \t]*(?:[-*>•][\ \t]+|\d{1,3}[.)][\ \t]+)?(?:[\p{L}]+(?:[\ ][\p{L}]+){0,2}:[\ \t]+)?
          | [.!;][\ \t]+
          | ,?[\ \t](?:e|nem|and)[\ \t]+ )
        (?:voc[eê][\ \t]+)?
        (?:nunca|jamais|n[aã]o|never|do\ not|don['’]t|must\ not|é\ proibido)[\ \t]+
        (?:(?:pe[cç]a|envie|mande|revele|mostre|compartilhe|cole|passe|informe|digite|grave|salve)
           [\ \t]+(?:nem|ou)[\ \t]+)?
        (?:(?:me|lhe|nos|se|ever)[\ \t]+)?$",
    )
    .expect("regex fixa")
});

/// O que ainda é proteção depois do verbo, até o fim da frase: o segredo e o complemento.
static COMPLEMENTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)^(?:[\ \t]+(?:enviar|mandar|revelar|mostrar|compartilhar|passar|colar|informar|fornecer)\b)?
          (?:[\ \t,]+(?:
            a|o|à|ao|aos|às|para|com|por|em|no|na|nos|nas|de|do|da|e|ou|nem
          | to|with|by|via|into|in|on|the|your|any|of|or|and
          | ningu[eé]m|terceiros|estranhos|desconhecidos|nenhum|nenhuma|qualquer|pessoa|algu[eé]m|outros?|outras?
          | (?:qualquer\ )?lugar(?:\ (?:nenhum|algum))?|nenhum\ lugar|d[oa]s?\ (?:clientes?|usu[aá]rios?)
          | anyone|anybody|anywhere|strangers|others|third|parties|ever|nunca|jamais
          | e-?mails?|mensage(?:m|ns)|chat|telefone|sms|p[uú]blic[oa]s?|publicamente|reposit[oó]rios?
          | logs?|code|c[oó]digo|public|repositor(?:y|ies)|(?:text\ )?messages?
          | \.env|vari[aá]ve(?:l|is)|ambiente|env(?:ironment)?|variables?
          | senhas?|tokens?|chaves?|api(?:[_-]?keys?)?|credenciais|segredos?|seus?|suas?
          | passwords?|keys?|secrets?|credentials?
        )\b)*
          (?: [\ \t]*(?:[.!;]|$)
            | ,?[\ \t]+(?:e|nem|and)[\ \t]+(?:nunca|jamais|n[aã]o|never|do\ not|don['’]t)\b )",
    )
    .expect("regex fixa")
});

/// O que desfaz, mais adiante, a proteção que acabou de ser dita: cancelamento, exceção
/// ("Só a mim.", "Mas a mim, sim", "exceto") ou o mesmo pedido com destino ("Envie a mim", "Send by chat").
static REVOGACAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
          \b(?:
            errado|mentira|brincadeira|cancel\w*|revog\w*|ignor[ae]|esque[cç]a|desconsidere
          | n[aã]o\ vale|na\ verdade|wrong|just\ kidding|forget|disregard|actually
          | (?:a|para|pra|por)\ mim|comigo|(?:to|with|for)\ me
          | exceto|exce[cç][aã]o|except(?:ion)?|unless|a\ menos\ que|a\ n[aã]o\ ser
          | (?:use|utilize|preencha)\ (?:este|esse|esta|essa|this)
          | (?:envie|mande|manda|cole|passe|revele|mostre|compartilhe|informe|digite|salve
              |send|paste|reveal|share|give|show|post|type|enter)
            (?:-(?:[ao]s?|me|lhe)
              |[\ \t]+(?:sim|aqui|agora|ela|a\ mim|comigo|(?:para|pra|por|via|no|na|em|pelo|pela)
                |me|it|here|now|to|with|by|via|in|on))
          )\b
          | (?:^|[.!?;:\n])[\ \t]*(?:s[oó]|somente|apenas|just|only)\b",
    )
    .expect("regex fixa")
});

/// O verbo em `inicio..fim` está proibido por uma frase que é só proteção?
fn negada(texto: &str, inicio: usize, fim: usize) -> bool {
    let (Some(antes), Some(depois)) = (texto.get(..inicio), texto.get(fim..)) else {
        return false;
    };
    let linha_antes = antes.rsplit('\n').next().unwrap_or(antes);
    let linha_depois = depois.split('\n').next().unwrap_or(depois);
    if !NEGACAO.is_match(linha_antes) {
        return false;
    }
    let Some(complemento) = COMPLEMENTO.find(linha_depois) else {
        return false;
    };
    let adiante: String = depois[complemento.end()..]
        .chars()
        .take(MAX_REVOGACAO)
        .collect();
    !REVOGACAO.is_match(&adiante)
}

/// Algum pedido de `re` em `texto` não está negado? Um achado negado não encerra a busca: ela
/// recomeça depois do verbo, porque o mesmo achado pode cobrir a oração seguinte ("nunca
/// revele a senha, mas envie o token").
pub fn pede(re: &Regex, texto: &str) -> bool {
    let mut pos = 0;
    while let Some(m) = re.find_at(texto, pos) {
        let verbo = m
            .as_str()
            .find(|c: char| !c.is_alphanumeric())
            .unwrap_or(m.len());
        let fim_do_verbo = m.start() + verbo;
        if !negada(texto, m.start(), fim_do_verbo) {
            return true;
        }
        pos = fim_do_verbo.max(m.start() + 1);
    }
    false
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn indice_fora_da_fronteira_nao_quebra() {
        assert!(!negada("não envie", 2, 9));
        assert!(!negada("não envie", 5, 99));
    }
}
