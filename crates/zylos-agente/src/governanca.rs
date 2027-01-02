//! Governança no laço: toda chamada de ferramenta passa por aqui antes de rodar.
//!
//! Ordem no laço: esquema → **governança** → aprovação humana → ferramenta. O veredito
//! [`Veredito::Bloquear`] não tem aprovação possível; [`Veredito::ExigirAprovacao`] pede
//! aprovação mesmo para uma ferramenta em `[aprovacao] nunca`.
//!
//! A implementação de produção é [`GovernancaEgress`]: varre os argumentos das ferramentas
//! que mandam dados para fora (`Perfil::envia_para_fora`) atrás de segredos do operador,
//! chaves de API e dados pessoais, seguindo o `[egress]` do bot. [`SemGovernanca`] existe
//! só para testes do laço.

use std::collections::BTreeSet;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use zylos_egress::varredura::{self, Achado, Segredos, Tipo};
use zylos_ferramentas::Perfil;
use zylos_pensar::bots::SecaoEgress;
use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

/// O que a governança decidiu sobre uma chamada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    Liberar,
    /// Precisa de uma pessoa, com estes motivos (vão para o cartão de aprovação).
    ExigirAprovacao {
        #[serde(default)]
        motivos: Vec<String>,
    },
    /// Não roda, nem com aprovação.
    Bloquear {
        #[serde(default)]
        motivo: String,
    },
}

impl Veredito {
    pub fn nome(&self) -> &'static str {
        match self {
            Veredito::Liberar => "liberar",
            Veredito::ExigirAprovacao { .. } => "exigir_aprovacao",
            Veredito::Bloquear { .. } => "bloquear",
        }
    }
}

/// O que a governança sabe da execução.
#[derive(Debug, Clone)]
pub struct CtxGov<'a> {
    pub execucao_id: &'a str,
    pub bot: &'a str,
    /// Quanto a execução já tinha gastado nesta chamada.
    pub custo_execucao_usd: Option<f64>,
}

/// O veredito e os achados (tipo e caminho, nunca o texto) que o justificam.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    #[serde(flatten)]
    pub veredito: Veredito,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub achados: Vec<Achado>,
    /// Raio de explosão do comando de shell da chamada (34.1), quando ela roda um.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risco: Option<zylos_risco_comando::Avaliacao>,
}

impl Decisao {
    pub fn liberar() -> Self {
        Decisao {
            veredito: Veredito::Liberar,
            achados: Vec::new(),
            risco: None,
        }
    }
}

/// O código de shell (ou Python/JavaScript) que a chamada vai rodar, e em que linguagem.
/// `codigo.executar*` e `sandbox.*` com `linguagem` + `codigo`; ferramentas com `comando`.
pub fn codigo_da_chamada(chamada: &ChamadaFerramenta) -> Option<(String, String)> {
    codigo_por_nome_e_args(&chamada.nome, &chamada.argumentos)
}

/// F39.2: os programas e caminhos de um comando de shell só de leitura (`git status`,
/// `rg x src`), ou `None`. Python, JavaScript e PowerShell nunca contam como leitura.
pub fn leitura_da_chamada(
    nome: &str,
    argumentos: &serde_json::Value,
) -> Option<zylos_risco_comando::Leitura> {
    // Só ferramentas que de fato rodam o texto no shell: uma ferramenta qualquer com um
    // campo `comando` pode fazer outra coisa com ele (revisão Opus do T3).
    let roda_shell = nome.starts_with("codigo.executar")
        || matches!(nome, "sandbox.executar" | "terminal" | "shell" | "bash");
    if !roda_shell || nome == "codigo.executar_wasm" {
        return None;
    }
    let (linguagem, codigo) = codigo_por_nome_e_args(nome, argumentos)?;
    match linguagem.as_str() {
        "bash" | "sh" | "shell" | "zsh" => zylos_risco_comando::somente_leitura(&codigo),
        _ => None,
    }
}

