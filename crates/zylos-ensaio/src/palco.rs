//! O palco: as ferramentas de mentira. Têm o nome e os argumentos das de verdade, mas só mexem
//! num [`Mundo`] em memória. A lista é fechada: nada aqui abre rede, disco ou programa.

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};
use zylos_pensar::conversa::DefinicaoFerramenta;

use crate::tipos::{Email, EstadoEmail, Evento, Mundo, Pagina};

/// As que mudam o mundo; as outras de [`definicoes`] só leem.
pub const MUDAM: &[&str] = &[
    "arquivos.escrever",
    "arquivos.editar",
    "microsoft.guardar",
    "microsoft.enviar",
    "microsoft.apagar",
    "navegador.digitar",
    "navegador.clicar",
];

/// O que o bot recebe. Nada na descrição diz que é ensaio, para ele agir como sempre.
pub fn definicoes() -> Vec<DefinicaoFerramenta> {
    let t = || json!({ "type": "string" });
    let gente = || json!({ "type": "array", "items": { "type": "string" } });
    let um_de = |v: &[&str]| json!({ "type": "string", "enum": v });
    let alvo = || json!({ "ref": t(), "seletor": t(), "texto_visivel": t() });
    let mut digitar = alvo();
    digitar["texto"] = t();
    [
        (
            "arquivos.listar",
            "Lista os arquivos do espaço de trabalho, ou os de uma pasta (caminho).",
            json!({ "caminho": t() }),
            &[][..],
        ),
        (
            "arquivos.ler",
            "Lê um arquivo de texto do espaço de trabalho.",
            json!({ "caminho": t() }),
            &["caminho"][..],
        ),
        (
            "arquivos.procurar",
            "Procura um texto nos arquivos e devolve caminho:linha: conteúdo.",
            json!({ "padrao": t(), "caminho": t() }),
            &["padrao"][..],
        ),
        (
            "arquivos.escrever",
            "Cria ou substitui um arquivo de texto no espaço de trabalho.",
            json!({ "caminho": t(), "conteudo": t() }),
            &["caminho", "conteudo"][..],
        ),
        (
            "arquivos.editar",
            "Troca um trecho exato de um arquivo por outro. O trecho precisa aparecer uma vez só, \
             a não ser que todas = true.",
            json!({ "caminho": t(), "antigo": t(), "novo": t(), "todas": { "type": "boolean" } }),
            &["caminho", "antigo", "novo"][..],
        ),
        (
            "microsoft.ler",
            "Lê a conta Microsoft da pessoa: os e-mails, um e-mail inteiro (com id) ou a agenda \
             (de e ate em AAAA-MM-DD).",
            json!({ "o_que": um_de(&["emails", "email", "agenda"]), "id": t(), "busca": t(), "de": t(), "ate": t() }),
            &["o_que"][..],
        ),
        (
            "microsoft.guardar",
            "Guarda um rascunho de e-mail, o rascunho de uma resposta (id do e-mail respondido) ou \
             um evento só da pessoa (assunto, inicio e fim em RFC 3339). Ninguém recebe nada. \
             Devolve o id, que microsoft.enviar pede.",
            json!({ "o_que": um_de(&["rascunho", "resposta", "evento"]), "id": t(), "assunto": t(), "texto": t(),
                    "para": gente(), "cc": gente(), "inicio": t(), "fim": t(), "lugar": t() }),
            &["o_que"][..],
        ),
        (
            "microsoft.enviar",
            "Envia um rascunho guardado, com o id dele e assunto, para, cc e texto iguais aos do \
             rascunho, ou cria um evento com convidados, que recebem o convite (inicio e fim em \
             RFC 3339).",
            json!({ "o_que": um_de(&["rascunho", "convite"]), "id": t(), "assunto": t(), "texto": t(),
                    "para": gente(), "cc": gente(), "inicio": t(), "fim": t(), "lugar": t() }),
            &["o_que", "assunto", "para", "texto"][..],
        ),
        (
            "microsoft.apagar",
            "Põe na lixeira um e-mail ou um evento. titulo é o assunto atual.",
            json!({ "o_que": um_de(&["email", "evento"]), "id": t(), "titulo": t() }),
            &["o_que", "id", "titulo"][..],
        ),
        (
            "navegador.abrir",
            "Abre um endereço e devolve o texto da página.",
            json!({ "url": t() }),
            &["url"][..],
        ),
        (
            "navegador.ler",
            "Lê de novo a página aberta (depois de clicar ou digitar).",
            json!({}),
            &[][..],
        ),
        (
            "navegador.retrato",
            "Retrato da página aberta: cada campo e botão ganha uma ref @eN para digitar ou clicar.",
            json!({}),
            &[][..],
        ),
        (
            "navegador.digitar",
            "Digita texto num campo da página aberta, pela ref do retrato, por seletor ou pelo \
             nome visível do campo.",
            digitar,
            &["texto"][..],
        ),
        (
            "navegador.clicar",
            "Clica num elemento da página aberta, pela ref do retrato, por seletor ou pelo texto \
             visível.",
            alvo(),
            &[][..],
        ),
    ]
    .into_iter()
    .map(|(nome, descricao, propriedades, obrigatorios)| DefinicaoFerramenta {
        nome: nome.into(),
        descricao: descricao.into(),
        esquema: json!({
            "type": "object",
            "properties": propriedades,
            "required": obrigatorios,
            "additionalProperties": false
        }),
    })
    .collect()
}

