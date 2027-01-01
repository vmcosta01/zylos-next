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
//! `testar` só vale quando o bot tem `testes.rodar` entre as ferramentas e há o que testar
//! ([`ha_o_que_testar`]): escrever um texto numa pasta sem projeto não pede testes.
//!
//! Com `simplificar` ligado (padrão), a verificação pede também uma passada do simplificador
//! de código (versão zylos do code-simplifier da Anthropic), uma vez por execução, só na
//! execução principal e só se o bot pode delegar; depois os testes rodam de novo. O
//! simplificador não muda comportamento e o que quebrar teste é desfeito.

use std::path::Path;

/// Nome da ferramenta que compila e testa o projeto.
pub const TESTES: &str = "testes.rodar";
/// Perfil embutido que simplifica o código que mudou, sem mudar o que ele faz.
pub const SIMPLIFICADOR: &str = "simplificador-codigo";
/// Perfil embutido que confere se um teste guarda comportamento (skill prune-tests).
pub const PODA: &str = "verificador-poda";
/// Ferramentas que rodam código e dizem em `dados.mudou_arquivos` se algum arquivo do projeto
/// mudou: sem mudança, a chamada não pede testes nem arremate.
pub const RODAM_CODIGO: &[&str] = &[
    "codigo.executar",
    "codigo.executar_comparado",
    "codigo.executar_wasm",
    "codigo.executar_wsl",
    zylos_ferramentas::programa::PROGRAMA,
];
/// Grupos que não escrevem no conteúdo testado: controle de versão, GitHub, coordenador de
/// projeto (chat, reações, registro), memória, recados entre agentes e celular, além dos
/// próprios testes (que rodam código mas não contam como mudança).
const NAO_MUDAM_CONTEUDO: &[&str] = &[
    "git", "prs", "testes", "projeto", "memoria", "agentes", "mobile",
];

/// A chamada pode ter mudado arquivos do espaço de trabalho? Vale o que a ferramenta declara
/// (grava arquivo ou roda código aqui, como `codigo.*` e os programas do code mode, que
/// chamam ferramentas por dentro) e qualquer outra com efeito `escrita_local` (plugins,
/// ferramentas novas), fora dos grupos de versão e dos próprios testes. Um servidor MCP roda
/// em outro processo (não declara rodar código aqui): conta só pelo efeito que anuncia.
pub fn escreve_ferramenta(perfil: Option<&zylos_ferramentas::Perfil>) -> bool {
    let Some(p) = perfil else {
        return false;
    };
    if NAO_MUDAM_CONTEUDO.contains(&p.grupo()) {
        return false;
    }
    let c = &p.capacidades;
    c.grava_arquivos || c.roda_codigo || p.efeito == zylos_ferramentas::Efeito::EscritaLocal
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

/// A chamada pede um veredito ao verificador de poda?
pub fn delegou_poda(nome: &str, argumentos: &serde_json::Value) -> bool {
    nome == "agente.delegar" && argumentos["perfil"].as_str() == Some(PODA)
}

/// Falhas do simplificador até o PR poder abrir sem ele, com o pedido do sim da pessoa: um
/// simplificador quebrado não prende o bot.
pub const MAX_FALHAS_SIMPLIFICADOR: u32 = 2;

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
    /// Algum `testes.rodar` chegou a rodar os testes (deu verde ou vermelho).
    #[serde(default)]
    pub teste_deu_veredito: bool,
    /// Já pediu (ou já houve) a delegação ao simplificador nesta execução.
    #[serde(default)]
    pub simplificou: bool,
    /// O simplificador rodou e nenhum arquivo NOVO foi mexido depois.
    #[serde(default)]
    pub simplificado: bool,
    /// A tarefa pede plano escrito e não há um valendo (posto pelo laço antes de [`decidir`]).
    #[serde(skip)]
    pub sem_plano: bool,
    /// Quantas vezes o simplificador foi chamado e falhou.
    #[serde(default)]
    pub simplificador_falhou: u32,
    /// Motivo da última tentativa de abrir o pull request que falhou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr_recusado: Option<String>,
    /// O modelo já soube, ao querer terminar, que a última tentativa falhou.
    #[serde(default)]
    pub avisou_pr: bool,
    /// `testes.rodar` que passou para segundo plano (id do processo) e ainda não deu veredito.
    /// Mudança de arquivo depois dele o invalida.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teste_em_fundo: Option<String>,
    /// Avisos já dados nesta execução (não zeram quando o modelo volta a trabalhar).
    #[serde(default)]
    pub avisos: u32,
    /// Arquivos (relativos à pasta da execução) que a execução gravou: onde procurar esboço
    /// (CÓRTEX C6) e asserções a menos (C1) antes de encerrar.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub editados: std::collections::BTreeSet<String>,
    /// Vezes que o agente quis terminar com esboço nos arquivos editados (C6).
    #[serde(default)]
    pub insistencias_esboco: u32,
    /// Vezes que o agente quis terminar com testes mais fracos que no último commit (C1).
    #[serde(default)]
    pub avisos_catraca: u32,
    /// Testes que o verificador de poda aprovou tirar: a catraca não os pede de volta.
    #[serde(default)]
    pub podados: usize,
}

