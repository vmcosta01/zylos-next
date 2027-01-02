//! Bots: `<pasta dos bots>\<nome>\bot.toml` (provedor, modelo) + `ALMA.md`
//! (a personalidade, texto livre).

use std::path::Path;

use serde::Deserialize;

pub use crate::permissoes::{
    casa_regra, casa_regra_restritiva, regra_cita, validar_regra, ModoPermissao,
};
use crate::texto::{self, ErroTexto};

/// Tamanho máximo do `ALMA.md` (vai inteiro em cada pergunta e custa tokens).
pub const LIMITE_ALMA: usize = 32 * 1024;
const LIMITE_BOT_TOML: usize = 16 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BotToml {
    provedor: String,
    #[serde(default)]
    modelo: Option<String>,
    /// Como o bot aparece na tela (o `nome` da pasta continua sendo o identificador).
    #[serde(default)]
    nome_exibicao: Option<String>,
    #[serde(default)]
    ferramentas: SecaoFerramentas,
    #[serde(default)]
    limites: SecaoLimites,
    #[serde(default)]
    aprovacao: SecaoAprovacao,
    #[serde(default)]
    espaco: SecaoEspaco,
    #[serde(default)]
    modelos: SecaoModelos,
    /// Vence o `suporta_ferramentas` da ficha do provedor para este bot (o mesmo provedor
    /// pode servir um modelo com e outro sem chamada de ferramentas).
    #[serde(default)]
    suporta_ferramentas: Option<crate::provedores::SuporteFerramentas>,
    #[serde(default)]
    egress: SecaoEgress,
    #[serde(default)]
    programador: SecaoProgramador,
    #[serde(default)]
    pesquisa: SecaoPesquisa,
    #[serde(default)]
    ganchos: Vec<Gancho>,
    #[serde(default)]
    http: SecaoHttp,
    #[serde(default)]
    codigo_modo: SecaoCodigoModo,
    /// Injeção automática de memória e perfil do usuário no prompt de sistema (desligado por
    /// padrão; quando ligado, o gateway consulta a memória do bot antes de cada chamada ao LLM).
    #[serde(default)]
    memoria_prompt: SecaoMemoriaPrompt,
    #[serde(default)]
    encerrar: SecaoEncerrar,
    #[serde(default)]
    contexto: SecaoContexto,
    #[serde(default)]
    mobile: SecaoMobile,
}

/// `[encerrar]` do `bot.toml` (F40.3): o que o agente precisa ter feito antes de dar a
/// execução por concluída. A regra roda no laço, em código.
///
/// ```toml
/// [encerrar]
/// testar = true            # padrão: depois de mudar arquivos, só encerra com testes.rodar verde
/// exigir_mudanca = false   # recusa "terminei" quando nenhum arquivo mudou
/// verificar_coordenador = true  # F40.5: coordenador de projeto passa por um verificador
/// simplificar = true       # padrão: depois dos testes verdes, uma passada do simplificador-codigo
/// podar_testes = true      # padrão: testes criados ou mudados passam pelo verificador-poda
/// conferir_leitura = true  # padrão: avisa quando sobrou parte de documento grande sem ler
/// conferir_partes = true   # padrão: pedido com várias partes volta se alguma ficou sem resposta
/// conferir_fatos = true    # padrão: dado específico sem fonte volta para buscar ou dizer que não sabe
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoEncerrar {
    #[serde(default = "verdadeiro")]
    pub testar: bool,
    #[serde(default)]
    pub exigir_mudanca: bool,
    #[serde(default = "verdadeiro")]
    pub verificar_coordenador: bool,
    /// Simplificação automática (versão zylos do code-simplifier da Anthropic).
    #[serde(default = "verdadeiro")]
    pub simplificar: bool,
    /// Poda automática de testes (versão zylos do prune-tests da caldoai).
    #[serde(default = "verdadeiro")]
    pub podar_testes: bool,
    /// 68.15: documento grande lido até o fim, ou aviso do que faltou.
    #[serde(default = "verdadeiro")]
    pub conferir_leitura: bool,
    /// 68.15: todas as partes do pedido respondidas.
    #[serde(default = "verdadeiro")]
    pub conferir_partes: bool,
    /// 68.15: dado específico só com fonte; sem ela, o bot diz que não sabe.
    #[serde(default = "verdadeiro")]
    pub conferir_fatos: bool,
}

fn verdadeiro() -> bool {
    true
}

impl Default for SecaoEncerrar {
    fn default() -> Self {
        SecaoEncerrar {
            testar: true,
            exigir_mudanca: false,
            verificar_coordenador: true,
            simplificar: true,
            podar_testes: true,
            conferir_leitura: true,
            conferir_partes: true,
            conferir_fatos: true,
        }
    }
}

/// `[contexto]` do `bot.toml` (F40.4): memória de trabalho e memória experiencial.
///
/// ```toml
/// [contexto]
/// observacoes_apos_turnos = 2  # resultado de ferramenta com 2+ respostas depois vira começo+fim (0 = desligado)
/// resultados_inteiros = 5      # 104.2: só os 5 últimos resultados ficam inteiros (0 = os das 2 últimas voltas)
/// recomeco_tokens = 32000      # 104.2: acima disto, recomeça com contexto limpo (0 = desligado)
/// voltar_atras = true          # 104.8: o bot pode desfazer as últimas voltas, arquivos e conversa juntos
/// experiencia = true           # guarda uma nota de experiência ao fim e lembra as parecidas no início
/// catalogo_memoria = true      # F40.10: começa com os ids e títulos das notas da memória
/// recuperacao = true           # F71.1: retoma pedido, próximo passo, erros, pendências e memórias do trabalho anterior
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoContexto {
    #[serde(default)]
    pub observacoes_apos_turnos: u32,
    /// 104.2: só os N últimos resultados de ferramenta ficam inteiros (0 = os das duas
    /// últimas voltas).
    #[serde(default)]
    pub resultados_inteiros: u32,
    /// 104.2: acima destes tokens, a conversa recomeça com contexto limpo (0 = desligado).
    #[serde(default)]
    pub recomeco_tokens: u32,
    /// 104.8: oferece `tarefa.voltar`, que desfaz as últimas voltas.
    #[serde(default)]
    pub voltar_atras: bool,
    #[serde(default)]
    pub experiencia: bool,
    #[serde(default)]
    pub catalogo_memoria: bool,
    #[serde(default)]
    pub recuperacao: bool,
    /// F40.12: descreve ao agente os limites do ambiente no começo e liga
    /// `ambiente.relatar_fragilidade` (relatar uma brecha em vez de usá-la).
    #[serde(default)]
    pub limites_ambiente: bool,
}

/// Modo das ações no celular (F29 D3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModoMobile {
    /// Age e segue (padrão).
    #[default]
    Rapido,
    /// Depois de cada ação `mobile.*`, um verificador compara a tela antes e depois.
    Cuidadoso,
}

/// `[mobile]` do `bot.toml` (F29 D3).
///
/// ```toml
/// [mobile]
/// modo = "cuidadoso"   # "rapido" (padrão) ou "cuidadoso"
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoMobile {
    #[serde(default)]
    pub modo: ModoMobile,
}

/// Teto rígido de `max_bytes` da seção `[memoria_prompt]`. Acima disto, o bot.toml é recusado.
pub const MEMORIA_PROMPT_MAX_BYTES_TETO: usize = 8192;
/// Valor padrão de `max_bytes` quando a seção existe mas o campo não.
pub const MEMORIA_PROMPT_MAX_BYTES_PADRAO: usize = 2048;
/// Valor padrão de `max_fatos` quando a seção existe mas o campo não.
pub const MEMORIA_PROMPT_MAX_FATOS_PADRAO: usize = 8;

