//! Módulo de afiação do plano: árvore de decisões, rodadas de perguntas,
//! plano autocontido e pedidos aos modelos. Tudo puro, sem rede.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Uma decisão individual na árvore de afiação.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Decisao {
    /// Identificador único da decisão.
    pub id: String,
    /// Título curto para exibição.
    pub titulo: String,
    /// Pergunta a ser respondida.
    pub pergunta: String,
    /// Resposta recomendada pelo modelo forte.
    pub recomendada: String,
    /// Resposta dada pelo usuário (se houver).
    #[serde(default)]
    pub resposta: Option<String>,
    /// IDs de decisões que precisam ser respondidas antes desta.
    #[serde(default)]
    pub depende_de: Vec<String>,
}

/// Árvore de decisões para afiar o plano.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ArvoreDecisoes {
    /// Lista ordenada de decisões.
    pub decisoes: Vec<Decisao>,
}

impl ArvoreDecisoes {
    /// Valida a integridade da árvore: ids únicos, dependências existentes,
    /// ausência de ciclos e campos obrigatórios preenchidos.
    pub fn validar(&self) -> Result<(), Vec<String>> {
        let mut erros = Vec::new();
        let mut ids_vistos = HashSet::new();
        let mapa_ids: HashMap<&str, usize> = self
            .decisoes
            .iter()
            .enumerate()
            .map(|(i, d)| (d.id.as_str(), i))
            .collect();

        for d in &self.decisoes {
            if d.id.trim().is_empty() {
                erros.push("ID de decisão não pode ser vazio".to_string());
            } else if !ids_vistos.insert(&d.id) {
                erros.push(format!("ID duplicado: {}", d.id));
            }
            if d.pergunta.trim().is_empty() {
                erros.push(format!("Pergunta vazia na decisão '{}'", d.id));
            }
            if d.recomendada.trim().is_empty() {
                erros.push(format!("Recomendação vazia na decisão '{}'", d.id));
            }
            for dep in &d.depende_de {
                if !mapa_ids.contains_key(dep.as_str()) {
                    erros.push(format!(
                        "Decisão '{}' depende de '{}' que não existe",
                        d.id, dep
                    ));
                }
            }
        }

        // Detecção de ciclos via DFS
        let n = self.decisoes.len();
        let mut cor = vec![0u8; n]; // 0=branco, 1=cinza, 2=preto
        let mut pilha_ciclo = Vec::new();

        fn dfs(
            idx: usize,
            mapa: &HashMap<&str, usize>,
            decisoes: &[Decisao],
            cor: &mut [u8],
            pilha: &mut Vec<usize>,
        ) -> Option<Vec<String>> {
            cor[idx] = 1;
            pilha.push(idx);
            for dep in &decisoes[idx].depende_de {
                if let Some(&viz) = mapa.get(dep.as_str()) {
                    if cor[viz] == 1 {
                        // Ciclo encontrado: extrai o ciclo da pilha
                        let pos = pilha.iter().position(|&x| x == viz).unwrap();
                        let ciclo_ids: Vec<String> = pilha[pos..]
                            .iter()
                            .map(|&i| decisoes[i].id.clone())
                            .chain(std::iter::once(decisoes[viz].id.clone()))
                            .collect();
                        return Some(ciclo_ids);
                    } else if cor[viz] == 0 {
                        if let Some(ciclo) = dfs(viz, mapa, decisoes, cor, pilha) {
                            return Some(ciclo);
                        }
                    }
                }
            }
            pilha.pop();
            cor[idx] = 2;
            None
        }

        for i in 0..n {
            if cor[i] == 0 {
                if let Some(ciclo) = dfs(i, &mapa_ids, &self.decisoes, &mut cor, &mut pilha_ciclo) {
                    erros.push(format!(
                        "Ciclo detectado envolvendo: {}",
                        ciclo.join(" -> ")
                    ));
                    break;
                }
            }
        }

        if erros.is_empty() {
            Ok(())
        } else {
            Err(erros)
        }
    }

