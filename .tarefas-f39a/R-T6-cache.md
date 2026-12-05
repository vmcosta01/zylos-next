Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T6 (F39.19): arquivo `crates/zylos-agente/src/cache_prefixo.rs`

Contexto: o provedor (Anthropic, OpenAI) dá desconto em tokens de entrada lidos do cache de prompt, que vale para o PREFIXO idêntico da conversa. Quando o agente edita mensagens antigas (poda, compactação), o prefixo muda a partir da primeira mensagem editada e o cache daí em diante se perde. Queremos: (1) saber, a cada chamada, quantas mensagens do começo são iguais às da chamada anterior (prefixo estável) e onde foi a primeira edição; (2) medir no rastro a taxa de acerto de cache; (3) decidir se vale reescrever o histórico agora (break-even: custo de perder o cache vs. economia por turno das mensagens a menos).

Dependências permitidas: serde (Serialize, Deserialize), serde_json, sha2 (`use sha2::{Digest, Sha256};`).

Especificação:
- `pub fn impressao(m: &Mensagem) -> String`: sha256 hex (16 primeiros) de `serde_json::to_string(m)` (ou "" se falhar).
- `#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)] pub struct EstadoCache { pub impressoes: Vec<String>, pub sistema: String /* impressao do sistema */, pub chamadas: u64, pub entrada_total: u64, pub cache_lido_total: u64, pub cache_escrito_total: u64 }`.
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Comparacao { pub prefixo_estavel: usize, pub primeira_edicao: Option<usize>, pub sistema_mudou: bool, pub mensagens: usize }`.
- `impl EstadoCache`:
  - `pub fn comparar(&self, sistema: &str, mensagens: &[Mensagem]) -> Comparacao`: prefixo_estavel = quantas mensagens iniciais têm a mesma impressão da chamada anterior (0 se o sistema mudou); primeira_edicao = Some(i) se alguma mensagem i < impressoes.len() mudou (a primeira); None se só cresceu.
  - `pub fn registrar_chamada(&mut self, sistema: &str, mensagens: &[Mensagem], entrada: u64, cache_lido: u64, cache_escrito: u64)`: guarda as novas impressões e soma os totais.
  - `pub fn taxa_acerto(&self) -> f64`: cache_lido_total / (entrada_total + cache_lido_total + cache_escrito_total); 0.0 sem dados. (Na Anthropic `entrada` NÃO inclui os tokens lidos do cache.)
- `#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub struct Precos { pub entrada: f64, pub cache_lido: f64, pub cache_escrito: f64 }` (USD por milhão de tokens) com `pub const ANTHROPIC_PADRAO: Precos` = entrada 3.0, cache_lido 0.3, cache_escrito 3.75.
- `pub fn vale_reescrever(tokens_prefixo_perdido: u64, tokens_poupados_por_turno: u64, turnos_restantes_estimados: u64, p: &Precos) -> (bool, f64)`: custo extra de reescrever = tokens_prefixo_perdido * (cache_escrito - cache_lido) / 1e6 (o que era lido barato precisa ser escrito de novo); economia = tokens_poupados_por_turno * cache_lido * turnos_restantes / 1e6 + tokens_poupados_por_turno * (cache_escrito) / 1e6 (o turno da reescrita já não paga esses tokens). Devolve (economia >= custo, economia - custo).
- `pub fn primeira_editavel_sem_perder(estado: &EstadoCache, mensagens: usize, margem: usize) -> usize`: índice a partir do qual editar não perde o prefixo cacheado da última chamada: `estado.impressoes.len().saturating_sub(margem).min(mensagens)`. (A compactação usa para preferir editar depois desse ponto.)

Critério de aceite (testes): só acrescentar mensagens → primeira_edicao None e prefixo_estavel = tamanho anterior; editar a mensagem 2 de 6 → primeira_edicao Some(2), prefixo 2; trocar o sistema → prefixo 0 e sistema_mudou; taxa_acerto com números conhecidos; vale_reescrever: prefixo grande + poucos turnos = false, muitos turnos = true; serde ida e volta.

## Resultado: compila, clippy limpo, testes do módulo passam. Rascunho do GPTAstra; o transporte perdeu linhas soltas (valores 0.0/1.0/0.6) que o coordenador restaurou. No T7 o coordenador também corrigiu termos_da_pergunta (o rascunho passava tudo para minúsculas antes de quebrar CamelCase) e trocou os nomes de uma letra dos testes por nomes reais, porque termos com menos de 3 letras são descartados pela própria especificação.

