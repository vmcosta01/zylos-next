//! Propositor e revisor por bot (GhostCLI), usando o crate zylos-pensar.

use super::alvo::Direcao;
use super::blocos::Bloco;
use super::laco::{texto_do_desfecho, Contexto, Estrategista, Propositor, Proposta, Revisor};
use async_trait::async_trait;
use zylos_pensar::{Config, Resposta};

/// Teto em bytes da pergunta enviada ao bot.
pub const LIMITE_PERGUNTA: usize = zylos_pensar::LIMITE_PERGUNTA;

/// O propositor: um bot que lê o contexto e devolve blocos JSONL.
pub struct PropositorBot {
    /// Configuração do zylos-pensar (pasta dos bots).
    pub cfg: Config,
    /// Cliente HTTP reexportado pelo zylos-pensar.
    pub cliente: zylos_pensar::reqwest::Client,
    /// Nome do bot no bot.toml.
    pub bot: String,
}

/// O revisor: outro bot, de modelo diferente, que aprova ou recusa.
pub struct RevisorBot {
    /// Configuração do zylos-pensar (pasta dos bots).
    pub cfg: Config,
    /// Cliente HTTP reexportado pelo zylos-pensar.
    pub cliente: zylos_pensar::reqwest::Client,
    /// Nome do bot no bot.toml.
    pub bot: String,
}

impl PropositorBot {
    /// Uma pergunta solta ao bot, repetida se a falha for passageira.
    pub async fn perguntar(&self, pergunta: &str) -> Result<String, String> {
        perguntar_repetindo(&self.cfg, &self.cliente, &self.bot, pergunta)
            .await
            .map(|r| r.resposta)
    }

    /// Cria um propositor com cliente HTTP pronto.
    pub fn novo(cfg: Config, bot: &str) -> Self {
        Self {
            cfg,
            cliente: zylos_pensar::reqwest::Client::new(),
            bot: bot.to_string(),
        }
    }
}

impl RevisorBot {
    /// Cria um revisor com cliente HTTP pronto.
    pub fn novo(cfg: Config, bot: &str) -> Self {
        Self {
            cfg,
            cliente: zylos_pensar::reqwest::Client::new(),
            bot: bot.to_string(),
        }
    }
}

/// Quem pede direção nova quando o laço empaca (F43.17): o bot do propositor com outra
/// pergunta, mais as perguntas abertas da pauta do pesquisador (33.6), se houver.
pub struct EstrategistaBot {
    /// O mesmo bot do propositor.
    pub propositor: PropositorBot,
    /// Perguntas da pauta do pesquisador, oferecidas como ideias.
    pub ideias_do_pesquisador: Vec<String>,
}

/// Teto de caracteres da direção nova guardada.
const TETO_DIRECAO: usize = 500;

/// Pergunta ao estrategista: por que empacou, o diário e as ideias do pesquisador.
pub fn montar_pergunta_estrategia(c: &Contexto<'_>, motivo: &str, ideias: &[String]) -> String {
    let mut s = format!(
        "Você orienta um experimento de evolução de código que empacou ({motivo}).\n\
Objetivo do alvo '{}': {}\nDireção da nota: {}. Melhor nota até agora: {}.\n\n{}",
        c.alvo.nome,
        c.alvo.objetivo,
        texto_da_direcao(c.alvo.direcao),
        c.melhor,
        ultimas_linhas(c)
    );
    if !ideias.is_empty() {
        s.push_str("\nIdeias em aberto do pesquisador (use se servirem):\n");
        for i in ideias.iter().take(5) {
            s.push_str(&format!("- {i}\n"));
        }
    }
    s.push_str(
        "\nProponha UMA direção nova, bem diferente de tudo que já foi tentado no diário, \
em até 3 frases. Responda só o texto da direção.\n",
    );
    s
}

#[async_trait]
impl Estrategista for EstrategistaBot {
    async fn novas_direcoes(&self, c: &Contexto<'_>, motivo: &str) -> Result<String, String> {
        let p = &self.propositor;
        let pergunta = montar_pergunta_estrategia(c, motivo, &self.ideias_do_pesquisador);
        let r = perguntar_repetindo(&p.cfg, &p.cliente, &p.bot, &pergunta).await?;
        let d: String = r.resposta.trim().chars().take(TETO_DIRECAO).collect();
        if d.is_empty() {
            return Err("o estrategista respondeu vazio".into());
        }
        Ok(d)
    }
}