    /// Retorna as decisões não respondidas cujas dependências já foram todas respondidas.
    pub fn fronteira(&self) -> Vec<&Decisao> {
        let respondidas: HashSet<&str> = self
            .decisoes
            .iter()
            .filter_map(|d| d.resposta.as_ref().map(|_| d.id.as_str()))
            .collect();

        self.decisoes
            .iter()
            .filter(|d| d.resposta.is_none())
            .filter(|d| {
                d.depende_de
                    .iter()
                    .all(|dep| respondidas.contains(dep.as_str()))
            })
            .collect()
    }

    /// Registra uma resposta para uma decisão na fronteira.
    pub fn responder(&mut self, id: &str, resposta: &str) -> Result<(), String> {
        let pos = self
            .decisoes
            .iter()
            .position(|d| d.id == id)
            .ok_or_else(|| format!("Decisão '{}' não encontrada", id))?;

        if self.decisoes[pos].resposta.is_some() {
            return Err(format!("Decisão '{}' já foi respondida", id));
        }

        let fronteira_ids: HashSet<&str> = self.fronteira().iter().map(|d| d.id.as_str()).collect();
        if !fronteira_ids.contains(id) {
            return Err(format!(
                "Decisão '{}' não está na fronteira atual (dependências pendentes)",
                id
            ));
        }

        let normalizada = resposta.trim().to_lowercase();
        let aceita_recomendacao = matches!(normalizada.as_str(), "sim" | "s" | "ok" | "yes");

        self.decisoes[pos].resposta = Some(if aceita_recomendacao {
            self.decisoes[pos].recomendada.clone()
        } else {
            resposta.to_string()
        });

        Ok(())
    }

    /// Verdadeiro se todas as decisões têm resposta.
    pub fn decidida(&self) -> bool {
        self.decisoes.iter().all(|d| d.resposta.is_some())
    }
}

/// Uma rodada de perguntas ao usuário.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Rodada {
    /// Número sequencial da rodada.
    pub numero: u32,
    /// Perguntas desta rodada.
    pub perguntas: Vec<Pergunta>,
}

/// Uma pergunta dentro de uma rodada.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Pergunta {
    /// Número da pergunta na rodada (1-based).
    pub numero: usize,
    /// ID da decisão correspondente.
    pub id: String,
    /// Título da decisão.
    pub titulo: String,
    /// Texto da pergunta.
    pub texto: String,
    /// Resposta recomendada.
    pub recomendada: String,
}

/// Gera a próxima rodada com toda a fronteira atual.
pub fn proxima_rodada(arvore: &ArvoreDecisoes, numero: u32) -> Option<Rodada> {
    let fronteira = arvore.fronteira();
    if fronteira.is_empty() {
        return None;
    }
    let perguntas = fronteira
        .into_iter()
        .enumerate()
        .map(|(i, d)| Pergunta {
            numero: i + 1,
            id: d.id.clone(),
            titulo: d.titulo.clone(),
            texto: d.pergunta.clone(),
            recomendada: d.recomendada.clone(),
        })
        .collect();
    Some(Rodada { numero, perguntas })
}

/// Formata a rodada como texto legível em português.
pub fn texto_da_rodada(r: &Rodada) -> String {
    let mut s = String::new();
    for p in &r.perguntas {
        s.push_str(&format!(
            "{}. **{}**: {}\n   Recomendo: {}\n\n",
            p.numero, p.titulo, p.texto, p.recomendada
        ));
    }
    s.push_str("Responda com o número e a sua escolha, ou 'sim' para aceitar a recomendação.");
    s
}

