//! F40.3: verificação antes de encerrar. O agente não pode dar a execução por concluída
//! depois de mudar arquivos sem compilar e testar o que mudou (`testes.rodar` verde depois da
//! última mudança). É regra em código, não em prompt: quando o modelo quer terminar, o laço
//! consulta [`decidir`]; com pendência, devolve uma nota e o modelo continua; depois de
//! [`MAX_AVISOS`] avisos sem cumprir, a execução falha com `sem_verificacao`.
//!
//! Complementa os ganchos do dono (F37.3, `fim_turno`), que rodam antes desta regra, e o juiz
//! de objetivo (F32.3), que roda depois. A regra nunca roda nada sozinha: quem roda os testes
//! é o modelo, pela ferramenta de sempre, com a mesma governança e a mesma aprovação
//! (`testes.rodar` roda fora da sandbox e por isso pede aprovação). Se a pessoa nega ou uma
//! regra barra `testes.rodar`, a regra respeita e deixa encerrar.
//!
//! Configuração no `bot.toml`:
//!
//! ```toml
//! [encerrar]
//! testar = true            # padrão: exige testes.rodar verde depois de mudar arquivos
//! exigir_mudanca = false   # recusa "terminei" quando nenhum arquivo mudou
//! simplificar = true       # padrão: depois dos testes verdes, uma passada do simplificador-codigo
//! podar_testes = true      # padrão: e os testes criados ou mudados passam pelo verificador-poda
//! ```
//!
//! `testar` só vale quando o bot tem `testes.rodar` entre as ferramentas.
//!
//! Com `simplificar` ligado (padrão), a verificação pede também uma passada do simplificador
//! de código (versão zylos do code-simplifier da Anthropic), uma vez por execução, só na
//! execução principal e só se o bot pode delegar; depois os testes rodam de novo. O
//! simplificador não muda comportamento e o que quebrar teste é desfeito.

/// Nome da ferramenta que compila e testa o projeto.
pub const TESTES: &str = "testes.rodar";
/// Perfil embutido que simplifica o código que mudou, sem mudar o que ele faz.
pub const SIMPLIFICADOR: &str = "simplificador-codigo";
/// Perfil embutido que confere se um teste guarda comportamento (skill prune-tests).
pub const PODA: &str = "verificador-poda";
/// Ferramentas que podem mudar arquivos do espaço de trabalho, além das de arquivo
/// (`ganchos::ESCREVEM_ARQUIVO`): código que roda na sandbox e programas do code mode (que
/// chamam ferramentas por dentro, sem passar por este ponto do laço).
pub const TAMBEM_ESCREVEM: &[&str] = &[
    "codigo.executar",
    "codigo.executar_wasm",
    "codigo.executar_wsl",
    "programa.executar",
];

/// A chamada `nome` pode ter mudado arquivos?
pub fn escreve(nome: &str) -> bool {
    crate::ganchos::ESCREVEM_ARQUIVO.contains(&nome) || TAMBEM_ESCREVEM.contains(&nome)
}

/// Grupos que escrevem fora do conteúdo testado do espaço de trabalho: controle de versão,
/// GitHub, coordenador de projeto (chat, reações, registro), memória do bot, recados entre
/// agentes e o celular. Antes só os três primeiros contavam, e o coordenador que só registrou
/// ou reagiu tinha de rodar os testes para encerrar (aceite com modelo real). `skills`,
/// `sessao` e `documentos` ficam de fora: podem gravar arquivos na pasta de trabalho.
const NAO_MUDAM_CONTEUDO: &[&str] = &[
    "git", "prs", "testes", "projeto", "memoria", "agentes", "mobile",
];

/// Como [`escreve`], mas também conta qualquer ferramenta com efeito `escrita_local` (plugins,
/// MCP, ferramentas novas) fora dos grupos de versão (`git.*`, `prs.*`) e dos próprios testes.
pub fn escreve_ferramenta(nome: &str, efeito: Option<zylos_ferramentas::Efeito>) -> bool {
    let grupo = nome.split('.').next().unwrap_or(nome);
    escreve(nome)
        || (efeito == Some(zylos_ferramentas::Efeito::EscritaLocal)
            && !NAO_MUDAM_CONTEUDO.contains(&grupo))
}

/// Começo das regras de simplicidade na mensagem de sistema (também marca que já entraram).
pub const MARCA_SIMPLICIDADE: &str = "[código simples desde o início]";

