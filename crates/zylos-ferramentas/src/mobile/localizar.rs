//! F29 29.D2: acha o alvo na tela pela árvore de acessibilidade, depois pelo texto lido na
//! captura (OCR), e por último aceita uma coordenada dada. Ideia do Artemis, refeita em Rust.
//! Módulo puro (sem I/O): quem lê a captura é um [`LeitorTexto`].
//! Rascunho: claude-sonnet-5-5 via GhostCLI; revisado e ajustado pelo coordenador.

use super::{achar, Alvo, Elemento};

/// Uma linha de texto lida na captura pelo OCR, com as palavras e suas caixas (x1,y1,x2,y2).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LinhaLida {
    pub texto: String,
    pub caixa: [i32; 4],
    pub palavras: Vec<PalavraLida>,
}

/// Uma palavra lida pelo OCR, com a sua caixa.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PalavraLida {
    pub texto: String,
    pub caixa: [i32; 4],
}

/// Quem lê o texto de uma captura PNG: o OCR local (feature `ocr`) ou um leitor falso nos testes.
pub trait LeitorTexto: Send + Sync {
    fn nome(&self) -> String;
    fn ler(&self, png: &[u8]) -> Result<Vec<LinhaLida>, String>;
}

/// De onde veio a localização.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fonte {
    Arvore,
    Ocr,
    Coordenada,
}

/// Onde tocar: centro da caixa, de onde veio, a caixa (se houver) e o que casou.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Localizacao {
    pub ponto: (i32, i32),
    pub fonte: Fonte,
    pub caixa: Option<[i32; 4]>,
    pub achado: String,
}

/// Minúsculas, sem acento, espaços repetidos viram um, pontas aparadas.
pub fn sem_acento(s: &str) -> String {
    let mut saida = String::with_capacity(s.len());
    let mut espaco = false;
    for c in s.chars() {
        let base = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'ê' | 'è' | 'É' | 'Ê' | 'È' => 'e',
            'í' | 'ì' | 'Í' | 'Ì' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' | 'Ó' | 'Ô' | 'Õ' | 'Ò' => 'o',
            'ú' | 'ü' | 'ù' | 'Ú' | 'Ü' | 'Ù' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            c if c.is_whitespace() => ' ',
            _ => c.to_ascii_lowercase(),
        };
        if base == ' ' {
            if espaco {
                continue;
            }
            espaco = true;
        } else {
            espaco = false;
        }
        saida.push(base);
    }
    saida.trim().to_string()
}

/// Distância de edição (Levenshtein) por caractere.
pub fn distancia(a: &str, b: &str) -> usize {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    let mut linha: Vec<usize> = (0..=y.len()).collect();
    for i in 1..=x.len() {
        let mut diagonal = linha[0];
        linha[0] = i;
        for j in 1..=y.len() {
            let acima = linha[j];
            linha[j] = (linha[j] + 1)
                .min(linha[j - 1] + 1)
                .min(diagonal + usize::from(x[i - 1] != y[j - 1]));
            diagonal = acima;
        }
    }
    linha[y.len()]
}

/// Nota de quanto `lido` corresponde a `pedido` (os dois já passados por [`sem_acento`]):
/// 4 = igual; 3 = igual a menos de 1 edição (pedido com 4+ caracteres: o OCR troca letra);
/// 2 = contém o pedido; 1 = contém a menos de 1 edição (pedido com 6+ caracteres); 0 = nada.
pub fn nota(lido: &str, pedido: &str) -> u8 {
    if pedido.is_empty() || lido.is_empty() {
        return 0;
    }
    if lido == pedido {
        return 4;
    }
    let n = pedido.chars().count();
    if n >= 4 && distancia(lido, pedido) < 2 {
        return 3;
    }
    if lido.contains(pedido) {
        return 2;
    }
    if n >= 6 {
        let cs: Vec<char> = lido.chars().collect();
        if cs.len() > n
            && cs
                .windows(n)
                .any(|j| distancia(&j.iter().collect::<String>(), pedido) < 2)
        {
            return 1;
        }
    }
    0
}

