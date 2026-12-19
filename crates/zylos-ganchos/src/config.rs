//! O arquivo `ganchos.toml`: uma lista de `[[gancho]]`.
//!
//! ```toml
//! [[gancho]]
//! nome = "teste verde antes de enviar"
//! evento = "antes_ferramenta"
//! ferramentas = ["git.push", "github.*"]
//! tipo = "comando"
//! comando = "cargo test -q"
//! tempo_limite_s = 600
//! ```

use serde::{Deserialize, Serialize};

/// Quando o gancho roda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Evento {
    /// Antes de cada ferramenta (antes da aprovação): bloqueia, pede aprovação ou reescreve.
    #[default]
    AntesFerramenta,
    /// Depois de cada ferramenta: reescreve o resultado, marca como falha ou dá contexto.
    DepoisFerramenta,
    /// Quando o agente vai parar para pedir aprovação: nega sem perguntar ou explica.
    PedidoAprovacao,
    /// Quando o agente quer terminar: pode mandar continuar.
    FimTurno,
    AntesCompactar,
    DepoisCompactar,
    InicioSessao,
    FimSessao,
    /// Depois que uma ferramenta de arquivo gravou (um disparo por arquivo).
    ArquivoMudou,
    /// Antes de criar um subagente: pode barrar.
    SubagenteInicio,
    SubagenteFim,
    /// Orientações da pessoa entraram no meio do trabalho (F39.12): pode dar contexto.
    Orientacao,
    /// Antes de mandar a mensagem da pessoa ao modelo; pode reescrever a mensagem ou barrar o envio.
    EnviarMensagem,
    /// No começo de cada turno do agente; só contexto.
    InicioTurno,
}

impl Evento {
    pub const TODOS: [Evento; 14] = [
        Evento::AntesFerramenta,
        Evento::DepoisFerramenta,
        Evento::PedidoAprovacao,
        Evento::FimTurno,
        Evento::AntesCompactar,
        Evento::DepoisCompactar,
        Evento::InicioSessao,
        Evento::FimSessao,
        Evento::ArquivoMudou,
        Evento::SubagenteInicio,
        Evento::SubagenteFim,
        Evento::Orientacao,
        Evento::EnviarMensagem,
        Evento::InicioTurno,
    ];

    /// Pode barrar a ação (nos outros, "bloquear" vira só aviso).
    /// Roda a cada mensagem, turno ou arquivo gravado (63.6: tempo padrão curto).
    pub fn frequente(self) -> bool {
        matches!(
            self,
            Evento::EnviarMensagem
                | Evento::InicioTurno
                | Evento::ArquivoMudou
                | Evento::Orientacao
        )
    }

    pub fn pode_bloquear(self) -> bool {
        matches!(
            self,
            Evento::AntesFerramenta
                | Evento::DepoisFerramenta
                | Evento::PedidoAprovacao
                | Evento::EnviarMensagem
                | Evento::FimTurno
                | Evento::SubagenteInicio
        )
    }

    /// Tem ferramenta (o filtro `ferramentas` vale).
    pub fn tem_ferramenta(self) -> bool {
        matches!(
            self,
            Evento::AntesFerramenta
                | Evento::DepoisFerramenta
                | Evento::PedidoAprovacao
                | Evento::ArquivoMudou
        )
    }