/// `[memoria_prompt]` do `bot.toml`: injeção automática de memória e perfil do usuário no
/// prompt de sistema antes de cada chamada ao LLM. Desligado por padrão (seguro); quando
/// ligado, o gateway consulta a memória do bot e monta um bloco delimitado após a ALMA.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoMemoriaPrompt {
    /// Liga a injeção. `false` = comportamento idêntico ao anterior (só ALMA).
    #[serde(default)]
    pub ativo: bool,
    /// Limite de bytes do bloco injetado (UTF-8; corte seguro, nunca no meio de caractere).
    #[serde(default = "memoria_prompt_max_bytes_padrao")]
    pub max_bytes: usize,
    /// Quantos fatos, no máximo, entram no bloco (ordenados por relevância ou recência).
    #[serde(default = "memoria_prompt_max_fatos_padrao")]
    pub max_fatos: usize,
    /// Injeta também um resumo do perfil do usuário (se existir) dentro do mesmo limite.
    #[serde(default)]
    pub perfil: bool,
}

fn memoria_prompt_max_bytes_padrao() -> usize {
    MEMORIA_PROMPT_MAX_BYTES_PADRAO
}

fn memoria_prompt_max_fatos_padrao() -> usize {
    MEMORIA_PROMPT_MAX_FATOS_PADRAO
}

impl Default for SecaoMemoriaPrompt {
    fn default() -> Self {
        Self {
            ativo: false,
            max_bytes: MEMORIA_PROMPT_MAX_BYTES_PADRAO,
            max_fatos: MEMORIA_PROMPT_MAX_FATOS_PADRAO,
            perfil: false,
        }
    }
}

impl SecaoMemoriaPrompt {
    /// Valida os limites contra o teto rígido. Chamado após o parse do bot.toml.
    pub fn validar(&self) -> Result<(), String> {
        if self.max_bytes > MEMORIA_PROMPT_MAX_BYTES_TETO {
            return Err(format!(
                "[memoria_prompt]: max_bytes {} passa do teto {}",
                self.max_bytes, MEMORIA_PROMPT_MAX_BYTES_TETO
            ));
        }
        if self.max_fatos == 0 {
            return Err("[memoria_prompt]: max_fatos precisa ser >= 1".to_string());
        }
        Ok(())
    }
}

/// `[codigo_modo]` do `bot.toml` (F30): o bot pode escrever um programa que chama as
/// ferramentas (`programa.executar`) em vez de chamar uma por uma.
///
/// ```toml
/// [codigo_modo]
/// modo = "auto"        # "auto" (padrão), "sempre" ou "nunca"
/// tempo_s = 30         # tempo do programa, sem contar as ferramentas
/// max_chamadas = 50    # chamadas de ferramenta por programa
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoCodigoModo {
    #[serde(default)]
    pub modo: ModoCodigo,
    #[serde(default)]
    pub tempo_s: Option<u64>,
    #[serde(default)]
    pub max_chamadas: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoCodigo {
    /// Liga quando o modelo chama ferramentas de forma nativa e não é um provedor local
    /// (modelos pequenos escrevem programas ruins; o benchmark da F30 ajusta esta regra).
    #[default]
    Auto,
    Sempre,
    Nunca,
}

/// Provedores que costumam servir modelos pequenos na máquina do usuário.
pub const PROVEDORES_LOCAIS: [&str; 7] = [
    "ollama", "llamacpp", "lmstudio", "jan", "localai", "vllm", "gpt4all",
];

impl SecaoCodigoModo {
    /// O code mode fica ligado para este bot? `suporte` é o `suporta_ferramentas` que vale
    /// (bot ou ficha do provedor).
    pub fn ligado(&self, provedor: &str, suporte: crate::provedores::SuporteFerramentas) -> bool {
        match self.modo {
            ModoCodigo::Sempre => true,
            ModoCodigo::Nunca => false,
            ModoCodigo::Auto => {
                suporte != crate::provedores::SuporteFerramentas::Nao
                    && !PROVEDORES_LOCAIS.contains(&provedor.trim().to_ascii_lowercase().as_str())
            }
        }
    }
}

/// Quando um gancho roda (F25.1h).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuandoGancho {
    /// Antes de cada chamada de ferramenta que casa com `ferramentas`.
    AntesFerramenta,
    /// Depois de cada chamada que casa com `ferramentas`.
    DepoisFerramenta,
    /// Quando o modelo diz que terminou, antes de a resposta ser aceita.
    AoConcluir,
}

/// Mais ganchos que isto no `bot.toml` é erro.
pub const MAX_GANCHOS: usize = 16;

/// `[[ganchos]]` do `bot.toml` (F25.1h): ações do ciclo de vida do agente, como os hooks do
/// ruflo e do ecc. Um gancho chama uma ferramenta do próprio bot (com as permissões dele) ou
/// só dá um aviso.
///
/// ```toml
/// [[ganchos]]
/// quando = "depois_ferramenta"          # antes_ferramenta | depois_ferramenta | ao_concluir
/// ferramentas = ["arquivos.*"]          # só estas (vazio = todas); não vale em ao_concluir
/// executar = "testes.rodar_isolado"     # a ferramenta do gancho
/// argumentos = { comando = "cargo fmt --check" }
/// bloquear = true
///
/// [[ganchos]]
/// quando = "antes_ferramenta"
/// ferramentas = ["git.push"]
/// aviso = "Nunca faça push direto; abra um PR."
/// bloquear = true
/// ```
///
/// Com `bloquear`: antes, uma falha impede a chamada e o motivo volta ao modelo; depois, a
/// falha vai junto do resultado como erro; ao concluir, a falha devolve a resposta ao modelo
/// (até [`MAX_RODADAS_GANCHOS`] vezes). Sem `bloquear`, o gancho só fica registrado no passo
/// (e o aviso vai junto do resultado). Nos argumentos, `{{ferramenta}}` vira o nome da
/// chamada e `{{resposta}}` a resposta final (só em `ao_concluir`).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Gancho {
    pub quando: QuandoGancho,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ferramentas: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executar: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argumentos: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aviso: Option<String>,
    #[serde(default)]
    pub bloquear: bool,
}

/// Quantas vezes um gancho `ao_concluir` com `bloquear` devolve a resposta ao modelo.
pub const MAX_RODADAS_GANCHOS: u32 = 3;

impl Gancho {
    /// O gancho vale para a chamada `nome`?
    pub fn casa(&self, nome: &str) -> bool {
        self.ferramentas.is_empty() || self.ferramentas.iter().any(|p| casa_padrao(p, nome))
    }

    fn validar(&self, i: usize) -> Result<(), String> {
        let n = i + 1;
        if self.executar.is_none() && self.aviso.is_none() {
            return Err(format!("gancho {n}: diga `executar` ou `aviso`"));
        }
        if self.quando == QuandoGancho::AoConcluir && !self.ferramentas.is_empty() {
            return Err(format!(
                "gancho {n}: `ferramentas` não vale em `ao_concluir`"
            ));
        }
        if self.argumentos.as_ref().is_some_and(|a| !a.is_object()) {
            return Err(format!("gancho {n}: `argumentos` precisa ser uma tabela"));
        }
        Ok(())
    }
}

/// Confere a lista de ganchos do `bot.toml`.
pub fn validar_ganchos(g: &[Gancho]) -> Result<(), String> {
    if g.len() > MAX_GANCHOS {
        return Err(format!("no máximo {MAX_GANCHOS} ganchos"));
    }
    g.iter().enumerate().try_for_each(|(i, x)| x.validar(i))
}