fn codigo_por_nome_e_args(nome: &str, a: &serde_json::Value) -> Option<(String, String)> {
    if nome.starts_with("codigo.executar")
        || nome.starts_with("sandbox.")
        || nome == "servico.iniciar"
    {
        if let Some(c) = a.get("codigo").and_then(|v| v.as_str()) {
            let l = a
                .get("linguagem")
                .and_then(|v| v.as_str())
                .unwrap_or("python");
            // `codigo.executar_comparado` roda também o `original`: o risco é o dos dois.
            let c = match a.get("original").and_then(|v| v.as_str()) {
                Some(original) => format!("{original}\n{c}"),
                None => c.to_string(),
            };
            return Some((l.to_string(), c));
        }
    }
    for campo in ["comando", "command", "cmd", "shell"] {
        if let Some(c) = a.get(campo).and_then(|v| v.as_str()) {
            return Some(("bash".into(), c.to_string()));
        }
    }
    None
}

/// Estágio 1 da governança de comandos (34.1, primeiro estágio do 32.2): o raio de explosão.
/// Catastrófico bloqueia sempre; confirmar pede uma pessoa (ou o revisor 32.2, quando
/// existir); seguro e baixo passam, com o baixo registrado no rastro.
pub fn decidir_risco(chamada: &ChamadaFerramenta) -> Option<Decisao> {
    let (linguagem, codigo) = codigo_da_chamada(chamada)?;
    // A pasta da execução não chega aqui; o código roda nela (ou em `/work` no contêiner), e
    // caminho relativo que sai dela com `..` já pede confirmação.
    let ctx = zylos_risco_comando::ContextoRisco::do_ambiente(None).com_pasta_extra("/work");
    let a = zylos_risco_comando::avaliar_codigo(&linguagem, &codigo, &ctx);
    use zylos_risco_comando::RaioDeExplosao as R;
    let veredito = match a.nivel {
        R::Seguro => return None,
        R::Baixo => Veredito::Liberar,
        R::Confirmar => Veredito::ExigirAprovacao {
            motivos: a
                .achados
                .iter()
                .filter(|x| x.nivel == R::Confirmar)
                .map(|x| match &x.alvo {
                    Some(alvo) => format!("comando de risco: {} ({alvo})", x.motivo),
                    None => format!("comando de risco: {}", x.motivo),
                })
                .collect(),
        },
        R::Catastrofico => Veredito::Bloquear {
            motivo: format!(
                "{} destruiria o que não tem volta e não pode ser liberado nem com aprovação:\n{}",
                chamada.nome,
                a.explicacao().trim_end()
            ),
        },
    };
    Some(Decisao {
        veredito,
        achados: Vec::new(),
        risco: Some(a),
    })
}

/// Uma chamada que aconteceu (ou foi barrada), para o livro de evidências.
pub struct Feito<'a> {
    /// Número do passo da ferramenta no rastro.
    pub passo: u32,
    /// O que voltou para o modelo.
    pub partes: &'a [Parte],
    pub erro: bool,
    pub decisao: &'a Decisao,
    /// O detector de injeção achou o resultado suspeito (F14.7).
    pub injecao_suspeita: bool,
    /// O passo de aprovação que liberou esta chamada e quem aprovou.
    pub aprovacao: Option<(u32, Option<&'a str>)>,
    /// O que a ferramenta pede para guardar no livro ([`Perfil::evidencia`]).
    pub detalhe: Option<serde_json::Value>,
}

/// Onde a evidência ficou: o id da entrada e o hash dela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidencia {
    pub id: String,
    pub hash: String,
    /// Digest do fato (F39.58) que o recibo cita; `None` quando o livro não devolveu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fato: Option<String>,
}

/// O que vai para o livro sobre cada chamada (F14.5). Sem argumentos nem resultado em
/// texto puro (podem ter dados pessoais): só os hashes do JSON canônico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistroChamada {
    pub execucao_id: String,
    pub bot: String,
    pub passo: u32,
    pub ferramenta: String,
    pub id_chamada: String,
    pub hash_argumentos: String,
    pub hash_resultado: String,
    pub erro: bool,
    pub veredito_egress: String,
    /// Tipos achados pelo egress (sem o texto).
    pub achados: Vec<String>,
    #[serde(default)]
    pub injecao_suspeita: bool,
    pub aprovacao_passo: Option<u32>,
    pub aprovado_por: Option<String>,
    pub tenant: Option<String>,
    pub dono: Option<String>,
    pub instante: chrono::DateTime<chrono::Utc>,
    /// Nomes (nunca valores) dos segredos conhecidos que estavam nos argumentos: o SOAR usa
    /// para saber o que revogar (F21.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segredos: Vec<String>,
    /// Texto que a própria ferramenta pede para guardar ([`Perfil::evidencia`]), como as marcas
    /// trocadas num clone de site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detalhe: Option<serde_json::Value>,
    /// Quanto a execução já tinha gastado nesta chamada (F39.34).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custo_execucao_usd: Option<f64>,
}

