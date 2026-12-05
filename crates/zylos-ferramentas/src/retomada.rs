//! Linha de retomada de sessão de agente externo.
//!
//! Desenho copiado do takopi (MIT): cada motor (Claude Code, Codex, OpenCode,
//! Gemini) declara o formato da sua linha de retomada; o [`Resolvedor`] tenta
//! todos os formatos no texto da mensagem e, se não achar, no texto da
//! mensagem respondida. A linha de retomada nunca vira parte do pedido.

use regex::Regex;
use std::sync::OnceLock;

/// Um token de retomada achado num texto: qual motor e qual sessão.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TokenRetomada {
    pub motor: String,
    pub sessao: String,
}

/// De onde veio o token numa resolução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// Achado no texto da mensagem nova.
    Mensagem,
    /// Achado só no texto da mensagem respondida.
    Respondida,
}

/// Um motor sabe escrever e reconhecer a sua linha.
pub trait FormatoRetomada: Send + Sync {
    fn motor(&self) -> &'static str;
    /// A linha que vai no fim da resposta do zylos.
    fn formatar(&self, sessao: &str) -> String;
    /// Acha a sessão numa linha (None se a linha não é deste motor).
    fn extrair_linha(&self, linha: &str) -> Option<String>;
}

/// Ids aceitos: 6 a 128 caracteres, só `[A-Za-z0-9_-]`, com pelo menos UM
/// caractere alfanumérico (`------` é recusado). UUIDs caem nessa regra
/// naturalmente (36 caracteres, hífens e hex). Qualquer caractere fora disso
/// (ex.: `;`, `$`, espaço, aspas) é recusado, porque o token vira argumento
/// de programa e não pode carregar injeção.
fn sessao_valida(id: &str) -> bool {
    if !(6..=128).contains(&id.len()) {
        return false;
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return false;
    }
    // Precisa de pelo menos um caractere alfanumérico.
    id.chars().any(|c| c.is_ascii_alphanumeric())
}

/// Tira espaços das pontas e o prefixo opcional "↩ ". Crase só é tirada
/// quando aparece em PAR (início E fim); crase de um lado só fica, e a linha
/// não é reconhecida como retomada (o regex exige o par de qualquer forma,
/// porque o id é seguido de `$`).
fn normalizar(linha: &str) -> &str {
    let l = linha.trim();
    let l = l.strip_prefix('↩').unwrap_or(l).trim();
    if let Some(corpo) = l.strip_prefix('`') {
        if let Some(corpo) = corpo.strip_suffix('`') {
            return corpo.trim();
        }
    }
    l
}

// Regex de cada motor. Os ids usam [A-Za-z0-9_-]{6,128}; a validação extra
// com sessao_valida cobre os casos (ex.: só hífens) num só lugar.
const RE_TOKEN: &str = "[A-Za-z0-9_-]{6,128}";

macro_rules! motor_simples {
    ($nome:ident, $motor:literal, $formato:expr, $regex:expr) => {
        pub struct $nome;

        impl $nome {
            /// Regex do formato, compilado uma única vez.
            fn re() -> &'static Regex {
                static RE: OnceLock<Regex> = OnceLock::new();
                RE.get_or_init(|| Regex::new($regex).expect("regex fixa"))
            }
        }

        impl FormatoRetomada for $nome {
            fn motor(&self) -> &'static str {
                $motor
            }
            fn formatar(&self, sessao: &str) -> String {
                $formato(sessao)
            }
            fn extrair_linha(&self, linha: &str) -> Option<String> {
                let l = normalizar(linha);
                // Atalho: descarta linhas que nem começam com o prefixo do
                // motor, sem rodar o regex (que de qualquer forma é ancorado).
                if !l.starts_with($motor) {
                    return None;
                }
                let m = Self::re().captures(l)?;
                let id = m.get(1)?.as_str().to_string();
                if sessao_valida(&id) {
                    Some(id)
                } else {
                    None
                }
            }
        }
    };
}