/// As regras do simplificador para quem escreve, já no começo da tarefa: o código nasce simples
/// e a passada do fim ([`decidir`]) só arremata. Adaptadas do code-simplifier da Anthropic
/// (anthropics/claude-plugins-official, Apache-2.0) e das skills untangle-codebase e
/// prune-tests (caldoai/skills, MIT).
pub const REGRAS_SIMPLICIDADE: &str = "[código simples desde o início] Ao escrever ou mudar \
código: siga as regras do projeto e o estilo do código em volta; prefira o explícito e legível \
ao compacto e esperto; pouco aninhamento (retorno cedo, `?` em Rust); sem código, abstração ou \
comentário que não faz falta; nomes claros; nada de if/else ou match aninhados demais nem \
encadeamentos densos de uma linha; não junte responsabilidades demais numa função. Pergunte \
\"essas partes deveriam mudar juntas?\": o que muda junto fica junto; não crie ligações \
escondidas (cópia de lógica ou valor, global lido por outro módulo, convenção que quem chama \
precisa saber), ligações desnecessárias (depender de detalhes internos, importar algo mais \
volátil), sobras (embrulho que só repassa, extensão para o que nunca varia, código morto) nem \
casos especiais (if para um valor, erro engolido, espera ou nova tentativa para contornar). \
Teste novo guarda comportamento: falha numa regressão e só nela, com valor esperado escrito à \
mão (não calculado com a lógica do código), sem conferir estado privado nem ordem interna, sem \
repetir o que outro teste já guarda. Mude só o necessário para a tarefa.";

/// As regras de simplicidade valem para esta execução? Só com `simplificar` ligado e para bot
/// que escreve arquivos e roda testes (bot de código).
pub fn regras_de_simplicidade(cfg: &Config, escreve_arquivo: bool, tem_testes: bool) -> bool {
    cfg.simplificar && escreve_arquivo && tem_testes
}

/// A chamada `nome` foi uma delegação ao simplificador de código?
pub fn delegou_simplificador(nome: &str, argumentos: &serde_json::Value) -> bool {
    nome == "agente.delegar" && argumentos["perfil"].as_str() == Some(SIMPLIFICADOR)
}

/// Quantas vezes a regra devolve o trabalho ao modelo antes de falhar a execução.
pub const MAX_AVISOS: u32 = 3;

/// Configuração da verificação (seção `[encerrar]` do `bot.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub testar: bool,
    pub exigir_mudanca: bool,
    /// Depois dos testes verdes, pede uma passada do simplificador-codigo.
    pub simplificar: bool,
    /// Depois dos testes verdes, pede a conferência dos testes novos pelo verificador-poda.
    pub podar_testes: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            testar: true,
            exigir_mudanca: false,
            simplificar: true,
            podar_testes: true,
        }
    }
}

/// O que a execução já fez de relevante para a regra (vai no checkpoint).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Estado {
    /// Algum arquivo mudou nesta execução.
    #[serde(default)]
    pub mudou: bool,
    /// Mudou depois do último `testes.rodar` que passou.
    #[serde(default)]
    pub sujo: bool,
    /// Resultado do último `testes.rodar` que rodou.
    #[serde(default)]
    pub ultimo_teste: Option<bool>,
    /// A pessoa negou (ou uma regra barrou) `testes.rodar`.
    #[serde(default)]
    pub negado: bool,
    /// Já pediu (ou já houve) a delegação ao simplificador nesta execução.
    #[serde(default)]
    pub simplificou: bool,
    /// Avisos já dados nesta execução (não zeram quando o modelo volta a trabalhar).
    #[serde(default)]
    pub avisos: u32,
}

impl Estado {
    pub fn vazio(&self) -> bool {
        *self == Estado::default()
    }

    /// Registra uma chamada de ferramenta. `rodou` é falso para a que foi negada, barrada ou
    /// cancelada; `passou_teste` é o `passou` dos dados de `testes.rodar` (sem ele, vale o
    /// `erro` da chamada).
    pub fn registrar(
        &mut self,
        ferramenta: &str,
        escreve_arquivo: bool,
        rodou: bool,
        erro: bool,
        passou_teste: Option<bool>,
    ) {
        if escreve_arquivo && rodou && !erro {
            self.mudou = true;
            self.sujo = true;
        }
        if ferramenta == TESTES {
            if !rodou {
                self.negado = true;
            } else {
                let passou = passou_teste.unwrap_or(!erro) && !erro;
                self.ultimo_teste = Some(passou);
                if passou {
                    self.sujo = false;
                }
            }
        }
    }