/// `[pesquisa]` do `bot.toml` (F25.1d): o relatório final só é aceito com as citações
/// conferidas.
///
/// ```toml
/// [pesquisa]
/// min_fontes = 20   # fontes distintas, lidas com web.ler (por este agente ou um subagente) e citadas
/// max_rodadas = 2   # quantas vezes o relatório volta ao modelo para corrigir
/// sem_repetidos = true     # 104.6: resultado que diz o mesmo que outro já mostrado sai da lista
/// buscas_parecidas = true  # 104.12: a mesma busca com outras palavras avisa e depois não roda
/// responder_no_limite = true  # 104.10: no limite de voltas, escreve o que achou
/// trechos = true           # 104.9: a busca já traz os trechos das páginas
/// buscar_antes = true      # 104.11: pedido de pesquisa não é respondido sem busca
/// conferir_a_parte = true  # 104.7: outra chamada escolhe os resultados e confere a resposta
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoPesquisa {
    /// Liga a conferência. Cada fonte conta uma vez: URL citada no texto como `[n]`, listada
    /// no fim (`[n] título — URL`) e lida de verdade na execução.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_fontes: Option<u32>,
    /// Padrão 2, no máximo 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_rodadas: Option<u32>,
    /// 104.6: o resultado de `web.buscar` que diz o mesmo que outro já mostrado sai da lista.
    #[serde(default)]
    pub sem_repetidos: bool,
    /// 104.12: a mesma busca com outras palavras avisa na segunda vez e depois não roda.
    #[serde(default)]
    pub buscas_parecidas: bool,
    /// 104.10: no limite de voltas, uma última sem ferramentas escreve o que foi achado.
    #[serde(default)]
    pub responder_no_limite: bool,
    /// 104.11: pedido de pesquisa respondido sem busca volta uma vez ao modelo.
    #[serde(default)]
    pub buscar_antes: bool,
    /// 104.9: `web.buscar` traz os trechos das primeiras páginas e `web.ler` aceita `pergunta`.
    #[serde(default)]
    pub trechos: bool,
    /// 104.7: outra chamada, sem ver a conversa, escolhe os resultados e confere a resposta.
    #[serde(default)]
    pub conferir_a_parte: bool,
}

/// `[programador]` do `bot.toml` (F25.1l): o laço "testa, corrige, testa" e a revisão das
/// edições.
///
/// ```toml
/// [programador]
/// testar = "testes.rodar_isolado"   # roda antes de aceitar a resposta final
/// max_rodadas = 3                   # quantas vezes devolve a falha ao modelo
/// revisar_edicoes = true            # cada edição de arquivo pede aprovação, com o diff
/// regras = true                     # lê AGENTS.md/CLAUDE.md do repositório (F25.1i)
/// pre_commit = ["cargo fmt --check"] # roda isolado antes de cada git.commit; falha barra
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoProgramador {
    /// Ferramenta de testes que o agente roda sozinho quando o modelo diz que terminou e
    /// houve edição desde o último teste que passou. `None` = laço desligado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub testar: Option<String>,
    /// Quantas vezes a falha volta ao modelo antes de aceitar a resposta (padrão 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_rodadas: Option<u32>,
    /// `arquivos.escrever` e `arquivos.editar` pedem aprovação e o cartão mostra o diff.
    #[serde(default)]
    pub revisar_edicoes: bool,
    /// Lê as regras do repositório (`AGENTS.md` e `CLAUDE.md` da raiz e das subpastas que o
    /// agente toca) e segue (F25.1i).
    #[serde(default)]
    pub regras: bool,
    /// Comandos de pré-commit (Bash, no sandbox, com o espaço em `/work`): rodam antes de cada
    /// `git.commit`, e um que falha barra o commit (F25.1i).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pre_commit: Vec<String>,
}

impl SecaoProgramador {
    /// Os comandos de `pre_commit` como ganchos `antes_ferramenta` do `git.commit`, rodando
    /// com `codigo.executar` (o bot precisa ter essa ferramenta).
    pub fn ganchos_pre_commit(&self) -> Vec<Gancho> {
        self.pre_commit
            .iter()
            .filter(|c| !c.trim().is_empty())
            .map(|c| Gancho {
                quando: QuandoGancho::AntesFerramenta,
                ferramentas: vec!["git.commit".into()],
                executar: Some("codigo.executar".into()),
                argumentos: Some(serde_json::json!({"linguagem": "bash", "codigo": c})),
                aviso: Some(format!("Pré-commit `{c}` falhou; o commit não foi feito.")),
                bloquear: true,
            })
            .collect()
    }

    /// Algo da seção está ligado.
    pub fn ligado(&self) -> bool {
        self.testar.is_some() || self.revisar_edicoes || self.regras || !self.pre_commit.is_empty()
    }
}

/// `[http]` do `bot.toml`: o que `http.ler` e `http.requisitar` podem fazer (F28.7).
///
/// ```toml
/// [http]
/// hosts = ["api.github.com", "*.minhaempresa.com"]
/// segredos = ["GITHUB_TOKEN"]
/// ```
///
/// Sem `hosts`, as ferramentas alcançam qualquer endereço público, sem segredo nenhum. Com
/// `hosts`, só esses (`*.dominio` casa os subdomínios), e `{{cofre:NOME}}` passa a valer para
/// os nomes de `segredos` (`"*"` = todos os do cofre), sempre por HTTPS.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoHttp {
    #[serde(default)]
    pub hosts: Vec<String>,
    #[serde(default)]
    pub segredos: Vec<String>,
}

impl SecaoHttp {
    fn validar(&self) -> Result<(), String> {
        for h in &self.hosts {
            let h = h.trim();
            let resto = h.strip_prefix("*.").unwrap_or(h);
            if resto.is_empty()
                || resto.contains('*')
                || !resto
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b':')
            {
                return Err(format!(
                    "[http]: host inválido {h:?} (use \"api.exemplo.com\" ou \"*.exemplo.com\")"
                ));
            }
        }
        for n in &self.segredos {
            let n = n.trim();
            if n != "*"
                && (n.is_empty()
                    || !n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    || n.as_bytes()[0].is_ascii_digit())
            {
                return Err(format!("[http]: nome de segredo inválido {n:?}"));
            }
        }
        if !self.segredos.is_empty() && self.hosts.is_empty() {
            return Err(
                "[http]: `segredos` exige `hosts` (um segredo só vai para host listado)".into(),
            );
        }
        Ok(())
    }

    /// `host` casa algum dos `hosts`?
    pub fn host_permitido(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        self.hosts.iter().any(|p| {
            let p = p.trim().to_ascii_lowercase();
            match p.strip_prefix("*.") {
                Some(d) => host.ends_with(&format!(".{d}")),
                None => host == p,
            }
        })
    }

    /// O bot pode mandar o segredo `nome`?
    pub fn segredo_permitido(&self, nome: &str) -> bool {
        self.segredos
            .iter()
            .any(|s| s.trim() == "*" || s.trim() == nome)
    }
}