motor_simples!(
    Claude,
    "claude",
    |s: &str| format!("`claude --resume {s}`"),
    &format!("^claude (?:--resume=|--resume |-r )({RE_TOKEN})$")
);

motor_simples!(
    Codex,
    "codex",
    |s: &str| format!("`codex resume {s}`"),
    &format!("^codex (?:exec )?resume ({RE_TOKEN})$")
);

motor_simples!(
    OpenCode,
    "opencode",
    |s: &str| format!("`opencode --session {s}`"),
    &format!("^opencode (?:--session |-s )({RE_TOKEN})$")
);

motor_simples!(
    Gemini,
    "gemini",
    |s: &str| format!("`gemini --resume {s}`"),
    &format!("^gemini --resume ({RE_TOKEN})$")
);

/// Tenta todos os formatos e devolve o primeiro token achado.
pub struct Resolvedor {
    formatos: Vec<Box<dyn FormatoRetomada>>,
}

impl Resolvedor {
    /// Os 4 motores: Claude, Codex, OpenCode e Gemini.
    pub fn padrao() -> Self {
        Self {
            formatos: vec![
                Box::new(Claude),
                Box::new(Codex),
                Box::new(OpenCode),
                Box::new(Gemini),
            ],
        }
    }

    /// Formata a linha de retomada do motor do token.
    pub fn formatar(&self, t: &TokenRetomada) -> Option<String> {
        self.formatos
            .iter()
            .find(|f| f.motor() == t.motor)
            .map(|f| f.formatar(&t.sessao))
    }

    /// Procura de baixo para cima (a última linha de retomada vale) no texto.
    pub fn extrair(&self, texto: &str) -> Option<TokenRetomada> {
        for linha in texto.lines().rev() {
            for f in &self.formatos {
                if let Some(sessao) = f.extrair_linha(linha) {
                    return Some(TokenRetomada {
                        motor: f.motor().to_string(),
                        sessao,
                    });
                }
            }
        }
        None
    }

    /// Primeiro na mensagem; se não houver, na mensagem respondida.
    pub fn resolver(
        &self,
        mensagem: &str,
        respondida: Option<&str>,
    ) -> Option<(TokenRetomada, Origem)> {
        if let Some(t) = self.extrair(mensagem) {
            return Some((t, Origem::Mensagem));
        }
        respondida
            .and_then(|r| self.extrair(r))
            .map(|t| (t, Origem::Respondida))
    }

    /// Uma linha é de retomada se algum motor a reconhece inteira.
    fn linha_e_de_retomada(&self, linha: &str) -> bool {
        self.formatos
            .iter()
            .any(|f| f.extrair_linha(linha).is_some())
    }

    /// Tira as linhas de retomada (de qualquer motor) do texto; se sobrar só
    /// espaço, devolve "continue".
    pub fn limpar_pedido(&self, texto: &str) -> String {
        let restantes: Vec<&str> = texto
            .lines()
            .filter(|l| !self.linha_e_de_retomada(l))
            .collect();
        let resto = restantes.join("\n").trim().to_string();
        if resto.is_empty() {
            "continue".to_string()
        } else {
            resto
        }
    }
}

/// Monta o texto final que vai para o canal: resposta + linha em branco + "↩ " + linha de retomada.
pub fn com_linha_de_retomada(resposta: &str, linha: &str) -> String {
    format!("{}\n\n↩ {}", resposta.trim_end(), linha)
}

// ---------------------------------------------------------------------------
// Fixtures gravadas: textos reais de canal usados nos testes de contrato.
// ---------------------------------------------------------------------------

#[cfg(test)]
const RESPOSTA_CLAUDE: &str = "\
Pronto, rodei a suíte toda no crate `zylos-core`:

- 214 testes passando
- 1 ignorado (depende de rede)
- `cargo clippy` limpo

Posso revisar o diff se quiser.";

#[cfg(test)]
const RESPOSTA_CODEX: &str = "\
Refatorei `permite_em` e extraí o laço de validação:

```rust
if !porta.permite_em(agora) {
    return Err(PortoFechado);
}
```

Todos os testes novos passam.";

