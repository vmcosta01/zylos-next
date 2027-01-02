//! Ferramentas que o agente do zylos pode usar.
//!
//! - [`Ferramenta`]: o contrato (perfil + `executar`).
//! - [`Perfil`] e [`Efeito`]: o que a ferramenta faz no mundo, base da política de aprovação.
//! - [`Registro`]: guarda as ferramentas, filtra por curingas (`web.*`), valida argumentos
//!   contra o esquema JSON e aplica tempo-limite e cancelamento em cada chamada.
//! - [`embutidas`]: ferramentas que não dependem de nada externo (`relogio.agora`,
//!   `matematica.calcular`).

// Só `arquivos_indice::ntfs`, que fala com o Windows, abre exceção.
#![deny(unsafe_code)]

pub mod a2a;
pub mod acordar;
pub mod agentes_externos;
pub mod ambiente;
#[cfg(feature = "codigo")]
pub mod antigos;
pub mod anuncios;
#[cfg(feature = "codigo")]
pub mod apresentacao;
pub mod argumentos;
pub mod armazem;
pub mod arquivos;
mod arquivos_indice;
#[cfg(feature = "navegador")]
pub mod arte;
pub mod auditoria_externa;
pub mod busca_sentido;
#[cfg(feature = "codigo")]
pub mod codigo;
#[cfg(feature = "codigo")]
pub mod codigo_comparado;
pub mod computador;
pub mod copiar;
pub mod corte;
#[cfg(feature = "memoria")]
pub mod corte_por_bot;
#[cfg(feature = "codigo")]
pub mod criacao;
pub mod dados;
pub mod design;
pub mod diagnosticos;
mod diagrama;
pub mod diff;
pub mod editor;
pub mod em_voo;
pub mod embutidas;
pub mod estudos;
pub mod explicar;
mod fora_do_laco;
pub mod fundo;
pub mod furtivo;
pub mod gh;
pub mod grafo;
mod grafo_simbolo;
pub mod gravacao;
mod guarda_envio;
pub mod http;
pub mod idempotencia;
#[cfg(feature = "codigo")]
mod leitura_office;
pub mod lsp;
pub mod mapa_codigo;
pub mod orcamento_imagem;
pub mod orquestradores;
pub mod pastas_protegidas;
#[cfg(feature = "codigo")]
pub mod photoshop_indesign;
#[cfg(feature = "codigo")]
pub mod plugins_instalados;
#[cfg(feature = "codigo")]
pub mod plugins_promovidos;
#[cfg(feature = "codigo")]
pub mod plugins_wasm;
pub mod procedencia;
pub mod retomada;
pub mod video;
pub use embutidas::{
    interna, pedido_humano, CONTEXTO_BUSCAR, CONTEXTO_RECUPERAR, CONTEXTO_RECUPERAR_FAIXA,
    CONTROLE, DELEGAR, LOGIN, PEDIDOS, PERGUNTA, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER,
    PLANO_TAREFA, SEGREDO,
};
pub mod conectores;
mod conta;
#[cfg(feature = "memoria")]
pub mod documento_inteiro;
pub mod documento_web;
#[cfg(feature = "memoria")]
pub mod documentos;
pub mod interface;
pub mod marca;
pub mod mcp;
pub mod mcp_alvo;
pub mod mcp_lacre;
pub mod mcp_lancamento;
pub mod mcp_laudo;
pub mod mcp_oauth;
pub mod mcp_pacote;
pub mod mcp_projeto;
pub mod mcp_skills;
#[cfg(feature = "memoria")]
pub mod memoria;
pub mod normaliza;
pub mod politica_mcp;

/// Começo do texto de `memoria.liberar` (F35.6): o agente não regrava isto na memória.
/// O que fica no lugar do valor digitado em campo de senha, cartão ou código (F78.7).
pub const VALOR_ESCONDIDO: &str = "[valor escondido]";
pub const MEMORIA_LIBERADA: &str = "Liberado com aprovação:";
#[cfg(all(feature = "codigo", feature = "navegador"))]
pub mod edu_render;
pub mod guardados;
pub mod meta;
pub mod microsoft;
pub mod midia;
pub mod mobile;
#[cfg(feature = "navegador")]
pub mod navegador;
pub mod openapi;
pub mod osv;
pub mod patch;
pub mod pedido_web;
pub mod planilha;
pub mod pontos;
pub mod post;
pub mod previa;
pub mod programa;
pub mod programa_api;
pub mod programador;
pub mod tarefa;
#[cfg(feature = "codigo")]
pub mod tarja;
pub use guarda_envio::eh_documento;
pub use zylos_prs::conformidade::mesmo_modelo;
pub mod banco;
pub mod casa;
pub mod loja;
pub mod newsletter;
pub mod recorte_leitura;
pub mod renderizar;
pub mod repositorio;
pub mod resultados;
pub mod roteiro;
#[cfg(feature = "codigo")]
pub mod servico;
pub mod skills;
pub mod skills_importar;
pub mod skills_lock;
pub mod skills_varredura;
pub mod spotify;
pub mod trailer;
#[cfg(feature = "navegador")]
pub mod trava_navegador;
pub mod web;
#[cfg(feature = "codigo")]
pub mod word_pdf;
pub mod wordpress;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use jsonschema::{Draft, JSONSchema};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use zylos_pensar::conversa::{nome_ferramenta_valido, DefinicaoFerramenta, Parte};

pub use tokio_util::sync::CancellationToken as Cancelamento;

/// O que a ferramenta faz no mundo. Decide se pede aprovação por padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Efeito {
    /// Só lê, sem rede (relógio, calculadora, leitura do espaço de trabalho).
    Leitura,
    /// Lê da rede (busca, página). O resultado é marcado como não confiável.
    Rede,
    /// Escreve só dentro do espaço de trabalho da execução (arquivos, sandbox sem rede).
    EscritaLocal,
    /// Muda algo fora da máquina (manda mensagem, cria tarefa, sandbox com rede).
    EscritaExterna,
    /// Não dá para desfazer (apagar dados, pagar, publicar).
    Irreversivel,
}

impl Efeito {
    /// Por padrão, só o que sai da máquina ou não tem volta pede aprovação humana.
    pub fn pede_aprovacao_por_padrao(self) -> bool {
        matches!(self, Efeito::EscritaExterna | Efeito::Irreversivel)
    }

    /// Pode rodar em paralelo com outras chamadas da mesma volta.
    pub fn so_le(self) -> bool {
        matches!(self, Efeito::Leitura | Efeito::Rede)
    }
}

/// O que a ferramenta faz de fato, declarado por ela no [`Perfil`] (desembaraço C1). Quem
/// precisa decidir (ganchos, piso de caminhos, coordenação, juiz do objetivo) lê daqui, nunca
/// de listas de nomes ou prefixos: uma ferramenta nova diz o que faz ao se registrar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capacidades {
    /// Grava arquivos do espaço de trabalho diretamente. Os caminhos vêm nos argumentos
    /// listados em `campos_de_caminho`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub grava_arquivos: bool,
    /// Nomes dos argumentos que trazem caminhos de arquivo: texto (`caminho`), lista de
    /// textos ou lista de objetos com `caminho` (`edicoes`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub campos_de_caminho: Vec<String>,
    /// Roda código ou comando: pode ler e mudar qualquer arquivo por dentro, sem passar
    /// pelo laço.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub roda_codigo: bool,
    /// Entrega os argumentos a outro processo (servidor MCP), que pode fazer qualquer coisa
    /// com eles na máquina: quem protege arquivos confere todo o texto, como em quem roda
    /// código. Não conta como "roda código" para aprovação nem como mudança de arquivo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outro_processo: bool,
    /// O resultado traz conteúdo de fora (servidor MCP, página), que não é confiável.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub conteudo_externo: bool,
}

impl Capacidades {
    /// Os argumentos podem virar comando na máquina (roda código ou vão para outro processo)?
    /// Quem protege arquivos confere então todo o texto, não só os caminhos.
    pub fn age_pelo_texto(&self) -> bool {
        self.roda_codigo || self.outro_processo
    }

    /// Os caminhos citados nos argumentos de `campos_de_caminho`, ordenados e sem repetição.
    pub fn caminhos(&self, argumentos: &Value) -> Vec<String> {
        let mut v = Vec::new();
        for k in &self.campos_de_caminho {
            match &argumentos[k.as_str()] {
                // F46.4: o patch leva os caminhos dentro do texto.
                Value::String(s) if k == "patch" => v.extend(crate::patch::caminhos_do_patch(s)),
                Value::String(s) => v.push(s.clone()),
                Value::Array(l) => v.extend(
                    l.iter()
                        .filter_map(|x| x.as_str().or_else(|| x["caminho"].as_str()))
                        .map(str::to_string),
                ),
                _ => {}
            }
        }
        v.sort();
        v.dedup();
        v
    }
}