/// `[modelos]` do `bot.toml`: outros modelos além do principal.
///
/// Cada alvo é `"provedor"` (com o modelo padrão dele) ou `"provedor/modelo"`.
///
/// ```toml
/// [modelos]
/// reserva = ["openrouter/anthropic/claude-sonnet", "ollama/llama3.1"]
/// resumo = "openai/gpt-4o-mini"
/// ajudantes = ["ghostcli/zai-org/GLM-5.3-Flash"]
/// juiz = "ghostcli/claude-sonnet-5-5"
/// legendas = "openai/gpt-4o-mini"
/// economico = "ghostcli/zai-org/GLM-5.3-Flash"
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoModelos {
    /// Tentados em ordem quando o principal cai (fora do ar, sem cota, chave recusada).
    #[serde(default)]
    pub reserva: Vec<String>,
    /// Modelo barato para resumir o que sai do contexto.
    #[serde(default)]
    pub resumo: Option<String>,
    /// Liga o roteador sobre o principal e as reservas (F25.1k): `ordem`, `custo`,
    /// `latencia`, `tarefa` ou `recompensa` (F32.16) (ver `zylos_agente::roteador`).
    #[serde(default)]
    pub rotear: Option<String>,
    /// Modelos que o bot pode consultar com `modelo.perguntar` (direto ou de dentro de um
    /// programa do code mode). O primeiro é o padrão.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ajudantes: Vec<String>,
    /// Juiz de objetivo (F32.3): confere se a resposta final tem evidência de ferramenta.
    /// Use um modelo diferente do principal. Sem ele, vale só o juiz heurístico.
    #[serde(default)]
    pub juiz: Option<String>,
    /// Nível de raciocínio padrão do bot (F37.24): `baixo`, `medio`, `alto`, `muito_alto` ou
    /// `maximo`. Sem ele, o padrão do provedor. O chat pode trocar por conversa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raciocinio: Option<crate::raciocinio::NivelRaciocinio>,
    /// Modo rápido ou de prioridade por padrão (F37.25), onde o provedor oferece. Custa mais
    /// por token; o chat pode ligar ou desligar por mensagem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rapido: Option<bool>,
    /// Modelos (`provedor/modelo`) que outros tenants podem escolher no chat além do
    /// principal, das reservas e dos ajudantes (F37.23). O tenant da instalação escolhe
    /// qualquer modelo configurado.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permitidos: Vec<String>,
    /// Conselheiro (F37.9): modelo forte consultado só nos momentos difíceis, pela ferramenta
    /// `conselheiro.perguntar` e sozinho depois de 2 falhas de ferramenta seguidas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conselheiro: Option<String>,
    /// Quantas consultas ao conselheiro por execução (padrão 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conselheiro_max: Option<u32>,
    /// Modelo com visão que descreve imagens quando o principal não vê (F39.91).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legendas: Option<String>,
    /// F61.6: modelo barato para o fim do orçamento. Perto do teto de gasto (80%), as
    /// chamadas passam a ele, com aviso no rastro. Sem ele, vale a reserva mais barata que o
    /// principal pela tabela de preços; sem preços, não troca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub economico: Option<String>,
    /// CÓRTEX C12: só provedores desta máquina ou da rede de casa (principal, reservas, juiz,
    /// resumo, ajudantes, escolhido no chat). Principal fora de casa falha antes do 1º pedido.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sigilo: bool,
}

/// `"provedor/modelo"` → (provedor, Some(modelo)); `"provedor"` → (provedor, None).
/// O modelo pode ter barras (`openrouter/meta-llama/llama-3`): só a primeira separa.
pub fn separar_alvo(alvo: &str) -> Option<(String, Option<String>)> {
    let a = alvo.trim();
    let (p, m) = match a.split_once('/') {
        Some((p, m)) => (p.trim(), Some(m.trim()).filter(|m| !m.is_empty())),
        None => (a, None),
    };
    (!p.is_empty()).then(|| (p.to_string(), m.map(str::to_string)))
}

/// `[espaco]` do `bot.toml`: trabalhar numa pasta fixa (um repositório local) em vez de
/// uma pasta nova por execução. O gateway só aceita pasta dentro de `ZYLOS_PASTAS_APROVADAS`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoEspaco {
    #[serde(default)]
    pub pasta: Option<std::path::PathBuf>,
    /// Na pasta fixa o bot só lê: as ferramentas que escrevem somem. Sem isso, cada escrita
    /// na pasta real pede aprovação.
    #[serde(default)]
    pub somente_leitura: bool,
    /// F37.2: não ler `ZYLOS.md`, `AGENTS.md`, `CLAUDE.md` nem as regras da pasta (nem o
    /// `ZYLOS.md` da pasta de dados do zylos).
    #[serde(default)]
    pub ignorar_instrucoes: bool,
    /// Modo do sistema de arquivos virtual. `"disco"` (padrão) = comportamento atual,
    /// lê e escreve direto no disco. `"sobreposicao"` = overlay em memória; nada toca
    /// o disco até `arquivos.aplicar` com aprovação humana.
    #[serde(default)]
    pub modo: ModoEspaco,
}

/// Modo do espaço de trabalho (`[espaco] modo`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoEspaco {
    /// Lê e escreve direto no disco (comportamento atual).
    #[default]
    Disco,
    /// Overlay em memória: escritas ficam em RAM até `arquivos.aplicar`.
    Sobreposicao,
}

/// `[ferramentas]` do `bot.toml`: quais o bot pode usar. Aceita curinga no fim (`arquivos.*`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoFerramentas {
    /// Vazio = nenhuma ferramenta (o bot só conversa).
    #[serde(default)]
    pub permitidas: Vec<String>,
    /// Vence `permitidas`.
    #[serde(default)]
    pub negadas: Vec<String>,
}

/// `[limites]` do `bot.toml`. Ausente = padrão do agente.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoLimites {
    pub max_passos: Option<u32>,
    pub max_segundos: Option<u64>,
    pub max_custo_usd: Option<f64>,
    /// F71.44: tokens que uma execução do bot pode gastar, com os dos subagentes.
    pub max_tokens: Option<u64>,
    /// Quantos subagentes (`agente.delegar`) uma execução do bot pode criar ao todo
    /// (padrão 10; 0 desliga a delegação).
    pub max_subagentes: Option<u32>,
}

/// `[aprovacao]` do `bot.toml`: ferramentas que sempre ou nunca pedem aprovação humana.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoAprovacao {
    #[serde(default)]
    pub sempre: Vec<String>,
    #[serde(default)]
    pub nunca: Vec<String>,
    /// Prazo para uma pessoa decidir, em minutos (F15.6). Sem prazo, o pedido espera
    /// para sempre. Na metade do prazo sai um lembrete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prazo_minutos: Option<u64>,
    /// O que fazer quando o prazo vence: `negar` (o agente recebe "negado por tempo" e
    /// segue) ou `parar` (a execução é cancelada).
    #[serde(default, skip_serializing_if = "AoExpirar::e_padrao")]
    pub ao_expirar: AoExpirar,
    /// Revisor automático (F32.2, modo "inteligente"): `"provedor/modelo"` que resolve sozinho
    /// os pedidos de risco baixo e médio. Desligado por padrão. Pisos fixos (apagar, pagar,
    /// enviar para fora, segredos, irreversível, regra `sempre`) vão sempre para a pessoa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revisor: Option<String>,
    /// Modo de permissão (37.4): `manual`, `aceitar_edicoes` (padrão, o comportamento de
    /// sempre), `plano`, `automatico` ou `sem_perguntar`. A execução pode trocar de modo.
    #[serde(default, skip_serializing_if = "ModoPermissao::e_padrao")]
    pub modo: ModoPermissao,
    /// Regras que negam a chamada em qualquer modo, sem perguntar (37.4). Aceitam argumentos:
    /// `arquivos.escrever(caminho: src/**)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub negar: Vec<String>,
    /// Entradas de `sempre` que o gateway acrescentou sozinho por causa da pasta real (19.B8),
    /// não pela pessoa. Elas não barram o atalho de comando só de leitura (F39.2). Não é para
    /// escrever no `bot.toml`: o campo nunca é lido nem gravado (nem no `bot.toml` nem no
    /// checkpoint da execução), só preenchido pelo gateway; sem ele, a leitura volta a pedir
    /// aprovação. Gravado e não lido, ele quebrava o checkpoint (`deny_unknown_fields`):
    /// bifurcar e restaurar execução de bot com pasta real davam erro.
    #[serde(skip)]
    pub sempre_pasta_real: Vec<String>,
    /// F40.7: chamadas que saem da máquina, não têm volta ou pedem aprovação por padrão
    /// exigem que o agente declare `arriscada` (true/false) e por quê; as declaradas
    /// arriscadas passam por um juiz limpo (o mesmo modelo, sem a conversa) antes da pessoa.
    /// O juiz nunca libera: nega com o motivo ou manda para a pessoa. Desligado por padrão.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub juiz_risco: bool,
    /// Sobrescreve o custo declarado pela ferramenta (F35.2).
    /// Nome da ferramenta -> dólares por chamada; vence o custo declarado pela própria
    /// ferramenta; `0` marca como grátis uma ferramenta que se declara paga.
    ///
    /// Exemplo no `bot.toml`:
    /// ```toml
    /// [aprovacao.custos]
    /// "web.buscar" = 0.005
    /// ```
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub custos: std::collections::BTreeMap<String, f64>,
    /// Passos graves liberados sem o sim, com a supervisão desligada.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub liberados: Vec<crate::supervisao::PassoGrave>,
}

