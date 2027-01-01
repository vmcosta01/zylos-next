//! Regras do controle do computador (19.G3), sem nada de sistema: dá para testar tudo.
//!
//! - Cada bot só age em janelas dos aplicativos liberados para ele (`apps_por_bot`).
//!   Bot sem lista, sem pasta e sem o modo inteiro não usa o computador.
//! - No modo "computador inteiro" (88.7), que a pessoa liga bot por bot, vale qualquer
//!   aplicativo, menos terminais, ferramentas de administração e gerenciadores de senha.
//! - Janelas cujo título casa com `titulos_bloqueados` (senha, banco, gerenciador de senhas)
//!   nunca recebem clique, tecla nem texto, e com uma delas em foco não há captura.
//! - Texto nunca vai para campo de senha (o sistema diz quando dá para saber) nem para uma
//!   janela com cara de login.
//! - As janelas do próprio Zylos nunca são alvo: o agente não aprova o próprio pedido.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::arquivos_pc::PastaDoPc;

/// Preferências do controle do computador, em `desktop.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControleComputador {
    /// Desligado de fábrica: o gateway nem recebe as ferramentas.
    pub ligado: bool,
    /// Bot → aplicativos que ele pode usar (nome do executável ou do app, sem diferença de
    /// maiúsculas e sem `.exe`: `notepad`, `excel`, `word`, `firefox`).
    pub apps_por_bot: BTreeMap<String, Vec<String>>,
    /// Pedaços de título que bloqueiam a janela (sem diferença de maiúsculas e acentos).
    pub titulos_bloqueados: Vec<String>,
    /// Minutos que uma execução pode controlar o computador desde a primeira ação (F46.2);
    /// depois disso só uma execução nova, que a pessoa começa ou aprova, volta a controlar.
    /// 0 = sem prazo.
    pub prazo_min: u32,
    /// Bots no modo "computador inteiro" (88.7). Vazio de fábrica.
    pub computador_inteiro: Vec<String>,
    /// Bot → pastas do computador que ele pode usar (88.5).
    pub pastas_por_bot: BTreeMap<String, Vec<PastaDoPc>>,
    /// Dias que as imagens de tela dos bots ficam no disco, no app e no gateway: depois somem
    /// sozinhas. 0 = nenhuma fica depois da tarefa (de fábrica, escolha do Victor em
    /// 30/12); `None` = nunca apagar.
    pub guardar_imagens_dias: Option<u32>,
    /// A pessoa já escolheu o prazo nas Preferências? Até lá, as imagens de antes ficam:
    /// apagar não tem volta.
    pub imagens_escolhidas: bool,
}

/// Bloqueados de fábrica: senhas e bancos mais comuns no Brasil e fora.
pub const BLOQUEADOS_PADRAO: &[&str] = &[
    "senha",
    "password",
    "1password",
    "bitwarden",
    "keepass",
    "lastpass",
    "dashlane",
    "gerenciador de credenciais",
    "credential manager",
    "banco",
    "bank",
    "internet banking",
    "itau",
    "bradesco",
    "santander",
    "nubank",
    "caixa economica",
    "banco do brasil",
    "inter&co",
    "c6 bank",
    "btg pactual",
    "paypal",
    "mercado pago",
    "picpay",
    "pix",
];

/// Títulos em que não se digita (telas de entrada), além dos bloqueados.
const SEM_DIGITAR: &[&str] = &[
    "login",
    "entrar",
    "sign in",
    "signin",
    "log in",
    "autenticacao",
    "authentication",
    "2fa",
    "verificacao em duas etapas",
    "codigo de verificacao",
];

/// O que o modo inteiro não libera: por um terminal ou uma ferramenta de administração o bot
/// passaria por cima das outras regras. Vale como palavra no nome do executável e no nome que
/// o aplicativo mostra; só entra se a pessoa escrever o nome na lista do bot.
const FORA_DO_INTEIRO: &[&str] = &[
    "cmd",
    "powershell",
    "pwsh",
    "windowsterminal",
    "wt",
    "terminal",
    "conhost",
    "openconsole",
    "console",
    "bash",
    "wsl",
    "ubuntu",
    "debian",
    "mintty",
    "iterm2",
    "konsole",
    "xterm",
    "prompt de comando",
    "command prompt",
    "command processor",
    "processador de comandos",
    "regedit",
    "editor do registro",
    "registry editor",
    "mmc",
    "microsoft management console",
    "taskmgr",
    "gerenciador de tarefas",
    "task manager",
    "msconfig",
    "configuracao do sistema",
    "system configuration",
    "gpedit",
    "secpol",
    "control",
    "painel de controle",
    "control panel",
    "systemsettings",
    "sechealthui",
    "seguranca do windows",
    "windows security",
    "credwiz",
    "credentialuibroker",
    "consent",
    "lockapp",
    "logonui",
    "searchhost",
    "searchapp",
    "startmenuexperiencehost",
    "wscript",
    "cscript",
    "mshta",
    "rundll32",
    "uninstall",
    "desinstalar",
    "senha",
    "password",
    "1password",
    "bitwarden",
    "keepass",
    "keepassxc",
    "lastpass",
    "dashlane",
    "immersivecontrolpanel",
];

