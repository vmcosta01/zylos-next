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
//! ```
//!
//! `testar` só vale quando o bot tem `testes.rodar` entre as ferramentas.

/// Nome da ferramenta que compila e testa o projeto.
pub const TESTES: &str = "testes.rodar";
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

/// Grupos que escrevem só no controle de versão ou no GitHub, não no conteúdo testado.
const NAO_MUDAM_CONTEUDO: &[&str] = &["git", "prs", "testes"];

/// Como [`escreve`], mas também conta qualquer ferramenta com efeito `escrita_local` (plugins,
/// MCP, ferramentas novas) fora dos grupos de versão (`git.*`, `prs.*`) e dos próprios testes.
pub fn escreve_ferramenta(nome: &str, efeito: Option<zylos_ferramentas::Efeito>) -> bool {
    let grupo = nome.split('.').next().unwrap_or(nome);
    escreve(nome)
        || (efeito == Some(zylos_ferramentas::Efeito::EscritaLocal)
            && !NAO_MUDAM_CONTEUDO.contains(&grupo))
}

/// Quantas vezes a regra devolve o trabalho ao modelo antes de falhar a execução.
pub const MAX_AVISOS: u32 = 3;

/// Configuração da verificação (seção `[encerrar]` do `bot.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub testar: bool,
    pub exigir_mudanca: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            testar: true,
            exigir_mudanca: false,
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

/// Decide se o agente pode encerrar. `tem_testes`: o bot tem `testes.rodar`.
pub fn decidir(cfg: &Config, estado: &mut Estado, tem_testes: bool) -> Decisao {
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
        assert_eq!(decidir(&Config::default(), &mut e, true), Decisao::Encerrar);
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
        assert!(!escreve_ferramenta("busca.web", Some(Efeito::Rede)));
        assert!(escreve_ferramenta("arquivos.escrever", None));
    }

    #[test]
    fn mudou_sem_teste_continua_e_depois_de_tres_avisos_falha() {
        let cfg = Config::default();
        let mut e = mudou();
        for _ in 0..MAX_AVISOS {
            assert!(matches!(decidir(&cfg, &mut e, true), Decisao::Continuar(_)));
        }
        match decidir(&cfg, &mut e, true) {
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
        assert_eq!(decidir(&Config::default(), &mut e, true), Decisao::Encerrar);
    }

    #[test]
    fn teste_que_falha_pede_de_novo_com_o_motivo() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(false));
        match decidir(&Config::default(), &mut e, true) {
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
        assert_eq!(decidir(&cfg, &mut e, true), Decisao::Encerrar);
        e.registrar(ESCREVE, true, true, false, None);
        assert!(matches!(decidir(&cfg, &mut e, true), Decisao::Continuar(_)));
    }

    #[test]
    fn negado_libera() {
        let mut e = mudou();
        e.registrar(TESTES, false, false, false, None);
        assert_eq!(decidir(&Config::default(), &mut e, true), Decisao::Encerrar);
    }

    #[test]
    fn exigir_mudanca_sem_mudanca_continua() {
        let cfg = Config {
            testar: false,
            exigir_mudanca: true,
        };
        match decidir(&cfg, &mut Estado::default(), false) {
            Decisao::Continuar(n) => assert!(n.contains("nenhum arquivo foi alterado")),
            outra => panic!("esperava Continuar, veio {outra:?}"),
        }
    }

    #[test]
    fn sem_a_ferramenta_ou_com_testar_desligado_libera() {
        let mut e = mudou();
        assert_eq!(
            decidir(&Config::default(), &mut e, false),
            Decisao::Encerrar
        );
        let cfg = Config {
            testar: false,
            exigir_mudanca: false,
        };
        assert_eq!(decidir(&cfg, &mut e, true), Decisao::Encerrar);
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
}
