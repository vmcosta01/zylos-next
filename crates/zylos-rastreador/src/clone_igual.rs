//! Deixa o clone igual ao original: compara as fotos das duas páginas e ajusta até três vezes
//! (F39.102). O melhor resultado é o que fica na pasta.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use tokio_util::sync::CancellationToken;
use zylos_visual_qa::{comparar, pintar_caixas, Diferenca, Faixa, NoEstilo, Relatorio};

use crate::clonar::{clonar_de_html, Baixador, PedidoClone};
use crate::clone_fotos::{Foto, Fotografo};
use crate::clone_pasta::{apagar, devolver, guardar, IGUALDADE};

/// Largura das fotos: tela de computador.
pub const LARGURA: u32 = 1280;
/// A partir desta nota (de 0 a 100) não vale ajustar mais. Alta porque o fundo vazio conta como
/// igual: um título de outra cor numa página simples já dá 99,6.
pub const NOTA_BOA: f64 = 99.9;
pub const MAX_AJUSTES: usize = 3;
const MAX_DIFERENCAS: usize = 100;
/// Quanto a nota pode cair para trazer conteúdo que faltava: um texto a menos pesa pouco na foto,
/// mas a página sem ele não serve.
const PERDA_ACEITA: f64 = 10.0;

/// Um ajuste tentado.
#[derive(Debug, Clone, Serialize)]
pub struct Tentativa {
    pub n: usize,
    pub o_que: String,
    pub nota: f64,
    /// Melhorou? Só o que melhora fica no clone.
    pub valeu: bool,
}

/// O resultado, gravado em `igualdade.json`.
#[derive(Debug, Clone, Serialize)]
pub struct Igualdade {
    pub nota_inicial: f64,
    pub nota_final: f64,
    /// O original apareceu sem texto nem figura: as notas não dizem nada.
    pub original_vazio: bool,
    pub tentativas: Vec<Tentativa>,
    /// Trechos da página (em pixels, de cima para baixo) que ainda estão diferentes.
    pub faixas: Vec<Faixa>,
    /// As maiores diferenças que sobraram.
    pub diferencas: Vec<Diferenca>,
    pub total_diferencas: usize,
    pub so_no_original: usize,
    pub so_no_clone: usize,
    /// Logos trocados por marcador, fora da conta de propósito.
    pub marcas_ignoradas: usize,
    pub avisos: Vec<String>,
}

/// Regras de `ajustes.css`: (caminho do elemento, propriedade) → valor do original.
type Regras = BTreeMap<(String, String), String>;

struct Medida {
    foto: Arc<Foto>,
    qa: Relatorio,
}

/// O que não muda de uma rodada para outra.
struct Rodada<'a> {
    original: Arc<Foto>,
    url_clone: &'a str,
    fotos: &'a dyn Fotografo,
    cancelar: &'a CancellationToken,
}

impl Rodada<'_> {
    async fn medir(&self) -> Result<Medida, String> {
        let foto = Arc::new(
            fotografar(
                self.fotos,
                self.url_clone,
                Some(self.url_clone),
                self.cancelar,
            )
            .await?,
        );
        let (o, c) = (self.original.clone(), foto.clone());
        // Comparar pixel a pixel ocupa o processador: fora das tarefas de rede.
        let qa = tokio::task::spawn_blocking(move || comparar_sem_marcas(&o, &c))
            .await
            .map_err(|e| e.to_string())??;
        Ok(Medida { foto, qa })
    }
}

async fn fotografar(
    fotos: &dyn Fotografo,
    url: &str,
    local: Option<&str>,
    cancelar: &CancellationToken,
) -> Result<Foto, String> {
    tokio::select! {
        _ = cancelar.cancelled() => Err("cancelado".into()),
        f = fotos.fotografar(url, local, LARGURA) => f,
    }
}

