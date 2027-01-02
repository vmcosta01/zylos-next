//! Turnos dobráveis e grafo de trabalho (F56.4, ideia do XMU Self-Context): o próprio modelo
//! dobra resultados antigos numa linha e desdobra sem perda, e anota objetivo, achados,
//! hipóteses e pendências num grafo pequeno que atravessa a compactação. Cada mecanismo
//! desliga sozinho (`ZYLOS_DOBRAS=0`, `ZYLOS_GRAFO_TRABALHO=0`) para medir em A/B.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, Parte};

/// Limite maximo de caracteres para o resumo da dobra.
pub const MAX_RESUMO: usize = 300;
/// Limite maximo de ids por dobra.
pub const MAX_IDS: usize = 50;
/// Limite maximo de dobras armazenadas.
pub const MAX_DOBRAS: usize = 100;
/// As ultimas mensagens da conversa nunca dobram (o passo em curso).
pub const PROTEGIDAS: usize = 2;
/// Prefixo usado para identificar texto ja dobrado.
pub const PREFIXO: &str = "[dobrado ";
/// Máximo de caracteres do trecho que `contexto.desdobrar` com `buscar` devolve.
pub const MAX_TRECHO: usize = 2_000;
/// Máximo de caracteres da linha de fatos que fica à vista num resultado encurtado.
pub const MAX_FATOS: usize = 400;
/// Voltas do assistente, contando a que pediu o desdobrar, que um resultado desdobrado fica
/// inteiro: depois das duas seguintes ele pode encolher de novo.
pub const VOLTAS_ABERTO: usize = 3;

/// Papel da mensagem original guardada na dobra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Resultado,
    Assistente,
}

/// Representa uma mensagem original antes de ser dobrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Original {
    pub id_chamada: String,
    pub papel: Papel,
    pub partes: Vec<Parte>,
}

/// Uma dobra contendo um resumo e as mensagens originais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dobra {
    pub chave: String,
    pub resumo: String,
    pub originais: Vec<Original>,
}

/// Colecao de todas as dobras ativas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Dobras {
    #[serde(default)]
    pub itens: Vec<Dobra>,
    #[serde(default)]
    pub proxima: u32,
    /// Resultados que o modelo desdobrou (ids das chamadas): ficam inteiros até o fim da
    /// execução; o encurtamento automático não volta a mexer neles, senão o texto
    /// desdobrado encolhia de novo na volta seguinte (e virava d2, d3...).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abertos: Vec<String>,
    /// Quando cada aberto foi desdobrado (id, voltas do assistente naquela hora): depois de
    /// `VOLTAS_ABERTO` voltas ele pode encolher de novo. Aberto sem registro fica até o fim.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abertos_desde: Vec<(String, usize)>,
}

/// Quantas falas do assistente há na conversa.
fn voltas(msgs: &[Mensagem]) -> usize {
    msgs.iter()
        .filter(|m| matches!(m, Mensagem::Assistente { .. }))
        .count()
}

/// Tipo de no no grafo de trabalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoNo {
    Objetivo,
    Achado,
    Hipotese,
    Pendencia,
}

/// Estado de um no no grafo de trabalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EstadoNo {
    Aberto,
    Confirmado,
    Descartado,
    Feito,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct No {
    pub id: String,
    pub tipo: TipoNo,
    pub texto: String,
    pub estado: EstadoNo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liga_a: Option<String>,
}

/// Grafo de trabalho que acompanha a sessao do agente.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GrafoTrabalho {
    #[serde(default)]
    pub nos: Vec<No>,
    #[serde(default)]
    pub proximo: u32,
}

/// Limite maximo de nos no grafo.
pub const MAX_NOS: usize = 40;
/// Limite maximo de caracteres para o texto de um no.
pub const MAX_TEXTO_NO: usize = 300;
/// Limite maximo de bytes para o bloco de texto do grafo.
pub const MAX_BLOCO: usize = 2048;

/// Gera o marcador completo de uma dobra.
pub fn marcador(chave: &str, resumo: &str) -> String {
    format!(
        "[dobrado {}: {} | contexto.desdobrar chave={} devolve o texto exato]",
        chave, resumo, chave
    )
}

/// Aceita a chave como o modelo costuma escrever: "d3", "D3", "3", "[dobrado d3]",
/// "dobrado d3: ..."; devolve "d3". Sem número, devolve o texto como veio.
pub fn chave_normalizada(bruta: &str) -> String {
    let t = bruta.trim().to_lowercase();
    let depois = t
        .strip_prefix("[dobrado ")
        .or_else(|| t.strip_prefix("dobrado "))
        .unwrap_or(&t);
    let depois = depois.strip_prefix('d').unwrap_or(depois);
    let num: String = depois.chars().take_while(char::is_ascii_digit).collect();
    if num.is_empty() {
        bruta.trim().to_string()
    } else {
        format!("d{num}")
    }
}

/// O texto é um marcador de dobra (`[dobrado d<n>:` ou `[dobrado d<n>]`)? Uma saída de
/// ferramenta que só começa com "[dobrado " não conta.
pub fn e_dobrado(texto: &str) -> bool {
    let Some(resto) = texto.strip_prefix("[dobrado d") else {
        return false;
    };
    let digitos = resto.chars().take_while(char::is_ascii_digit).count();
    digitos > 0 && matches!(resto[digitos..].chars().next(), Some(':' | ']'))
}

/// Gera o marcador curto de uma dobra.
pub fn marcador_curto(chave: &str) -> String {
    format!("[dobrado {}]", chave)
}

/// Conta os caracteres de texto (Texto + Raciocinio) em uma fatia de mensagens.
fn contar_chars(msgs: &[Mensagem]) -> usize {
    let mut total = 0usize;
    for msg in msgs {
        let partes = match msg {
            Mensagem::Usuario { partes } => partes,
            Mensagem::Assistente { partes, .. } => partes,
            Mensagem::ResultadoFerramenta { partes, .. } => partes,
        };
        for p in partes {
            match p {
                Parte::Texto { texto } => total += texto.chars().count(),
                Parte::Raciocinio { texto, .. } => total += texto.chars().count(),
                _ => {}
            }
        }
    }
    total
}

