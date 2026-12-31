//! Modos de permissão e regras de aprovação com argumentos (37.4).
//!
//! - [`ModoPermissao`]: o modo em que uma execução roda (`manual`, `aceitar_edicoes`,
//!   `plano`, `automatico`, `sem_perguntar`). O que cada um faz com uma chamada fica em
//!   `zylos_agente::modos`.
//! - [`casa_regra`]: uma regra de `[aprovacao]` pode ter argumentos entre parênteses,
//!   `arquivos.escrever(caminho: docs/**)`, com glob no valor.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bots::casa_padrao;

/// O modo de permissão de uma execução.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoPermissao {
    /// Pergunta antes de qualquer mudança, até gravar arquivo no espaço de trabalho.
    Manual,
    /// O comportamento de sempre: grava no espaço de trabalho sem perguntar.
    #[default]
    AceitarEdicoes,
    /// Só lê e pesquisa; mostra o plano e espera a aprovação antes de mudar algo.
    Plano,
    /// Como `aceitar_edicoes`, com o revisor automático (F32.2) decidindo o que der.
    Automatico,
    /// Testes automáticos: nunca espera ninguém; o que pediria aprovação é negado.
    SemPerguntar,
    /// Sem supervisão: só os passos graves que não foram liberados pedem o sim.
    SemSupervisao,
}

impl ModoPermissao {
    pub const TODOS: [ModoPermissao; 6] = [
        ModoPermissao::Manual,
        ModoPermissao::AceitarEdicoes,
        ModoPermissao::Plano,
        ModoPermissao::Automatico,
        ModoPermissao::SemPerguntar,
        ModoPermissao::SemSupervisao,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ModoPermissao::Manual => "manual",
            ModoPermissao::AceitarEdicoes => "aceitar_edicoes",
            ModoPermissao::Plano => "plano",
            ModoPermissao::Automatico => "automatico",
            ModoPermissao::SemPerguntar => "sem_perguntar",
            ModoPermissao::SemSupervisao => "sem_supervisao",
        }
    }

    /// Lê o nome do modo. Aceita maiúsculas, `-` no lugar de `_`, espaços em volta e os
    /// nomes em inglês do Claude Code (`default`, `acceptEdits`, `plan`, `auto`, `dontAsk`).
    pub fn parse(s: &str) -> Option<Self> {
        let n = s.trim().to_lowercase().replace('-', "_");
        Some(match n.as_str() {
            "manual" | "default" => ModoPermissao::Manual,
            "aceitar_edicoes" | "aceitar_edições" | "acceptedits" | "accept_edits" => {
                ModoPermissao::AceitarEdicoes
            }
            "plano" | "plan" => ModoPermissao::Plano,
            "automatico" | "automático" | "auto" => ModoPermissao::Automatico,
            "sem_perguntar" | "dontask" | "dont_ask" => ModoPermissao::SemPerguntar,
            "sem_supervisao" | "sem_supervisão" | "bypasspermissions" | "bypass_permissions" => {
                ModoPermissao::SemSupervisao
            }
            _ => return None,
        })
    }

    /// Nome curto para a tela (o seletor do cockpit usa este, vindo de `GET /api/v1/contrato`).
    pub fn rotulo(self) -> &'static str {
        match self {
            ModoPermissao::Manual => "Perguntar antes de mudar",
            ModoPermissao::AceitarEdicoes => "Aceitar edições",
            ModoPermissao::Plano => "Só planejar",
            ModoPermissao::Automatico => "Automático",
            ModoPermissao::SemPerguntar => "Sem perguntar",
            ModoPermissao::SemSupervisao => "Sem supervisão",
        }
    }

    /// Uma frase, para quem não programa, sobre o que o modo faz.
    pub fn descricao(self) -> &'static str {
        match self {
            ModoPermissao::Manual => {
                "Pergunta antes de qualquer mudança, até antes de gravar um arquivo."
            }
            ModoPermissao::AceitarEdicoes => {
                "Grava arquivos na pasta de trabalho sem perguntar; pergunta antes do que sai da máquina ou não tem volta."
            }
            ModoPermissao::Plano => {
                "Pesquisa e mostra o plano antes de mexer em qualquer coisa; só executa depois que você aprovar."
            }
            ModoPermissao::Automatico => {
                "Como aceitar edições, e um revisor automático decide sozinho os pedidos de risco baixo."
            }
            ModoPermissao::SemPerguntar => {
                "Para testes automáticos: nunca para esperando alguém; o que precisaria de aprovação é negado."
            }
            ModoPermissao::SemSupervisao => {
                "Trabalha sem perguntar; só os passos graves que você não liberou ainda pedem o seu sim."
            }
        }
    }

    /// O revisor automático (F32.2) age neste modo? No manual a pessoa decide tudo; no plano
    /// e no sem perguntar não há o que revisar.
    pub fn usa_revisor(self) -> bool {
        matches!(
            self,
            ModoPermissao::AceitarEdicoes | ModoPermissao::Automatico
        )
    }

    /// Quanto o modo segura sem uma pessoa: quanto maior, menos coisa roda sozinha. Plano
    /// (só leitura) > manual (leitura e regras `nunca`) > sem perguntar (também grava na pasta
    /// de trabalho, mas nega o resto) > aceitar edições e automático (também o que o revisor
    /// libera) > sem supervisão (só os passos graves não liberados pedem o sim).
    pub fn restricao(self) -> u8 {
        match self {
            ModoPermissao::Plano => 4,
            ModoPermissao::Manual => 3,
            ModoPermissao::SemPerguntar => 2,
            ModoPermissao::AceitarEdicoes | ModoPermissao::Automatico => 1,
            ModoPermissao::SemSupervisao => 0,
        }
    }

    /// Trocar de `de` para este modo deixa mais coisa rodar sem a pessoa?
    pub fn afrouxa(self, de: ModoPermissao) -> bool {
        self.restricao() < de.restricao()
    }

    /// O mais restrito dos dois (o subagente nunca fica mais solto que o pai nem que o bot dele).
    pub fn mais_restrito(self, outro: ModoPermissao) -> ModoPermissao {
        if outro.restricao() > self.restricao() {
            outro
        } else {
            self
        }
    }

    /// Para `skip_serializing_if`.
    pub fn e_padrao(&self) -> bool {
        *self == ModoPermissao::AceitarEdicoes
    }
}