/// Compara deixando de fora os logos trocados por marcador, que são diferentes de propósito.
fn comparar_sem_marcas(original: &Foto, clone: &Foto) -> Result<Relatorio, String> {
    if clone.marcas.is_empty() {
        return comparar(&original.png, &clone.png, &original.nos, &clone.nos);
    }
    let eh_marca = |n: &NoEstilo| {
        clone.marcas.iter().any(|m| {
            n.caminho
                .strip_prefix(m.as_str())
                .is_some_and(|resto| resto.is_empty() || resto.starts_with('>'))
        })
    };
    let separar = |nos: &[NoEstilo]| -> (Vec<NoEstilo>, Vec<NoEstilo>) {
        nos.iter().cloned().partition(|n| eh_marca(n))
    };
    let (marcas_o, nos_o) = separar(&original.nos);
    let (marcas_c, nos_c) = separar(&clone.nos);
    let caixas: Vec<[f64; 4]> = marcas_o.iter().chain(&marcas_c).map(|n| n.caixa).collect();
    comparar(
        &pintar_caixas(&original.png, &caixas)?,
        &pintar_caixas(&clone.png, &caixas)?,
        &nos_o,
        &nos_c,
    )
}

/// Quantos elementos do original faltam no clone. Falta é o sinal de site montado por
/// JavaScript, que o arquivo baixado não traz. Com logo trocado, o `svg` fica de fora: ele
/// vira imagem de propósito.
fn faltam(original: &Foto, clone: &Foto) -> usize {
    let tem: BTreeSet<&str> = clone.nos.iter().map(|n| n.caminho.as_str()).collect();
    original
        .nos
        .iter()
        .filter(|n| !tem.contains(n.caminho.as_str()))
        .filter(|n| n.tag != "svg" || clone.marcas.is_empty())
        .count()
}

/// O original não mostrou texto nem figura? A nota alta de duas páginas vazias enganaria.
pub(crate) fn vazia(f: &Foto) -> bool {
    !f.nos.iter().any(|n| {
        !n.texto.trim().is_empty()
            || matches!(
                n.tag.as_str(),
                "img" | "svg" | "canvas" | "video" | "iframe"
            )
            || n.estilos
                .get("background-image")
                .is_some_and(|v| v != "none")
    })
}

/// O caminho vira seletor de CSS: só o que o coletor escreve.
fn caminho_seguro(c: &str) -> bool {
    !c.is_empty()
        && c.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "->:()".contains(c))
}

/// O valor vem do site: não pode fechar a regra nem chamar outro arquivo.
fn valor_seguro(v: &str) -> bool {
    !v.trim().is_empty()
        && !v.contains(['{', '}', ';', '<', '\\', '@', '!'])
        && !v.contains("/*")
        && !v.contains("url(")
        && v.matches('"').count() % 2 == 0
        && v.matches('\'').count() % 2 == 0
}

/// Junta às regras o que ainda está diferente; devolve quantas entraram ou mudaram.
fn acrescentar(regras: &mut Regras, diferencas: &[Diferenca], com_tamanho: bool) -> usize {
    let mut novas = 0;
    for d in diferencas {
        let tamanho = matches!(d.propriedade.as_str(), "width" | "height");
        // `caixa.*` é medida, não propriedade.
        if d.propriedade.starts_with("caixa.")
            || (tamanho && !com_tamanho)
            || !caminho_seguro(&d.caminho)
            || !valor_seguro(&d.original)
        {
            continue;
        }
        let chave = (d.caminho.clone(), d.propriedade.clone());
        if regras.insert(chave, d.original.clone()).as_ref() != Some(&d.original) {
            novas += 1;
        }
    }
    novas
}

fn css(regras: &Regras) -> String {
    let mut por_caminho: BTreeMap<&str, String> = BTreeMap::new();
    for ((caminho, propriedade), valor) in regras {
        *por_caminho.entry(caminho).or_default() += &format!("{propriedade}:{valor}!important;");
    }
    let mut s = String::from(
        "/* ajustes da comparação com o original; só em tela larga, a que foi comparada */\n",
    );
    if !por_caminho.is_empty() {
        s += "@media (min-width:1024px){\n";
        for (caminho, corpo) in por_caminho {
            s += &format!("{caminho}{{{corpo}}}\n");
        }
        s += "}\n";
    }
    s
}

fn gravar_ajustes(destino: &Path, regras: &Regras) -> Result<(), String> {
    std::fs::write(destino.join("recursos/ajustes.css"), css(regras))
        .map_err(|e| format!("não consegui gravar os ajustes: {e}"))
}