impl Dobras {
    /// Dobra mensagens antigas substituindo seu conteudo por marcadores.
    pub fn dobrar(
        &mut self,
        msgs: &mut [Mensagem],
        ids: &[String],
        resumo: &str,
    ) -> Result<String, String> {
        // 1. Validar resumo
        let resumo_limpo = resumo.trim().replace(['\n', '\r'], " ");
        if resumo_limpo.is_empty() {
            return Err("resumo vazio".into());
        }
        let chars_resumo = resumo_limpo.chars().count();
        if chars_resumo > MAX_RESUMO {
            return Err(format!(
                "resumo com {} caracteres excede o limite de {}",
                chars_resumo, MAX_RESUMO
            ));
        }

        // 2. Validar ids
        if ids.is_empty() {
            return Err("lista de ids vazia".into());
        }
        if ids.len() > MAX_IDS {
            return Err(format!("mais de {} ids", MAX_IDS));
        }
        let mut vistos = std::collections::HashSet::new();
        if let Some(repetido) = ids.iter().find(|id| !vistos.insert(id.as_str())) {
            return Err(format!("id repetido: {repetido}"));
        }
        if self.itens.len() >= MAX_DOBRAS {
            return Err("desdobre ou siga sem dobrar".into());
        }

        // 3. Validar tudo antes de mexer (atomico)
        let limite = msgs.len().saturating_sub(PROTEGIDAS);
        for id in ids {
            let mut achou = false;
            for m in &msgs[..limite] {
                if let Mensagem::ResultadoFerramenta {
                    id_chamada, partes, ..
                } = m
                {
                    if id_chamada == id {
                        achou = true;
                        for p in partes {
                            if let Parte::Texto { texto } = p {
                                if e_dobrado(texto) {
                                    return Err(format!("resultado {} já está dobrado", id));
                                }
                            }
                        }
                        break;
                    }
                }
            }
            if !achou {
                return Err(format!(
                    "id {} não existe ou é do passo atual (que não dobra)",
                    id
                ));
            }
        }

        let antes = contar_chars(msgs);

        // 4. Gerar chave
        let chave = format!("d{}", self.proxima + 1);
        self.proxima += 1;

        let mut originais = Vec::new();

        // 5. Processar resultados
        for (ordem, id) in ids.iter().enumerate() {
            for m in msgs[..limite].iter_mut() {
                if let Mensagem::ResultadoFerramenta {
                    id_chamada, partes, ..
                } = m
                {
                    if id_chamada == id {
                        originais.push(Original {
                            id_chamada: id.clone(),
                            papel: Papel::Resultado,
                            partes: partes.clone(),
                        });
                        let marca = if ordem == 0 {
                            marcador(&chave, &resumo_limpo)
                        } else {
                            marcador_curto(&chave)
                        };
                        *partes = vec![Parte::texto(marca)];
                        break;
                    }
                }
            }
        }

        // 6. Processar assistentes
        for m in msgs[..limite].iter_mut() {
            let deve_dobrar = if let Mensagem::Assistente { chamadas, partes } = &*m {
                if chamadas.is_empty() {
                    false
                } else {
                    let todas_em_ids = chamadas.iter().all(|c| ids.contains(&c.id));
                    let tem_texto_valido = partes.iter().any(|p| {
                        if let Parte::Texto { texto } = p {
                            !texto.is_empty() && !e_dobrado(texto)
                        } else {
                            false
                        }
                    });
                    todas_em_ids && tem_texto_valido
                }
            } else {
                false
            };

            if deve_dobrar {
                if let Mensagem::Assistente { chamadas, partes } = m {
                    let primeiro_id = chamadas[0].id.clone();
                    originais.push(Original {
                        id_chamada: primeiro_id,
                        papel: Papel::Assistente,
                        partes: partes.clone(),
                    });
                    let mut novas_partes: Vec<Parte> = partes
                        .iter()
                        .filter(|p| matches!(p, Parte::Raciocinio { .. }))
                        .cloned()
                        .collect();
                    novas_partes.push(Parte::texto(marcador_curto(&chave)));
                    *partes = novas_partes;
                }
            }
        }

        // 7. Empilhar dobra e devolver resumo
        let n = originais.len();
        self.itens.push(Dobra {
            chave: chave.clone(),
            resumo: resumo_limpo,
            originais,
        });

        let depois = contar_chars(msgs);
        Ok(format!(
            "Dobrado {}: {} mensagens, {} → {} caracteres.",
            chave, n, antes, depois
        ))
    }

    /// Posição da dobra `chave` (já normalizada), ou o erro que lista as chaves desta execução.
    fn posicao(&self, chave: &str) -> Result<usize, String> {
        self.itens
            .iter()
            .position(|d| d.chave == chave)
            .ok_or_else(|| {
                let chaves: Vec<&str> = self
                    .itens
                    .iter()
                    .take(5)
                    .map(|d| d.chave.as_str())
                    .collect();
                format!(
                    "chave desconhecida: {chave}. Chaves desta execução: {chaves:?}. Dobra que veio de \
                     outra execução (histórico) não tem o original aqui: peça o dado de novo."
                )
            })
    }

    /// Só as linhas de uma dobra que têm `termo` (sem diferenciar maiúsculas), com uma
    /// linha antes e uma depois; a dobra continua dobrada.
    pub fn trecho(&self, chave: &str, termo: &str) -> Result<String, String> {
        let chave = chave_normalizada(chave);
        let pos = self.posicao(&chave)?;
        let termo = termo.trim();
        if termo.is_empty() {
            return Err("buscar vazio: tire o buscar para desdobrar inteiro".into());
        }
        let texto: Vec<&str> = self.itens[pos]
            .originais
            .iter()
            .flat_map(|o| &o.partes)
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect();
        let texto = texto.join("\n");
        let linhas: Vec<&str> = texto.lines().collect();
        let procura = termo.to_lowercase();
        let mut mostrar = vec![false; linhas.len()];
        for (i, l) in linhas.iter().enumerate() {
            if l.to_lowercase().contains(&procura) {
                let fim = (i + 2).min(linhas.len());
                mostrar[i.saturating_sub(1)..fim].fill(true);
            }
        }
        if !mostrar.contains(&true) {
            return Err(format!(
                "nada com \"{termo}\" em {chave}; desdobre sem buscar para ver tudo"
            ));
        }
        let mut corpo = String::new();
        let mut anterior = None;
        for (i, l) in linhas.iter().enumerate().filter(|(i, _)| mostrar[*i]) {
            if anterior.is_some_and(|a: usize| a + 1 != i) {
                corpo.push_str("…\n");
            }
            corpo.push_str(l);
            corpo.push('\n');
            anterior = Some(i);
        }
        if corpo.chars().count() > MAX_TRECHO {
            corpo = corpo.chars().take(MAX_TRECHO).collect::<String>() + "…";
        }
        Ok(format!(
            "Trecho de {chave} com \"{termo}\" (a dobra continua dobrada):\n{corpo}"
        ))
    }

    /// Os resultados desta dobra saíram da vista no recomeço?
    fn fora_da_vista(&self, e: &crate::Execucao, chave: &str) -> bool {
        self.originais(&chave_normalizada(chave)).is_some_and(|d| {
            let mut ids = d.originais.iter().map(|o| &o.id_chamada);
            ids.all(|id| crate::recomeco::saiu(e, id))
        })
    }

    /// O texto exato de uma dobra, que continua dobrada.
    fn inteiro(&self, chave: &str) -> Result<String, String> {
        let chave = chave_normalizada(chave);
        let dobra = &self.itens[self.posicao(&chave)?];
        let partes = dobra.originais.iter().flat_map(|o| &o.partes);
        let textos: Vec<&str> = partes
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect();
        Ok(format!("Texto exato de {chave}:\n{}", textos.join("\n")))
    }

    /// Tira de `abertos` o que foi desdobrado há `VOLTAS_ABERTO` voltas ou mais, para o
    /// encurtamento poder dobrar de novo. Devolve quantos saíram.
    pub fn liberar_abertos(&mut self, msgs: &[Mensagem]) -> usize {
        let agora = voltas(msgs);
        let vencidos: Vec<String> = self
            .abertos_desde
            .iter()
            .filter(|(_, desde)| desde + VOLTAS_ABERTO <= agora)
            .map(|(id, _)| id.clone())
            .collect();
        self.abertos.retain(|a| !vencidos.contains(a));
        self.abertos_desde.retain(|(id, _)| !vencidos.contains(id));
        vencidos.len()
    }

