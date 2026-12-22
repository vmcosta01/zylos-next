//! F56.7: especificação com mudanças revisáveis, aprovadas antes do código e conferidas depois.
//!
//! O jeito (ideia do OpenSpec, escrito aqui do zero) mora em arquivos Markdown no repositório:
//!
//! - `especificacoes/<capacidade>/spec.md`: o que o sistema faz hoje. Cada `### Requisito: X`
//!   tem um texto e um ou mais `#### Cenário: Y` com linhas `- QUANDO ...` e `- ENTÃO ...`
//!   (e, opcional, `- TESTE: nome_do_teste` que prova o cenário).
//! - `mudancas/<nome>/proposta.md`: por que e o que muda, em linguagem simples.
//! - `mudancas/<nome>/especificacoes/<capacidade>/spec.md`: o delta, em seções
//!   `## ACRESCENTA Requisitos`, `## ALTERA Requisitos` e `## REMOVE Requisitos`.
//!
//! O caminho de uma mudança: **proposta** (validada) → **aprovada** (por uma pessoa; grava a
//! impressão digital do texto aprovado em `aprovacao.json`) → código → **conferida** (o texto
//! não mudou depois da aprovação e todo cenário acrescentado ou alterado tem um teste que passou)
//! → **arquivada** (o delta entra na especificação e a pasta vai para `mudancas/arquivo/`).
//!
//! Tudo aqui é puro (texto entra, texto sai), para testar sem disco; `zylos spec` faz o disco.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Um cenário: quando/então, e o teste que o prova (se houver).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cenario {
    pub nome: String,
    pub quando: Vec<String>,
    pub entao: Vec<String>,
    pub teste: Option<String>,
}

/// Um requisito: nome, texto e cenários.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requisito {
    pub nome: String,
    pub texto: String,
    pub cenarios: Vec<Cenario>,
}

/// A especificação de uma capacidade, na ordem do arquivo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Especificacao {
    /// O título (`# ...`), se houver.
    pub titulo: String,
    pub requisitos: Vec<Requisito>,
}

/// O delta de uma mudança para uma capacidade.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Delta {
    pub acrescenta: Vec<Requisito>,
    pub altera: Vec<Requisito>,
    /// Só os nomes dos requisitos removidos.
    pub remove: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Secao {
    Nenhuma,
    Acrescenta,
    Altera,
    Remove,
}

/// Tira o prefixo `rotulo` (sem diferenciar maiúsculas e acentos comuns) e devolve o resto.
fn depois_de<'a>(linha: &'a str, rotulos: &[&str]) -> Option<&'a str> {
    for r in rotulos {
        if linha.len() >= r.len()
            && linha.is_char_boundary(r.len())
            && linha[..r.len()].eq_ignore_ascii_case(r)
        {
            return Some(linha[r.len()..].trim());
        }
    }
    None
}

fn requisito_em(linha: &str) -> Option<&str> {
    depois_de(linha, &["### Requisito:", "### Requirement:"])
}

fn cenario_em(linha: &str) -> Option<&str> {
    depois_de(linha, &["#### Cenário:", "#### Cenario:", "#### Scenario:"])
}

/// Lê os requisitos de um trecho de linhas (de uma especificação ou de uma seção do delta).
fn ler_requisitos(linhas: &[&str]) -> Vec<Requisito> {
    let mut out: Vec<Requisito> = Vec::new();
    for bruta in linhas {
        let linha = bruta.trim();
        if let Some(nome) = requisito_em(linha) {
            out.push(Requisito {
                nome: nome.to_string(),
                texto: String::new(),
                cenarios: Vec::new(),
            });
            continue;
        }
        let Some(req) = out.last_mut() else { continue };
        if let Some(nome) = cenario_em(linha) {
            req.cenarios.push(Cenario {
                nome: nome.to_string(),
                quando: Vec::new(),
                entao: Vec::new(),
                teste: None,
            });
            continue;
        }
        if let Some(c) = req.cenarios.last_mut() {
            let item = linha.trim_start_matches(['-', '*']).trim();
            let item = item.trim_start_matches("**").replace("**", "");
            if let Some(r) = depois_de(&item, &["QUANDO", "WHEN", "E QUANDO", "DADO", "GIVEN"]) {
                if r.is_empty() {
                    continue;
                }
                c.quando.push(r.to_string());
            } else if let Some(r) = depois_de(&item, &["ENTÃO", "ENTAO", "THEN", "E ", "AND "]) {
                if r.is_empty() {
                    continue;
                }
                if c.entao.is_empty() && !c.quando.is_empty() && item.starts_with("E ") {
                    // "E ..." antes de qualquer ENTÃO continua o QUANDO.
                    c.quando.push(r.to_string());
                } else {
                    c.entao.push(r.to_string());
                }
            } else if let Some(r) = depois_de(&item, &["TESTE:", "TEST:"]) {
                c.teste = Some(r.trim_matches('`').to_string()).filter(|s| !s.is_empty());
            }
        } else if !linha.is_empty() && !linha.starts_with('#') {
            if !req.texto.is_empty() {
                req.texto.push('\n');
            }
            req.texto.push_str(linha);
        }
    }
    out
}

