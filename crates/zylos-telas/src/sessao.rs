//! A tela viva: guarda o que a pessoa mexeu e o que as ferramentas devolveram (seções 5 e 6).
//!
//! Não chama nada sozinha: devolve [`Efeito`]s, e o dono da tela faz as chamadas (com as
//! permissões e a aprovação dele) e traz a resposta por [`Sessao::chegou`].

use crate::avaliar::{
    alcance_da_consulta, chamada, estado_inicial, situacao, Contexto, Estado, Tela,
};
use crate::biblioteca::Biblioteca;
use crate::sintaxe::ler;
use crate::tipos::{Acao, Expr, Programa, Valor};
use crate::valor::{para_numero, para_texto};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// O que a tela pede ao dono dela.
#[derive(Debug, Clone, PartialEq)]
pub enum Efeito {
    /// Chamar uma ferramenta; a resposta volta por [`Sessao::chegou`] com o mesmo `pedido`.
    Chamar {
        pedido: u64,
        linha: String,
        ferramenta: String,
        args: Value,
        /// Veio de um botão com `Mutation`: pode alterar algo.
        muda: bool,
    },
    /// Mensagem para o agente, endereço para abrir ou ação da casa (seção 6.3).
    Evento(Value),
}

#[derive(Debug, Default)]
struct Consulta {
    chamada: Option<(String, Value)>,
    pedido: Option<u64>,
    respondeu: bool,
}

/// O resto das ações de um clique que espera uma mudança terminar.
#[derive(Debug)]
struct Pedido {
    linha: String,
    muda: bool,
    formulario: Option<String>,
    resto: VecDeque<Acao>,
}

/// Uma tela aberta.
#[derive(Debug, Default)]
pub struct Sessao {
    biblioteca: Biblioteca,
    programa: Programa,
    terminou: bool,
    estado: Estado,
    iniciais: Estado,
    /// Variáveis que a pessoa ou uma ação já mudou: ler o texto de novo não as toca.
    mexidas: BTreeSet<String>,
    /// Campos fora de variável: formulário (nenhum = a página), campo, valor e tipo da peça.
    campos: BTreeMap<Option<String>, BTreeMap<String, (Valor, String)>>,
    resultados: BTreeMap<String, Valor>,
    consultas: BTreeMap<String, Consulta>,
    pedidos: BTreeMap<u64, Pedido>,
    ultimo: u64,
    /// O último erro de cada consulta ou mudança; sai quando ela dá certo.
    falhas: BTreeMap<String, String>,
}

impl Sessao {
    pub fn nova(biblioteca: Biblioteca) -> Self {
        Self {
            biblioteca,
            ..Self::default()
        }
    }

    /// O texto inteiro recebido até agora. As consultas só começam quando ele termina.
    pub fn texto(&mut self, texto: &str, terminou: bool) -> Vec<Efeito> {
        self.programa = ler(texto, terminou);
        self.terminou = terminou;
        self.iniciais = estado_inicial(&self.programa);
        for (n, v) in &self.iniciais {
            if !self.mexidas.contains(n) {
                self.estado.insert(n.clone(), v.clone());
            }
        }
        self.consultar()
    }

    pub fn tela(&self) -> Tela {
        self.contexto().montar(self.terminou)
    }

    /// O valor de uma expressão agora, como o argumento de uma ação.
    pub fn calcular(&self, e: &Expr) -> Valor {
        self.contexto().calcular(e)
    }

    pub fn estado(&self) -> &Estado {
        &self.estado
    }

    pub fn falhas(&self) -> &BTreeMap<String, String> {
        &self.falhas
    }

    /// Se há resposta a caminho para a linha (a consulta gira, o botão espera).
    pub fn esperando(&self, linha: &str) -> bool {
        self.pedidos.values().any(|p| p.linha == linha)
    }

    /// A pessoa escreveu num campo. Ligado a uma variável, o valor vai para ela; senão, para o
    /// formulário em volta, ou para a página. Quem digita chama [`Sessao::consultar`] depois de uma
    /// pausa, para não pedir uma consulta por letra.
    pub fn escrever(
        &mut self,
        formulario: Option<&str>,
        campo: &str,
        ligacao: Option<&str>,
        valor: Valor,
        tipo: &str,
    ) {
        match ligacao {
            Some(n) => self.mudar(n, valor),
            None => {
                let campos = self
                    .campos
                    .entry(formulario.map(str::to_string))
                    .or_default();
                campos.insert(campo.to_string(), (valor, tipo.to_string()));
            }
        }
    }