#[cfg(test)]
const RESPOSTA_OPENCODE: &str = "\
Subi o fix da fila de eventos:

- o consumidor não perde mais o primeiro item
- teste de regressão incluído";

#[cfg(test)]
const RESPOSTA_GEMINI: &str = "\
Resumo da sessão: ajustei o parser de datas e documentei os formatos aceitos.";

#[cfg(test)]
const SESSAO_CLAUDE: &str = "3f2a9c1b-77e4-4d0a-9b31-2c8f5e6a1d44";
#[cfg(test)]
const SESSAO_CODEX: &str = "ws_9fK2mL8pQ4rT";
#[cfg(test)]
const SESSAO_OPENCODE: &str = "ses_abc123xyz";
#[cfg(test)]
const SESSAO_GEMINI: &str = "gm-7h3kq-2024-zz";

#[cfg(test)]
mod tests {
    use super::*;

    fn resolvedor() -> Resolvedor {
        Resolvedor::padrao()
    }

    /// 1. Ida e volta: formatar → extrair devolve a mesma sessão, para cada motor.
    #[test]
    fn ida_e_volta_por_motor() {
        let r = resolvedor();
        let casos = [
            ("claude", SESSAO_CLAUDE, RESPOSTA_CLAUDE),
            ("codex", SESSAO_CODEX, RESPOSTA_CODEX),
            ("opencode", SESSAO_OPENCODE, RESPOSTA_OPENCODE),
            ("gemini", SESSAO_GEMINI, RESPOSTA_GEMINI),
        ];
        for (motor, sessao, resposta) in casos {
            let token = TokenRetomada {
                motor: motor.to_string(),
                sessao: sessao.to_string(),
            };
            let linha = r.formatar(&token).expect("formatar");
            // A resposta real do canal termina com a linha em branco + "↩ " + linha.
            let texto = com_linha_de_retomada(resposta, &linha);
            let achado = r.extrair(&texto).expect("extrair");
            assert_eq!(achado, token);
            // Formas alternativas também voltam.
            let alternativas: &[String] = match motor {
                "claude" => &[
                    format!("claude -r {sessao}"),
                    format!("claude --resume={sessao}"),
                ],
                "codex" => &[format!("codex exec resume {sessao}")],
                "opencode" => &[format!("opencode -s {sessao}")],
                _ => &[],
            };
            for alt in alternativas {
                assert_eq!(r.extrair(alt).expect("extrair alternativa").sessao, sessao);
            }
        }
    }

    /// A linha aceita espaços nas pontas, crases em par e o prefixo "↩ ".
    #[test]
    fn normalizacao_da_linha() {
        let r = resolvedor();
        let t = r
            .extrair(&format!("  ↩  `claude --resume {SESSAO_CLAUDE}`  \n"))
            .expect("extrair");
        assert_eq!(t.sessao, SESSAO_CLAUDE);
        assert_eq!(t.motor, "claude");
    }

    /// 2. Token na mensagem, só na respondida, e nos dois (vale o da mensagem).
    #[test]
    fn origem_do_token() {
        let r = resolvedor();
        let linha = r
            .formatar(&TokenRetomada {
                motor: "claude".into(),
                sessao: SESSAO_CLAUDE.into(),
            })
            .unwrap();
        let com_linha = com_linha_de_retomada("ok,feito.", &linha);

        // Só na mensagem.
        let (t, o) = r.resolver(&com_linha, None).unwrap();
        assert_eq!(o, Origem::Mensagem);
        assert_eq!(t.sessao, SESSAO_CLAUDE);

        // Só na respondida.
        let respondida = com_linha_de_retomada("antigo.", &linha);
        let (t, o) = r.resolver("e agora?", Some(&respondida)).unwrap();
        assert_eq!(o, Origem::Respondida);
        assert_eq!(t.sessao, SESSAO_CLAUDE);

        // Nos dois: vale o da mensagem.
        let linha_codex = r
            .formatar(&TokenRetomada {
                motor: "codex".into(),
                sessao: SESSAO_CODEX.into(),
            })
            .unwrap();
        let respondida_codex = com_linha_de_retomada("x.", &linha_codex);
        let (t, o) = r.resolver(&com_linha, Some(&respondida_codex)).unwrap();
        assert_eq!(o, Origem::Mensagem);
        assert_eq!(t.motor, "claude");

        // Nenhum lugar.
        assert!(r.resolver("nada aqui", Some("também nada")).is_none());
    }

