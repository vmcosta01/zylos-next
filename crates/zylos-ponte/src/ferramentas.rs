//! As ferramentas `ponte.*` que os bots, o MCP e a API usam. Cada uma é uma chamada da
//! [`Oficina`]; resposta grande sai em partes por `ponte.continuar`.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use zylos_bancos_locais::Resultado;
use zylos_egress::pessoal::{revelar_json, Categoria};
use zylos_evidence_ledger::desconhecidos::Mudanca;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

use crate::autorizacao;
use crate::contrato::Consulta;
use crate::entrega::{para_ferramenta, Dono, Entregas};
use crate::escada::{Avaliacao, Uso};
use crate::fonte::Tetos;
use crate::gravacao::{Escrita, Pedido};
use crate::mapa::Detalhes;
use crate::oficina::{da_pasta, selecao, Apoio, Feito, Fonte, Oficina, Quem};
use crate::pasta::Pasta;

/// Caracteres de uma resposta: cabe na conversa sem encher o contexto do modelo.
const ORCAMENTO: usize = 8_000;
const TENANT_LOCAL: &str = "local";
const COPIA_LINHAS: usize = 10_000;

type Trava = Arc<Mutex<()>>;

/// O que as ferramentas dividem: a pasta dos dados, o cofre e o livro.
pub struct Pontes {
    raiz: PathBuf,
    apoio: Arc<dyn Apoio>,
    entregas: Entregas,
    /// Uma chamada por vez em cada ponte: todas leem, mudam e gravam os mesmos arquivos.
    travas: Mutex<HashMap<(String, String), Trava>>,
}

impl Pontes {
    pub fn novas(raiz: PathBuf, apoio: Arc<dyn Apoio>) -> Arc<Self> {
        Arc::new(Self {
            raiz,
            apoio,
            entregas: Entregas::nova(),
            travas: Mutex::default(),
        })
    }

    fn trava(&self, tenant: &str, ponte: &str) -> Trava {
        let mut travas = self.travas.lock().unwrap_or_else(PoisonError::into_inner);
        let chave = (tenant.to_string(), ponte.to_string());
        travas.entry(chave).or_default().clone()
    }

    fn fazer(&self, faz: Faz, args: Value, c: &Chamada) -> Resultado<String> {
        let (dono, args) = (c.dono(), revelar_json(&args));
        let faz = match faz {
            Faz::Continuar => {
                let a: Continuar = ler(args)?;
                return self.entregas.continuar(dono, &a.id, a.de, ORCAMENTO);
            }
            Faz::Oficina(f) => f,
        };
        let (ponte, args) = separar(args)?;
        let oficina = Oficina {
            pasta: Pasta::nova(&self.raiz, &c.tenant, &ponte).map_err(da_pasta)?,
            nome: ponte.clone(),
            quem: Quem {
                tenant: c.tenant.clone(),
                pessoa: c.pessoa.clone(),
            },
            apoio: self.apoio.as_ref(),
            segredo_de_execucao: &|nome| c.segredos.valor(nome),
        };
        let trava = self.trava(&c.tenant, &ponte);
        let _uma_por_vez = trava.lock().unwrap_or_else(PoisonError::into_inner);
        let (resumo, corpo) = faz(&oficina, args)?;
        Ok(self.entregas.entregar(dono, &resumo, corpo, ORCAMENTO))
    }
}

/// O que se usa do [`Contexto`] fora do laço assíncrono.
struct Chamada {
    tenant: String,
    pessoa: String,
    bot: String,
    segredos: zylos_ferramentas::http::Segredos,
}

impl Chamada {
    fn dono(&self) -> Dono<'_> {
        Dono {
            tenant: &self.tenant,
            bot: &self.bot,
        }
    }
}

fn ler<T: DeserializeOwned>(args: Value) -> Resultado<T> {
    serde_json::from_value(args)
        .map_err(|e| selecao(format!("argumentos inválidos: {e}"), "corrija e repita"))
}