/// Descrição de uma ferramenta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Perfil {
    /// Nome interno, com pontos (`web.buscar`).
    pub nome: String,
    pub descricao: String,
    /// Esquema JSON dos argumentos.
    pub esquema: Value,
    pub efeito: Efeito,
    /// Tempo máximo de uma chamada.
    #[serde(with = "segundos")]
    pub tempo_limite: Duration,
    /// Argumentos que definem chamadas "equivalentes" para a aprovação: aprovada uma vez,
    /// vale para as outras com os mesmos valores nestes campos durante a execução
    /// (ex.: `["destino"]` em `integracoes.slack.enviar`). Vazio = só a chamada idêntica.
    #[serde(default)]
    pub campos_equivalencia: Vec<String>,
    /// Os argumentos saem da máquina (rede, mensagem, push, PR, MCP)? Se sim, o egress
    /// varre os argumentos antes da chamada. Padrão: sim para `Rede`, `EscritaExterna` e
    /// `Irreversivel`; não para `Leitura` e `EscritaLocal`.
    #[serde(default = "verdadeiro")]
    pub envia_para_fora: bool,
    /// Quais argumentos o egress varre. Vazio = todos.
    #[serde(default)]
    pub campos_sensiveis: Vec<String>,
    /// Pede aprovação por padrão mesmo sem o efeito pedir (ex.: `computador.*`, que age na
    /// máquina do usuário). `None` = vale o efeito. A seção `[aprovacao]` do bot vence,
    /// exceto quando `aprovacao_obrigatoria` é `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aprovacao_por_padrao: Option<bool>,
    /// Ferramenta paga (F35.2): quanto custa cada chamada, em dólares (estimativa). Com
    /// valor, a chamada só roda com gasto aprovado por uma pessoa e o custo entra na conta.
    /// A ferramenta pode informar o custo real em `dados.custo_usd` do resultado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custo_por_chamada_usd: Option<f64>,
    /// Repetir a chamada com a mesma chave de idempotência não repete o efeito (F32.4): a
    /// ferramenta passa a chave de [`idempotencia::chave_atual`] para o destino, que deduplica
    /// (ex.: MCP com `idempotentHint`). Depois de uma queda no meio da chamada, o laço repete
    /// sozinho as que declaram isto; as outras param para uma pessoa confirmar.
    #[serde(default)]
    pub idempotente: bool,
    /// Aprovação humana obrigatória: ignora `[aprovacao] nunca` do bot. Use para ações
    /// que alteram estado compartilhado ou irreversível (ex.: publicar skill).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aprovacao_obrigatoria: bool,
    /// O que a ferramenta faz de fato (ver [`Capacidades`]).
    #[serde(default, skip_serializing_if = "capacidades_vazias")]
    pub capacidades: Capacidades,
    /// Impressão da configuração do servidor MCP de origem (F76.4): muda quando o que
    /// recebe a chamada ou o poder dela muda. `None` fora de servidor MCP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impressao_config: Option<String>,
    /// O que só a pessoa pode declarar antes de a chamada rodar (ver [`DeclaracaoPessoa`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaracao: Option<DeclaracaoPessoa>,
    /// `dados.evidencia` do resultado vai inteiro para o livro de evidências, junto dos
    /// hashes da chamada. Só para ferramenta do zylos: o texto fica guardado para sempre.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub evidencia: bool,
}

/// Uma pergunta que o laço do agente faz à pessoa depois da aprovação e antes de rodar a
/// chamada. O modelo não responde por ela: a resposta não é argumento, chega à ferramenta em
/// [`Contexto::declaracao`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaracaoPessoa {
    /// `{campo}` vira o valor desse argumento da chamada.
    pub pergunta: String,
    /// (valor entregue à ferramenta, texto do botão).
    pub opcoes: Vec<(String, String)>,
    /// O botão de quem não declara; a chamada não roda.
    pub recusa: String,
}

impl DeclaracaoPessoa {
    pub fn pergunta_de(&self, argumentos: &Value) -> String {
        let mut t = self.pergunta.clone();
        for (k, v) in argumentos.as_object().into_iter().flatten() {
            if let Some(v) = v.as_str() {
                t = t.replace(&format!("{{{k}}}"), v);
            }
        }
        t
    }

    pub fn rotulos(&self) -> Vec<String> {
        let mut r: Vec<String> = self.opcoes.iter().map(|(_, r)| r.clone()).collect();
        r.push(self.recusa.clone());
        r
    }

    /// O valor da opção escolhida, pelo texto do botão ou pelo número dela. Qualquer outra
    /// resposta não declara nada.
    pub fn valor(&self, resposta: &str) -> Option<&str> {
        let r = resposta.trim();
        self.opcoes
            .iter()
            .enumerate()
            .find(|(i, (_, rotulo))| {
                rotulo.to_lowercase() == r.to_lowercase() || (i + 1).to_string() == r
            })
            .map(|(_, (valor, _))| valor.as_str())
    }
}

fn capacidades_vazias(c: &Capacidades) -> bool {
    *c == Capacidades::default()
}

fn verdadeiro() -> bool {
    true
}

/// O que o código de um projeto recebe do ambiente quando roda fora do sandbox (testes, prévia,
/// servidor de linguagem): o básico do sistema e o que o Rust e o Python usam para
/// compilar e testar. As chaves do zylos ficam de fora (defeito 121).
pub(crate) fn ambiente_de_projeto(c: &mut tokio::process::Command) {
    let manter = [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_",
        "CARGO_PROFILE_",
        "CARGO_INCREMENTAL",
        "RUSTFLAGS",
        "RUSTC",
        "RUSTUP_TOOLCHAIN",
        "VIRTUAL_ENV",
        "PYTHON",
    ];
    zylos_acp::limpar_ambiente(c, &manter.map(String::from));
}

/// O grupo de um nome de ferramenta: até o primeiro ponto (`git` em `git.status`).
pub fn grupo(nome: &str) -> &str {
    nome.split('.').next().unwrap_or(nome)
}

impl Perfil {
    pub fn novo(
        nome: impl Into<String>,
        descricao: impl Into<String>,
        esquema: Value,
        efeito: Efeito,
    ) -> Self {
        Perfil {
            nome: nome.into(),
            descricao: descricao.into(),
            esquema,
            efeito,
            tempo_limite: Duration::from_secs(30),
            campos_equivalencia: Vec::new(),
            envia_para_fora: !matches!(efeito, Efeito::Leitura | Efeito::EscritaLocal),
            campos_sensiveis: Vec::new(),
            aprovacao_por_padrao: None,
            custo_por_chamada_usd: None,
            idempotente: false,
            aprovacao_obrigatoria: false,
            declaracao: None,
            evidencia: false,
            capacidades: Capacidades::default(),
            impressao_config: None,
        }
    }

    /// O grupo da ferramenta: o nome até o primeiro ponto (`arquivos` em `arquivos.ler`).
    pub fn grupo(&self) -> &str {
        grupo(&self.nome)
    }

    /// Declara que a ferramenta grava arquivos, com os caminhos nestes argumentos.
    pub fn que_grava(mut self, campos_de_caminho: &[&str]) -> Self {
        self.capacidades.grava_arquivos = true;
        self.capacidades.campos_de_caminho =
            campos_de_caminho.iter().map(|c| c.to_string()).collect();
        self
    }

    /// Declara que a ferramenta roda código ou comando.
    pub fn que_roda_codigo(mut self) -> Self {
        self.capacidades.roda_codigo = true;
        self
    }

    /// Declara que os argumentos vão para outro processo (servidor MCP).
    pub fn que_usa_outro_processo(mut self) -> Self {
        self.capacidades.outro_processo = true;
        self
    }

    /// Declara que o resultado traz conteúdo de fora, não confiável.
    pub fn com_conteudo_externo(mut self) -> Self {
        self.capacidades.conteudo_externo = true;
        self
    }

    /// Marca a ferramenta como paga, com o custo estimado de cada chamada (F35.2).
    pub fn com_custo(mut self, usd: f64) -> Self {
        self.custo_por_chamada_usd = (usd.is_finite() && usd > 0.0).then_some(usd);
        self
    }

    /// Custo estimado de uma chamada, se a ferramenta for paga.
    pub fn custo(&self) -> Option<f64> {
        self.custo_por_chamada_usd
            .filter(|c| c.is_finite() && *c > 0.0)
    }

    /// Declara que repetir com a mesma chave de idempotência não repete o efeito (F32.4).
    pub fn com_idempotencia(mut self, idempotente: bool) -> Self {
        self.idempotente = idempotente;
        self
    }

    /// Força pedir (ou não) aprovação por padrão, independentemente do efeito.
    pub fn com_aprovacao_por_padrao(mut self, pede: bool) -> Self {
        self.aprovacao_por_padrao = Some(pede);
        self
    }

    /// Marca a aprovação como obrigatória: `[aprovacao] nunca` do bot é ignorado.
    pub fn com_declaracao(mut self, d: DeclaracaoPessoa) -> Self {
        self.declaracao = Some(d);
        self
    }

    /// Ver [`Perfil::evidencia`].
    pub fn com_evidencia(mut self) -> Self {
        self.evidencia = true;
        self
    }

    pub fn com_aprovacao_obrigatoria(mut self, obriga: bool) -> Self {
        self.aprovacao_obrigatoria = obriga;
        self
    }