/// Ambiente padrão: lê variáveis de ambiente.
fn ambiente(nome: &str) -> Option<String> {
    std::env::var(nome).ok()
}

/// Carrega um bot.toml pelo zylos-pensar.
fn carregar_bot(cfg: &Config, nome: &str) -> Result<zylos_pensar::bots::Bot, String> {
    zylos_pensar::bots::carregar(&cfg.pasta_bots, nome)
        .map_err(|e| format!("não deu para ler o bot '{}': {:?}", nome, e))
}

/// Recusa quando propositor e revisor usam o mesmo modelo.
/// Mesmo provedor e mesmo modelo (ou ambos sem modelo) = erro.
pub fn conferir_modelos_diferentes(
    cfg: &Config,
    propositor: &str,
    revisor: &str,
) -> Result<(), String> {
    let a = carregar_bot(cfg, propositor)?;
    let b = carregar_bot(cfg, revisor)?;
    if a.provedor == b.provedor && a.modelo == b.modelo {
        return Err(format!(
"o revisor usa o mesmo modelo do propositor ({}/{}): quem escreve e quem revisa têm de ser modelos diferentes",
 a.provedor,
a.modelo.clone().unwrap_or_default()
));
    }
    Ok(())
}

/// Texto do que pode e não pode mudar, a partir do alvo.
fn lista_de_pode(c: &Contexto<'_>) -> String {
    let mut s = String::from("Pode mudar (arquivos editáveis):\n");
    for e in &c.alvo.editaveis {
        s.push_str(&format!("- {}\n", e));
    }
    s.push_str("NÃO pode mudar (arquivos selados):\n");
    for sela in &c.alvo.selados {
        s.push_str(&format!("- {}\n", sela));
    }
    s
}

/// Últimas 15 linhas do diário, em formato de tabela simples.
fn ultimas_linhas(c: &Contexto<'_>) -> String {
    let inicio = c.linhas.len().saturating_sub(15);
    let mut s = String::from("Últimas linhas do diário (n, nota, melhor, desfecho, descrição):\n");
    for l in &c.linhas[inicio..] {
        let nota = l.nota.map(|v| v.to_string()).unwrap_or_else(|| "-".into());
        let desfecho = texto_do_desfecho(&l.desfecho);
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            l.n, nota, l.melhor_ate_aqui, desfecho, l.descricao
        ));
    }
    s
}

/// Texto da direção da nota.
fn texto_da_direcao(d: Direcao) -> &'static str {
    match d {
        Direcao::Menor => "menor é melhor",
        Direcao::Maior => "maior é melhor",
    }
}

/// Monta o conteúdo dos arquivos; quem tem `Some` em `aparados` mostra só
/// o começo guardado, seguido do marcador de corte.
/// Marca posta no lugar do fim cortado de um arquivo grande.
const MARCA_CORTE: &str = "[... cortado ...]\n";

fn conteudo_dos_arquivos(arquivos: &[(String, String)], aparados: &[Option<String>]) -> String {
    let mut s = String::from("Conteúdo atual dos arquivos editáveis:\n");
    for (i, (caminho, texto)) in arquivos.iter().enumerate() {
        s.push_str(&format!("--- {} ---\n", caminho));
        match &aparados[i] {
            Some(comeco) => {
                s.push_str(comeco);
                if !comeco.ends_with('\n') {
                    s.push('\n');
                }
                s.push_str(MARCA_CORTE);
            }
            None => {
                s.push_str(texto);
                if !texto.ends_with('\n') {
                    s.push('\n');
                }
            }
        }
    }
    s
}