    /// O estado para o rastro (passo de verificação).
    pub fn detalhe(&self) -> serde_json::Value {
        serde_json::json!({
            "mudou": self.mudou,
            "sujo": self.sujo,
            "ultimo_teste": self.ultimo_teste,
            "negado": self.negado,
            "simplificou": self.simplificou,
            "avisos": self.avisos,
        })
    }
}

/// O que o laço faz quando o modelo quer terminar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    Encerrar,
    /// Devolve o trabalho ao modelo com esta nota.
    Continuar(String),
    /// A execução falha com este erro.
    Falhar(String),
}

/// A nota única do arremate automático, com as passadas ligadas no `[encerrar]`.
fn nota_de_arremate(cfg: &Config) -> String {
    let mut n = String::from("[arremate automático] Antes de terminar:");
    if cfg.simplificar {
        n.push_str(
            " chame agente.delegar com perfil \"simplificador-codigo\" e a tarefa \"Simplifique \
             o código que mudou nesta execução, sem mudar o que ele faz\".",
        );
    }
    if cfg.podar_testes {
        n.push_str(&format!(
            " Para cada teste que você criou ou mudou nesta execução, chame agente.delegar com \
             perfil \"{PODA}\" passando o teste e a pergunta se ele guarda comportamento: o que \
             voltar PODAR sai, REESCREVER é reescrito contra o comportamento, MANTER fica. Nunca \
             tire um teste por estar falhando."
        ));
    }
    n.push_str(
        " Depois rode testes.rodar; se um teste que passava falhar, desfaça a mudança que o \
         quebrou. Se não houver nada a fazer, siga e responda. (Para desligar: [encerrar] \
         simplificar = false ou podar_testes = false no bot.toml.)",
    );
    n
}

/// Decide se o agente pode encerrar. `tem_testes`: o bot tem `testes.rodar`. `pode_simplificar`:
/// é a execução principal e o bot pode delegar (subagente nunca simplifica).
pub fn decidir(
    cfg: &Config,
    estado: &mut Estado,
    tem_testes: bool,
    pode_simplificar: bool,
) -> Decisao {
    let falta_mudanca = cfg.exigir_mudanca && !estado.mudou;
    let falta_teste = cfg.testar && tem_testes && estado.sujo && !estado.negado;
    let motivo = if falta_mudanca {
        "nenhum arquivo foi alterado nesta execução"
    } else if falta_teste {
        if estado.ultimo_teste == Some(false) {
            "os testes falharam depois da última mudança"
        } else {
            "os arquivos mudaram e ainda não foram compilados e testados"
        }
    } else {
        let quer = cfg.simplificar || cfg.podar_testes;
        if quer
            && pode_simplificar
            && estado.mudou
            && estado.ultimo_teste == Some(true)
            && !estado.simplificou
        {
            estado.simplificou = true;
            if cfg.testar && tem_testes {
                estado.sujo = true;
            }
            return Decisao::Continuar(nota_de_arremate(cfg));
        }
        return Decisao::Encerrar;
    };
    if estado.avisos >= MAX_AVISOS {
        return Decisao::Falhar(format!(
            "encerrou sem verificação: {motivo}, mesmo depois de {MAX_AVISOS} avisos"
        ));
    }
    estado.avisos += 1;
    let pedido = if falta_mudanca {
        "Faça a mudança pedida, ou diga com clareza por que não a fez."
    } else {
        "Rode `testes.rodar` (compila e testa o projeto), corrija o que falhar e só então \
         responda. Se não for possível, diga com clareza o que ficou sem verificar."
    };
    Decisao::Continuar(format!(
        "{NOTA_PRE_PARADA} Ainda não pode terminar: {motivo}. {pedido}"
    ))
}

/// Começo do aviso que a verificação antes de encerrar manda ao modelo.
pub const NOTA_PRE_PARADA: &str = "[verificação antes de encerrar]";

#[cfg(test)]
mod tests {
    use super::*;

    const ESCREVE: &str = "arquivos.escrever";

    fn mudou() -> Estado {
        let mut e = Estado::default();
        e.registrar(ESCREVE, true, true, false, None);
        e
    }

