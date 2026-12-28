//! Ferramentas que o laço do agente trata por dentro: o plano da execução e a delegação a
//! subagentes. Aqui ficam só o nome, a descrição e o esquema; chamadas fora de uma execução
//! devolvem erro.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub const PLANO_ESCREVER: &str = "plano.escrever";
pub const PLANO_ATUALIZAR: &str = "plano.atualizar";
pub const DELEGAR: &str = "agente.delegar";
/// Modo plano (37.4): o agente mostra o plano e espera a pessoa aprovar antes de mexer.
pub const PLANO_APRESENTAR: &str = "plano.apresentar";
/// F39.21: trechos exatos de uma saída grande que o laço guardou sem perda (`<<ccr:...>>`).
pub const CONTEXTO_RECUPERAR: &str = "contexto.recuperar";
/// 44.1: busca por texto em todas as saídas de ferramenta da execução, inclusive as que já
/// saíram da conversa.
pub const CONTEXTO_BUSCAR: &str = "contexto.buscar";
/// F39.18: lê de volta uma faixa do conteúdo que a compactação tirou da conversa.
pub const CONTEXTO_RECUPERAR_FAIXA: &str = "contexto.recuperar_faixa";
/// Plano escrito de uma tarefa de programação, conferido por outro modelo.
pub const PLANO_TAREFA: &str = "plano.tarefa";

/// O laço do agente trata esta ferramenta por dentro?
pub fn interna(nome: &str) -> bool {
    matches!(
        nome,
        PLANO_ESCREVER
            | PLANO_ATUALIZAR
            | PLANO_APRESENTAR
            | PLANO_TAREFA
            | DELEGAR
            | CONTEXTO_RECUPERAR
            | CONTEXTO_RECUPERAR_FAIXA
            | CONTEXTO_BUSCAR
    )
}

pub struct Interna {
    perfil: Perfil,
}

const ESTADOS: [&str; 4] = ["pendente", "fazendo", "feito", "cancelado"];