/// Lê uma especificação (`spec.md` de uma capacidade).
pub fn ler_especificacao(texto: &str) -> Especificacao {
    let linhas: Vec<&str> = texto.lines().collect();
    let titulo = linhas
        .iter()
        .find_map(|l| l.trim().strip_prefix("# ").map(|t| t.trim().to_string()))
        .unwrap_or_default();
    Especificacao {
        titulo,
        requisitos: ler_requisitos(&linhas),
    }
}

/// Lê o delta de uma capacidade.
pub fn ler_delta(texto: &str) -> Delta {
    let mut d = Delta::default();
    let mut secao = Secao::Nenhuma;
    let mut trecho: Vec<&str> = Vec::new();
    let fechar = |secao: Secao, trecho: &mut Vec<&str>, d: &mut Delta| {
        let reqs = ler_requisitos(trecho);
        match secao {
            Secao::Acrescenta => d.acrescenta.extend(reqs),
            Secao::Altera => d.altera.extend(reqs),
            Secao::Remove => d.remove.extend(reqs.into_iter().map(|r| r.nome)),
            Secao::Nenhuma => {}
        }
        trecho.clear();
    };
    for linha in texto.lines() {
        let t = linha.trim();
        if t.starts_with("## ") && !t.starts_with("### ") {
            fechar(secao, &mut trecho, &mut d);
            let cab = t[3..].to_uppercase();
            secao = if cab.starts_with("ACRESCENTA") || cab.starts_with("ADDED") {
                Secao::Acrescenta
            } else if cab.starts_with("ALTERA") || cab.starts_with("MODIFIED") {
                Secao::Altera
            } else if cab.starts_with("REMOVE") {
                Secao::Remove
            } else {
                Secao::Nenhuma
            };
            continue;
        }
        trecho.push(linha);
    }
    fechar(secao, &mut trecho, &mut d);
    d
}

/// Um problema achado na validação, com a capacidade e o requisito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problema {
    pub capacidade: String,
    pub requisito: String,
    pub motivo: String,
}

fn conferir_requisito(cap: &str, r: &Requisito, out: &mut Vec<Problema>) {
    let p = |motivo: String| Problema {
        capacidade: cap.to_string(),
        requisito: r.nome.clone(),
        motivo,
    };
    if r.nome.trim().is_empty() {
        out.push(p("requisito sem nome (### Requisito: <nome>)".into()));
    }
    if r.texto.trim().is_empty() {
        out.push(p(
            "requisito sem texto dizendo o que o sistema deve fazer".into()
        ));
    }
    if r.cenarios.is_empty() {
        out.push(p(
            "requisito sem cenário (#### Cenário: com QUANDO e ENTÃO)".into(),
        ));
    }
    for c in &r.cenarios {
        if c.nome.trim().is_empty() {
            out.push(p("cenário sem nome (#### Cenário: <nome>)".into()));
        }
        if c.quando.is_empty() || c.entao.is_empty() {
            out.push(p(format!(
                "cenário \"{}\" precisa de pelo menos um QUANDO e um ENTÃO",
                c.nome
            )));
        }
    }
}