    #[test]
    fn sem_mudanca_encerra() {
        let mut e = Estado::default();
        assert_eq!(
            decidir(&Config::default(), &mut e, true, false),
            Decisao::Encerrar
        );
        assert!(e.vazio());
    }

    #[test]
    fn escrita_local_conta_fora_de_git_e_prs() {
        use zylos_ferramentas::Efeito;
        assert!(escreve_ferramenta(
            "plugin.gravar",
            Some(Efeito::EscritaLocal)
        ));
        assert!(!escreve_ferramenta(
            "git.commit",
            Some(Efeito::EscritaLocal)
        ));
        assert!(!escreve_ferramenta("prs.abrir", Some(Efeito::EscritaLocal)));
        for nome in [
            "projeto.registrar",
            "memoria.lembrar",
            "agentes.mensagem",
            "mobile.tocar",
        ] {
            assert!(
                !escreve_ferramenta(nome, Some(Efeito::EscritaLocal)),
                "{nome}"
            );
        }
        for nome in ["mcp.servidor.gravar", "skills.copiar", "sessao.iniciar"] {
            assert!(
                escreve_ferramenta(nome, Some(Efeito::EscritaLocal)),
                "{nome}"
            );
        }
        assert!(!escreve_ferramenta("busca.web", Some(Efeito::Rede)));
        assert!(escreve_ferramenta("arquivos.escrever", None));
    }

    #[test]
    fn mudou_sem_teste_continua_e_depois_de_tres_avisos_falha() {
        let cfg = Config::default();
        let mut e = mudou();
        for _ in 0..MAX_AVISOS {
            assert!(matches!(
                decidir(&cfg, &mut e, true, false),
                Decisao::Continuar(_)
            ));
        }
        match decidir(&cfg, &mut e, true, false) {
            Decisao::Falhar(m) => assert!(m.contains("ainda não foram compilados")),
            outra => panic!("esperava Falhar, veio {outra:?}"),
        }
    }

    #[test]
    fn escrita_com_erro_ou_que_nao_rodou_nao_conta() {
        let mut e = Estado::default();
        e.registrar(ESCREVE, true, true, true, None);
        e.registrar(ESCREVE, true, false, false, None);
        assert!(!e.mudou);
    }