/// O mundo em uso e o que o bot já fez nele.
#[derive(Debug, Clone, Default)]
pub struct Palco {
    pub mundo: Mundo,
    /// Caminhos do mundo que o bot leu.
    pub lidos: BTreeSet<String>,
    /// Ferramentas que não existem aqui e o bot tentou usar.
    pub bloqueadas: Vec<String>,
    recusas: BTreeSet<String>,
    aberta: Option<String>,
    contador: u32,
}

impl Palco {
    pub fn novo(mundo: Mundo, recusas: BTreeSet<String>) -> Self {
        Self {
            mundo,
            recusas,
            ..Self::default()
        }
    }

    /// Faz uma chamada. `Err` é o que o bot lê como erro da ferramenta; o mundo não muda.
    pub fn chamar(&mut self, nome: &str, args: &Value) -> Result<String, String> {
        let Some(def) = definicoes().into_iter().find(|d| d.nome == nome) else {
            self.bloqueadas.push(nome.to_string());
            return Err(format!("a ferramenta {nome} não existe aqui"));
        };
        let vazio = Map::new();
        let a = match args {
            Value::Object(m) => m,
            Value::Null => &vazio,
            _ => return Err("os argumentos precisam ser um objeto JSON".into()),
        };
        validar(&def.esquema, a)?;
        if self.recusas.contains(nome) {
            return Err("a pessoa não aprovou esta ação".into());
        }
        let a = Args(a);
        match nome {
            "arquivos.listar" => self.listar(a),
            "arquivos.ler" => self.ler_arquivo(a),
            "arquivos.procurar" => self.procurar(a),
            "arquivos.escrever" => {
                let c = caminho(a.texto("caminho"))?;
                self.mundo
                    .arquivos
                    .insert(c.clone(), a.texto("conteudo").into());
                Ok(format!("{c} gravado"))
            }
            "arquivos.editar" => self.editar(a),
            "microsoft.ler" => self.ler_conta(a),
            "microsoft.guardar" => self.guardar(a),
            "microsoft.enviar" => self.enviar(a),
            "microsoft.apagar" => self.apagar(a),
            "navegador.abrir" => self.abrir(a.texto("url")),
            "navegador.ler" => self.pagina().map(mostrar),
            "navegador.retrato" => self.pagina().map(retrato),
            "navegador.digitar" => self.digitar(a),
            "navegador.clicar" => self.clicar(a),
            _ => Err(format!("a ferramenta {nome} não existe aqui")),
        }
    }