/// Teto de arquivos lembrados em [`Estado::editados`].
pub const MAX_EDITADOS: usize = 200;

impl Estado {
    pub fn vazio(&self) -> bool {
        *self == Estado::default()
    }

    /// Registra um arquivo mexido: um caminho novo invalida a simplificação (a que já foi
    /// mexido não pede outra passada: corrigir o que o simplificador quebrou não é arquivo novo).
    /// Documento não conta: o registro do pull request costuma ser escrito depois da passada.
    pub fn editou(&mut self, caminho: String) {
        if self.editados.contains(&caminho) {
            return;
        }
        if !zylos_ferramentas::eh_documento(&caminho) {
            self.simplificado = false;
        }
        if self.editados.len() < MAX_EDITADOS {
            self.editados.insert(caminho);
        }
    }

    /// O modelo tentou abrir o pull request; `recusa`: por que não abriu. Recusa do GitHub por
    /// já haver um aberto no mesmo ramo não conta: ele existe.
    pub fn tentou_abrir_pr(&mut self, recusa: Option<&str>) {
        self.pr_recusado = recusa
            .filter(|motivo| !motivo.contains("pull request already exists"))
            .map(|motivo| motivo.chars().take(300).collect());
    }

    /// O simplificador rodou; `erro`: não terminou.
    pub fn simplificador_voltou(&mut self, erro: bool) {
        if erro {
            self.simplificador_falhou += 1;
        } else {
            self.simplificado = true;
            self.simplificador_falhou = 0;
        }
    }