impl fmt::Display for ModoPermissao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ModoPermissao {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| {
            let nomes: Vec<&str> = Self::TODOS.iter().map(|m| m.as_str()).collect();
            format!(
                "modo de permissão desconhecido: {s:?} (use {})",
                nomes.join(", ")
            )
        })
    }
}

/// Pares `campo: glob` de uma regra.
type Pares<'a> = Vec<(&'a str, &'a str)>;

/// Partes de uma regra: o padrão do nome e os pares `campo: glob` (vazio sem parênteses).
fn partes(regra: &str) -> Result<(&str, Pares<'_>), String> {
    let r = regra.trim();
    let Some(abre) = r.find('(') else {
        if r.contains(')') {
            return Err("`)` sem `(`".into());
        }
        if r.is_empty() {
            return Err("regra vazia".into());
        }
        return Ok((r, Vec::new()));
    };
    let nome = r[..abre].trim();
    if nome.is_empty() {
        return Err("falta o nome da ferramenta antes de `(`".into());
    }
    let resto = &r[abre + 1..];
    // O primeiro `)`: texto depois dele (inclusive outro `)`) torna a regra inválida.
    let Some(fecha) = resto.find(')') else {
        return Err("parêntese sem fechar".into());
    };
    if !resto[fecha + 1..].trim().is_empty() {
        return Err("texto depois de `)`".into());
    }
    let dentro = &resto[..fecha];
    let mut pares = Vec::new();
    for par in dentro.split(',') {
        let Some((campo, glob)) = par.split_once(':') else {
            return Err(format!("{:?} não tem `campo: valor`", par.trim()));
        };
        let (campo, glob) = (campo.trim(), glob.trim());
        if campo.is_empty() {
            return Err("campo vazio".into());
        }
        if glob.is_empty() {
            return Err(format!("valor vazio para `{campo}`"));
        }
        pares.push((campo, glob));
    }
    Ok((nome, pares))
}

