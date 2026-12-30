//! Troca, no registro de um bot, as ferramentas que têm de agir no editor da pessoa e não na
//! pasta do gateway. Quem chama continua passando pela aprovação, pelo egress e pelo rastro.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use zylos_agente::PonteEditor;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::{casa_padrao, SecaoAprovacao};

use super::ponte::{Endereco, Pontes};

/// Onde e como a conversa do editor age.
pub(crate) struct NoEditor<'a> {
    pub(crate) pontes: &'a Pontes,
    pub(crate) endereco: Endereco,
    pub(crate) uso: &'a PonteEditor,
    /// `[ferramentas] negadas` do bot.
    pub(crate) negadas: &'a [String],
    /// Bot ou conversa que não escreve.
    pub(crate) so_leitura: bool,
    /// O bot já trabalha (pasta fixa) na mesma pasta que o editor abriu.
    pub(crate) mesma_pasta: bool,
}

/// Prefixos das ferramentas que agem na pasta do gateway, não na do editor.
const PREFIXOS_GATEWAY: &[&str] = &[
    "arquivos.",
    "git.",
    "testes.",
    "codigo.",
    "github.abrir_pr",
    "previa.",
    "servico.",
    "planilha.",
    "dados.",
    "multimodal.",
    "documentos.ler_",
    "video.",
    "gravacao.",
];

/// As cinco ferramentas de arquivo que a ponte substitui.
const ARQUIVOS: [&str; 5] = [
    "arquivos.ler",
    "arquivos.listar",
    "arquivos.escrever",
    "arquivos.editar",
    "arquivos.procurar",
];

const EXECUTAR: &str = "codigo.executar";
const FRASE_ARQUIVOS: &str =
    " Age nos arquivos abertos no editor da pessoa (caminhos relativos à pasta do editor).";

impl NoEditor<'_> {
    pub(crate) fn aplicar(
        self,
        mut ferramentas: Registro,
        aprovacao: &mut SecaoAprovacao,
    ) -> Registro {
        let mut trocas = vec![];
        if self.uso.arquivos {
            trocas = self.trocas_da_pasta(&ferramentas);
            // As que agem na pasta do gateway saem antes de as do editor entrarem.
            ferramentas = ferramentas.filtrar(|nome| {
                let na_pasta = PREFIXOS_GATEWAY.iter().any(|p| nome.starts_with(p));
                let do_editor = ARQUIVOS.contains(&nome) || nome == EXECUTAR;
                !do_editor && (self.mesma_pasta || !na_pasta)
            });
        }
        if !self.so_leitura {
            trocas.extend(self.do_mcp());
        }
        for perfil in trocas {
            let nome = perfil.nome.clone();
            // São os arquivos e a máquina de verdade da pessoa.
            let pede = perfil.efeito == Efeito::EscritaLocal || nome == EXECUTAR;
            let troca = NaPonte {
                perfil,
                pontes: self.pontes.clone(),
                endereco: self.endereco.clone(),
            };
            if let Err(erro) = ferramentas.registrar_arc(Arc::new(troca)) {
                tracing::warn!(%nome, %erro, "ferramenta do editor recusada");
                continue;
            }
            if pede && !aprovacao.sempre.contains(&nome) {
                aprovacao.sempre.push(nome);
            }
        }
        ferramentas
    }

    /// Os arquivos e o comando que o bot já tem, agora no editor.
    fn trocas_da_pasta(&self, ferramentas: &Registro) -> Vec<Perfil> {
        let mut trocas: Vec<Perfil> = ARQUIVOS
            .iter()
            .filter_map(|nome| ferramentas.perfil(nome))
            .filter(|p| !self.so_leitura || p.efeito == Efeito::Leitura)
            .cloned()
            .map(|mut p| {
                p.descricao.push_str(FRASE_ARQUIVOS);
                p
            })
            .collect();
        if self.uso.terminal && !self.so_leitura && ferramentas.perfil(EXECUTAR).is_some() {
            trocas.push(perfil_codigo(self.uso));
        }
        trocas
    }

    /// As dos servidores MCP que a pessoa ligou no editor. Entram mesmo fora das permitidas do
    /// bot, porque quem as trouxe foi a pessoa; as negadas continuam negadas.
    fn do_mcp(&self) -> Vec<Perfil> {
        let anunciadas = self
            .pontes
            .anuncio(&self.endereco)
            .map(|a| a.mcp)
            .unwrap_or_default();
        anunciadas
            .into_iter()
            .filter(|f| !self.negadas.iter().any(|p| casa_padrao(p, &f.nome)))
            .map(|f| {
                Perfil::novo(f.nome, f.descricao, f.esquema, Efeito::EscritaExterna)
                    .com_envio_para_fora(true)
                    .que_usa_outro_processo()
                    .com_conteudo_externo()
                    .com_tempo_limite(Duration::from_secs(300))
            })
            .collect()
    }
}