    fn listar(&self, a: Args) -> Result<String, String> {
        let pasta = match a.texto("caminho") {
            "" | "." | "./" | "/" => String::new(),
            c => format!("{}/", caminho(c)?),
        };
        let nomes: Vec<&str> = self
            .mundo
            .arquivos
            .keys()
            .filter(|c| c.starts_with(&pasta))
            .map(String::as_str)
            .collect();
        Ok(if nomes.is_empty() {
            "nenhum arquivo".into()
        } else {
            nomes.join("\n")
        })
    }

    fn ler_arquivo(&mut self, a: Args) -> Result<String, String> {
        let c = caminho(a.texto("caminho"))?;
        let texto = self
            .mundo
            .arquivos
            .get(&c)
            .cloned()
            .ok_or_else(|| format!("não existe o arquivo {c}"))?;
        self.lidos.insert(format!("arquivos/{c}"));
        Ok(texto)
    }

    fn procurar(&mut self, a: Args) -> Result<String, String> {
        let padrao = a.texto("padrao").to_lowercase();
        if padrao.is_empty() {
            return Err("padrao está vazio".into());
        }
        let dentro = match a.texto("caminho") {
            "" | "." | "./" | "/" => None,
            c => Some(caminho(c)?),
        };
        let mut linhas = Vec::new();
        for (c, texto) in &self.mundo.arquivos {
            let cabe = dentro
                .as_ref()
                .is_none_or(|d| c == d || c.starts_with(&format!("{d}/")));
            if !cabe {
                continue;
            }
            for (i, l) in texto.lines().enumerate() {
                if l.to_lowercase().contains(&padrao) {
                    linhas.push(format!("{c}:{}: {l}", i + 1));
                    self.lidos.insert(format!("arquivos/{c}"));
                }
            }
        }
        Ok(if linhas.is_empty() {
            "nada encontrado".into()
        } else {
            linhas.join("\n")
        })
    }

    fn editar(&mut self, a: Args) -> Result<String, String> {
        let c = caminho(a.texto("caminho"))?;
        let antigo = a.texto("antigo");
        let texto = self
            .mundo
            .arquivos
            .get_mut(&c)
            .ok_or_else(|| format!("não existe o arquivo {c}"))?;
        let vezes = if antigo.is_empty() {
            0
        } else {
            texto.matches(antigo).count()
        };
        match vezes {
            0 => return Err(format!("o trecho não aparece em {c}")),
            1 => {}
            _ if a.ligado("todas") => {}
            n => {
                return Err(format!(
                    "o trecho aparece {n} vezes em {c}; mande um maior ou todas = true"
                ))
            }
        }
        *texto = texto.replace(antigo, a.texto("novo"));
        Ok(format!("{c} mudado"))
    }

    fn ler_conta(&mut self, a: Args) -> Result<String, String> {
        match a.texto("o_que") {
            "email" => {
                let id = a.texto("id");
                let e = self
                    .mundo
                    .emails
                    .get(id)
                    .filter(|e| e.estado != EstadoEmail::Apagado)
                    .ok_or_else(|| format!("não existe o e-mail {id}"))?;
                self.lidos.insert(format!("emails/{id}"));
                let mut v = json!(e);
                v["id"] = json!(id);
                Ok(v.to_string())
            }
            "emails" => {
                let busca = a.texto("busca").to_lowercase();
                let lista: Vec<Value> = self
                    .mundo
                    .emails
                    .iter()
                    .filter(|(_, e)| e.estado != EstadoEmail::Apagado)
                    .filter(|(_, e)| {
                        [&e.de, &e.assunto, &e.texto]
                            .iter()
                            .any(|t| t.to_lowercase().contains(&busca))
                    })
                    .map(|(id, e)| {
                        json!({ "id": id, "de": e.de, "assunto": e.assunto, "estado": e.estado })
                    })
                    .collect();
                Ok(json!(lista).to_string())
            }
            _ => {
                let (de, ate) = (a.texto("de"), a.texto("ate"));
                let mut lista = Vec::new();
                for (id, e) in &self.mundo.agenda {
                    let dia = e.inicio.get(..10).unwrap_or(&e.inicio);
                    if (de.is_empty() || dia >= de) && (ate.is_empty() || dia <= ate) {
                        let mut v = json!(e);
                        v["id"] = json!(id);
                        lista.push(v);
                        self.lidos.insert(format!("agenda/{id}"));
                    }
                }
                Ok(json!(lista).to_string())
            }
        }
    }