/// Tira o nome da ponte; o resto é da operação.
fn separar(mut args: Value) -> Resultado<(String, Value)> {
    let ponte = args
        .as_object_mut()
        .and_then(|o| o.remove("ponte"))
        .and_then(|p| p.as_str().map(String::from))
        .ok_or_else(|| selecao("falta o nome da ponte", "informe ponte"))?;
    Ok((ponte, args))
}

#[derive(Clone, Copy)]
enum Faz {
    Continuar,
    Oficina(fn(&Oficina<'_>, Value) -> Feito),
}

#[derive(Deserialize)]
struct Continuar {
    id: String,
    de: usize,
}

#[derive(Deserialize)]
struct Tabelas {
    #[serde(default)]
    tabelas: Vec<String>,
}

#[derive(Deserialize)]
struct Foto {
    momento: String,
    acao: String,
}

#[derive(Deserialize)]
struct Tela {
    tabela: String,
    chave: BTreeMap<String, String>,
    visto: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Nomes {
    tabela: String,
    area: String,
    recurso: String,
    campos: BTreeMap<String, String>,
    #[serde(default)]
    pessoais: BTreeMap<String, Categoria>,
    #[serde(default)]
    detalhes: Option<Detalhes>,
}

#[derive(Deserialize)]
struct Resposta {
    id: String,
    #[serde(flatten)]
    mudanca: Mudanca,
}

#[derive(Deserialize)]
struct Duvidas {
    #[serde(default)]
    resposta: Option<Resposta>,
}

#[derive(Deserialize)]
struct Caminho {
    area: String,
    uso: Uso,
    avaliacoes: Vec<Avaliacao>,
}

#[derive(Deserialize)]
struct Contrato {
    #[serde(default)]
    openapi: bool,
}

#[derive(Deserialize)]
struct Copia {
    #[serde(default)]
    tabelas: Vec<String>,
    max_linhas: Option<usize>,
}

#[derive(Deserialize)]
struct Gravar {
    impressao: String,
    #[serde(flatten)]
    pedido: Pedido,
}

struct Operacao {
    perfil: Perfil,
    faz: Faz,
    pontes: Arc<Pontes>,
}

#[async_trait]
impl Ferramenta for Operacao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let bot = ctx.bot.clone().unwrap_or_default();
        let chamada = Chamada {
            tenant: ctx.tenant.clone().unwrap_or_else(|| TENANT_LOCAL.into()),
            pessoa: ctx.dono.clone().unwrap_or_else(|| bot.clone()),
            bot,
            segredos: ctx.segredos.clone(),
        };
        let (pontes, faz) = (self.pontes.clone(), self.faz);
        tokio::task::spawn_blocking(move || pontes.fazer(faz, args, &chamada))
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("a ponte parou no meio: {e}")))?
            .map(Saida::texto)
            .map_err(para_ferramenta)
    }
}

/// Esquema com `ponte` sempre obrigatória. `obrigatorios` é uma lista separada por espaços.
fn esquema(propriedades: Value, obrigatorios: &str) -> Value {
    let mut p = json!({
        "ponte": {"type": "string", "description": "nome da ponte: minúsculas, números, _ e -"}
    });
    if let (Some(todas), Value::Object(outras)) = (p.as_object_mut(), propriedades) {
        todas.extend(outras);
    }
    let mut exigidos = vec!["ponte"];
    exigidos.extend(obrigatorios.split_whitespace());
    json!({
        "type": "object", "properties": p, "required": exigidos, "additionalProperties": false
    })
}

