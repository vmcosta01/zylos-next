//! `banco.ler` (93.6): contas e extrato pela Pluggy, só leitura.
//!
//! O único pedido que não é de leitura é o `/auth`, que troca as credenciais por uma chave de
//! duas horas. O modelo recebe tudo mascarado; os dados inteiros vão só para a tela.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use regex::{Captures, Regex};
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{chave, rede_do_servico, Conta, SoPara};
use crate::http::{enviar, Corpo, OpcoesHttp, Pedido};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// A chave da Pluggy vale 2 horas.
const VALIDADE: Duration = Duration::from_secs(100 * 60);
const MAX_PAGINAS: usize = 20;

#[derive(Clone)]
pub struct Pluggy {
    pub api: String,
    pub rede: OpcoesHttp,
}

impl Default for Pluggy {
    fn default() -> Self {
        Pluggy {
            api: "https://api.pluggy.ai".into(),
            rede: rede_do_servico(),
        }
    }
}

pub fn ferramenta(pluggy: Pluggy) -> Arc<dyn Ferramenta> {
    let dia = |d: &str| json!({ "type": "string", "description": d });
    Arc::new(Banco {
        perfil: Perfil::novo(
            "banco.ler",
            "Lê o banco da pessoa, sem nunca mover dinheiro: as contas e cartões com o saldo, o \
             extrato de uma conta, ou o resumo do período com o gasto por categoria. Números de \
             conta e documentos vêm mascarados; a pessoa vê os inteiros na tela.",
            json!({
                "type": "object",
                "properties": {
                    "o_que": { "type": "string", "enum": ["contas", "extrato", "resumo"] },
                    "conta": { "type": "integer", "minimum": 1, "description": "em extrato e resumo: o número que `contas` devolveu" },
                    "de": dia("AAAA-MM-DD; sem ele, 30 dias antes de `ate`"),
                    "ate": dia("AAAA-MM-DD; sem ele, hoje")
                },
                "required": ["o_que"],
                "additionalProperties": false
            }),
            Efeito::Rede,
        )
        .com_conteudo_externo(),
        pluggy,
        guardada: Mutex::default(),
    })
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(v: &'a Value, c: &str) -> &'a str {
    v[c].as_str().unwrap_or_default()
}

fn itens(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// Dinheiro é inteiro, em centavos: somar os números quebrados do serviço erraria.
fn centavos(v: &Value) -> Result<i64, ErroFerramenta> {
    v.as_f64()
        .map(|n| (n * 100.0).round() as i64)
        .ok_or_else(|| ErroFerramenta::falhou("a Pluggy mandou um valor que não é número"))
}

fn em_dinheiro(centavos: i64, moeda: &str) -> String {
    let inteiro = (centavos.unsigned_abs() / 100).to_string();
    let mut com_pontos = String::new();
    for (i, d) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            com_pontos.push('.');
        }
        com_pontos.push(d);
    }
    format!(
        "{}{} {com_pontos},{:02}",
        if centavos < 0 { "-" } else { "" },
        if moeda == "BRL" { "R$" } else { moeda },
        centavos.unsigned_abs() % 100
    )
}

/// CPF e CNPJ ficam só com os 2 últimos dígitos; outro número de 8 dígitos ou mais, com os 4.
fn mascarar(texto: &str) -> String {
    static NUMEROS: OnceLock<[Regex; 2]> = OnceLock::new();
    let numeros = NUMEROS.get_or_init(|| {
        // O segundo pega os números escritos em grupos, como o do cartão.
        [r"\d(?:[.\-/]?\d){7,}", r"\d(?:[ .\-/]?\d){7,}"]
            .map(|r| Regex::new(r).expect("regex válida"))
    });
    let esconder = |c: &Captures| {
        let digitos: String = c[0].chars().filter(char::is_ascii_digit).collect();
        match digitos.len() {
            n @ (11 | 14) => format!("***.***.***-{}", &digitos[n - 2..]),
            n => format!("final {}", &digitos[n - 4..]),
        }
    };
    numeros.iter().fold(texto.to_string(), |t, r| {
        r.replace_all(&t, esconder).into_owned()
    })
}

/// Só os 4 últimos dígitos, tenha o número o tamanho que tiver.
fn final_de(numero: &str) -> String {
    let digitos: String = numero.chars().filter(char::is_ascii_digit).collect();
    format!("final {}", &digitos[digitos.len().saturating_sub(4)..])
}

/// Uma conta ou cartão, com a conexão de onde ela veio.
struct ContaDoBanco {
    conexao: Value,
    conta: Value,
}

impl ContaDoBanco {
    fn cartao(&self) -> bool {
        campo(&self.conta, "type") == "CREDIT"
    }

    fn nome(&self) -> String {
        let nome = ["marketingName", "name"]
            .into_iter()
            .map(|c| campo(&self.conta, c))
            .find(|n| !n.is_empty())
            .unwrap_or("conta");
        format!(
            "{}, {} {}",
            campo(&self.conexao["connector"], "name"),
            self.sem_titular(nome),
            final_de(campo(&self.conta, "number"))
        )
    }

    fn aviso(&self) -> Option<String> {
        if matches!(campo(&self.conexao, "status"), "UPDATED" | "UPDATING") {
            return None;
        }
        Some(format!(
            "Atenção: {} parou de atualizar em {}. A pessoa precisa refazer a ligação em \
             https://meu.pluggy.ai.\n",
            campo(&self.conexao["connector"], "name"),
            campo(&self.conexao, "lastUpdatedAt")
        ))
    }

    /// O texto que o banco escreveu, sem o nome do titular nem números inteiros.
    fn sem_titular(&self, texto: &str) -> String {
        let titular = campo(&self.conta, "owner").to_lowercase();
        let mascarado = mascarar(texto);
        if titular.is_empty() || !mascarado.to_lowercase().contains(&titular) {
            return mascarado;
        }
        mascarado.to_lowercase().replace(&titular, "(titular)")
    }

    /// No cartão, o serviço põe a compra como valor positivo.
    fn entrou(&self, lancamento: &Value) -> Result<i64, ErroFerramenta> {
        let valor = centavos(&lancamento["amount"])?;
        Ok(if self.cartao() { -valor } else { valor })
    }
}

/// Uma chave por vez basta: quem usa é uma pessoa.
struct Guardada {
    tenant: Option<String>,
    cliente: String,
    chave: String,
    desde: Instant,
}

struct Banco {
    perfil: Perfil,
    pluggy: Pluggy,
    guardada: Mutex<Option<Guardada>>,
}

impl Banco {
    fn guardada(&self) -> std::sync::MutexGuard<'_, Option<Guardada>> {
        self.guardada.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn abrir<'a>(&'a self, ctx: &'a Contexto) -> Result<Conta<'a>, ErroFerramenta> {
        const ONDE: &str = "se cria em https://dashboard.pluggy.ai, em Aplicações";
        let cliente = chave(ctx, "PLUGGY_CLIENT_ID", ONDE)?;
        chave(ctx, "PLUGGY_CLIENT_SECRET", ONDE)?;
        let conta = |credencial| Conta {
            nome: "A Pluggy",
            login: None,
            credencial,
            cabecalho: ("X-API-KEY", ""),
            rede: &self.pluggy.rede,
            cancelar: &ctx.cancelar,
        };
        if let Some(g) = &*self.guardada() {
            if g.tenant == ctx.tenant && g.cliente == cliente && g.desde.elapsed() < VALIDADE {
                return Ok(conta(g.chave.clone()));
            }
        }
        let url = format!("{}/auth", self.pluggy.api);
        let origem = url::Url::parse(&url)
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .origin();
        let pedido = Pedido {
            metodo: Method::POST,
            url,
            cabecalhos: vec![],
            consulta: vec![],
            corpo: Some(Corpo::Json(json!({
                "clientId": "{{cofre:PLUGGY_CLIENT_ID}}",
                "clientSecret": "{{cofre:PLUGGY_CLIENT_SECRET}}",
            }))),
        };
        let r = enviar(&pedido, &self.pluggy.rede, &ctx.segredos, &SoPara(origem)).await?;
        let v: Value = serde_json::from_str(&r.corpo).unwrap_or(Value::Null);
        let nova = v["apiKey"].as_str().ok_or_else(|| {
            ErroFerramenta::falhou(format!(
                "a Pluggy não aceitou as credenciais (código {}): confira PLUGGY_CLIENT_ID e \
                 PLUGGY_CLIENT_SECRET",
                r.status
            ))
        })?;
        *self.guardada() = Some(Guardada {
            tenant: ctx.tenant.clone(),
            cliente,
            chave: nova.to_string(),
            desde: Instant::now(),
        });
        Ok(conta(nova.to_string()))
    }

    async fn ler(&self, pluggy: &mut Conta<'_>, caminho: &str) -> Result<Value, ErroFerramenta> {
        let r = pluggy
            .ler(Pedido {
                metodo: Method::GET,
                url: format!("{}/{caminho}", self.pluggy.api),
                cabecalhos: vec![],
                consulta: vec![],
                corpo: None,
            })
            .await?;
        match r.status {
            200..=299 => serde_json::from_str(&r.corpo)
                .map_err(|_| ErroFerramenta::falhou("a Pluggy deu uma resposta que não entendi")),
            401 | 403 => {
                *self.guardada() = None;
                Err(ErroFerramenta::passageiro(
                    "a chave da Pluggy venceu; tente de novo",
                ))
            }
            404 => Err(ErroFerramenta::falhou(
                "a Pluggy não conhece uma das conexões: confira PLUGGY_CONEXOES",
            )),
            codigo => Err(ErroFerramenta::falhou(format!(
                "a Pluggy recusou (código {codigo})"
            ))),
        }
    }

    /// As contas de todas as conexões, sempre na mesma ordem: a posição é o número da conta.
    async fn contas(
        &self,
        pluggy: &mut Conta<'_>,
        ctx: &Contexto,
    ) -> Result<Vec<ContaDoBanco>, ErroFerramenta> {
        let conexoes = chave(
            ctx,
            "PLUGGY_CONEXOES",
            "ligue o banco em https://meu.pluggy.ai e copie o id da conexão (Item ID) do painel \
             da Pluggy; mais de um, separe por vírgula",
        )?;
        let mut contas = Vec::new();
        for id in conexoes.split(',').map(str::trim).filter(|i| !i.is_empty()) {
            if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                return Err(ErroFerramenta::falhou(
                    "PLUGGY_CONEXOES tem um id que não parece da Pluggy",
                ));
            }
            let conexao = self.ler(pluggy, &format!("items/{id}")).await?;
            let v = self.ler(pluggy, &format!("accounts?itemId={id}")).await?;
            contas.extend(itens(&v["results"]).map(|c| ContaDoBanco {
                conexao: conexao.clone(),
                conta: c.clone(),
            }));
        }
        Ok(contas)
    }

    /// Os lançamentos do período, e se ficou algum de fora.
    async fn lancamentos(
        &self,
        pluggy: &mut Conta<'_>,
        conta: &Value,
        (de, ate): (chrono::NaiveDate, chrono::NaiveDate),
    ) -> Result<(Vec<Value>, bool), ErroFerramenta> {
        let mut pagina = format!(
            "?accountId={}&dateFrom={de}&dateTo={ate}",
            campo(conta, "id")
        );
        let mut todos = Vec::new();
        for _ in 0..MAX_PAGINAS {
            let v = self
                .ler(pluggy, &format!("v2/transactions{pagina}"))
                .await?;
            todos.extend(itens(&v["results"]).cloned());
            // Só a consulta: o endereço que o serviço mandar não é seguido.
            match v["next"].as_str().map(|p| p.split_once('?')) {
                Some(Some((_, consulta))) => pagina = format!("?{consulta}"),
                Some(None) => return Ok((todos, true)),
                None => return Ok((todos, false)),
            }
        }
        Ok((todos, true))
    }
}