fn unir(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// Procura o texto nas linhas lidas. Considera a linha inteira e cada sequência contígua de
/// palavras com o mesmo número de palavras do pedido. Maior nota ganha; empate: tamanho mais
/// perto do pedido, depois mais de cima, depois mais à esquerda. Nota 0 = não acha.
pub fn achar_no_texto(linhas: &[LinhaLida], pedido: &str) -> Option<([i32; 4], String)> {
    let q = sem_acento(pedido);
    if q.is_empty() {
        return None;
    }
    let n_palavras = q.split(' ').count();
    let mut candidatas: Vec<(u8, [i32; 4], String)> = Vec::new();
    for linha in linhas {
        candidatas.push((
            nota(&sem_acento(&linha.texto), &q),
            linha.caixa,
            linha.texto.clone(),
        ));
        if linha.palavras.len() >= n_palavras {
            for grupo in linha.palavras.windows(n_palavras) {
                let texto = grupo
                    .iter()
                    .map(|p| p.texto.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                let caixa = grupo
                    .iter()
                    .skip(1)
                    .fold(grupo[0].caixa, |c, p| unir(c, p.caixa));
                candidatas.push((nota(&sem_acento(&texto), &q), caixa, texto));
            }
        }
    }
    let alvo = q.chars().count();
    candidatas
        .into_iter()
        .filter(|(n, ..)| *n > 0)
        .max_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| {
                    let da = a.2.chars().count().abs_diff(alvo);
                    let db = b.2.chars().count().abs_diff(alvo);
                    db.cmp(&da)
                })
                .then_with(|| b.1[1].cmp(&a.1[1]))
                .then_with(|| b.1[0].cmp(&a.1[0]))
        })
        .map(|(_, caixa, texto)| (caixa, texto))
}

fn da_arvore(el: &Elemento, achado: String) -> Localizacao {
    Localizacao {
        ponto: el.centro(),
        fonte: Fonte::Arvore,
        caixa: Some(el.limites),
        achado,
    }
}

/// É um interruptor (liga/desliga ou caixa de marcar)?
fn e_interruptor(e: &Elemento) -> bool {
    let classe = e.classe.rsplit('.').next().unwrap_or(&e.classe);
    classe.contains("Switch") || classe.contains("Toggle") || classe == "CheckBox"
}

/// O interruptor da mesma linha, à direita do rótulo (53.11): nas Configurações a linha
/// inteira tem o texto e o interruptor fica na borda direita; tocar no centro da linha às
/// vezes não muda nada. Pega o mais perto entre os que cruzam a altura do rótulo.
fn interruptor_da_linha<'a>(tela: &'a [Elemento], rotulo: &Elemento) -> Option<&'a Elemento> {
    let (cx, cy) = rotulo.centro();
    tela.iter()
        .filter(|e| e_interruptor(e) && e.limites[2] > e.limites[0])
        .filter(|e| e.limites[1] <= cy && cy <= e.limites[3] && e.limites[0] >= cx)
        .min_by_key(|e| e.limites[0] - cx)
}

/// Do rótulo achado na árvore: se a linha tem um interruptor, toca nele.
fn do_rotulo(tela: &[Elemento], el: &Elemento, achado: String) -> Localizacao {
    let mut loc = da_arvore(el, achado);
    if !e_interruptor(el) {
        if let Some(sw) = interruptor_da_linha(tela, el) {
            loc.ponto = sw.centro();
        }
    }
    loc
}

/// A árvore de novo, comparando sem acento: igual ganha de contém; entre iguais o clicável;
/// empate, o primeiro.
fn achar_sem_acento<'a>(tela: &'a [Elemento], pedido: &str) -> Option<(&'a Elemento, String)> {
    let q = sem_acento(pedido);
    if q.is_empty() {
        return None;
    }
    tela.iter()
        .filter(|e| e.visivel())
        .filter_map(|e| {
            [&e.texto, &e.descricao]
                .into_iter()
                .map(|t| {
                    let n = sem_acento(t);
                    let nota = if n == q {
                        2
                    } else if n.contains(&q) {
                        1
                    } else {
                        0
                    };
                    (nota, t.clone())
                })
                .max_by_key(|(n, _)| *n)
                .filter(|(n, _)| *n > 0)
                .map(|(n, t)| (n, e, t))
        })
        .max_by(|(na, a, _), (nb, b, _)| {
            na.cmp(nb)
                .then(a.clicavel.cmp(&b.clicavel))
                .then(b.numero.cmp(&a.numero))
        })
        .map(|(_, e, t)| (e, t))
}