impl Interna {
    pub fn plano_escrever() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_ESCREVER,
                "Escreve (ou reescreve) o plano da tarefa: uma lista curta de passos. Use no começo de tarefas com várias etapas e mantenha atualizado com plano.atualizar.",
                json!({
                    "type": "object",
                    "properties": {
                        "itens": {
                            "type": "array", "minItems": 1, "maxItems": 30,
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "string", "maxLength": 40},
                                    "descricao": {"type": "string", "minLength": 1, "maxLength": 500},
                                    "estado": {"enum": ESTADOS}
                                },
                                "required": ["descricao"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "required": ["itens"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn plano_atualizar() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_ATUALIZAR,
                "Muda o estado de um item do plano (pendente, fazendo, feito, cancelado) e, se quiser, a descrição.",
                json!({
                    "type": "object",
                    "properties": {
                        "id": {"type": "string", "minLength": 1, "maxLength": 40},
                        "estado": {"enum": ESTADOS},
                        "descricao": {"type": "string", "minLength": 1, "maxLength": 500}
                    },
                    "required": ["id", "estado"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn plano_tarefa() -> Self {
        Interna {
 perfil: Perfil::novo(
PLANO_TAREFA,
 "Escreve o plano de uma tarefa de programação antes de gravar arquivo: o que vai mudar, os arquivos e como provar que funcionou. Só mexa nos arquivos do plano; se mudar, atualize o plano. Antes de github.abrir_pr, passe o simplificador-codigo. Uma tarefa por conversa.",
json!({
"type": "object",
"properties": {
"o_que": {"type": "string", "minLength": 1, "maxLength": 2000},
"arquivos": {
 "type": "array",
"minItems": 1,
"maxItems": 60,
"items": {"type": "string", "minLength": 1, "maxLength": 300}
},
"como_provar": {"type": "string", "minLength": 1, "maxLength": 2000}
},
"required": ["o_que", "arquivos", "como_provar"],
"additionalProperties": false
}),
Efeito::Leitura,
),
}
    }

    pub fn plano_apresentar() -> Self {
        Interna {
            perfil: Perfil::novo(
                PLANO_APRESENTAR,
                "Só no modo plano: mostra o plano à pessoa e espera ela aprovar. Escreva antes os passos com plano.escrever; aqui vai um resumo curto, em português simples, do que vai mudar e por quê. Aprovado, você sai do modo plano e pode executar; recusado, você recebe o motivo e ajusta o plano.",
                json!({
                    "type": "object",
                    "properties": {
                        "resumo": {"type": "string", "minLength": 1, "maxLength": 8000}
                    },
                    "required": ["resumo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn contexto_recuperar() -> Self {
        Interna {
            perfil: Perfil::novo(
                CONTEXTO_RECUPERAR,
                "Devolve trechos EXATOS de uma saída grande de ferramenta que foi guardada sem perda (aparece como <<ccr:CHAVE>> no resultado). Peça um intervalo de linhas (de, ate), uma busca por texto, ou a saída inteira em ordem com a_partir_de (byte; comece em 0 e siga o número que a resposta der). Use quando o resumo não bastar.",
                json!({
                    "type": "object",
                    "properties": {
                        "chave": {"type": "string", "pattern": "^[0-9a-f]{24}$"},
                        "de": {"type": "integer", "minimum": 1},
                        "ate": {"type": "integer", "minimum": 1},
                        "busca": {"type": "string", "minLength": 1, "maxLength": 500},
                        "max_linhas": {"type": "integer", "minimum": 1, "maximum": 2000},
                        "a_partir_de": {"type": "integer", "minimum": 0}
                    },
                    "required": ["chave"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    pub fn delegar() -> Self {
        Self::delegar_para(&[])
    }

    /// 44.1: busca nas saídas de ferramenta desta execução.
    pub fn contexto_buscar() -> Self {
        Interna {
            perfil: Perfil::novo(
                CONTEXTO_BUSCAR,
                "Busca por palavras em tudo o que as ferramentas devolveram nesta execução, inclusive saídas que já saíram da conversa (<<ccr:...>> e textos arquivados). Devolve até 5 trechos literais com a origem e as linhas; peça a página seguinte com pagina. Use antes de rodar de novo uma ferramenta só para reler o que ela já mostrou.",
                json!({
                    "type": "object",
                    "properties": {
                        "consulta": {"type": "string", "minLength": 1, "maxLength": 500},
                        "pagina": {"type": "integer", "minimum": 1, "maximum": 100}
                    },
                    "required": ["consulta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    /// F39.18: recupera uma faixa do arquivo de contexto da execução.
    pub fn contexto_recuperar_faixa() -> Self {
        Interna {
            perfil: Perfil::novo(
                CONTEXTO_RECUPERAR_FAIXA,
                "Lê de volta, por chave, uma faixa de linhas (de, ate) ou as linhas com um termo, do conteúdo que a compactação tirou da conversa (aparece como [arquivado chave=...]). Limite de 4 pedidos e 12 mil caracteres por passo.",
                json!({
                    "type": "object",
                    "properties": {
                        "chave": {"type": "string", "minLength": 1},
                        "de": {"type": "integer", "minimum": 1},
                        "ate": {"type": "integer", "minimum": 1},
                        "termo": {"type": "string", "minLength": 1, "maxLength": 200}
                    },
                    "required": ["chave"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }

    /// `agente.delegar` com os bots que existem nesta instalação: o esquema só aceita esses
    /// nomes em `perfil` e a descrição os lista, para o modelo não inventar um (B14). Lista
    /// vazia = qualquer nome (o registro de referência e quem não sabe os bots).
    pub fn delegar_para(bots: &[String]) -> Self {
        let mut descricao = "Passa uma parte do trabalho a um subagente, que começa com a conversa limpa (ou, com `herdar: true`, com um resumo do que esta execução já fez: o pedido original, o que você respondeu e as ferramentas que chamou) e devolve só o resultado final. `depende_de` (lista de recibos `r-xxxxxxxx` de resultados desta execução) entrega ao subagente esses resultados e só um pedaço curto dos outros, com aviso do que ficou de fora. Escreva a tarefa completa, com todo o contexto que ele precisa. Várias delegações na mesma resposta rodam em paralelo. `perfil` é o nome do bot ou do agente declarado que faz o papel (pesquisador, revisor...); sem ele, uma cópia de você mesmo. `skill` faz o subagente seguir uma skill (as marcadas [subagente]). `isolar: true` dá ao subagente uma cópia própria do repositório (pasta e branch só dele): use para dividir uma mudança grande entre vários subagentes sem conflito; no fim o trabalho passa por uma quarentena (sem merge, sem link, sem mexer em configuração de build) e você recebe a branch para juntar com git merge. Com `isolar`, `escopo` (lista de pastas) limita onde ele pode mexer; fora dela o trabalho é recusado. Com `isolar`, `verificar` (só um corredor de testes: `cargo test ...`, `npm test`, `go test ./...`, `make test`, `pytest`, `python -m pytest`) pede o juiz imutável: se o dono o ligou, a entrega que só passa porque mexeu nos testes ou na configuração deles é recusada; se a verificação falhar mesmo com os arquivos do subagente, a entrega entra e você é avisado. `briefing` (estado_inicial, estado_alvo, arquivos que pode mudar e pronto_quando = um comando que sai com 0 quando está pronto, ex.: `cargo test --lib`) é conferido antes de começar e o pronto_quando roda de novo no fim. `material` (caminhos no seu espaço de trabalho) entrega arquivos grandes sem copiar o conteúdo na tarefa: o subagente recebe o tamanho, o tipo e como fatiar, e lê o que precisar. `max_custo_usd` e `max_tokens` apertam o teto do subagente.".to_string();
        let mut perfil = json!({"type": "string", "maxLength": 64});
        descricao.push_str(" `destino = \"acp:<agente>\"` (ex.: acp:claude, acp:gemini, acp:hermes, acp:antigravity) entrega a tarefa, só leitura, a um agente ACP desta máquina.");
        if !bots.is_empty() {
            descricao.push_str(&format!(
                " Perfis que existem (use um destes nomes, exato): {}.",
                bots.join(", ")
            ));
            perfil = json!({"type": "string", "enum": bots});
        }
        Interna {
            perfil: Perfil::novo(
                DELEGAR,
                descricao,
                json!({
                    "type": "object",
                    "properties": {
                        "tarefa": {"type": "string", "minLength": 1, "maxLength": 20000},
                        "perfil": perfil,
                        "skill": {"type": "string", "maxLength": 64},
                        "max_passos": {"type": "integer", "minimum": 1, "maximum": 100},
                        "max_custo_usd": {"type": "number", "exclusiveMinimum": 0},
                        "max_tokens": {"type": "integer", "minimum": 1},
                        "material": {"type": "array", "maxItems": 20, "items": {"type": "string", "minLength": 1, "maxLength": 300}},
                        "isolar": {"type": "boolean"},
                        "escopo": {"type": "array", "maxItems": 50, "items": {"type": "string", "minLength": 1, "maxLength": 300}},
                        "verificar": {"type": "string", "minLength": 1, "maxLength": 500},
                        "herdar": {"type": "boolean"},
                        "depende_de": {"type": "array", "maxItems": 50, "items": {"type": "string", "minLength": 1, "maxLength": 64}},
                        "briefing": {
                            "type": "object",
                            "properties": {
                                "estado_inicial": {"type": "string", "maxLength": 2000},
                                "estado_alvo": {"type": "string", "maxLength": 2000},
                                "arquivos": {"type": "array", "maxItems": 50, "items": {"type": "string", "maxLength": 300}},
                                "pronto_quando": {"type": "string", "maxLength": 500}
                            },
                            "additionalProperties": false
                        },
                        "destino": {"type": "string", "maxLength": 64, "pattern": "^acp:[A-Za-z0-9_.-]+$"}
                    },
                    "required": ["tarefa"],
                    "additionalProperties": false
                }),
                // Para o pai é só leitura: o que o subagente fizer passa pelas regras dele.
                Efeito::Leitura,
            )
            .com_tempo_limite(Duration::from_secs(3600)),
        }
    }
}

#[async_trait]
impl Ferramenta for Interna {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Err(ErroFerramenta::falhou(format!(
            "{} só funciona dentro de uma execução do agente",
            self.perfil.nome
        )))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Registro;

    #[test]
    fn delegar_so_aceita_os_bots_que_existem() {
        let bots = ["calc".to_string(), "revisor".to_string()];
        let mut r = Registro::novo();
        r.registrar(Interna::delegar_para(&bots)).unwrap();
        let p = r.perfil(DELEGAR).unwrap();
        assert!(p.descricao.contains("calc, revisor"), "{}", p.descricao);
        assert!(r
            .validar(DELEGAR, &json!({"tarefa": "x", "perfil": "revisor"}))
            .is_ok());
        let erro = r
            .validar(DELEGAR, &json!({"tarefa": "x", "perfil": "inventado"}))
            .unwrap_err()
            .to_string();
        assert!(erro.contains("calc") && erro.contains("revisor"), "{erro}");
        // Sem lista, qualquer nome passa (a referência das ferramentas).
        let mut r = Registro::novo();
        r.registrar(Interna::delegar()).unwrap();
        assert!(r
            .validar(DELEGAR, &json!({"tarefa": "x", "perfil": "inventado"}))
            .is_ok());
    }
}