    #[test]
    fn teste_que_passa_libera() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        assert_eq!(
            decidir(&Config::default(), &mut e, true, false),
            Decisao::Encerrar
        );
    }

    #[test]
    fn teste_que_falha_pede_de_novo_com_o_motivo() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(false));
        match decidir(&Config::default(), &mut e, true, false) {
            Decisao::Continuar(n) => assert!(n.contains("os testes falharam")),
            outra => panic!("esperava Continuar, veio {outra:?}"),
        }
    }

    #[test]
    fn teste_sem_o_campo_passou_vale_o_erro() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, None);
        assert!(!e.sujo);
        let mut e = mudou();
        e.registrar(TESTES, false, true, true, None);
        assert!(e.sujo);
    }

    #[test]
    fn codigo_e_programa_contam_como_mudanca() {
        assert!(escreve("arquivos.editar_varios"));
        assert!(escreve("codigo.executar"));
        assert!(escreve("programa.executar"));
        assert!(!escreve("arquivos.ler"));
        assert!(!escreve(TESTES));
    }

    #[test]
    fn teste_com_erro_nao_conta_como_verde() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, true, Some(true));
        assert!(e.sujo);
        assert_eq!(e.ultimo_teste, Some(false));
    }

    #[test]
    fn mudanca_depois_de_teste_verde_suja_de_novo() {
        let cfg = Config::default();
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        assert_eq!(decidir(&cfg, &mut e, true, false), Decisao::Encerrar);
        e.registrar(ESCREVE, true, true, false, None);
        assert!(matches!(
            decidir(&cfg, &mut e, true, false),
            Decisao::Continuar(_)
        ));
    }

    #[test]
    fn negado_libera() {
        let mut e = mudou();
        e.registrar(TESTES, false, false, false, None);
        assert_eq!(
            decidir(&Config::default(), &mut e, true, false),
            Decisao::Encerrar
        );
    }

    #[test]
    fn exigir_mudanca_sem_mudanca_continua() {
        let cfg = Config {
            testar: false,
            exigir_mudanca: true,
            simplificar: false,
            podar_testes: false,
        };
        match decidir(&cfg, &mut Estado::default(), false, false) {
            Decisao::Continuar(n) => assert!(n.contains("nenhum arquivo foi alterado")),
            outra => panic!("esperava Continuar, veio {outra:?}"),
        }
    }

    #[test]
    fn sem_a_ferramenta_ou_com_testar_desligado_libera() {
        let mut e = mudou();
        assert_eq!(
            decidir(&Config::default(), &mut e, false, false),
            Decisao::Encerrar
        );
        let cfg = Config {
            testar: false,
            exigir_mudanca: false,
            simplificar: false,
            podar_testes: false,
        };
        assert_eq!(decidir(&cfg, &mut e, true, false), Decisao::Encerrar);
    }

    #[test]
    fn estado_volta_do_checkpoint() {
        let mut e = mudou();
        e.avisos = 2;
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<Estado>(v).unwrap(), e);
        assert_eq!(
            serde_json::from_value::<Estado>(serde_json::json!({})).unwrap(),
            Estado::default()
        );
    }

    #[test]
    fn simplificacao_automatica_depois_de_testes_verdes() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        let cfg = Config::default();
        match decidir(&cfg, &mut e, true, true) {
            Decisao::Continuar(n) => assert!(n.contains(SIMPLIFICADOR) && n.contains(PODA), "{n}"),
            outra => panic!("{outra:?}"),
        }
        assert!(e.simplificou && e.sujo);
        assert_eq!(e.avisos, 0);
        // Teste vermelho depois da simplificação: volta o aviso dos testes, não a nota.
        e.registrar(TESTES, false, true, false, Some(false));
        match decidir(&cfg, &mut e, true, true) {
            Decisao::Continuar(n) => assert!(n.contains("os testes falharam"), "{n}"),
            outra => panic!("{outra:?}"),
        }
        // Testes verdes de novo depois da simplificação: agora encerra.
        e.registrar(TESTES, false, true, false, Some(true));
        assert_eq!(decidir(&cfg, &mut e, true, true), Decisao::Encerrar);
    }

    #[test]
    fn simplificacao_so_quando_pode_e_ligada() {
        let desligada = Config {
            simplificar: false,
            podar_testes: false,
            ..Config::default()
        };
        for (cfg, pode) in [(Config::default(), false), (desligada, true)] {
            let mut e = mudou();
            e.registrar(TESTES, false, true, false, Some(true));
            assert_eq!(decidir(&cfg, &mut e, true, pode), Decisao::Encerrar);
            assert!(!e.simplificou);
        }
        // Teste vermelho: o aviso é o dos testes, não o da simplificação.
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(false));
        match decidir(&Config::default(), &mut e, true, true) {
            Decisao::Continuar(n) => assert!(n.contains("os testes falharam"), "{n}"),
            outra => panic!("{outra:?}"),
        }
        assert!(!e.simplificou);
    }

    #[test]
    fn regras_de_simplicidade_so_para_bot_de_codigo() {
        let cfg = Config::default();
        assert!(regras_de_simplicidade(&cfg, true, true));
        assert!(!regras_de_simplicidade(&cfg, true, false));
        assert!(!regras_de_simplicidade(&cfg, false, true));
        let desligada = Config {
            simplificar: false,
            podar_testes: false,
            ..cfg
        };
        assert!(!regras_de_simplicidade(&desligada, true, true));
        assert!(REGRAS_SIMPLICIDADE.starts_with(MARCA_SIMPLICIDADE));
    }

    #[test]
    fn arremate_so_com_poda() {
        let cfg = Config {
            simplificar: false,
            ..Config::default()
        };
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        match decidir(&cfg, &mut e, true, true) {
            Decisao::Continuar(n) => assert!(n.contains(PODA) && !n.contains(SIMPLIFICADOR), "{n}"),
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn delegou_simplificador_detecta_o_perfil() {
        let s = serde_json::json!({"perfil": SIMPLIFICADOR, "tarefa": "x"});
        let r = serde_json::json!({"perfil": "revisor-codigo", "tarefa": "x"});
        assert!(delegou_simplificador("agente.delegar", &s));
        assert!(!delegou_simplificador("agente.delegar", &r));
        assert!(!delegou_simplificador("arquivos.escrever", &s));
        let citado = serde_json::json!({"perfil": "revisor-codigo", "tarefa": SIMPLIFICADOR});
        assert!(!delegou_simplificador("agente.delegar", &citado));
    }
}
