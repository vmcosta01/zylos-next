//! 111.1: cinco programas abertos numa segunda área de trabalho, sem tocar no que a pessoa vê.
//!
//! Só Windows. Por padrão tenta Bloco de Notas, Explorador e Edge; `ZYLOS_TELA_PROGRAMAS`
//! troca a lista (`word,excel`) e `ZYLOS_TELA_FOTOS` guarda as fotos numa pasta. Recusa programa
//! que já esteja aberto na área da pessoa.
#![cfg(windows)]
#![allow(
    unsafe_code,
    reason = "a prova fala com a API C do Windows; cada bloco unsafe tem seu SAFETY."
)]

mod gestos;
mod tela;

use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use gestos::{clicar, digitar, itens, texto, Item};
use tela::{janelas_da_pessoa, JanelaDaTela, SegundaTela};
use windows::Win32::Foundation::POINT;
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow};

const ABRIR: Duration = Duration::from_secs(45);
const EFEITO: Duration = Duration::from_secs(10);
const ITEM_DE_LISTA: i32 = 50007;
const BOTAO: i32 = 50000;
const CAMPO: i32 = 50004;
const PAGINA: &str = "<!doctype html><meta charset=utf-8><title>parada</title>\
    <input aria-label=campo style='font-size:30px'>\
    <button style='font-size:30px' onclick=\"document.title='clicou '+document.querySelector('input').value\">\
    enviar</button>";

type Passo = Result<String, String>;

struct Programa {
    nome: &'static str,
    /// Executáveis onde ele costuma estar; o primeiro que existe vale.
    onde: &'static [&'static str],
    classe: &'static str,
}

const PROGRAMAS: &[Programa] = &[
    Programa {
        nome: "notas",
        onde: &[r"C:\Windows\System32\notepad.exe"],
        classe: "Notepad",
    },
    Programa {
        nome: "explorador",
        onde: &[r"C:\Windows\explorer.exe"],
        classe: "CabinetWClass",
    },
    Programa {
        nome: "edge",
        onde: &[
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ],
        classe: "Chrome_WidgetWin_1",
    },
    Programa {
        nome: "word",
        onde: &[
            r"C:\Program Files\Microsoft Office\root\Office16\WINWORD.EXE",
            r"C:\Program Files (x86)\Microsoft Office\root\Office16\WINWORD.EXE",
        ],
        classe: "OpusApp",
    },
    Programa {
        nome: "excel",
        onde: &[
            r"C:\Program Files\Microsoft Office\root\Office16\EXCEL.EXE",
            r"C:\Program Files (x86)\Microsoft Office\root\Office16\EXCEL.EXE",
        ],
        classe: "XLMAIN",
    },
];

/// O que é da pessoa e não pode mudar.
#[derive(Debug, PartialEq)]
struct Pessoa {
    mouse: (i32, i32),
    frente: isize,
    area_de_transferencia: u32,
    janelas: Vec<isize>,
}

fn pessoa() -> Pessoa {
    let mut p = POINT::default();
    let mut janelas: Vec<isize> = janelas_da_pessoa().iter().map(|j| j.id).collect();
    janelas.sort_unstable();
    // SAFETY: três consultas sem efeito; `p` é válido.
    unsafe {
        let _ = GetCursorPos(&mut p);
        Pessoa {
            mouse: (p.x, p.y),
            frente: GetForegroundWindow().0 as isize,
            area_de_transferencia: GetClipboardSequenceNumber(),
            janelas,
        }
    }
}

fn esperar<T>(prazo: Duration, mut tentar: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    let limite = Instant::now() + prazo;
    loop {
        match tentar() {
            Ok(v) => return Ok(v),
            Err(e) if Instant::now() > limite => return Err(e),
            Err(_) => std::thread::sleep(Duration::from_millis(300)),
        }
    }
}

/// Roda um gesto na área da tela, com prazo folgado.
fn na<T: Send + 'static>(
    tela: &SegundaTela,
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tela.na_tela(Duration::from_secs(30), f)?
}

fn achar(
    tela: &SegundaTela,
    janela: isize,
    papel: i32,
    nome: &'static str,
) -> Result<Item, String> {
    na(tela, move || {
        itens(janela)?
            .into_iter()
            .find(|i| i.papel == papel && i.nome.starts_with(nome))
            .ok_or_else(|| format!("não achei {nome}"))
    })
}

struct Resultado {
    abriu: Passo,
    foto: Passo,
    leu: Passo,
    digitou: Passo,
    clicou: Passo,
}

impl Resultado {
    fn nao_abriu(erro: String) -> Self {
        let depois = || Err("não abriu".to_string());
        Self {
            abriu: Err(erro),
            foto: depois(),
            leu: depois(),
            digitou: depois(),
            clicou: depois(),
        }
    }

