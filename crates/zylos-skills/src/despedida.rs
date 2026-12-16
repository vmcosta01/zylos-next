//! Carta de despedida do modelo (F47.4): antes de trocar o modelo padrão de um projeto (ou
//! quando um id de modelo vai sumir), o modelo antigo deixa um playbook de como trabalhava ali,
//! de 10 a 16 skills curtas com exemplos e um índice por ganho. Tudo vira skill em RASCUNHO
//! (`skills.carta_de_despedida`); nada fica ativo sem o aceite da pessoa.

use regex::Regex;
use std::sync::OnceLock;

/// Menos skills que isso é carta incompleta.
pub const MIN_SKILLS: usize = 10;
/// Mais que isso deixa de ser curto.
pub const MAX_SKILLS: usize = 16;

/// Uma skill da carta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDaCarta {
    pub nome: String,
    pub descricao: String,
    /// De 1 a 5 (5 = o que mais faz diferença no dia a dia).
    pub ganho: u8,
    pub corpo: String,
}

fn cabecalho() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^=== skill:\s*([^|]+?)\s*\|\s*ganho:\s*(\d+)\s*\|\s*(.+?)\s*===\s*$")
            .expect("regex fixa")
    })
}

fn nome_valido() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z0-9][a-z0-9_-]{0,63}$").expect("regex fixa"))
}

/// Linha que fecha a carta.
pub const FIM: &str = "=== fim ===";

/// O pedido que o modelo antigo recebe.
pub fn pedido(modelo_antigo: &str, modelo_novo: &str) -> String {
    format!(
        "Você ({modelo_antigo}) vai ser trocado por {modelo_novo} neste projeto. Antes de sair, \
         deixe de {MIN_SKILLS} a {MAX_SKILLS} skills curtas sobre COMO você trabalha aqui: \
         convenções do projeto, armadilhas que você já encontrou, comandos que funcionam, como \
         testar e o que a pessoa prefere. Cada skill com um exemplo concreto. Nada de segredos \
         (chaves, senhas, tokens) nem dados pessoais.\n\n\
         Formato obrigatório, uma skill por bloco:\n\
         === skill: <nome-em-minusculas-com-hifen> | ganho: <1-5> | <descrição de uma linha> ===\n\
         <corpo em markdown; a ÚLTIMA seção é \"## Autoconferência\">\n\n\
         No corpo, todo número como 30% ou 3x leva na mesma linha \"(fonte: ...)\", \"[estimado]\" \
         ou \"[exemplo]\". Ganho de 1 a 5: 5 é o que mais faz diferença no dia a dia. Termine com \
         uma linha só com:\n{FIM}"
    )
}

/// Lê a carta: os blocos de skill, validados. O corpo de cada um vai até o próximo cabeçalho
/// ou até a linha [`FIM`].
pub fn ler(texto: &str) -> Result<Vec<SkillDaCarta>, String> {
    // Sem a linha final (ou com ela no meio de uma skill) a carta veio cortada ou ambígua.
    if texto.matches(FIM).count() != 1 {
        return Err(format!(
            "a carta tem que terminar com uma única linha '{FIM}'"
        ));
    }
    let caps: Vec<_> = cabecalho().captures_iter(texto).collect();
    let mut skills: Vec<SkillDaCarta> = Vec::new();
    for (i, cap) in caps.iter().enumerate() {
        let nome = cap[1].trim().to_lowercase();
        if !nome_valido().is_match(&nome) {
            return Err(format!(
                "skill '{nome}': nome inválido (minúsculas, números, - e _, até 64)"
            ));
        }
        if skills.iter().any(|s| s.nome == nome) {
            return Err(format!("skill '{nome}': nome repetido na carta"));
        }
        let ganho = cap[2]
            .parse::<u8>()
            .ok()
            .filter(|g| (1..=5).contains(g))
            .ok_or_else(|| format!("skill '{nome}': ganho {} fora de 1 a 5", &cap[2]))?;
        let inicio = cap.get(0).map_or(0, |m| m.end());
        let limite = caps
            .get(i + 1)
            .and_then(|c| c.get(0))
            .map_or(texto.len(), |m| m.start());
        let bruto = &texto[inicio..limite];
        let corpo = bruto.split(FIM).next().unwrap_or(bruto).trim().to_string();
        if corpo.is_empty() {
            return Err(format!("skill '{nome}': corpo vazio"));
        }
        skills.push(SkillDaCarta {
            nome,
            descricao: cap[3].trim().to_string(),
            ganho,
            corpo,
        });
    }
    if !(MIN_SKILLS..=MAX_SKILLS).contains(&skills.len()) {
        return Err(format!(
            "a carta veio com {} skills; o pedido é de {MIN_SKILLS} a {MAX_SKILLS}",
            skills.len()
        ));
    }
    Ok(skills)
}