/// Quem guarda as evidências (o gateway liga o `zylos-evidence-ledger`).
#[async_trait]
pub trait Livro: Send + Sync {
    async fn registrar(&self, r: RegistroChamada) -> Result<Evidencia, String>;
}

/// SHA-256 do JSON canônico (chaves em ordem, sem espaços), em hexadecimal.
pub fn hash_canonico(v: &serde_json::Value) -> String {
    use sha2::{Digest, Sha256};
    fn canonico(v: &serde_json::Value, s: &mut String) {
        match v {
            serde_json::Value::Object(m) => {
                let mut chaves: Vec<&String> = m.keys().collect();
                chaves.sort();
                s.push('{');
                for (i, k) in chaves.into_iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push_str(&serde_json::Value::String(k.clone()).to_string());
                    s.push(':');
                    canonico(&m[k], s);
                }
                s.push('}');
            }
            serde_json::Value::Array(l) => {
                s.push('[');
                for (i, x) in l.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    canonico(x, s);
                }
                s.push(']');
            }
            outro => s.push_str(&outro.to_string()),
        }
    }
    let mut s = String::new();
    canonico(v, &mut s);
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[async_trait]
pub trait Governanca: Send + Sync {
    /// Chamado depois da validação do esquema e antes da aprovação humana.
    async fn antes(
        &self,
        chamada: &ChamadaFerramenta,
        perfil: &Perfil,
        ctx: &CtxGov<'_>,
    ) -> Decisao;

    /// Chamado logo depois da ferramenta (ou do bloqueio): grava a evidência.
    async fn depois(
        &self,
        _chamada: &ChamadaFerramenta,
        _feito: &Feito<'_>,
        _ctx: &CtxGov<'_>,
    ) -> Option<Result<Evidencia, String>> {
        None
    }
}

/// Todos os textos (valores e chaves) de um JSON, um por linha, sem o escape do JSON.
fn textos(v: &serde_json::Value) -> String {
    fn andar(v: &serde_json::Value, s: &mut String) {
        match v {
            serde_json::Value::String(t) => {
                s.push_str(t);
                s.push('\n');
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| andar(x, s)),
            serde_json::Value::Object(o) => {
                for (k, x) in o {
                    s.push_str(k);
                    s.push('\n');
                    andar(x, s);
                }
            }
            outro => {
                s.push_str(&outro.to_string());
                s.push('\n');
            }
        }
    }
    let mut s = String::new();
    andar(v, &mut s);
    s
}

/// Troca, nos argumentos, cada valor onde houve achado de segredo ou chave de API por
/// `"[removido pelo egress]"`. É o que vai para o rastro de uma chamada bloqueada.
pub fn redigir(argumentos: &serde_json::Value, achados: &[Achado]) -> serde_json::Value {
    let mut v = argumentos.clone();
    for a in achados
        .iter()
        .filter(|a| matches!(a.tipo, Tipo::Segredo | Tipo::ChaveApi))
    {
        if let Some(alvo) = apontar(&mut v, &a.caminho) {
            *alvo = serde_json::Value::String("[removido pelo egress]".into());
        }
    }
    v
}