/// Todas as ferramentas `ponte.*`, na ordem em que se usam.
pub fn todas(pontes: &Arc<Pontes>) -> Vec<Arc<dyn Ferramenta>> {
    let texto = json!({"type": "string"});
    let textos = json!({"type": "array", "items": texto});
    let pares = json!({"type": "object", "additionalProperties": texto});
    let categorias = json!([
        "nome",
        "documento",
        "telefone",
        "email",
        "endereco",
        "nascimento",
        "saude",
        "outro"
    ]);
    let pedido = json!({
        "recurso": texto,
        "valores": {"type": "object", "additionalProperties": texto, "description": "campo → valor"},
        "chave": {"type": "string", "description": "identifica este pedido: repetir a chave não grava de novo"},
    });
    let mut gravar = pedido.clone();
    gravar["impressao"] =
        json!({"type": "string", "description": "a que ponte.simular_gravacao devolveu"});

    let nova = |nome: &str, descricao: &str, esquema: Value, efeito: Efeito, faz: Faz| {
        (
            Perfil::novo(format!("ponte.{nome}"), descricao, esquema, efeito)
                .com_tempo_limite(Duration::from_secs(180))
                .com_conteudo_externo(),
            faz,
        )
    };
    let lista = vec![
        {
            let (p, f) = nova(
                "autorizar",
                "Primeiro passo de uma ponte para um programa sem API: grava quem autorizou, para quê, quais pastas e como ler. Pergunte à pessoa cada resposta; não invente.",
                esquema(
                    json!({
                        "programa": texto,
                        "pastas": {"type": "array", "items": texto, "minItems": 1, "description": "pastas do programa, caminho completo"},
                        "dono": {"type": "string", "description": "de quem são os dados"},
                        "autorizado_por": texto,
                        "finalidade": texto,
                        "oferta_oficial": {"type": "string", "description": "API ou exportação que o fabricante oferece, ou nenhuma"},
                        "entradas": {"type": "array", "minItems": 1, "items": {"enum": [
                            "api_oficial", "arquivos_de_troca", "banco_aberto",
                            "banco_com_senha_entregue", "automacao_de_tela"
                        ]}},
                        "dados_pessoais": {"type": "array", "items": {
                            "type": "object",
                            "properties": {"categoria": texto, "sensivel": {"type": "boolean"}, "destino": texto},
                            "required": ["categoria", "sensivel", "destino"]
                        }},
                    }),
                    "programa pastas dono autorizado_por finalidade oferta_oficial entradas dados_pessoais",
                ),
                Efeito::EscritaLocal,
                Faz::Oficina(|o, a| o.autorizar(ler::<autorizacao::Pedido>(a)?)),
            );
            (p.com_aprovacao_obrigatoria(true), f)
        },
        nova(
            "procurar",
            "Acha onde o programa guarda os dados: bancos, conexões, executáveis e pastas de troca.",
            esquema(json!({}), ""),
            Efeito::Leitura,
            Faz::Oficina(|o, _| o.procurar()),
        ),
        nova(
            "fonte",
            "Diz qual é o banco do programa e o executável que mostra a versão. Só leitura.",
            esquema(
                json!({
                    "origem": {"type": "object", "description": "tipo sqlite com arquivo; dbf com pasta e codificacao (opcional); access com arquivo .mdb (Access 97 a 2003) e codificacao (opcional, só Access 97); servidor com segredo, o NOME do segredo que guarda o endereço de um usuário só de leitura",
                        "properties": {
                            "tipo": {"enum": ["sqlite", "dbf", "access", "servidor"]},
                            "arquivo": texto, "pasta": texto, "codificacao": texto, "segredo": texto
                        },
                        "required": ["tipo"]
                    },
                    "executavel": {"type": "string", "description": "a partir da pasta do programa"},
                }),
                "origem",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| o.fonte(ler::<Fonte>(a)?)),
        ),
        nova(
            "estrutura",
            "Sem tabelas, lista todas; com nomes, descreve colunas, chave e índices e grava a prova.",
            esquema(json!({"tabelas": textos}), ""),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| o.estrutura(&ler::<Tabelas>(a)?.tabelas)),
        ),
        nova(
            "codigo",
            "Procura nos arquivos do programa os comandos que usam as tabelas: mostra o que elas são de verdade.",
            esquema(json!({"tabelas": textos}), ""),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| o.codigo(&ler::<Tabelas>(a)?.tabelas)),
        ),
        nova(
            "fotografar",
            "Mostra o que UMA ação muda: chame com antes, peça à pessoa para fazer a ação no programa e chame com depois e a mesma ação.",
            esquema(
                json!({
                    "momento": {"enum": ["antes", "depois"]},
                    "acao": {"type": "string", "description": "uma frase, sem dados de pessoas"},
                }),
                "momento acao",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Foto = ler(a)?;
                o.fotografar(&a.momento, &a.acao)
            }),
        ),
        nova(
            "conferir_tela",
            "Compara uma linha do banco com o que a pessoa vê na tela do programa. Três linhas diferentes provam a tabela.",
            esquema(
                json!({
                    "tabela": texto,
                    "chave": {"type": "object", "additionalProperties": texto, "description": "coluna → valor, o bastante para achar uma linha só"},
                    "visto": {"type": "object", "additionalProperties": texto, "description": "coluna → o que está escrito na tela"},
                }),
                "tabela chave visto",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Tela = ler(a)?;
                o.conferir_tela(&a.tabela, &a.chave, &a.visto)
            }),
        ),
        nova(
            "mapear",
            "Dá nomes públicos à tabela e aos campos e marca o que é dado pessoal.",
            esquema(
                json!({
                    "tabela": texto,
                    "area": {"type": "string", "description": "parte do programa, ex.: cadastro"},
                    "recurso": {"type": "string", "description": "nome público, ex.: clientes"},
                    "campos": {"type": "object", "additionalProperties": texto, "description": "nome público → coluna"},
                    "pessoais": {"type": "object", "additionalProperties": {"enum": categorias}, "description": "coluna → categoria"},
                    "detalhes": {"type": "object", "properties": {
                        "chaves": textos, "geracao_id": texto, "marcador_mudanca": texto,
                        "tabelas_de_codigo": pares, "encoding": texto, "datas": texto,
                        "exclusao": {"description": "\"fisica\", \"nao_sei\" ou {\"logica\": {\"coluna\", \"valor\"}}"}
                    }},
                }),
                "tabela area recurso campos",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Nomes = ler(a)?;
                o.mapear(&a.tabela, &a.area, &a.recurso, a.campos, a.pessoais, a.detalhes)
            }),
        ),
        nova(
            "duvidas",
            "Lista o que ainda não se sabe e como descobrir; com resposta, registra o que mudou, com provas.",
            esquema(
                json!({"resposta": {
                    "type": "object",
                    "properties": {
                        "id": texto,
                        "estado": {"enum": ["aberto", "investigando", "bloqueado", "contradito", "resolvido"]},
                        "a_favor": textos, "contra": textos, "motivo": texto
                    },
                    "required": ["id", "estado", "a_favor", "contra", "motivo"]
                }}),
                "",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Duvidas = ler(a)?;
                o.duvidas(a.resposta.map(|r| (r.id, r.mudanca)))
            }),
        ),
        nova(
            "caminho",
            "Escolhe por onde ler ou gravar uma área, do melhor para o pior: API oficial, arquivos de troca, banco só leitura, automação de tela. Avalie todos os que vêm antes do que serve.",
            esquema(
                json!({
                    "area": texto,
                    "uso": {"enum": ["ler", "gravar"]},
                    "avaliacoes": {"type": "array", "items": {
                        "type": "object",
                        "properties": {
                            "degrau": {"enum": ["api_oficial", "arquivos_de_troca", "banco_so_leitura", "automacao_de_tela"]},
                            "situacao": {"enum": ["serve", "nao_serve", "nao_sei"]},
                            "motivo": texto
                        },
                        "required": ["degrau", "situacao", "motivo"]
                    }},
                }),
                "area uso avaliacoes",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Caminho = ler(a)?;
                o.caminho(&a.area, a.uso, a.avaliacoes)
            }),
        ),
        nova(
            "gerar",
            "Faz o contrato da ponte só com as tabelas provadas.",
            esquema(json!({}), ""),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, _| o.gerar()),
        ),
        nova(
            "contrato",
            "Mostra os recursos e campos da ponte, em texto ou OpenAPI.",
            esquema(json!({"openapi": {"type": "boolean"}}), ""),
            Efeito::Leitura,
            Faz::Oficina(|o, a| o.contrato(ler::<Contrato>(a)?.openapi)),
        ),
        nova(
            "consultar",
            "Lê um recurso da ponte, uma linha JSON por registro. Se disser que não terminou de olhar, continue com depois: não achar ainda não quer dizer que não exista.",
            esquema(
                json!({
                    "recurso": texto,
                    "campos": textos,
                    "filtros": {"type": "object", "additionalProperties": texto, "description": "campo → texto completo, igual ao gravado; um pedaço não acha"},
                    "depois": texto,
                    "max": {"type": "integer", "minimum": 1},
                }),
                "recurso",
            ),
            Efeito::Leitura,
            Faz::Oficina(|o, a| o.consultar(&ler::<Consulta>(a)?, Tetos::default().varridas)),
        ),
        nova(
            "continuar",
            "Traz a próxima parte de uma resposta grande de ponte.*, com o id e a posição que ela informou.",
            json!({
                "type": "object",
                "properties": {"id": texto, "de": {"type": "integer", "minimum": 0}},
                "required": ["id", "de"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
            Faz::Continuar,
        ),
        nova(
            "copia_teste",
            "Faz uma cópia do banco com pessoas inventadas, para testar sem dado de verdade.",
            esquema(
                json!({"tabelas": textos, "max_linhas": {"type": "integer", "minimum": 1}}),
                "",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| {
                let a: Copia = ler(a)?;
                o.copia_de_teste(&a.tabelas, a.max_linhas.unwrap_or(COPIA_LINHAS))
            }),
        ),
        nova(
            "registrar_gravacao",
            "Ensina a gravar um recurso, repetindo o que uma ação fotografada fez. Não grava nada no programa.",
            esquema(
                json!({
                    "recurso": texto,
                    "campos": {"type": "object", "additionalProperties": {"enum": ["texto", "inteiro", "decimal", "data", "logico"]}, "description": "campo do contrato → tipo"},
                    "caminho": {"type": "object", "description": "tipo sql_igual com instrucoes [{sql com :campo, linhas mudadas}], ou tipo arquivo_de_troca com pasta, nome, conteudo (com {campo}) e codificacao utf-8 ou windows-1252"},
                    "fato": {"type": "string", "description": "o fato que ponte.fotografar devolveu"},
                    "versoes_programa": textos,
                    "salvaguarda": {"enum": ["copia_antes", "pasta_de_importacao"]},
                    "efeito": {"type": "array", "items": {
                        "type": "object",
                        "properties": {
                            "tabela": texto, "criadas": {"type": "integer"},
                            "alteradas": {"type": "integer"}, "apagadas": {"type": "integer"}
                        },
                        "required": ["tabela", "criadas", "alteradas", "apagadas"]
                    }},
                }),
                "recurso campos caminho fato versoes_programa salvaguarda efeito",
            ),
            Efeito::EscritaLocal,
            Faz::Oficina(|o, a| o.registrar_escrita(ler::<Escrita>(a)?)),
        ),
        nova(
            "simular_gravacao",
            "Mostra o que uma gravação faria, testando numa cópia. Devolve a impressão que ponte.gravar exige.",
            esquema(pedido, "recurso valores chave"),
            Efeito::Leitura,
            Faz::Oficina(|o, a| o.simular(&ler::<Pedido>(a)?)),
        ),
        {
            let (p, f) = nova(
                "gravar",
                "Grava no programa exatamente o que foi simulado. Sempre pede aprovação da pessoa.",
                esquema(gravar, "recurso valores chave impressao"),
                Efeito::EscritaExterna,
                Faz::Oficina(|o, a| {
                    let a: Gravar = ler(a)?;
                    o.gravar(&a.pedido, &a.impressao)
                }),
            );
            // Fica na máquina: o egress não tem o que barrar.
            (p.com_aprovacao_obrigatoria(true).com_idempotencia(true).com_envio_para_fora(false), f)
        },
    ];
    lista
        .into_iter()
        .map(|(perfil, faz)| {
            let pontes = pontes.clone();
            Arc::new(Operacao {
                perfil,
                faz,
                pontes,
            }) as Arc<dyn Ferramenta>
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::oficina::testes::Loja;

    fn contexto(tenant: &str, bot: &str) -> Contexto {
        Contexto {
            tenant: Some(tenant.into()),
            bot: Some(bot.into()),
            ..Default::default()
        }
    }

    fn registro(l: &Loja) -> zylos_ferramentas::Registro {
        let mut r = zylos_ferramentas::Registro::default();
        for f in todas(&Pontes::novas(l.dados(), l.apoio.clone())) {
            r.registrar_arc(f).unwrap();
        }
        r
    }

    #[tokio::test]
    async fn consulta_pelo_registro_so_na_empresa_dona() {
        let l = Loja::nova();
        l.provada();
        l.oficina("local").gerar().unwrap();
        let r = registro(&l);
        let args = json!({"ponte": "loja", "recurso": "clientes", "filtros": {"codigo": "3"}});
        let s = r
            .chamar("ponte.consultar", args.clone(), &contexto("local", "a"))
            .await
            .unwrap();
        let texto = format!("{:?}", s.partes);
        assert!(texto.contains("[[pessoal:nome|Carla Suposta]]"), "{texto}");
        let e = r
            .chamar("ponte.consultar", args, &contexto("outra", "a"))
            .await
            .unwrap_err();
        assert!(e.to_string().contains("ponte.autorizar"), "{e}");
        let sair = json!({"ponte": "../loja"});
        let e = r.chamar("ponte.gerar", sair, &contexto("local", "a")).await;
        assert!(e.unwrap_err().to_string().contains("nome inválido"));
    }

    #[tokio::test]
    async fn resposta_grande_continua_so_para_o_mesmo_bot() {
        let l = Loja::nova();
        l.provada();
        l.oficina("local").gerar().unwrap();
        l.sql(
            "WITH RECURSIVE n(i) AS (SELECT 10 UNION ALL SELECT i+1 FROM n WHERE i < 400)
             INSERT INTO CLI SELECT i, 'Pessoa Inventada ' || i, '1', NULL FROM n",
        );
        let r = registro(&l);
        let args = json!({"ponte": "loja", "recurso": "clientes", "max": 400});
        let ctx = contexto("local", "a");
        let s = r.chamar("ponte.consultar", args, &ctx).await.unwrap();
        let texto = format!("{:?}", s.partes).replace('\\', "");
        let (_, aviso) = texto.split_once("com id \"").expect("continua");
        let id = aviso.split('"').next().unwrap();
        let de: usize = aviso
            .split_once(" e de ")
            .and_then(|(_, n)| n.split(']').next()?.parse().ok())
            .unwrap();
        let args = json!({"id": id, "de": de});
        assert!(r
            .chamar("ponte.continuar", args.clone(), &ctx)
            .await
            .is_ok());
        let outro = contexto("local", "b");
        assert!(r.chamar("ponte.continuar", args, &outro).await.is_err());
    }

    #[test]
    fn autorizar_e_gravar_sempre_pedem_aprovacao() {
        let l = Loja::nova();
        let todas = todas(&Pontes::novas(l.dados(), l.apoio.clone()));
        let obrigatorias: Vec<_> = todas
            .iter()
            .map(|f| f.perfil())
            .filter(|p| p.aprovacao_obrigatoria)
            .map(|p| p.nome.as_str())
            .collect();
        assert_eq!(obrigatorias, ["ponte.autorizar", "ponte.gravar"]);
    }
}