    /// 3. limpar_pedido tira a linha de retomada e devolve o pedido limpo.
    #[test]
    fn limpar_pedido() {
        let r = resolvedor();
        let pedido = format!(
            "agora roda os testes\n↩ `claude --resume {}`",
            SESSAO_CLAUDE
        );
        assert_eq!(r.limpar_pedido(&pedido), "agora roda os testes");

        // Só a linha → "continue".
        let so_linha = format!("↩ `codex resume {SESSAO_CODEX}`");
        assert_eq!(r.limpar_pedido(&so_linha), "continue");

        // Linha solta no meio de várias linhas também some.
        let meio = format!("primeira\n`opencode --session {SESSAO_OPENCODE}`\núltima");
        assert_eq!(r.limpar_pedido(&meio), "primeira\núltima");
    }

    /// 4. Duas linhas de motores diferentes: vale a de baixo.
    #[test]
    fn ultima_linha_vale() {
        let r = resolvedor();
        let texto =
            format!("↩ `claude --resume {SESSAO_CLAUDE}`\n↩ `gemini --resume {SESSAO_GEMINI}`");
        let t = r.extrair(&texto).unwrap();
        assert_eq!(t.motor, "gemini");
        assert_eq!(t.sessao, SESSAO_GEMINI);
    }

    /// 5. Recusa de ids perigosos ou curtos demais.
    #[test]
    fn recusa_ids_invalidos() {
        let r = resolvedor();
        for ruim in [
            "claude --resume abc;rm -rf /",
            "codex resume $(id)",
            "claude --resume abc; echo x",
            "claude --resume a\"b\"c!",
            "codex resume a b c",
            "claude --resume abcde", // 5 caracteres
            "gemini --resume a;b",
        ] {
            assert!(r.extrair(ruim).is_none(), "deveria recusar: {ruim}");
        }
        // E a linha de resposta com o id ruim não confunde o resolvedor.
        let texto = format!("{}\n\n↩ `claude --resume abc;rm -rf /`", RESPOSTA_CLAUDE);
        assert!(r.extrair(&texto).is_none());
    }

    /// 6. Texto comum que menciona "claude" ou "resume" no meio da frase não vira token.
    #[test]
    fn texto_comum_nao_vira_token() {
        let r = resolvedor();
        for texto in [
            "vou pedir pro claude revisar o resume depois",
            "o claude --resume anterior tinha expirado",
            "lembra de rodar o codex resume com o id novo, mas não sei qual",
            "o comando é claude --resume <id>, cola lá no terminal",
            "resume aí o que fizemos",
        ] {
            assert!(r.extrair(texto).is_none(), "deveria ignorar: {texto}");
        }
        // E limpar_pedido não destrói texto comum.
        assert_eq!(
            r.limpar_pedido("o claude --resume anterior expirou"),
            "o claude --resume anterior expirou"
        );
    }

    /// Formatar um motor desconhecido devolve None.
    #[test]
    fn motor_desconhecido() {
        let r = resolvedor();
        assert!(r
            .formatar(&TokenRetomada {
                motor: "fantasma".into(),
                sessao: "abc123".into()
            })
            .is_none());
        assert!(r.extrair("nenhuma linha de retomada aqui").is_none());
    }