/// Janelas do sistema que vêm dentro de um programa comum (o Explorador e a moldura dos apps
/// da loja): só o título diz o que são.
const MOLDURAS: &[&str] = &["explorer", "applicationframehost"];
const TITULOS_DO_SISTEMA: &[&str] = &["executar", "run", "configuracoes", "settings"];

/// O nome (de executável ou de aplicativo, já normalizado) fica fora do modo inteiro?
pub fn fora_do_inteiro(nome: &str) -> bool {
    FORA_DO_INTEIRO.iter().any(|f| contem_palavra(nome, f))
}

/// O que um nome abre (executável ou `shell:AppsFolder\id`) vale no modo inteiro? No Windows
/// só `.exe` e aplicativo da Loja: um atalho para .bat ou .msc rodaria um terminal. O nome
/// pedido muda com o idioma ("Configurações"); este, não.
pub fn destino_vale_no_inteiro(destino: &str) -> bool {
    let ultimo = destino.rsplit(['\\', '/']).next().unwrap_or(destino);
    let nome = normalizar(ultimo);
    if nome.is_empty() || fora_do_inteiro(&nome) {
        return false;
    }
    if destino.contains('\\') && !destino.starts_with("shell:AppsFolder\\") {
        return ultimo.to_lowercase().ends_with(".exe");
    }
    true
}

pub fn recusa_fora_do_inteiro(nome: &str) -> String {
    format!(
        "\"{nome}\" fica fora do modo computador inteiro: terminais, ferramentas de administração e gerenciadores de senha só entram se a pessoa escrever o nome na lista do bot"
    )
}

impl Default for ControleComputador {
    fn default() -> Self {
        Self {
            ligado: false,
            apps_por_bot: BTreeMap::new(),
            titulos_bloqueados: BLOQUEADOS_PADRAO.iter().map(|s| s.to_string()).collect(),
            prazo_min: 30,
            computador_inteiro: Vec::new(),
            pastas_por_bot: BTreeMap::new(),
            guardar_imagens_dias: Some(0),
            imagens_escolhidas: false,
        }
    }
}

/// Uma janela como o sistema mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Janela {
    pub id: u32,
    pub pid: u32,
    /// Nome que o sistema mostra. No Windows é a descrição do arquivo ("Microsoft Excel",
    /// "Bloco de notas"), que muda com o idioma.
    pub app: String,
    /// Nome do arquivo do executável, sem a pasta (`EXCEL.EXE`). Vazio quando o sistema não diz.
    pub programa: String,
    /// Nome do aplicativo da Loja no menu Iniciar ("Calculadora"), dito pelo Windows a partir
    /// do processo. Vazio nos outros.
    pub loja: String,
    pub titulo: String,
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub foco: bool,
    pub minimizada: bool,
    /// Os cliques passam para a janela de baixo.
    pub atravessa: bool,
    /// Janela dona desta (a página de onde saiu um "Localizar").
    pub dono: Option<u32>,
    /// Maior = mais na frente.
    pub z: i32,
}

impl Janela {
    /// O nome do app para as recusas, com o do executável quando os dois são diferentes: é o
    /// que a pessoa precisa escrever na lista de liberados.
    fn nome_completo(&self) -> String {
        if self.programa.is_empty() || normalizar(&self.programa) == normalizar(&self.app) {
            format!("\"{}\"", self.app)
        } else {
            format!("\"{}\" ({})", self.app, self.programa)
        }
    }

    pub fn contem(&self, x: i32, y: i32) -> bool {
        !self.minimizada
            && x >= self.x
            && y >= self.y
            && x < self.x + self.largura as i32
            && y < self.y + self.altura as i32
    }
}

/// Minúsculas, sem acento e sem `.exe`.
/// Id de aplicativo da Loja (`Familia_abc!App`) que pode virar `shell:AppsFolder\id`.
#[cfg(any(windows, test))]
pub fn id_da_loja(id: &str) -> bool {
    id.contains('!') && !id.contains(['\\', '/', '"']) && !id.contains(char::is_control)
}

pub fn normalizar(s: &str) -> String {
    let t: String = s
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect();
    t.strip_suffix(".exe").map(str::to_string).unwrap_or(t)
}

/// `texto` contém `pedaco` como palavra inteira (sem letra ou número colado dos lados):
/// "pix" casa "Pagar com Pix" mas não "pixel".
pub fn contem_palavra(texto: &str, pedaco: &str) -> bool {
    let colado = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    texto.match_indices(pedaco).any(|(i, _)| {
        !colado(texto[..i].chars().next_back()) && !colado(texto[i + pedaco.len()..].chars().next())
    })
}

/// O item da lista que casa com o texto já normalizado: a palavra inteira ou o plural em "s"
/// ("senha" pega "Senhas - Google Chrome").
pub fn palavra_bloqueada(texto_normalizado: &str, lista: &[String]) -> Option<String> {
    lista.iter().map(|b| normalizar(b)).find(|b| {
        !b.is_empty()
            && (contem_palavra(texto_normalizado, b)
                || contem_palavra(texto_normalizado, &format!("{b}s")))
    })
}