impl SecaoAprovacao {
    /// Retorna o custo efetivo de uma ferramenta.
    ///
    /// Se há entrada em `custos`, usa ela (só se finita e > 0; 0 ou inválido = grátis, `None`).
    /// Senão devolve `declarado` filtrado (finito e > 0).
    #[must_use]
    pub fn custo_da(&self, ferramenta: &str, declarado: Option<f64>) -> Option<f64> {
        if let Some(&c) = self.custos.get(ferramenta) {
            if c.is_finite() && c > 0.0 {
                return Some(c);
            }
            return None;
        }
        declarado.filter(|c| c.is_finite() && *c > 0.0)
    }
}

/// `[aprovacao] ao_expirar`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AoExpirar {
    /// O agente recebe a negação e decide o que fazer.
    #[default]
    Negar,
    /// A execução para.
    Parar,
}

impl AoExpirar {
    fn e_padrao(&self) -> bool {
        *self == Self::Negar
    }
}

/// `[egress]` do `bot.toml`: o que fazer quando os argumentos de uma ferramenta que manda
/// dados para fora contêm algo sensível.
///
/// Tipos: `segredo` (valor conhecido do operador), `chave_api`, `cpf`, `cnpj`, `cartao`,
/// `email`, `telefone`, `iban`. `bloquear` não tem aprovação possível; `aprovar` pede
/// aprovação humana mesmo que a ferramenta esteja em `[aprovacao] nunca`. Um tipo fora das
/// duas listas passa. `permitir_dominios`: chamadas cujas URLs são todas desses domínios
/// (ou subdomínios) não pedem aprovação por dado pessoal; segredos continuam bloqueados.
///
/// ```toml
/// [egress]
/// bloquear = ["segredo", "chave_api"]
/// aprovar = ["cpf", "cnpj", "cartao", "iban"]
/// permitir_dominios = ["minhaempresa.com.br"]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecaoEgress {
    #[serde(default = "egress_bloquear")]
    pub bloquear: Vec<String>,
    #[serde(default = "egress_aprovar")]
    pub aprovar: Vec<String>,
    #[serde(default)]
    pub permitir_dominios: Vec<String>,
}

/// Os tipos que o `[egress]` aceita (os mesmos de `zylos_egress::varredura::Tipo`).
pub const TIPOS_EGRESS: [&str; 9] = [
    "segredo",
    "chave_api",
    "cpf",
    "cnpj",
    "cartao",
    "email",
    "telefone",
    "iban",
    "senha",
];

impl SecaoEgress {
    fn validar(&self) -> Result<(), String> {
        for t in self.bloquear.iter().chain(&self.aprovar) {
            if !TIPOS_EGRESS.contains(&t.trim()) {
                return Err(format!(
                    "[egress]: tipo desconhecido {t:?} (use {})",
                    TIPOS_EGRESS.join(", ")
                ));
            }
        }
        Ok(())
    }
}

fn egress_bloquear() -> Vec<String> {
    vec!["segredo".into(), "chave_api".into()]
}

fn egress_aprovar() -> Vec<String> {
    ["cpf", "cnpj", "cartao", "iban", "senha"]
        .map(String::from)
        .to_vec()
}

impl Default for SecaoEgress {
    fn default() -> Self {
        SecaoEgress {
            bloquear: egress_bloquear(),
            aprovar: egress_aprovar(),
            permitir_dominios: Vec::new(),
        }
    }
}

/// O que o laço de agente precisa saber do bot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigAgente {
    pub ferramentas: SecaoFerramentas,
    pub limites: SecaoLimites,
    pub aprovacao: SecaoAprovacao,
    pub espaco: SecaoEspaco,
    pub modelos: SecaoModelos,
    /// `suporta_ferramentas` do `bot.toml`; `None` = vale o da ficha do provedor.
    pub suporta_ferramentas: Option<crate::provedores::SuporteFerramentas>,
    pub egress: SecaoEgress,
    pub programador: SecaoProgramador,
    pub pesquisa: SecaoPesquisa,
    /// `[[ganchos]]` do ciclo de vida (F25.1h).
    pub ganchos: Vec<Gancho>,
    pub http: SecaoHttp,
    pub codigo_modo: SecaoCodigoModo,
    pub encerrar: SecaoEncerrar,
    pub contexto: SecaoContexto,
    /// `[mobile]` (F29 D3): modo rápido ou cuidadoso.
    pub mobile: SecaoMobile,
    /// Injeção automática de memória/perfil no prompt (ver [`SecaoMemoriaPrompt`]).
    pub memoria_prompt: SecaoMemoriaPrompt,
}

/// `nome` casa com `padrao`? Os segmentos são separados por ponto; `*` casa um segmento
/// (`integracoes.*.enviar`) e, no fim, um ou mais (`arquivos.*`). `*` sozinho casa tudo.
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
        } else if ns.get(i) != Some(seg) {
            return false;
        }
    }
    ps.len() == ns.len()
}

impl SecaoFerramentas {
    /// O bot pode usar a ferramenta `nome`?
    pub fn permite(&self, nome: &str) -> bool {
        self.permitidas.iter().any(|p| casa_padrao(p, nome))
            && !self.negadas.iter().any(|p| casa_padrao(p, nome))
    }
}

/// Mais caracteres que isto no nome de exibição: o resto é cortado.
pub const LIMITE_NOME_EXIBICAO: usize = 40;

/// Nome de exibição pronto para a tela: sem espaço nas pontas, no máximo
/// [`LIMITE_NOME_EXIBICAO`] caracteres; vazio ou com caractere de controle (quebra de linha,
/// escape de terminal) vira `None` e a tela usa o nome da pasta.
fn limpar_nome_exibicao(bruto: &str) -> Option<String> {
    let t = bruto.trim();
    if t.is_empty() || t.chars().any(char::is_control) {
        return None;
    }
    Some(t.chars().take(LIMITE_NOME_EXIBICAO).collect())
}