    fn passos(&self) -> [(&'static str, &Passo); 5] {
        [
            ("abriu", &self.abriu),
            ("foto", &self.foto),
            ("leu", &self.leu),
            ("digitou", &self.digitou),
            ("clicou", &self.clicou),
        ]
    }
}

fn provar(tela: &SegundaTela, programa: &Programa, pasta: &Path) -> Resultado {
    let Some(exe) = programa.onde.iter().find(|c| Path::new(c).exists()) else {
        return Resultado::nao_abriu("não está instalado".into());
    };
    if janelas_da_pessoa()
        .iter()
        .any(|j| j.classe == programa.classe)
    {
        return Resultado::nao_abriu("já está aberto na tela da pessoa".into());
    }
    let p = pasta.display();
    let linha = match programa.nome {
        "notas" => format!("\"{exe}\" \"{p}\\notas.txt\""),
        "explorador" => format!("\"{exe}\" \"{p}\\pasta\""),
        "edge" => format!(
            "\"{exe}\" --user-data-dir=\"{p}\\perfil\" --no-first-run --no-default-browser-check \
             --force-renderer-accessibility --disable-features=CalculateNativeWinOcclusion \
             --new-window \"{p}\\pagina.html\""
        ),
        // `/q` e `/w`: sem tela de abertura, com um documento novo. `/x`: processo só dele.
        "word" => format!("\"{exe}\" /q /w"),
        _ => format!("\"{exe}\" /x \"{p}\\planilha.csv\""),
    };
    let janela = match tela.abrir(&linha).and_then(|_| {
        esperar(ABRIR, || {
            let janelas = tela.janelas();
            janelas
                .iter()
                .find(|j| j.classe == programa.classe)
                .cloned()
                .ok_or_else(|| {
                    let vistas: Vec<_> = janelas.iter().map(|j| j.classe.as_str()).collect();
                    format!("a janela não apareceu; na segunda tela há {vistas:?}")
                })
        })
    }) {
        Ok(j) => j,
        Err(e) => return Resultado::nao_abriu(e),
    };
    let id = janela.id;
    let leu = esperar(EFEITO * 2, || {
        let n = na(tela, move || itens(id))?.len();
        (n >= 5)
            .then(|| format!("{n} itens"))
            .ok_or_else(|| format!("só {n} itens"))
    });
    let (digitou, clicou) = match programa.nome {
        "notas" | "word" => editar(tela, id),
        "explorador" => pasta_aberta(tela, id),
        "edge" => pagina(tela, id),
        _ => planilha(tela, id),
    };
    Resultado {
        abriu: Ok(format!("{}x{}", janela.largura, janela.altura)),
        foto: fotografar(tela, &janela, programa.nome),
        leu,
        digitou,
        clicou,
    }
}

/// Digita, clica antes da primeira letra e digita outra: o texto diz se o clique pegou.
fn editar(tela: &SegundaTela, id: isize) -> (Passo, Passo) {
    let conter = |quero: &'static str| {
        esperar(EFEITO, || {
            let (t, ponto) = na(tela, move || texto(id))?;
            t.starts_with(quero).then_some(ponto).ok_or_else(|| {
                format!("o texto ficou {:?}", t.chars().take(40).collect::<String>())
            })
        })
    };
    let digitou = esperar(EFEITO, || na(tela, move || texto(id)))
        .and_then(|_| na(tela, move || digitar(id, "segunda tela: ação")))
        .and_then(|()| conter("segunda tela: ação"));
    let clicou = digitou.clone().and_then(|ponto| {
        let ponto = ponto.ok_or("o campo não diz onde está a primeira letra")?;
        na(tela, move || clicar(id, ponto))?;
        std::thread::sleep(Duration::from_millis(300));
        na(tela, move || digitar(id, "X"))?;
        conter("Xsegunda tela")
    });
    (
        digitou.map(|_| "texto relido".into()),
        clicou.map(|_| "cursor mudou de lugar".into()),
    )
}

/// Clica num arquivo e depois digita a primeira letra de outro: a seleção tem de andar.
fn pasta_aberta(tela: &SegundaTela, id: isize) -> (Passo, Passo) {
    let selecionado = |nome: &'static str| {
        esperar(EFEITO, || {
            let i = achar(tela, id, ITEM_DE_LISTA, nome)?;
            i.selecionado
                .then(|| format!("{nome} selecionado"))
                .ok_or_else(|| format!("{nome} não ficou selecionado"))
        })
    };
    let clicou = esperar(EFEITO, || achar(tela, id, ITEM_DE_LISTA, "abacaxi")).and_then(|i| {
        na(tela, move || clicar(id, i.centro()))?;
        selecionado("abacaxi")
    });
    let digitou = na(tela, move || digitar(id, "m")).and_then(|()| selecionado("manga"));
    (digitou, clicou)
}

