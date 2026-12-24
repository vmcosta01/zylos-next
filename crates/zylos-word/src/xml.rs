//! Árvore XML sem perdas: ler e escrever de volta dá o mesmo conteúdo (F83.2).

use quick_xml::events::{BytesStart, Event};

/// Elemento, com o nome e os valores dos atributos como estão no arquivo (escapados).
#[derive(Debug, Clone, PartialEq)]
pub struct Elemento {
    pub nome: String,
    pub atributos: Vec<(String, String)>,
    pub filhos: Vec<No>,
}

/// O que há dentro de um elemento. `Texto` fica escapado; `Cru` é comentário, instrução ou CDATA.
#[derive(Debug, Clone, PartialEq)]
pub enum No {
    Elemento(Elemento),
    Texto(String),
    Cru(String),
}

/// O documento: a declaração (`antes`) e a raiz.
#[derive(Debug, Clone, PartialEq)]
pub struct Xml {
    pub antes: Vec<No>,
    pub raiz: Elemento,
}

impl Elemento {
    /// Cria um elemento vazio com o nome dado.
    pub fn novo(nome: &str) -> Self {
        Self {
            nome: nome.to_string(),
            atributos: Vec::new(),
            filhos: Vec::new(),
        }
    }

    /// Adiciona ou troca um atributo, escapando o valor.
    pub fn com(mut self, attr: &str, valor: &str) -> Self {
        let escapado = escapar(valor);
        if let Some(par) = self.atributos.iter_mut().find(|p| p.0 == attr) {
            par.1 = escapado;
        } else {
            self.atributos.push((attr.to_string(), escapado));
        }
        self
    }

    /// Devolve o valor decodificado do atributo, se existir.
    pub fn attr(&self, nome: &str) -> Option<String> {
        self.atributos
            .iter()
            .find(|p| p.0 == nome)
            .map(|p| decodificar(&p.1))
    }

    /// Devolve o primeiro filho direto com o nome dado.
    pub fn filho(&self, nome: &str) -> Option<&Elemento> {
        self.filhos.iter().find_map(|n| match n {
            No::Elemento(e) if e.nome == nome => Some(e),
            _ => None,
        })
    }

    /// Devolve o primeiro filho direto mutável com o nome dado.
    pub fn filho_mut(&mut self, nome: &str) -> Option<&mut Elemento> {
        self.filhos.iter_mut().find_map(|n| match n {
            No::Elemento(e) if e.nome == nome => Some(e),
            _ => None,
        })
    }

    /// Itera sobre os filhos que são elementos.
    pub fn elementos(&self) -> impl Iterator<Item = &Elemento> {
        self.filhos.iter().filter_map(|n| match n {
            No::Elemento(e) => Some(e),
            _ => None,
        })
    }

    /// Junta o texto decodificado de todos os nós de texto dentro do elemento.
    pub fn texto(&self) -> String {
        let mut saida = String::new();
        for n in &self.filhos {
            match n {
                No::Texto(t) => saida.push_str(&decodificar(t)),
                No::Cru(c) => {
                    if let Some(c) = c
                        .strip_prefix("<![CDATA[")
                        .and_then(|c| c.strip_suffix("]]>"))
                    {
                        saida.push_str(c);
                    }
                }
                No::Elemento(e) => saida.push_str(&e.texto()),
            }
        }
        saida
    }
}

/// Escapa os caracteres especiais de XML.
pub fn escapar(entrada: &str) -> String {
    let mut saida = String::with_capacity(entrada.len());
    for c in entrada.chars() {
        match c {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '"' => saida.push_str("&quot;"),
            _ => saida.push(c),
        }
    }
    saida
}

/// Decodifica entidades em uma única passada.
pub fn decodificar(entrada: &str) -> String {
    let mut saida = String::with_capacity(entrada.len());
    let mut resto = entrada;
    while let Some(pos) = resto.find('&') {
        saida.push_str(&resto[..pos]);
        let depois = &resto[pos + 1..];
        match depois.find(';') {
            Some(fim) if fim > 0 => {
                let miolo = &depois[..fim];
                match decodificar_entidade(miolo) {
                    Some(c) => {
                        saida.push(c);
                        resto = &depois[fim + 1..];
                    }
                    None => {
                        saida.push('&');
                        resto = depois;
                    }
                }
            }
            _ => {
                saida.push('&');
                resto = depois;
            }
        }
    }
    saida.push_str(resto);
    saida
}

fn decodificar_entidade(miolo: &str) -> Option<char> {
    match miolo {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            if let Some(num) = miolo.strip_prefix("#x") {
                u32::from_str_radix(num, 16).ok().and_then(char::from_u32)
            } else if let Some(num) = miolo.strip_prefix('#') {
                num.parse::<u32>().ok().and_then(char::from_u32)
            } else {
                None
            }
        }
    }
}