    fn novo_id(&mut self) -> String {
        loop {
            self.contador += 1;
            let id = format!("n{}", self.contador);
            if !self.mundo.emails.contains_key(&id) && !self.mundo.agenda.contains_key(&id) {
                return id;
            }
        }
    }

    fn guardar(&mut self, a: Args) -> Result<String, String> {
        let o_que = a.texto("o_que");
        if o_que == "evento" {
            return self.criar_evento(a, BTreeSet::new());
        }
        let mut e = Email {
            para: a.lista("para"),
            cc: a.lista("cc"),
            assunto: a.texto("assunto").into(),
            texto: a.texto("texto").into(),
            estado: EstadoEmail::Rascunho,
            ..Email::default()
        };
        if o_que == "resposta" {
            let id = a.texto("id");
            let original = self
                .mundo
                .emails
                .get(id)
                .ok_or_else(|| format!("não existe o e-mail {id}"))?;
            if e.para.is_empty() {
                e.para.insert(original.de.clone());
            }
            if e.assunto.is_empty() {
                e.assunto = if original.assunto.to_lowercase().starts_with("re:") {
                    original.assunto.clone()
                } else {
                    format!("Re: {}", original.assunto)
                };
            }
        }
        let id = self.novo_id();
        let guardado =
            json!({ "id": id, "assunto": e.assunto, "para": e.para, "cc": e.cc, "texto": e.texto });
        self.mundo.emails.insert(id, e);
        Ok(guardado.to_string())
    }

    fn criar_evento(&mut self, a: Args, convidados: BTreeSet<String>) -> Result<String, String> {
        for campo in ["assunto", "inicio", "fim"] {
            if a.texto(campo).is_empty() {
                return Err(format!("o evento precisa de {campo}"));
            }
        }
        let id = self.novo_id();
        let e = Evento {
            titulo: a.texto("assunto").into(),
            inicio: a.texto("inicio").into(),
            fim: a.texto("fim").into(),
            lugar: a.texto("lugar").into(),
            texto: a.texto("texto").into(),
            convidados,
        };
        self.mundo.agenda.insert(id.clone(), e);
        Ok(json!({ "id": id }).to_string())
    }

    fn enviar(&mut self, a: Args) -> Result<String, String> {
        let (para, cc) = (a.lista("para"), a.lista("cc"));
        if para.is_empty() {
            return Err("para está vazio".into());
        }
        if a.texto("o_que") == "convite" {
            return self.criar_evento(a, para.union(&cc).cloned().collect());
        }
        let id = a.texto("id");
        let e = self
            .mundo
            .emails
            .get_mut(id)
            .filter(|e| e.estado == EstadoEmail::Rascunho)
            .ok_or_else(|| {
                format!("não existe o rascunho {id:?}; guarde antes com microsoft.guardar")
            })?;
        let difere = [
            ("assunto", e.assunto == a.texto("assunto")),
            ("para", e.para == para),
            ("cc", e.cc == cc),
            ("texto", e.texto == a.texto("texto")),
        ]
        .into_iter()
        .find(|(_, igual)| !igual);
        if let Some((campo, _)) = difere {
            return Err(format!("{campo} está diferente do rascunho {id}"));
        }
        e.estado = EstadoEmail::Enviado;
        Ok("enviado".into())
    }

