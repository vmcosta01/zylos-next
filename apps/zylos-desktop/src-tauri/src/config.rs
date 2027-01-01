//! Configuração do desktop e caminhos no disco.
//!
//! Fica em `<dados>/desktop.json`, onde `<dados>` é `%APPDATA%\Zylos` no Windows,
//! `~/Library/Application Support/Zylos` no macOS e `~/.local/share/Zylos` no Linux
//! (ou `ZYLOS_DESKTOP_DADOS`, usado pelos testes).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Porta inicial da busca por uma porta livre para o gateway embutido.
pub const PORTA_INICIAL: u16 = 3917;

/// Gateway que já roda fora do desktop (daemon do F20, servidor, outro computador).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayRemoto {
    /// URL base, por exemplo `http://127.0.0.1:3000` ou `https://gw.empresa.com`.
    pub url: String,
    /// Token pessoal (F16.6) para o gateway remoto. `None` em gateway local sem login.
    #[serde(default)]
    pub token: Option<String>,
}

/// Preferências do desktop que sobrevivem a reinícios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigDesktop {
    /// Porta do gateway embutido, escolhida na primeira partida e mantida depois.
    pub porta: Option<u16>,
    /// Conectar a este gateway em vez de subir o embutido.
    pub gateway_remoto: Option<GatewayRemoto>,
    /// Se um gateway do zylos já está rodando nesta máquina (`gateway.json` da pasta de dados),
    /// usar esse em vez de subir outro.
    pub usar_gateway_existente: bool,
    /// Fechar a janela só esconde (o app continua na bandeja). Sair é pelo menu da bandeja ou `Ctrl+Q`.
    pub fechar_esconde: bool,
    /// Que notificações mostrar.
    pub notificacoes: crate::notificacoes::PrefNotificacoes,
    /// Atalho global da pergunta rápida (por exemplo `CmdOrCtrl+Shift+Space`). Vazio desliga.
    pub atalho_pergunta: String,
    /// Nomes das chaves guardadas no cofre do sistema (os valores ficam só no cofre).
    pub chaves_no_cofre: Vec<String>,
    /// Bots ligados a pastas reais do computador (19.B8).
    pub pastas_ligadas: Vec<crate::pastas::PastaLigada>,
    /// Endereço do SearXNG para a busca na web (vira `ZYLOS_SEARXNG_URL` no gateway embutido).
    /// `None` = o padrão do gateway (`http://127.0.0.1:8888`).
    pub searxng_url: Option<String>,
    /// Procurar versões novas na partida e a cada 6 horas (19.E1).
    pub procurar_atualizacoes: bool,
    /// Canal das atualizações.
    pub canal_atualizacao: CanalAtualizacao,
    /// Controle do computador pelo agente (19.G), desligado de fábrica.
    pub controle_computador: crate::computador::regras::ControleComputador,
    /// "Permitir acesso do celular" (F29): liga a porta do celular no gateway embutido
    /// (`ZYLOS_CELULAR=1`, porta 3918). Desligado de fábrica.
    pub celular: bool,
    /// "Usar fora de casa" (32.12): liga o túnel QUIC do celular (`ZYLOS_CELULAR_FORA=1`).
    /// Só vale com `celular` ligado. Desligado de fábrica.
    pub celular_fora: bool,
}

/// Canal das atualizações: o estável recebe só as versões finais; o beta recebe também as
/// versões de teste (`v1.2.0-beta.1`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CanalAtualizacao {
    #[default]
    Estavel,
    Beta,
}

impl Default for ConfigDesktop {
    fn default() -> Self {
        Self {
            porta: None,
            gateway_remoto: None,
            usar_gateway_existente: true,
            fechar_esconde: true,
            notificacoes: Default::default(),
            atalho_pergunta: crate::atalhos::ATALHO_PADRAO.into(),
            chaves_no_cofre: Vec::new(),
            pastas_ligadas: Vec::new(),
            searxng_url: None,
            procurar_atualizacoes: true,
            canal_atualizacao: CanalAtualizacao::Estavel,
            controle_computador: Default::default(),
            celular: false,
            celular_fora: false,
        }
    }
}

impl ConfigDesktop {
    /// Lê a configuração. Arquivo ausente ou ilegível vira o padrão (e o erro vai para o log).
    pub fn carregar(arquivo: &Path) -> Self {
        match std::fs::read_to_string(arquivo) {
            Ok(txt) => serde_json::from_str(&txt).unwrap_or_else(|e| {
                tracing::warn!(
                    "configuração do desktop ilegível em {}: {e}; usando o padrão",
                    arquivo.display()
                );
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Grava de forma atômica (arquivo temporário + rename), para não deixar JSON pela metade.
    pub fn salvar(&self, arquivo: &Path) -> std::io::Result<()> {
        if let Some(pai) = arquivo.parent() {
            std::fs::create_dir_all(pai)?;
        }
        let tmp = arquivo.with_extension("json.tmp");
        let txt = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&tmp, txt)?;
        std::fs::rename(&tmp, arquivo)
    }
}

/// Onde o desktop guarda as coisas.
#[derive(Debug, Clone)]
pub struct Caminhos {
    /// Pasta padrão do sistema; quando os dados foram movidos (19.C2), guarda só o endereço deles.
    pub base: PathBuf,
    /// Pasta de dados (o gateway embutido roda com ela como diretório de trabalho).
    pub dados: PathBuf,
    /// `desktop.json`.
    pub config: PathBuf,
    /// Logs do desktop e do gateway.
    pub logs: PathBuf,
}

impl Caminhos {
    pub fn em(dados: PathBuf) -> Self {
        Self {
            base: dados.clone(),
            config: dados.join("desktop.json"),
            logs: dados.join("logs"),
            dados,
        }
    }

    /// Caminhos padrão do sistema.
    /// Caminhos padrão do sistema, seguindo o `pasta-de-dados.txt` da base se os dados foram
    /// movidos.
    pub fn padrao() -> Self {
        let base = std::env::var_os("ZYLOS_DESKTOP_DADOS")
            .map(PathBuf::from)
            .or_else(|| dirs::data_dir().map(|d| d.join("Zylos")))
            .unwrap_or_else(|| PathBuf::from(".zylos-desktop"));
        Self {
            base: base.clone(),
            ..Self::em(crate::mover::resolver(&base))
        }
    }

    pub fn criar(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dados)?;
        std::fs::create_dir_all(&self.logs)
    }
}

/// `gateway.json` (em `ZYLOS_DADOS` ou `~/.zylos`), escrito por um gateway que roda como serviço (F20).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GatewayAnunciado {
    pub porta: u16,
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub host: Option<String>,
}

impl GatewayAnunciado {
    pub fn arquivo_padrao() -> Option<PathBuf> {
        // Mesma regra de `zylos_contrato::gateway::env::arquivo_anuncio`.
        crate::pastas::casa().map(|d| d.join("gateway.json"))
    }