    /// Restaura as mensagens originais de uma dobra.
    pub fn desdobrar(&mut self, msgs: &mut [Mensagem], chave: &str) -> Result<String, String> {
        let chave = &chave_normalizada(chave);
        let agora = voltas(msgs);
        let pos = self.posicao(chave)?;
        let dobra = self.itens[pos].clone();
        let marcas = [format!("[dobrado {chave}:"), format!("[dobrado {chave}]")];
        let mut restauradas = 0usize;
        let mut fora = Vec::new();

        for original in &dobra.originais {
            let mut achou = false;
            match original.papel {
                Papel::Resultado => {
                    for msg in msgs.iter_mut() {
                        if let Mensagem::ResultadoFerramenta {
                            id_chamada,
                            partes,
                            erro: _,
                        } = msg
                        {
                            if id_chamada == &original.id_chamada {
                                let contem = partes.iter().any(|p| {
                                    if let Parte::Texto { texto } = p {
                                        marcas.iter().any(|m| texto.contains(m.as_str()))
                                    } else {
                                        false
                                    }
                                });
                                if contem {
                                    *partes = original.partes.clone();
                                    achou = true;
                                    restauradas += 1;
                                    if !self.abertos.contains(&original.id_chamada) {
                                        self.abertos.push(original.id_chamada.clone());
                                    }
                                    self.abertos_desde
                                        .retain(|(id, _)| id != &original.id_chamada);
                                    self.abertos_desde
                                        .push((original.id_chamada.clone(), agora));
                                    break;
                                }
                            }
                        }
                    }
                }
                Papel::Assistente => {
                    for msg in msgs.iter_mut() {
                        if let Mensagem::Assistente { chamadas, partes } = msg {
                            if let Some(primeira) = chamadas.first() {
                                if primeira.id == original.id_chamada {
                                    let contem = partes.iter().any(|p| {
                                        if let Parte::Texto { texto } = p {
                                            marcas.iter().any(|m| texto.contains(m.as_str()))
                                        } else {
                                            false
                                        }
                                    });
                                    if contem {
                                        *partes = original.partes.clone();
                                        achou = true;
                                        restauradas += 1;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !achou {
                let mut textos = Vec::new();
                for p in &original.partes {
                    if let Parte::Texto { texto } = p {
                        textos.push(texto.as_str());
                    }
                }
                if !textos.is_empty() {
                    fora.push(textos.join("\n"));
                }
            }
        }

        self.itens.remove(pos);

        let mut resultado = format!(
            "Desdobrado {}: {} mensagens restauradas.",
            chave, restauradas
        );
        if !fora.is_empty() {
            resultado.push_str("\nTrechos que já saíram da conversa (texto exato):\n");
            resultado.push_str(&fora.join("\n---\n"));
        }
        Ok(resultado)
    }

    /// Guarda o original de um resultado que a compactação vai tirar da conversa e devolve o
    /// marcador para pôr no lugar (o desdobrar devolve o texto inteiro). `None` se já há
    /// dobras demais.
    pub fn guardar_resultado(&mut self, id_chamada: &str, partes: Vec<Parte>) -> Option<String> {
        if self.itens.len() >= MAX_DOBRAS {
            return None;
        }
        self.proxima += 1;
        let chave = format!("d{}", self.proxima);
        self.abertos.retain(|a| a != id_chamada);
        self.abertos_desde.retain(|(id, _)| id != id_chamada);
        self.itens.push(Dobra {
            chave: chave.clone(),
            resumo: RESUMO_COMPACTADO.into(),
            originais: vec![Original {
                id_chamada: id_chamada.into(),
                papel: Papel::Resultado,
                partes,
            }],
        });
        Some(marcador(&chave, RESUMO_COMPACTADO))
    }

    // peça solta: usada pelo exemplo `21_compactacao_dura`, que roda a medição
    /// Conversa com todas as dobras abertas: para levar as mensagens desta execução como
    /// histórico de outra (as dobras não vão junto, então os marcadores ficariam órfãos).
    pub fn conversa_desdobrada(&self, msgs: &[Mensagem]) -> Vec<Mensagem> {
        let mut copia = self.clone();
        let mut saida = msgs.to_vec();
        let chaves: Vec<String> = copia.itens.iter().rev().map(|d| d.chave.clone()).collect();
        for c in chaves {
            let _ = copia.desdobrar(&mut saida, &c);
        }
        saida
    }

    /// Retorna referencia para a dobra com a chave informada.
    pub fn originais(&self, chave: &str) -> Option<&Dobra> {
        self.itens.iter().find(|d| d.chave == chave)
    }

    /// O resultado como era antes de o próprio zylos o dobrar ou encurtar, se `partes` é
    /// exatamente o que uma das dobras desta chamada deixou no lugar.
    pub fn original_do_resultado(&self, id_chamada: &str, partes: &[Parte]) -> Option<&[Parte]> {
        self.itens.iter().find_map(|d| {
            let o = d
                .originais
                .iter()
                .find(|o| o.papel == Papel::Resultado && o.id_chamada == id_chamada)?;
            let dobrado = matches!(partes, [Parte::Texto { texto }]
                if *texto == marcador(&d.chave, &d.resumo) || *texto == marcador_curto(&d.chave));
            let encurtado = || {
                partes.len() == o.partes.len()
                    && partes.iter().zip(&o.partes).all(|(p, orig)| {
                        p == orig || matches!((p, orig), (Parte::Texto { texto }, Parte::Texto { texto: orig })
                            if [true, false].iter().any(|fatos|
                                encurtado_com_marca(orig, &d.chave, *fatos).as_ref() == Some(texto)))
                    })
            };
            (dobrado || encurtado()).then_some(o.partes.as_slice())
        })
    }

    /// Verifica se nao ha dobras.
    pub fn vazio(&self) -> bool {
        self.itens.is_empty()
    }
}

/// Converte string para TipoNo.
fn parse_tipo(s: &str) -> Result<TipoNo, String> {
    match s {
        "objetivo" => Ok(TipoNo::Objetivo),
        "achado" => Ok(TipoNo::Achado),
        "hipotese" => Ok(TipoNo::Hipotese),
        "pendencia" => Ok(TipoNo::Pendencia),
        _ => Err(format!(
            "tipo inválido '{}'. válidos: objetivo, achado, hipotese, pendencia",
            s
        )),
    }
}

/// Converte string para EstadoNo.
fn parse_estado(s: &str) -> Result<EstadoNo, String> {
    match s {
        "aberto" => Ok(EstadoNo::Aberto),
        "confirmado" => Ok(EstadoNo::Confirmado),
        "descartado" => Ok(EstadoNo::Descartado),
        "feito" => Ok(EstadoNo::Feito),
        _ => Err(format!(
            "estado inválido '{}'. válidos: aberto, confirmado, descartado, feito",
            s
        )),
    }
}

/// Nome minusculo do tipo de no.
fn nome_tipo(t: TipoNo) -> &'static str {
    match t {
        TipoNo::Objetivo => "objetivo",
        TipoNo::Achado => "achado",
        TipoNo::Hipotese => "hipotese",
        TipoNo::Pendencia => "pendencia",
    }
}

/// Nome minusculo do estado do no.
fn nome_estado(e: EstadoNo) -> &'static str {
    match e {
        EstadoNo::Aberto => "aberto",
        EstadoNo::Confirmado => "confirmado",
        EstadoNo::Descartado => "descartado",
        EstadoNo::Feito => "feito",
    }
}

impl GrafoTrabalho {
    /// Cria ou atualiza um no no grafo de trabalho.
    pub fn anotar(&mut self, args: &serde_json::Value) -> Result<String, String> {
        let id_opt = args.get("id").and_then(|v| v.as_str());

        if let Some(id) = id_opt {
            let pos = self
                .nos
                .iter()
                .position(|n| n.id == id)
                .ok_or_else(|| format!("nó {} não existe", id))?;

            if let Some(texto) = args.get("texto").and_then(|v| v.as_str()) {
                let limpo = texto.trim().replace('\n', " ");
                if limpo.is_empty() {
                    return Err("texto vazio".into());
                }
                if limpo.chars().count() > MAX_TEXTO_NO {
                    return Err(format!("texto excede {} caracteres", MAX_TEXTO_NO));
                }
                self.nos[pos].texto = limpo;
            }

            if let Some(estado) = args.get("estado").and_then(|v| v.as_str()) {
                self.nos[pos].estado = parse_estado(estado)?;
            }

            if let Some(liga) = args.get("liga_a").and_then(|v| v.as_str()) {
                if liga == id {
                    return Err("liga_a não pode apontar para o próprio nó".into());
                }
                if !self.nos.iter().any(|n| n.id == liga) {
                    return Err(format!("liga_a aponta para no inexistente: {}", liga));
                }
                self.nos[pos].liga_a = Some(liga.to_string());
            }
        } else {
            let tipo_str = args
                .get("tipo")
                .and_then(|v| v.as_str())
                .ok_or("tipo é obrigatório para um nó novo")?;
            let texto_str = args
                .get("texto")
                .and_then(|v| v.as_str())
                .ok_or("texto é obrigatório para um nó novo")?;

            let tipo = parse_tipo(tipo_str)?;
            let texto = texto_str.trim().replace('\n', " ");
            if texto.is_empty() {
                return Err("texto vazio".into());
            }
            if texto.chars().count() > MAX_TEXTO_NO {
                return Err(format!("texto excede {} caracteres", MAX_TEXTO_NO));
            }

            let liga_a = if let Some(liga) = args.get("liga_a").and_then(|v| v.as_str()) {
                if !self.nos.iter().any(|n| n.id == liga) {
                    return Err(format!("liga_a aponta para no inexistente: {}", liga));
                }
                Some(liga.to_string())
            } else {
                None
            };

            if self.nos.len() >= MAX_NOS {
                if let Some(idx) = self
                    .nos
                    .iter()
                    .position(|n| n.estado == EstadoNo::Descartado || n.estado == EstadoNo::Feito)
                {
                    self.nos.remove(idx);
                } else {
                    return Err(format!(
                        "grafo cheio ({} nós abertos); marque algum como feito ou descartado",
                        MAX_NOS
                    ));
                }
            }

            let novo_id = format!("g{}", self.proximo + 1);
            self.proximo += 1;
            self.nos.push(No {
                id: novo_id,
                tipo,
                texto,
                estado: EstadoNo::Aberto,
                liga_a,
            });
        }

        Ok(self.bloco())
    }

    /// Gera o bloco de texto representando o grafo de trabalho.
    pub fn bloco(&self) -> String {
        if self.nos.is_empty() {
            return String::new();
        }

        let mut ativos = Vec::new();
        let mut finalizados = Vec::new();
        for no in &self.nos {
            match no.estado {
                EstadoNo::Descartado | EstadoNo::Feito => finalizados.push(no),
                _ => ativos.push(no),
            }
        }

        let ordem_tipos = [
            TipoNo::Objetivo,
            TipoNo::Hipotese,
            TipoNo::Pendencia,
            TipoNo::Achado,
        ];

        let mut linhas = Vec::new();
        for &tipo in &ordem_tipos {
            for no in &ativos {
                if no.tipo == tipo {
                    linhas.push(no);
                }
            }
            for no in &finalizados {
                if no.tipo == tipo {
                    linhas.push(no);
                }
            }
        }

        let mut saida = String::from("## Grafo de trabalho\n");
        for (incluidas, no) in linhas.iter().enumerate() {
            let liga = match &no.liga_a {
                Some(alvo) => format!(" ← {alvo}"),
                None => String::new(),
            };
            let linha = format!(
                "- {} {} [{}]{}: {}\n",
                no.id,
                nome_tipo(no.tipo),
                nome_estado(no.estado),
                liga,
                no.texto
            );
            if saida.len() + linha.len() > MAX_BLOCO {
                saida.push_str(&format!("… (+{} nós)\n", linhas.len() - incluidas));
                break;
            }
            saida.push_str(&linha);
        }

        saida
    }

    /// O grafo está vazio?
    pub fn vazio(&self) -> bool {
        self.nos.is_empty()
    }
}

/// Indica se o sistema de dobras esta ativado via variavel de ambiente.
pub fn dobras_ligadas() -> bool {
    std::env::var("ZYLOS_DOBRAS").unwrap_or_default() != "0"
}

/// Linha de fatos no encurtamento reversível; `ZYLOS_DOBRAS_FATOS=0` desliga (A/B).
pub fn fatos_ligados() -> bool {
    std::env::var("ZYLOS_DOBRAS_FATOS").unwrap_or_default() != "0"
}

/// Indica se o grafo de trabalho esta ativado via variavel de ambiente.
pub fn grafo_ligado() -> bool {
    std::env::var("ZYLOS_GRAFO_TRABALHO").unwrap_or_default() != "0"
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn msgs_base() -> Vec<Mensagem> {
        vec![
            Mensagem::Usuario {
                partes: vec![Parte::texto("pergunta inicial")],
            },
            Mensagem::Assistente {
                partes: vec![
                    Parte::Raciocinio {
                        texto: "pensando sobre isso".into(),
                        assinatura: None,
                        cifrado: None,
                        origem: None,
                    },
                    Parte::texto("resposta do assistente"),
                ],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "c1".into(),
                        nome: "buscar".into(),
                        argumentos: json!({"q": "teste"}),
                    },
                    ChamadaFerramenta {
                        id: "c2".into(),
                        nome: "ler".into(),
                        argumentos: json!({"arquivo": "x.txt"}),
                    },
                ],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("resultado da busca ".repeat(40))],
                erro: false,
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c2".into(),
                partes: vec![Parte::texto("conteudo do arquivo ".repeat(40))],
                erro: false,
            },
            // Duas ultimas protegidas
            Mensagem::Usuario {
                partes: vec![Parte::texto("pergunta atual")],
            },
            Mensagem::Assistente {
                partes: vec![Parte::texto("resposta atual")],
                chamadas: vec![],
            },
        ]
    }

    #[test]
    fn so_o_marcador_conta_como_dobrado() {
        assert!(e_dobrado("[dobrado d3: resumo | x]"));
        assert!(e_dobrado("[dobrado d12]"));
        assert!(!e_dobrado("[dobrado por alguém] saída de um script"));
        assert!(!e_dobrado("[dobrado d]"));
        assert!(!e_dobrado("texto qualquer"));
    }

    #[test]
    fn dobrar_e_desdobrar_restaura_tudo() {
        let mut msgs = msgs_base();
        let original = msgs.clone();
        let mut dobras = Dobras::default();
        let ids = vec!["c1".into(), "c2".into()];
        let res = dobras.dobrar(&mut msgs, &ids, "resumo rapido").unwrap();
        assert!(res.contains("Dobrado d1"));
        assert_ne!(msgs, original);

        let res2 = dobras.desdobrar(&mut msgs, "d1").unwrap();
        assert!(res2.contains("restauradas"));
        assert_eq!(msgs, original);
    }

    #[test]
    fn dobrar_reduz_caracteres() {
        let mut msgs = msgs_base();
        let antes = contar_chars(&msgs);
        let mut dobras = Dobras::default();
        dobras
            .dobrar(&mut msgs, &["c1".into(), "c2".into()], "resumo")
            .unwrap();
        let depois = contar_chars(&msgs);
        assert!(depois < antes);
    }

    #[test]
    fn dobrar_erros_validacao() {
        let mut msgs = msgs_base();
        let mut dobras = Dobras::default();
        let backup = msgs.clone();

        // Id do passo atual (protegido)
        let err = dobras.dobrar(&mut msgs, &["c_protegido".into()], "resumo");
        assert!(err.is_err());
        assert_eq!(msgs, backup);

        // Id inexistente
        let err = dobras.dobrar(&mut msgs, &["nao_existe".into()], "resumo");
        assert!(err.is_err());
        assert_eq!(msgs, backup);

        // Id repetido
        let err = dobras.dobrar(&mut msgs, &["c1".into(), "c1".into()], "resumo");
        assert!(err.is_err());
        assert_eq!(msgs, backup);

        // Resumo vazio
        let err = dobras.dobrar(&mut msgs, &["c1".into()], "   ");
        assert!(err.is_err());
        assert_eq!(msgs, backup);

        // Resumo com 301 caracteres
        let longo: String = "a".repeat(301);
        let err = dobras.dobrar(&mut msgs, &["c1".into()], &longo);
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("300"));
        assert_eq!(msgs, backup);
    }

    #[test]
    fn dobrar_mesmo_id_duas_vezes() {
        let mut msgs = msgs_base();
        let mut dobras = Dobras::default();
        dobras
            .dobrar(&mut msgs, &["c1".into()], "primeiro")
            .unwrap();
        let err = dobras.dobrar(&mut msgs, &["c1".into()], "segundo");
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("já está dobrado"));
    }