/// Refaz o clone com o HTML que o navegador desenhou e mede. O clone de antes volta se o novo
/// não trouxer conteúdo que faltava nem ficar melhor, ou se algo falhar.
async fn refazer(
    r: &Rodada<'_>,
    pedido: &PedidoClone,
    destino: &Path,
    baixador: &dyn Baixador,
    antes: &Medida,
) -> Result<Medida, (Option<f64>, String)> {
    let falhou = |e: String| (None, e);
    let url = url::Url::parse(&r.original.url).map_err(|e| falhou(e.to_string()))?;
    let trouxe = |m: &Medida| {
        faltam(&r.original, &m.foto) < faltam(&r.original, &antes.foto)
            && m.qa.nota > antes.qa.nota - PERDA_ACEITA
    };
    let lado = guardar(destino).map_err(falhou)?;
    let novo = async {
        tokio::select! {
            _ = r.cancelar.cancelled() => Err("cancelado".to_string()),
            f = clonar_de_html(pedido, &r.original.html, &url, destino, baixador) => {
                f.map_err(|e| e.to_string())
            }
        }?;
        r.medir().await
    }
    .await;
    match novo {
        Ok(m) if trouxe(&m) || m.qa.nota > antes.qa.nota => {
            apagar(&lado).map_err(falhou)?;
            Ok(m)
        }
        outro => {
            devolver(&lado, destino).map_err(falhou)?;
            Err(match outro {
                Ok(m) => (Some(m.qa.nota), String::new()),
                Err(e) => falhou(e),
            })
        }
    }
}

/// Compara o clone em `destino`, servido em `url_clone`, com o original, e ajusta.
pub async fn igualar(
    pedido: &PedidoClone,
    destino: &Path,
    url_clone: &str,
    fotos: &dyn Fotografo,
    baixador: &dyn Baixador,
    cancelar: &CancellationToken,
    avisar: &(dyn Fn(String) + Send + Sync),
) -> Result<Igualdade, String> {
    avisar("fotografando o original e o clone".into());
    let original = Arc::new(
        fotografar(fotos, &pedido.url, None, cancelar)
            .await
            .map_err(|e| format!("original: {e}"))?,
    );
    let rodada = Rodada {
        original,
        url_clone,
        fotos,
        cancelar,
    };
    let mut melhor = rodada.medir().await.map_err(|e| format!("clone: {e}"))?;
    let nota_inicial = melhor.qa.nota;
    let mut tentativas: Vec<Tentativa> = Vec::new();
    let mut avisos = Vec::new();

    if faltam(&rodada.original, &melhor.foto) > 0 {
        avisar("o site é montado por JavaScript; refazendo com a página já desenhada".into());
        let nota = match refazer(&rodada, pedido, destino, baixador, &melhor).await {
            Ok(m) => {
                melhor = m;
                Some((melhor.qa.nota, true))
            }
            Err((Some(nota), _)) => Some((nota, false)),
            Err((None, e)) => {
                avisos.push(format!(
                    "não consegui refazer com a página já desenhada: {e}"
                ));
                None
            }
        };
        if let Some((nota, valeu)) = nota {
            tentativas.push(Tentativa {
                n: 1,
                o_que: "refazer com a página já desenhada pelo navegador".into(),
                nota,
                valeu,
            });
        }
    }

    let mut regras = Regras::new();
    // Largura e altura fixas só quando o resto não bastou: prendem o desenho da página.
    let mut com_tamanho = false;
    while tentativas.len() < MAX_AJUSTES && melhor.qa.nota < NOTA_BOA {
        let mut novas = regras.clone();
        if acrescentar(&mut novas, &melhor.qa.diferencas, com_tamanho) == 0 {
            if com_tamanho {
                break;
            }
            com_tamanho = true;
            continue;
        }
        let n = tentativas.len() + 1;
        avisar(format!(
            "ajuste {n} de até {MAX_AJUSTES}: o clone está {}% igual",
            numero(melhor.qa.nota)
        ));
        let medida = match gravar_ajustes(destino, &novas) {
            Ok(()) => rodada.medir().await,
            Err(e) => Err(e),
        };
        let (nota, valeu) = match medida {
            Ok(m) if m.qa.nota > melhor.qa.nota => {
                regras = novas;
                melhor = m;
                (melhor.qa.nota, true)
            }
            outra => {
                gravar_ajustes(destino, &regras)?;
                match outra {
                    Ok(m) => (m.qa.nota, false),
                    Err(e) => {
                        avisos.push(format!("parei os ajustes no meio: {e}"));
                        break;
                    }
                }
            }
        };
        tentativas.push(Tentativa {
            n,
            o_que: if com_tamanho {
                "copiar os estilos e os tamanhos que estavam diferentes".into()
            } else {
                "copiar os estilos que estavam diferentes".into()
            },
            nota,
            valeu,
        });
        if com_tamanho && !valeu {
            break;
        }
        com_tamanho = true;
    }

    if rodada.original.cortada || melhor.foto.cortada {
        avisos.push(format!(
            "a página é muito alta; comparei só os primeiros {} pixels",
            zylos_ferramentas::navegador::ALTURA_MAXIMA_FOTO
        ));
    }
    if rodada.original.mudando {
        avisos.push(
            "a página original ainda mudava sozinha quando foi copiada, então a cópia pode estar \
             incompleta; confira na prévia"
                .into(),
        );
    }
    if fontes_trocadas(destino) {
        avisos.push(
            "as fontes de serviços externos ficaram de fora, então as letras podem ter outro \
             desenho"
                .into(),
        );
    }
    let qa = melhor.qa;
    let r = Igualdade {
        nota_inicial,
        nota_final: qa.nota,
        original_vazio: vazia(&rodada.original),
        tentativas,
        faixas: qa.faixas,
        total_diferencas: qa.diferencas.len(),
        diferencas: qa.diferencas.into_iter().take(MAX_DIFERENCAS).collect(),
        so_no_original: qa.so_no_original.len(),
        so_no_clone: qa.so_no_clone.len(),
        marcas_ignoradas: melhor.foto.marcas.len(),
        avisos,
    };
    let json = serde_json::to_vec_pretty(&r).map_err(|e| e.to_string())?;
    std::fs::write(destino.join(IGUALDADE), json)
        .map_err(|e| format!("não consegui gravar {IGUALDADE}: {e}"))?;
    Ok(r)
}