/// Monta a pergunta do propositor; o teto é em bytes. Se passar, aparar
/// primeiro o conteúdo dos maiores arquivos (guardando o começo, em
/// fronteira de char), depois a tabela das últimas linhas e, por fim, a
/// própria pergunta, sempre mantendo o bloco do formato no fim.
pub fn montar_pergunta_propositor(c: &Contexto<'_>) -> String {
    let objetivo = format!(
        "Você é o propositor de um experimento de evolução de código.\n\
Objetivo do alvo '{}': {}\n\
Direção da nota: {}.\n\
Tentativa atual: {}.\n\
Melhor nota até agora: {}.\n\n",
        c.alvo.nome,
        c.alvo.objetivo,
        texto_da_direcao(c.alvo.direcao),
        c.tentativa,
        c.melhor
    );
    let mut regra = String::from(
        "Regra \"Simplicidade desde o início\": a mesma nota com menos código é a vitória. \
Cada linha a mais custa: um ganho pequeno que soma muitas linhas é desfeito.\n\n",
    );
    if c.alvo.confere_resultado() {
        regra.push_str(
            "O resultado do programa tem de continuar igual ao do original: mais rápido com \
resultado diferente é desfeito.\n\n",
        );
    }
    if c.alvo.medicao == super::alvo::Medicao::Repetida {
        regra.push_str(&format!(
            "Só fica o ganho provado de pelo menos {}% em rodadas repetidas: prefira uma mudança \
de efeito grande.\n\n",
            c.alvo.ganho_minimo_pct
        ));
    }
    if let Some(d) = c.direcao {
        regra.push_str(&format!(
            "O laço empacou e pediu uma direção nova; siga esta e não repita ideias do diário: {d}\n\n"
        ));
    }
    let pode = lista_de_pode(c);
    let linhas = format!(
        "{}{}",
        super::memoria::para_a_pergunta(c.memoria),
        ultimas_linhas(c)
    );
    let formato = String::from(
"\nResponda EXATAMENTE neste formato:\n\
- A primeira linha: `DESCRICAO: <o que a mudança faz>`\n\
- Depois: `PROBLEMA: <o que está ruim hoje>`, `PORQUE: <por que esta mudança melhora a nota>` e\n\
  `PREVISAO: <a nota que você espera, só o número>` (sem porquê ou sem previsão = palpite).\n\
- Depois, só linhas JSON (uma por bloco de troca), cada uma um objeto:\n\
{\"arquivo\":\"caminho/relativo.rs\",\"antes\":\"trecho atual\",\"depois\":\"trecho novo\"}\n\
Dentro de \"antes\" e \"depois\", as linhas de código são separadas por \\n dentro da\n\
string JSON e CADA linha de código começa com o prefixo \"¦ \" (você escreve o\n\
prefixo; o parser tira ele depois). Exemplo:\n\
{\"arquivo\":\"src/x.rs\",\"antes\":\"¦ fn a() {}\\n¦ \",\"depois\":\"¦ fn a() {\\n¦ b();\\n¦ }\\n¦ \"}\n\
\"antes\" vazio significa arquivo novo. Não escreva mais nada.\n",
);
    // Começos aparados dos arquivos; `None` = arquivo inteiro.
    let mut aparados: Vec<Option<String>> = vec![None; c.arquivos.len()];
    let mut linhas_cortadas = false;
    loop {
        let arquivos = conteudo_dos_arquivos(&c.arquivos, &aparados);
        let linhas_txt = if linhas_cortadas {
            String::new()
        } else {
            linhas.clone()
        };
        let pergunta = format!(
            "{}{}{}{}{}{}",
            objetivo, regra, pode, linhas_txt, arquivos, formato
        );
        if pergunta.len() <= LIMITE_PERGUNTA {
            return pergunta;
        }
        let excesso = pergunta.len() - LIMITE_PERGUNTA;
        // Apara o conteúdo do maior arquivo ainda inteiro, guardando o começo.
        let maior = c
            .arquivos
            .iter()
            .zip(aparados.iter())
            .enumerate()
            .filter(|(_, (_, aparado))| aparado.is_none())
            .max_by_key(|(_, ((_, texto), _))| texto.len());
        if let Some((i, ((_, texto), _))) = maior {
            // A marca (e talvez uma quebra de linha antes dela) entra no lugar do que sai.
            let disponivel = texto.len().saturating_sub(excesso + MARCA_CORTE.len() + 1);
            let fim = limite_char(texto, disponivel);
            aparados[i] = Some(texto[..fim].to_string());
            continue;
        }
        // Sem arquivos para aparar: corta a tabela das últimas linhas.
        if !linhas_cortadas {
            linhas_cortadas = true;
            continue;
        }
        // Última defesa: corta a pergunta inteira em fronteira de char,
        // mantendo o bloco do formato no fim.
        let usado = pergunta.len() - formato.len();
        let disponivel = LIMITE_PERGUNTA.saturating_sub(formato.len());
        let fim = limite_char(&pergunta, disponivel.min(usado));
        if fim >= usado {
            return pergunta[..fim].to_string();
        }
        return format!("{}{}", &pergunta[..fim], formato);
    }
}