/// Erro de sintaxe de uma regra de `[aprovacao]`, com o motivo em português.
pub fn validar_regra(regra: &str) -> Result<(), String> {
    partes(regra).map(|_| ())
}

/// O valor de `campo` (com pontos para objetos aninhados).
fn campo_de<'a>(argumentos: &'a Value, campo: &str) -> Option<&'a Value> {
    let mut v = argumentos;
    for seg in campo.split('.') {
        v = v.as_object()?.get(seg)?;
    }
    Some(v)
}

/// O valor como texto, se for texto, número ou booleano.
fn escalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Caminho normalizado: `\` vira `/`, saem segmentos vazios (`//`) e `.` em qualquer
/// posição, e a `/` inicial de caminho absoluto fica. `None` se tem um segmento `..`.
/// Sem isso, `src/./secreto/x` ou `src//secreto/x` escapavam de `negar = ["...(caminho:
/// src/secreto/**)"]`.
fn normalizar(v: &str) -> Option<String> {
    let s = v.replace('\\', "/");
    let mut segs = Vec::new();
    for seg in s.split('/') {
        match seg {
            "" | "." => {}
            ".." => return None,
            outro => segs.push(outro),
        }
    }
    let junto = segs.join("/");
    Some(if s.starts_with('/') {
        format!("/{junto}")
    } else {
        junto
    })
}

/// A regra fala desta ferramenta, sem olhar os argumentos? Serve para quem não tem os
/// argumentos na mão (a lista de ferramentas de um programa do code mode): lá, uma regra
/// `sempre` ou `negar` com argumentos precisa valer para a ferramenta inteira, senão o
/// programa passaria por cima dela. Regra mal escrita não casa.
pub fn regra_cita(regra: &str, nome: &str) -> bool {
    partes(regra).is_ok_and(|(padrao, _)| casa_padrao(padrao, nome))
}

/// A regra cobre a chamada `nome` com estes `argumentos`? Sem parênteses, é o padrão de nome
/// de sempre ([`casa_padrao`]). Com parênteses, todos os pares `campo: glob` precisam casar;
/// campo ausente, valor que não é texto/número/booleano ou caminho com `..` não casa. Regra
/// mal escrita nunca casa (e o `bot.toml` com ela nem carrega).
pub fn casa_regra(regra: &str, nome: &str, argumentos: &Value) -> bool {
    let Ok((padrao, pares)) = partes(regra) else {
        return false;
    };
    // Regra que restringe casa sem diferenciar maiúsculas (falha fechada, F39.85):
    // `Arquivos.Escrever` não escapa de `negar = ["arquivos.escrever"]`.
    casa_padrao(&padrao.to_lowercase(), &nome.to_lowercase())
        && pares.iter().all(|(campo, glob)| {
            campo_de(argumentos, campo)
                .and_then(escalar)
                .and_then(|v| normalizar(&v))
                .is_some_and(|v| casa_glob(glob, &v))
        })
}