/// Um documento comum passa pouco de 30 níveis.
const PROFUNDIDADE_MAX: usize = 200;

/// Lê um documento XML e monta a árvore sem perdas.
pub fn ler(bytes: &[u8]) -> Result<Xml, String> {
    let sem_bom = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let texto = std::str::from_utf8(sem_bom).map_err(|e| format!("XML fora de UTF-8: {e}"))?;
    let mut leitor = quick_xml::Reader::from_str(texto);
    let mut antes: Vec<No> = Vec::new();
    let mut pilha: Vec<Elemento> = Vec::new();
    let mut raiz: Option<Elemento> = None;
    loop {
        let evento = leitor
            .read_event()
            .map_err(|e| format!("XML inválido: {e}"))?;
        let no = match evento {
            Event::Start(e) => {
                if pilha.len() >= PROFUNDIDADE_MAX {
                    return Err("XML com elementos demais um dentro do outro".to_string());
                }
                pilha.push(abrir(&e)?);
                continue;
            }
            Event::Empty(e) => No::Elemento(abrir(&e)?),
            // O leitor já recusa fechamento que não bate com a abertura.
            Event::End(_) => match pilha.pop() {
                Some(el) => No::Elemento(el),
                None => return Err("XML inválido: fechamento sem abertura".to_string()),
            },
            Event::Text(t) => No::Texto(cru(&t)),
            Event::GeneralRef(r) => No::Texto(format!("&{};", cru(&r))),
            Event::CData(c) => No::Cru(format!("<![CDATA[{}]]>", cru(&c))),
            Event::Comment(c) => No::Cru(format!("<!--{}-->", cru(&c))),
            Event::PI(p) => No::Cru(format!("<?{}?>", cru(&p))),
            Event::Decl(d) => No::Cru(format!("<?{}?>", cru(&d))),
            Event::DocType(_) => return Err("XML com DOCTYPE não é aceito".to_string()),
            Event::Eof => break,
        };
        match (pilha.last_mut(), no) {
            (Some(pai), no) => anexar(&mut pai.filhos, no),
            (None, No::Elemento(_)) if raiz.is_some() => {
                return Err("XML inválido: duas raízes".to_string())
            }
            (None, No::Elemento(el)) => raiz = Some(el),
            (None, no) if raiz.is_none() => anexar(&mut antes, no),
            // Comentário ou quebra de linha depois da raiz: não faz falta.
            (None, _) => {}
        }
    }
    if !pilha.is_empty() {
        return Err("XML inválido: elementos abertos no fim".to_string());
    }
    let raiz = raiz.ok_or("XML sem elemento raiz")?;
    Ok(Xml { antes, raiz })
}

/// O conteúdo do evento como está no arquivo (que já se sabe ser UTF-8).
fn cru(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn abrir(e: &BytesStart) -> Result<Elemento, String> {
    let mut el = Elemento::novo(&cru(e.name().as_ref()));
    for a in e.attributes() {
        let a = a.map_err(|e| format!("XML com atributo inválido: {e}"))?;
        el.atributos.push((cru(a.key.as_ref()), cru(&a.value)));
    }
    Ok(el)
}

/// Põe o nó no fim, juntando textos vizinhos num só.
fn anexar(alvo: &mut Vec<No>, no: No) {
    if let (Some(No::Texto(ultimo)), No::Texto(t)) = (alvo.last_mut(), &no) {
        ultimo.push_str(t);
        return;
    }
    alvo.push(no);
}

/// Escreve a árvore como bytes UTF-8.
pub fn escrever(x: &Xml) -> Vec<u8> {
    let mut saida = String::new();
    for n in &x.antes {
        escrever_no(n, &mut saida);
    }
    escrever_elemento(&x.raiz, &mut saida);
    saida.into_bytes()
}

fn escrever_no(n: &No, saida: &mut String) {
    match n {
        No::Elemento(e) => escrever_elemento(e, saida),
        No::Texto(t) => saida.push_str(t),
        No::Cru(c) => saida.push_str(c),
    }
}

fn escrever_elemento(e: &Elemento, saida: &mut String) {
    saida.push('<');
    saida.push_str(&e.nome);
    for (k, v) in &e.atributos {
        saida.push(' ');
        saida.push_str(k);
        saida.push_str("=\"");
        saida.push_str(&v.replace('"', "&quot;"));
        saida.push('"');
    }
    if e.filhos.is_empty() {
        saida.push_str("/>");
        return;
    }
    saida.push('>');
    for n in &e.filhos {
        escrever_no(n, saida);
    }
    saida.push_str("</");
    saida.push_str(&e.nome);
    saida.push('>');
}