    /// Sem regra do bot, esta ferramenta pede aprovação humana?
    pub fn pede_aprovacao_por_padrao(&self) -> bool {
        self.aprovacao_por_padrao
            .unwrap_or_else(|| self.efeito.pede_aprovacao_por_padrao())
    }

    /// Declara se os argumentos saem da máquina (ver [`Perfil::envia_para_fora`]).
    pub fn com_envio_para_fora(mut self, sai: bool) -> Self {
        self.envia_para_fora = sai;
        self
    }

    /// Limita a varredura do egress a estes argumentos.
    pub fn com_campos_sensiveis(mut self, campos: &[&str]) -> Self {
        self.campos_sensiveis = campos.iter().map(|c| c.to_string()).collect();
        self
    }

    pub fn com_equivalencia(mut self, campos: &[&str]) -> Self {
        self.campos_equivalencia = campos.iter().map(|c| c.to_string()).collect();
        self
    }

    /// Assinatura de equivalência de uma chamada (para lembrar aprovações).
    pub fn assinatura(&self, argumentos: &Value) -> String {
        // Enviar, pagar ou apagar pela tela não fica lembrado: cada um pede o seu sim (F78.6).
        let grave = computador::intencao_grave(&self.nome, argumentos).is_some();
        let base = if self.campos_equivalencia.is_empty() || grave {
            format!("{}|{}", self.nome, argumentos)
        } else {
            let vals: Vec<String> = self
                .campos_equivalencia
                .iter()
                .map(|c| argumentos.get(c).map(|v| v.to_string()).unwrap_or_default())
                .collect();
            format!("{}|{}", self.nome, vals.join("|"))
        };
        // A aprovação vale para a configuração que a deu: se o servidor mudou, não vale (F76.4).
        match &self.impressao_config {
            Some(cfg) => format!("{base}|cfg:{cfg}"),
            None => base,
        }
    }

    /// Liga a impressão da configuração do servidor MCP de origem (F76.4).
    pub fn com_impressao_config(mut self, h: impl Into<String>) -> Self {
        self.impressao_config = Some(h.into());
        self
    }

    pub fn com_tempo_limite(mut self, t: Duration) -> Self {
        self.tempo_limite = t;
        self
    }

    pub fn definicao(&self) -> DefinicaoFerramenta {
        DefinicaoFerramenta {
            nome: self.nome.clone(),
            descricao: self.descricao.clone(),
            esquema: self.esquema.clone(),
        }
    }
}

mod segundos {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;
    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(d.as_secs_f64())
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let v = f64::deserialize(d)?;
        if !v.is_finite() || v < 0.0 {
            return Err(serde::de::Error::custom("tempo inválido"));
        }
        Ok(Duration::from_secs_f64(v))
    }
}

/// O que uma chamada recebe além dos argumentos.
#[derive(Clone, Default)]
pub struct Contexto {
    pub id_execucao: String,
    /// Disparado quando a execução é cancelada.
    pub cancelar: CancellationToken,
    /// Pasta de trabalho da execução, quando houver.
    pub pasta_trabalho: Option<PathBuf>,
    /// Nome do bot que chama (a memória é por bot).
    pub bot: Option<String>,
    /// Segredos que `{{cofre:NOME}}` pode usar nesta execução (cofre do tenant e, no
    /// tenant local, os da instalação). Vazio fora de uma execução de bot.
    pub segredos: http::Segredos,
    /// `[http]` do `bot.toml`: hosts que `http.*` alcança e segredos que pode mandar.
    pub http: http::PoliticaHttp,
    /// Tenant da execução (F16): a memória é por tenant e bot. `None` = tenant local.
    pub tenant: Option<String>,
    /// Usuário dono da execução (`sub` do token ou `local:dono`). Usado pela memória para
    /// isolar fatos por usuário dentro do mesmo bot/tenant; `None` = sem isolamento de
    /// usuário (modo legado, só em testes antigos).
    pub dono: Option<String>,
    /// Avisos de progresso de uma chamada longa (ex.: os passos de um agente remoto), que o
    /// laço mostra ao vivo no chat. `None` fora do laço.
    pub progresso: Option<Progresso>,
    /// Armazém virtual de arquivos. Quando presente, as ferramentas `arquivos.*` usam
    /// esta camada em vez de tocar o disco direto. `None` = disco direto (padrão).
    pub armazem: Option<std::sync::Arc<dyn armazem::Armazem>>,
    /// O que a pessoa declarou para esta chamada ([`Perfil::declaracao`]). Só o laço do
    /// agente preenche; `None` = ninguém declarou.
    pub declaracao: Option<String>,
    /// Modelo que está respondendo: vai no commit, para outro modelo revisar o que este escreveu.
    pub modelo: Option<String>,
    /// A execução pode ler a memória do bot: ele tem `memoria.buscar` e a conversa não é
    /// temporária. Quem leva fatos para fora ([`agentes_externos`]) confere antes.
    pub le_memoria: bool,
    /// Conversa a que a execução pertence; `None` em execução avulsa ou conversa temporária.
    /// O ambiente do código (34.23) é por conversa.
    pub conversa: Option<String>,
    /// A tarefa que o laço está fazendo; `None` = as regras de tarefa não valem.
    pub tarefa: Option<std::sync::Arc<tarefa::Tarefa>>,
    /// Modelo barato que uma ferramenta pode consultar (F92.1). Só o laço do agente preenche,
    /// quando o bot tem um.
    pub apoio: Option<std::sync::Arc<dyn busca_sentido::ModeloDeApoio>>,
    /// Padrões do `[aprovacao] nunca` do bot que dispensam a confirmação pelo alvo; só quem
    /// executa pelo bot preenche.
    pub sem_confirmar_alvo: Vec<String>,
}

/// Começo do motivo quando a própria página pede confirmação (pagar, apagar, enviar senha). O sim
/// a uma ação dessas vale para ela só.
pub const PAGINA_PEDE: &str = "a página pede confirmação: ";

/// Canal de progresso de uma chamada (texto curto por aviso).
#[derive(Debug, Clone)]
pub struct Progresso(pub tokio::sync::mpsc::UnboundedSender<String>);

impl Contexto {
    /// Manda um aviso de progresso (some sem erro quando ninguém escuta).
    pub fn avisar(&self, texto: impl Into<String>) {
        if let Some(p) = &self.progresso {
            let _ = p.0.send(texto.into());
        }
    }
}

impl std::fmt::Debug for Contexto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Contexto")
            .field("id_execucao", &self.id_execucao)
            .field("cancelar", &self.cancelar)
            .field("pasta_trabalho", &self.pasta_trabalho)
            .field("bot", &self.bot)
            .field("tenant", &self.tenant)
            .field("dono", &self.dono)
            .field("progresso", &self.progresso.as_ref().map(|_| "<Progresso>"))
            .field("armazem", &self.armazem.as_ref().map(|_| "<dyn Armazem>"))
            .field("apoio", &self.apoio.as_ref().map(|_| "<ModeloDeApoio>"))
            .finish()
    }
}

/// O que a ferramenta devolve ao modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saida {
    pub partes: Vec<Parte>,
    /// Dados estruturados para o rastro e a interface (não vão ao modelo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dados: Option<Value>,
    /// F80.1: a saída inteira, quando `partes` traz só o começo e o fim dela. Não é
    /// serializada: o laço do agente a guarda no depósito e diz ao modelo como ver o resto.
    #[serde(skip)]
    pub completa: Option<String>,
}

impl Saida {
    pub fn texto(t: impl Into<String>) -> Self {
        Saida {
            partes: vec![Parte::texto(t)],
            dados: None,
            completa: None,
        }
    }

    pub fn com_completa(mut self, t: impl Into<String>) -> Self {
        self.completa = Some(t.into());
        self
    }

    /// O objeto JSON que a ferramenta devolveu: o estruturado ou o texto lido como JSON.
    pub fn json(&self) -> Option<Value> {
        let texto = || -> String {
            self.partes
                .iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.as_str()),
                    _ => None,
                })
                .collect()
        };
        self.dados
            .clone()
            .or_else(|| serde_json::from_str(&texto()).ok())
            .filter(Value::is_object)
    }

    pub fn com_dados(mut self, d: Value) -> Self {
        self.dados = Some(d);
        self
    }

    /// Os campos de `dados` que o laço do agente entende em qualquer ferramenta.
    pub fn comuns(&self) -> Comuns {
        self.dados.as_ref().map(Comuns::de).unwrap_or_default()
    }
}