    pub fn valor_do_campo(
        &self,
        formulario: Option<&str>,
        campo: &str,
        ligacao: Option<&str>,
    ) -> Valor {
        let valor = match ligacao {
            Some(n) => self.estado.get(n),
            None => {
                let campos = self.campos.get(&formulario.map(str::to_string));
                campos.and_then(|c| c.get(campo)).map(|(v, _)| v)
            }
        };
        valor.cloned().unwrap_or(Valor::Nulo)
    }

    /// O clique: roda as ações em ordem. Uma mudança segura as seguintes até a resposta, e se ela
    /// falhar as outras não rodam.
    pub fn acionar(&mut self, formulario: Option<&str>, acoes: &[Acao]) -> Vec<Efeito> {
        self.rodar(
            formulario.map(str::to_string),
            acoes.iter().cloned().collect(),
        )
    }

    /// Chegou a resposta de uma ferramenta. A de um pedido que já foi trocado não vale.
    pub fn chegou(&mut self, pedido: u64, resposta: Result<Value, String>) -> Vec<Efeito> {
        let Some(p) = self.pedidos.remove(&pedido) else {
            return Vec::new();
        };
        match &resposta {
            Ok(_) => self.falhas.remove(&p.linha),
            Err(e) => self.falhas.insert(p.linha.clone(), e.clone()),
        };
        let mut efeitos = Vec::new();
        if p.muda {
            let deu_certo = resposta.is_ok();
            let novo = match resposta {
                Ok(v) => situacao("success", Valor::de_json(&v), Valor::Nulo),
                Err(e) => situacao("error", Valor::Nulo, Valor::Texto(e)),
            };
            self.resultados.insert(p.linha, novo);
            if deu_certo {
                efeitos = self.rodar(p.formulario, p.resto);
            }
        } else if let Some(c) = self.consultas.get_mut(&p.linha) {
            c.pedido = None;
            // Falhou: fica o que a tela já mostrava, e quem depende dela continua à espera.
            c.respondeu = resposta.is_ok();
            if let Ok(v) = resposta {
                self.resultados.insert(p.linha, Valor::de_json(&v));
            }
        }
        efeitos.extend(self.consultar());
        efeitos
    }

    /// Repete a consulta: botão de atualizar, ou o intervalo dela.
    pub fn atualizar(&mut self, linha: &str) -> Vec<Efeito> {
        if let Some(c) = self.consultas.get_mut(linha) {
            c.chamada = None;
        }
        self.consultar()
    }

    /// Consultas que se repetem sozinhas, com o intervalo em segundos (no mínimo 5).
    pub fn intervalos(&self) -> Vec<(String, u64)> {
        let linhas = self.programa.linhas.iter().filter(|_| self.terminou);
        let intervalos = linhas.filter_map(|l| {
            let segundos = chamada(&l.expr, "Query")?.get(3)?;
            let segundos = para_numero(&self.contexto().calcular(segundos));
            (segundos > 0.0).then(|| (l.nome.clone(), segundos.max(5.0) as u64))
        });
        intervalos.collect()
    }