/// Última fronteira de char de `texto` que não passa de `max` bytes.
fn limite_char(texto: &str, max: usize) -> usize {
    let mut fim = max.min(texto.len());
    while fim > 0 && !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    fim
}

/// Tira o prefixo "¦ " (ou "¦") de cada linha de um trecho de código.
fn tirar_prefixo(texto: &str) -> String {
    texto
        .split('\n')
        .map(|l| l.strip_prefix("¦ ").or(l.strip_prefix('¦')).unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Limpa os prefixos dos trechos de um bloco.
fn limpar_bloco(mut b: Bloco) -> Bloco {
    b.antes = tirar_prefixo(&b.antes);
    b.depois = tirar_prefixo(&b.depois);
    b
}

/// Lê a resposta do propositor: linha `DESCRICAO:` e depois blocos JSON.
/// Aceita cercas ``` e ignora linhas que não começam com `{`.
/// Cada linha de código dentro de antes/depois perde o prefixo "¦ ".
pub fn ler_proposta(texto: &str) -> Result<Proposta, String> {
    let mut descricao: Option<String> = None;
    let mut blocos: Vec<Bloco> = Vec::new();
    let (mut problema, mut porque, mut previsao) = (String::new(), String::new(), None);
    for linha in texto.lines() {
        let t = linha.trim();
        if t.starts_with("```") {
            continue;
        }
        if descricao.is_none() {
            if let Some(d) = t.strip_prefix("DESCRICAO:") {
                descricao = Some(d.trim().to_string());
                continue;
            }
        }
        if let Some(v) = t.strip_prefix("PROBLEMA:") {
            problema = v.trim().to_string();
            continue;
        }
        if let Some(v) = t.strip_prefix("PORQUE:") {
            porque = v.trim().to_string();
            continue;
        }
        if let Some(v) = t.strip_prefix("PREVISAO:") {
            previsao = v.trim().replace(',', ".").parse::<f64>().ok();
            continue;
        }
        if t.starts_with('{') {
            match serde_json::from_str::<Bloco>(t) {
                Ok(b) => blocos.push(limpar_bloco(b)),
                Err(e) => {
                    if t.contains("\"arquivo\"") {
                        return Err(format!("linha de bloco inválida ({})", e));
                    }
                    // Linha que começa com '{' mas não tem "arquivo": é
                    // prosa do bot, só ignora.
                }
            }
        }
    }
    let descricao = descricao
        .ok_or_else(|| "a resposta não tem a linha 'DESCRICAO:...' no começo".to_string())?;
    if blocos.is_empty() {
        return Err("a resposta não tem nenhum bloco JSON".to_string());
    }
    Ok(Proposta {
        descricao,
        blocos,
        problema,
        porque,
        previsao,
    })
}

/// Monta a pergunta do revisor: objetivo, o que é selado e os blocos da proposta.
pub fn montar_pergunta_revisor(c: &Contexto<'_>, p: &Proposta) -> String {
    let mut s = format!(
        "Você é o revisor de um experimento de evolução de código.\n\
Objetivo do alvo '{}': {}\n\
Tentativa atual: {}. Melhor nota até agora: {}.\n\n\
Arquivos NÃO pode mudar (selados):\n",
        c.alvo.nome, c.alvo.objetivo, c.tentativa, c.melhor
    );
    for sela in &c.alvo.selados {
        s.push_str(&format!("- {}\n", sela));
    }
    s.push_str("\nProposta a revisar:\n");
    s.push_str(&format!("DESCRICAO: {}\n", p.descricao));
    for b in &p.blocos {
        let linha = serde_json::to_string(b).unwrap_or_else(|_| "{}".to_string());
        s.push_str(&linha);
        s.push('\n');
    }
    s.push_str(
        "\nResponda só `APROVADO` ou `RECUSADO: motivo` (recuse se tocar em selado,\n\
se a mudança não serve ao objetivo ou se complica sem necessidade).\n",
    );
    s
}

/// Lê o veredito do revisor: `APROVADO` ou `RECUSADO: motivo`.
/// Qualquer outra coisa é recusa com "resposta do revisor não entendida".
pub fn ler_veredito(texto: &str) -> Result<(), String> {
    let primeira = texto
        .lines()
        .map(|l| l.trim().trim_matches('*'))
        .find(|l| !l.is_empty())
        .ok_or_else(|| "resposta do revisor não entendida".to_string())?;
    if primeira == "APROVADO" {
        return Ok(());
    }
    if let Some(motivo) = primeira.strip_prefix("RECUSADO:") {
        let motivo = motivo.trim().trim_matches('*').to_string();
        if motivo.is_empty() {
            return Err("resposta do revisor não entendida".to_string());
        }
        return Err(motivo);
    }
    Err("resposta do revisor não entendida".to_string())
}

/// Falha passageira do provedor (gateway cortou a resposta, limite de taxa): vale repetir.
fn passageira(erro: &str) -> bool {
    ["502", "503", "504", "524", "429"]
        .iter()
        .any(|c| erro.contains(c))
}

/// [`zylos_pensar::perguntar`] com até 2 repetições em falha passageira, para um 502 da
/// GhostCLI não gastar uma tentativa inteira do experimento.
async fn perguntar_repetindo(
    cfg: &zylos_pensar::Config,
    cliente: &zylos_pensar::reqwest::Client,
    bot: &str,
    pergunta: &str,
) -> Result<Resposta, String> {
    let mut vez = 0;
    loop {
        match zylos_pensar::perguntar(cfg, cliente, &ambiente, bot, pergunta).await {
            Ok(r) => return Ok(r),
            Err(e) => {
                let texto = format!("o bot '{bot}' falhou: {e}");
                vez += 1;
                if vez > 2 || !passageira(&texto) {
                    return Err(texto);
                }
                tracing::warn!("{texto}; repetindo ({vez}/2)");
            }
        }
    }
}

#[async_trait]
impl Propositor for PropositorBot {
    fn nome(&self) -> String {
        self.bot.clone()
    }
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String> {
        let pergunta = montar_pergunta_propositor(c);
        let r = perguntar_repetindo(&self.cfg, &self.cliente, &self.bot, &pergunta).await?;
        ler_proposta(&r.resposta)
    }
}

#[async_trait]
impl Revisor for RevisorBot {
    async fn revisar(&self, c: &Contexto<'_>, p: &Proposta) -> Result<(), String> {
        let pergunta = montar_pergunta_revisor(c, p);
        let r = perguntar_repetindo(&self.cfg, &self.cliente, &self.bot, &pergunta).await?;
        ler_veredito(&r.resposta)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::experimento::alvo::Alvo;
    use tempfile::tempdir;

    #[test]
    fn so_repete_falha_passageira() {
        assert!(passageira("o bot 'p' falhou: HTTP 502 Bad Gateway"));
        assert!(passageira("HTTP 524"));
        assert!(!passageira("HTTP 401 chave inválida"));
    }

    fn contexto_arquivos(arquivos: Vec<(String, String)>) -> Contexto<'static> {
        // O alvo é criado aqui e vazado com Box::leak para ter 'static nos testes.
        let alvo: Alvo = toml::from_str(
            r#"
nome = "teste"
objetivo = "diminuir o tempo"
comando = ["medir"]
prefixo_nota = "nota:"
direcao = "menor"
tempo_limite_s = 60
max_tentativas = 5
sem_conferencia = "teste"
editaveis = ["src/"]
selados = ["selado/medir.sh"]
"#,
        )
        .unwrap();
        let alvo: &'static Alvo = Box::leak(Box::new(alvo));
        Contexto {
            alvo,
            tentativa: 1,
            melhor: 10.0,
            linhas: &[],
            arquivos,
            direcao: None,
            memoria: &[],
        }
    }

    #[test]
    fn le_proposta_com_prefixo_e_descricao() {
        let texto = "DESCRICAO: troca a função\n\
 {\"arquivo\":\"a.rs\",\"antes\":\"¦ x\\n¦ \",\"depois\":\"¦ y\\n¦ \"}\n";
        let p = ler_proposta(texto).unwrap();
        assert_eq!(p.descricao, "troca a função");
        assert_eq!(p.blocos.len(), 1);
        assert_eq!(p.blocos[0].antes, "x\n");
        assert_eq!(p.blocos[0].depois, "y\n");
    }

    #[test]
    fn le_proposta_com_cercas_e_texto_extra() {
        let texto = "Claro! Aqui está:\n```json\n\
 DESCRICAO: novo arquivo\n\
 {\"arquivo\":\"novo.rs\",\"antes\":\"\",\"depois\":\"¦ a\\n¦ b\"}\n\
```\nBoa sorte.\n";
        let p = ler_proposta(texto).unwrap();
        assert_eq!(p.blocos.len(), 1);
        assert_eq!(p.blocos[0].depois, "a\nb");
    }

    #[test]
    fn le_problema_porque_e_previsao() {
        let texto = "DESCRICAO: troca a função\nPROBLEMA: laço lento\nPORQUE: tira alocação\nPREVISAO: 7,5\n\
{\"arquivo\":\"a.rs\",\"antes\":\"x\",\"depois\":\"y\"}\n";
        let p = ler_proposta(texto).unwrap();
        assert_eq!(p.problema, "laço lento");
        assert_eq!(p.porque, "tira alocação");
        assert_eq!(p.previsao, Some(7.5));
    }

    #[test]
    fn le_proposta_sem_descricao_erra() {
        let texto = "{\"arquivo\":\"a.rs\",\"antes\":\"\",\"depois\":\"x\"}\n";
        let erro = ler_proposta(texto).unwrap_err();
        assert!(erro.contains("DESCRICAO"), "erro: {}", erro);
    }

    #[test]
    fn le_proposta_sem_blocos_erra() {
        let texto = "DESCRICAO: nada\n";
        let erro = ler_proposta(texto).unwrap_err();
        assert!(erro.contains("nenhum bloco"), "erro: {}", erro);
    }

    #[test]
    fn veredito_aprovado_recusado_e_estranho() {
        assert_eq!(ler_veredito("APROVADO\n").unwrap(), ());
        assert_eq!(ler_veredito("**APROVADO**\n").unwrap(), ());
        let erro = ler_veredito("RECUSADO: tocou selado\n").unwrap_err();
        assert_eq!(erro, "tocou selado");
        let erro = ler_veredito("acho que sim\n").unwrap_err();
        assert_eq!(erro, "resposta do revisor não entendida");
    }

    #[test]
    fn pergunta_do_propositor_corta_arquivo_grande() {
        let grande: String = "linha\n".repeat(30_000);
        let pequeno: String = "x\n".repeat(10);
        let c = contexto_arquivos(vec![
            ("grande.txt".into(), grande),
            ("pequeno.txt".into(), pequeno),
        ]);
        let pergunta = montar_pergunta_propositor(&c);
        assert!(pergunta.len() <= LIMITE_PERGUNTA);
        assert!(pergunta.contains("[... cortado ...]"));
        assert!(pergunta.contains("NÃO pode mudar"));
        assert!(pergunta.contains("selado/medir.sh"));
        assert!(pergunta.contains("Simplicidade desde o início"));
    }

    #[test]
    fn pergunta_do_propositor_corta_texto_acentuado() {
        let grande: String = "ação\n".repeat(20_000);
        let c = contexto_arquivos(vec![("acento.txt".into(), grande)]);
        let pergunta = montar_pergunta_propositor(&c);
        assert!(pergunta.len() <= LIMITE_PERGUNTA);
        assert!(pergunta.contains("--- acento.txt ---"));
        assert!(pergunta.contains("--- acento.txt ---\nação\nação\n"));
        assert!(pergunta.contains("[... cortado ...]"));
        assert!(pergunta.contains("Responda EXATAMENTE neste formato"));
    }

    #[test]
    fn modelos_iguais_recusa_diferentes_passa() {
        let pasta = tempdir().unwrap();
        for (nome, modelo) in [("a", "m1"), ("b", "m1"), ("c", "m2")] {
            let dir = pasta.path().join(nome);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("bot.toml"),
                format!("provedor = \"x\"\nmodelo = \"{modelo}\"\n"),
            )
            .unwrap();
            std::fs::write(dir.join("ALMA.md"), "Você é um bot de teste.\n").unwrap();
        }
        let raiz = pasta.path().to_string_lossy().into_owned();
        let cfg = Config::de(&|n| (n == "ZYLOS_BOTS_DIR").then(|| raiz.clone()));
        let erro = conferir_modelos_diferentes(&cfg, "a", "b").unwrap_err();
        assert!(
            erro.contains("mesmo modelo do propositor"),
            "erro: {}",
            erro
        );
        assert!(conferir_modelos_diferentes(&cfg, "a", "a").is_err());
        assert!(conferir_modelos_diferentes(&cfg, "a", "c").is_ok());
    }
}
