//! F56.11: aprender com as sessões de outros agentes de código desta máquina (Claude Code e
//! Codex) sem que nada saia dela e sem gravar nada sem a pessoa aprovar item a item.
//!
//! - **Só local.** Lê os arquivos JSONL das sessões (`~/.claude/projects/**.jsonl` e
//!   `~/.codex/sessions/**.jsonl`); nenhum modelo é chamado e nada vai para a rede. O que
//!   vira proposta sai de regras fixas (as mesmas marcas de correção e preferência do revisor,
//!   33.2) e da contagem de sequências de ferramentas (minerador, F25.1e).
//! - **Chaves mascaradas antes de tudo.** Cada fala passa por
//!   [`zylos_egress::varredura::mascarar`] (formatos de chave de API, senhas anunciadas e os
//!   valores conhecidos das variáveis de ambiente com cara de segredo, só por hash) antes de
//!   ser olhada; e o que ainda parecer segredo é descartado por [`memoria::aceitavel`].
//! - **Origem e recibo.** Cada proposta leva o programa, a sessão e a posição da fala da
//!   pessoa que a justifica, com o recibo da F56.2 ([`ReciboDeTrecho`]) conferido pelo
//!   [`WriteGate`]: fala do assistente ou resultado de ferramenta não serve de prova.
//! - **Aprovação item a item.** Cada memória e cada skill vira uma proposta separada de nível
//!   2 ([`Acao::MemoriaExterna`], [`Acao::SkillExterna`]), que só é escrita com
//!   `zylos evolucao aprovar <id>` (ou pelo cockpit).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use zylos_agente::minerador::{self, Trilha};
use zylos_egress::varredura::{self, Segredos};
use zylos_memory_system::write_gate::{FalaConferivel, GateResult, ReciboDeTrecho, WriteGate};

use crate::autonomia::Acao;
use crate::conhecimento::{Conteudo, Escrita, Mudanca, Origem};
use crate::erro::Resultado;
use crate::evolucao::{Desfecho, Evolucao};
use crate::memoria;
use crate::revisor::{Fala, MARCAS_CORRECAO, MARCAS_PREFERENCIA};

/// De qual programa veio a sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Programa {
    ClaudeCode,
    Codex,
}

impl Programa {
    pub fn nome(self) -> &'static str {
        match self {
            Programa::ClaudeCode => "claude_code",
            Programa::Codex => "codex",
        }
    }
}

/// Uma sessão lida e já mascarada.
#[derive(Debug, Clone)]
pub struct Sessao {
    pub programa: Programa,
    /// Id estável da sessão (o nome do arquivo, sem a pasta).
    pub id: String,
    pub falas: Vec<Fala>,
    /// Nomes das ferramentas chamadas, em ordem.
    pub ferramentas: Vec<String>,
    /// Quantos trechos com segredo foram trocados.
    pub mascarados: usize,
}

/// Texto que o próprio programa injeta como se fosse da pessoa (instruções, contexto,
/// comandos locais): não é fala da pessoa.
fn injetado(t: &str) -> bool {
    let t = t.trim_start();
    t.starts_with('<') || t.starts_with("Caveat:") || t.starts_with("# AGENTS.md")
}