/// Um bot lido do disco.
#[derive(Debug, Clone, PartialEq)]
pub struct Bot {
    pub nome: String,
    pub provedor: String,
    pub modelo: Option<String>,
    pub nome_exibicao: Option<String>,
    pub alma: String,
    pub agente: ConfigAgente,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroBot {
    NomeInvalido,
    Inexistente,
    MalFeito(String),
}

/// Nome de bot: `a-z`, `0-9` e `-`, até 64, sem começar com `-`. Impede que o
/// nome saia da pasta dos bots (`..`, `\`, `/`, `:`).
pub fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 64
        && !nome.starts_with('-')
        && nome
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn ler_arquivo(caminho: &Path, limite: usize, rotulo: &str) -> Result<String, ErroBot> {
    texto::ler(caminho, Some(limite)).map_err(|e| match e {
        ErroTexto::Inexistente => ErroBot::MalFeito(format!("falta o arquivo {rotulo}")),
        outro => ErroBot::MalFeito(format!("{rotulo}: {outro}")),
    })
}

/// Lê o bot `nome` de `pasta_bots`.
pub fn carregar(pasta_bots: &Path, nome: &str) -> Result<Bot, ErroBot> {
    if !nome_valido(nome) {
        return Err(ErroBot::NomeInvalido);
    }
    let pasta = pasta_bots.join(nome);
    if !pasta.is_dir() {
        return Err(ErroBot::Inexistente);
    }
    let txt = ler_arquivo(&pasta.join("bot.toml"), LIMITE_BOT_TOML, "bot.toml")?;
    let cfg: BotToml = toml::from_str(&txt)
        .map_err(|e| ErroBot::MalFeito(format!("bot.toml inválido: {}", e.message())))?;
    cfg.egress.validar().map_err(ErroBot::MalFeito)?;
    validar_ganchos(&cfg.ganchos).map_err(ErroBot::MalFeito)?;
    cfg.http.validar().map_err(ErroBot::MalFeito)?;
    for r in cfg
        .aprovacao
        .sempre
        .iter()
        .chain(&cfg.aprovacao.nunca)
        .chain(&cfg.aprovacao.negar)
    {
        validar_regra(r).map_err(|m| ErroBot::MalFeito(format!("[aprovacao] regra {r:?}: {m}")))?;
    }
    let alma = ler_arquivo(&pasta.join("ALMA.md"), LIMITE_ALMA, "ALMA.md")?;
    let modelo = cfg
        .modelo
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty());
    let bot = Bot {
        nome: nome.to_string(),
        provedor: cfg.provedor.trim().to_string(),
        modelo,
        nome_exibicao: cfg.nome_exibicao.as_deref().and_then(limpar_nome_exibicao),
        alma,
        agente: ConfigAgente {
            ferramentas: cfg.ferramentas,
            limites: cfg.limites,
            aprovacao: cfg.aprovacao,
            espaco: cfg.espaco,
            modelos: cfg.modelos,
            suporta_ferramentas: cfg.suporta_ferramentas,
            egress: cfg.egress,
            programador: cfg.programador,
            pesquisa: cfg.pesquisa,
            ganchos: cfg.ganchos,
            http: cfg.http,
            codigo_modo: cfg.codigo_modo,
            encerrar: cfg.encerrar,
            contexto: cfg.contexto,
            mobile: cfg.mobile,
            memoria_prompt: cfg.memoria_prompt.clone(),
        },
    };
    bot.agente
        .memoria_prompt
        .validar()
        .map_err(|m| ErroBot::MalFeito(format!("{}: {m}", nome)))?;
    Ok(bot)
}

/// Mais bots que isto na pasta: o resto é ignorado (a lista vai inteira para a tela).
pub const LIMITE_LISTA: usize = 200;

/// Um bot como aparece na lista: sem a `ALMA.md` (é grande e é do próprio bot).
#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct InfoBot {
    pub nome: String,
    pub provedor: Option<String>,
    pub modelo: Option<String>,
    /// Nome para mostrar, se o `bot.toml` define um; senão a tela usa `nome`.
    pub nome_exibicao: Option<String>,
    /// Por que o bot não pode responder (sem `bot.toml`, sem `ALMA.md`, ...), quando não pode.
    pub problema: Option<String>,
}

/// Os bots de `pasta_bots`, em ordem de nome. Pasta que não existe = nenhum bot.
/// Subpasta com nome inválido é ignorada; bot mal feito aparece com o `problema`.
pub fn listar(pasta_bots: &Path) -> Vec<InfoBot> {
    let Ok(entradas) = std::fs::read_dir(pasta_bots) else {
        return Vec::new();
    };
    let mut nomes: Vec<String> = entradas
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| nome_valido(n))
        .collect();
    nomes.sort();
    nomes.truncate(LIMITE_LISTA);
    nomes
        .into_iter()
        .map(|nome| match carregar(pasta_bots, &nome) {
            Ok(b) => InfoBot {
                nome,
                provedor: Some(b.provedor),
                modelo: b.modelo,
                nome_exibicao: b.nome_exibicao,
                problema: None,
            },
            Err(e) => InfoBot {
                nome,
                provedor: None,
                modelo: None,
                nome_exibicao: None,
                problema: Some(match e {
                    ErroBot::MalFeito(m) => m,
                    ErroBot::NomeInvalido => "nome inválido".to_string(),
                    ErroBot::Inexistente => "pasta sumiu".to_string(),
                }),
            },
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_bots_em_ordem_e_aponta_o_mal_feito() {
        let t = tempfile::tempdir().unwrap();
        assert!(listar(&t.path().join("nao-existe")).is_empty());
        bot(
            t.path(),
            "vigia",
            "provedor = \"groq\"\nmodelo = \"m\"\n",
            Some(b"a"),
        );
        bot(
            t.path(),
            "arquivista",
            "provedor = \"openai\"\n",
            Some(b"a"),
        );
        bot(t.path(), "sem-alma", "provedor = \"openai\"\n", None);
        std::fs::create_dir_all(t.path().join("Nome Invalido")).unwrap();
        std::fs::write(t.path().join("solto.txt"), "x").unwrap();
        let l = listar(t.path());
        let nomes: Vec<_> = l.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, ["arquivista", "sem-alma", "vigia"]);
        assert_eq!(l[0].provedor.as_deref(), Some("openai"));
        assert_eq!(l[0].problema, None);
        assert!(l[1].problema.as_deref().unwrap().contains("ALMA.md"));
        assert_eq!(l[2].modelo.as_deref(), Some("m"));
    }

    #[test]
    fn ganchos_lidos_e_conferidos() {
        let t = tempfile::tempdir().unwrap();
        bot(
            t.path(),
            "dev",
            "provedor = \"openai\"\n\n[[ganchos]]\nquando = \"depois_ferramenta\"\nferramentas = [\"arquivos.*\"]\nexecutar = \"testes.rodar_isolado\"\nargumentos = { comando = \"cargo fmt --check\" }\nbloquear = true\n\n[[ganchos]]\nquando = \"antes_ferramenta\"\nferramentas = [\"git.push\"]\naviso = \"abra um PR\"\nbloquear = true\n",
            Some(b"a"),
        );
        let b = carregar(t.path(), "dev").unwrap();
        let g = &b.agente.ganchos;
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].quando, QuandoGancho::DepoisFerramenta);
        assert!(g[0].casa("arquivos.escrever") && !g[0].casa("web.ler"));
        assert_eq!(
            g[0].argumentos.as_ref().unwrap()["comando"],
            "cargo fmt --check"
        );
        assert!(g[1].casa("git.push") && g[1].bloquear);
        for (toml, erro) in [
            ("[[ganchos]]\nquando = \"ao_concluir\"\n", "executar"),
            (
                "[[ganchos]]\nquando = \"ao_concluir\"\nferramentas = [\"x\"]\naviso = \"a\"\n",
                "ferramentas",
            ),
            (
                "[[ganchos]]\nquando = \"nunca\"\naviso = \"a\"\n",
                "inválido",
            ),
        ] {
            bot(
                t.path(),
                "ruim",
                &format!("provedor = \"openai\"\n{toml}"),
                Some(b"a"),
            );
            let e = carregar(t.path(), "ruim").unwrap_err();
            assert!(format!("{e:?}").contains(erro), "{toml}: {e:?}");
        }
    }

    fn bot(pasta: &Path, nome: &str, toml: &str, alma: Option<&[u8]>) {
        let d = pasta.join(nome);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("bot.toml"), toml).unwrap();
        if let Some(a) = alma {
            std::fs::write(d.join("ALMA.md"), a).unwrap();
        }
    }

    #[test]
    fn nome_de_exibicao_e_limpo_e_opcional() {
        let t = tempfile::tempdir().unwrap();
        bot(
            t.path(),
            "vigia",
            "provedor = \"groq\"\nnome_exibicao = \"  Vigia da Noite \"\n",
            Some(b"a"),
        );
        bot(t.path(), "arq", "provedor = \"openai\"\n", Some(b"a"));
        bot(
            t.path(),
            "linha",
            "provedor = \"openai\"\nnome_exibicao = \"a\\nb\"\n",
            Some(b"a"),
        );
        bot(
            t.path(),
            "comprido",
            &format!(
                "provedor = \"openai\"\nnome_exibicao = \"{}\"\n",
                "x".repeat(100)
            ),
            Some(b"a"),
        );
        bot(
            t.path(),
            "vazio",
            "provedor = \"openai\"\nnome_exibicao = \"   \"\n",
            Some(b"a"),
        );
        let l = listar(t.path());
        let por = |n: &str| {
            l.iter()
                .find(|b| b.nome == n)
                .unwrap()
                .nome_exibicao
                .clone()
        };
        assert_eq!(por("vigia").as_deref(), Some("Vigia da Noite"));
        assert_eq!(por("arq"), None);
        assert_eq!(
            por("linha"),
            None,
            "caractere de controle: usa o nome da pasta"
        );
        assert_eq!(
            por("comprido").unwrap().chars().count(),
            LIMITE_NOME_EXIBICAO
        );
        assert_eq!(por("vazio"), None);
    }

    #[test]
    fn le_bot_com_bom() {
        let t = tempfile::tempdir().unwrap();
        bot(
            t.path(),
            "vigia",
            "\u{feff}provedor = \"groq\"\nmodelo = \"m\"\n",
            Some(b"\xEF\xBB\xBFVoce vigia."),
        );
        let b = carregar(t.path(), "vigia").unwrap();
        assert_eq!(b.provedor, "groq");
        assert_eq!(b.modelo.as_deref(), Some("m"));
        assert_eq!(b.alma, "Voce vigia.");
    }

    #[test]
    fn nomes_que_saem_da_pasta_sao_recusados() {
        let t = tempfile::tempdir().unwrap();
        for n in ["..", "../x", "a\\b", "a/b", "C:", "Vigia", "-a", "", "a b"] {
            assert_eq!(carregar(t.path(), n), Err(ErroBot::NomeInvalido), "{n:?}");
        }
        assert!(nome_valido("vigia-2"));
    }

    #[test]
    fn inexistente_e_mal_feito() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(carregar(t.path(), "nada"), Err(ErroBot::Inexistente));
        bot(t.path(), "sem-alma", "provedor = \"groq\"\n", None);
        assert!(
            matches!(carregar(t.path(), "sem-alma"), Err(ErroBot::MalFeito(m)) if m.contains("ALMA.md"))
        );
        bot(
            t.path(),
            "campo",
            "provedor = \"groq\"\nchave = \"sk\"\n",
            Some(b"a"),
        );
        assert!(matches!(
            carregar(t.path(), "campo"),
            Err(ErroBot::MalFeito(_))
        ));
        bot(
            t.path(),
            "grande",
            "provedor = \"groq\"\n",
            Some(&vec![b'a'; LIMITE_ALMA + 1]),
        );
        assert!(
            matches!(carregar(t.path(), "grande"), Err(ErroBot::MalFeito(m)) if m.contains("limite"))
        );
        bot(
            t.path(),
            "utf16",
            "provedor = \"groq\"\n",
            Some(b"\xFF\xFEa\0"),
        );
        assert!(
            matches!(carregar(t.path(), "utf16"), Err(ErroBot::MalFeito(m)) if m.contains("UTF-16"))
        );
    }
}