/// Escreve no campo e clica no botão; a página copia o campo para o título da janela.
fn pagina(tela: &SegundaTela, id: isize) -> (Passo, Passo) {
    let no_titulo = |quero: &'static str| {
        esperar(EFEITO, || {
            let janelas = tela.janelas();
            let titulo = janelas
                .iter()
                .find(|j| j.id == id)
                .map(|j| j.titulo.clone())
                .ok_or("a janela sumiu")?;
            titulo
                .starts_with(quero)
                .then(|| "título mudou".to_string())
                .ok_or_else(|| format!("o título ficou {titulo:?}"))
        })
    };
    let escrever = esperar(EFEITO * 2, || achar(tela, id, CAMPO, "campo")).and_then(|campo| {
        na(tela, move || clicar(id, campo.centro()))?;
        std::thread::sleep(Duration::from_millis(500));
        na(tela, move || digitar(id, "ação"))
    });
    let clicou = esperar(EFEITO, || achar(tela, id, BOTAO, "enviar")).and_then(|botao| {
        na(tela, move || clicar(id, botao.centro()))?;
        no_titulo("clicou")
    });
    (escrever.and_then(|()| no_titulo("clicou ação")), clicou)
}

/// Clica numa célula, digita e confere o nome que a acessibilidade dá à célula escolhida.
fn planilha(tela: &SegundaTela, id: isize) -> (Passo, Passo) {
    const CELULAS: [i32; 2] = [50029, 50007];
    let celula = |nome: &'static str| {
        na(tela, move || {
            itens(id)?
                .into_iter()
                .find(|i| CELULAS.contains(&i.papel) && i.nome.replace('"', "").trim() == nome)
                .ok_or_else(|| format!("não achei a célula {nome}"))
        })
    };
    let clicou = esperar(EFEITO * 2, || celula("B3")).and_then(|c| {
        na(tela, move || clicar(id, c.centro()))?;
        esperar(EFEITO, || {
            celula("B3")?
                .selecionado
                .then(|| "célula B3 escolhida".to_string())
                .ok_or_else(|| "a célula não ficou escolhida".into())
        })
    });
    let digitou = na(tela, move || digitar(id, "4217\n")).and_then(|()| {
        esperar(EFEITO, || {
            na(tela, move || itens(id))?
                .iter()
                .any(|i| i.nome.contains("4217"))
                .then(|| "valor relido".to_string())
                .ok_or_else(|| "o valor não apareceu".into())
        })
    });
    (digitou, clicou)
}

/// Uma foto toda de uma cor é janela que não se desenhou.
fn fotografar(tela: &SegundaTela, janela: &JanelaDaTela, nome: &str) -> Passo {
    let foto = tela.foto(janela.id)?.ok_or("a janela não respondeu")?;
    if let Some(pasta) = std::env::var_os("ZYLOS_TELA_FOTOS") {
        let caminho = Path::new(&pasta).join(format!("{nome}.png"));
        foto.save(caminho)
            .map_err(|e| format!("a foto não foi guardada: {e}"))?;
    }
    let cores: std::collections::HashSet<_> = foto.pixels().step_by(7).map(|p| p.0).collect();
    (cores.len() >= 8)
        .then(|| format!("{} cores", cores.len()))
        .ok_or_else(|| format!("só {} cores", cores.len()))
}

fn preparar(pasta: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta.join("pasta"))?;
    for (nome, conteudo) in [
        ("notas.txt", ""),
        ("pagina.html", PAGINA),
        ("planilha.csv", "a\n1\n"),
        ("pasta/abacaxi.txt", "1"),
        ("pasta/manga.txt", "2"),
    ] {
        std::fs::write(pasta.join(nome), conteudo)?;
    }
    Ok(())
}

#[test]
fn programas_na_segunda_tela_sem_mexer_na_da_pessoa() {
    let escolha =
        std::env::var("ZYLOS_TELA_PROGRAMAS").unwrap_or_else(|_| "notas,explorador,edge".into());
    let pasta = tempfile::tempdir().expect("pasta de teste");
    preparar(pasta.path()).expect("arquivos de teste");

    let mut falhas = Vec::new();
    // Direto no canal: o `cargo test` esconde o `println!` de teste que passa.
    let mut saida = std::io::stderr();
    for programa in PROGRAMAS
        .iter()
        .filter(|p| escolha.split(',').any(|e| e.trim() == p.nome))
    {
        let antes = pessoa();
        let tela = SegundaTela::criar().expect("segunda tela");
        let resultado = provar(&tela, programa, pasta.path());
        let depois = pessoa();
        drop(tela);
        for (passo, r) in resultado.passos() {
            let (marca, texto) = match r {
                Ok(t) => ("sim", t),
                Err(e) => ("NÃO", e),
            };
            writeln!(
                saida,
                "{:<11}| {passo:<8}| {marca} | {texto}",
                programa.nome
            )
            .expect("tabela");
            if r.is_err() {
                falhas.push(format!("{}: {passo}", programa.nome));
            }
        }
        writeln!(
            saida,
            "{:<11}| pessoa  | {}",
            programa.nome,
            if antes == depois { "igual" } else { "MUDOU" }
        )
        .expect("tabela");
        if antes != depois {
            falhas.push(format!("{}: {antes:?} virou {depois:?}", programa.nome));
        }
    }
    assert!(falhas.is_empty(), "{falhas:#?}");
}