/// `app` é `nome` ou começa com ele como palavra inteira: "firefox" casa "firefox-esr", mas
/// "notepad" não casa "notepad++".
fn comeca_com(app: &str, nome: &str) -> bool {
    app.strip_prefix(nome).is_some_and(|resto| {
        resto
            .chars()
            .next()
            .is_none_or(|c| c.is_whitespace() || matches!(c, '-' | '_' | '.'))
    })
}

/// Palavras que abrem a descrição do programa no Windows ("Microsoft Word"). Sozinhas na lista
/// liberariam tudo do fabricante, por isso não valem como nome de aplicativo.
const FABRICANTES: &[&str] = &["microsoft", "windows", "google", "mozilla", "adobe"];

/// `nome` é só o fabricante ("Microsoft", "Microsoft Windows"), e não um aplicativo?
fn so_fabricante(nome: &str) -> bool {
    let nome = normalizar(nome);
    let mut palavras = nome.split_whitespace().peekable();
    palavras.peek().is_some() && palavras.all(|p| FABRICANTES.contains(&p))
}

/// O app da janela casa com algum nome da lista? Vale o nome do executável, igual (`excel`
/// libera `EXCEL.EXE`), ou o começo do nome do app, com ou sem o fabricante (`notepad` libera
/// `Notepad`; `word` libera "Microsoft Word", cujo executável é `WINWORD.EXE`).
fn app_casa(j: &Janela, lista: &[String]) -> bool {
    let programa = normalizar(&j.programa);
    let app = normalizar(&j.app);
    let loja = normalizar(&j.loja);
    let sem_fabricante = FABRICANTES
        .iter()
        .find_map(|f| app.strip_prefix(f)?.strip_prefix(' '))
        .unwrap_or(&app);
    lista.iter().map(|l| normalizar(l)).any(|l| {
        !l.is_empty()
            && !so_fabricante(&l)
            && (programa == l
                || comeca_com(&app, &l)
                || comeca_com(sem_fabricante, &l)
                || (!loja.is_empty() && loja == l))
    })
}

impl ControleComputador {
    /// Os nomes da lista que são só o fabricante (`microsoft`) e por isso não liberam nada.
    pub fn nomes_amplos(&self) -> Vec<&str> {
        self.apps_por_bot
            .values()
            .flatten()
            .filter(|n| so_fabricante(n))
            .map(|n| n.trim())
            .collect()
    }

    pub fn apps_do_bot(&self, bot: &str) -> &[String] {
        self.apps_por_bot.get(bot).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn pastas_do_bot(&self, bot: &str) -> &[PastaDoPc] {
        self.pastas_por_bot
            .get(bot)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// O bot está no modo "computador inteiro"?
    pub fn inteiro(&self, bot: &str) -> bool {
        self.computador_inteiro.iter().any(|b| b == bot)
    }

    /// A pessoa liberou alguma coisa do computador para este bot?
    pub fn pode_usar(&self, bot: &str) -> bool {
        self.inteiro(bot)
            || !self.apps_do_bot(bot).is_empty()
            || !self.pastas_do_bot(bot).is_empty()
    }

    /// O aplicativo da janela está escrito na lista do bot?
    fn na_lista(&self, bot: &str, j: &Janela) -> bool {
        app_casa(j, self.apps_do_bot(bot))
    }

    /// A janela que não está na lista vale pelo modo inteiro?
    fn vale_no_inteiro(j: &Janela) -> bool {
        let (app, programa) = (normalizar(&j.app), normalizar(&j.programa));
        let loja = normalizar(&j.loja);
        let titulo = normalizar(&j.titulo);
        let do_sistema = MOLDURAS.contains(&programa.as_str())
            && (TITULOS_DO_SISTEMA.contains(&titulo.as_str()) || fora_do_inteiro(&titulo));
        // Sem o nome do executável não dá para saber se é um terminal.
        !programa.is_empty()
            && !fora_do_inteiro(&app)
            && !fora_do_inteiro(&programa)
            && !fora_do_inteiro(&loja)
            && !do_sistema
    }

    /// O título é de uma janela bloqueada? Devolve o pedaço que casou.
    pub fn bloqueio(&self, titulo: &str) -> Option<String> {
        palavra_bloqueada(&normalizar(titulo), &self.titulos_bloqueados)
    }

    /// A janela pode ser alvo deste bot? `Err` diz por quê, para o modelo.
    pub fn alvo(&self, bot: &str, j: &Janela, meu_pid: u32) -> Result<(), String> {
        if j.pid == meu_pid {
            return Err("as janelas do próprio Zylos não podem ser controladas".into());
        }
        if self.bloqueio(&j.titulo).is_some() {
            return Err("a janela está bloqueada".into());
        }
        if self.na_lista(bot, j) {
            return Ok(());
        }
        // Minimizada, a moldura da Loja não diz de qual aplicativo é.
        if j.minimizada && normalizar(&j.programa) == "applicationframehost" {
            return Err("a janela deste aplicativo da Loja está minimizada: traga-a à frente com computador.abrir_programa".into());
        }
        if !self.inteiro(bot) {
            return Err(format!(
                "o aplicativo {} não está liberado para o bot {bot} (Preferências → Controle do computador)",
                j.nome_completo()
            ));
        }
        if !Self::vale_no_inteiro(j) {
            return Err(recusa_fora_do_inteiro(&j.app));
        }
        Ok(())
    }

    /// Dá para mandar letras a esta janela? No modo inteiro, o Explorador de Arquivos não
    /// recebe texto: a barra de endereço dele roda comandos.
    pub fn aceita_letras(&self, bot: &str, j: &Janela) -> Result<(), String> {
        if normalizar(&j.programa) == "explorer" && !self.na_lista(bot, j) {
            return Err(
                "no Explorador de Arquivos o agente não digita: para abrir, renomear ou mover, use computador.abrir_programa e as ferramentas de arquivo".into(),
            );
        }
        Ok(())
    }

    /// Dá para digitar nesta janela?
    pub fn pode_digitar(
        &self,
        bot: &str,
        j: &Janela,
        meu_pid: u32,
        campo_senha: bool,
    ) -> Result<(), String> {
        self.alvo(bot, j, meu_pid)?;
        self.aceita_letras(bot, j)?;
        if campo_senha {
            return Err("o campo em foco é de senha: o agente nunca digita senha".into());
        }
        let t = normalizar(&j.titulo);
        if let Some(p) = SEM_DIGITAR.iter().find(|p| contem_palavra(&t, p)) {
            return Err(format!(
                "a janela \"{}\" parece uma tela de entrada (\"{p}\"): o agente não digita nela",
                j.titulo
            ));
        }
        Ok(())
    }

    /// As janelas que o bot pode ver em `listar_janelas`.
    pub fn visiveis<'a>(&self, bot: &str, js: &'a [Janela], meu_pid: u32) -> Vec<&'a Janela> {
        js.iter()
            .filter(|j| !j.titulo.trim().is_empty() && self.alvo(bot, j, meu_pid).is_ok())
            .collect()
    }
}