/// [`casa_regra`] para regras que seguram (`negar`, `sempre`): na dúvida, casa. Um campo que
/// existe mas não dá para conferir (lista, objeto, caminho com `..`) conta como coberto, e a
/// comparação ignora maiúsculas (no Windows e no macOS `Src/x` é o mesmo arquivo que `src/x`).
/// Campo ausente continua não casando: a chamada não fala daquilo.
pub fn casa_regra_restritiva(regra: &str, nome: &str, argumentos: &Value) -> bool {
    let Ok((padrao, pares)) = partes(regra) else {
        return false;
    };
    // Regra que restringe casa sem diferenciar maiúsculas (falha fechada, F39.85):
    // `Arquivos.Escrever` não escapa de `negar = ["arquivos.escrever"]`.
    casa_padrao(&padrao.to_lowercase(), &nome.to_lowercase())
        && pares.iter().all(|(campo, glob)| {
            let Some(v) = campo_de(argumentos, campo) else {
                return false;
            };
            match escalar(v).map(|t| normalizar(&t)) {
                Some(Some(t)) => casa_glob(&glob.to_lowercase(), &t.to_lowercase()),
                // Não é texto, ou tem `..`: não dá para provar que fica fora da regra.
                _ => true,
            }
        })
}

/// Casa um texto com um glob: `*` = qualquer sequência sem `/`; `**` = qualquer sequência,
/// inclusive `/`; `?` = um caractere que não é `/`. Programação dinâmica: tempo
/// proporcional a glob × texto, sem explosão em padrões como `**a**a**b`.
pub fn casa_glob(glob: &str, texto: &str) -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum T {
        Letra(char),
        Um,
        Estrela,
        DuasEstrelas,
    }
    let mut toks = Vec::new();
    let g: Vec<char> = glob.chars().collect();
    let mut i = 0;
    while i < g.len() {
        match g[i] {
            '*' if g.get(i + 1) == Some(&'*') => {
                while g.get(i) == Some(&'*') {
                    i += 1;
                }
                toks.push(T::DuasEstrelas);
                continue;
            }
            '*' => toks.push(T::Estrela),
            '?' => toks.push(T::Um),
            c => toks.push(T::Letra(c)),
        }
        i += 1;
    }
    let t: Vec<char> = texto.chars().collect();
    // casa[j] = os primeiros k tokens casam com os primeiros j caracteres.
    let mut casa = vec![false; t.len() + 1];
    casa[0] = true;
    for tok in toks {
        let mut novo = vec![false; t.len() + 1];
        match tok {
            T::Estrela | T::DuasEstrelas => {
                for j in 0..=t.len() {
                    novo[j] = casa[j]
                        || (j > 0 && novo[j - 1] && (tok == T::DuasEstrelas || t[j - 1] != '/'));
                }
            }
            T::Um => {
                for j in 1..=t.len() {
                    novo[j] = casa[j - 1] && t[j - 1] != '/';
                }
            }
            T::Letra(c) => {
                for j in 1..=t.len() {
                    novo[j] = casa[j - 1] && t[j - 1] == c;
                }
            }
        }
        casa = novo;
    }
    casa[t.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ponto_e_barra_dupla_no_meio_nao_escapam_de_negar() {
        let r = "arquivos.escrever(caminho: src/secreto/**)";
        for c in [
            "src/./secreto/x",
            "src//secreto/x",
            "./src/secreto/x",
            "src/secreto/./x",
        ] {
            let a = json!({"caminho": c});
            assert!(casa_regra_restritiva(r, "arquivos.escrever", &a), "{c}");
            assert!(casa_regra(r, "arquivos.escrever", &a), "{c}");
        }
        assert_eq!(normalizar("/abs//x").as_deref(), Some("/abs/x"));
        assert_eq!(normalizar("C:\\Users\\x").as_deref(), Some("C:/Users/x"));
        assert_eq!(normalizar("a/../b"), None);
    }

    #[test]
    fn regra_com_texto_depois_do_primeiro_fecha_e_recusada() {
        assert!(partes("f(campo: a)b)").is_err());
        assert!(partes("f(campo: a)").is_ok());
    }

    #[test]
    fn regra_sem_argumentos_e_o_padrao_de_nome() {
        let a = json!({"caminho": "x"});
        for (r, n) in [
            ("arquivos.*", "arquivos.escrever"),
            ("*", "qualquer.coisa"),
            ("git.enviar", "git.enviar"),
        ] {
            assert_eq!(casa_regra(r, n, &a), casa_padrao(r, n), "{r} {n}");
            assert!(casa_regra(r, n, &a));
        }
        assert!(!casa_regra("git.enviar", "git.status", &a));
    }

    #[test]
    fn caminho_com_glob() {
        let r = "arquivos.escrever(caminho: docs/**)";
        let n = "arquivos.escrever";
        assert!(casa_regra(r, n, &json!({"caminho": "docs/a/b.md"})));
        assert!(casa_regra(r, n, &json!({"caminho": "docs/x.md"})));
        assert!(casa_regra(r, n, &json!({"caminho": ".\\docs\\a.md"})));
        assert!(!casa_regra(r, n, &json!({"caminho": "src/x.rs"})));
        assert!(!casa_regra(r, n, &json!({"caminho": "docs/../src/x.rs"})));
        assert!(!casa_regra(
            r,
            "arquivos.ler",
            &json!({"caminho": "docs/x.md"})
        ));
        assert!(!casa_regra(r, n, &json!({"outro": "docs/x.md"})));
        assert!(!casa_regra(r, n, &json!({"caminho": ["docs/x.md"]})));
        assert!(!casa_regra(
            "arquivos.escrever(caminho: docs/*)",
            n,
            &json!({"caminho": "docs/a/b"})
        ));
    }

    #[test]
    fn varios_campos_aninhados_e_numeros() {
        let r = "shell.rodar(comando: cargo test*, pasta: crates/**)";
        assert!(casa_regra(
            r,
            "shell.rodar",
            &json!({"comando": "cargo test -p x", "pasta": "crates/a"})
        ));
        assert!(!casa_regra(
            r,
            "shell.rodar",
            &json!({"comando": "cargo test", "pasta": "apps/a"})
        ));
        let r = "rede.abrir(destino.host: github.com, porta: 443, seguro: true)";
        assert!(casa_regra(
            r,
            "rede.abrir",
            &json!({"destino": {"host": "github.com"}, "porta": 443, "seguro": true})
        ));
        assert!(!casa_regra(
            r,
            "rede.abrir",
            &json!({"destino": {"host": "github.com"}, "porta": 80, "seguro": true})
        ));
    }

    #[test]
    fn regras_mal_escritas() {
        for r in [
            "arquivos.escrever(caminho: x",
            "arquivos.escrever(caminho: x) depois",
            "arquivos.escrever(caminho x)",
            "arquivos.escrever(: x)",
            "arquivos.escrever(caminho: )",
            "(caminho: x)",
            "",
            "arquivos)",
        ] {
            assert!(validar_regra(r).is_err(), "{r:?}");
            assert!(!casa_regra(
                r,
                "arquivos.escrever",
                &json!({"caminho": "x"})
            ));
        }
        assert!(validar_regra("arquivos.escrever( caminho : docs/** )").is_ok());
        assert!(validar_regra("git.*").is_ok());
    }

    #[test]
    fn regra_restritiva_casa_na_duvida() {
        let r = "arquivos.escrever(caminho: segredos/**)";
        let n = "arquivos.escrever";
        assert!(casa_regra_restritiva(
            r,
            n,
            &json!({"caminho": "segredos/x"})
        ));
        assert!(casa_regra_restritiva(
            r,
            n,
            &json!({"caminho": "Segredos/X"})
        ));
        assert!(casa_regra_restritiva(
            r,
            n,
            &json!({"caminho": "segredos/../outro/x"})
        ));
        assert!(casa_regra_restritiva(
            r,
            n,
            &json!({"caminho": ["segredos/x"]})
        ));
        assert!(!casa_regra_restritiva(r, n, &json!({"caminho": "docs/x"})));
        assert!(!casa_regra_restritiva(
            r,
            n,
            &json!({"outro": "segredos/x"})
        ));
        // A versão de permitir continua estrita.
        assert!(!casa_regra(r, n, &json!({"caminho": "Segredos/X"})));
        assert!(!casa_regra(
            r,
            n,
            &json!({"caminho": "segredos/../outro/x"})
        ));
    }

    #[test]
    fn restricao_dos_modos() {
        use ModoPermissao::*;
        assert!(AceitarEdicoes.afrouxa(Plano));
        assert!(SemPerguntar.afrouxa(Manual));
        assert!(!Plano.afrouxa(AceitarEdicoes));
        assert!(!Automatico.afrouxa(AceitarEdicoes));
        assert_eq!(AceitarEdicoes.mais_restrito(Plano), Plano);
        assert_eq!(Manual.mais_restrito(SemPerguntar), Manual);
    }

    #[test]
    fn regra_cita_ignora_os_argumentos() {
        assert!(regra_cita(
            "arquivos.escrever(caminho: src/**)",
            "arquivos.escrever"
        ));
        assert!(regra_cita("arquivos.*", "arquivos.escrever"));
        assert!(!regra_cita(
            "arquivos.escrever(caminho: src/**)",
            "arquivos.ler"
        ));
        assert!(!regra_cita(
            "arquivos.escrever(caminho",
            "arquivos.escrever"
        ));
    }

    #[test]
    fn glob() {
        assert!(casa_glob("cargo test*", "cargo test -p x"));
        assert!(casa_glob("a?c", "abc"));
        assert!(!casa_glob("a?c", "a/c"));
        assert!(casa_glob("**", "a/b/c"));
        assert!(casa_glob("**/*.rs", "x/y/z.rs"));
        assert!(!casa_glob("*.rs", "x/z.rs"));
        assert!(casa_glob("", ""));
        assert!(!casa_glob("", "a"));
        let longo = "a".repeat(60);
        let t = std::time::Instant::now();
        assert!(!casa_glob("**a**a**a**a**b", &longo));
        assert!(!casa_glob("*a*a*a*a*a*a*a*b", &longo));
        assert!(t.elapsed() < std::time::Duration::from_millis(200));
    }

    #[test]
    fn modos_por_nome_e_apelido() {
        for m in ModoPermissao::TODOS {
            assert_eq!(ModoPermissao::parse(m.as_str()), Some(m));
            assert_eq!(m.to_string().parse::<ModoPermissao>(), Ok(m));
            assert!(!m.descricao().is_empty());
        }
        assert_eq!(
            ModoPermissao::parse(" Sem-Perguntar "),
            Some(ModoPermissao::SemPerguntar)
        );
        assert_eq!(ModoPermissao::parse("plan"), Some(ModoPermissao::Plano));
        assert_eq!(ModoPermissao::parse("default"), Some(ModoPermissao::Manual));
        assert_eq!(
            ModoPermissao::parse("acceptEdits"),
            Some(ModoPermissao::AceitarEdicoes)
        );
        assert_eq!(
            ModoPermissao::parse("dontAsk"),
            Some(ModoPermissao::SemPerguntar)
        );
        assert_eq!(
            ModoPermissao::parse("auto"),
            Some(ModoPermissao::Automatico)
        );
        assert!("tudo"
            .parse::<ModoPermissao>()
            .unwrap_err()
            .contains("plano"));
        assert_eq!(ModoPermissao::default(), ModoPermissao::AceitarEdicoes);
        assert_eq!(
            serde_json::to_string(&ModoPermissao::AceitarEdicoes).unwrap(),
            "\"aceitar_edicoes\""
        );
        assert!(ModoPermissao::Automatico.usa_revisor());
        assert!(!ModoPermissao::Manual.usa_revisor());
    }
}