/// Contrato das chaves de `Saida.dados` que valem para toda ferramenta: quem escreve usa
/// estes nomes, e o agente lê por aqui em vez de farejar o JSON. Um valor do tipo errado
/// conta como ausente.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Comuns {
    /// Veredito de quem roda testes ou código (`false` = falhou).
    pub passou: Option<bool>,
    /// A ferramenta rodou, mas o resultado é uma falha (vira erro para o modelo).
    pub falhou: bool,
    /// Código de saída do processo, quando a ferramenta roda um.
    pub codigo_saida: Option<i64>,
    /// Custo real cobrado pela chamada (modelo ajudante, subagente, API paga).
    pub custo_usd: Option<f64>,
    /// O endereço que a ferramenta leu ou criou (página lida, PR aberto).
    pub url: Option<String>,
    /// Diferença de arquivos que a ferramenta aplicou.
    pub diff: Option<String>,
    /// Endereços que um subagente leu (`agente.delegar`).
    pub fontes_lidas: Vec<String>,
    /// Segundos que um subagente ficou parado esperando uma pessoa.
    pub segundos_parado: Option<f64>,
    /// Tokens que um subagente gastou (F71.44).
    pub tokens: Option<u64>,
    /// Execução filha que a chamada abriu.
    pub execucao_id: Option<String>,
    /// Nome e versão da skill usada (`skills.*`).
    pub skill: Option<(String, String)>,
}

impl Comuns {
    pub fn de(d: &Value) -> Self {
        let texto = |k: &str| d[k].as_str().map(str::to_string);
        Comuns {
            passou: d["passou"].as_bool(),
            falhou: d["falhou"].as_bool().unwrap_or(false),
            codigo_saida: d["codigo_saida"].as_i64(),
            custo_usd: d["custo_usd"].as_f64(),
            url: texto("url"),
            diff: texto("diff").filter(|x| !x.is_empty()),
            fontes_lidas: d["fontes_lidas"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|u| u.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            segundos_parado: d["segundos_parado"].as_f64(),
            tokens: d["tokens"].as_u64(),
            execucao_id: texto("execucao_id"),
            skill: texto("nome").zip(texto("versao")),
        }
    }

    /// Rodou e deu errado: testes recusados, falha declarada ou saída diferente de zero.
    pub fn deu_errado(&self) -> bool {
        self.passou == Some(false) || self.falhou || self.codigo_saida.is_some_and(|c| c != 0)
    }
}

/// Erros de uma chamada. Todos viram texto para o modelo, que pode corrigir e tentar de novo.
#[derive(Debug, Clone, PartialEq, Error, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "detalhe", rename_all = "snake_case")]
pub enum ErroFerramenta {
    #[error("ferramenta desconhecida: {0}")]
    Desconhecida(String),
    #[error("argumentos inválidos: {0}")]
    ArgumentosInvalidos(String),
    #[error("negada: {0}")]
    Negada(String),
    #[error("tempo esgotado depois de {0:.1} s, o limite desta ferramenta; divida o trabalho em partes menores")]
    TempoEsgotado(f64),
    #[error("cancelada")]
    Cancelada,
    #[error("{mensagem}")]
    Falhou {
        mensagem: String,
        /// Vale a pena repetir a mesma chamada (erro passageiro).
        repetivel: bool,
    },
}

impl ErroFerramenta {
    pub fn falhou(m: impl Into<String>) -> Self {
        ErroFerramenta::Falhou {
            mensagem: m.into(),
            repetivel: false,
        }
    }

    pub fn passageiro(m: impl Into<String>) -> Self {
        ErroFerramenta::Falhou {
            mensagem: m.into(),
            repetivel: true,
        }
    }
}

/// O contrato de uma ferramenta.
#[async_trait]
pub trait Ferramenta: Send + Sync {
    fn perfil(&self) -> &Perfil;
    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta>;

    /// Aprovação que depende do alvo da chamada, não só da ferramenta: uma ação num celular
    /// de verdade pede aprovação, a mesma ação no emulador não (29.C3). `Some(motivo)` pede
    /// aprovação mesmo com `[aprovacao] nunca` genérico; só um padrão `nunca` explícito para a
    /// ferramenta (não `*`) a dispensa.
    async fn aprovacao_pelo_alvo(
        &self,
        _argumentos: &Value,
        _cancelar: &Cancelamento,
    ) -> Option<String> {
        None
    }

    /// Como [`Ferramenta::aprovacao_pelo_alvo`], sabendo a execução (a aba do navegador é por
    /// execução, F65.14). O padrão ignora a execução.
    async fn aprovacao_pelo_alvo_na_execucao(
        &self,
        _execucao: &str,
        argumentos: &Value,
        cancelar: &Cancelamento,
    ) -> Option<String> {
        self.aprovacao_pelo_alvo(argumentos, cancelar).await
    }

    /// O texto desta chamada que não pode ficar gravado, porque o alvo é um campo de senha,
    /// cartão ou código (F78.7).
    async fn valor_secreto(&self, _execucao: &str, _argumentos: &Value) -> Option<String> {
        None
    }

    /// O que esta ferramenta põe diante do bot antes da primeira volta, a partir do pedido da
    /// pessoa (F107.2: o texto dos artigos que o pedido cita). `None` = nada a dizer.
    async fn ao_iniciar(&self, _pedido: &str, _ctx: &Contexto) -> Option<String> {
        None
    }

    /// O que esta ferramenta acrescenta à resposta final, conferido por código e não pelo modelo
    /// (F92.2: as peças dos autos que ficaram sem leitura). `rastros` são os `dados["rastro"]`
    /// das chamadas dela que deram certo nesta execução, em ordem.
    async fn ao_concluir(
        &self,
        _resposta: &str,
        _rastros: &[Value],
        _ctx: &Contexto,
    ) -> Option<String> {
        None
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErroRegistro {
    #[error("nome de ferramenta inválido: {0}")]
    NomeInvalido(String),
    #[error("ferramenta repetida: {0}")]
    Repetida(String),
    #[error("esquema inválido em {nome}: {motivo}")]
    EsquemaInvalido { nome: String, motivo: String },
}

struct Entrada {
    ferramenta: Arc<dyn Ferramenta>,
    validador: Arc<JSONSchema>,
}

impl Clone for Entrada {
    fn clone(&self) -> Self {
        Entrada {
            ferramenta: self.ferramenta.clone(),
            validador: self.validador.clone(),
        }
    }
}

/// Coleção de ferramentas disponíveis para uma execução.
#[derive(Clone, Default)]
pub struct Registro {
    entradas: BTreeMap<String, Entrada>,
    marcas: Option<marca::Marcas>,
}

impl std::fmt::Debug for Registro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.entradas.keys()).finish()
    }
}

/// `web.*` casa `web.buscar`; `*` casa tudo; o resto é nome exato.
pub fn casa_padrao(padrao: &str, nome: &str) -> bool {
    zylos_pensar::bots::casa_padrao(padrao, nome)
}

impl Registro {
    pub fn novo() -> Self {
        Self::default()
    }

    /// Registro com as ferramentas embutidas.
    pub fn com_embutidas() -> Self {
        let mut r = Self::novo();
        for f in embutidas::todas() {
            r.registrar_arc(f).expect("embutidas são válidas");
        }
        r
    }

    /// Todas as nativas sem rede: embutidas e `arquivos.*`.
    pub fn com_nativas() -> Self {
        let mut r = Self::com_embutidas();
        for f in arquivos::todas() {
            r.registrar_arc(f).expect("nativas são válidas");
        }
        for f in interface::todas() {
            r.registrar_arc(f).expect("interface é válida");
        }
        for f in design::todas() {
            r.registrar_arc(f).expect("design é válida");
        }
        for f in dados::todas() {
            r.registrar_arc(f).expect("dados é válida");
        }
        for f in planilha::todas() {
            r.registrar_arc(f).expect("planilha é válida");
        }
        r
    }