fn perfil_codigo(uso: &PonteEditor) -> Perfil {
    let sistema = if uso.sistema.is_empty() {
        "sistema não informado"
    } else {
        uso.sistema.as_str()
    };
    let linguagem = if uso.sistema == "windows" {
        "powershell"
    } else {
        "bash"
    };
    let descricao = format!(
        "Roda um comando no terminal do editor, na máquina da pessoa, sem isolamento, com a rede \
         e as permissões dela, na pasta aberta no editor. Serve para git, compilar e testar. Cada \
         chamada pede aprovação. Sistema: {sistema}; prefira {linguagem}."
    );
    let esquema = json!({
        "type": "object",
        "properties": {
            "linguagem": {
                "type": "string",
                "enum": ["bash", "powershell", "python", "javascript"]
            },
            "codigo": {
                "type": "string",
                "minLength": 1,
                "maxLength": 200000
            },
            "tempo_limite_s": {
                "type": "integer",
                "minimum": 1,
                "maximum": 600
            }
        },
        "required": ["linguagem", "codigo"],
        "additionalProperties": false
    });
    Perfil::novo(EXECUTAR, descricao, esquema, Efeito::EscritaExterna)
        .com_envio_para_fora(true)
        .que_roda_codigo()
        .com_aprovacao_obrigatoria(true)
        .com_tempo_limite(Duration::from_secs(630))
}

/// Ferramenta que delega a chamada à ponte do editor.
struct NaPonte {
    perfil: Perfil,
    pontes: Pontes,
    endereco: Endereco,
}

#[async_trait::async_trait]
impl Ferramenta for NaPonte {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.pontes
            .chamar(&self.endereco, &self.perfil.nome, argumentos, &ctx.cancelar)
            .await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_ferramentas::editor::{Anuncio, FerramentaMcp};

    const ID: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90";

    fn perfil_falso(nome: &str, efeito: Efeito) -> Perfil {
        Perfil::novo(
            nome,
            format!("falsa {nome}"),
            json!({"type": "object"}),
            efeito,
        )
    }

    struct Falsa {
        perfil: Perfil,
    }

    #[async_trait::async_trait]
    impl Ferramenta for Falsa {
        fn perfil(&self) -> &Perfil {
            &self.perfil
        }

        async fn executar(
            &self,
            _argumentos: Value,
            _ctx: &Contexto,
        ) -> Result<Saida, ErroFerramenta> {
            Ok(Saida::texto("local"))
        }
    }

    fn registro_base() -> Registro {
        let mut registro = Registro::novo();
        for nome in [
            "arquivos.ler",
            "arquivos.listar",
            "arquivos.escrever",
            "arquivos.editar",
            "arquivos.procurar",
            "git.status",
            "codigo.executar",
        ] {
            let efeito = if nome == "arquivos.ler"
                || nome == "arquivos.listar"
                || nome == "arquivos.procurar"
            {
                Efeito::Leitura
            } else {
                Efeito::EscritaLocal
            };
            let _ = registro.registrar_arc(Arc::new(Falsa {
                perfil: perfil_falso(nome, efeito),
            }));
        }
        registro
    }

    fn uso(arquivos: bool, terminal: bool) -> PonteEditor {
        PonteEditor {
            ponte: ID.to_string(),
            arquivos,
            terminal,
            sistema: "linux".to_string(),
            pasta: "/tmp/pasta".to_string(),
            mesma_maquina: false,
        }
    }

    fn endereco() -> Endereco {
        Endereco {
            tenant: "t".to_string(),
            dono: "d".to_string(),
            ponte: ID.to_string(),
        }
    }

    fn aplicar(
        registro: Registro,
        pontes: &Pontes,
        uso: &PonteEditor,
        negadas: &[String],
        so_leitura: bool,
        mesma_pasta: bool,
    ) -> (Registro, SecaoAprovacao) {
        let mut aprovacao = SecaoAprovacao::default();
        let aplicado = NoEditor {
            pontes,
            endereco: endereco(),
            uso,
            negadas,
            so_leitura,
            mesma_pasta,
        }
        .aplicar(registro, &mut aprovacao);
        (aplicado, aprovacao)
    }