    #[test]
    fn assistente_com_chamada_fora_nao_dobra() {
        let mut msgs = msgs_base();
        let mut dobras = Dobras::default();
        // Dobrar apenas c1, mas o assistente tem c1 e c2
        dobras.dobrar(&mut msgs, &["c1".into()], "parcial").unwrap();
        // O assistente nao deve ter sido dobrado porque nem todas as chamadas estao em ids
        if let Mensagem::Assistente { partes, .. } = &msgs[1] {
            let tem_marcador = partes.iter().any(|p| {
                if let Parte::Texto { texto } = p {
                    texto.starts_with(PREFIXO)
                } else {
                    false
                }
            });
            assert!(!tem_marcador);
        } else {
            panic!("esperado Assistente");
        }
    }

    #[test]
    fn desdobrar_mensagem_sumiu() {
        let mut msgs = msgs_base();
        let mut dobras = Dobras::default();
        dobras
            .dobrar(&mut msgs, &["c1".into(), "c2".into()], "sumiu")
            .unwrap();
        // Remover a mensagem c1
        msgs.retain(|m| {
            if let Mensagem::ResultadoFerramenta { id_chamada, .. } = m {
                id_chamada != "c1"
            } else {
                true
            }
        });
        let res = dobras.desdobrar(&mut msgs, "d1").unwrap();
        assert!(res.contains("Trechos que já saíram da conversa"));
        assert!(res.contains("resultado da busca"));
    }