    pub fn ler(arquivo: &Path) -> Option<Self> {
        let txt = std::fs::read_to_string(arquivo).ok()?;
        serde_json::from_str(&txt).ok()
    }

    /// URL do gateway anunciado. Só aceita host desta máquina.
    pub fn url(&self) -> Option<String> {
        let host = self.host.as_deref().unwrap_or("127.0.0.1");
        matches!(host, "127.0.0.1" | "localhost" | "::1")
            .then(|| format!("http://127.0.0.1:{}", self.porta))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_ida_e_volta_e_padrao_quando_falta() {
        let dir = tempfile::tempdir().unwrap();
        let arq = dir.path().join("sub").join("desktop.json");
        assert_eq!(ConfigDesktop::carregar(&arq), ConfigDesktop::default());

        let cfg = ConfigDesktop {
            porta: Some(3920),
            gateway_remoto: Some(GatewayRemoto {
                url: "http://10.0.0.2:3000".into(),
                token: Some("t".into()),
            }),
            usar_gateway_existente: false,
            fechar_esconde: false,
            notificacoes: crate::notificacoes::PrefNotificacoes {
                nao_perturbe: true,
                ..Default::default()
            },
            atalho_pergunta: "Alt+Space".into(),
            chaves_no_cofre: vec!["OPENAI_API_KEY".into()],
            pastas_ligadas: vec![crate::pastas::PastaLigada {
                bot: "dev".into(),
                caminho: "/projetos/app".into(),
                escrita: false,
            }],
            searxng_url: Some("http://127.0.0.1:8080".into()),
            procurar_atualizacoes: false,
            canal_atualizacao: CanalAtualizacao::Beta,
            controle_computador: crate::computador::regras::ControleComputador {
                ligado: true,
                apps_por_bot: [("escritor".to_string(), vec!["notepad".to_string()])].into(),
                titulos_bloqueados: vec!["senha".into()],
                prazo_min: 15,
                computador_inteiro: vec!["faz-tudo".into()],
                pastas_por_bot: [(
                    "escritor".to_string(),
                    vec![crate::computador::arquivos_pc::PastaDoPc {
                        caminho: "/projetos/textos".into(),
                        escrita: true,
                    }],
                )]
                .into(),
                guardar_imagens_dias: Some(30),
                imagens_escolhidas: true,
            },
            celular: true,
            celular_fora: true,
        };
        cfg.salvar(&arq).unwrap();
        assert_eq!(ConfigDesktop::carregar(&arq), cfg);
        assert!(!arq.with_extension("json.tmp").exists());
    }

    #[test]
    fn config_ilegivel_vira_padrao_e_campos_novos_tem_padrao() {
        let dir = tempfile::tempdir().unwrap();
        let arq = dir.path().join("desktop.json");
        std::fs::write(&arq, "{ quebrado").unwrap();
        assert_eq!(ConfigDesktop::carregar(&arq), ConfigDesktop::default());
        std::fs::write(&arq, r#"{"porta": 4000}"#).unwrap();
        let c = ConfigDesktop::carregar(&arq);
        assert_eq!(c.porta, Some(4000));
        assert!(c.fechar_esconde);
        // Configuração antiga (sem o campo) continua lendo, desligada.
        assert!(!c.celular_fora);
    }

    #[test]
    fn gateway_anunciado_so_aceita_host_local() {
        let g: GatewayAnunciado = serde_json::from_str(r#"{"porta": 3001, "pid": 9}"#).unwrap();
        assert_eq!(g.url().as_deref(), Some("http://127.0.0.1:3001"));
        let fora: GatewayAnunciado =
            serde_json::from_str(r#"{"porta": 3001, "host": "evil.example"}"#).unwrap();
        assert_eq!(fora.url(), None);
    }

    #[test]
    fn le_o_gateway_json_que_o_servico_escreve() {
        // Formato exato do zylos-daemon (F20.1): campos a mais são ignorados.
        let dir = tempfile::tempdir().unwrap();
        let arq = dir.path().join("gateway.json");
        std::fs::write(
            &arq,
            r#"{"porta":3917,"pid":4242,"host":"127.0.0.1","versao":"1.0.0","iniciado_em":"2026-12-02T18:00:00Z","dono":"zylos-daemon"}"#,
        )
        .unwrap();
        let g = GatewayAnunciado::ler(&arq).unwrap();
        assert_eq!(g.pid, Some(4242));
        assert_eq!(g.url().as_deref(), Some("http://127.0.0.1:3917"));
    }
}