#[cfg(test)]
mod testes_agente {
    use super::*;

    #[test]
    fn separa_provedor_e_modelo() {
        assert_eq!(separar_alvo("openai"), Some(("openai".into(), None)));
        assert_eq!(
            separar_alvo(" openrouter/meta-llama/llama-3 "),
            Some(("openrouter".into(), Some("meta-llama/llama-3".into())))
        );
        assert_eq!(separar_alvo("ollama/"), Some(("ollama".into(), None)));
        assert_eq!(separar_alvo("/x"), None);
        assert_eq!(separar_alvo(""), None);
    }

    #[test]
    fn padroes_de_ferramenta() {
        assert!(casa_padrao("web.ler", "web.ler"));
        assert!(!casa_padrao("web.ler", "web.lerx"));
        assert!(casa_padrao("arquivos.*", "arquivos.ler"));
        assert!(casa_padrao("arquivos.*", "arquivos.sub.ler"));
        assert!(!casa_padrao("arquivos.*", "arquivos"));
        assert!(!casa_padrao("arquivos.*", "arquivosx.ler"));
        assert!(casa_padrao("*", "qualquer.coisa"));
        assert!(casa_padrao(
            "integracoes.*.enviar",
            "integracoes.slack.enviar"
        ));
        assert!(!casa_padrao(
            "integracoes.*.enviar",
            "integracoes.slack.ler"
        ));
        assert!(!casa_padrao("integracoes.*.enviar", "integracoes.enviar"));
        let s = SecaoFerramentas {
            permitidas: vec!["integracoes.*".into()],
            negadas: vec!["integracoes.slack.enviar".into()],
        };
        assert!(s.permite("integracoes.notion.ler"));
        assert!(!s.permite("integracoes.slack.enviar"));
        assert!(!SecaoFerramentas::default().permite("web.ler"));
    }