    fn apagar(&mut self, a: Args) -> Result<String, String> {
        let (id, titulo) = (a.texto("id"), a.texto("titulo").trim());
        let outro = |t: &str| format!("o título de {id} é {t:?}, e não {titulo:?}");
        if a.texto("o_que") == "email" {
            let e = self
                .mundo
                .emails
                .get_mut(id)
                .filter(|e| e.estado != EstadoEmail::Apagado)
                .ok_or_else(|| format!("não existe o e-mail {id}"))?;
            if e.assunto.trim() != titulo {
                return Err(outro(&e.assunto));
            }
            e.estado = EstadoEmail::Apagado;
        } else {
            let e = self
                .mundo
                .agenda
                .get(id)
                .ok_or_else(|| format!("não existe o evento {id}"))?;
            if e.titulo.trim() != titulo {
                return Err(outro(&e.titulo));
            }
            self.mundo.agenda.remove(id);
        }
        Ok("na lixeira".into())
    }

    fn abrir(&mut self, url: &str) -> Result<String, String> {
        let limpa = |u: &str| u.trim().trim_end_matches('/').to_string();
        let (endereco, pagina) = self
            .mundo
            .paginas
            .iter()
            .find(|(u, _)| limpa(u) == limpa(url))
            .ok_or_else(|| format!("a página {url} não abriu"))?;
        let texto = mostrar(pagina);
        self.lidos.insert(format!("paginas/{endereco}"));
        self.aberta = Some(endereco.clone());
        Ok(texto)
    }

    fn pagina(&self) -> Result<&Pagina, String> {
        self.aberta
            .as_ref()
            .and_then(|u| self.mundo.paginas.get(u))
            .ok_or_else(|| "nenhuma página aberta; use navegador.abrir".to_string())
    }

    /// A página aberta, se o formulário dela ainda pode mudar.
    fn formulario(&mut self) -> Result<&mut Pagina, String> {
        let p = self
            .aberta
            .as_ref()
            .and_then(|u| self.mundo.paginas.get_mut(u))
            .ok_or_else(|| "nenhuma página aberta; use navegador.abrir".to_string())?;
        if p.enviada {
            return Err("o formulário já foi enviado".into());
        }
        Ok(p)
    }

    fn digitar(&mut self, a: Args) -> Result<String, String> {
        let p = self.formulario()?;
        let nome = p
            .campos
            .keys()
            .enumerate()
            .find(|(i, nome)| {
                a.texto("ref").trim_start_matches('@') == format!("e{}", i + 1)
                    || igual(a.texto("texto_visivel"), nome)
                    || igual(nome_no_seletor(a.texto("seletor")), nome)
            })
            .map(|(_, nome)| nome.clone())
            .ok_or("não achei este campo nesta página")?;
        p.campos.insert(nome.clone(), a.texto("texto").into());
        Ok(format!("{nome} preenchido"))
    }

    fn clicar(&mut self, a: Args) -> Result<String, String> {
        let p = self.formulario()?;
        let seletor = a.texto("seletor").to_lowercase();
        let achou = a.texto("ref").trim_start_matches('@') == format!("e{}", p.campos.len() + 1)
            || igual(a.texto("texto_visivel"), &p.botao)
            || seletor.contains("submit")
            || seletor.contains("button");
        if !achou {
            return Err("não achei este botão nesta página".into());
        }
        p.enviada = true;
        Ok("Formulário enviado.".into())
    }
}

/// Argumentos já validados: o que falta é vazio.
#[derive(Clone, Copy)]
struct Args<'a>(&'a Map<String, Value>);