/// Valida o delta de uma capacidade contra a especificação de hoje (`None` = capacidade nova).
///
/// Acrescentar o que já existe, alterar ou remover o que não existe, e requisito sem cenário
/// quando/então são problemas. Um delta vazio também.
pub fn validar(cap: &str, atual: Option<&Especificacao>, delta: &Delta) -> Vec<Problema> {
    let mut out = Vec::new();
    let existe = |nome: &str| {
        atual.is_some_and(|e| {
            e.requisitos
                .iter()
                .any(|r| r.nome.eq_ignore_ascii_case(nome))
        })
    };
    let p = |req: &str, motivo: &str| Problema {
        capacidade: cap.to_string(),
        requisito: req.to_string(),
        motivo: motivo.to_string(),
    };
    if delta.acrescenta.is_empty() && delta.altera.is_empty() && delta.remove.is_empty() {
        out.push(p(
            "",
            "delta vazio: use ## ACRESCENTA, ## ALTERA ou ## REMOVE Requisitos",
        ));
    }
    let mut vistos = BTreeSet::new();
    let todos = delta
        .acrescenta
        .iter()
        .map(|r| r.nome.as_str())
        .chain(delta.altera.iter().map(|r| r.nome.as_str()))
        .chain(delta.remove.iter().map(String::as_str));
    for nome in todos {
        if !vistos.insert(nome.to_lowercase()) {
            out.push(p(nome, "o mesmo requisito aparece duas vezes no delta"));
        }
    }
    for r in &delta.acrescenta {
        if existe(&r.nome) {
            out.push(p(&r.nome, "já existe na especificação; use ALTERA"));
        }
        conferir_requisito(cap, r, &mut out);
    }
    for r in &delta.altera {
        if !existe(&r.nome) {
            out.push(p(&r.nome, "não existe na especificação; use ACRESCENTA"));
        }
        conferir_requisito(cap, r, &mut out);
    }
    for nome in &delta.remove {
        if !existe(nome) {
            out.push(p(nome, "não existe na especificação para remover"));
        }
    }
    out
}

/// Aplica um delta já validado: remove, troca e acrescenta (no fim), mantendo a ordem do resto.
pub fn aplicar(atual: &Especificacao, delta: &Delta) -> Especificacao {
    let mesmo = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    let mut reqs: Vec<Requisito> = atual
        .requisitos
        .iter()
        .filter(|r| !delta.remove.iter().any(|n| mesmo(n, &r.nome)))
        .map(|r| {
            delta
                .altera
                .iter()
                .find(|a| mesmo(&a.nome, &r.nome))
                .cloned()
                .unwrap_or_else(|| r.clone())
        })
        .collect();
    reqs.extend(delta.acrescenta.iter().cloned());
    Especificacao {
        titulo: atual.titulo.clone(),
        requisitos: reqs,
    }
}

/// Escreve a especificação em Markdown, no formato que [`ler_especificacao`] lê.
pub fn escrever(e: &Especificacao) -> String {
    let mut s = String::new();
    if !e.titulo.is_empty() {
        s.push_str(&format!("# {}\n\n", e.titulo));
    }
    for r in &e.requisitos {
        s.push_str(&format!("### Requisito: {}\n\n", r.nome));
        if !r.texto.is_empty() {
            s.push_str(&r.texto);
            s.push_str("\n\n");
        }
        for c in &r.cenarios {
            s.push_str(&format!("#### Cenário: {}\n\n", c.nome));
            for q in &c.quando {
                s.push_str(&format!("- QUANDO {q}\n"));
            }
            for t in &c.entao {
                s.push_str(&format!("- ENTÃO {t}\n"));
            }
            if let Some(t) = &c.teste {
                s.push_str(&format!("- TESTE: {t}\n"));
            }
            s.push('\n');
        }
    }
    s
}

/// Impressão digital de uma mudança: sha256 dos arquivos (caminho relativo + conteúdo), em ordem.
/// Qualquer vírgula mudada depois da aprovação muda a impressão; só a troca de fim de linha
/// (CRLF ↔ LF, que o git faz sozinho no Windows) é ignorada.
pub fn impressao(arquivos: &BTreeMap<String, String>) -> String {
    let mut h = Sha256::new();
    for (caminho, texto) in arquivos {
        h.update(caminho.replace('\\', "/").as_bytes());
        h.update([0]);
        h.update(texto.replace("\r\n", "\n").as_bytes());
        h.update([0]);
    }
    hex::encode(h.finalize())
}

/// O registro da aprovação, gravado em `mudancas/<nome>/aprovacao.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aprovacao {
    pub impressao: String,
    pub por: String,
    pub em: String,
}

/// O estado de uma mudança, do jeito que `zylos spec estado` mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Estado {
    /// Ainda não validada ou com problemas.
    Proposta { problemas: Vec<Problema> },
    /// Válida, esperando uma pessoa aprovar.
    Valida,
    /// Aprovada e o texto é o mesmo da aprovação: pode escrever o código.
    Aprovada,
    /// Aprovada, mas o texto mudou depois: precisa aprovar de novo.
    MudouDepoisDeAprovada,
}

/// O estado de uma mudança: problemas da validação, aprovação e impressão atual.
pub fn estado(problemas: Vec<Problema>, aprovacao: Option<&Aprovacao>, atual: &str) -> Estado {
    if !problemas.is_empty() {
        return Estado::Proposta { problemas };
    }
    match aprovacao {
        None => Estado::Valida,
        Some(a) if a.impressao == atual => Estado::Aprovada,
        Some(_) => Estado::MudouDepoisDeAprovada,
    }
}