/// Localiza o alvo: 1) árvore com [`achar`]; 2) se o alvo é texto, a árvore sem acento;
/// 3) se ainda não achou e há texto lido da captura, [`achar_no_texto`]. Ponto vira
/// [`Fonte::Coordenada`] direto; id e número só usam a árvore.
pub fn localizar(
    tela: &[Elemento],
    alvo: &Alvo,
    lido: Option<&[LinhaLida]>,
) -> Option<Localizacao> {
    match alvo {
        Alvo::Ponto(x, y) => Some(Localizacao {
            ponto: (*x, *y),
            fonte: Fonte::Coordenada,
            caixa: None,
            achado: String::new(),
        }),
        Alvo::Texto(pedido) => {
            if let Some(el) = achar(tela, alvo) {
                let achado = if el.texto.is_empty() {
                    &el.descricao
                } else {
                    &el.texto
                };
                return Some(do_rotulo(tela, el, achado.clone()));
            }
            if let Some((el, t)) = achar_sem_acento(tela, pedido) {
                return Some(do_rotulo(tela, el, t));
            }
            let (caixa, achado) = achar_no_texto(lido?, pedido)?;
            Some(Localizacao {
                ponto: ((caixa[0] + caixa[2]) / 2, (caixa[1] + caixa[3]) / 2),
                fonte: Fonte::Ocr,
                caixa: Some(caixa),
                achado,
            })
        }
        Alvo::Id(id) => achar(tela, alvo).map(|el| da_arvore(el, id.clone())),
        Alvo::Numero(n) => achar(tela, alvo).map(|el| da_arvore(el, n.to_string())),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn elemento(numero: usize, texto: &str, clicavel: bool) -> Elemento {
        Elemento {
            numero,
            texto: texto.to_string(),
            id: format!("id{numero}"),
            descricao: String::new(),
            classe: String::new(),
            clicavel,
            ativo: true,
            marcado: false,
            senha: false,
            focado: false,
            limites: [0, 0, 10 + numero as i32 * 10, 20 + numero as i32 * 10],
            pacote: String::new(),
        }
    }

    fn linha(texto: &str, caixa: [i32; 4], palavras: Vec<(&str, [i32; 4])>) -> LinhaLida {
        LinhaLida {
            texto: texto.to_string(),
            caixa,
            palavras: palavras
                .into_iter()
                .map(|(t, c)| PalavraLida {
                    texto: t.to_string(),
                    caixa: c,
                })
                .collect(),
        }
    }

    fn so(t: &str, c: [i32; 4]) -> LinhaLida {
        linha(t, c, vec![(t, c)])
    }

    #[test]
    fn rotulo_com_interruptor_na_linha_toca_no_interruptor() {
        let rotulo = Elemento {
            classe: "android.widget.TextView".into(),
            limites: [48, 600, 700, 660],
            ..elemento(1, "Auto-rotate screen", false)
        };
        let chave = Elemento {
            classe: "android.widget.Switch".into(),
            limites: [900, 590, 1032, 670],
            ..elemento(2, "", true)
        };
        let outra_linha = Elemento {
            classe: "android.widget.Switch".into(),
            limites: [900, 800, 1032, 880],
            ..elemento(3, "", true)
        };
        let tela = [rotulo, chave, outra_linha];
        let l = localizar(&tela, &Alvo::Texto("Auto-rotate".into()), None).unwrap();
        assert_eq!(l.ponto, (966, 630), "centro do interruptor da mesma linha");
        assert_eq!(
            l.caixa,
            Some([48, 600, 700, 660]),
            "a caixa continua a do rótulo"
        );
        // Sem interruptor na linha, o centro do rótulo.
        let l = localizar(&tela[..1], &Alvo::Texto("Auto-rotate".into()), None).unwrap();
        assert_eq!(l.ponto, (374, 630));
    }

    #[test]
    fn arvore_ganha_com_ocr_presente() {
        let tela = vec![elemento(1, "Configurações", true)];
        let lido = vec![so("Configuracoes", [100, 100, 150, 110])];
        let loc = localizar(&tela, &Alvo::Texto("Configurações".into()), Some(&lido)).unwrap();
        assert_eq!(loc.fonte, Fonte::Arvore);
        assert_eq!(loc.ponto, (10, 15));
    }

    #[test]
    fn arvore_sem_acento_acha_configuracoes() {
        let tela = vec![elemento(1, "Configurações avançadas", true)];
        let loc = localizar(&tela, &Alvo::Texto("configuracoes avancadas".into()), None).unwrap();
        assert_eq!(loc.fonte, Fonte::Arvore);
        assert_eq!(loc.achado, "Configurações avançadas");
    }

    #[test]
    fn alvo_so_no_ocr_pega_so_a_palavra() {
        let lido = vec![linha(
            "Aceitar todos os cookies",
            [0, 0, 100, 20],
            vec![
                ("Aceitar", [0, 0, 30, 20]),
                ("todos", [35, 0, 60, 20]),
                ("os", [65, 0, 80, 20]),
                ("cookies", [85, 0, 100, 20]),
            ],
        )];
        let loc = localizar(&[], &Alvo::Texto("Aceitar".into()), Some(&lido)).unwrap();
        assert_eq!(loc.fonte, Fonte::Ocr);
        assert_eq!(loc.caixa, Some([0, 0, 30, 20]));
        let loc = localizar(&[], &Alvo::Texto("todos os".into()), Some(&lido)).unwrap();
        assert_eq!(loc.caixa, Some([35, 0, 80, 20]));
    }

    #[test]
    fn ocr_com_uma_letra_errada_acha() {
        let lido = vec![so("Contlnuar", [0, 0, 40, 10])];
        let loc = localizar(&[], &Alvo::Texto("Continuar".into()), Some(&lido)).unwrap();
        assert_eq!(loc.fonte, Fonte::Ocr);
        assert_eq!(loc.achado, "Contlnuar");
        // O alfabeto do OCR não tem acento: "Próximo" sai "Prximo".
        let lido = vec![so("Prximo", [0, 0, 40, 10])];
        assert!(localizar(&[], &Alvo::Texto("Próximo".into()), Some(&lido)).is_some());
    }

    #[test]
    fn igual_ganha_de_contem_entre_linhas() {
        let lido = vec![
            linha(
                "Salvar rascunho",
                [0, 20, 80, 30],
                vec![("Salvar", [0, 20, 30, 30]), ("rascunho", [35, 20, 80, 30])],
            ),
            so("Salvar", [0, 100, 30, 110]),
        ];
        let loc = localizar(&[], &Alvo::Texto("salvar".into()), Some(&lido)).unwrap();
        // As duas candidatas são "Salvar" iguais; a de cima ganha (a palavra da 1ª linha).
        assert_eq!(loc.caixa, Some([0, 20, 30, 30]));
        let lido = vec![
            so("Salvar rascunho", [0, 20, 80, 30]),
            so("Salvar", [0, 100, 30, 110]),
        ];
        let loc = localizar(&[], &Alvo::Texto("salvar".into()), Some(&lido)).unwrap();
        assert_eq!(loc.caixa, Some([0, 100, 30, 110]), "igual ganha de contém");
    }

    #[test]
    fn sem_parecido_ou_vazio_da_none() {
        let lido = vec![so("Bem-vindo", [0, 0, 40, 10])];
        assert!(localizar(&[], &Alvo::Texto("Sair".into()), Some(&lido)).is_none());
        assert!(localizar(&[], &Alvo::Texto(String::new()), Some(&lido)).is_none());
        assert!(localizar(&[], &Alvo::Texto("Sair".into()), None).is_none());
    }

    #[test]
    fn ponto_vira_coordenada() {
        let loc = localizar(&[], &Alvo::Ponto(10, 20), None).unwrap();
        assert_eq!(loc.fonte, Fonte::Coordenada);
        assert_eq!(loc.ponto, (10, 20));
        assert_eq!(loc.caixa, None);
    }

    #[test]
    fn nota_e_distancia() {
        assert_eq!(nota("abd", "abc"), 0, "pedido curto não aceita erro");
        assert_eq!(nota("continuar agora", "continuar"), 2);
        assert_eq!(nota("contlnuar agora", "continuar"), 1);
        assert_eq!(distancia("kitten", "sitting"), 3);
        assert_eq!(sem_acento("  Ação\tRÁPIDA "), "acao rapida");
    }
}