/// Extrai respostas do texto do usuário para uma rodada.
pub fn ler_respostas(texto: &str, r: &Rodada) -> Vec<(String, String)> {
    let limpo = texto.trim();
    let minusculo = limpo.to_lowercase();

    // "sim" sozinho aceita todas as recomendações
    if minusculo == "sim" || minusculo == "sim para tudo" {
        return r
            .perguntas
            .iter()
            .map(|p| (p.id.clone(), p.recomendada.clone()))
            .collect();
    }

    let mut resultados = Vec::new();
    for linha in limpo.lines() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        // Tenta extrair número e resposta: "1: sim", "2 - usar SQLite", "3) não"
        let separadores = [':', '-', ')'];
        let mut encontrado = false;
        for sep in &separadores {
            if let Some(pos) = linha.find(*sep) {
                let num_str = linha[..pos].trim();
                let resp_str = linha[pos + 1..].trim();
                if let Ok(num) = num_str.parse::<usize>() {
                    if let Some(pergunta) = r.perguntas.iter().find(|p| p.numero == num) {
                        let resp_normalizada = resp_str.to_lowercase();
                        let resposta_final =
                            if matches!(resp_normalizada.as_str(), "sim" | "s" | "ok" | "yes") {
                                pergunta.recomendada.clone()
                            } else {
                                resp_str.to_string()
                            };
                        resultados.push((pergunta.id.clone(), resposta_final));
                        encontrado = true;
                        break;
                    }
                }
            }
        }
        // Se não encontrou separador válido, ignora a linha silenciosamente
        let _ = encontrado;
    }
    resultados
}

/// Critério de verificação executável para um passo.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Verificacao {
    /// Comando a executar.
    pub comando: String,
    /// Saída ou condição esperada.
    pub esperado: String,
}

/// Um passo do plano autocontido.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PassoPlano {
    /// Título descritivo do passo.
    pub titulo: String,
    /// Instruções detalhadas para execução.
    pub instrucoes: String,
    /// Arquivos envolvidos neste passo.
    #[serde(default)]
    pub arquivos: Vec<String>,
    /// Verificação obrigatória após execução.
    pub verificar: Option<Verificacao>,
}

/// Plano autocontido: contrato completo para o modelo barato executar.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlanoAutocontido {
    /// Objetivo claro do plano.
    pub objetivo: String,
    /// Contexto suficiente para execução independente.
    pub contexto: String,
    /// Decisões tomadas durante a afiação (id, resposta).
    pub decisoes: Vec<(String, String)>,
    /// Passos sequenciais de execução.
    pub passos: Vec<PassoPlano>,
    /// Critérios de conclusão verificáveis.
    pub pronto_quando: Vec<String>,
    /// Condições de parada imediata.
    pub parar_se: Vec<String>,
    /// Itens explicitamente fora do escopo.
    #[serde(default)]
    pub fora_do_escopo: Vec<String>,
}

/// Valida um plano autocontido e retorna todos os problemas encontrados.
pub fn validar_plano(p: &PlanoAutocontido) -> Vec<String> {
    let mut problemas = Vec::new();

    if p.objetivo.trim().is_empty() {
        problemas.push("Objetivo não pode ser vazio".to_string());
    }
    if p.contexto.trim().is_empty() {
        problemas.push("Contexto não pode ser vazio".to_string());
    } else if p.contexto.len() < 200 {
        problemas.push(
            "Contexto com menos de 200 caracteres: o executor não tem como perguntar, o contexto precisa bastar".to_string(),
        );
    }
    if p.passos.is_empty() {
        problemas.push("Plano deve ter pelo menos um passo".to_string());
    }
    if p.passos.len() > 30 {
        problemas.push("Plano não pode ter mais de 30 passos".to_string());
    }
    for passo in &p.passos {
        match &passo.verificar {
            None => problemas.push(format!(
                "Passo '{}' não tem verificação definida",
                passo.titulo
            )),
            Some(v) => {
                if v.comando.trim().is_empty() {
                    problemas.push(format!(
                        "Passo '{}' tem comando de verificação vazio",
                        passo.titulo
                    ));
                }
                if v.esperado.trim().is_empty() {
                    problemas.push(format!(
                        "Passo '{}' tem esperado de verificação vazio",
                        passo.titulo
                    ));
                }
            }
        }
    }
    if p.pronto_quando.is_empty() {
        problemas.push("pronto_quando não pode estar vazio".to_string());
    }
    if p.parar_se.is_empty() {
        problemas.push("parar_se não pode estar vazio".to_string());
    }

    let referencias_proibidas = [
        "como combinamos",
        "como falei",
        "acima",
        "conforme discutido",
    ];
    let contexto_lower = p.contexto.to_lowercase();
    for ref_proib in &referencias_proibidas {
        if contexto_lower.contains(ref_proib) {
            problemas.push(format!(
                "Contexto contém referência proibida à conversa: '{}'",
                ref_proib
            ));
        }
    }
    for passo in &p.passos {
        let instr_lower = passo.instrucoes.to_lowercase();
        for ref_proib in &referencias_proibidas {
            if instr_lower.contains(ref_proib) {
                problemas.push(format!(
                    "Instruções do passo '{}' contêm referência proibida à conversa: '{}'",
                    passo.titulo, ref_proib
                ));
            }
        }
    }

    problemas
}