    #[test]
    fn troca_as_cinco_e_remove_git_status() {
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &[], false, false);
        assert!(registro.perfil("git.status").is_none());
        for nome in ARQUIVOS {
            let perfil = registro.perfil(nome).expect("deveria ter a ferramenta");
            assert!(
                perfil.descricao.ends_with(
                    " Age nos arquivos abertos no editor da pessoa (caminhos relativos à pasta do editor)."
                ),
                "descrição de {nome} sem a frase nova"
            );
        }
    }

    #[test]
    fn mesma_pasta_mantem_git_status() {
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &[], false, true);
        assert!(registro.perfil("git.status").is_some());
    }

    #[test]
    fn escrever_e_editar_entram_uma_vez_em_sempre() {
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, aprovacao) = aplicar(registro_base(), &pontes, &u, &[], false, false);
        assert_eq!(
            aprovacao
                .sempre
                .iter()
                .filter(|n| *n == "arquivos.escrever")
                .count(),
            1
        );
        assert_eq!(
            aprovacao
                .sempre
                .iter()
                .filter(|n| *n == "arquivos.editar")
                .count(),
            1
        );
        assert!(registro.perfil("arquivos.escrever").is_some());
    }

    #[test]
    fn codigo_executar_vira_escrita_externa_com_aprovacao() {
        let pontes = Pontes::default();
        let u = uso(true, true);
        let (registro, aprovacao) = aplicar(registro_base(), &pontes, &u, &[], false, false);
        let perfil = registro
            .perfil("codigo.executar")
            .expect("deveria ter codigo.executar");
        assert_eq!(perfil.efeito, Efeito::EscritaExterna);
        assert!(perfil.aprovacao_obrigatoria);
        assert_eq!(
            aprovacao
                .sempre
                .iter()
                .filter(|n| *n == "codigo.executar")
                .count(),
            1
        );
    }

    #[test]
    fn codigo_executar_some_sem_terminal() {
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &[], false, false);
        assert!(registro.perfil("codigo.executar").is_none());
    }

    #[test]
    fn bot_sem_escrever_nao_a_ganha() {
        let mut registro = Registro::novo();
        let _ = registro.registrar_arc(Arc::new(Falsa {
            perfil: perfil_falso("arquivos.ler", Efeito::Leitura),
        }));
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, _) = aplicar(registro, &pontes, &u, &[], false, false);
        assert!(registro.perfil("arquivos.escrever").is_none());
        assert!(registro.perfil("arquivos.ler").is_some());
    }

    #[test]
    fn mcp_anunciada_entra_e_negada_nao() {
        let pontes = Pontes::default();
        pontes
            .anunciar(
                &endereco(),
                Anuncio {
                    editor: "zed".to_string(),
                    sistema: "linux".to_string(),
                    pasta: "/tmp/pasta".to_string(),
                    arquivos: true,
                    mcp: vec![
                        FerramentaMcp {
                            nome: "mcp.editor_x.buscar".to_string(),
                            descricao: "busca".to_string(),
                            esquema: json!({"type": "object"}),
                        },
                        FerramentaMcp {
                            nome: "mcp.editor_y.buscar".to_string(),
                            descricao: "busca".to_string(),
                            esquema: json!({"type": "object"}),
                        },
                    ],
                    ..Default::default()
                },
            )
            .unwrap();
        let u = uso(true, false);
        let negadas = vec!["mcp.editor_x.*".to_string()];
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &negadas, false, false);
        assert!(registro.perfil("mcp.editor_x.buscar").is_none());
        assert!(registro.perfil("mcp.editor_y.buscar").is_some());
    }

    #[test]
    fn so_leitura_deixa_so_ler_listar_e_procurar() {
        let pontes = Pontes::default();
        let u = uso(true, true);
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &[], true, false);
        assert!(registro.perfil("arquivos.ler").is_some());
        assert!(registro.perfil("arquivos.listar").is_some());
        assert!(registro.perfil("arquivos.procurar").is_some());
        assert!(registro.perfil("arquivos.escrever").is_none());
        assert!(registro.perfil("arquivos.editar").is_none());
        assert!(registro.perfil("codigo.executar").is_none());
        assert!(registro.perfil("git.status").is_none());
    }

    #[tokio::test]
    async fn ponte_desligada_chamar_ler_da_erro() {
        let pontes = Pontes::default();
        let u = uso(true, false);
        let (registro, _) = aplicar(registro_base(), &pontes, &u, &[], false, false);
        let ctx = Contexto::default();
        let resultado = registro.chamar("arquivos.ler", json!({}), &ctx).await;
        assert!(resultado.is_err());
    }
}