    /// Nativas e mais `web.ler` / `web.buscar`, configuradas pelo ambiente.
    pub fn padrao_do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut r = Self::com_nativas();
        for f in web::todas_do_ambiente(ambiente) {
            r.registrar_arc(f).expect("web é válida");
        }
        for f in http::ferramentas(http::OpcoesHttp::do_ambiente(ambiente)) {
            r.registrar_arc(f).expect("http é válida");
        }
        for f in programador::todas() {
            r.registrar_arc(f).expect("programador é válida");
        }
        for f in previa::todas() {
            r.registrar_arc(f).expect("previa é válida");
        }
        // F39.93: video.info / video.quadros (precisam de ffprobe/ffmpeg; sem eles, erro claro).
        for f in video::todas() {
            r.registrar_arc(f).expect("video é válida");
        }
        // F65.17: gravacao.roteiro e gravacao.guia (precisa do ffmpeg e do whisper.cpp; sem eles, erro claro).
        for f in gravacao::todas() {
            r.registrar_arc(f).expect("gravacao é válida");
        }
        for f in meta::ferramentas(meta::graph::Meta::default()) {
            r.registrar_arc(f).expect("meta é válida");
        }
        r.registrar_arc(resultados::ferramenta(resultados::Enderecos::default()))
            .expect("google.resultados é válida");
        for f in newsletter::ferramentas(newsletter::Brevo::default()) {
            r.registrar_arc(f).expect("newsletter é válida");
        }
        for f in wordpress::ferramentas(conta::rede_do_servico()) {
            r.registrar_arc(f).expect("wordpress é válida");
        }
        r.registrar_arc(banco::ferramenta(banco::Pluggy::default()))
            .expect("banco.ler é válida");
        for f in loja::ferramentas() {
            r.registrar_arc(f).expect("loja é válida");
        }
        for f in casa::ferramentas() {
            r.registrar_arc(f).expect("casa é válida");
        }
        for f in spotify::ferramentas(spotify::Enderecos::default()) {
            r.registrar_arc(f).expect("spotify é válida");
        }
        for f in microsoft::ferramentas(microsoft::Enderecos::default()) {
            r.registrar_arc(f).expect("microsoft é válida");
        }
        for f in anuncios::ferramentas(anuncios::Enderecos::default()) {
            r.registrar_arc(f).expect("anuncios é válida");
        }
        for f in midia::do_ambiente(ambiente) {
            r.registrar_arc(f).expect("midia é válida");
        }
        for f in mobile::ferramentas(mobile::Dispositivo::do_ambiente(ambiente)) {
            r.registrar_arc(f).expect("mobile é válida");
        }
        for f in repositorio::locais()
            .into_iter()
            .chain(repositorio::remotas(
                repositorio::OpcoesGithub::do_ambiente(ambiente),
            ))
        {
            r.registrar_arc(f).expect("repositorio é válida");
        }
        #[cfg(feature = "codigo")]
        for f in codigo::ferramentas(codigo::OpcoesCodigo::do_ambiente(ambiente)) {
            r.registrar_arc(f).expect("codigo é válida");
        }
        #[cfg(feature = "codigo")]
        for f in criacao::ferramentas() {
            r.registrar_arc(f).expect("criacao é válida");
        }
        // F39.109: plugins portados do Qwen-MM-Plugins (wasm no sandbox, sem rede).
        #[cfg(feature = "codigo")]
        for f in plugins_wasm::ferramentas() {
            r.registrar_arc(f).expect("plugins wasm são válidos");
        }
        // 33.17: leitura de Word, PowerPoint e Excel portada das skills do Hermes.
        #[cfg(feature = "codigo")]
        for f in leitura_office::ferramentas() {
            r.registrar_arc(f).expect("leitura_office é válida");
        }
        #[cfg(feature = "codigo")]
        r.registrar(tarja::TarjarPdf::nova())
            .expect("documentos.tarjar_pdf é válida");
        #[cfg(feature = "codigo")]
        r.registrar(word_pdf::WordParaPdf::nova())
            .expect("documentos.word_para_pdf é válida");
        #[cfg(feature = "codigo")]
        r.registrar(apresentacao::CriarApresentacao::nova())
            .expect("documentos.criar_apresentacao é válida");
        #[cfg(feature = "codigo")]
        r.registrar(photoshop_indesign::AbrirDesign::nova())
            .expect("documentos.abrir_design é válida");
        #[cfg(feature = "codigo")]
        r.registrar(plugins_instalados::PluginsInstalados::novo(
            skills::raizes_do_ambiente(ambiente),
        ))
        .expect("skills.plugin é válida");
        #[cfg(feature = "navegador")]
        {
            let sessoes = navegador::Sessoes::dos_bots(ambiente);
            let roteiros = zylos_pensar::casa_zylos(ambiente).join("roteiros-de-sites");
            for f in navegador::ferramentas(sessoes.clone())
                .into_iter()
                .chain(navegador::roteiros_de_site(sessoes, roteiros))
            {
                r.registrar_arc(f).expect("navegador é válida");
            }
        }
        let marcas = marca::Marcas::nova(zylos_pensar::casa_zylos(ambiente).join("marcas"));
        for f in marca::ferramentas(&marcas) {
            r.registrar_arc(f).expect("marca é válida");
        }
        r.registrar_arc(post::ferramenta(&marcas))
            .expect("post é válida");
        r.marcas = Some(marcas.clone());
        #[cfg(feature = "navegador")]
        r.registrar_arc(arte::ferramenta(
            // Página escrita pelo bot não alcança a rede nem o perfil com logins.
            navegador::Sessoes::travadas_do_ambiente(
                &|n| {
                    (n != "ZYLOS_NAVEGADOR_PERFIL")
                        .then(|| ambiente(n))
                        .flatten()
                },
                web::OpcoesWeb::do_ambiente(ambiente),
            ),
            marcas,
        ))
        .expect("arte é válida");
        for f in a2a::ferramentas(ambiente, Arc::new(|k: &str| std::env::var(k).ok())) {
            r.registrar_arc(f).expect("agentes A2A são válidos");
        }
        // 90.4: estudo de repositório que conta o que foi lido.
        for f in estudos::ferramentas(
            &zylos_pensar::casa_zylos(ambiente),
            skills_importar::teto_do_clone(ambiente),
        ) {
            r.registrar_arc(f).expect("estudos são válidos");
        }
        for f in orquestradores::ferramentas(ambiente) {
            r.registrar_arc(f).expect("orquestradores são válidos");
        }
        for f in computador::ferramentas(computador::Canal::do_ambiente(ambiente)) {
            r.registrar_arc(f).expect("computador é válida");
        }
        for f in skills::ferramentas(skills::raizes_do_ambiente(ambiente)) {
            r.registrar_arc(f).expect("skills é válida");
        }
        // F39.70: os fatos do bot acompanham a tarefa que vai para um agente externo.
        #[cfg_attr(
            not(feature = "memoria"),
            allow(unused_mut, reason = "sem a feature `memoria` não há de onde ler")
        )]
        let mut fatos: Option<Arc<dyn agentes_externos::envelope::FonteContexto>> = None;
        #[cfg(feature = "memoria")]
        {
            let pasta = memoria::pasta_do_ambiente(ambiente);
            let emb = zylos_rag::do_ambiente(ambiente);
            let minimo = ambiente("ZYLOS_MEMORIA_SIMILARIDADE").and_then(|v| v.trim().parse().ok());
            match memoria::do_arquivo_com(&pasta, Some(emb.clone()), minimo) {
                Ok(fs) => {
                    fatos = memoria::FatosDoBot::das(&fs).map(|f| Arc::new(f) as _);
                    for f in fs {
                        r.registrar_arc(f).expect("memoria é válida");
                    }
                }
                Err(e) => {
                    tracing::warn!(pasta = %pasta.display(), erro = %e, "memória indisponível");
                    r.registrar_arc(memoria::fora_do_ar())
                        .expect("memoria é válida");
                }
            }
            // F10: documentos indexados (o gateway abre o mesmo arquivo).
            let caminho = pasta_documentos(ambiente).join("indice.db");
            match zylos_rag::Indice::abrir(&caminho, emb) {
                Ok(i) => {
                    let i = i.com_receita(corte_por_bot::receita_do_ambiente(ambiente));
                    let i = match zylos_rag::reordenador_do_ambiente(ambiente) {
                        Some(r) => i.com_reordenador(r),
                        None => i,
                    };
                    for f in documentos::ferramentas(Arc::new(i)) {
                        r.registrar_arc(f).expect("documentos é válida");
                    }
                }
                Err(e) => tracing::warn!(erro = %e, "documentos indisponíveis"),
            }
        }
        for f in agentes_externos::ferramentas_com_contexto(
            &agentes_externos::OpcoesAgentes::do_ambiente(ambiente),
            fatos,
        ) {
            r.registrar_arc(f).expect("agentes externos são válidos");
        }
        r
    }

    pub fn registrar(&mut self, f: impl Ferramenta + 'static) -> Result<(), ErroRegistro> {
        self.registrar_arc(Arc::new(f))
    }

    pub fn registrar_arc(&mut self, f: Arc<dyn Ferramenta>) -> Result<(), ErroRegistro> {
        let perfil = f.perfil();
        let nome = perfil.nome.clone();
        if !nome_ferramenta_valido(&nome) {
            return Err(ErroRegistro::NomeInvalido(nome));
        }
        if self.entradas.contains_key(&nome) {
            return Err(ErroRegistro::Repetida(nome));
        }
        let validador = JSONSchema::options()
            .with_draft(Draft::Draft7)
            .compile(&perfil.esquema)
            .map_err(|e| ErroRegistro::EsquemaInvalido {
                nome: nome.clone(),
                motivo: e.to_string(),
            })?;
        self.entradas.insert(
            nome,
            Entrada {
                ferramenta: f,
                validador: Arc::new(validador),
            },
        );
        Ok(())
    }

    /// Tira todas as ferramentas cujo nome começa com `prefixo` (ex.: `mcp.fs.`).
    pub fn remover_prefixo(&mut self, prefixo: &str) -> usize {
        let antes = self.entradas.len();
        self.entradas.retain(|n, _| !n.starts_with(prefixo));
        antes - self.entradas.len()
    }

    pub fn nomes(&self) -> impl Iterator<Item = &str> {
        self.entradas.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.entradas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entradas.is_empty()
    }

    pub fn perfil(&self, nome: &str) -> Option<&Perfil> {
        self.entradas.get(nome).map(|e| e.ferramenta.perfil())
    }

    /// Traduz os nomes dos argumentos de quem recebe a chamada do modelo,
    /// antes da checagem de risco e da aprovação. `chamar` não traduz.
    pub fn traduzir_argumentos(&self, nome: &str, argumentos: &mut Value) {
        if let Some(e) = self.entradas.get(nome) {
            argumentos::traduzir(&e.ferramenta.perfil().esquema, argumentos);
        }
    }

    /// Veja [`Ferramenta::aprovacao_pelo_alvo`].
    pub async fn aprovacao_pelo_alvo(
        &self,
        nome: &str,
        execucao: &str,
        argumentos: &Value,
        cancelar: &Cancelamento,
    ) -> Option<String> {
        let f = self.entradas.get(nome)?.ferramenta.clone();
        f.aprovacao_pelo_alvo_na_execucao(execucao, argumentos, cancelar)
            .await
    }

    /// Os avisos do texto que vai sair, para o pedido de aprovação (93.22). `dono` é a chave
    /// de [`guardados::dono_de`].
    pub fn avisos_do_texto_publicado(&self, nome: &str, a: &Value, dono: &str) -> Option<String> {
        let advocacia = || self.marcas.as_ref().is_some_and(|m| m.advocacia(dono));
        post::avisos_da_publicacao(nome, a, advocacia)
    }

    /// Veja [`Ferramenta::valor_secreto`].
    pub async fn valor_secreto(
        &self,
        nome: &str,
        execucao: &str,
        argumentos: &Value,
    ) -> Option<String> {
        let f = self.entradas.get(nome)?.ferramenta.clone();
        f.valor_secreto(execucao, argumentos).await
    }

    /// O que cada ferramenta tem a mostrar antes da primeira volta, com o nome dela. Veja
    /// [`Ferramenta::ao_iniciar`]. Quem demora demais fica de fora.
    pub async fn ao_iniciar(&self, pedido: &str, ctx: &Contexto) -> Vec<(String, String)> {
        let limite = std::time::Duration::from_secs(20);
        let mut saida = Vec::new();
        for (nome, e) in &self.entradas {
            match tokio::time::timeout(limite, e.ferramenta.ao_iniciar(pedido, ctx)).await {
                Ok(Some(t)) => saida.push((nome.to_string(), t)),
                Ok(None) => {}
                Err(_) => tracing::warn!(ferramenta = %nome, "o preparo do pedido passou do tempo"),
            }
        }
        saida
    }

    /// Veja [`Ferramenta::ao_concluir`]. Quem demora demais fica sem acréscimo.
    pub async fn ao_concluir(
        &self,
        nome: &str,
        resposta: &str,
        rastros: &[Value],
        ctx: &Contexto,
    ) -> Option<String> {
        let f = self.entradas.get(nome)?.ferramenta.clone();
        let limite = std::time::Duration::from_secs(120);
        let acrescimo = tokio::time::timeout(limite, f.ao_concluir(resposta, rastros, ctx)).await;
        if acrescimo.is_err() {
            tracing::warn!(ferramenta = nome, "o acréscimo da resposta passou do tempo");
        }
        acrescimo.ok().flatten()
    }

    /// Só as ferramentas que `permite` aceita.
    pub fn filtrar(&self, permite: impl Fn(&str) -> bool) -> Registro {
        Registro {
            entradas: self
                .entradas
                .iter()
                .filter(|(n, _)| permite(n))
                .map(|(n, e)| (n.clone(), e.clone()))
                .collect(),
            marcas: self.marcas.clone(),
        }
    }

    /// Filtra pela seção `[ferramentas]` do bot.
    pub fn para_bot(&self, cfg: &zylos_pensar::bots::SecaoFerramentas) -> Registro {
        self.filtrar(|n| cfg.permite(n))
    }

    pub fn definicoes(&self) -> Vec<DefinicaoFerramenta> {
        self.entradas
            .values()
            .map(|e| e.ferramenta.perfil().definicao())
            .collect()
    }

    /// Valida os argumentos sem executar.
    pub fn validar(&self, nome: &str, argumentos: &Value) -> Result<(), ErroFerramenta> {
        let e = self
            .entradas
            .get(nome)
            .ok_or_else(|| ErroFerramenta::Desconhecida(nome.to_string()))?;
        validar_chamada(
            nome,
            &e.validador,
            &e.ferramenta.perfil().esquema,
            argumentos,
        )
    }

    /// Valida, executa com tempo-limite e respeita o cancelamento.
    pub async fn chamar(
        &self,
        nome: &str,
        mut argumentos: Value,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        let e = self
            .entradas
            .get(nome)
            .ok_or_else(|| ErroFerramenta::Desconhecida(nome.to_string()))?;
        booleanos_em_texto(&e.ferramenta.perfil().esquema, &mut argumentos);
        validar_chamada(
            nome,
            &e.validador,
            &e.ferramenta.perfil().esquema,
            &argumentos,
        )?;
        if ctx.cancelar.is_cancelled() {
            return Err(ErroFerramenta::Cancelada);
        }
        let limite = e.ferramenta.perfil().tempo_limite;
        tokio::select! {
            biased;
            _ = ctx.cancelar.cancelled() => Err(ErroFerramenta::Cancelada),
            r = tokio::time::timeout(limite, e.ferramenta.executar(argumentos, ctx)) => match r {
                Ok(Ok(saida)) => Ok(orcar_imagens(saida).await),
                Ok(Err(e)) => Err(e),
                Err(_) => Err(ErroFerramenta::TempoEsgotado(limite.as_secs_f64())),
            },
        }
    }
}