/// A janela na frente que contém o ponto (para conferir o alvo de um clique).
/// As que atravessam não recebem o clique: ele vai para a janela de baixo.
pub fn janela_no_ponto(js: &[Janela], x: i32, y: i32) -> Option<&Janela> {
    js.iter()
        .filter(|j| !j.atravessa && j.contem(x, y))
        .max_by_key(|j| j.z)
}

/// F61.11: acima desta fração de pontos mudados, a tela "mudou" depois do clique.
pub const MUDANCA_MINIMA: f64 = 0.0005;

/// F61.11 (ideia do genericagent, MIT): fração (0..=1) dos pontos de uma grade de 4 px cujo
/// maior desvio de canal RGB passa de 24. Tamanhos diferentes contam como mudança total. É um
/// sinal barato de que o clique fez efeito, sem modelo.
pub fn mudanca_na_tela(antes: &image::RgbaImage, depois: &image::RgbaImage) -> f64 {
    if antes.dimensions() != depois.dimensions() {
        return 1.0;
    }
    let mut pontos = 0u32;
    let mut mudados = 0u32;
    for y in (0..antes.height()).step_by(4) {
        for x in (0..antes.width()).step_by(4) {
            let (a, d) = (antes.get_pixel(x, y), depois.get_pixel(x, y));
            pontos += 1;
            if (0..3).any(|c| a[c].abs_diff(d[c]) > 24) {
                mudados += 1;
            }
        }
    }
    if pontos == 0 {
        return 0.0;
    }
    f64::from(mudados) / f64::from(pontos)
}

/// Lado máximo da imagem que o modelo vê, em px.
pub const LADO_MAXIMO: u32 = 1568;
/// Bloco de 28×28 px: a imagem é contada em blocos, não em px.
pub const BLOCO: u32 = 28;
/// Máximo de blocos na imagem inteira. Os modelos aceitam 1568, mas nas medidas de 25/12 o
/// Sonnet errou menos o ponto com 1280x720 (46x26 blocos) do que com 1456x819.
pub const BLOCOS_MAXIMOS: u32 = 46 * 26;

/// Escala da imagem que o modelo vê: encolhe até caber no lado máximo e nos blocos
/// máximos. A mesma conta volta as coordenadas.
pub fn escala(largura: u32, altura: u32) -> f64 {
    if largura == 0 || altura == 0 || cabe(largura, altura) {
        return 1.0;
    }
    // Maior largura inteira que cabe, mantendo a proporção; a altura é arredondada
    // na mesma proporção, no mínimo 1.
    let mut lo = 1u32;
    let mut hi = largura;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let h = ((altura as f64 * mid as f64 / largura as f64).round() as u32).max(1);
        if cabe(mid, h) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo as f64 / largura as f64
}

/// O tamanho com que a tela chega ao modelo, sem o preenchimento preto.
pub fn tamanho_da_imagem(largura: u32, altura: u32) -> (u32, u32) {
    let e = escala(largura, altura);
    let lado = |n: u32| (n as f64 * e).round() as u32;
    (lado(largura), lado(altura))
}

/// Cabe = cada lado arredondado para cima a múltiplos de 28 não passa do lado máximo,
/// e o total de blocos não passa do máximo.
fn cabe(largura: u32, altura: u32) -> bool {
    let blocos = |n: u32| n.div_ceil(BLOCO);
    let (bl, ba) = (blocos(largura), blocos(altura));
    bl * BLOCO <= LADO_MAXIMO && ba * BLOCO <= LADO_MAXIMO && bl * ba <= BLOCOS_MAXIMOS
}