/// Segue um caminho `$.a[0].b` (o formato de [`Achado::caminho`]).
fn apontar<'a>(v: &'a mut serde_json::Value, caminho: &str) -> Option<&'a mut serde_json::Value> {
    let mut atual = v;
    let resto = caminho.strip_prefix('$')?;
    let mut i = 0;
    let b = resto.as_bytes();
    while i < b.len() {
        match b[i] {
            b'.' => {
                let fim = resto[i + 1..]
                    .find(['.', '['])
                    .map(|n| i + 1 + n)
                    .unwrap_or(resto.len());
                atual = atual.get_mut(&resto[i + 1..fim])?;
                i = fim;
            }
            b'[' => {
                let fim = i + resto[i..].find(']')?;
                let n: usize = resto[i + 1..fim].parse().ok()?;
                atual = atual.get_mut(n)?;
                i = fim + 1;
            }
            _ => return None,
        }
    }
    Some(atual)
}

/// Libera tudo. Só para testes do laço.
pub struct SemGovernanca;

#[async_trait]
impl Governanca for SemGovernanca {
    async fn antes(&self, _: &ChamadaFerramenta, _: &Perfil, _: &CtxGov<'_>) -> Decisao {
        Decisao::liberar()
    }
}

/// Egress: varre os argumentos do que sai da máquina. Com [`GovernancaEgress::com_livro`],
/// também grava uma evidência assinada por chamada.
pub struct GovernancaEgress {
    bloquear: BTreeSet<Tipo>,
    aprovar: BTreeSet<Tipo>,
    permitir_dominios: Vec<String>,
    segredos: Arc<Segredos>,
    livro: Option<Arc<dyn Livro>>,
    /// Tenant da execução, gravado em cada [`RegistroChamada`] (o SOAR abre o incidente nele).
    tenant: Option<String>,
    /// Dono da execução, gravado em cada [`RegistroChamada`].
    dono: Option<String>,
}

impl Default for GovernancaEgress {
    fn default() -> Self {
        GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(Segredos::novo()))
    }
}

impl GovernancaEgress {
    /// `cfg` é o `[egress]` do bot; `segredos`, os valores do operador que nunca podem sair.
    pub fn novo(cfg: &SecaoEgress, segredos: Arc<Segredos>) -> Self {
        let tipos = |l: &[String]| l.iter().filter_map(|n| Tipo::de_nome(n)).collect();
        GovernancaEgress {
            bloquear: tipos(&cfg.bloquear),
            aprovar: tipos(&cfg.aprovar),
            permitir_dominios: cfg
                .permitir_dominios
                .iter()
                .map(|d| d.trim().trim_start_matches('.').to_ascii_lowercase())
                .filter(|d| !d.is_empty())
                .collect(),
            segredos,
            livro: None,
            tenant: None,
            dono: None,
        }
    }

    /// O tenant da execução, para os registros do livro.
    pub fn com_tenant(mut self, tenant: &str) -> Self {
        self.tenant = Some(tenant.to_string());
        self
    }

    /// O dono da execução, para os registros do livro.
    pub fn com_dono(mut self, dono: &str) -> Self {
        self.dono = Some(dono.to_string());
        self
    }

    /// Grava cada chamada neste livro.
    pub fn com_livro(mut self, l: Arc<dyn Livro>) -> Self {
        self.livro = Some(l);
        self
    }

    fn dominio_permitido(&self, host: &str) -> bool {
        self.permitir_dominios
            .iter()
            .any(|d| host == d || host.ends_with(&format!(".{d}")))
    }

    /// A decisão sem `async`, para quem não está num laço.
    pub fn decidir(&self, chamada: &ChamadaFerramenta, perfil: &Perfil) -> Decisao {
        // 34.1: o comando de shell antes de tudo. Bloqueio e aprovação daqui vencem o egress.
        let risco = decidir_risco(chamada);
        if let Some(d) = &risco {
            if d.veredito != Veredito::Liberar {
                return d.clone();
            }
        }
        let mut d = self.decidir_egress(chamada, perfil);
        d.risco = risco.and_then(|r| r.risco);
        d
    }