/// Extrai um PlanoAutocontido de texto que pode conter markdown ou texto extra.
/// A árvore que o modelo forte devolveu (`{"decisoes": [...]}`, com ou sem texto em volta),
/// já validada.
pub fn ler_arvore(texto: &str) -> Result<ArvoreDecisoes, Vec<String>> {
    let ini = texto
        .find('{')
        .ok_or_else(|| vec!["a resposta não tem JSON".to_string()])?;
    let fim = texto
        .rfind('}')
        .ok_or_else(|| vec!["a resposta não tem JSON".to_string()])?;
    let a: ArvoreDecisoes = serde_json::from_str(texto.get(ini..=fim).unwrap_or_default())
        .map_err(|e| vec![format!("árvore inválida: {e}")])?;
    a.validar()?;
    Ok(a)
}

pub fn ler_plano(texto: &str) -> Result<PlanoAutocontido, String> {
    let primeiro = texto
        .find('{')
        .ok_or_else(|| "Nenhum JSON encontrado no texto".to_string())?;
    let ultimo = texto
        .rfind('}')
        .ok_or_else(|| "Fechamento de JSON não encontrado".to_string())?;
    if ultimo <= primeiro {
        return Err("JSON malformado: fechamento antes da abertura".to_string());
    }
    let json_str = &texto[primeiro..=ultimo];
    serde_json::from_str(json_str).map_err(|e| format!("Erro ao desserializar plano: {}", e))
}

/// Renderiza o plano como markdown estruturado.
pub fn plano_em_markdown(p: &PlanoAutocontido) -> String {
    let mut md = String::new();
    md.push_str("# Objetivo\n\n");
    md.push_str(&p.objetivo);
    md.push_str("\n\n# Contexto\n\n");
    md.push_str(&p.contexto);
    md.push_str("\n\n# Decisões\n\n");
    for (id, resp) in &p.decisoes {
        md.push_str(&format!("- **{}**: {}\n", id, resp));
    }
    md.push_str("\n# Passos\n\n");
    for (i, passo) in p.passos.iter().enumerate() {
        md.push_str(&format!(
            "## {}. {}\n\n{}\n\n",
            i + 1,
            passo.titulo,
            passo.instrucoes
        ));
        if !passo.arquivos.is_empty() {
            md.push_str("Arquivos:\n");
            for arq in &passo.arquivos {
                md.push_str(&format!("- `{}`\n", arq));
            }
            md.push('\n');
        }
        if let Some(v) = &passo.verificar {
            md.push_str(&format!("Verificar: `{}` → {}\n\n", v.comando, v.esperado));
        }
    }
    md.push_str("# Pronto quando\n\n");
    for crit in &p.pronto_quando {
        md.push_str(&format!("- {}\n", crit));
    }
    md.push_str("\n# Pare se\n\n");
    for cond in &p.parar_se {
        md.push_str(&format!("- {}\n", cond));
    }
    if !p.fora_do_escopo.is_empty() {
        md.push_str("\n# Fora do escopo\n\n");
        for item in &p.fora_do_escopo {
            md.push_str(&format!("- {}\n", item));
        }
    }
    md
}