    /// Token serializa e desserializa em JSON (contrato do canal).
    #[test]
    fn json_do_token() {
        let t = TokenRetomada {
            motor: "claude".into(),
            sessao: SESSAO_CLAUDE.into(),
        };
        let s = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<TokenRetomada>(&s).unwrap(), t);
    }

    /// Achado 1: o regex de cada motor é compilado uma vez (mesma instância
    /// em chamadas repetidas).
    #[test]
    fn regex_compilado_uma_vez() {
        let p1 = Claude::re() as *const Regex;
        let p2 = Claude::re() as *const Regex;
        assert!(p1 == p2, "regex do Claude deveria ser cacheado");
        let c1 = Codex::re() as *const Regex;
        let c2 = Codex::re() as *const Regex;
        assert!(c1 == c2, "regex do Codex deveria ser cacheado");
    }

    /// Achado 2: `sessao_valida` — só [A-Za-z0-9_-], 6..=128, e pelo menos um
    /// alfanumérico (`------` é recusado); UUID segue valendo.
    #[test]
    fn sessao_valida_regras() {
        assert!(sessao_valida("abc123"));
        assert!(sessao_valida("a-b_c9"));
        assert!(sessao_valida(SESSAO_CLAUDE)); // UUID de 36 caracteres
        assert!(sessao_valida(&"a".repeat(128)));
        // Recusas.
        assert!(!sessao_valida("------"), "só hífens é recusado");
        assert!(!sessao_valida("____"));
        assert!(!sessao_valida("abcde")); // 5 caracteres
        assert!(!sessao_valida(&"a".repeat(129))); // 129 caracteres
        assert!(!sessao_valida("abc;de"));
        assert!(!sessao_valida("a b cd"));
        assert!(!sessao_valida("áéíóú"));
        // E o resolvedor recusa a linha com id só de hífens.
        let r = resolvedor();
        assert!(r.extrair("claude --resume ------").is_none());
    }

    /// Achado 3: crase só vale em par; crase de um lado só não é retomada.
    #[test]
    fn crase_so_em_par() {
        let r = resolvedor();
        // Crase só no início: recusado.
        assert!(r
            .extrair(&format!("`claude --resume {SESSAO_CLAUDE}"))
            .is_none());
        // Crase só no fim: recusado.
        assert!(r
            .extrair(&format!("claude --resume {SESSAO_CLAUDE}`"))
            .is_none());
        // Crase em par: aceito.
        let t = r
            .extrair(&format!("`claude --resume {SESSAO_CLAUDE}`"))
            .expect("par de crases deveria aceitar");
        assert_eq!(t.sessao, SESSAO_CLAUDE);
        // Sem crase nenhuma: segue aceito.
        let t = r
            .extrair(&format!("claude --resume {SESSAO_CLAUDE}"))
            .expect("sem crases deveria aceitar");
        assert_eq!(t.sessao, SESSAO_CLAUDE);
    }

    /// Achado 4: o atalho do prefixo do motor não muda o resultado — o regex
    /// é ancorado, então texto com o prefixo no meio da frase continua
    /// ignorado.
    #[test]
    fn atalho_prefixo_nao_muda_resultado() {
        let r = resolvedor();
        // Prefixo do motor no meio de texto comum: recusado.
        assert!(r
            .extrair(&format!("rode claude --resume {SESSAO_CLAUDE} agora"))
            .is_none());
        // Linha com outro motor não vira token de um terceiro.
        assert!(r
            .extrair(&format!("codex resume {SESSAO_CODEX} extra"))
            .is_none());
        // E a linha correta (que passa pelo atalho) continua reconhecida.
        let t = r
            .extrair(&format!("gemini --resume {SESSAO_GEMINI}"))
            .expect("linha válida");
        assert_eq!(t.motor, "gemini");
    }
}

// Como o laço do canal usa isto:
// 1. Ao responder uma delegação, o canal monta o texto com
//    `com_linha_de_retomada(resposta, &resolvedor.formatar(&token)?)` e envia.
// 2. Quando chega mensagem nova (com o texto da mensagem respondida, se houver),
//    o canal chama `resolvedor.resolver(mensagem, respondida)`.
// 3. Se veio um token, o canal retoma a sessão do motor no processo externo
//    (`claude -p ... --resume <sessao>`, `codex exec ... resume <sessao>`, etc.)
//    e envia como pedido só `resolvedor.limpar_pedido(mensagem)` — a linha de
//    retomada nunca faz parte do pedido.