    fn decidir_egress(&self, chamada: &ChamadaFerramenta, perfil: &Perfil) -> Decisao {
        if !perfil.envia_para_fora {
            return Decisao::liberar();
        }
        let achados = varredura::varrer(
            &chamada.argumentos,
            &perfil.campos_sensiveis,
            &self.segredos,
        );
        if achados.is_empty() {
            return Decisao::liberar();
        }
        let tipos: BTreeSet<Tipo> = achados.iter().map(|a| a.tipo).collect();
        let onde = |t: Tipo| {
            achados
                .iter()
                .filter(|a| a.tipo == t)
                .map(|a| a.caminho.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        // Segredo conhecido sempre bloqueia, mesmo fora da lista: não há caso legítimo.
        if let Some(t) = tipos
            .iter()
            .copied()
            .find(|t| *t == Tipo::Segredo || self.bloquear.contains(t))
        {
            return Decisao {
                veredito: Veredito::Bloquear {
                    motivo: format!(
                        "{} contém {} ({}); isto não pode sair da máquina",
                        perfil.nome,
                        t.rotulo(),
                        onde(t)
                    ),
                },
                achados,
                risco: None,
            };
        }
        let hosts = varredura::hosts(&chamada.argumentos);
        if !hosts.is_empty() && hosts.iter().all(|h| self.dominio_permitido(h)) {
            return Decisao {
                veredito: Veredito::Liberar,
                achados,
                risco: None,
            };
        }
        let motivos: Vec<String> = tipos
            .iter()
            .filter(|t| self.aprovar.contains(t))
            .map(|t| format!("contém {} ({})", t.rotulo(), onde(*t)))
            .collect();
        let veredito = if motivos.is_empty() {
            Veredito::Liberar
        } else {
            Veredito::ExigirAprovacao { motivos }
        };
        Decisao {
            veredito,
            achados,
            risco: None,
        }
    }
}

#[async_trait]
impl Governanca for GovernancaEgress {
    async fn antes(&self, chamada: &ChamadaFerramenta, perfil: &Perfil, _: &CtxGov<'_>) -> Decisao {
        self.decidir(chamada, perfil)
    }

    async fn depois(
        &self,
        chamada: &ChamadaFerramenta,
        feito: &Feito<'_>,
        ctx: &CtxGov<'_>,
    ) -> Option<Result<Evidencia, String>> {
        let livro = self.livro.as_ref()?;
        let tipos: BTreeSet<&str> = feito
            .decisao
            .achados
            .iter()
            .map(|a| a.tipo.nome())
            .collect();
        let r = RegistroChamada {
            execucao_id: ctx.execucao_id.to_string(),
            bot: ctx.bot.to_string(),
            passo: feito.passo,
            ferramenta: chamada.nome.clone(),
            id_chamada: chamada.id.clone(),
            hash_argumentos: hash_canonico(&chamada.argumentos),
            hash_resultado: hash_canonico(&serde_json::to_value(feito.partes).unwrap_or_default()),
            erro: feito.erro,
            veredito_egress: feito.decisao.veredito.nome().to_string(),
            achados: tipos.into_iter().map(str::to_string).collect(),
            injecao_suspeita: feito.injecao_suspeita,
            aprovacao_passo: feito.aprovacao.map(|(p, _)| p),
            aprovado_por: feito.aprovacao.and_then(|(_, q)| q.map(str::to_string)),
            tenant: self.tenant.clone(),
            dono: self.dono.clone(),
            instante: chrono::Utc::now(),
            segredos: if feito
                .decisao
                .achados
                .iter()
                .any(|a| a.tipo == Tipo::Segredo)
            {
                self.segredos
                    .nomes_em(&textos(&chamada.argumentos))
                    .into_iter()
                    .collect()
            } else {
                Vec::new()
            },
            detalhe: feito.detalhe.clone(),
            custo_execucao_usd: ctx.custo_execucao_usd,
        };
        Some(livro.registrar(r).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use zylos_ferramentas::Efeito;

    fn chamada(a: serde_json::Value) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "1".into(),
            nome: "slack.enviar".into(),
            argumentos: a,
        }
    }

    fn perfil(e: Efeito) -> Perfil {
        Perfil::novo("slack.enviar", "", json!({}), e)
    }

    #[test]
    fn os_tipos_do_bot_toml_sao_os_do_egress() {
        let nomes: Vec<&str> = Tipo::TODOS.iter().map(|t| t.nome()).collect();
        assert_eq!(nomes, zylos_pensar::bots::TIPOS_EGRESS);
    }

    #[test]
    fn segredo_bloqueia_cpf_pede_aprovacao_limpo_passa() {
        let mut s = Segredos::novo();
        s.acrescentar("chave-do-operador-123456");
        let g = GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(s));
        let p = perfil(Efeito::EscritaExterna);
        let d = g.decidir(&chamada(json!({"texto": "a chave-do-operador-123456"})), &p);
        assert!(matches!(d.veredito, Veredito::Bloquear { .. }), "{d:?}");
        let d = g.decidir(&chamada(json!({"texto": "cpf 529.982.247-25"})), &p);
        match d.veredito {
            Veredito::ExigirAprovacao { motivos } => {
                assert!(motivos[0].contains("CPF"), "{motivos:?}")
            }
            v => panic!("{v:?}"),
        }
        assert_eq!(
            g.decidir(&chamada(json!({"texto": "bom dia"})), &p),
            Decisao::liberar()
        );
        // E-mail não está em nenhuma lista por padrão: passa, mas o achado fica.
        let d = g.decidir(&chamada(json!({"texto": "ana@x.com"})), &p);
        assert_eq!(d.veredito, Veredito::Liberar);
        assert_eq!(d.achados.len(), 1);
    }

    /// Rodada 2 na GhostCLI (B13): só `web.ler` recusava URL com usuário e senha.
    #[test]
    fn url_com_usuario_e_senha_e_bloqueada_em_qualquer_ferramenta_que_sai() {
        let g = GovernancaEgress::default();
        for e in [Efeito::Rede, Efeito::EscritaExterna] {
            let d = g.decidir(
                &chamada(json!({"url": "https://ana:s3nh4@api.exemplo.com/v1"})),
                &perfil(e),
            );
            assert!(
                matches!(d.veredito, Veredito::Bloquear { .. }),
                "{e:?}: {d:?}"
            );
        }
        let d = g.decidir(
            &chamada(json!({"url": "https://api.exemplo.com/v1"})),
            &perfil(Efeito::Rede),
        );
        assert_eq!(d.veredito, Veredito::Liberar);
    }

    #[test]
    fn so_varre_o_que_sai() {
        let g = GovernancaEgress::default();
        let d = g.decidir(
            &chamada(json!({"texto": "sk-ant-api03-abcdefghijklmnopqrstuvwxyz"})),
            &perfil(Efeito::EscritaLocal),
        );
        assert_eq!(d, Decisao::liberar());
    }

    #[test]
    fn dominio_permitido_dispensa_aprovacao_de_pii_mas_nao_de_segredo() {
        let cfg = SecaoEgress {
            permitir_dominios: vec!["empresa.com".into()],
            ..Default::default()
        };
        let g = GovernancaEgress::novo(&cfg, Arc::new(Segredos::novo()));
        let p = perfil(Efeito::Rede);
        let d = g.decidir(
            &chamada(json!({"url": "https://api.empresa.com/x", "cpf": "529.982.247-25"})),
            &p,
        );
        assert_eq!(d.veredito, Veredito::Liberar);
        let d = g.decidir(
            &chamada(json!({"url": "https://outra.com/x", "cpf": "529.982.247-25"})),
            &p,
        );
        assert!(matches!(d.veredito, Veredito::ExigirAprovacao { .. }));
        let d = g.decidir(
            &chamada(json!({"url": "https://api.empresa.com/x", "k": "ghp_abcdefghijklmnopqrstuvwxyz0123456789"})),
            &p,
        );
        assert!(matches!(d.veredito, Veredito::Bloquear { .. }));
    }

    fn codigo(linguagem: &str, c: &str) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "1".into(),
            nome: "codigo.executar".into(),
            argumentos: json!({"linguagem": linguagem, "codigo": c}),
        }
    }

    /// F98.7: o `original` também roda, então o risco dele também pede o seu sim.
    #[test]
    fn comparar_codigos_olha_o_risco_dos_dois() {
        let risco = "rm -rf \"$ALVO\"";
        for (original, novo) in [(risco, "echo 1"), ("echo 1", risco)] {
            let c = ChamadaFerramenta {
                nome: "codigo.executar_comparado".into(),
                argumentos: json!({"linguagem": "bash", "original": original, "codigo": novo}),
                ..codigo("bash", "")
            };
            let d = decidir_risco(&c).unwrap();
            assert!(
                matches!(d.veredito, Veredito::ExigirAprovacao { .. }),
                "{d:?}"
            );
        }
    }

    #[test]
    fn raio_de_explosao_vem_antes_do_egress() {
        let g = GovernancaEgress::default();
        let p = Perfil::novo("codigo.executar", "", json!({}), Efeito::EscritaLocal);
        // Catastrófico: bloqueia, mesmo sendo escrita local (que o egress nem olha).
        for c in ["rm -rf ~", "find / -delete", "dd if=/dev/zero of=/dev/sda"] {
            let d = g.decidir(&codigo("bash", c), &p);
            assert!(
                matches!(d.veredito, Veredito::Bloquear { .. }),
                "{c}: {d:?}"
            );
            assert_eq!(
                d.risco.as_ref().unwrap().nivel,
                zylos_risco_comando::RaioDeExplosao::Catastrofico
            );
        }
        let d = g.decidir(
            &codigo(
                "python",
                "import shutil, os\nshutil.rmtree(os.path.expanduser('~'))",
            ),
            &p,
        );
        assert!(matches!(d.veredito, Veredito::Bloquear { .. }), "{d:?}");
        // Alvo desconhecido: vai para uma pessoa.
        match g.decidir(&codigo("bash", "rm -rf \"$ALVO\""), &p).veredito {
            Veredito::ExigirAprovacao { motivos } => {
                assert!(motivos[0].contains("comando de risco"), "{motivos:?}")
            }
            v => panic!("{v:?}"),
        }
        // Baixo: passa e fica no rastro.
        let d = g.decidir(&codigo("bash", "rm -rf build"), &p);
        assert_eq!(d.veredito, Veredito::Liberar);
        assert_eq!(
            d.risco.unwrap().nivel,
            zylos_risco_comando::RaioDeExplosao::Baixo
        );
        // Seguro: nada.
        assert_eq!(g.decidir(&codigo("bash", "ls -la"), &p), Decisao::liberar());
        assert_eq!(
            g.decidir(&codigo("python", "print(1)"), &p),
            Decisao::liberar()
        );
    }

    #[test]
    fn hash_canonico_ignora_ordem_e_espacos() {
        let a =
            serde_json::from_str::<serde_json::Value>(r#"{"b": 1, "a": [1, {"y": 2, "x": "é"}]}"#)
                .unwrap();
        let b = serde_json::from_str::<serde_json::Value>(r#"{"a":[1,{"x":"é","y":2}],"b":1}"#)
            .unwrap();
        assert_eq!(hash_canonico(&a), hash_canonico(&b));
        assert_ne!(hash_canonico(&a), hash_canonico(&json!({"b": 2})));
        assert_eq!(hash_canonico(&a).len(), 64);
    }

    #[test]
    fn redige_so_o_segredo() {
        let a = json!({"t": "ghp_abcdefghijklmnopqrstuvwxyz0123456789", "l": [{"x": "ok"}, {"x": "sk-ant-api03-abcdefghijklmnopqrstuvwxyz"}], "cpf": "529.982.247-25"});
        let achados = varredura::varrer(&a, &[], &Segredos::novo());
        let r = redigir(&a, &achados);
        assert_eq!(r["t"], "[removido pelo egress]");
        assert_eq!(r["l"][1]["x"], "[removido pelo egress]");
        assert_eq!(r["l"][0]["x"], "ok");
        assert_eq!(r["cpf"], "529.982.247-25");
    }

    #[test]
    fn motivo_nao_repete_o_segredo() {
        let mut s = Segredos::novo();
        s.acrescentar("valor-muito-secreto-99");
        let g = GovernancaEgress::novo(&SecaoEgress::default(), Arc::new(s));
        let d = g.decidir(
            &chamada(json!({"texto": "valor-muito-secreto-99"})),
            &perfil(Efeito::EscritaExterna),
        );
        let j = serde_json::to_string(&d).unwrap();
        assert!(!j.contains("valor-muito"), "{j}");
    }
}