fn periodo(a: &Value) -> Result<(chrono::NaiveDate, chrono::NaiveDate), ErroFerramenta> {
    let dia = |c: &str, padrao| match a[c].as_str() {
        Some(t) => chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d")
            .map_err(|_| invalido(format!("{c}: use uma data AAAA-MM-DD"))),
        None => Ok(padrao),
    };
    let ate = dia("ate", chrono::Local::now().date_naive())?;
    let de = dia("de", ate - chrono::Duration::days(30))?;
    if de > ate {
        return Err(invalido("`de` vem depois de `ate`"));
    }
    Ok((de, ate))
}

fn lista_de_contas(contas: &[ContaDoBanco]) -> Result<Saida, ErroFerramenta> {
    let mut t = String::new();
    for (i, c) in contas.iter().enumerate() {
        let saldo = em_dinheiro(
            centavos(&c.conta["balance"])?,
            campo(&c.conta, "currencyCode"),
        );
        let o_que = if c.cartao() {
            "cartão, fatura"
        } else {
            "saldo"
        };
        t += &format!("{}. {}: {o_que} {saldo}\n", i + 1, c.nome());
        t += &c.aviso().unwrap_or_default();
    }
    if contas.is_empty() {
        t += "As conexões não têm nenhuma conta.";
    }
    let inteiras: Vec<&Value> = contas.iter().map(|c| &c.conta).collect();
    Ok(Saida::texto(t).com_dados(json!({ "contas": inteiras })))
}