    #[test]
    fn desdobrar_chave_desconhecida() {
        let mut msgs = msgs_base();
        let mut dobras = Dobras::default();
        let err = dobras.desdobrar(&mut msgs, "d999");
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("chave desconhecida"));
    }

    #[test]
    fn serde_ida_volta() {
        let mut dobras = Dobras::default();
        dobras.itens.push(Dobra {
            chave: "d1".into(),
            resumo: "teste".into(),
            originais: vec![Original {
                id_chamada: "c1".into(),
                papel: Papel::Resultado,
                partes: vec![Parte::texto("ola")],
            }],
        });
        dobras.proxima = 1;
        let json = serde_json::to_string(&dobras).unwrap();
        let volta: Dobras = serde_json::from_str(&json).unwrap();
        assert_eq!(dobras, volta);

        let mut grafo = GrafoTrabalho::default();
        grafo.nos.push(No {
            id: "g1".into(),
            tipo: TipoNo::Objetivo,
            texto: "fazer algo".into(),
            estado: EstadoNo::Aberto,
            liga_a: None,
        });
        grafo.proximo = 1;
        let json_g = serde_json::to_string(&grafo).unwrap();
        let volta_g: GrafoTrabalho = serde_json::from_str(&json_g).unwrap();
        assert_eq!(grafo, volta_g);
    }

    #[test]
    fn grafo_criar_ligar_atualizar() {
        let mut g = GrafoTrabalho::default();
        g.anotar(&json!({"tipo": "objetivo", "texto": "resolver bug"}))
            .unwrap();
        g.anotar(&json!({"tipo": "hipotese", "texto": "erro de null", "liga_a": "g1"}))
            .unwrap();
        g.anotar(&json!({"id": "g2", "estado": "descartado"}))
            .unwrap();

        let b = g.bloco();
        assert!(b.contains("g2 hipotese [descartado] ← g1"));
    }

    #[test]
    fn grafo_tipo_invalido_e_liga_inexistente() {
        let mut g = GrafoTrabalho::default();
        let err = g.anotar(&json!({"tipo": "magico", "texto": "x"}));
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("tipo inválido"));

        let err2 = g.anotar(&json!({"tipo": "achado", "texto": "x", "liga_a": "g99"}));
        assert!(err2.is_err());
        assert!(err2.unwrap_err().contains("inexistente"));
    }

    #[test]
    fn grafo_limite_nos() {
        let mut g = GrafoTrabalho::default();
        for i in 0..40 {
            g.anotar(&json!({"tipo": "achado", "texto": format!("no {}", i)}))
                .unwrap();
        }
        // 41o com todos abertos = Err
        let err = g.anotar(&json!({"tipo": "achado", "texto": "extra"}));
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("cheio"));

        // Marcar um como feito e tentar de novo
        g.anotar(&json!({"id": "g1", "estado": "feito"})).unwrap();
        let res = g.anotar(&json!({"tipo": "achado", "texto": "substituto"}));
        assert!(res.is_ok());
        assert_eq!(g.nos.len(), 40);
    }

    #[test]
    fn grafo_bloco_truncado() {
        let mut g = GrafoTrabalho::default();
        let texto_longo: String = "x".repeat(300);
        for _ in 0..40 {
            g.anotar(&json!({"tipo": "pendencia", "texto": texto_longo}))
                .unwrap();
        }
        let b = g.bloco();
        assert!(b.len() <= MAX_BLOCO + 40);
        assert!(b.ends_with("nós)\n"));
    }

    #[test]
    fn grafo_bloco_deterministico() {
        let mut g = GrafoTrabalho::default();
        g.anotar(&json!({"tipo": "objetivo", "texto": "alfa"}))
            .unwrap();
        g.anotar(&json!({"tipo": "achado", "texto": "beta"}))
            .unwrap();
        let b1 = g.bloco();
        let b2 = g.bloco();
        assert_eq!(b1, b2);
    }
}

// --- Ligação com o laço do agente ---

pub const DOBRAR: &str = "contexto.dobrar";
pub const DESDOBRAR: &str = "contexto.desdobrar";
pub const ANOTAR: &str = "trabalho.anotar";
/// As ferramentas só aparecem com a conversa acima disto (% do limite de contexto): conversa
/// curta não ganha nada e não paga as definições.
pub const A_PARTIR_DE_PCT: usize = 30;
/// ... ou com tantos resultados de ferramenta na conversa. Com a economia de tokens (F25.2)
/// os resultados antigos encolhem e a conversa quase nunca passa dos 30%; sem este gatilho o
/// modelo relia o que perdeu em vez de dobrar guardando o que importa (medido no PC,
/// 2026-12-12).
pub const A_PARTIR_DE_RESULTADOS: usize = 4;

/// O laço trata este nome por dentro?
pub fn trata(nome: &str) -> bool {
    matches!(nome, DOBRAR | DESDOBRAR | ANOTAR)
}

