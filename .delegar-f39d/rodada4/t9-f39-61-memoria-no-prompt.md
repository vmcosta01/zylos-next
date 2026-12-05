Você é um engenheiro Rust sênior escrevendo código para o zylos-next (workspace Rust, edição 2021, rust-version 1.82). Regras obrigatórias:
- Só Rust. Identificadores, comentários e mensagens em português do Brasil (sem acento em identificadores). Comentários curtos, só onde o porquê não é óbvio.
- Sem `unsafe`, sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` ou `Result<_, String>` simples.
- Só estas dependências externas (já no workspace): serde, serde_json, thiserror, chrono, sha2, hex, rusqlite 0.32 (bundled), tempfile e proptest (só dev), tokio. Nada de crate nova.
- Determinístico e sem rede: testes não podem depender de internet, relógio real (injete o tempo) nem de chave de API.
- Nada de dados pessoais, nomes de pessoas reais, caminhos de máquina, e-mails ou chaves no código ou nos testes (o repositório é público).
- O código tem de compilar sem avisos do clippy (`clippy::all`).
- Responda SÓ com os arquivos completos, cada um assim:
### ARQUIVO: caminho/relativo/ao/repo.rs
```rust
...conteúdo completo...
```
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~250 linhas no total.

TAREFA:
Item F39.61, parte 2: ligar o classificador de tipo de memória no arquivo de memórias do bot. Já existe `crates/zylos-evolucao/src/tipo_memoria.rs` com `pub enum TipoMemoria { Preferencia, Decisao, Correcao, Descoberta, Problema, Fato }` (`as_str()` dá "preferencia", "decisao", "correcao", "descoberta", "problema", "fato"; `FromStr`), `pub fn classificar(texto: &str) -> Classificacao` (`Classificacao { tipo, confianca: f32 }`) e `pub fn prioridade(t: TipoMemoria) -> u8` (0 = vem primeiro).
Reescreva `crates/zylos-evolucao/src/memoria.rs` (abaixo, completo) mudando só:
1. `juntar`: o tipo vem do revisor (`m.tipo`); se for um dos seis tipos (aceite também com acento) usa esse; se for vazio, desconhecido ou "fato", usa `classificar(&m.texto)` (se o classificador der Fato, fica fato). A linha passa a ser `- [tipo 0.NN] texto (AAAA-MM-DD)` com a confiança em duas casas (1.00 quando veio do revisor com tipo explícito diferente de fato). O parser de linhas existentes (dedupe) tem de continuar funcionando com o formato antigo `- [tipo] texto (data)` e com o novo.
2. `para_prompt`: em vez de pegar só as mais novas, ordena as linhas por (prioridade do tipo, mais nova primeiro) e enche até `LIMITE_PROMPT`; linha de tipo desconhecido conta como fato. A saída lista as escolhidas agrupadas na ordem de prioridade (preferências e decisões primeiro). Mude o texto do cabeçalho para "Memórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):".
3. Testes novos: tipo vindo do revisor é respeitado; "fato" que o classificador reconhece como preferência vira `[preferencia 0.NN]`; formato antigo continua deduplicando; com o orçamento apertado, uma preferência antiga entra no prompt antes de vários fatos novos (monte o texto à mão e use uma função auxiliar pura `escolher(linhas: &[&str], limite: usize) -> Vec<String>` que `para_prompt` usa, para testar sem `Conhecimento`). Mantenha os testes atuais passando (ajuste o esperado do teste `junta_sem_repetir` para o formato novo).

=== crates/zylos-evolucao/src/memoria.rs (atual) ===
//! 33.2 — Memórias por tenant em `memoria/<tenant>/memorias.md` e o trecho que entra no
//! começo de cada conversa.
//!
//! Formato: uma linha por memória, `- [tipo] texto (AAAA-MM-DD)`. O arquivo é texto puro de
//! propósito: a pessoa pode ler e corrigir no cockpit, e o diff no git é legível.
//!
//! Só a camada de memória vai para o prompt do executor; a wiki fica com quem propõe
//! (34.20, refinamento §4.12: o executor não lê a wiki).

use chrono::NaiveDate;

use crate::conhecimento::Conhecimento;
use crate::erro::Resultado;
use crate::revisor::MemoriaAchada;

/// Teto do trecho de memória no prompt, em caracteres.
pub const LIMITE_PROMPT: usize = 4_000;

/// Nome de pasta seguro (tenant, id de execução).
pub fn seguro(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if t.is_empty() || t.chars().all(|c| c == '_') {
        "_".to_string()
    } else {
        t
    }
}

/// O arquivo de memórias de um tenant.
pub fn caminho(tenant: &str) -> String {
    format!("memoria/{}/memorias.md", seguro(tenant))
}

/// Uma memória pode ser guardada? Recusa vazio, longo e o que parece segredo.
pub fn aceitavel(texto: &str) -> bool {
    let t = texto.trim();
    if t.len() < 8 || t.chars().count() > 300 || t.contains('\n') {
        return false;
    }
    let baixo = t.to_lowercase();
    let palavras_segredo = [
        "senha",
        "password",
        "api key",
        "api_key",
        "apikey",
        "token",
        "secret",
        "cartão",
        "cartao",
        "cvv",
        "-----begin",
    ];
    if palavras_segredo.iter().any(|p| baixo.contains(p)) {
        return false;
    }
    // Sequência longa sem espaço com letras e dígitos (chave, hash, token).
    !t.split_whitespace().any(|w| {
        w.len() >= 24
            && w.chars().any(|c| c.is_ascii_digit())
            && w.chars().any(|c| c.is_ascii_alphabetic())
    })
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Junta memórias novas às atuais, sem repetir (compara o texto sem pontuação).
pub fn juntar(atual: &str, novas: &[MemoriaAchada], dia: NaiveDate) -> String {
    let mut s = if atual.trim().is_empty() {
        "# Memórias\n\n".to_string()
    } else {
        let mut a = atual.to_string();
        if !a.ends_with('\n') {
            a.push('\n');
        }
        a
    };
    let existentes: Vec<String> = atual
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(|l| {
            let sem_tipo = l.split_once("] ").map_or(l, |(_, r)| r);
            let sem_data = sem_tipo.rsplit_once(" (").map_or(sem_tipo, |(t, _)| t);
            normal(sem_data)
        })
        .collect();
    let mut vistas = existentes;
    for m in novas {
        let n = normal(&m.texto);
        if n.is_empty() || vistas.contains(&n) {
            continue;
        }
        let tipo = match m.tipo.as_str() {
            "correcao" | "preferencia" | "fato" => m.tipo.as_str(),
            _ => "fato",
        };
        s.push_str(&format!(
            "- [{tipo}] {} ({})\n",
            m.texto.trim(),
            dia.format("%Y-%m-%d")
        ));
        vistas.push(n);
    }
    s
}

/// O trecho para o fim da mensagem de sistema, ou `None` se não há memórias.
/// Quando passa do limite, ficam as mais novas (o fim do arquivo).
pub fn para_prompt(c: &Conhecimento, tenant: &str) -> Resultado<Option<String>> {
    let Some(texto) = c.ler(&caminho(tenant))? else {
        return Ok(None);
    };
    let linhas: Vec<&str> = texto.lines().filter(|l| l.starts_with("- ")).collect();
    if linhas.is_empty() {
        return Ok(None);
    }
    let mut escolhidas: Vec<&str> = Vec::new();
    let mut total = 0;
    for l in linhas.iter().rev() {
        if total + l.len() + 1 > LIMITE_PROMPT {
            break;
        }
        total += l.len() + 1;
        escolhidas.push(l);
    }
    escolhidas.reverse();
    Ok(Some(format!(
        "\n\n## O que você já aprendeu com esta pessoa\n\nMemórias de conversas anteriores (as mais novas valem mais; a pessoa pode corrigi-las):\n{}\n",
        escolhidas.join("\n")
    )))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn m(t: &str) -> MemoriaAchada {
        MemoriaAchada {
            tipo: "correcao".into(),
            texto: t.into(),
        }
    }

    #[test]
    fn junta_sem_repetir() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let a = juntar("", &[m("A pessoa usa vírgula decimal.")], dia);
        let b = juntar(
            &a,
            &[
                m("a pessoa usa vírgula decimal"),
                m("A pessoa mora em Recife"),
            ],
            dia,
        );
        assert_eq!(b.matches("- [").count(), 2);
        assert!(b.contains("- [correcao] A pessoa mora em Recife (2026-12-02)"));
    }

    #[test]
    fn recusa_segredos_e_lixo() {
        assert!(aceitavel("A pessoa prefere respostas curtas"));
        assert!(!aceitavel("A senha do banco é 1234"));
        assert!(!aceitavel("A chave é sk-abc123def456ghi789jkl012mno"));
        assert!(!aceitavel("curto"));
        assert!(!aceitavel("linha\nquebrada aqui"));
    }

    #[test]
    fn tenant_seguro() {
        assert_eq!(caminho("../../x"), "memoria/______x/memorias.md");
        assert_eq!(caminho(""), "memoria/_/memorias.md");
        assert_eq!(caminho("acme-01"), "memoria/acme-01/memorias.md");
    }
}