fn extrato(c: &ContaDoBanco, lancamentos: &[Value]) -> Result<String, ErroFerramenta> {
    let mut t = String::new();
    for l in lancamentos {
        let dia: String = campo(l, "date").chars().take(10).collect();
        t += &format!(
            "{dia} {} {}{}\n",
            em_dinheiro(c.entrou(l)?, campo(l, "currencyCode")),
            c.sem_titular(campo(l, "description")),
            if l["status"] == "PENDING" {
                " (pendente)"
            } else {
                ""
            }
        );
    }
    Ok(t)
}

fn resumo(c: &ContaDoBanco, lancamentos: &[Value]) -> Result<String, ErroFerramenta> {
    #[derive(Default)]
    struct Soma<'a> {
        entrou: i64,
        saiu: i64,
        categorias: BTreeMap<&'a str, i64>,
    }
    // Moedas diferentes não se somam.
    let mut moedas: BTreeMap<&str, Soma> = BTreeMap::new();
    for l in lancamentos {
        let soma = moedas.entry(campo(l, "currencyCode")).or_default();
        let valor = c.entrou(l)?;
        if valor >= 0 {
            soma.entrou += valor;
            continue;
        }
        soma.saiu -= valor;
        let categoria = l["category"].as_str().unwrap_or("Sem categoria");
        *soma.categorias.entry(categoria).or_default() -= valor;
    }
    let mut t = String::new();
    for (moeda, soma) in &moedas {
        t += &format!(
            "Entrou {}. Saiu {}.\n",
            em_dinheiro(soma.entrou, moeda),
            em_dinheiro(soma.saiu, moeda)
        );
        let mut categorias: Vec<_> = soma.categorias.iter().collect();
        categorias.sort_by_key(|(_, v)| std::cmp::Reverse(**v));
        for (nome, valor) in categorias {
            t += &format!("- {nome}: {}\n", em_dinheiro(*valor, moeda));
        }
    }
    Ok(t)
}