/// Definições oferecidas ao modelo nesta volta: só com a conversa longa (ou já com dobras ou
/// grafo) e cada mecanismo desligável (`ZYLOS_DOBRAS=0`, `ZYLOS_GRAFO_TRABALHO=0`) para A/B.
pub fn definicoes(e: &crate::Execucao, tokens: usize) -> Vec<DefinicaoFerramenta> {
    let max = e.limites.max_tokens_contexto as usize;
    let resultados = e
        .mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }))
        .count();
    let longa =
        (max > 0 && tokens * 100 > max * A_PARTIR_DE_PCT) || resultados >= A_PARTIR_DE_RESULTADOS;
    let mut v = Vec::new();
    if dobras_ligadas() && (longa || !e.dobras.vazio()) {
        v.push(DefinicaoFerramenta {
            nome: DOBRAR.into(),
            descricao: format!("Dobra resultados de ferramenta antigos (e a sua fala que os pediu) numa linha escrita por você, para economizar contexto. Escreva no resumo os fatos que vai precisar depois (números, nomes, conclusões): resultados antigos encolhem sozinhos depois de duas voltas e o resumo fica inteiro. Nada se perde: {DESDOBRAR} devolve o texto exato. Dobre o que já usou na volta seguinte; o passo atual não dobra."),
            esquema: json!({
                "type": "object",
                "properties": {
                    "ids": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": MAX_IDS},
                    "resumo": {"type": "string", "minLength": 1, "maxLength": MAX_RESUMO}
                },
                "required": ["ids", "resumo"],
                "additionalProperties": false
            }),
        });
        v.push(DefinicaoFerramenta {
            nome: DESDOBRAR.into(),
            descricao: "Desfaz uma dobra ([dobrado dN]): o texto exato volta para a conversa. Com `buscar`, devolve só as linhas com aquele texto e a dobra continua dobrada (mais barato quando você precisa de um número ou nome)."
                .into(),
            esquema: json!({
                "type": "object",
                "properties": {
                    "chave": {"type": "string", "minLength": 1, "description": "A chave do marcador, por exemplo d1"},
                    "buscar": {"type": "string", "minLength": 1, "maxLength": 200, "description": "Opcional: só as linhas com este texto, sem abrir a dobra"}
                },
                "required": ["chave"],
                "additionalProperties": false
            }),
        });
    }
    if grafo_ligado() && (longa || !e.grafo_trabalho.vazio()) {
        v.push(DefinicaoFerramenta {
            nome: ANOTAR.into(),
            descricao: "Anota no grafo de trabalho desta tarefa: objetivo, achado, hipótese ou pendência (curto). Com `id`, muda o texto, o estado (aberto, confirmado, descartado, feito) ou a ligação. O grafo sobrevive à compactação; a resposta é o grafo inteiro.".into(),
            esquema: json!({
                "type": "object",
                "properties": {
                    "id": {"type": "string", "pattern": "^g[0-9]+$"},
                    "tipo": {"enum": ["objetivo", "achado", "hipotese", "pendencia"]},
                    "texto": {"type": "string", "minLength": 1, "maxLength": MAX_TEXTO_NO},
                    "estado": {"enum": ["aberto", "confirmado", "descartado", "feito"]},
                    "liga_a": {"type": "string", "pattern": "^g[0-9]+$"}
                },
                "additionalProperties": false
            }),
        });
    }
    v
}