## Arquivo crates/zylos-agente/src/cache_prefixo.rs
```rust
//! Prefixo do cache de prompt (F39.19): quantas mensagens do começo continuam iguais às da
//! chamada anterior, onde foi a primeira edição, a taxa de acerto do cache e a conta de quando
//! vale reescrever o histórico (custo de perder o cache contra a economia nos próximos turnos).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::Mensagem;

fn hash16(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Impressão de uma mensagem: 16 hex do sha256 do JSON dela ("" se não serializar).
pub fn impressao(m: &Mensagem) -> String {
    serde_json::to_string(m)
        .map(|s| hash16(s.as_bytes()))
        .unwrap_or_default()
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EstadoCache {
    pub impressoes: Vec<String>,
    /// Impressão do sistema da última chamada.
    pub sistema: String,
    pub chamadas: u64,
    pub entrada_total: u64,
    pub cache_lido_total: u64,
    pub cache_escrito_total: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparacao {
    pub prefixo_estavel: usize,
    pub primeira_edicao: Option<usize>,
    pub sistema_mudou: bool,
    pub mensagens: usize,
}

impl EstadoCache {
    pub fn comparar(&self, sistema: &str, mensagens: &[Mensagem]) -> Comparacao {
        let sistema_mudou = self.sistema != hash16(sistema.as_bytes());
        let mut prefixo_estavel = 0;
        let mut primeira_edicao = None;
        for (i, (msg, antiga)) in mensagens.iter().zip(&self.impressoes).enumerate() {
            if impressao(msg) == *antiga {
                prefixo_estavel += 1;
            } else {
                primeira_edicao = Some(i);
                break;
            }
        }
        if sistema_mudou {
            prefixo_estavel = 0;
        }
        Comparacao {
            prefixo_estavel,
            primeira_edicao,
            sistema_mudou,
            mensagens: mensagens.len(),
        }
    }

    pub fn registrar_chamada(
        &mut self,
        sistema: &str,
        mensagens: &[Mensagem],
        entrada: u64,
        cache_lido: u64,
        cache_escrito: u64,
    ) {
        self.sistema = hash16(sistema.as_bytes());
        self.impressoes = mensagens.iter().map(impressao).collect();
        self.chamadas += 1;
        self.entrada_total += entrada;
        self.cache_lido_total += cache_lido;
        self.cache_escrito_total += cache_escrito;
    }

    /// Lido do cache sobre tudo que entrou (na Anthropic `entrada` não inclui o lido do cache).
    pub fn taxa_acerto(&self) -> f64 {
        let total = self.entrada_total + self.cache_lido_total + self.cache_escrito_total;
        if total == 0 {
            0.0
        } else {
            self.cache_lido_total as f64 / total as f64
        }
    }
}

/// Preços em USD por milhão de tokens.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Precos {
    pub entrada: f64,
    pub cache_lido: f64,
    pub cache_escrito: f64,
}

pub const ANTHROPIC_PADRAO: Precos = Precos {
    entrada: 3.0,
    cache_lido: 0.3,
    cache_escrito: 3.75,
};

/// Vale reescrever o histórico agora? Custo: o prefixo que era lido barato precisa ser escrito de
/// novo. Economia: os tokens a menos não são escritos neste turno nem lidos nos próximos.
pub fn vale_reescrever(
    tokens_prefixo_perdido: u64,
    tokens_poupados_por_turno: u64,
    turnos_restantes_estimados: u64,
    p: &Precos,
) -> (bool, f64) {
    let custo = tokens_prefixo_perdido as f64 * (p.cache_escrito - p.cache_lido) / 1e6;
    let economia = tokens_poupados_por_turno as f64
        * (p.cache_lido * turnos_restantes_estimados as f64 + p.cache_escrito)
        / 1e6;
    (economia >= custo, economia - custo)
}

/// Índice a partir do qual editar não perde o prefixo cacheado da última chamada.
pub fn primeira_editavel_sem_perder(
    estado: &EstadoCache,
    mensagens: usize,
    margem: usize,
) -> usize {
    estado
        .impressoes
        .len()
        .saturating_sub(margem)
        .min(mensagens)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_acrescentar() {
        let mut est = EstadoCache::default();
        est.registrar_chamada("sys", &[Mensagem::usuario("oi")], 10, 0, 0);
        let m2 = vec![Mensagem::usuario("oi"), Mensagem::usuario("tudo bem")];
        let comp = est.comparar("sys", &m2);
        assert_eq!(comp.prefixo_estavel, 1);
        assert_eq!(comp.primeira_edicao, None);
        assert!(!comp.sistema_mudou);
    }

    #[test]
    fn editar_mensagem() {
        let mut est = EstadoCache::default();
        let msgs: Vec<_> = (0..6).map(|i| Mensagem::usuario(format!("m{i}"))).collect();
        est.registrar_chamada("sys", &msgs, 10, 0, 0);
        let mut msgs2 = msgs.clone();
        msgs2[2] = Mensagem::usuario("editada");
        let comp = est.comparar("sys", &msgs2);
        assert_eq!(comp.prefixo_estavel, 2);
        assert_eq!(comp.primeira_edicao, Some(2));
        assert_eq!(primeira_editavel_sem_perder(&est, 6, 1), 5);
    }

    #[test]
    fn trocar_sistema() {
        let mut est = EstadoCache::default();
        est.registrar_chamada("sys1", &[Mensagem::usuario("oi")], 10, 0, 0);
        let comp = est.comparar("sys2", &[Mensagem::usuario("oi")]);
        assert_eq!(comp.prefixo_estavel, 0);
        assert!(comp.sistema_mudou);
    }

    #[test]
    fn taxa_acerto() {
        let mut est = EstadoCache::default();
        assert_eq!(est.taxa_acerto(), 0.0);
        est.registrar_chamada("s", &[], 50, 30, 20);
        assert!((est.taxa_acerto() - 0.3).abs() < 1e-9);
    }

    #[test]
    fn vale_reescrever_depende_dos_turnos() {
        let p = ANTHROPIC_PADRAO;
        assert!(!vale_reescrever(1_000_000, 100, 2, &p).0);
        assert!(vale_reescrever(1_000, 100_000, 100, &p).0);
    }

    #[test]
    fn serde_ida_e_volta() {
        let mut est = EstadoCache::default();
        est.registrar_chamada("s", &[Mensagem::usuario("a")], 10, 5, 2);
        let json = serde_json::to_string(&est).unwrap();
        assert_eq!(serde_json::from_str::<EstadoCache>(&json).unwrap(), est);
    }
}
```