/// Os testes que passaram numa saída de `cargo test` (linhas `test caminho::nome ... ok`).
pub fn testes_que_passaram(saida: &str) -> BTreeSet<String> {
    saida
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            let resto = l.strip_prefix("test ")?;
            let (nome, fim) = resto.rsplit_once(" ... ")?;
            (fim.trim() == "ok").then(|| nome.trim().to_string())
        })
        .collect()
}

/// O resultado de conferir uma mudança depois do código.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Conferencia {
    /// Cenários com teste que passou: (capacidade, requisito, cenário, teste).
    pub provados: Vec<(String, String, String, String)>,
    /// Cenários sem `TESTE:`.
    pub sem_teste: Vec<(String, String, String)>,
    /// Cenários cujo teste não aparece como `ok` na saída.
    pub teste_falhou_ou_sumiu: Vec<(String, String, String, String)>,
}

impl Conferencia {
    pub fn tudo_certo(&self) -> bool {
        self.sem_teste.is_empty() && self.teste_falhou_ou_sumiu.is_empty()
    }
}

/// O `teste` de um cenário passou: o nome em `TESTE:` casa com o nome completo
/// (`modulo::teste`) ou com o fim dele (`::teste`), porque a saída do `cargo test` mostra o
/// caminho dentro do binário de teste.
pub fn teste_passou(teste: &str, passaram: &BTreeSet<String>) -> bool {
    let sufixo = format!("::{teste}");
    passaram.iter().any(|p| p == teste || p.ends_with(&sufixo))
}

/// Confere que cada cenário acrescentado ou alterado tem um teste que passou.
pub fn conferir(deltas: &[(String, Delta)], passaram: &BTreeSet<String>) -> Conferencia {
    let mut c = Conferencia::default();
    for (cap, d) in deltas {
        for r in d.acrescenta.iter().chain(&d.altera) {
            for cen in &r.cenarios {
                let chave = (cap.clone(), r.nome.clone(), cen.nome.clone());
                match &cen.teste {
                    None => c.sem_teste.push(chave),
                    Some(t) => {
                        let ok = teste_passou(t, passaram);
                        let item = (chave.0, chave.1, chave.2, t.clone());
                        if ok {
                            c.provados.push(item);
                        } else {
                            c.teste_falhou_ou_sumiu.push(item);
                        }
                    }
                }
            }
        }
    }
    c
}

/// Texto curto para o modelo no modo plano (37.4) quando o projeto usa especificações: o
/// plano vira uma mudança revisável, não código.
pub const AVISO_MODO_PLANO: &str = "Este projeto usa especificações (pasta especificacoes/). \
Antes de código, escreva a mudança em mudancas/<nome>/: proposta.md (por que e o que muda) e o \
delta em mudancas/<nome>/especificacoes/<capacidade>/spec.md com ## ACRESCENTA, ## ALTERA ou \
## REMOVE Requisitos; cada requisito com #### Cenário: e linhas - QUANDO / - ENTÃO. Rode \
`zylos spec validar <nome>` e espere a pessoa aprovar (`zylos spec aprovar <nome>`).";

#[cfg(test)]
mod testes {
    use super::*;

    const SPEC: &str = "# Login\n\n### Requisito: Senha errada\nO sistema DEVE recusar.\n\n\
#### Cenário: três erros\n- QUANDO a pessoa erra 3 vezes\n- ENTÃO a conta trava 5 min\n\n\
### Requisito: Sair\nO sistema DEVE encerrar a sessão.\n\n#### Cenário: botão\n- QUANDO clica em sair\n- ENTÃO volta ao início\n";

    #[test]
    fn le_e_reescreve_sem_perder_nada() {
        let e = ler_especificacao(SPEC);
        assert_eq!(e.titulo, "Login");
        assert_eq!(e.requisitos.len(), 2);
        assert_eq!(
            e.requisitos[0].cenarios[0].quando,
            vec!["a pessoa erra 3 vezes"]
        );
        assert_eq!(ler_especificacao(&escrever(&e)), e);
    }