/// Monta o pedido ao modelo forte para gerar a árvore de decisões.
pub fn pedido_arvore(objetivo: &str, contexto: &str) -> String {
    format!(
        "Você é um arquiteto de software sênior. Dado o objetivo e o contexto abaixo, \
produza uma árvore de decisões em JSON no formato exato {{\"decisoes\":[...]}}. \
Cada decisão deve ter: id (string única), titulo, pergunta, recomendada, depende_de (lista de ids). \
Inclua APENAS decisões que mudam o resultado final. Faça perguntas independentes quando possível. \
Sempre forneça uma resposta recomendada baseada nas melhores práticas.\n\n\
Objetivo: {}\n\nContexto: {}\n\n\
Responda SOMENTE com o JSON válido, sem texto adicional.",
        objetivo, contexto
    )
}

/// Monta o pedido ao modelo forte para gerar o plano autocontido.
pub fn pedido_plano(objetivo: &str, contexto: &str, arvore: &ArvoreDecisoes) -> String {
    let decisoes_json: Vec<(String, String)> = arvore
        .decisoes
        .iter()
        .filter_map(|d| d.resposta.as_ref().map(|r| (d.id.clone(), r.clone())))
        .collect();

    format!(
        "Você é um tech lead. Com base no objetivo, contexto e decisões já tomadas, \
produza um PlanoAutocontido em JSON. O plano será executado por um modelo mais simples \
que NÃO terá acesso a esta conversa. O contexto deve ser autossuficiente (mínimo 200 caracteres). \
Cada passo DEVE ter uma verificação executável (comando + esperado). \
Inclua pronto_quando, parar_se e fora_do_escopo.\n\n\
Objetivo: {}\n\nContexto: {}\n\nDecisões tomadas: {}\n\n\
Formato JSON exato:\n{{\n  \"objetivo\": \"...\",\n  \"contexto\": \"...\",\n  \
\"decisoes\": [[\"id\", \"resposta\"]],\n  \"passos\": [{{\"titulo\": \"...\", \
\"instrucoes\": \"...\", \"arquivos\": [], \"verificar\": {{\"comando\": \"...\", \
\"esperado\": \"...\"}}}}],\n  \"pronto_quando\": [...],\n  \"parar_se\": [...],\n  \
\"fora_do_escopo\": [...]\n}}\n\n\
Responda SOMENTE com o JSON válido.",
        objetivo,
        contexto,
        serde_json::to_string(&decisoes_json).unwrap_or_default()
    )
}

/// Monta o pedido ao modelo barato para executar o plano.
pub fn pedido_execucao(p: &PlanoAutocontido) -> String {
    let md = plano_em_markdown(p);
    let verificacoes: Vec<String> = p
        .passos
        .iter()
        .filter_map(|passo| {
            passo.verificar.as_ref().map(|v| {
                format!(
                    "- Passo '{}': rodar `{}` e confirmar que resulta em '{}'",
                    passo.titulo, v.comando, v.esperado
                )
            })
        })
        .collect();

    format!(
        "Você é um executor de planos. Siga EXATAMENTE o plano abaixo, passo a passo, na ordem.\n\n\
REGRAS DURAS:\n\
1. Rode a verificação de CADA passo antes de seguir. Só avance se o resultado bater com o esperado.\n\
2. Se qualquer condição de 'Pare se' acontecer, PARE IMEDIATAMENTE e relate o motivo.\n\
3. NÃO modifique arquivos que não estejam listados nos passos.\n\
4. Ao final, responda SOMENTE com JSON: {{\"passos\":[{{\"titulo\":\"...\",\"ok\":true/false,\"saida\":\"...\"}}],\"parou\":null|\"motivo\"}}\n\n\
VERIFICAÇÕES OBRIGATÓRIAS:\n{}\n\n\
PLANO:\n{}",
        verificacoes.join("\n"),
        md
    )
}

/// Monta o pedido ao modelo forte para revisar a execução como tech lead.
pub fn pedido_revisao(p: &PlanoAutocontido, diff: &str, relato: &str) -> String {
    let criterios = p
        .pronto_quando
        .iter()
        .map(|c| format!("- {}", c))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "Você é um tech lead revisando uma execução. Confira CADA critério de 'Pronto quando' \
listado abaixo contra o diff e o relato fornecidos.\n\n\
Critérios de pronto:\n{}\n\n\
Diff:\n```\n{}\n```\n\nRelato da execução:\n{}\n\n\
Responda SOMENTE com JSON: {{\"aprovado\": true/false, \"faltas\": [\"...\"]}}.\n\
Se algum critério não for atendido, aprovado deve ser false e faltas deve listar o que falta.",
        criterios, diff, relato
    )
}