/// Ponto da imagem → ponto da tela (somando a origem do monitor).
pub fn ponto_na_tela(x: u32, y: u32, tamanho: (u32, u32), origem: (i32, i32)) -> (i32, i32) {
    let e = escala(tamanho.0, tamanho.1);
    (
        origem.0 + (x as f64 / e).round() as i32,
        origem.1 + (y as f64 / e).round() as i32,
    )
}

/// Resultado de conferir a tela depois de uma ação: mudou, não mudou ou incerto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Efeito {
    Mudou,
    NaoMudou,
    Incerto,
}

/// Classifica a fração de pontos mudados em três faixas: abaixo de `MUDANCA_MINIMA / 4`
/// não mudou; acima de `MUDANCA_MINIMA * 4` mudou; senão incerto. O caso incerto é o único
/// em que vale gastar um olhar do modelo na imagem.
pub fn efeito(mudanca: f64) -> Efeito {
    if mudanca < MUDANCA_MINIMA / 4.0 {
        Efeito::NaoMudou
    } else if mudanca > MUDANCA_MINIMA * 4.0 {
        Efeito::Mudou
    } else {
        Efeito::Incerto
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F67.6: dois monitores (2560 px à esquerda e acima do principal, 1920 px) juntos numa
    /// imagem só; os pontos das pontas da imagem caem nas pontas da área de trabalho.
    #[test]
    fn dois_monitores_com_origem_negativa_acertam_as_pontas() {
        let (largura, altura) = (2560 + 1920, 1080);
        let origem = (-2560, -200);
        assert_eq!(
            ponto_na_tela(0, 0, (largura, altura), origem),
            (-2560, -200)
        );
        let e = escala(largura, altura);
        let ultimo = ((largura - 1) as f64 * e).round() as u32;
        let (x, _) = ponto_na_tela(ultimo, 0, (largura, altura), origem);
        assert!((x - 1919).abs() <= 1, "x={x}");
        // O começo do monitor principal (x = 0 na área de trabalho).
        let (x0, _) = ponto_na_tela((2560.0 * e).round() as u32, 0, (largura, altura), origem);
        assert!(x0.abs() <= 1, "x0={x0}");
    }

    #[test]
    fn efeito_tem_tres_faixas() {
        assert_eq!(efeito(0.0), Efeito::NaoMudou);
        assert_eq!(efeito(MUDANCA_MINIMA), Efeito::Incerto);
        assert_eq!(efeito(0.5), Efeito::Mudou);
    }

    #[test]
    fn hospedeiro_da_loja_casa_pelo_nome_da_loja() {
        let mut j = janela("Application Frame Host", "Calculadora");
        j.programa = "ApplicationFrameHost.exe".into();
        j.loja = "Calculadora".into();
        assert!(app_casa(&j, &["Calculadora".to_string()]));
        assert!(!app_casa(&j, &["Calc".to_string()]));
    }

    #[test]
    fn hospedeiro_minimizado_diz_para_trazer_a_frente() {
        let mut j = janela("Application Frame Host", "Calculadora");
        j.programa = "ApplicationFrameHost.exe".into();
        j.minimizada = true;
        let recusa = regras().alvo("bot", &j, 1).unwrap_err();
        assert!(recusa.contains("computador.abrir_programa"), "{recusa}");
    }

    #[test]
    fn destino_vale_no_inteiro_por_caso() {
        for (destino, vale) in [
            (
                r"shell:AppsFolder\windows.immersivecontrolpanel_x!microsoft.windows.immersivecontrolpanel",
                false,
            ),
            (r"shell:AppsFolder\Microsoft.WindowsTerminal_x!App", false),
            (r"shell:AppsFolder\Microsoft.WindowsCalculator_x!App", true),
            (r"C:\x\cmd.exe", false),
            (r"C:\x\paint.EXE", true),
            (r"C:\x\a.bat", false),
            ("", false),
            ("/usr/bin/bash", false),
            ("/usr/bin/gedit", true),
        ] {
            assert_eq!(destino_vale_no_inteiro(destino), vale, "{destino}");
        }
    }

    #[test]
    fn so_palavras_de_fabricante_nao_sao_um_aplicativo() {
        for nome in ["Microsoft", "Microsoft Windows", " windows  microsoft "] {
            assert!(so_fabricante(nome), "{nome}");
        }
        for nome in ["", "Microsoft Word", "windows explorer"] {
            assert!(!so_fabricante(nome), "{nome}");
        }
    }

    #[test]
    fn hospedeiro_sem_loja_nao_casa() {
        let mut j = janela("Application Frame Host", "Calculadora");
        j.programa = "ApplicationFrameHost.exe".into();
        assert!(!app_casa(&j, &["Calculadora".to_string()]));
    }

    #[test]
    fn loja_de_terminal_e_recusada_no_inteiro() {
        let mut j = janela("Windows Terminal", "powershell");
        j.programa = "WindowsTerminal.exe".into();
        j.loja = "Windows Terminal".into();
        assert!(!ControleComputador::vale_no_inteiro(&j));
    }

    fn janela(app: &str, titulo: &str) -> Janela {
        Janela {
            dono: None,
            id: 1,
            pid: 100,
            app: app.into(),
            programa: app.into(),
            loja: String::new(),
            titulo: titulo.into(),
            x: 0,
            y: 0,
            largura: 800,
            altura: 600,
            foco: true,
            minimizada: false,
            atravessa: false,
            z: 1,
        }
    }

    #[test]
    fn clique_passa_pela_janela_que_atravessa() {
        let mut cima = janela("notepad", "doc.txt");
        cima.z = 2;
        cima.atravessa = true;
        let baixo = janela("notepad", "doc.txt");
        assert_eq!(
            janela_no_ponto(&[cima, baixo], 10, 10).map(|j| j.z),
            Some(1)
        );
    }

    #[test]
    fn mudanca_na_tela_conta_os_pontos_que_mudaram() {
        let base = image::RgbaImage::new(400, 400);
        assert_eq!(mudanca_na_tela(&base, &base), 0.0);
        let mut quadrado = base.clone();
        for y in 0..40 {
            for x in 0..40 {
                quadrado.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
        // 10x10 dos 100x100 pontos da grade.
        assert_eq!(mudanca_na_tela(&base, &quadrado), 0.01);
        assert_eq!(
            mudanca_na_tela(&base, &image::RgbaImage::new(500, 400)),
            1.0
        );
    }

    fn regras() -> ControleComputador {
        let mut r = ControleComputador {
            ligado: true,
            ..Default::default()
        };
        r.apps_por_bot.insert(
            "escritor".into(),
            vec!["notepad".into(), "Excel.exe".into()],
        );
        r
    }

    #[test]
    fn so_apps_liberados_para_o_bot() {
        let r = regras();
        assert!(r
            .alvo(
                "escritor",
                &janela("Notepad.exe", "Sem título - Bloco de Notas"),
                1
            )
            .is_ok());
        assert!(r.alvo("escritor", &janela("EXCEL", "Pasta1"), 1).is_ok());
        let e = r
            .alvo("escritor", &janela("firefox", "Notícias"), 1)
            .unwrap_err();
        assert!(e.contains("não está liberado"), "{e}");
        // Bot sem lista não usa nada.
        assert!(r.alvo("outro", &janela("notepad", "x"), 1).is_err());
        // O próprio Zylos nunca.
        let mut z = janela("notepad", "x");
        z.pid = 1;
        assert!(r
            .alvo("escritor", &z, 1)
            .unwrap_err()
            .contains("próprio Zylos"));
    }

    /// Defeito 128: no Windows o nome do app é a descrição do arquivo, que não é o nome que a
    /// tela pede.
    #[test]
    fn o_nome_do_executavel_libera_o_app_no_windows() {
        let r = regras();
        let com = |app: &str, programa: &str| {
            let mut j = janela(app, "Pasta1");
            j.programa = programa.into();
            j
        };
        for (app, programa) in [
            ("Microsoft Excel", "EXCEL.EXE"),
            ("Bloco de notas", "notepad.exe"),
            // Sem o executável, o fabricante não atrapalha.
            ("Microsoft Excel", ""),
        ] {
            assert!(r.alvo("escritor", &com(app, programa), 1).is_ok(), "{app}");
        }
        // O executável tem de ser igual, não só começar parecido.
        for (app, programa) in [
            ("Outro editor", "notepad2.exe"),
            ("Notepad++", "notepad++.exe"),
            ("Microsoft Excelente", ""),
            ("Windows PowerShell", "powershell.exe"),
            ("Microsoft Word", "WINWORD.EXE"),
        ] {
            assert!(r.alvo("escritor", &com(app, programa), 1).is_err(), "{app}");
        }
        // A recusa diz o nome que a pessoa pode escrever na lista.
        let e = r
            .alvo("escritor", &com("Microsoft Word", "WINWORD.EXE"), 1)
            .unwrap_err();
        assert!(e.contains("\"Microsoft Word\" (WINWORD.EXE)"), "{e}");
        // "word" é como a pessoa chama; o executável é outro.
        let mut w = regras();
        w.apps_por_bot
            .insert("escritor".into(), vec!["word".into()]);
        assert!(w
            .alvo("escritor", &com("Microsoft Word", "WINWORD.EXE"), 1)
            .is_ok());
        // Título bloqueado continua bloqueado mesmo com o executável liberado.
        let mut b = com("Microsoft Excel", "EXCEL.EXE");
        b.titulo = "senhas - senha.xlsx".into();
        assert!(r.alvo("escritor", &b, 1).unwrap_err().contains("bloqueada"));
    }

    #[test]
    fn recusa_sem_titulo_nem_palavra() {
        let mut r = regras();
        r.titulos_bloqueados = vec!["senha".into()];
        let mut j = janela("chrome", "Senhas - Google Chrome");
        j.pid = 100;
        let e = r.alvo("escritor", &j, 1).unwrap_err();
        assert!(e.contains("bloqueada"), "{e}");
        assert!(!e.contains("Senhas"), "{e}");
        assert!(!e.contains("senha"), "{e}");
    }

    #[test]
    fn plural_casa_com_a_palavra_bloqueada() {
        let lista = vec!["senha".into()];
        assert_eq!(
            palavra_bloqueada("senhas - google chrome", &lista).as_deref(),
            Some("senha")
        );
        assert_eq!(
            palavra_bloqueada("senhas.txt", &lista).as_deref(),
            Some("senha")
        );
        assert_eq!(palavra_bloqueada("senha", &lista).as_deref(), Some("senha"));
        assert_eq!(palavra_bloqueada("senhasx", &lista), None);
        assert_eq!(palavra_bloqueada("senhas", &[]), None);
    }

    #[test]
    fn so_o_fabricante_nao_libera_nada() {
        let mut r = regras();
        r.apps_por_bot.insert(
            "amplo".into(),
            vec!["Microsoft".into(), " windows ".into(), "google.exe".into()],
        );
        for (app, programa) in [
            ("Microsoft Excel", "EXCEL.EXE"),
            ("Windows PowerShell", "powershell.exe"),
            ("Google Chrome", "chrome.exe"),
        ] {
            let mut j = janela(app, "Pasta1");
            j.programa = programa.into();
            assert!(r.alvo("amplo", &j, 1).is_err(), "{app}");
        }
        assert_eq!(r.nomes_amplos(), ["Microsoft", "windows", "google.exe"]);
        assert!(regras().nomes_amplos().is_empty());
        // Com o nome do programa junto, vale.
        r.apps_por_bot
            .insert("certo".into(), vec!["windows powershell".into()]);
        assert!(r
            .alvo("certo", &janela("Windows PowerShell", "Pasta1"), 1)
            .is_ok());
    }

    #[test]
    fn senhas_e_bancos_bloqueados_pelo_titulo() {
        let r = regras();
        for t in [
            "Itaú - Internet Banking",
            "Bitwarden",
            "Digite sua SENHA",
            "Banco do Brasil",
            "Pagar com Pix",
        ] {
            let e = r.alvo("escritor", &janela("notepad", t), 1).unwrap_err();
            assert!(e.contains("bloqueada"), "{t}: {e}");
        }
        assert!(r
            .alvo("escritor", &janela("notepad", "relatorio.txt"), 1)
            .is_ok());
        // Palavra inteira: "pixel" e "bankruptcy" não bloqueiam.
        assert!(r
            .alvo("escritor", &janela("notepad", "pixel art.txt"), 1)
            .is_ok());
        assert!(r
            .alvo("escritor", &janela("notepad", "bankruptcy.txt"), 1)
            .is_ok());
    }

    #[test]
    fn nunca_digita_em_senha_nem_em_tela_de_entrada() {
        let r = regras();
        let j = janela("notepad", "notas.txt");
        assert!(r.pode_digitar("escritor", &j, 1, false).is_ok());
        assert!(r
            .pode_digitar("escritor", &j, 1, true)
            .unwrap_err()
            .contains("senha"));
        let login = janela("notepad", "Entrar na sua conta");
        assert!(r
            .pode_digitar("escritor", &login, 1, false)
            .unwrap_err()
            .contains("entrada"));
    }

    #[test]
    fn lista_so_o_que_o_bot_pode_ver() {
        let r = regras();
        let js = vec![
            janela("notepad", "a.txt"),
            janela("chrome", "Gmail"),
            janela("notepad", "senha.txt"),
            janela("notepad", ""),
        ];
        let v: Vec<_> = r
            .visiveis("escritor", &js, 1)
            .iter()
            .map(|j| j.titulo.clone())
            .collect();
        assert_eq!(v, vec!["a.txt"]);
    }

    #[test]
    fn clique_cai_na_janela_da_frente() {
        let mut a = janela("notepad", "a");
        a.z = 1;
        let mut b = janela("chrome", "b");
        b.z = 2;
        b.x = 100;
        b.largura = 100;
        let js = vec![a, b];
        assert_eq!(janela_no_ponto(&js, 150, 10).unwrap().titulo, "b");
        assert_eq!(janela_no_ponto(&js, 50, 10).unwrap().titulo, "a");
        assert!(janela_no_ponto(&js, 5000, 10).is_none());
    }

    #[test]
    fn coordenadas_da_imagem_voltam_para_a_tela() {
        assert_eq!(escala(1280, 720), 1.0);
        assert_eq!(ponto_na_tela(10, 20, (1280, 720), (0, 0)), (10, 20));
        // 4K encolhe para 1288×725: o ponto 644 da imagem é o 1920 da tela.
        assert_eq!(ponto_na_tela(644, 100, (3840, 2160), (0, 0)), (1920, 298));
        // Monitor à direita.
        assert_eq!(ponto_na_tela(0, 0, (1280, 720), (1920, 0)), (1920, 0));
    }

    #[test]
    fn so_id_da_loja_vira_atalho() {
        assert!(id_da_loja("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"));
        for ruim in ["C:\\x!.exe", "a/b!c", "a\"!b", "a!\nb", "sem-marca"] {
            assert!(!id_da_loja(ruim), "{ruim}");
        }
    }

    #[test]
    fn escala_1920x1080_da_1288x725() {
        let e = escala(1920, 1080);
        assert_eq!((1920.0 * e).round() as u32, 1288);
        assert_eq!((1080.0 * e).round() as u32, 725);
        // Os quatro cantos voltam para a tela, com erro de no máximo 1 px.
        for (x, y, esperado) in [
            (0, 0, (0, 0)),
            (1287, 0, (1919, 0)),
            (0, 724, (0, 1079)),
            (1287, 724, (1919, 1079)),
        ] {
            let (tx, ty) = ponto_na_tela(x, y, (1920, 1080), (0, 0));
            assert!(
                (tx - esperado.0).abs() <= 1 && (ty - esperado.1).abs() <= 1,
                "{x},{y} -> {tx},{ty}"
            );
        }
    }

    #[test]
    fn escala_3840x2160_e_tela_em_pe() {
        let e = escala(3840, 2160);
        assert_eq!((3840.0 * e).round() as u32, 1288);
        assert_eq!((2160.0 * e).round() as u32, 725);
        let e = escala(1080, 1920);
        assert_eq!((1080.0 * e).round() as u32, 724);
        assert_eq!((1920.0 * e).round() as u32, 1287);
    }

    #[test]
    fn padrao_vem_desligado_e_com_bloqueios() {
        let r = ControleComputador::default();
        assert!(!r.ligado);
        assert!(r.titulos_bloqueados.iter().any(|t| t == "senha"));
        let lido: ControleComputador = serde_json::from_str("{}").unwrap();
        assert_eq!(lido, r);
    }

    #[test]
    fn prazo_min_padrao_e_trinta() {
        assert_eq!(ControleComputador::default().prazo_min, 30);
        let lido: ControleComputador = serde_json::from_str("{}").unwrap();
        assert_eq!(lido.prazo_min, 30);
    }

    #[test]
    fn imagens_nao_ficam_de_fabrica_e_as_antigas_esperam_a_escolha() {
        let lido: ControleComputador = serde_json::from_str("{}").unwrap();
        assert_eq!(lido.guardar_imagens_dias, Some(0));
        assert!(!lido.imagens_escolhidas);
        let nunca: ControleComputador =
            serde_json::from_str(r#"{"guardar_imagens_dias":null}"#).unwrap();
        assert_eq!(nunca.guardar_imagens_dias, None);
    }

    fn com_inteiro(apps: &[&str]) -> ControleComputador {
        let mut r = ControleComputador::default();
        r.computador_inteiro.push("bot".into());
        r.apps_por_bot
            .insert("bot".into(), apps.iter().map(|s| s.to_string()).collect());
        r
    }

    #[test]
    fn modo_inteiro_desligado_nao_muda_nada() {
        let r = ControleComputador::default();
        assert!(!r.inteiro("bot") && !r.pode_usar("bot"));
        assert!(r.alvo("bot", &janela("notepad", "Notas"), 1).is_err());
        // Ligado para um bot, o outro segue como estava.
        assert!(com_inteiro(&[])
            .alvo("outro", &janela("notepad", "Notas"), 1)
            .is_err());
    }

    #[test]
    fn modo_inteiro_libera_programa_fora_da_lista_menos_senha_banco_e_zylos() {
        let r = com_inteiro(&[]);
        assert!(r.pode_usar("bot"));
        assert!(r.alvo("bot", &janela("excel", "Planilha"), 1).is_ok());
        assert!(r
            .alvo("bot", &janela("chrome", "Banco do Brasil"), 1)
            .is_err());
        assert!(r.alvo("bot", &janela("chrome", "Minha senha"), 1).is_err());
        assert!(r.alvo("bot", &janela("zylos", "Zylos"), 100).is_err());
    }

    #[test]
    fn modo_inteiro_reconhece_terminal_pelo_executavel_e_pelo_nome_mostrado() {
        let r = com_inteiro(&[]);
        // No Windows o app é a descrição do executável, na língua da pessoa.
        for (app, programa) in [
            ("Windows PowerShell", "powershell"),
            ("Processador de Comandos do Windows", "cmd"),
            ("Nome trocado", "cmd"),
            ("Prompt de Comando", "outro"),
            ("KeePass Password Safe", "KeePass"),
            ("", ""),
        ] {
            let mut j = janela(app, "Trabalho");
            j.programa = programa.into();
            assert!(r.alvo("bot", &j, 1).is_err(), "{app} / {programa}");
        }
        let mut j = janela("Windows PowerShell", "Trabalho");
        j.programa = "powershell".into();
        assert!(com_inteiro(&["powershell"]).alvo("bot", &j, 1).is_ok());
    }

    #[test]
    fn modo_inteiro_nao_usa_o_executar_nem_digita_no_explorador() {
        let r = com_inteiro(&[]);
        assert!(r.alvo("bot", &janela("explorer", "Executar"), 1).is_err());
        assert!(r
            .alvo(
                "bot",
                &janela("ApplicationFrameHost", "Segurança do Windows"),
                1
            )
            .is_err());
        let pasta = janela("explorer", "Documentos");
        assert!(r.alvo("bot", &pasta, 1).is_ok());
        assert!(r.pode_digitar("bot", &pasta, 1, false).is_err());
        assert!(com_inteiro(&["explorer"])
            .pode_digitar("bot", &pasta, 1, false)
            .is_ok());
    }

    #[test]
    fn configuracao_antiga_sem_os_campos_novos_continua_abrindo() {
        let c: ControleComputador = serde_json::from_str(
            r#"{"ligado":true,"apps_por_bot":{"bot":["notepad"]},"prazo_min":15}"#,
        )
        .unwrap();
        assert!(c.computador_inteiro.is_empty() && c.pastas_por_bot.is_empty());
        assert_eq!(c.prazo_min, 15);
    }
}