    #[test]
    fn delta_valido_e_aplicado() {
        let atual = ler_especificacao(SPEC);
        let delta = ler_delta(
            "## ACRESCENTA Requisitos\n### Requisito: Dois fatores\nO sistema DEVE pedir código.\n\
#### Cenário: código certo\n- QUANDO digita o código\n- ENTÃO entra\n- TESTE: login::dois_fatores_ok\n\n\
## ALTERA Requisitos\n### Requisito: Senha errada\nO sistema DEVE recusar e avisar.\n\
#### Cenário: três erros\n- QUANDO a pessoa erra 3 vezes\n- E está no celular\n- ENTÃO a conta trava 10 min\n\n\
## REMOVE Requisitos\n### Requisito: Sair\n",
        );
        assert!(validar("login", Some(&atual), &delta).is_empty());
        assert_eq!(delta.altera[0].cenarios[0].quando.len(), 2);
        let nova = aplicar(&atual, &delta);
        let nomes: Vec<_> = nova.requisitos.iter().map(|r| r.nome.as_str()).collect();
        assert_eq!(nomes, vec!["Senha errada", "Dois fatores"]);
        assert_eq!(
            nova.requisitos[0].cenarios[0].entao,
            vec!["a conta trava 10 min"]
        );
    }

    #[test]
    fn delta_errado_aponta_cada_problema() {
        let atual = ler_especificacao(SPEC);
        let delta = ler_delta(
            "## ACRESCENTA Requisitos\n### Requisito: Sair\nDEVE.\n#### Cenário: x\n- QUANDO a\n\n\
## ALTERA Requisitos\n### Requisito: Inexistente\nDEVE.\n\n## REMOVE Requisitos\n### Requisito: Outro\n",
        );
        let motivos: Vec<String> = validar("login", Some(&atual), &delta)
            .into_iter()
            .map(|p| format!("{}: {}", p.requisito, p.motivo))
            .collect();
        assert!(
            motivos.iter().any(|m| m.starts_with("Sair: já existe")),
            "{motivos:?}"
        );
        assert!(
            motivos.iter().any(|m| m.contains("QUANDO e um ENTÃO")),
            "{motivos:?}"
        );
        assert!(
            motivos
                .iter()
                .any(|m| m.starts_with("Inexistente: não existe")),
            "{motivos:?}"
        );
        assert!(motivos
            .iter()
            .any(|m| m.starts_with("Inexistente: requisito sem cenário")));
        assert!(
            motivos.iter().any(|m| m.starts_with("Outro: não existe")),
            "{motivos:?}"
        );
        assert!(!validar("x", None, &Delta::default()).is_empty());
        let vazio = ler_delta(
            "## ACRESCENTA Requisitos\n### Requisito: \nO sistema DEVE \n#### Cenário: \n- QUANDO \n- ENTÃO \n",
        );
        assert_eq!(
            validar("x", None, &vazio).len(),
            3,
            "sem nome, cenário sem nome e sem quando/então"
        );
    }

    #[test]
    fn aprovacao_vale_so_para_o_texto_aprovado() {
        let mut arqs = BTreeMap::from([("proposta.md".to_string(), "a\r\nb".to_string())]);
        let imp = impressao(&arqs);
        arqs.insert("proposta.md".into(), "a\nb".into());
        assert_eq!(impressao(&arqs), imp, "CRLF e LF dão a mesma impressão");
        let ap = Aprovacao {
            impressao: imp.clone(),
            por: "pessoa".into(),
            em: "agora".into(),
        };
        assert_eq!(estado(vec![], Some(&ap), &imp), Estado::Aprovada);
        arqs.insert("proposta.md".into(), "a\nc".into());
        assert_eq!(
            estado(vec![], Some(&ap), &impressao(&arqs)),
            Estado::MudouDepoisDeAprovada
        );
        assert_eq!(estado(vec![], None, &imp), Estado::Valida);
    }

    #[test]
    fn conferencia_exige_teste_que_passou() {
        let delta = ler_delta(
            "## ACRESCENTA Requisitos\n### Requisito: A\nDEVE.\n\
#### Cenário: um\n- QUANDO x\n- ENTÃO y\n- TESTE: `mod_a::um`\n\
#### Cenário: dois\n- QUANDO x\n- ENTÃO y\n- TESTE: dois\n\
#### Cenário: tres\n- QUANDO x\n- ENTÃO y\n",
        );
        let saida = "running 3 tests\ntest mod_a::um ... ok\ntest mod_b::dois ... FAILED\ntest outro ... ok\n";
        let passaram = testes_que_passaram(saida);
        assert_eq!(passaram.len(), 2);
        let c = conferir(&[("cap".into(), delta)], &passaram);
        assert_eq!(c.provados.len(), 1);
        assert_eq!(c.teste_falhou_ou_sumiu.len(), 1);
        assert_eq!(c.sem_teste.len(), 1);
        assert!(!c.tudo_certo());
    }
}