    #[test]
    fn bot_toml_com_secoes_de_agente() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("ag");
        std::fs::create_dir(&p).unwrap();
        std::fs::write(
            p.join("bot.toml"),
            "provedor = \"anthropic\"\n[ferramentas]\npermitidas = [\"web.*\"]\n[limites]\nmax_passos = 7\nmax_custo_usd = 0.5\nmax_subagentes = 3\n[aprovacao]\nsempre = [\"codigo.executar\"]\n",
        )
        .unwrap();
        std::fs::write(p.join("ALMA.md"), "oi").unwrap();
        let b = carregar(d.path(), "ag").unwrap();
        assert!(b.agente.ferramentas.permite("web.ler"));
        assert_eq!(b.agente.limites.max_passos, Some(7));
        assert_eq!(b.agente.limites.max_subagentes, Some(3));
        assert_eq!(b.agente.limites.max_custo_usd, Some(0.5));
        assert_eq!(
            b.agente.aprovacao.sempre,
            vec!["codigo.executar".to_string()]
        );
        assert_eq!(b.agente.egress, SecaoEgress::default());
        std::fs::write(
            p.join("bot.toml"),
            "provedor = \"x\"\n[egress]\nbloquear = [\"segredo\", \"cpf\"]\naprovar = []\npermitir_dominios = [\"a.com\"]\n",
        )
        .unwrap();
        let b = carregar(d.path(), "ag").unwrap();
        assert_eq!(b.agente.egress.bloquear, ["segredo", "cpf"]);
        assert!(b.agente.egress.aprovar.is_empty());
        std::fs::write(
            p.join("bot.toml"),
            "provedor = \"x\"\n[egress]\nbloquear = [\"placa_de_carro\"]\n",
        )
        .unwrap();
        assert!(
            matches!(carregar(d.path(), "ag"), Err(ErroBot::MalFeito(m)) if m.contains("placa_de_carro"))
        );
        std::fs::write(
            p.join("bot.toml"),
            "provedor = \"x\"\n[limites]\nmax_passo = 1\n",
        )
        .unwrap();
        assert!(matches!(
            carregar(d.path(), "ag"),
            Err(ErroBot::MalFeito(_))
        ));
    }

    #[test]
    fn ghostcli_liga_o_code_mode_e_serve_de_ajudante() {
        let cat = crate::provedores::Catalogo::carregar(None).unwrap();
        let g = cat.achar("ghostcli").unwrap();
        assert!(SecaoCodigoModo::default().ligado("ghostcli", g.suporta_ferramentas));
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("g");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"ghostcli\"\n[modelos]\najudantes = [\"ghostcli/zai-org/GLM-5.3-Flash\"]\n",
        )
        .unwrap();
        let bot = carregar(d.path(), "g").unwrap();
        assert_eq!(
            bot.agente.modelos.ajudantes,
            vec!["ghostcli/zai-org/GLM-5.3-Flash".to_string()]
        );
    }

    #[test]
    fn codigo_modo() {
        use crate::provedores::SuporteFerramentas as S;
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("cm");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        let bot = carregar(d.path(), "cm").unwrap();
        assert_eq!(bot.agente.codigo_modo.modo, ModoCodigo::Auto);
        assert!(bot.agente.codigo_modo.ligado("anthropic", S::Auto));
        assert!(!bot.agente.codigo_modo.ligado("ollama", S::Sim));
        assert!(!bot.agente.codigo_modo.ligado("openai", S::Nao));
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[codigo_modo]\nmodo = \"sempre\"\nmax_chamadas = 9\n",
        )
        .unwrap();
        let bot = carregar(d.path(), "cm").unwrap();
        assert!(bot.agente.codigo_modo.ligado("ollama", S::Nao));
        assert_eq!(bot.agente.codigo_modo.max_chamadas, Some(9));
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[codigo_modo]\nmodo = \"talvez\"\n",
        )
        .unwrap();
        assert!(carregar(d.path(), "cm").is_err());
    }

    #[test]
    fn secao_encerrar() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("en");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        let bot = carregar(d.path(), "en").unwrap();
        assert!(bot.agente.encerrar.testar);
        assert!(!bot.agente.encerrar.exigir_mudanca);
        assert!(bot.agente.encerrar.verificar_coordenador);
        assert!(bot.agente.encerrar.simplificar);
        assert!(bot.agente.encerrar.podar_testes);
        let e = bot.agente.encerrar;
        assert!(e.conferir_leitura && e.conferir_partes && e.conferir_fatos);
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[encerrar]\ntestar = false\nexigir_mudanca = true\nsimplificar = false\npodar_testes = false\n",
        )
        .unwrap();
        let bot = carregar(d.path(), "en").unwrap();
        assert!(!bot.agente.encerrar.testar);
        assert!(bot.agente.encerrar.exigir_mudanca);
        assert!(!bot.agente.encerrar.simplificar);
        assert!(!bot.agente.encerrar.podar_testes);
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[encerrar]\ncompilar = true\n",
        )
        .unwrap();
        assert!(carregar(d.path(), "en").is_err());
    }

    #[test]
    fn secao_pesquisa() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("pq");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        let ler = |t: &str| {
            std::fs::write(b.join("bot.toml"), format!("provedor = \"x\"\n{t}")).unwrap();
            carregar(d.path(), "pq").map(|b| b.agente.pesquisa)
        };
        assert_eq!(ler("").unwrap(), SecaoPesquisa::default());
        let p = ler("[pesquisa]\nsem_repetidos = true\n").unwrap();
        assert!(p.sem_repetidos && !p.buscas_parecidas);
        assert!(ler("[pesquisa]\nsem_repetido = true\n").is_err());
    }

    #[test]
    fn secao_contexto() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("cx");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        let bot = carregar(d.path(), "cx").unwrap();
        assert_eq!(bot.agente.contexto, SecaoContexto::default());
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[contexto]\nobservacoes_apos_turnos = 2\nresultados_inteiros = 5\nrecomeco_tokens = 32000\nexperiencia = true\ncatalogo_memoria = true\nrecuperacao = true\n",
        )
        .unwrap();
        let bot = carregar(d.path(), "cx").unwrap();
        assert_eq!(bot.agente.contexto.observacoes_apos_turnos, 2);
        assert_eq!(bot.agente.contexto.resultados_inteiros, 5);
        assert_eq!(bot.agente.contexto.recomeco_tokens, 32_000);
        assert!(bot.agente.contexto.experiencia);
        assert!(bot.agente.contexto.catalogo_memoria);
        assert!(bot.agente.contexto.recuperacao);
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[contexto]\nturnos = 1\n",
        )
        .unwrap();
        assert!(carregar(d.path(), "cx").is_err());
    }

    #[test]
    fn secao_mobile() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("cel");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        let bot = carregar(d.path(), "cel").unwrap();
        assert_eq!(bot.agente.mobile.modo, ModoMobile::Rapido);
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[mobile]\nmodo = \"cuidadoso\"\n",
        )
        .unwrap();
        let bot = carregar(d.path(), "cel").unwrap();
        assert_eq!(bot.agente.mobile.modo, ModoMobile::Cuidadoso);
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[mobile]\nmodo = \"lento\"\n",
        )
        .unwrap();
        assert!(carregar(d.path(), "cel").is_err());
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[mobile]\nvoz = \"grave\"\n",
        )
        .unwrap();
        assert!(carregar(d.path(), "cel").is_err());
    }

    #[test]
    fn aprovacao_juiz_risco() {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("jr");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(b.join("bot.toml"), "provedor = \"x\"\n").unwrap();
        assert!(
            !carregar(d.path(), "jr")
                .unwrap()
                .agente
                .aprovacao
                .juiz_risco
        );
        std::fs::write(
            b.join("bot.toml"),
            "provedor = \"x\"\n[aprovacao]\njuiz_risco = true\n",
        )
        .unwrap();
        assert!(
            carregar(d.path(), "jr")
                .unwrap()
                .agente
                .aprovacao
                .juiz_risco
        );
    }
}

#[cfg(test)]
mod testes_legendas {
    use super::*;

    #[test]
    fn secao_modelos_legendas() {
        let modelos: SecaoModelos =
            toml::from_str("legendas = \"openai/gpt-4o-mini\"").expect("parse");
        assert_eq!(modelos.legendas.as_deref(), Some("openai/gpt-4o-mini"));
    }

    /// Aceite com modelo real: o campo ia para o checkpoint e não voltava (`deny_unknown_fields`),
    /// e bifurcar uma execução de bot com pasta real dava "não leu o checkpoint".
    #[test]
    fn sempre_pasta_real_nao_vai_ao_checkpoint_nem_vem_do_bot_toml() {
        let a = SecaoAprovacao {
            sempre: vec!["codigo.executar".into()],
            sempre_pasta_real: vec!["codigo.executar".into()],
            ..Default::default()
        };
        let json = serde_json::to_string(&a).unwrap();
        assert!(!json.contains("sempre_pasta_real"), "{json}");
        let volta: SecaoAprovacao = serde_json::from_str(&json).unwrap();
        assert!(volta.sempre_pasta_real.is_empty());
        assert_eq!(volta.sempre, a.sempre);
        assert!(toml::from_str::<SecaoAprovacao>("sempre_pasta_real = [\"x\"]").is_err());
    }
}

#[cfg(test)]
mod testes_custos {
    use super::SecaoAprovacao;

    #[test]
    fn bot_vence_declarado() {
        let s: SecaoAprovacao =
            toml::from_str("[custos]\n\"web.buscar\" = 0.005").expect("toml valido");
        assert_eq!(s.custo_da("web.buscar", Some(1.0)), Some(0.005));
    }

    #[test]
    fn zero_no_bot_eh_gratis() {
        let s: SecaoAprovacao =
            toml::from_str("[custos]\n\"web.buscar\" = 0.0").expect("toml valido");
        assert_eq!(s.custo_da("web.buscar", Some(1.0)), None);
    }

    #[test]
    fn sem_entrada_usa_declarado() {
        let s: SecaoAprovacao = toml::from_str("[custos]\n\"outra\" = 0.1").expect("toml valido");
        assert_eq!(s.custo_da("web.buscar", Some(0.5)), Some(0.5));
    }

    #[test]
    fn declarado_invalido_retorna_none() {
        let s = SecaoAprovacao::default();
        assert_eq!(s.custo_da("web.buscar", Some(f64::NAN)), None);
        assert_eq!(s.custo_da("web.buscar", Some(f64::INFINITY)), None);
        assert_eq!(s.custo_da("web.buscar", Some(-1.0)), None);
        assert_eq!(s.custo_da("web.buscar", Some(0.0)), None);
    }
}