/// Executa uma das três na execução `e`.
pub fn executar(e: &mut crate::Execucao, nome: &str, args: &Value) -> Result<String, String> {
    match nome {
        DOBRAR if dobras_ligadas() => {
            let ids: Vec<String> = args
                .get("ids")
                .and_then(Value::as_array)
                .map(|l| {
                    l.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let resumo = args
                .get("resumo")
                .and_then(Value::as_str)
                .unwrap_or_default();
            e.dobras.dobrar(&mut e.mensagens, &ids, resumo)
        }
        DESDOBRAR if dobras_ligadas() => {
            let chave = args
                .get("chave")
                .and_then(Value::as_str)
                .unwrap_or_default();
            match args.get("buscar").and_then(Value::as_str) {
                Some(termo) => e.dobras.trecho(chave, termo),
                // Depois do recomeço (104.2), abrir no lugar não mostraria nada ao modelo.
                None if e.dobras.fora_da_vista(e, chave) => e.dobras.inteiro(chave),
                None => e.dobras.desdobrar(&mut e.mensagens, chave),
            }
        }
        ANOTAR if grafo_ligado() => e.grafo_trabalho.anotar(args),
        _ => Err(format!("{nome} está desligada nesta instalação")),
    }
}

/// Começo da nota com o grafo que vai na conversa depois da compactação.
/// Resumo das dobras que a economia (F25.2) faz sozinha nos resultados antigos.
pub const RESUMO_ENCURTADO: &str = "resultado antigo encurtado";

/// Resumo das dobras que a compactação cria.
pub const RESUMO_COMPACTADO: &str = "resultado tirado na compactação";

/// Algum texto do resultado já traz um marcador de dobra (inteiro ou no fim)?
fn tem_marcador(partes: &[Parte]) -> bool {
    partes
        .iter()
        .any(|p| matches!(p, Parte::Texto { texto } if texto.contains("[dobrado d")))
}

/// Linhas com número do `original` que o encurtamento cortou (não estão inteiras em
/// `curto`), juntas numa linha de até `MAX_FATOS` caracteres; o modelo costuma precisar
/// justamente desses números, e sem eles desdobrava o resultado inteiro.
pub fn fatos_cortados(original: &str, curto: &str) -> Option<String> {
    let mut vistas: Vec<&str> = Vec::new();
    for l in original.lines().map(str::trim) {
        if !l.is_empty()
            && l.bytes().any(|b| b.is_ascii_digit())
            && !curto.contains(l)
            && !vistas.contains(&l)
        {
            vistas.push(l);
        }
    }
    if vistas.is_empty() {
        return None;
    }
    let mut juntas = vistas.join(" | ");
    if juntas.chars().count() > MAX_FATOS {
        juntas = juntas.chars().take(MAX_FATOS).collect::<String>() + "…";
    }
    Some(format!("fatos do trecho cortado: {juntas}"))
}

/// O texto de um resultado antigo encurtado, com a dobra `chave` guardando o inteiro.
fn encurtado_com_marca(texto: &str, chave: &str, com_fatos: bool) -> Option<String> {
    let curto = crate::economia::encurtar_texto(texto)?;
    let fatos = com_fatos
        .then(|| fatos_cortados(texto, &curto))
        .flatten()
        .map(|f| format!("{f}\n"))
        .unwrap_or_default();
    Some(format!(
        "{curto}\n{fatos}{}",
        marcador(chave, RESUMO_ENCURTADO)
    ))
}

/// F56.4 + F25.2: encurta os resultados antigos como a economia, mas guarda o texto
/// inteiro numa dobra e põe o marcador no fim, para o modelo pedir `contexto.desdobrar`
/// em vez de reler a fonte (o que a trava de F56.16 contava como volta sem fato novo).
/// Sem dobras ligadas ou com o limite de dobras cheio, deixa para a economia comum.
pub fn encurtar_reversivel(e: &mut crate::Execucao, inteiros: usize) -> usize {
    if !dobras_ligadas() || !crate::economia::ligada() {
        return 0;
    }
    e.dobras.liberar_abertos(&e.mensagens);
    let Some(limite) = crate::economia::limite_antigo(&e.mensagens, inteiros) else {
        return 0;
    };
    let mut n = 0;
    for m in &mut e.mensagens[..limite] {
        let Mensagem::ResultadoFerramenta {
            id_chamada, partes, ..
        } = m
        else {
            continue;
        };
        // Desdobrado pelo modelo fica inteiro; o que já tem marcador (compactação) não dobra
        // de novo, senão o "original" da dobra nova seria o resumo.
        if e.dobras.abertos.contains(id_chamada) || tem_marcador(partes) {
            continue;
        }
        let chave = format!("d{}", e.dobras.proxima + 1);
        let curtos: Vec<Option<String>> = partes
            .iter()
            .map(|p| match p {
                Parte::Texto { texto } => encurtado_com_marca(texto, &chave, fatos_ligados()),
                _ => None,
            })
            .collect();
        if curtos.iter().all(Option::is_none) || e.dobras.itens.len() >= MAX_DOBRAS {
            continue;
        }
        e.dobras.proxima += 1;
        let original = partes.clone();
        for (p, curto) in partes.iter_mut().zip(curtos) {
            if let Some(curto) = curto {
                *p = Parte::texto(curto);
            }
        }
        e.dobras.itens.push(Dobra {
            chave,
            resumo: RESUMO_ENCURTADO.into(),
            originais: vec![Original {
                id_chamada: id_chamada.clone(),
                papel: Papel::Resultado,
                partes: original,
            }],
        });
        n += 1;
    }
    n
}

pub const NOTA_GRAFO: &str = "[estado do trabalho, mantido na compactação]";

/// Depois da compactação: troca a nota antiga do grafo pela atual, no fim da conversa (uma
/// só, para não acumular). Grafo vazio ou desligado = nada muda.
pub fn renovar_nota_do_grafo(e: &mut crate::Execucao) {
    if !grafo_ligado() || e.grafo_trabalho.vazio() {
        return;
    }
    e.mensagens.retain(|m| {
        !matches!(m, Mensagem::Usuario { partes }
            if matches!(partes.as_slice(), [Parte::Texto { texto }] if texto.starts_with(NOTA_GRAFO)))
    });
    let nota = format!("{NOTA_GRAFO}\n{}", e.grafo_trabalho.bloco());
    e.mensagens.push(Mensagem::usuario(nota));
}

#[cfg(test)]
mod testes_laco {
    use super::*;
    use crate::{Execucao, PedidoExecucao};

    fn execucao(max: u32) -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "t".into(),
            sistema: String::new(),
            tarefa: "x".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.limites.max_tokens_contexto = max;
        e
    }

    #[test]
    fn ferramentas_so_aparecem_em_conversa_longa() {
        let e = execucao(1_000);
        assert!(definicoes(&e, 200).is_empty(), "20% não oferece");
        let mut muitos = execucao(1_000);
        for i in 0..A_PARTIR_DE_RESULTADOS {
            muitos.mensagens.push(Mensagem::ResultadoFerramenta {
                id_chamada: format!("c{i}"),
                partes: vec![Parte::texto("r")],
                erro: false,
            });
        }
        assert_eq!(
            definicoes(&muitos, 0).len(),
            3,
            "4 resultados oferecem mesmo curta"
        );
        let nomes: Vec<String> = definicoes(&e, 400).into_iter().map(|d| d.nome).collect();
        assert_eq!(nomes, [DOBRAR, DESDOBRAR, ANOTAR]);
        assert!(
            definicoes(&execucao(0), 10_000).is_empty(),
            "sem limite não oferece"
        );
        // Com dobra pendente, desdobrar continua visível mesmo com a conversa curta.
        let mut e = execucao(1_000);
        e.dobras.itens.push(Dobra {
            chave: "d1".into(),
            resumo: "r".into(),
            originais: vec![],
        });
        let nomes: Vec<String> = definicoes(&e, 0).into_iter().map(|d| d.nome).collect();
        assert_eq!(nomes, [DOBRAR, DESDOBRAR]);
    }

    #[test]
    fn encurtar_reversivel_guarda_o_texto_inteiro() {
        let mut e = execucao(100_000);
        let grande = format!(
            "inicio\n{}\nTOTAL=4242\n{}\nfim",
            "a".repeat(3_000),
            "b".repeat(3_000)
        );
        for i in 0..3 {
            e.mensagens.push(Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            });
            e.mensagens.push(Mensagem::ResultadoFerramenta {
                id_chamada: format!("c{i}"),
                partes: vec![Parte::texto(grande.clone())],
                erro: false,
            });
        }
        assert_eq!(
            encurtar_reversivel(&mut e, 0),
            1,
            "só o que ficou duas voltas para trás"
        );
        assert_eq!(
            crate::economia::encurtar_resultados_antigos(&mut e.mensagens),
            0
        );
        let curto = match &e.mensagens[e.mensagens.len() - 5] {
            Mensagem::ResultadoFerramenta { partes, .. } => match &partes[0] {
                Parte::Texto { texto } => texto.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        assert!(
            curto.contains("fatos do trecho cortado: TOTAL=4242")
                && curto.ends_with("devolve o texto exato]"),
            "o número do meio fica à vista: {curto}"
        );
        assert!(!e_dobrado(&curto), "a compactação ainda pode resumir");
        let r = executar(&mut e, DESDOBRAR, &json!({"chave": "d1"})).unwrap();
        assert!(r.contains("1 mensagens restauradas"), "{r}");
        assert!(matches!(&e.mensagens[e.mensagens.len() - 5],
            Mensagem::ResultadoFerramenta { partes, .. }
                if matches!(&partes[0], Parte::Texto { texto } if *texto == grande)));
    }

    /// Achado da régua 57.7: o texto desdobrado encolhia de novo na volta seguinte (virava
    /// d2) e o modelo nunca o via inteiro.
    #[test]
    fn desdobrado_fica_inteiro_nas_voltas_seguintes() {
        let mut e = execucao(100_000);
        let grande: String = (0..300)
            .map(|i| format!("registro r{i:03}: valor=V{i:03}\n"))
            .collect();
        let volta = |e: &mut Execucao, i: usize| {
            e.mensagens.push(Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            });
            e.mensagens.push(Mensagem::ResultadoFerramenta {
                id_chamada: format!("c{i}"),
                partes: vec![Parte::texto(if i == 0 {
                    grande.clone()
                } else {
                    "ok".into()
                })],
                erro: false,
            });
        };
        for i in 0..3 {
            volta(&mut e, i);
        }
        assert_eq!(encurtar_reversivel(&mut e, 0), 1);
        executar(&mut e, DESDOBRAR, &json!({"chave": "[dobrado d1]"})).unwrap();
        // Fica inteiro por VOLTAS_ABERTO - 1 voltas novas (o teste de baixo cobre a volta
        // em que ele pode encolher de novo).
        for i in 3..3 + VOLTAS_ABERTO - 1 {
            volta(&mut e, i);
            encurtar_reversivel(&mut e, 0);
            crate::economia::encurtar_resultados_antigos_exceto(
                &mut e.mensagens,
                &e.dobras.abertos,
                0,
            );
        }
        let texto = e
            .mensagens
            .iter()
            .find_map(|m| match m {
                Mensagem::ResultadoFerramenta {
                    id_chamada, partes, ..
                } if id_chamada == "c0" => match &partes[0] {
                    Parte::Texto { texto } => Some(texto.clone()),
                    _ => None,
                },
                _ => None,
            })
            .expect("resultado c0");
        assert_eq!(texto, grande, "o desdobrado tem os 300 registros");
        assert!(
            e.dobras.vazio(),
            "nenhuma dobra nova sobre ele: {:?}",
            e.dobras.itens
        );
    }

    #[test]
    fn chave_no_jeito_do_modelo() {
        for bruta in [
            "d7",
            "D7",
            " d7 ",
            "7",
            "[dobrado d7]",
            "[dobrado d7: x | y]",
            "dobrado d7",
        ] {
            assert_eq!(chave_normalizada(bruta), "d7", "{bruta}");
        }
        assert_eq!(chave_normalizada("xyz"), "xyz");
    }

    #[test]
    fn conversa_desdobrada_leva_os_originais_para_outra_execucao() {
        let mut e = execucao(100_000);
        let grande = "x".repeat(5_000);
        for i in 0..3 {
            e.mensagens.push(Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            });
            e.mensagens.push(Mensagem::ResultadoFerramenta {
                id_chamada: format!("c{i}"),
                partes: vec![Parte::texto(grande.clone())],
                erro: false,
            });
        }
        assert_eq!(encurtar_reversivel(&mut e, 0), 1);
        let historico = e.dobras.conversa_desdobrada(&e.mensagens);
        assert!(historico.iter().all(|m| !matches!(m,
            Mensagem::ResultadoFerramenta { partes, .. }
                if matches!(&partes[0], Parte::Texto { texto } if texto.contains("[dobrado d")))));
        assert_eq!(e.dobras.itens.len(), 1, "a execução original não muda");
        let mut outra = execucao(100_000);
        let erro = executar(&mut outra, DESDOBRAR, &json!({"chave": "d1"})).unwrap_err();
        assert!(erro.contains("outra execução"), "{erro}");
    }

    #[test]
    fn desdobrar_d1_nao_pega_d10() {
        let mut d = Dobras::default();
        let mut msgs = vec![Mensagem::ResultadoFerramenta {
            id_chamada: "c".into(),
            partes: vec![Parte::texto(marcador("d10", "x"))],
            erro: false,
        }];
        d.itens.push(Dobra {
            chave: "d1".into(),
            resumo: "x".into(),
            originais: vec![Original {
                id_chamada: "c".into(),
                papel: Papel::Resultado,
                partes: vec![Parte::texto("errado")],
            }],
        });
        d.desdobrar(&mut msgs, "d1").unwrap();
        assert!(
            matches!(&msgs[0], Mensagem::ResultadoFerramenta { partes, .. }
            if matches!(&partes[0], Parte::Texto { texto } if texto.starts_with("[dobrado d10:")))
        );
    }

    #[test]
    fn nota_do_grafo_fica_uma_so() {
        let mut e = execucao(1_000);
        let base = e.mensagens.len();
        renovar_nota_do_grafo(&mut e);
        assert_eq!(e.mensagens.len(), base, "grafo vazio não gera nota");
        e.grafo_trabalho
            .anotar(&json!({"tipo": "objetivo", "texto": "terminar"}))
            .unwrap();
        renovar_nota_do_grafo(&mut e);
        e.mensagens.push(Mensagem::usuario("outra"));
        renovar_nota_do_grafo(&mut e);
        let notas = e
            .mensagens
            .iter()
            .filter(|m| matches!(m, Mensagem::Usuario { partes }
                if matches!(partes.as_slice(), [Parte::Texto { texto }] if texto.starts_with(NOTA_GRAFO))))
            .count();
        assert_eq!(notas, 1);
        assert_eq!(e.mensagens.len(), base + 2);
    }

    #[test]
    fn executar_recusa_ferramenta_desconhecida() {
        let mut e = execucao(1_000);
        assert!(executar(&mut e, "contexto.outra", &json!({})).is_err());
    }

    fn texto_de(e: &Execucao, id: &str) -> String {
        e.mensagens
            .iter()
            .find_map(|m| match m {
                Mensagem::ResultadoFerramenta {
                    id_chamada, partes, ..
                } if id_chamada == id => match &partes[0] {
                    Parte::Texto { texto } => Some(texto.clone()),
                    _ => None,
                },
                _ => None,
            })
            .expect("resultado")
    }

    fn volta(e: &mut Execucao, id: &str, texto: &str) {
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![],
        });
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: id.into(),
            partes: vec![Parte::texto(texto)],
            erro: false,
        });
    }

    /// O desdobrado volta a encolher depois de VOLTAS_ABERTO voltas, numa dobra nova que
    /// devolve o texto exato (antes ficava inteiro até o fim e os tokens subiam).
    #[test]
    fn desdobrado_volta_a_dobrar_depois_de_tres_voltas() {
        let mut e = execucao(100_000);
        let grande: String = (0..300)
            .map(|i| format!("linha {i}: valor {i}\n"))
            .collect();
        volta(&mut e, "c0", &grande);
        volta(&mut e, "c1", "ok");
        volta(&mut e, "c2", "ok");
        assert_eq!(encurtar_reversivel(&mut e, 0), 1);
        executar(&mut e, DESDOBRAR, &json!({"chave": "d1"})).unwrap();
        for i in 0..VOLTAS_ABERTO - 1 {
            volta(&mut e, &format!("x{i}"), "ok");
            assert_eq!(encurtar_reversivel(&mut e, 0), 0, "volta {i}: ainda aberto");
            assert_eq!(texto_de(&e, "c0"), grande);
        }
        volta(&mut e, "fim", "ok");
        assert_eq!(
            encurtar_reversivel(&mut e, 0),
            1,
            "liberado encolhe de novo"
        );
        assert!(e.dobras.abertos.is_empty() && e.dobras.abertos_desde.is_empty());
        assert_ne!(texto_de(&e, "c0"), grande);
        executar(&mut e, DESDOBRAR, &json!({"chave": "d2"})).unwrap();
        assert_eq!(
            texto_de(&e, "c0"),
            grande,
            "a dobra nova devolve o texto exato"
        );
    }

    /// Aberto gravado por uma versão antiga (sem registro de quando) continua aberto.
    #[test]
    fn aberto_sem_registro_continua_aberto() {
        let mut d: Dobras = serde_json::from_value(json!({"proxima": 1, "abertos": ["c0"]}))
            .expect("formato antigo sem abertos_desde");
        let msgs: Vec<Mensagem> = (0..10)
            .map(|_| Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![],
            })
            .collect();
        assert_eq!(d.liberar_abertos(&msgs), 0);
        assert_eq!(d.abertos, ["c0"]);
    }

    /// `buscar` devolve só as linhas pedidas e a dobra continua dobrada.
    #[test]
    fn desdobrar_com_buscar_devolve_trecho_sem_abrir() {
        let mut e = execucao(100_000);
        let grande: String = (0..300)
            .map(|i| format!("registro r{i:03}: valor=V{i:03}\n"))
            .collect();
        volta(&mut e, "c0", &grande);
        volta(&mut e, "c1", "ok");
        volta(&mut e, "c2", "ok");
        assert_eq!(encurtar_reversivel(&mut e, 0), 1);
        let antes = texto_de(&e, "c0");
        let r = executar(&mut e, DESDOBRAR, &json!({"chave": "d1", "buscar": "R150"})).unwrap();
        assert!(r.starts_with("Trecho de d1 com \"R150\""), "{r}");
        assert!(
            r.contains("registro r149")
                && r.contains("registro r150")
                && r.contains("registro r151")
        );
        assert!(!r.contains("registro r152") && !r.contains("…"), "{r}");
        assert_eq!(texto_de(&e, "c0"), antes, "a conversa não muda");
        assert_eq!(e.dobras.itens.len(), 1);
        assert!(e.dobras.abertos.is_empty());
        // Dois blocos separados, nada que case, buscar vazio, limite.
        let junto = e.dobras.trecho("d1", "valor=V01").unwrap();
        assert!(junto.contains("registro r009") && junto.contains("registro r020"));
        assert!(!junto.contains("…"), "r009..r020 é um bloco só: {junto}");
        let separados = e.dobras.trecho("d1", "5: valor=V0").unwrap();
        assert!(separados.contains("registro r005") && separados.contains("registro r095"));
        assert!(separados.contains("…\n"), "blocos separados: {separados}");
        assert!(e
            .dobras
            .trecho("d1", "zzz")
            .unwrap_err()
            .contains("nada com"));
        assert!(e
            .dobras
            .trecho("d1", "  ")
            .unwrap_err()
            .contains("buscar vazio"));
        assert!(e
            .dobras
            .trecho("d9", "r")
            .unwrap_err()
            .contains("chave desconhecida"));
        let todo = e.dobras.trecho("d1", "registro").unwrap();
        let cab = "Trecho de d1 com \"registro\" (a dobra continua dobrada):\n";
        assert!(todo.chars().count() <= cab.chars().count() + MAX_TRECHO + 1);
        assert!(todo.ends_with('…'));
    }

    #[test]
    fn fatos_cortados_pega_so_numeros_fora_do_curto() {
        let original = "cabeça 1\nsem número\nreceita 4812\nreceita 4812\nfim 9";
        let f = fatos_cortados(original, "cabeça 1\n...\nfim 9").unwrap();
        assert_eq!(f, "fatos do trecho cortado: receita 4812");
        assert_eq!(fatos_cortados("só letras\naqui", ""), None);
        let muitos: String = (0..500).map(|i| format!("n{i}\n")).collect();
        let f = fatos_cortados(&muitos, "").unwrap();
        assert!(f.ends_with('…'));
        assert!(f.chars().count() <= "fatos do trecho cortado: ".len() + MAX_FATOS + 1);
    }
}