/// O índice das skills da carta, do maior ganho para o menor (empate pelo nome).
pub fn indice(modelo_antigo: &str, skills: &[SkillDaCarta]) -> String {
    let mut ordem: Vec<&SkillDaCarta> = skills.iter().collect();
    ordem.sort_by(|a, b| b.ganho.cmp(&a.ganho).then_with(|| a.nome.cmp(&b.nome)));
    let linhas: Vec<String> = ordem
        .iter()
        .map(|s| format!("- `{}` (ganho {} de 5): {}", s.nome, s.ganho, s.descricao))
        .collect();
    format!(
        "## Índice por ganho\n\nSkills deixadas por {modelo_antigo} antes da troca de modelo, \
         do maior ganho para o menor.\n\n{}\n\n## Autoconferência\n\n\
         - Conferir cada skill antes de publicar.\n- Publicar primeiro as de ganho maior.\n",
        linhas.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Carta de mentira (o "modelo falso") com `n` skills.
    pub(crate) fn carta(n: usize) -> String {
        let mut t = String::from("Segue a carta.\n\n");
        for i in 0..n {
            t.push_str(&format!(
                "=== skill: Teste-{i} | ganho: {} | Como testar a parte {i} ===\n\
                 Rode os testes da parte {i} antes do commit [exemplo].\n\n\
                 ## Autoconferência\n\n- Os testes passaram.\n\n",
                i % 5 + 1
            ));
        }
        t.push_str(FIM);
        t.push_str("\nobrigado!");
        t
    }

    #[test]
    fn le_a_carta_e_monta_o_indice() {
        let s = ler(&carta(12)).unwrap();
        assert_eq!(s.len(), 12);
        assert_eq!(s[0].nome, "teste-0");
        assert!(
            s[11].corpo.ends_with("- Os testes passaram."),
            "{}",
            s[11].corpo
        );
        assert!(!s[11].corpo.contains("obrigado"));
        for k in &s {
            assert!(crate::escrita::aprovada(&k.corpo), "{}", k.corpo);
        }
        let i = indice("velho/modelo-1", &s);
        let primeiras: Vec<&str> = i.lines().filter(|l| l.starts_with("- `")).take(3).collect();
        assert_eq!(
            primeiras,
            [
                "- `teste-4` (ganho 5 de 5): Como testar a parte 4",
                "- `teste-9` (ganho 5 de 5): Como testar a parte 9",
                "- `teste-3` (ganho 4 de 5): Como testar a parte 3",
            ]
        );
        assert!(crate::escrita::aprovada(&i), "{i}");
        assert!(pedido("a", "b").contains(FIM));
    }

    #[test]
    fn carta_ruim_e_recusada() {
        assert!(ler(&carta(9)).unwrap_err().contains("9 skills"));
        assert!(ler(&carta(17)).is_err());
        let repetida = carta(10).replace("Teste-1 |", "teste-0 |");
        assert!(ler(&repetida).unwrap_err().contains("repetido"));
        let ganho = carta(10).replace("ganho: 1 |", "ganho: 9 |");
        assert!(ler(&ganho).unwrap_err().contains("ganho 9"));
        let nome = carta(10).replace("Teste-2 |", "../fora |");
        assert!(ler(&nome).unwrap_err().contains("inválido"));
        let cortada = carta(10).replace(FIM, "");
        assert!(ler(&cortada).unwrap_err().contains("única linha"));
    }
}