#[async_trait]
impl Ferramenta for Banco {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let dias = periodo(&a)?;
        let mut pluggy = self.abrir(ctx).await?;
        let contas = self.contas(&mut pluggy, ctx).await?;
        if a["o_que"] == "contas" {
            return lista_de_contas(&contas);
        }
        let numero = a["conta"]
            .as_u64()
            .ok_or_else(|| invalido("falta a conta: o número dela em o_que=contas"))?;
        let c = contas
            .get((numero as usize).wrapping_sub(1))
            .ok_or_else(|| invalido(format!("não há conta {numero}; veja em o_que=contas")))?;
        let (lancamentos, cortado) = self.lancamentos(&mut pluggy, &c.conta, dias).await?;
        let mut t = format!("{}, de {} a {}:\n", c.nome(), dias.0, dias.1);
        t += &c.aviso().unwrap_or_default();
        if cortado {
            t += "Atenção: há mais lançamentos do que cabem aqui; peça um período menor.\n";
        }
        if lancamentos.is_empty() {
            t += "Nenhum lançamento.";
        }
        t += &if a["o_que"] == "resumo" {
            resumo(c, &lancamentos)?
        } else {
            extrato(c, &lancamentos)?
        };
        Ok(Saida::texto(t).com_dados(json!({ "conta": c.conta, "lancamentos": lancamentos })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mascara_documento_conta_e_cartao() {
        for (texto, esperado) in [
            ("PIX 333.333.333-33", "PIX ***.***.***-33"),
            ("Pix33333333344 ok", "Pix***.***.***-44 ok"),
            ("CNPJ 12.345.678/0001-95", "CNPJ ***.***.***-95"),
            ("TED 0001/12345-0", "TED final 3450"),
            ("Cartão 4111 2222 3333 2345", "Cartão final 2345"),
            ("Mercado 123", "Mercado 123"),
        ] {
            assert_eq!(mascarar(texto), esperado);
        }
    }

    #[test]
    fn dinheiro_por_extenso() {
        assert_eq!(em_dinheiro(120_950, "BRL"), "R$ 1.209,50");
        assert_eq!(em_dinheiro(-123_456_789, "USD"), "-USD 1.234.567,89");
        assert_eq!(em_dinheiro(5, "BRL"), "R$ 0,05");
        assert_eq!(centavos(&json!(-212.45)).unwrap(), -21245);
    }
}