    fn contexto(&self) -> Contexto<'_> {
        Contexto {
            programa: &self.programa,
            biblioteca: &self.biblioteca,
            estado: &self.estado,
            resultados: &self.resultados,
        }
    }

    fn mudar(&mut self, nome: &str, valor: Valor) {
        self.mexidas.insert(nome.to_string());
        self.estado.insert(nome.to_string(), valor);
    }

    fn pedir(&mut self, ferramenta: String, args: Value, p: Pedido) -> Efeito {
        self.ultimo += 1;
        let efeito = Efeito::Chamar {
            pedido: self.ultimo,
            linha: p.linha.clone(),
            ferramenta,
            args,
            muda: p.muda,
        };
        self.pedidos.insert(self.ultimo, p);
        efeito
    }

    fn ferramenta_e_args(&self, args: &[Expr]) -> (String, Value) {
        let valor = |i: usize| {
            args.get(i)
                .map_or(Valor::Nulo, |e| self.contexto().calcular(e))
        };
        let args = match valor(1).para_json() {
            Value::Null => json!({}),
            v => v,
        };
        (para_texto(&valor(0)), args)
    }

    /// Chama as consultas novas e as que mudaram de argumentos.
    pub fn consultar(&mut self) -> Vec<Efeito> {
        if !self.terminou {
            return Vec::new();
        }
        let consultas = |p: &Programa| -> Vec<(String, Vec<Expr>)> {
            let args = |l: &crate::tipos::Linha| {
                Some((l.nome.clone(), chamada(&l.expr, "Query")?.to_vec()))
            };
            p.linhas.iter().filter_map(args).collect()
        };
        let todas = consultas(&self.programa);
        let mut efeitos = Vec::new();
        for (linha, args) in &todas {
            let usa = alcance_da_consulta(&self.programa, args);
            // Quem fecha um círculo nunca responde, e por isso nunca sai daqui.
            let espera = todas.iter().any(|(n, _)| {
                usa.contains(n) && !self.consultas.get(n).is_some_and(|c| c.respondeu)
            });
            if espera {
                continue;
            }
            let nova = self.ferramenta_e_args(args);
            let c = self.consultas.entry(linha.clone()).or_default();
            if c.chamada.as_ref() == Some(&nova) {
                continue;
            }
            c.chamada = Some(nova.clone());
            if let Some(velho) = c.pedido.take() {
                self.pedidos.remove(&velho);
            }
            let pedido = Pedido {
                linha: linha.clone(),
                muda: false,
                formulario: None,
                resto: VecDeque::new(),
            };
            efeitos.push(self.pedir(nova.0, nova.1, pedido));
            if let Some(c) = self.consultas.get_mut(linha) {
                c.pedido = Some(self.ultimo);
            }
        }
        efeitos
    }

    fn rodar(&mut self, formulario: Option<String>, mut acoes: VecDeque<Acao>) -> Vec<Efeito> {
        let mut efeitos = Vec::new();
        while let Some(acao) = acoes.pop_front() {
            let valor = |i: usize| {
                acao.args
                    .get(i)
                    .map_or(Valor::Nulo, |e| self.contexto().calcular(e))
            };
            match (acao.nome.as_str(), acao.args.first()) {
                ("Set", Some(Expr::Estado(n))) => {
                    let v = valor(1);
                    self.mudar(n, v);
                }
                ("Reset", _) => {
                    for a in &acao.args {
                        if let Expr::Estado(n) = a {
                            let v = self.iniciais.get(n).cloned().unwrap_or(Valor::Nulo);
                            self.estado.insert(n.clone(), v);
                            self.mexidas.remove(n);
                        }
                    }
                }
                ("Run", Some(Expr::Ref(linha))) => {
                    let linha = linha.clone();
                    let mudanca = self
                        .programa
                        .linha(&linha)
                        .and_then(|e| chamada(e, "Mutation"));
                    let Some(args) = mudanca else {
                        efeitos.extend(self.atualizar(&linha));
                        continue;
                    };
                    // Segundo clique com a mudança a caminho: não vale, nem o que viria depois.
                    if self.esperando(&linha) {
                        break;
                    }
                    let (ferramenta, args) = self.ferramenta_e_args(args);
                    let nova = situacao("loading", Valor::Nulo, Valor::Nulo);
                    self.resultados.insert(linha.clone(), nova);
                    let pedido = Pedido {
                        linha,
                        muda: true,
                        formulario,
                        resto: acoes,
                    };
                    efeitos.push(self.pedir(ferramenta, args, pedido));
                    break;
                }
                ("ToAssistant", _) => {
                    let mut params = Map::new();
                    if acao.args.len() > 1 {
                        params.insert("context".into(), valor(1).para_json());
                    }
                    let e = self.evento(
                        "continue_conversation",
                        &para_texto(&valor(0)),
                        params,
                        &formulario,
                    );
                    efeitos.push(e);
                }
                ("OpenUrl", _) => {
                    let url = json!(para_texto(&valor(0)));
                    let params = Map::from_iter([("url".to_string(), url)]);
                    efeitos.push(self.evento("open_url", "", params, &formulario));
                }
                ("Set" | "Run", _) => {}
                (nome, _) => {
                    if let Some(campos) = self.contexto().campos_da_acao(&acao) {
                        let params = campos
                            .into_iter()
                            .filter(|(_, v)| *v != Valor::Nulo)
                            .map(|(n, v)| (n, v.para_json()))
                            .collect();
                        efeitos.push(self.evento(nome, "", params, &formulario));
                    }
                }
            }
        }
        efeitos.extend(self.consultar());
        efeitos
    }

    /// O evento leva o formulário como está agora: um `@Set` antes dele, no mesmo clique, já vale.
    fn evento(
        &self,
        tipo: &str,
        mensagem: &str,
        params: Map<String, Value>,
        formulario: &Option<String>,
    ) -> Efeito {
        let campos = self.campos.get(formulario).into_iter().flatten();
        let campos = campos.map(|(n, (v, tipo))| {
            (
                n.clone(),
                json!({ "value": v.para_json(), "componentType": tipo }),
            )
        });
        let mut evento = json!({
            "type": tipo,
            "humanFriendlyMessage": mensagem,
            "params": params,
        });
        match formulario {
            Some(f) => {
                evento["formName"] = json!(f);
                evento["formState"] = json!({ f: campos.collect::<Map<_, _>>() });
            }
            None => {
                let variaveis = self.estado.iter().map(|(n, v)| (n.clone(), v.para_json()));
                evento["formState"] = variaveis.chain(campos).collect::<Map<_, _>>().into();
            }
        }
        Efeito::Evento(evento)
    }
}