/// Extrai o resultado de uma revisão do texto do modelo.
pub fn ler_revisao(texto: &str) -> Option<(bool, Vec<String>)> {
    let primeiro = texto.find('{')?;
    let ultimo = texto.rfind('}')?;
    if ultimo <= primeiro {
        return None;
    }
    let json_str = &texto[primeiro..=ultimo];
    #[derive(Deserialize)]
    struct RevisaoRaw {
        aprovado: bool,
        faltas: Vec<String>,
    }
    let raw: RevisaoRaw = serde_json::from_str(json_str).ok()?;
    Some((raw.aprovado, raw.faltas))
}

/// Valida se uma revisão é coerente com o plano.
pub fn revisao_valida(p: &PlanoAutocontido, aprovado: bool, faltas: &[String]) -> bool {
    // Não pode aprovar se não há critérios de pronto definidos
    if aprovado && p.pronto_quando.is_empty() {
        return false;
    }
    // Se reprovou, deve haver faltas listadas
    if !aprovado && faltas.is_empty() {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arvore_simples() -> ArvoreDecisoes {
        ArvoreDecisoes {
            decisoes: vec![
                Decisao {
                    id: "db".into(),
                    titulo: "Banco de dados".into(),
                    pergunta: "Usar PostgreSQL?".into(),
                    recomendada: "sim".into(),
                    resposta: None,
                    depende_de: vec![],
                },
                Decisao {
                    id: "cache".into(),
                    titulo: "Cache".into(),
                    pergunta: "Adicionar Redis?".into(),
                    recomendada: "não".into(),
                    resposta: None,
                    depende_de: vec!["db".into()],
                },
            ],
        }
    }

    #[test]
    fn ler_arvore_aceita_texto_em_volta_e_valida() {
        let t = "Segue:\n```json\n{\"decisoes\":[{\"id\":\"a\",\"titulo\":\"Banco\",\"pergunta\":\"Qual?\",\"recomendada\":\"SQLite\"}]}\n```";
        let a = ler_arvore(t).unwrap();
        assert_eq!(a.fronteira().len(), 1);
        assert!(ler_arvore("{\"decisoes\":[{\"id\":\"a\",\"titulo\":\"x\",\"pergunta\":\"?\",\"recomendada\":\"y\",\"depende_de\":[\"b\"]}]}").is_err());
    }

    #[test]
    fn fronteira_vazia_quando_tudo_decidido() {
        let mut arvore = arvore_simples();
        arvore.responder("db", "sim").unwrap();
        arvore.responder("cache", "não").unwrap();
        assert!(arvore.fronteira().is_empty());
        assert!(arvore.decidida());
    }

    #[test]
    fn fronteira_respeita_dependencias() {
        let mut arvore = arvore_simples();
        let f = arvore.fronteira();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].id, "db");

        arvore.responder("db", "sim").unwrap();
        let f2 = arvore.fronteira();
        assert_eq!(f2.len(), 1);
        assert_eq!(f2[0].id, "cache");
    }

    #[test]
    fn round_pergunta_toda_fronteira() {
        let arvore = ArvoreDecisoes {
            decisoes: vec![
                Decisao {
                    id: "a".into(),
                    titulo: "A".into(),
                    pergunta: "Pergunta A?".into(),
                    recomendada: "sim".into(),
                    resposta: None,
                    depende_de: vec![],
                },
                Decisao {
                    id: "b".into(),
                    titulo: "B".into(),
                    pergunta: "Pergunta B?".into(),
                    recomendada: "não".into(),
                    resposta: None,
                    depende_de: vec![],
                },
                Decisao {
                    id: "c".into(),
                    titulo: "C".into(),
                    pergunta: "Pergunta C?".into(),
                    recomendada: "talvez".into(),
                    resposta: None,
                    depende_de: vec![],
                },
            ],
        };
        let rodada = proxima_rodada(&arvore, 1).unwrap();
        assert_eq!(rodada.perguntas.len(), 3);
        assert_eq!(rodada.perguntas[0].numero, 1);
        assert_eq!(rodada.perguntas[1].numero, 2);
        assert_eq!(rodada.perguntas[2].numero, 3);
    }

    #[test]
    fn sim_aceita_recomendacao() {
        let mut arvore = arvore_simples();
        arvore.responder("db", "SIM").unwrap();
        assert_eq!(arvore.decisoes[0].resposta.as_deref(), Some("sim"));

        let mut arvore2 = arvore_simples();
        arvore2.responder("db", " ok ").unwrap();
        assert_eq!(arvore2.decisoes[0].resposta.as_deref(), Some("sim"));
    }

    #[test]
    fn ler_respostas_varios_formatos() {
        let arvore = ArvoreDecisoes {
            decisoes: vec![
                Decisao {
                    id: "x".into(),
                    titulo: "X".into(),
                    pergunta: "?".into(),
                    recomendada: "rec_x".into(),
                    resposta: None,
                    depende_de: vec![],
                },
                Decisao {
                    id: "y".into(),
                    titulo: "Y".into(),
                    pergunta: "?".into(),
                    recomendada: "rec_y".into(),
                    resposta: None,
                    depende_de: vec![],
                },
            ],
        };
        let rodada = proxima_rodada(&arvore, 1).unwrap();

        let respostas = ler_respostas("1: sim\n2 - usar SQLite", &rodada);
        assert_eq!(respostas.len(), 2);
        assert_eq!(respostas[0], ("x".to_string(), "rec_x".to_string()));
        assert_eq!(respostas[1], ("y".to_string(), "usar SQLite".to_string()));

        // "sim" sozinho aceita tudo
        let respostas_sim = ler_respostas("sim", &rodada);
        assert_eq!(respostas_sim.len(), 2);
        assert_eq!(respostas_sim[0].1, "rec_x");
        assert_eq!(respostas_sim[1].1, "rec_y");
    }

    #[test]
    fn validar_acha_ciclo() {
        let arvore = ArvoreDecisoes {
            decisoes: vec![
                Decisao {
                    id: "a".into(),
                    titulo: "A".into(),
                    pergunta: "?".into(),
                    recomendada: "sim".into(),
                    resposta: None,
                    depende_de: vec!["b".into()],
                },
                Decisao {
                    id: "b".into(),
                    titulo: "B".into(),
                    pergunta: "?".into(),
                    recomendada: "sim".into(),
                    resposta: None,
                    depende_de: vec!["a".into()],
                },
            ],
        };
        let err = arvore.validar().unwrap_err();
        assert!(err.iter().any(|e| e.contains("Ciclo")));
    }

    #[test]
    fn validar_acha_dependencia_inexistente() {
        let arvore = ArvoreDecisoes {
            decisoes: vec![Decisao {
                id: "a".into(),
                titulo: "A".into(),
                pergunta: "?".into(),
                recomendada: "sim".into(),
                resposta: None,
                depende_de: vec!["fantasma".into()],
            }],
        };
        let err = arvore.validar().unwrap_err();
        assert!(err.iter().any(|e| e.contains("fantasma")));
    }

    #[test]
    fn plano_autocontido_tem_verify() {
        let plano = PlanoAutocontido {
            objetivo: "Teste".into(),
            contexto: "Contexto suficientemente longo para passar na validação de duzentos caracteres. Precisamos garantir que este texto tenha pelo menos duzentos caracteres para que a validação não reclame do tamanho mínimo necessário.".into(),
            decisoes: vec![],
            passos: vec![PassoPlano {
                titulo: "Criar arquivo".into(),
                instrucoes: "Crie o arquivo main.rs".into(),
                arquivos: vec!["main.rs".into()],
                verificar: None,
            }],
            pronto_quando: vec!["Arquivo existe".into()],
            parar_se: vec!["Erro de compilação".into()],
            fora_do_escopo: vec![],
        };
        let problemas = validar_plano(&plano);
        assert!(problemas
            .iter()
            .any(|p| p.contains("Criar arquivo") && p.contains("verificação")));
    }

    #[test]
    fn plano_recusa_referencia_a_conversa() {
        let plano = PlanoAutocontido {
            objetivo: "Teste".into(),
            contexto: "Como combinamos anteriormente, este contexto tem mais de duzentos caracteres para satisfazer a regra de tamanho mínimo. O restante é preenchimento para atingir o limite exigido pela validação.".into(),
            decisoes: vec![],
            passos: vec![PassoPlano {
                titulo: "Passo".into(),
                instrucoes: "Faça conforme discutido acima".into(),
                arquivos: vec![],
                verificar: Some(Verificacao {
                    comando: "echo ok".into(),
                    esperado: "ok".into(),
                }),
            }],
            pronto_quando: vec!["Feito".into()],
            parar_se: vec!["Erro".into()],
            fora_do_escopo: vec![],
        };
        let problemas = validar_plano(&plano);
        assert!(problemas.iter().any(|p| p.contains("como combinamos")));
        assert!(problemas.iter().any(|p| p.contains("conforme discutido")));
    }

    #[test]
    fn ler_plano_com_texto_em_volta() {
        let texto = r#"
Aqui está o plano solicitado:

```json
{"objetivo":"Teste","contexto":"Contexto com mais de duzentos caracteres para passar na validação mínima de tamanho. Este texto precisa ser longo o suficiente para atender ao requisito de duzentos caracteres imposto pela função de validação.","decisoes":[],"passos":[{"titulo":"P","instrucoes":"I","arquivos":[],"verificar":{"comando":"echo","esperado":"ok"}}],"pronto_quando":["Ok"],"parar_se":["Erro"],"fora_do_escopo":[]}
```

Espero que ajude!
"#;
        let plano = ler_plano(texto).unwrap();
        assert_eq!(plano.objetivo, "Teste");
        assert_eq!(plano.passos.len(), 1);
    }

    #[test]
    fn advisor_recusa_diff_sem_done_criteria() {
        let plano = PlanoAutocontido {
            objetivo: "Teste".into(),
            contexto: "Contexto válido com mais de duzentos caracteres para satisfazer a regra de tamanho mínimo da validação. Preenchimento adicional para garantir que o comprimento seja suficiente.".into(),
            decisoes: vec![],
            passos: vec![],
            pronto_quando: vec![],
            parar_se: vec!["Erro".into()],
            fora_do_escopo: vec![],
        };
        // Aprovado=true mas sem pronto_quando → inválido
        assert!(!revisao_valida(&plano, true, &[]));
        // Reprovado sem faltas → inválido
        assert!(!revisao_valida(&plano, false, &[]));
    }

    #[test]
    fn pedidos_citam_as_regras() {
        let plano = PlanoAutocontido {
            objetivo: "Implementar login".into(),
            contexto: "Contexto detalhado com mais de duzentos caracteres para validação. Descreve o sistema de autenticação, tokens JWT, refresh tokens e integração com o banco de dados PostgreSQL existente.".into(),
            decisoes: vec![("auth".into(), "JWT".into())],
            passos: vec![PassoPlano {
                titulo: "Criar endpoint".into(),
                instrucoes: "Implemente POST /login".into(),
                arquivos: vec!["src/routes/login.rs".into()],
                verificar: Some(Verificacao {
                    comando: "cargo test login".into(),
                    esperado: "test result: ok".into(),
                }),
            }],
            pronto_quando: vec!["Endpoint responde 200".into()],
            parar_se: vec!["Falha no teste".into()],
            fora_do_escopo: vec![],
        };

        let exec = pedido_execucao(&plano);
        assert!(exec.contains("cargo test login"));
        assert!(exec.contains("test result: ok"));
        assert!(exec.contains("Pare se"));
        assert!(exec.contains("Falha no teste"));
        assert!(exec.contains("NÃO modifique arquivos"));
    }
}