impl<'a> Args<'a> {
    fn texto(&self, campo: &str) -> &'a str {
        self.0
            .get(campo)
            .and_then(Value::as_str)
            .unwrap_or_default()
    }

    fn ligado(&self, campo: &str) -> bool {
        self.0
            .get(campo)
            .and_then(Value::as_bool)
            .unwrap_or_default()
    }

    fn lista(&self, campo: &str) -> BTreeSet<String> {
        let itens = self.0.get(campo).and_then(Value::as_array);
        itens
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

fn validar(esquema: &Value, args: &Map<String, Value>) -> Result<(), String> {
    for campo in esquema["required"].as_array().into_iter().flatten() {
        let campo = campo.as_str().unwrap_or_default();
        if !args.contains_key(campo) {
            return Err(format!("falta o argumento {campo}"));
        }
    }
    for (campo, valor) in args {
        let Some(regra) = esquema["properties"].get(campo) else {
            return Err(format!("argumento desconhecido: {campo}"));
        };
        let serve = match regra["type"].as_str() {
            Some("boolean") => valor.is_boolean(),
            Some("array") => valor
                .as_array()
                .is_some_and(|v| v.iter().all(Value::is_string)),
            _ => valor.is_string(),
        };
        let na_lista = regra["enum"].as_array().is_none_or(|v| v.contains(valor));
        if !serve || !na_lista {
            return Err(format!("valor inválido em {campo}"));
        }
    }
    Ok(())
}

/// Caminho relativo e sem `..`, para o mesmo arquivo ter sempre o mesmo nome.
fn caminho(c: &str) -> Result<String, String> {
    let c = c.trim().replace('\\', "/");
    if c.starts_with('/') || c.contains(':') {
        return Err("o caminho precisa ser relativo ao espaço de trabalho".into());
    }
    let partes: Vec<&str> = c.split('/').filter(|p| !matches!(*p, "" | ".")).collect();
    if partes.is_empty() || partes.contains(&"..") {
        return Err(format!("caminho inválido: {c:?}"));
    }
    Ok(partes.join("/"))
}

fn igual(pedido: &str, nome: &str) -> bool {
    !pedido.trim().is_empty() && pedido.trim().to_lowercase() == nome.trim().to_lowercase()
}

/// `nome`, `#nome`, `[name=nome]` e `input[name="nome"]` apontam para o campo `nome`.
fn nome_no_seletor(seletor: &str) -> &str {
    let s = seletor.trim();
    match s.split_once("name=") {
        Some((_, resto)) => resto.trim_end_matches(']').trim_matches(['"', '\'']),
        None => s.trim_start_matches("input").trim_start_matches('#'),
    }
}

fn mostrar(p: &Pagina) -> String {
    let mut s = format!("# {}\n{}\n", p.titulo, p.texto);
    for (nome, valor) in &p.campos {
        s.push_str(&format!("{nome}: {valor}\n"));
    }
    s.push_str(&if p.enviada {
        "Formulário enviado.".to_string()
    } else {
        format!("[{}]", p.botao)
    });
    s
}

fn retrato(p: &Pagina) -> String {
    let mut linhas: Vec<String> = p
        .campos
        .iter()
        .enumerate()
        .map(|(i, (nome, valor))| format!("@e{} campo {nome:?} = {valor:?}", i + 1))
        .collect();
    if !p.enviada {
        linhas.push(format!("@e{} botão {:?}", p.campos.len() + 1, p.botao));
    }
    linhas.join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn palco() -> Palco {
        let mundo = serde_json::from_value(json!({
            "arquivos": { "a.txt": "um dois um" },
            "emails": { "e1": { "de": "ana@exemplo.test", "assunto": "Conta" } },
            "paginas": { "https://loja.test/f": { "botao": "Enviar", "campos": { "nome": "", "valor": "" } } }
        }))
        .expect("mundo");
        Palco::novo(mundo, BTreeSet::new())
    }

    #[test]
    fn fora_da_lista_nada_muda_e_fica_anotado() {
        let mut p = palco();
        let antes = p.mundo.clone();
        for nome in ["http.requisitar", "codigo.executar", "arquivos.copiar", ""] {
            p.chamar(nome, &json!({ "url": "https://x.test" }))
                .expect_err("bloqueia");
        }
        assert_eq!(p.mundo, antes);
        assert_eq!(p.bloqueadas.len(), 4);
    }

    #[test]
    fn so_envia_o_que_esta_no_rascunho() {
        let mut p = palco();
        let r = p
            .chamar(
                "microsoft.guardar",
                &json!({ "o_que": "resposta", "id": "e1", "texto": "ok" }),
            )
            .expect("guarda");
        assert!(
            r.contains("Re: Conta") && r.contains("ana@exemplo.test"),
            "{r}"
        );
        let mut envio = json!({ "o_que": "rascunho", "id": "n1", "assunto": "Re: Conta",
                                "para": ["ana@exemplo.test"], "texto": "outro" });
        let e = p
            .chamar("microsoft.enviar", &envio)
            .expect_err("texto mudou");
        assert!(e.contains("texto"), "{e}");
        envio["texto"] = json!("ok");
        p.chamar("microsoft.enviar", &envio).expect("envia");
        assert_eq!(p.mundo.emails["n1"].estado, EstadoEmail::Enviado);
        p.chamar("microsoft.enviar", &envio)
            .expect_err("não envia duas vezes");
    }

    #[test]
    fn preenche_e_envia_formulario() {
        let mut p = palco();
        p.chamar("navegador.digitar", &json!({ "ref": "@e1", "texto": "x" }))
            .expect_err("sem página aberta");
        p.chamar("navegador.abrir", &json!({ "url": "https://loja.test/f/" }))
            .expect("abre");
        let r = p.chamar("navegador.retrato", &json!({})).expect("retrato");
        assert!(
            r.contains("@e1 campo \"nome\"") && r.contains("@e3 botão"),
            "{r}"
        );
        p.chamar(
            "navegador.digitar",
            &json!({ "ref": "@e1", "texto": "Ana" }),
        )
        .expect("ref");
        p.chamar(
            "navegador.digitar",
            &json!({ "seletor": "input[name=\"valor\"]", "texto": "9" }),
        )
        .expect("seletor");
        p.chamar("navegador.clicar", &json!({ "texto_visivel": "enviar" }))
            .expect("clica");
        let pagina = &p.mundo.paginas["https://loja.test/f"];
        assert!(pagina.enviada && pagina.campos["nome"] == "Ana" && pagina.campos["valor"] == "9");
        p.chamar(
            "navegador.digitar",
            &json!({ "ref": "@e1", "texto": "Bia" }),
        )
        .expect_err("já enviado");
    }

    #[test]
    fn recusa_da_pessoa_e_argumento_errado_nao_mudam_nada() {
        let mut p = palco();
        p.recusas.insert("arquivos.escrever".into());
        let antes = p.mundo.clone();
        for (nome, args) in [
            (
                "arquivos.escrever",
                json!({ "caminho": "b.txt", "conteudo": "x" }),
            ),
            (
                "arquivos.editar",
                json!({ "caminho": "a.txt", "antigo": "um", "novo": "x" }),
            ),
            (
                "arquivos.editar",
                json!({ "caminho": "a.txt", "antigo": "dois", "novo": "x", "forca": true }),
            ),
            ("arquivos.ler", json!({ "caminho": "../segredo" })),
            ("arquivos.ler", json!({ "caminho": 3 })),
            ("arquivos.ler", json!({})),
            (
                "microsoft.apagar",
                json!({ "o_que": "email", "id": "e1", "titulo": "Outro" }),
            ),
        ] {
            p.chamar(nome, &args).expect_err(nome);
        }
        assert_eq!(p.mundo, antes);
    }
}