/// F39.92: aplica o orçamento de imagem (`orcamento_imagem`) à saída de uma ferramenta. Sem
/// imagem, devolve igual. Os textos ficam onde estavam, cada imagem mantida volta à posição de
/// origem e, se algo foi cortado ou reduzido, um texto com o resumo vai no fim.
pub async fn orcar_imagens(saida: Saida) -> Saida {
    use orcamento_imagem::{ImagemB64, Orcamento};
    if !saida
        .partes
        .iter()
        .any(|p| matches!(p, Parte::Imagem { .. }))
    {
        return saida;
    }
    let orcamento = Orcamento::do_ambiente(&|n| std::env::var(n).ok());
    let imagens: Vec<ImagemB64> = saida
        .partes
        .iter()
        .filter_map(|p| match p {
            Parte::Imagem { mime, base64 } => Some(ImagemB64 {
                mime: mime.clone(),
                base64: base64.clone(),
            }),
            _ => None,
        })
        .collect();
    let (mantidas, relatorio) =
        match tokio::task::spawn_blocking(move || orcamento_imagem::aplicar(imagens, &orcamento))
            .await
        {
            Ok(r) => r,
            Err(e) => {
                // Falha no processamento: as imagens saem (não entram inteiras no contexto).
                tracing::warn!("orçamento de imagem falhou: {e}");
                let mut partes: Vec<Parte> = saida
                    .partes
                    .into_iter()
                    .filter(|p| !matches!(p, Parte::Imagem { .. }))
                    .collect();
                partes.push(Parte::texto(
                    "[imagens removidas: falha ao processar o orçamento de imagem]",
                ));
                return Saida {
                    partes,
                    dados: saida.dados,
                    completa: saida.completa,
                };
            }
        };
    let descartadas: std::collections::HashSet<usize> =
        relatorio.descartadas.iter().copied().collect();
    let mut mantidas = mantidas.into_iter();
    let mut partes = Vec::with_capacity(saida.partes.len() + 1);
    let mut n_imagem = 0;
    for parte in saida.partes {
        if matches!(parte, Parte::Imagem { .. }) {
            let i = n_imagem;
            n_imagem += 1;
            if descartadas.contains(&i) {
                continue;
            }
            if let Some(m) = mantidas.next() {
                partes.push(Parte::Imagem {
                    mime: m.mime,
                    base64: m.base64,
                });
            }
        } else {
            partes.push(parte);
        }
    }
    if let Some(r) = relatorio.resumo() {
        partes.push(Parte::texto(r));
    }
    Saida {
        partes,
        dados: saida.dados,
        completa: saida.completa,
    }
}

/// Modelos às vezes mandam `"True"`/`"false"` no lugar do booleano; no primeiro nível,
/// onde o esquema pede `boolean`, o texto vira o valor (sem isso o passo se perde).
fn booleanos_em_texto(esquema: &Value, argumentos: &mut Value) {
    let Some(props) = esquema.get("properties").and_then(Value::as_object) else {
        return;
    };
    let Some(args) = argumentos.as_object_mut() else {
        return;
    };
    for (k, v) in args.iter_mut() {
        // `type` pode ser "boolean" ou uma lista, como ["boolean", "null"].
        let pede_bool = match props.get(k).and_then(|p| p.get("type")) {
            Some(Value::String(t)) => t == "boolean",
            Some(Value::Array(ts)) => ts.iter().any(|t| t == "boolean"),
            _ => false,
        };
        let Some(t) = v.as_str() else {
            continue;
        };
        if !pede_bool {
            continue;
        }
        match t.trim().to_ascii_lowercase().as_str() {
            "true" => *v = Value::Bool(true),
            "false" => *v = Value::Bool(false),
            _ => {}
        }
    }
}