    /// Em português simples, para a CLI e o cockpit.
    pub fn descricao(self) -> &'static str {
        match self {
            Evento::AntesFerramenta => "antes de cada ferramenta",
            Evento::DepoisFerramenta => "depois de cada ferramenta",
            Evento::PedidoAprovacao => "quando o agente vai pedir aprovação",
            Evento::FimTurno => "quando o agente quer terminar",
            Evento::AntesCompactar => "antes de compactar a conversa",
            Evento::DepoisCompactar => "depois de compactar a conversa",
            Evento::InicioSessao => "no começo de cada execução",
            Evento::FimSessao => "no fim de cada execução",
            Evento::ArquivoMudou => "quando um arquivo é gravado",
            Evento::SubagenteInicio => "antes de criar um subagente",
            Evento::SubagenteFim => "quando um subagente termina",
            Evento::Orientacao => "quando uma orientação da pessoa entra no meio do trabalho",
            Evento::EnviarMensagem => "antes de enviar a mensagem ao modelo",
            Evento::InicioTurno => "no começo de cada turno",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    /// Um comando na máquina: recebe o JSON no stdin.
    Comando,
    /// Um POST com o JSON.
    Http,
    /// Uma pergunta a um modelo (de preferência o barato).
    Modelo,
    /// Um subagente que investiga com as ferramentas e responde.
    Verificador,
    /// Um mod wasm (F41): roda isolado, só com as permissões aprovadas do mod.
    Wasm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeFalhar {
    Bloquear,
    Seguir,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gancho {
    pub nome: String,
    pub evento: Evento,
    /// Padrões de nome de ferramenta (`git.push`, `github.*`, `*`). Vazio = todas.
    #[serde(default)]
    pub ferramentas: Vec<String>,
    pub tipo: Tipo,
    #[serde(default)]
    pub comando: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// A regra, para os tipos `modelo` e `verificador`.
    #[serde(default)]
    pub instrucao: Option<String>,
    /// Bot do subagente verificador (padrão: o mesmo bot).
    #[serde(default)]
    pub bot: Option<String>,
    #[serde(default)]
    pub tempo_limite_s: Option<u64>,
    #[serde(default)]
    pub se_falhar: Option<SeFalhar>,
    /// Só em `fim_turno`: o gancho espera uma pessoa revisar; o turno espera até
    /// `tempo_limite_s` (F39.52). Sem isto, o fim do turno espera no máximo 10 s.
    #[serde(default)]
    pub pausa: bool,
    /// Nome do mod, para o tipo `wasm`.
    #[serde(default)]
    pub modulo: Option<String>,
    /// De que arquivo veio (preenchido ao carregar).
    #[serde(skip)]
    pub fonte: String,
}

pub const TEMPO_PADRAO_S: u64 = 60;
/// 63.6 — Padrão curto para os eventos que rodam a cada mensagem ou arquivo (o laço não pode
/// ficar pesado por um gancho lento). Quem precisa de mais diz `tempo_limite_s`.
pub const TEMPO_PADRAO_FREQUENTE_S: u64 = 10;
pub const TEMPO_MAX_S: u64 = 1800;
/// Quanto um gancho de `fim_turno` sem pausa pode segurar o turno (F39.52).
pub const TETO_FIM_TURNO: std::time::Duration = std::time::Duration::from_secs(10);

impl Gancho {
    pub fn tempo_limite(&self) -> std::time::Duration {
        std::time::Duration::from_secs(
            self.tempo_limite_s
                .unwrap_or(if self.evento.frequente() {
                    TEMPO_PADRAO_FREQUENTE_S
                } else {
                    TEMPO_PADRAO_S
                })
                .clamp(1, TEMPO_MAX_S),
        )
    }

    /// O tempo que o gancho roda de fato: em `fim_turno` sem pausa, no máximo `teto`.
    pub fn tempo_efetivo(&self, teto_fim_turno: std::time::Duration) -> std::time::Duration {
        if self.evento == Evento::FimTurno && !self.pausa {
            self.tempo_limite().min(teto_fim_turno)
        } else {
            self.tempo_limite()
        }
    }

    /// Falha do gancho (erro, tempo esgotado, resposta ilegível) barra a ação? Padrão: sim nos
    /// eventos que podem barrar, porque uma regra que não roda não pode virar "passa".
    pub fn bloqueia_se_falhar(&self) -> bool {
        match self.se_falhar {
            Some(SeFalhar::Bloquear) => self.evento.pode_bloquear(),
            Some(SeFalhar::Seguir) => false,
            None => self.evento.pode_bloquear(),
        }
    }

    pub fn validar(&self) -> Result<(), String> {
        let n = self.nome.trim();
        if n.is_empty() {
            return Err("gancho sem nome".into());
        }
        let vazio = |o: &Option<String>| o.as_deref().is_none_or(|s| s.trim().is_empty());
        match self.tipo {
            Tipo::Comando if vazio(&self.comando) => {
                return Err(format!("gancho '{n}': tipo comando sem `comando`"))
            }
            Tipo::Http => {
                let u = self.url.as_deref().unwrap_or_default().trim();
                if !(u.starts_with("http://") || u.starts_with("https://")) {
                    return Err(format!(
                        "gancho '{n}': `url` precisa começar com http(s)://"
                    ));
                }
            }
            Tipo::Modelo | Tipo::Verificador if vazio(&self.instrucao) => {
                return Err(format!(
                    "gancho '{n}': tipo {:?} sem `instrucao`",
                    self.tipo
                ))
            }
            Tipo::Wasm if vazio(&self.modulo) => {
                return Err(format!("gancho '{n}': tipo wasm sem `modulo`"))
            }
            Tipo::Wasm if self.tempo_limite_s.is_some_and(|t| t > 60) => {
                return Err(format!("gancho '{n}': tipo wasm aceita no máximo 60 s"))
            }
            _ => {}
        }
        if self.pausa && self.evento != Evento::FimTurno {
            return Err(format!(
                "gancho '{n}': `pausa = true` só vale no evento fim_turno"
            ));
        }
        if let Some(t) = self.tempo_limite_s {
            if !(1..=TEMPO_MAX_S).contains(&t) {
                return Err(format!(
                    "gancho '{n}': tempo_limite_s fora de 1..={TEMPO_MAX_S}"
                ));
            }
        }
        if !self.ferramentas.is_empty() && !self.evento.tem_ferramenta() {
            return Err(format!(
                "gancho '{n}': `ferramentas` só vale em eventos de ferramenta"
            ));
        }
        Ok(())
    }

    /// O gancho vale para esta ferramenta? (eventos sem ferramenta: sempre)
    pub fn casa(&self, ferramenta: Option<&str>) -> bool {
        if self.ferramentas.is_empty() {
            return true;
        }
        match ferramenta {
            Some(f) => self.ferramentas.iter().any(|p| casa_padrao(p, f)),
            None => false,
        }
    }
}

/// `*` sozinho casa tudo; `x.*` casa `x.qualquer` e `x.a.b`; `*` no meio casa um segmento.
pub fn casa_padrao(padrao: &str, nome: &str) -> bool {
    let p = padrao.trim();
    if p == "*" {
        return true;
    }
    let ps: Vec<&str> = p.split('.').collect();
    let ns: Vec<&str> = nome.split('.').collect();
    for (i, seg) in ps.iter().enumerate() {
        let ultimo = i + 1 == ps.len();
        if *seg == "*" {
            if ultimo {
                return ns.len() > i;
            }
            if i >= ns.len() {
                return false;
            }
            continue;
        }
        if ns.get(i) != Some(seg) {
            return false;
        }
    }
    ps.len() == ns.len()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arquivo {
    #[serde(default)]
    gancho: Vec<Gancho>,
}

/// CÓRTEX C16: chaves de gatilho de texto livre. Gancho dispara só por evento e por nome de
/// ferramenta; qualquer uma destas num `[[gancho]]` é erro de configuração.
pub const CHAVES_DE_TEXTO: &[&str] = &[
    "palavra",
    "palavras",
    "texto",
    "contem",
    "contém",
    "padrao_texto",
    "regex",
    "gatilho",
    "frase",
    "quando_disser",
];

/// Varre os `[[gancho]]` do TOML cru e devolve (índice a partir de 0, chave) da primeira chave
/// de texto. TOML inválido, sem `gancho` ou sem chave de texto: None (o serde reporta, como antes).
fn gatilho_de_texto(texto: &str) -> Option<(usize, String)> {
    let valor: toml::Value = toml::from_str(texto).ok()?;
    let tabela = valor.as_table()?;
    let array = tabela.get("gancho")?.as_array()?;
    for (indice, item) in array.iter().enumerate() {
        let Some(gancho) = item.as_table() else {
            continue;
        };
        for chave in CHAVES_DE_TEXTO {
            if gancho.contains_key(*chave) {
                return Some((indice, (*chave).to_string()));
            }
        }
    }
    None
}

/// Lê e valida um `ganchos.toml`. Qualquer regra inválida recusa o arquivo inteiro (melhor do
/// que valer só metade das regras).
pub fn ler_toml(texto: &str, fonte: &str) -> Result<Vec<Gancho>, String> {
    if let Some((indice, chave)) = gatilho_de_texto(texto) {
        return Err(format!(
"{fonte}: gancho {} usa `{}`: gancho dispara só por evento e por nome de ferramenta, nunca por palavra no texto (CÓRTEX C16)",
indice + 1,
chave
));
    }
    let a: Arquivo = toml::from_str(texto).map_err(|e| format!("{fonte}: {e}"))?;
    let mut v = Vec::with_capacity(a.gancho.len());
    for mut g in a.gancho {
        g.validar().map_err(|e| format!("{fonte}: {e}"))?;
        g.fonte = fonte.to_string();
        v.push(g);
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padroes() {
        assert!(casa_padrao("*", "git.push"));
        assert!(casa_padrao("git.push", "git.push"));
        assert!(!casa_padrao("git.push", "git.pull"));
        assert!(casa_padrao("github.*", "github.pr.criar"));
        assert!(!casa_padrao("github.*", "github"));
        assert!(casa_padrao("*.enviar", "email.enviar"));
        assert!(!casa_padrao("*.enviar", "email.x.enviar"));
        assert!(!casa_padrao("git", "git.push"));
    }

    #[test]
    fn arquivo_valido() {
        let v = ler_toml(
            r#"
[[gancho]]
nome = "teste verde"
evento = "antes_ferramenta"
ferramentas = ["git.push"]
tipo = "comando"
comando = "cargo test"
tempo_limite_s = 600

[[gancho]]
nome = "terminou mesmo?"
evento = "fim_turno"
tipo = "modelo"
instrucao = "Os testes rodaram?"
se_falhar = "seguir"
"#,
            "a.toml",
        )
        .unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].fonte, "a.toml");
        assert!(v[0].casa(Some("git.push")));
        assert!(!v[0].casa(Some("git.pull")));
        assert!(v[0].bloqueia_se_falhar());
        assert!(!v[1].bloqueia_se_falhar());
        assert_eq!(v[0].tempo_limite().as_secs(), 600);
    }

    #[test]
    fn tipo_wasm_valido() {
        let v = ler_toml(
            "[[gancho]]\nnome = \"m\"\nevento = \"enviar_mensagem\"\ntipo = \"wasm\"\nmodulo = \"guarda\"\ntempo_limite_s = 10",
            "a.toml",
        )
        .unwrap();
        assert_eq!(v[0].tipo, Tipo::Wasm);
        assert_eq!(v[0].modulo.as_deref(), Some("guarda"));
        assert!(Evento::EnviarMensagem.pode_bloquear());
        assert!(!Evento::InicioTurno.pode_bloquear());
    }

    #[test]
    fn arquivos_invalidos() {
        for t in [
            "[[gancho]]\nnome = \"\"\nevento = \"fim_turno\"\ntipo = \"modelo\"\ninstrucao = \"x\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"antes_ferramenta\"\ntipo = \"comando\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"antes_ferramenta\"\ntipo = \"http\"\nurl = \"file:///x\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"fim_turno\"\ntipo = \"verificador\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"nunca\"\ntipo = \"comando\"\ncomando = \"x\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"fim_turno\"\ntipo = \"comando\"\ncomando = \"x\"\nferramentas = [\"git.*\"]",
            "[[gancho]]\nnome = \"a\"\nevento = \"fim_turno\"\ntipo = \"comando\"\ncomando = \"x\"\ntempo_limite_s = 0",
            "[[gancho]]\nnome = \"a\"\nevento = \"fim_turno\"\ntipo = \"comando\"\ncomando = \"x\"\nextra = 1",
            "[[gancho]]\nnome = \"a\"\nevento = \"inicio_turno\"\ntipo = \"wasm\"",
            "[[gancho]]\nnome = \"a\"\nevento = \"inicio_turno\"\ntipo = \"wasm\"\nmodulo = \"m\"\ntempo_limite_s = 61",
        ] {
            assert!(ler_toml(t, "x").is_err(), "{t}");
        }
    }
}

#[cfg(test)]
mod testes_c16 {
    use super::*;

    const GANCHO_OK: &str = "[[gancho]]\nnome = \"x\"\nevento = \"antes_ferramenta\"\ntipo = \"comando\"\ncomando = \"true\"\n";

    #[test]
    fn palavra_livre_e_rejeitada_com_mensagem_propria() {
        let texto = format!("{GANCHO_OK}palavra = \"deploy\"\n");
        let erro = ler_toml(&texto, "c16.toml").expect_err("palavra no gancho deveria falhar");
        assert!(
            erro.contains("nunca por palavra"),
            "falta a explicação C16: {erro}"
        );
        assert!(erro.contains("palavra"), "falta a chave citada: {erro}");
        assert!(
            erro.contains("gancho 1"),
            "falta o número do gancho: {erro}"
        );
        assert!(erro.contains("c16.toml"), "falta a fonte: {erro}");
    }

    #[test]
    fn gancho_sem_chave_de_texto_continua_ok() {
        let ganchos =
            ler_toml(GANCHO_OK, "c16.toml").expect("gancho sem texto livre deveria passar");
        assert_eq!(ganchos.len(), 1, "esperava 1 gancho");
        assert_eq!(ganchos[0].fonte, "c16.toml", "fonte não foi carimbada");
    }
}