fn fontes_trocadas(destino: &Path) -> bool {
    std::fs::read(destino.join("clone.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v["marcas"].as_array().cloned())
        .is_some_and(|m| m.iter().any(|m| m["tipo"] == "fonte"))
}

fn numero(n: f64) -> String {
    format!("{n:.1}").replace('.', ",")
}

/// O resultado em português simples, para a conversa e o terminal.
pub fn texto(i: &Igualdade) -> String {
    let avisos: String = i
        .avisos
        .iter()
        .map(|a| format!("Atenção: {a}.\n"))
        .collect();
    if i.original_vazio {
        return format!(
            "Não deu para comparar: a página original apareceu vazia para o navegador, então a \
             cópia também pode estar vazia. Confira se ela abre sem login.\n{avisos}"
        );
    }
    let mut s = format!(
        "O clone ficou {}% igual ao original numa tela de computador ({LARGURA} pixels de \
         largura)",
        numero(i.nota_final)
    );
    if i.tentativas.is_empty() {
        s += ", sem precisar de ajuste.\n";
    } else {
        s += &format!("; começou em {}%.\n", numero(i.nota_inicial));
    }
    let mut antes = i.nota_inicial;
    for t in &i.tentativas {
        let subiu = t.nota > antes;
        if t.valeu {
            antes = t.nota;
        }
        s += &format!(
            "- Ajuste {}: {}. {}\n",
            t.n,
            t.o_que,
            if t.valeu && subiu {
                format!("Subiu para {}%.", numero(t.nota))
            } else if t.valeu {
                format!(
                    "Ficou, porque trouxe conteúdo que faltava ({}%).",
                    numero(t.nota)
                )
            } else {
                format!("Deu {}% e foi desfeito.", numero(t.nota))
            }
        );
    }
    // Faixas vizinhas contam como um trecho só.
    let mut trechos: Vec<(u32, u32)> = Vec::new();
    for f in &i.faixas {
        match trechos.last_mut() {
            Some(t) if t.1 == f.y0 => t.1 = f.y1,
            _ => trechos.push((f.y0, f.y1)),
        }
    }
    if !trechos.is_empty() {
        let lista: Vec<String> = trechos
            .iter()
            .take(6)
            .map(|(a, b)| format!("{a} a {b}"))
            .collect();
        s += &format!(
            "Ainda há diferença nestes trechos, em pixels a partir do topo: {}{}.\n",
            lista.join("; "),
            if trechos.len() > 6 { " e outros" } else { "" }
        );
    }
    if !i.diferencas.is_empty() {
        s += &format!(
            "Diferenças de estilo que sobraram: {}. As maiores:\n",
            i.total_diferencas
        );
        for d in i.diferencas.iter().take(8) {
            s += &format!(
                "- {}: {} é {} no original e {} no clone\n",
                d.caminho, d.propriedade, d.original, d.clone
            );
        }
    }
    if i.marcas_ignoradas > 0 {
        s += &format!(
            "{} logo(s) trocado(s) por marcador ficaram fora da conta.\n",
            i.marcas_ignoradas
        );
    }
    s + &avisos
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clonar::{Baixado, Declaracao};
    use crate::clone_pasta::clonar_em;
    use async_trait::async_trait;
    use std::path::PathBuf;
    use std::sync::Mutex;

    const ALVO: &str = "html>body:nth-of-type(1)>p:nth-of-type(1)";
    const LOGO: &str = "html>body:nth-of-type(1)>img:nth-of-type(1)";

    struct Site;
    #[async_trait]
    impl Baixador for Site {
        async fn baixar(&self, url: &url::Url) -> Result<Baixado, String> {
            Ok(Baixado {
                url: url.clone(),
                tipo: "text/html".into(),
                corpo: b"<body><p>baixado</p></body>".to_vec(),
            })
        }
    }

    fn png(linhas_pretas: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(20, 1000, |_, y| {
            image::Rgb([if y < linhas_pretas { 0 } else { 255 }; 3])
        });
        let mut s = std::io::Cursor::new(Vec::new());
        img.write_to(&mut s, image::ImageFormat::Png).unwrap();
        s.into_inner()
    }

    fn no(caminho: &str, estilos: &[(&str, &str)]) -> NoEstilo {
        NoEstilo {
            caminho: caminho.into(),
            tag: "p".into(),
            texto: "oi".into(),
            caixa: [0.0, 0.0, 20.0, 1000.0],
            estilos: estilos
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    type Desenho = dyn Fn(&str, &str) -> Result<Foto, String> + Send + Sync;

    /// O navegador de mentira: desenha o clone conforme o HTML e o `ajustes.css` do disco.
    struct Falso {
        destino: PathBuf,
        original: Foto,
        clone: Box<Desenho>,
        fotos: Mutex<usize>,
    }

    #[async_trait]
    impl Fotografo for Falso {
        async fn fotografar(&self, _: &str, local: Option<&str>, l: u32) -> Result<Foto, String> {
            assert_eq!(l, LARGURA);
            if local.is_none() {
                return Ok(self.original.clone());
            }
            *self.fotos.lock().unwrap() += 1;
            let ler = |p: &str| std::fs::read_to_string(self.destino.join(p)).unwrap();
            (self.clone)(&ler("index.html"), &ler("recursos/ajustes.css"))
        }
    }

    fn foto(linhas_pretas: u32, nos: Vec<NoEstilo>) -> Foto {
        Foto {
            png: png(linhas_pretas),
            nos,
            html: "<body><p>desenhado</p></body>".into(),
            url: "https://exemplo.test/".into(),
            ..Default::default()
        }
    }

    async fn rodar(
        original: Foto,
        clone: impl Fn(&str, &str) -> Result<Foto, String> + Send + Sync + 'static,
        cancelar: &CancellationToken,
    ) -> (tempfile::TempDir, Result<Igualdade, String>, usize) {
        let d = tempfile::tempdir().unwrap();
        let pedido = PedidoClone {
            url: "https://exemplo.test/".into(),
            declaracao: Some(Declaracao::SouDono),
            manter_marcas: false,
            max_recursos: 10,
        };
        clonar_em(&pedido, d.path(), &Site).await.unwrap();
        let falso = Falso {
            destino: d.path().into(),
            original,
            clone: Box::new(clone),
            fotos: Mutex::new(0),
        };
        let r = igualar(
            &pedido,
            d.path(),
            "http://127.0.0.1:1/",
            &falso,
            &Site,
            cancelar,
            &|_| {},
        )
        .await;
        let n = *falso.fotos.lock().unwrap();
        (d, r, n)
    }

    fn ajustes(d: &tempfile::TempDir) -> String {
        std::fs::read_to_string(d.path().join("recursos/ajustes.css")).unwrap()
    }

    #[tokio::test]
    async fn ja_igual_nao_ajusta() {
        let nos = vec![no(ALVO, &[("color", "red")])];
        let igual = nos.clone();
        let (d, r, fotos) = rodar(
            foto(0, nos),
            move |_, _| Ok(foto(0, igual.clone())),
            &CancellationToken::new(),
        )
        .await;
        let r = r.unwrap();
        assert_eq!((r.nota_final, fotos), (100.0, 1));
        assert!(r.tentativas.is_empty() && !ajustes(&d).contains("@media"));
        assert!(d.path().join(IGUALDADE).exists());
        assert!(texto(&r).contains("100,0% igual"), "{}", texto(&r));
    }

    #[tokio::test]
    async fn estilo_primeiro_e_tamanho_depois() {
        let (d, r, _) = rodar(
            foto(0, vec![no(ALVO, &[("color", "red"), ("height", "10px")])]),
            |_, css| {
                let cor = css.contains("color:red!important");
                let alto = css.contains("height:10px!important");
                assert!(cor || !alto, "o tamanho não vem antes dos estilos");
                Ok(foto(
                    match (cor, alto) {
                        (true, true) => 0,
                        (true, false) => 200,
                        _ => 500,
                    },
                    vec![no(
                        ALVO,
                        &[
                            ("color", if cor { "red" } else { "blue" }),
                            ("height", if alto { "10px" } else { "9px" }),
                        ],
                    )],
                ))
            },
            &CancellationToken::new(),
        )
        .await;
        let r = r.unwrap();
        assert_eq!(
            r.tentativas.iter().map(|t| t.nota).collect::<Vec<_>>(),
            [80.0, 100.0]
        );
        assert_eq!((r.nota_inicial, r.nota_final), (50.0, 100.0));
        assert!(ajustes(&d).contains("@media (min-width:1024px)"));
        assert!(ajustes(&d).contains(&format!("{ALVO}{{")));
    }

    #[tokio::test]
    async fn ajuste_que_piora_e_desfeito() {
        let (d, r, _) = rodar(
            foto(0, vec![no(ALVO, &[("color", "red")])]),
            |_, css| {
                let mexeu = css.contains("color");
                Ok(foto(
                    if mexeu { 900 } else { 500 },
                    vec![no(ALVO, &[("color", "blue")])],
                ))
            },
            &CancellationToken::new(),
        )
        .await;
        let r = r.unwrap();
        assert_eq!(r.nota_final, 50.0);
        assert!(r.tentativas.iter().all(|t| !t.valeu));
        assert!(!ajustes(&d).contains("color"));
        assert!(texto(&r).contains("foi desfeito"));
    }

    #[tokio::test]
    async fn no_maximo_tres_ajustes() {
        let vez = Mutex::new(0);
        let (_d, r, fotos) = rodar(
            foto(
                0,
                vec![no(ALVO, &[("a", "0"), ("b", "0"), ("c", "0"), ("d", "0")])],
            ),
            move |_, _| {
                // Cada foto mostra um pouco menos de erro e outra propriedade errada.
                let mut v = vez.lock().unwrap();
                *v += 1;
                let errada = ["a", "b", "c", "d"][(*v - 1) as usize % 4];
                let estilos: Vec<(&str, &str)> = ["a", "b", "c", "d"]
                    .map(|p| (p, if p == errada { "1" } else { "0" }))
                    .to_vec();
                Ok(foto(900 - 100 * *v, vec![no(ALVO, &estilos)]))
            },
            &CancellationToken::new(),
        )
        .await;
        assert_eq!((r.unwrap().tentativas.len(), fotos), (MAX_AJUSTES, 4));
    }

    #[tokio::test]
    async fn site_de_javascript_e_refeito_e_volta_se_piorar() {
        for melhora in [true, false] {
            let (d, r, _) = rodar(
                foto(
                    0,
                    vec![
                        no(ALVO, &[]),
                        no("html>body:nth-of-type(1)>p:nth-of-type(2)", &[]),
                    ],
                ),
                move |html, _| {
                    let refeito = html.contains("desenhado");
                    let pretas = if refeito == melhora { 0 } else { 500 };
                    Ok(foto(pretas + 100, vec![no(ALVO, &[])]))
                },
                &CancellationToken::new(),
            )
            .await;
            let r = r.unwrap();
            assert_eq!(r.tentativas[0].valeu, melhora);
            let html = std::fs::read_to_string(d.path().join("index.html")).unwrap();
            assert_eq!(html.contains("desenhado"), melhora);
            assert!(d.path().join("recursos/ajustes.css").exists());
        }
    }

    #[tokio::test]
    async fn conteudo_que_faltava_fica_mesmo_sem_subir_a_nota() {
        const SEGUNDO: &str = "html>body:nth-of-type(1)>p:nth-of-type(2)";
        let nos = vec![no(ALVO, &[]), no(SEGUNDO, &[])];
        let todos = nos.clone();
        let (d, r, _) = rodar(
            foto(0, nos),
            move |html, _| {
                Ok(if html.contains("desenhado") {
                    foto(550, todos.clone())
                } else {
                    foto(500, vec![no(ALVO, &[])])
                })
            },
            &CancellationToken::new(),
        )
        .await;
        let r = r.unwrap();
        assert!(r.tentativas[0].valeu);
        assert!(texto(&r).contains("trouxe conteúdo que faltava"));
        let html = std::fs::read_to_string(d.path().join("index.html")).unwrap();
        assert!(html.contains("desenhado"));
    }

    #[tokio::test]
    async fn original_vazio_avisa_que_a_nota_nao_vale() {
        let mut vazio = no("html>body:nth-of-type(1)", &[]);
        vazio.texto.clear();
        let clone = vazio.clone();
        let (_d, r, _) = rodar(
            foto(0, vec![vazio]),
            move |_, _| Ok(foto(0, vec![clone.clone()])),
            &CancellationToken::new(),
        )
        .await;
        let t = texto(&r.unwrap());
        assert!(t.contains("apareceu vazia") && !t.contains('%'), "{t}");
    }

    #[tokio::test]
    async fn original_que_ainda_mudava_avisa() {
        let mut original = foto(0, vec![no(ALVO, &[])]);
        original.mudando = true;
        let (_d, r, _) = rodar(
            original,
            |_, _| Ok(foto(0, vec![no(ALVO, &[])])),
            &CancellationToken::new(),
        )
        .await;
        let t = texto(&r.unwrap());
        assert!(t.contains("100,0%") && t.contains("incompleta"), "{t}");
    }

    #[tokio::test]
    async fn logo_trocado_nao_conta() {
        let mut original = foto(0, vec![no(ALVO, &[]), no(LOGO, &[("width", "1px")])]);
        original.nos[1].caixa = [0.0, 0.0, 20.0, 100.0];
        let (_d, r, _) = rodar(
            original.clone(),
            move |_, _| {
                let mut f = foto(100, original.nos.clone());
                f.nos[1].estilos.clear();
                f.marcas = vec![LOGO.into()];
                Ok(f)
            },
            &CancellationToken::new(),
        )
        .await;
        let r = r.unwrap();
        assert_eq!((r.nota_final, r.marcas_ignoradas), (100.0, 1));
        assert!(r.tentativas.is_empty() && r.total_diferencas == 0);
    }

    #[tokio::test]
    async fn cancelar_no_meio_deixa_o_melhor() {
        let cancelar = CancellationToken::new();
        let c = cancelar.clone();
        let (d, r, _) = rodar(
            foto(0, vec![no(ALVO, &[("color", "red")])]),
            move |_, css| {
                if css.contains("color") {
                    c.cancel();
                    return Err("o navegador fechou".into());
                }
                Ok(foto(500, vec![no(ALVO, &[("color", "blue")])]))
            },
            &cancelar,
        )
        .await;
        let r = r.unwrap();
        assert_eq!(r.nota_final, 50.0);
        assert!(r.avisos[0].contains("parei os ajustes"));
        assert!(!ajustes(&d).contains("color"));
    }

    #[test]
    fn valor_do_site_nao_escapa_da_regra() {
        let dif = |caminho: &str, propriedade: &str, original: &str| Diferenca {
            caminho: caminho.into(),
            propriedade: propriedade.into(),
            original: original.into(),
            clone: String::new(),
            impacto: zylos_visual_qa::Impacto::Cor,
            y: 0.0,
        };
        let mut regras = Regras::new();
        let ruins = [
            dif(ALVO, "color", "red}body{display:none"),
            dif(ALVO, "color", "red;x:y"),
            dif(ALVO, "background-image", "url(http://x)"),
            dif(ALVO, "font-family", "\"aberta"),
            dif(ALVO, "color", ""),
            dif(ALVO, "caixa.x", "1.00"),
            dif("p{}", "color", "red"),
            dif(ALVO, "width", "10px"),
        ];
        assert_eq!(acrescentar(&mut regras, &ruins, false), 0);
        assert_eq!(acrescentar(&mut regras, &ruins, true), 1);
        assert_eq!(acrescentar(&mut regras, &ruins, true), 0);
    }
}