/// Num servidor MCP, um arquivo por referência (F47.6) chega como texto: o esquema confere isso.
fn validar_chamada(
    nome: &str,
    v: &JSONSchema,
    esquema: &Value,
    argumentos: &Value,
) -> Result<(), ErroFerramenta> {
    // Também quando o esquema aceita qualquer campo: o texto guardado não é argumento, e a chave
    // interna do `serde_json` não se relê igual (defeito 231).
    if argumentos
        .get(zylos_pensar::falhas::ARGUMENTOS_INVALIDOS)
        .is_some()
        || zylos_pensar::falhas::tem_chave_interna(argumentos)
    {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "os argumentos não são um objeto JSON que dê para usar; mande de novo".into(),
        ));
    }
    if nome.starts_with("mcp.") && mcp_skills::tem_referencia(argumentos) {
        return validar_com(v, esquema, &mcp_skills::como_texto(argumentos));
    }
    validar_com(v, esquema, argumentos)
}

fn validar_com(v: &JSONSchema, esquema: &Value, argumentos: &Value) -> Result<(), ErroFerramenta> {
    if let Some(mensagem) = argumentos::conflito(esquema, argumentos) {
        return Err(ErroFerramenta::ArgumentosInvalidos(mensagem));
    }
    if let Err(erros) = v.validate(argumentos) {
        let mut erros = erros
            .filter(|e| !argumentos::falta_com_padrao(esquema, e))
            .peekable();
        if erros.peek().is_some() {
            return Err(ErroFerramenta::ArgumentosInvalidos(argumentos::explicar(
                esquema, erros,
            )));
        }
    }
    Ok(())
}

/// Pasta do índice de documentos: `ZYLOS_DOCUMENTOS_DIR`, senão `~/.zylos/documentos`.
pub fn pasta_documentos(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    ambiente("ZYLOS_DOCUMENTOS_DIR")
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("documentos"))
}