fn textos(conteudo: &Value, tipos: &[&str]) -> String {
    match conteudo {
        Value::String(s) => s.clone(),
        Value::Array(itens) => itens
            .iter()
            .filter(|i| i["type"].as_str().is_some_and(|t| tipos.contains(&t)))
            .filter_map(|i| i["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Lê uma linha do Claude Code: `{"type":"user"|"assistant","message":{"content":...}}`.
fn linha_claude(v: &Value, falas: &mut Vec<Fala>, ferramentas: &mut Vec<String>) {
    if v["isMeta"].as_bool() == Some(true) || v["isSidechain"].as_bool() == Some(true) {
        return;
    }
    let tipo = v["type"].as_str().unwrap_or_default();
    let conteudo = &v["message"]["content"];
    if let Value::Array(itens) = conteudo {
        for i in itens {
            if i["type"] == "tool_use" {
                if let Some(n) = i["name"].as_str() {
                    ferramentas.push(n.to_string());
                }
            }
        }
    }
    let texto = textos(conteudo, &["text"]);
    let papel = match tipo {
        "user" if texto.trim().is_empty() => return, // só resultado de ferramenta
        "user" if injetado(&texto) => "ferramenta",
        "user" => "usuario",
        "assistant" => "assistente",
        _ => return,
    };
    if !texto.trim().is_empty() {
        falas.push(Fala {
            papel: papel.into(),
            texto,
        });
    }
}

/// Lê uma linha do Codex: `{"type":"response_item","payload":{...}}` ou o item direto.
fn linha_codex(v: &Value, falas: &mut Vec<Fala>, ferramentas: &mut Vec<String>) {
    let item = if v["type"] == "response_item" {
        &v["payload"]
    } else {
        v
    };
    match item["type"].as_str() {
        Some("function_call" | "custom_tool_call" | "local_shell_call") => {
            let nome = item["name"].as_str().unwrap_or("shell");
            ferramentas.push(nome.to_string());
        }
        Some("message") => {
            let texto = textos(&item["content"], &["input_text", "output_text", "text"]);
            let papel = match item["role"].as_str() {
                Some("user") if injetado(&texto) => "ferramenta",
                Some("user") => "usuario",
                Some("assistant") => "assistente",
                _ => return,
            };
            if !texto.trim().is_empty() {
                falas.push(Fala {
                    papel: papel.into(),
                    texto,
                });
            }
        }
        _ => {}
    }
}

/// Lê uma sessão (JSONL) e mascara cada fala. Linha que não é JSON é ignorada.
pub fn ler_sessao(programa: Programa, id: &str, jsonl: &str, segredos: &Segredos) -> Sessao {
    let mut falas = Vec::new();
    let mut ferramentas = Vec::new();
    for linha in jsonl.lines() {
        let Ok(v) = serde_json::from_str::<Value>(linha) else {
            continue;
        };
        match programa {
            Programa::ClaudeCode => linha_claude(&v, &mut falas, &mut ferramentas),
            Programa::Codex => linha_codex(&v, &mut falas, &mut ferramentas),
        }
    }
    let mut mascarados = 0;
    for f in &mut falas {
        let (t, tipos) = varredura::mascarar(&f.texto, segredos);
        if !tipos.is_empty() {
            mascarados += 1;
            f.texto = t;
        }
    }
    Sessao {
        programa,
        id: id.to_string(),
        falas,
        ferramentas,
        mascarados,
    }
}

/// Os valores das variáveis de ambiente com nome de segredo (`*KEY*`, `*TOKEN*`, `*SECRET*`,
/// `*PASSWORD*`, `*SENHA*`), guardados só por hash, para mascarar mesmo chave de formato
/// desconhecido que tenha ido parar numa sessão.
pub fn segredos_do_ambiente(vars: impl IntoIterator<Item = (String, String)>) -> Segredos {
    let mut s = Segredos::novo();
    for (k, v) in vars {
        let k = k.to_uppercase();
        if ["KEY", "TOKEN", "SECRET", "PASSWORD", "SENHA"]
            .iter()
            .any(|m| k.contains(m))
        {
            s.acrescentar_nomeado(&k, &v);
        }
    }
    s
}

/// Os arquivos `.jsonl` sob `pasta`, os mais novos primeiro, até `max`.
pub fn arquivos(pasta: &Path, max: usize) -> Vec<PathBuf> {
    fn andar(p: &Path, out: &mut Vec<(std::time::SystemTime, PathBuf)>, fundo: usize) {
        let Ok(it) = std::fs::read_dir(p) else { return };
        for e in it.flatten() {
            let c = e.path();
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() && fundo < 6 {
                andar(&c, out, fundo + 1);
            } else if meta.is_file() && c.extension().is_some_and(|x| x == "jsonl") {
                out.push((meta.modified().unwrap_or(std::time::UNIX_EPOCH), c));
            }
        }
    }
    let mut v = Vec::new();
    andar(pasta, &mut v, 0);
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().take(max).map(|(_, p)| p).collect()
}

/// Uma proposta achada numa sessão, antes de virar proposta da evolução.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    /// `memoria` ou `skill`.
    pub tipo: String,
    /// `preferencia` ou `correcao` (memória); nome da skill (skill).
    pub rotulo: String,
    pub texto: String,
    pub programa: String,
    pub sessao: String,
    /// Posição da fala da pessoa que justifica (o recibo aponta para ela).
    pub fala: usize,
    pub recibo: String,
}

fn recibo_conferido(s: &Sessao, i: usize) -> Option<String> {
    let id = format!("{}:{}", s.programa.nome(), s.id);
    let recibo = ReciboDeTrecho::novo(&id, i, &s.falas.get(i)?.texto);
    let falas: Vec<FalaConferivel<'_>> = s
        .falas
        .iter()
        .map(|f| FalaConferivel {
            da_pessoa: f.papel == "usuario",
            texto: &f.texto,
        })
        .collect();
    match WriteGate::new().conferir_recibo(Some(&recibo), &id, &falas) {
        GateResult::Pass => Some(recibo.em_texto()),
        GateResult::Block(_) | GateResult::Warn(_) => None,
    }
}

/// A frase da fala que tem a marca (a memória é a frase, não a fala inteira).
fn frase_com(texto: &str, marcas: &[&str]) -> Option<String> {
    texto
        .split(['\n', '.', '!', '?'])
        .map(str::trim)
        .find(|f| {
            let b = f.to_lowercase();
            marcas.iter().any(|m| b.contains(m.trim_end()))
        })
        .map(str::to_string)
}

/// As memórias de uma sessão: frases da pessoa com marca de preferência, ou de correção depois
/// da primeira resposta do assistente. Cada uma com recibo conferido; o que parece segredo sai.
pub fn memorias(s: &Sessao) -> Vec<Achado> {
    let mut out = Vec::new();
    let mut viu_resposta = false;
    let mut vistas = BTreeSet::new();
    for (i, f) in s.falas.iter().enumerate() {
        if f.papel == "assistente" {
            viu_resposta = true;
            continue;
        }
        if f.papel != "usuario" {
            continue;
        }
        let (rotulo, frase) = if let Some(fr) = frase_com(&f.texto, MARCAS_PREFERENCIA) {
            ("preferencia", fr)
        } else if viu_resposta {
            match frase_com(&f.texto, MARCAS_CORRECAO) {
                Some(fr) => ("correcao", fr),
                None => continue,
            }
        } else {
            continue;
        };
        if !memoria::aceitavel(&frase) || frase.contains("[segredo removido]") {
            continue;
        }
        if !vistas.insert(frase.to_lowercase()) {
            continue;
        }
        let Some(recibo) = recibo_conferido(s, i) else {
            continue;
        };
        out.push(Achado {
            tipo: "memoria".into(),
            rotulo: rotulo.into(),
            texto: frase,
            programa: s.programa.nome().into(),
            sessao: s.id.clone(),
            fala: i,
            recibo,
        });
    }
    out
}

/// Skills: sequências de ferramentas repetidas em `minimo` sessões ou mais. O recibo aponta
/// para o primeiro pedido da pessoa numa sessão que tem a sequência.
pub fn skills(sessoes: &[Sessao], minimo: usize, limite: usize) -> Vec<Achado> {
    let trilhas: Vec<Trilha> = sessoes
        .iter()
        .enumerate()
        .map(|(i, s)| Trilha {
            execucao_id: i.to_string(),
            bot: s.programa.nome().into(),
            tarefa: String::new(),
            ferramentas: s.ferramentas.clone(),
            concluida: true,
        })
        .collect();
    let mut out = Vec::new();
    for sug in minerador::minerar(&trilhas, minimo, limite) {
        let achou = sessoes.iter().find_map(|s| {
            let tem = s
                .ferramentas
                .windows(sug.passos.len())
                .any(|w| w == sug.passos.as_slice());
            let i = s.falas.iter().position(|f| f.papel == "usuario")?;
            tem.then(|| recibo_conferido(s, i).map(|r| (s, i, r)))?
        });
        let Some((s, i, recibo)) = achou else {
            continue;
        };
        out.push(Achado {
            tipo: "skill".into(),
            rotulo: sug.nome.clone(),
            texto: format!(
                "Sequência vista em {} sessões: {}",
                sug.apoio,
                sug.passos.join(" → ")
            ),
            programa: s.programa.nome().into(),
            sessao: s.id.clone(),
            fala: i,
            recibo,
        });
    }
    out
}

/// O texto do `SKILL.md` de uma skill achada (para a pessoa revisar antes de aprovar).
fn skill_md(a: &Achado) -> String {
    format!(
        "---\nname: {}\ndescription: {}\norigem: {} sessão {} (recibo {})\n---\n\n\
Rascunho tirado das sessões de outro agente desta máquina. Revise os passos antes de usar.\n\n{}\n",
        a.rotulo, a.texto, a.programa, a.sessao, a.recibo, a.texto
    )
}

/// O texto de uma linha da memória: sem o "- [rótulo] " do começo nem o " (data) ‹recibo›"
/// do fim, quando a linha tem esse formato.
fn texto_da_linha(l: &str) -> &str {
    let l = l.trim().trim_start_matches("- ");
    let l = match (l.starts_with('['), l.find("] ")) {
        (true, Some(i)) => &l[i + 2..],
        _ => l,
    };
    match l.rfind(" (") {
        Some(i) if l[i..].contains('‹') || l.ends_with(')') => &l[..i],
        _ => l,
    }
}

/// Vira proposta pendente (nível 2) na evolução, uma por achado diferente (repetida ou já
/// guardada sai). Nada é escrito até aprovar.
pub async fn propor(ev: &Evolucao, tenant: &str, achados: &[Achado]) -> Resultado<Vec<Desfecho>> {
    let hoje = chrono::Utc::now().format("%Y-%m-%d");
    let normal = |t: &str| -> String {
        t.to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect()
    };
    // A mesma memória em várias sessões (ou já guardada) vira uma proposta só (ou nenhuma).
    let atual = ev
        .conhecimento()
        .ler(&memoria::caminho(tenant))?
        .unwrap_or_default();
    // Já guardada = uma linha da memória com o mesmo texto (não um pedaço de outra linha).
    let guardadas: BTreeSet<String> = atual.lines().map(|l| normal(texto_da_linha(l))).collect();
    let mut vistas = BTreeSet::new();
    let mut out = Vec::with_capacity(achados.len());
    for a in achados {
        let chave = format!("{}:{}", a.tipo, normal(&a.texto));
        if !vistas.insert(chave) || (a.tipo == "memoria" && guardadas.contains(&normal(&a.texto))) {
            continue;
        }
        let componente = format!("sessoes-externas:{}", a.programa);
        let (acao, escrita, motivo) = if a.tipo == "memoria" {
            let linha = format!(
                "- [{}] {} ({hoje}) ‹recibo {}›\n",
                a.rotulo, a.texto, a.recibo
            );
            (
                Acao::MemoriaExterna,
                Escrita {
                    caminho: memoria::caminho(tenant),
                    conteudo: Conteudo::Acrescentar { texto: linha },
                },
                format!("Memória vinda do {}: {}", a.programa, a.texto),
            )
        } else {
            (
                Acao::SkillExterna,
                Escrita::texto(format!("skills/{}/SKILL.md", a.rotulo), skill_md(a)),
                format!("Skill vinda do {}: {}", a.programa, a.rotulo),
            )
        };
        let m = Mudanca {
            origem: Origem::automatica(componente),
            motivo,
            acao: None,
            escritas: vec![escrita],
        };
        out.push(ev.propor(acao, m).await?);
    }
    Ok(out)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn claude(linhas: &[(&str, &str)]) -> String {
        linhas
            .iter()
            .map(|(t, txt)| {
                serde_json::json!({"type": t, "message": {"role": t, "content": txt}}).to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn claude_code_mascara_e_acha_preferencia_com_recibo() {
        let chave = format!(
            "sk-ant-{}-ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789abcd",
            "api03"
        );
        let chave = chave.as_str();
        let j = claude(&[
            ("user", "<command-name>/clear</command-name>"),
            ("user", &format!("Arrume o build. Minha chave é {chave}")),
            ("assistant", "Pronto, arrumei."),
            (
                "user",
                "Prefiro commits em português, sempre com mensagem curta. Valeu",
            ),
        ]);
        let s = ler_sessao(Programa::ClaudeCode, "s1", &j, &Segredos::novo());
        assert_eq!(
            s.falas[0].papel, "ferramenta",
            "comando injetado não é fala da pessoa"
        );
        assert!(!s.falas.iter().any(|f| f.texto.contains(chave)));
        assert_eq!(s.mascarados, 1);
        let m = memorias(&s);
        assert_eq!(m.len(), 1, "{m:?}");
        assert_eq!(m[0].rotulo, "preferencia");
        assert_eq!(m[0].fala, 3);
        assert!(m[0].recibo.starts_with("claude_code:s1#3:"));
    }

    #[test]
    fn codex_le_mensagens_e_ferramentas() {
        let j = [
            serde_json::json!({"type":"session_meta","payload":{"id":"x"}}),
            serde_json::json!({"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>cwd</environment_context>"}]}}),
            serde_json::json!({"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"rode os testes"}]}}),
            serde_json::json!({"type":"response_item","payload":{"type":"function_call","name":"shell","arguments":"{}"}}),
            serde_json::json!({"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"feito"}]}}),
            serde_json::json!({"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"Não é isso, use cargo nextest no lugar de cargo test"}]}}),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let s = ler_sessao(Programa::Codex, "r1", &j, &Segredos::novo());
        assert_eq!(s.ferramentas, vec!["shell"]);
        let papeis: Vec<_> = s.falas.iter().map(|f| f.papel.as_str()).collect();
        assert_eq!(
            papeis,
            vec!["ferramenta", "usuario", "assistente", "usuario"]
        );
        let m = memorias(&s);
        assert_eq!(m.len(), 1, "{m:?}");
        assert_eq!(m[0].rotulo, "correcao");
    }

    #[test]
    fn fala_do_assistente_ou_segredo_nunca_vira_memoria() {
        let j = claude(&[
            ("user", "oi"),
            ("assistant", "Lembre que sempre uso tabs."),
            ("user", "Lembre que a senha do banco é Casa@2024!"),
            (
                "user",
                &format!(
                    "Sempre use o token gh{}_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij",
                    "p"
                ),
            ),
        ]);
        let s = ler_sessao(Programa::ClaudeCode, "s2", &j, &Segredos::novo());
        assert!(memorias(&s).is_empty(), "{:?}", memorias(&s));
    }

    #[test]
    fn valor_de_variavel_de_ambiente_e_mascarado() {
        let seg = segredos_do_ambiente([
            (
                "GHOSTCLI_API_KEY".to_string(),
                "valor-que-nao-tem-formato-1234".to_string(),
            ),
            ("PATH".to_string(), "/usr/bin".to_string()),
        ]);
        let j = claude(&[(
            "user",
            "use valor-que-nao-tem-formato-1234 aqui, em /usr/bin",
        )]);
        let s = ler_sessao(Programa::ClaudeCode, "s3", &j, &seg);
        assert!(!s.falas[0].texto.contains("valor-que-nao"));
        assert!(s.falas[0].texto.contains("/usr/bin"));
    }

    #[test]
    fn linha_da_memoria_vira_so_o_texto() {
        assert_eq!(
            texto_da_linha("- [preferencia] Use tabs, não espaços (2026-12-13) ‹recibo x:1#2:ab›"),
            "Use tabs, não espaços"
        );
        assert_eq!(
            texto_da_linha("- Prefiro respostas curtas"),
            "Prefiro respostas curtas"
        );
        // Parênteses no meio do texto ficam.
        assert_eq!(
            texto_da_linha("Use o cargo (não o make) aqui"),
            "Use o cargo (não o make) aqui"
        );
    }
}