    /// Um subagente que não pode rodar testes mudou arquivos: o teste verde de antes não vale
    /// mais, e quem chamou testa.
    pub fn filha_deixou_sem_testar(&mut self) {
        self.sujo = true;
        self.teste_em_fundo = None;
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
            self.teste_em_fundo = None;
        }
        if RODAM_CODIGO.contains(&ferramenta) && escreve_arquivo && rodou && !erro {
            self.simplificado = false;
        }
        if ferramenta == TESTES {
            self.teste_em_fundo = None;
            if !rodou {
                self.negado = true;
            } else {
                self.teste_deu_veredito |= passou_teste.is_some();
                let passou = passou_teste.unwrap_or(!erro) && !erro;
                self.ultimo_teste = Some(passou);
                if passou {
                    self.sujo = false;
                }
            }
        }
    }

    /// `testes.rodar` foi para segundo plano: ainda não é verde nem vermelho.
    pub fn testes_foram_para_o_fundo(&mut self, processo: &str) {
        self.teste_em_fundo = Some(processo.to_string());
        self.ultimo_teste = None;
    }

    /// Os testes em segundo plano pararam: `passou` é o veredito, ou `None` se não houve
    /// (processo parado ou esquecido).
    pub fn testes_do_fundo_acabaram(&mut self, passou: Option<bool>) {
        self.teste_em_fundo = None;
        if passou.is_some() {
            self.registrar(TESTES, false, true, false, passou);
        }
    }

    /// O estado para o rastro (passo de verificação).
    pub fn detalhe(&self) -> serde_json::Value {
        serde_json::json!({
            "mudou": self.mudou,
            "sujo": self.sujo,
            "ultimo_teste": self.ultimo_teste,
            "teste_em_fundo": self.teste_em_fundo,
            "negado": self.negado,
            "teste_deu_veredito": self.teste_deu_veredito,
            "simplificou": self.simplificou,
            "avisos": self.avisos,
            "editados": self.editados.len(),
            "insistencias_esboco": self.insistencias_esboco,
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

/// Começo da nota do arremate automático.
pub const NOTA_ARREMATE: &str = "[arremate automático]";

/// A nota única do arremate automático, com as passadas ligadas no `[encerrar]`.
fn nota_de_arremate(cfg: &Config) -> String {
    let mut n = format!("{NOTA_ARREMATE} Antes de terminar:");
    if cfg.simplificar {
        n.push_str(
            " chame agente.delegar com perfil \"simplificador-codigo\" e a tarefa \"Simplifique \
             o código que mudou nesta execução, sem mudar o que ele faz\".",
        );
    }
    if cfg.podar_testes {
        n.push_str(&format!(
            " Chame agente.delegar UMA vez só com perfil \"{PODA}\", passando de uma vez todos os \
             testes que você criou ou mudou nesta execução (não uma chamada por teste) e pedindo \
             uma linha de veredito para cada um: o que voltar PODAR sai, REESCREVER é reescrito \
             contra o comportamento, MANTER fica. Nunca tire um teste por estar falhando."
        ));
    }
    n.push_str(
        " Depois rode testes.rodar; se um teste que passava falhar, desfaça a mudança que o \
         quebrou. Se não houver nada a fazer, siga e responda. (Para desligar: [encerrar] \
         simplificar = false ou podar_testes = false no bot.toml.)",
    );
    n
}

/// Extensões que contam como código em [`ha_o_que_testar`].
const EXT_CODIGO: &[&str] = &[
    "rs", "py", "js", "jsx", "ts", "tsx", "mjs", "cjs", "go", "java", "kt", "c", "h", "cc", "cpp",
    "hpp", "cs", "rb", "php", "swift", "scala", "sh", "bash", "ps1", "sql", "lua", "dart", "vue",
    "svelte",
];
/// Pastas que não são do projeto da pessoa: um `package.json` ali não conta.
const PASTAS_DE_FORA: &[&str] = &[".git", "node_modules", "target", ".venv"];
/// Teto de entradas varridas por [`ha_o_que_testar`].
const MAX_VARREDURA: usize = 20_000;

/// Há o que compilar ou testar nesta execução? Falso só na tarefa sem código: nenhum teste
/// chegou a rodar, nenhum arquivo de código foi gravado e nenhuma pasta tem projeto. Aí o erro
/// "não achei como rodar os testes" não é teste vermelho. Na dúvida (pasta ilegível, pasta
/// grande demais), exige os testes.
pub fn ha_o_que_testar(pasta: &Path, estado: &Estado) -> bool {
    let e_codigo = |arquivo: &String| {
        Path::new(arquivo)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| EXT_CODIGO.contains(&e.to_ascii_lowercase().as_str()))
    };
    if estado.teste_deu_veredito
        || estado.editados.len() >= MAX_EDITADOS
        || estado.editados.iter().any(e_codigo)
    {
        return true;
    }
    let mut pilha = vec![pasta.to_path_buf()];
    let mut vistas = 0;
    while let Some(p) = pilha.pop() {
        if zylos_ferramentas::programador::corredor(&p, None).is_some() {
            return true;
        }
        let Ok(entradas) = std::fs::read_dir(&p) else {
            return true;
        };
        for entrada in entradas.flatten() {
            vistas += 1;
            if vistas > MAX_VARREDURA {
                return true;
            }
            // `file_type` não segue link simbólico: a varredura não sai da pasta nem dá volta.
            let e_pasta = entrada.file_type().is_ok_and(|t| t.is_dir());
            let nome = entrada.file_name();
            if e_pasta && !PASTAS_DE_FORA.iter().any(|f| nome == *f) {
                pilha.push(entrada.path());
            }
        }
    }
    false
}

/// Faltam testes verdes depois da última mudança? Devolve o motivo. Vale para a regra de
/// encerrar ([`decidir`], com `testar`) e para a condição do `/objetivo` (F61.1), que inclui
/// testes verdes mesmo com `testar = false`.
pub fn falta_para_objetivo(estado: &Estado, tem_testes: bool) -> Option<&'static str> {
    if !tem_testes || !estado.sujo || estado.negado {
        return None;
    }
    if estado.teste_em_fundo.is_some() {
        Some("os testes ainda rodam em segundo plano (espere com processo.ler e esperar_s)")
    } else if estado.ultimo_teste == Some(false) {
        Some("os testes falharam depois da última mudança")
    } else {
        Some("os arquivos mudaram e ainda não foram compilados e testados")
    }
}

/// Ferramentas que levam o código para fora do computador.
const PUBLICAM: &[&str] = &["git.enviar", ABRIR_PR];
/// Ferramenta que abre o pull request.
pub const ABRIR_PR: &str = "github.abrir_pr";

/// Recusa de publicar código sem teste verde depois da última mudança. `muda_antes`: a mesma leva
/// de chamadas grava arquivo antes desta. `None` = pode seguir.
pub fn recusa_de_publicar(
    nome: &str,
    estado: &Estado,
    tem_testes: bool,
    muda_antes: bool,
) -> Option<String> {
    if !PUBLICAM.contains(&nome) || !tem_testes {
        return None;
    }
    let motivo = if muda_antes {
        "esta mesma leva ainda muda arquivos"
    } else {
        falta_para_objetivo(estado, tem_testes)?
    };
    Some(format!(
        "Não executada: {motivo}. Rode `testes.rodar`, corrija o que falhar, faça o commit e só \
         então chame {nome}."
    ))
}

/// Sobra orçamento para o arremate? Ele delega e roda os testes de novo: com metade de algum
/// teto já gasta, a tarefa pronta poderia falhar por causa dele.
pub fn ha_folga(gasto: &crate::Gasto, limites: &crate::Limites) -> bool {
    let custo = gasto
        .custo_usd
        .zip(limites.max_custo_usd)
        .is_none_or(|(g, max)| g < max / 2.0);
    let passos = limites.max_passos == 0 || gasto.chamadas_modelo < limites.max_passos.div_ceil(2);
    let tempo =
        limites.max_segundos == 0 || gasto.segundos_ativos < limites.max_segundos as f64 / 2.0;
    custo && passos && tempo
}

/// Decide se o agente pode encerrar. `tem_testes`: o bot tem `testes.rodar`. `pode_simplificar`:
/// é a execução principal, o bot pode delegar (subagente nunca simplifica) e [`ha_folga`].
pub fn decidir(
    cfg: &Config,
    estado: &mut Estado,
    tem_testes: bool,
    pode_simplificar: bool,
) -> Decisao {
    let falta_mudanca = cfg.exigir_mudanca && !estado.mudou;
    let falta_teste = if cfg.testar {
        falta_para_objetivo(estado, tem_testes)
    } else {
        None
    };
    // Um programa ou um subagente pode ter mudado arquivos sem passar pela recusa de gravar.
    let falta_plano = estado.mudou && estado.sem_plano;
    let motivo = if falta_mudanca {
        "nenhum arquivo foi alterado nesta execução"
    } else if falta_plano {
        "os arquivos mudaram e a tarefa não tem plano escrito"
    } else if let Some(m) = falta_teste {
        m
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
        if let Some(motivo) = estado.pr_recusado.as_ref().filter(|_| !estado.avisou_pr) {
            estado.avisou_pr = true;
            return Decisao::Continuar(format!(
                "{NOTA_PRE_PARADA} A última tentativa de abrir o pull request falhou: {motivo}\nAcerte e chame \
                 {ABRIR_PR} de novo. Se não der, diga à pessoa com clareza que ela falhou e \
                 por quê."
            ));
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
    } else if falta_plano {
        "Escreva com plano.tarefa o que mudou, os arquivos e como provar."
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
    fn objetivo_pede_testes_verdes_depois_da_mudanca() {
        let mut e = mudou();
        assert_eq!(
            falta_para_objetivo(&e, true),
            Some("os arquivos mudaram e ainda não foram compilados e testados")
        );
        assert_eq!(falta_para_objetivo(&e, false), None);
        e.registrar(TESTES, false, true, false, Some(false));
        assert_eq!(
            falta_para_objetivo(&e, true),
            Some("os testes falharam depois da última mudança")
        );
        e.registrar(TESTES, false, true, false, Some(true));
        assert_eq!(falta_para_objetivo(&e, true), None);
        let mut negado = mudou();
        negado.registrar(TESTES, false, false, false, None);
        assert_eq!(falta_para_objetivo(&negado, true), None);
    }

    #[test]
    fn so_ha_o_que_testar_com_projeto_codigo_ou_veredito() {
        let d = tempfile::tempdir().unwrap();
        let grava = |rel: &str| {
            let p = d.path().join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        };
        let mut e = mudou();
        grava("agua.md");
        grava("node_modules/x/package.json");
        e.editados.insert("agua.md".into());
        // "Não achei como rodar os testes": erro sem veredito.
        e.registrar(TESTES, false, true, true, None);
        assert!(!ha_o_que_testar(d.path(), &e));

        let mut vermelho = e.clone();
        vermelho.registrar(TESTES, false, true, true, Some(false));
        assert!(ha_o_que_testar(d.path(), &vermelho));
        let mut codigo = e.clone();
        codigo.editados.insert("solto.PY".into());
        assert!(ha_o_que_testar(d.path(), &codigo));
        assert!(ha_o_que_testar(&d.path().join("nao-existe"), &e));
        grava("app/Cargo.toml");
        assert!(ha_o_que_testar(d.path(), &e));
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

    fn p(nome: &str, efeito: zylos_ferramentas::Efeito) -> zylos_ferramentas::Perfil {
        zylos_ferramentas::Perfil::novo(nome, "", serde_json::json!({}), efeito)
    }

    #[test]
    fn escrita_local_conta_fora_de_git_e_prs() {
        use zylos_ferramentas::Efeito;
        let conta = |x: zylos_ferramentas::Perfil| escreve_ferramenta(Some(&x));
        assert!(conta(p("plugin.gravar", Efeito::EscritaLocal)));
        assert!(!conta(p("git.commit", Efeito::EscritaLocal)));
        assert!(!conta(p("prs.abrir", Efeito::EscritaLocal)));
        for nome in [
            "projeto.registrar",
            "memoria.lembrar",
            "agentes.mensagem",
            "mobile.tocar",
        ] {
            assert!(!conta(p(nome, Efeito::EscritaLocal)), "{nome}");
        }
        for nome in ["mcp.servidor.gravar", "skills.copiar", "sessao.iniciar"] {
            assert!(conta(p(nome, Efeito::EscritaLocal)), "{nome}");
        }
        assert!(!conta(p("busca.web", Efeito::Rede)));
        assert!(!escreve_ferramenta(None));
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

    /// Aceite de 23/12: ir para segundo plano valia como teste verde.
    #[test]
    fn testes_em_segundo_plano_so_valem_quando_acabam() {
        let mut e = mudou();
        e.testes_foram_para_o_fundo("p1");
        assert!(falta_para_objetivo(&e, true)
            .is_some_and(|m| m.contains("ainda rodam em segundo plano")));
        let mut vermelho = e.clone();
        vermelho.testes_do_fundo_acabaram(Some(false));
        assert_eq!(vermelho.ultimo_teste, Some(false));
        let mut parado = e.clone();
        parado.testes_do_fundo_acabaram(None);
        assert!(parado.sujo && parado.ultimo_teste.is_none());
        // Editar enquanto eles rodam: o resultado já não vale para o código novo.
        let mut editou = e.clone();
        editou.registrar(ESCREVE, true, true, false, None);
        assert_eq!(editou.teste_em_fundo, None);
        e.testes_do_fundo_acabaram(Some(true));
        assert!(!e.sujo);
        assert_eq!(falta_para_objetivo(&e, true), None);
    }

    #[test]
    fn codigo_e_programa_contam_como_mudanca() {
        use zylos_ferramentas::Efeito;
        let conta = |x: zylos_ferramentas::Perfil| escreve_ferramenta(Some(&x));
        assert!(conta(
            p("arquivos.editar_varios", Efeito::EscritaLocal).que_grava(&["edicoes"])
        ));
        // Declarar que roda código basta, qualquer que seja o efeito.
        assert!(conta(
            p("codigo.executar_wsl", Efeito::EscritaExterna).que_roda_codigo()
        ));
        assert!(conta(
            p("programa.executar", Efeito::EscritaLocal).que_roda_codigo()
        ));
        assert!(!conta(p("arquivos.ler", Efeito::Leitura)));
        assert!(!conta(p(TESTES, Efeito::EscritaExterna).que_roda_codigo()));
        let mcp = |e| {
            p("mcp.github.criar", e)
                .que_usa_outro_processo()
                .com_conteudo_externo()
        };
        assert!(!conta(mcp(Efeito::EscritaExterna)), "MCP conta pelo efeito");
        assert!(conta(mcp(Efeito::EscritaLocal)));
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
        assert!(!e.simplificado);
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

    /// 138: tarefa pronta não pode falhar porque o arremate gastou o resto do orçamento.
    #[test]
    fn com_metade_de_um_teto_gasta_nao_ha_folga() {
        let limites = crate::Limites {
            max_passos: 10,
            max_segundos: 100,
            max_custo_usd: Some(1.0),
            ..Default::default()
        };
        let gasto = |chamadas_modelo, segundos_ativos, custo_usd| crate::Gasto {
            chamadas_modelo,
            segundos_ativos,
            custo_usd,
            ..Default::default()
        };
        assert!(ha_folga(&gasto(4, 49.0, Some(0.49)), &limites));
        assert!(ha_folga(&gasto(4, 49.0, None), &limites));
        assert!(!ha_folga(&gasto(5, 0.0, None), &limites));
        assert!(!ha_folga(&gasto(0, 50.0, None), &limites));
        assert!(!ha_folga(&gasto(0, 0.0, Some(0.5)), &limites));
    }

    #[test]
    fn arquivo_novo_ou_codigo_que_muda_arquivo_pede_outra_simplificacao() {
        let mut e = Estado::default();
        e.editou("src/a.rs".into());
        e.simplificado = true;
        // Acertar o que o simplificador mexeu não pede outra passada; ler com código também não.
        e.editou("src/a.rs".into());
        e.registrar("codigo.executar", false, true, false, None);
        assert!(e.simplificado);
        e.registrar("codigo.executar", true, true, false, None);
        assert!(!e.simplificado);
        e.simplificado = true;
        e.editou("src/b.rs".into());
        assert!(!e.simplificado);
    }

    /// 242: gravar o registro obrigatório depois da passada pedia outra.
    #[test]
    fn documento_depois_da_simplificacao_nao_a_anula() {
        let mut e = Estado {
            simplificado: true,
            ..Default::default()
        };
        e.editou("docs/trackrecord.d/1.md".into());
        assert!(e.simplificado);
        e.editou("src/b.rs".into());
        assert!(!e.simplificado);
    }

    #[test]
    fn pr_recusado_segura_o_fim_uma_vez() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        e.tentou_abrir_pr(Some("falta o registro"));
        let mut aberto = e.clone();
        match decidir(&Config::default(), &mut e, true, false) {
            Decisao::Continuar(nota) => assert!(nota.contains("falta o registro"), "{nota}"),
            outra => panic!("{outra:?}"),
        }
        assert_eq!(
            decidir(&Config::default(), &mut e, true, false),
            Decisao::Encerrar
        );
        aberto.tentou_abrir_pr(Some("A pull request already exists for ana:fix/soma."));
        assert_eq!(
            decidir(&Config::default(), &mut aberto, true, false),
            Decisao::Encerrar
        );
    }

    #[test]
    fn mudou_sem_plano_nao_encerra() {
        let mut e = mudou();
        e.registrar(TESTES, false, true, false, Some(true));
        e.sem_plano = true;
        match decidir(&Config::default(), &mut e, true, false) {
            Decisao::Continuar(nota) => assert!(nota.contains("plano.tarefa"), "{nota}"),
            outra => panic!("{outra:?}"),
        }
        e.sem_plano = false;
        assert!(matches!(
            decidir(&Config::default(), &mut e, true, false),
            Decisao::Encerrar
        ));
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