/// A referência das ferramentas em Markdown, agrupada por família (gera `docs/ferramentas.md`).
pub fn referencia_markdown(reg: &Registro) -> String {
    let mut familias: BTreeMap<String, Vec<&Perfil>> = BTreeMap::new();
    for n in reg.nomes() {
        if let Some(p) = reg.perfil(n) {
            let f = n.split('.').next().unwrap_or(n).to_string();
            familias.entry(f).or_default().push(p);
        }
    }
    let efeito = |e: Efeito| match e {
        Efeito::Leitura => "leitura",
        Efeito::Rede => "rede",
        Efeito::EscritaLocal => "escrita local",
        Efeito::EscritaExterna => "escrita externa",
        Efeito::Irreversivel => "irreversível",
    };
    let celula = |s: &str| s.replace('|', "\\|").replace('\n', " ");
    let mut s = String::from(
        "# Referência das ferramentas\n\n\
         Gerada a partir do registro (`cargo test -p zylos-gateway --test referencia_ferramentas`; \
         com `ZYLOS_ATUALIZAR_DOCS=1` o teste reescreve este arquivo). Ative famílias no \
         `[ferramentas] permitidas` do bot, por exemplo `[\"web.*\", \"arquivos.*\"]`.\n\n\
         O efeito decide a aprovação: **escrita externa** e **irreversível** pedem aprovação \
         humana por padrão, e as marcadas com **pede aprovação** também; `[aprovacao] sempre` e `nunca` no `bot.toml` mudam isso por ferramenta. \
         Ferramentas de **rede** devolvem conteúdo marcado como não confiável. As marcadas com \
         **sai (egress)** mandam os argumentos para fora: antes de rodar, o egress procura \
         segredos, chaves de API e dados pessoais neles e bloqueia ou pede aprovação conforme o \
         `[egress]` do bot.\n\n\
         Servidores MCP configurados entram como `mcp.<servidor>.<ferramenta>` e não aparecem aqui.\n",
    );
    s.push_str("\n| Família | Ferramentas |\n| --- | --- |\n");
    for (f, ps) in &familias {
        s.push_str(&format!("| [`{f}`](#{f}) | {} |\n", ps.len()));
    }
    for (f, ps) in &familias {
        s.push_str(&format!("\n## {f}\n\n| Ferramenta | Efeito | Argumentos | O que faz |\n| --- | --- | --- | --- |\n"));
        for p in ps {
            let obrig: Vec<&str> = p.esquema["required"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            // Em ordem alfabética: a ordem das chaves do serde_json muda com a feature
            // `preserve_order`, que outro crate do workspace pode ligar.
            let args: Vec<String> = p.esquema["properties"]
                .as_object()
                .map(|m| {
                    let mut chaves: Vec<&String> = m.keys().collect();
                    chaves.sort();
                    chaves
                        .into_iter()
                        .map(|k| {
                            if obrig.contains(&k.as_str()) {
                                format!("`{k}`*")
                            } else {
                                format!("`{k}`")
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            s.push_str(&format!(
                "| `{}` | {} | {} | {} |\n",
                p.nome,
                {
                    let mut e = efeito(p.efeito).to_string();
                    if p.envia_para_fora {
                        e.push_str(", sai (egress)");
                    }
                    if p.aprovacao_obrigatoria {
                        e.push_str(", aprovação obrigatória");
                    } else if p.aprovacao_por_padrao == Some(true)
                        && !p.efeito.pede_aprovacao_por_padrao()
                    {
                        e.push_str(", pede aprovação");
                    }
                    e
                },
                if args.is_empty() {
                    "—".to_string()
                } else {
                    args.join(", ")
                },
                celula(&p.descricao)
            ));
        }
    }
    s.push_str("\n`*` obrigatório.\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_codigo_do_projeto_nao_recebe_o_resto_do_ambiente() {
        // O próprio cargo põe `CARGO_PKG_NAME` no ambiente do teste.
        let mut c = tokio::process::Command::new("true");
        ambiente_de_projeto(&mut c);
        let nomes: Vec<_> = c
            .as_std()
            .get_envs()
            .map(|(n, _)| n.to_string_lossy().to_ascii_uppercase())
            .collect();
        assert!(nomes.iter().any(|n| n == "PATH"));
        assert!(!nomes.iter().any(|n| n == "CARGO_PKG_NAME"), "{nomes:?}");
    }

    #[test]
    fn booleano_em_texto_vira_booleano_so_onde_o_esquema_pede() {
        let esq = serde_json::json!({"properties": {"enter": {"type": "boolean"}, "texto": {"type": "string"}}});
        let mut a = serde_json::json!({"enter": "True", "texto": "true"});
        booleanos_em_texto(&esq, &mut a);
        assert_eq!(a, serde_json::json!({"enter": true, "texto": "true"}));
        let mut b = serde_json::json!({"enter": "talvez"});
        booleanos_em_texto(&esq, &mut b);
        assert_eq!(b, serde_json::json!({"enter": "talvez"}));
        let mut c = serde_json::json!({"enter": " FALSE "});
        booleanos_em_texto(&esq, &mut c);
        assert_eq!(c, serde_json::json!({"enter": false}));
        let anulavel = serde_json::json!({"properties": {"enter": {"type": ["boolean", "null"]}}});
        let mut d = serde_json::json!({"enter": "true"});
        booleanos_em_texto(&anulavel, &mut d);
        assert_eq!(d, serde_json::json!({"enter": true}));
    }

    /// As ferramentas embutidas declaram o que as listas de nomes do agente diziam (C1).
    #[cfg(feature = "codigo")]
    #[test]
    fn embutidas_declaram_capacidades() {
        use crate::codigo::{Executar, ExecutarWasm, OpcoesCodigo, TestesIsolados};
        let op = OpcoesCodigo::default;
        let gravam: Vec<Perfil> = vec![
            crate::arquivos::Escrever::default().perfil().clone(),
            crate::arquivos::Editar::default().perfil().clone(),
            crate::repositorio::EditarVarios::default().perfil().clone(),
            crate::patch::AplicarPatch::default().perfil().clone(),
        ];
        for p in &gravam {
            assert!(
                p.capacidades.grava_arquivos && !p.capacidades.roda_codigo,
                "{}",
                p.nome
            );
            assert!(
                !p.capacidades
                    .caminhos(&serde_json::json!({"caminho": "a", "edicoes": [{"caminho": "a"}], "patch": "*** Update File: a"}))
                    .is_empty(),
                "{}",
                p.nome
            );
        }
        let rodam: Vec<Perfil> = vec![
            Executar::novo(op()).perfil().clone(),
            Executar::wsl(op()).perfil().clone(),
            ExecutarWasm::novo(op()).perfil().clone(),
            TestesIsolados::novo(op()).perfil().clone(),
            crate::programador::Testes::default().perfil().clone(),
            crate::programa::perfil(&["javascript"], &[]),
            crate::programa::SalvarPrograma::novo(Vec::new())
                .perfil()
                .clone(),
        ];
        for p in &rodam {
            assert!(
                p.capacidades.roda_codigo && !p.capacidades.grava_arquivos,
                "{}",
                p.nome
            );
        }
        let ler = crate::arquivos::Ler::default();
        assert_eq!(ler.perfil().capacidades, Capacidades::default());
    }

    #[test]
    fn comuns_le_o_contrato_e_ignora_tipo_errado() {
        let s = Saida::texto("x").com_dados(json!({
            "passou": false, "custo_usd": 0.5, "url": "https://a", "diff": "",
            "fontes_lidas": ["u", 3], "nome": "s", "versao": "1", "codigo_saida": "0"
        }));
        let k = s.comuns();
        assert_eq!(k.passou, Some(false));
        assert_eq!(k.custo_usd, Some(0.5));
        assert_eq!(k.url.as_deref(), Some("https://a"));
        assert_eq!(k.diff, None);
        assert_eq!(k.fontes_lidas, vec!["u".to_string()]);
        assert_eq!(k.skill, Some(("s".into(), "1".into())));
        assert_eq!(k.codigo_saida, None);
        assert!(k.deu_errado());
        assert_eq!(Saida::texto("y").comuns(), Comuns::default());
        assert!(!Comuns::de(&json!({"codigo_saida": 0})).deu_errado());
        assert!(Comuns::de(&json!({"codigo_saida": 2})).deu_errado());
    }

    #[test]
    fn capacidades_declaradas_e_caminhos() {
        let p = Perfil::novo(
            "arquivos.editar_varios",
            "",
            serde_json::json!({}),
            Efeito::EscritaLocal,
        )
        .que_grava(&["caminho", "edicoes"]);
        assert_eq!(p.grupo(), "arquivos");
        assert!(p.capacidades.grava_arquivos && !p.capacidades.age_pelo_texto());
        let args = serde_json::json!({
            "caminho": "b.rs",
            "edicoes": [{"caminho": "a.rs"}, {"caminho": "b.rs"}, "c.rs", 3],
            "outro": "x.rs"
        });
        assert_eq!(p.capacidades.caminhos(&args), ["a.rs", "b.rs", "c.rs"]);
        let ida = serde_json::to_value(&p).unwrap();
        assert_eq!(serde_json::from_value::<Perfil>(ida).unwrap(), p);
        let simples = Perfil::novo("relogio.agora", "", serde_json::json!({}), Efeito::Leitura);
        assert!(serde_json::to_value(&simples)
            .unwrap()
            .get("capacidades")
            .is_none());
        assert_eq!(grupo("sem_ponto"), "sem_ponto");
    }

    fn png_56() -> String {
        use base64::Engine;
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgb8(image::RgbImage::new(56, 56))
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();
        base64::engine::general_purpose::STANDARD.encode(&buf)
    }

    #[tokio::test]
    async fn chamar_corta_imagens_demais() {
        let b64 = png_56();
        let mut partes = vec![Parte::texto("texto inicial")];
        partes.extend((0..30).map(|_| Parte::Imagem {
            mime: "image/png".into(),
            base64: b64.clone(),
        }));
        let r = orcar_imagens(Saida {
            partes,
            dados: None,
            completa: None,
        })
        .await;
        assert!(matches!(&r.partes[0], Parte::Texto { texto } if texto == "texto inicial"));
        let n = r
            .partes
            .iter()
            .filter(|p| matches!(p, Parte::Imagem { .. }))
            .count();
        assert_eq!(n, 20);
        match r.partes.last() {
            Some(Parte::Texto { texto }) => assert!(texto.contains("descartadas"), "{texto}"),
            outra => panic!("esperava o resumo no fim: {outra:?}"),
        }
    }

    #[tokio::test]
    async fn orcar_imagens_sem_corte_nao_muda() {
        let s = Saida {
            partes: vec![
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: png_56(),
                },
                Parte::texto("depois"),
            ],
            dados: None,
            completa: None,
        };
        let r = orcar_imagens(s.clone()).await;
        assert_eq!(r.partes, s.partes);
    }
    use serde_json::json;

    struct Lenta;
    #[async_trait]
    impl Ferramenta for Lenta {
        fn perfil(&self) -> &Perfil {
            static P: std::sync::OnceLock<Perfil> = std::sync::OnceLock::new();
            P.get_or_init(|| {
                Perfil::novo(
                    "teste.lenta",
                    "dorme",
                    json!({"type":"object"}),
                    Efeito::Leitura,
                )
                .com_tempo_limite(Duration::from_millis(50))
            })
        }
        async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
            tokio::time::sleep(Duration::from_secs(5)).await;
            Ok(Saida::texto("acordei"))
        }
    }

    #[test]
    fn embutidas_registram() {
        let r = Registro::com_embutidas();
        let nomes: Vec<_> = r.nomes().collect();
        assert!(nomes.contains(&"relogio.agora"));
        assert!(nomes.contains(&"matematica.calcular"));
        assert_eq!(r.definicoes().len(), r.len());
    }

    #[test]
    fn repetida_e_recusada() {
        let mut r = Registro::com_embutidas();
        let e = r.registrar(embutidas::Relogio::default()).unwrap_err();
        assert_eq!(e, ErroRegistro::Repetida("relogio.agora".into()));
    }

    #[test]
    fn filtro_por_curinga() {
        let r = Registro::com_embutidas();
        let so = r.filtrar(|n| casa_padrao("matematica.*", n));
        assert_eq!(so.nomes().collect::<Vec<_>>(), vec!["matematica.calcular"]);
    }

    #[test]
    fn argumentos_que_nao_dao_para_usar_sao_recusados_mesmo_com_esquema_aberto() {
        let esquema = json!({"type": "object"});
        let v = JSONSchema::compile(&esquema).unwrap();
        for a in [
            json!({"_argumentos_invalidos": "{"}),
            json!({"x": {"$serde_json::private::RawValue": "1"}}),
        ] {
            let e = validar_chamada("mcp.x.y", &v, &esquema, &a).unwrap_err();
            assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e:?}");
        }
        assert!(validar_chamada("mcp.x.y", &v, &esquema, &json!({"x": 1})).is_ok());
    }

    /// 300: o campo com padrão é pedido ao modelo, mas quem chama sem ele continua aceito.
    #[test]
    fn obrigatorio_com_padrao_pode_faltar() {
        let esquema = json!({"type": "object", "properties": {"lote": {
            "type": "object",
            "properties": {
                "fonte": {"type": "string"},
                "conclusoes": {"type": "array", "default": []},
            },
            "required": ["fonte", "conclusoes"],
        }}});
        let v = JSONSchema::compile(&esquema).unwrap();
        let chamar = |a| validar_chamada("x.y", &v, &esquema, &json!({"lote": a}));
        assert!(chamar(json!({"fonte": "1"})).is_ok());
        let e = chamar(json!({})).unwrap_err().to_string();
        assert!(
            e.contains("fonte") && !e.contains("falta o campo `conclusoes`"),
            "{e}"
        );
        assert!(chamar(json!({"fonte": "1", "conclusoes": 3})).is_err());
    }

    #[tokio::test]
    async fn argumentos_invalidos_viram_erro() {
        let r = Registro::com_embutidas();
        let e = r
            .chamar(
                "matematica.calcular",
                json!({"expressao": 3}),
                &Contexto::default(),
            )
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)), "{e:?}");
    }

    #[tokio::test]
    async fn desconhecida() {
        let r = Registro::novo();
        let e = r
            .chamar("nada.disso", json!({}), &Contexto::default())
            .await
            .unwrap_err();
        assert_eq!(e, ErroFerramenta::Desconhecida("nada.disso".into()));
    }

    #[tokio::test]
    async fn tempo_limite() {
        let mut r = Registro::novo();
        r.registrar(Lenta).unwrap();
        let e = r
            .chamar("teste.lenta", json!({}), &Contexto::default())
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::TempoEsgotado(_)));
    }

    #[tokio::test]
    async fn cancelamento() {
        let mut r = Registro::novo();
        r.registrar(Lenta.perfil_clone_com(Duration::from_secs(10)))
            .unwrap();
        let ctx = Contexto::default();
        let c = ctx.cancelar.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            c.cancel();
        });
        let e = r.chamar("teste.lenta2", json!({}), &ctx).await.unwrap_err();
        assert_eq!(e, ErroFerramenta::Cancelada);
    }

    struct LentaLonga(Perfil);
    #[async_trait]
    impl Ferramenta for LentaLonga {
        fn perfil(&self) -> &Perfil {
            &self.0
        }
        async fn executar(&self, a: Value, c: &Contexto) -> Result<Saida, ErroFerramenta> {
            Lenta.executar(a, c).await
        }
    }

    impl Lenta {
        fn perfil_clone_com(&self, t: Duration) -> LentaLonga {
            let mut p = self.perfil().clone().com_tempo_limite(t);
            p.nome = "teste.lenta2".into();
            LentaLonga(p)
        }
    }

    #[test]
    fn efeito_padrao() {
        assert!(!Efeito::Leitura.pede_aprovacao_por_padrao());
        assert!(!Efeito::Rede.pede_aprovacao_por_padrao());
        assert!(!Efeito::EscritaLocal.pede_aprovacao_por_padrao());
        assert!(Efeito::EscritaExterna.pede_aprovacao_por_padrao());
        assert!(Efeito::Irreversivel.pede_aprovacao_por_padrao());
    }
}
