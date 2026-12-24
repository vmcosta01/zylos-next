use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::Pedaco;

/// Caixa delimitadora com coordenadas absolutas.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Caixa {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Bloco de conteúdo extraído do documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Bloco {
    Titulo {
        nivel: u8,
        texto: String,
    },
    Texto {
        texto: String,
    },
    Imagem {
        caminho: String,
        legendas: Vec<String>,
    },
    Tabela {
        markdown: String,
        legenda: Option<String>,
    },
    Equacao {
        latex: String,
    },
}

/// Bloco associado a uma página e sua posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlocoNaPagina {
    pub pagina: usize,
    pub caixa: Caixa,
    pub bloco: Bloco,
}

/// Modalidade do pedaço para indexação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modalidade {
    Texto,
    Figura,
    Tabela,
    Equacao,
}

/// Pedaço multimodal pronto para o índice vetorial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedacoModal {
    pub id: String,
    pub modalidade: Modalidade,
    pub secao: String,
    pub pagina: Option<usize>,
    /// Conteúdo textual usado na busca.
    pub texto: String,
    /// Caminho original da imagem, se aplicável.
    pub origem: Option<String>,
}

/// Gera ID determinístico baseado no documento, modalidade e conteúdo.
pub fn modal_chunk_id(doc_id: &str, modalidade: Modalidade, conteudo: &[u8]) -> String {
    let prefixo = match modalidade {
        Modalidade::Texto => "txt-",
        Modalidade::Figura => "fig-",
        Modalidade::Tabela => "tab-",
        Modalidade::Equacao => "eq-",
    };

    let mut hasher = Sha256::new();
    hasher.update(doc_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(format!("{modalidade:?}").as_bytes());
    hasher.update(b"\0");
    hasher.update(conteudo);
    let hash = hasher.finalize();

    // Formata os primeiros 8 bytes do hash em hexadecimal minúsculo
    let hex: String = hash[..8].iter().map(|b| format!("{b:02x}")).collect();
    format!("{prefixo}{hex}")
}

/// Ordena blocos por leitura (XY-Cut recursivo) dentro de cada página.
pub fn ordem_de_leitura(blocos: Vec<BlocoNaPagina>) -> Vec<BlocoNaPagina> {
    let mut paginas: Vec<usize> = blocos.iter().map(|b| b.pagina).collect();
    paginas.sort_unstable();
    paginas.dedup();

    let mut resultado = Vec::with_capacity(blocos.len());
    for pag in paginas {
        let mut da_pagina: Vec<BlocoNaPagina> =
            blocos.iter().filter(|b| b.pagina == pag).cloned().collect();
        xy_cut(&mut da_pagina, 5.0, &mut resultado);
    }
    resultado
}

fn xy_cut(blocos: &mut [BlocoNaPagina], vao_min: f32, saida: &mut Vec<BlocoNaPagina>) {
    if blocos.is_empty() {
        return;
    }
    if blocos.len() == 1 {
        saida.push(blocos[0].clone());
        return;
    }

    // Tenta corte vertical (eixo X)
    if let Some(corte) = encontrar_corte(blocos, true, vao_min) {
        let (esq, dir) = particionar(blocos, true, corte);
        xy_cut(esq, vao_min, saida);
        xy_cut(dir, vao_min, saida);
        return;
    }

    // Tenta corte horizontal (eixo Y)
    if let Some(corte) = encontrar_corte(blocos, false, vao_min) {
        let (cima, baixo) = particionar(blocos, false, corte);
        xy_cut(cima, vao_min, saida);
        xy_cut(baixo, vao_min, saida);
        return;
    }

    // Sem corte possível: ordena topo-esquerda e emite
    blocos.sort_by(|a, b| {
        a.caixa
            .y0
            .partial_cmp(&b.caixa.y0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.caixa
                    .x0
                    .partial_cmp(&b.caixa.x0)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    for b in blocos.iter() {
        saida.push(b.clone());
    }
}

fn encontrar_corte(blocos: &[BlocoNaPagina], vertical: bool, vao_min: f32) -> Option<f32> {
    if blocos.is_empty() {
        return None;
    }

    let mut intervalos: Vec<(f32, f32)> = blocos
        .iter()
        .map(|b| {
            if vertical {
                (b.caixa.x0, b.caixa.x1)
            } else {
                (b.caixa.y0, b.caixa.y1)
            }
        })
        .collect();
    intervalos.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let min_global = intervalos.first().map(|i| i.0).unwrap_or(0.0);
    let max_global = intervalos.last().map(|i| i.1).unwrap_or(0.0);

    let mut melhor: Option<f32> = None;
    let mut melhor_vao = 0.0_f32;

    // Verifica vãos entre intervalos adjacentes ordenados
    for janela in intervalos.windows(2) {
        let fim_atual = janela[0].1;
        let inicio_prox = janela[1].0;
        let vao = inicio_prox - fim_atual;
        if vao >= vao_min && vao > melhor_vao {
            melhor_vao = vao;
            melhor = Some((fim_atual + inicio_prox) / 2.0);
        }
    }

    // Se não achou vão interno, verifica margens externas? Não, XY-Cut clássico usa vãos internos.
    // Mas precisamos garantir que o corte separa pelo menos um bloco.
    if let Some(pos) = melhor {
        // Valida que realmente separa
        let tem_esq = blocos.iter().any(|b| {
            let fim = if vertical { b.caixa.x1 } else { b.caixa.y1 };
            fim <= pos
        });
        let tem_dir = blocos.iter().any(|b| {
            let inicio = if vertical { b.caixa.x0 } else { b.caixa.y0 };
            inicio >= pos
        });
        if tem_esq && tem_dir {
            return Some(pos);
        }
    }

    // Fallback: tenta qualquer ponto médio entre max(end_left) e min(start_right)
    // Já coberto acima. Se nada funcionou, sem corte.
    let _ = (min_global, max_global);
    None
}

fn particionar(
    blocos: &mut [BlocoNaPagina],
    vertical: bool,
    corte: f32,
) -> (&mut [BlocoNaPagina], &mut [BlocoNaPagina]) {
    // Reordena: esquerda/cima primeiro, depois direita/baixo
    let mut idx = 0;
    for i in 0..blocos.len() {
        let inicio = if vertical {
            blocos[i].caixa.x0
        } else {
            blocos[i].caixa.y0
        };
        if inicio < corte {
            blocos.swap(idx, i);
            idx += 1;
        }
    }
    blocos.split_at_mut(idx)
}

/// Remove blocos duplicados por sobreposição e conteúdo equivalente.
pub fn sem_duplicatas(blocos: Vec<BlocoNaPagina>) -> Vec<BlocoNaPagina> {
    let mut mantidos: Vec<BlocoNaPagina> = Vec::with_capacity(blocos.len());

    for bloco in blocos {
        let eh_dup = mantidos.iter().any(|m| {
            m.pagina == bloco.pagina
                && mesmo_tipo_e_conteudo(&m.bloco, &bloco.bloco)
                && iou(&m.caixa, &bloco.caixa) >= 0.8
        });
        if !eh_dup {
            mantidos.push(bloco);
        }
    }
    mantidos
}

fn iou(a: &Caixa, b: &Caixa) -> f32 {
    let xi0 = a.x0.max(b.x0);
    let yi0 = a.y0.max(b.y0);
    let xi1 = a.x1.min(b.x1);
    let yi1 = a.y1.min(b.y1);

    if xi1 <= xi0 || yi1 <= yi0 {
        return 0.0;
    }

    let inter = (xi1 - xi0) * (yi1 - yi0);
    let area_a = (a.x1 - a.x0) * (a.y1 - a.y0);
    let area_b = (b.x1 - b.x0) * (b.y1 - b.y0);
    let uniao = area_a + area_b - inter;

    if uniao <= 0.0 {
        0.0
    } else {
        inter / uniao
    }
}

fn normalizar_texto(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn mesmo_tipo_e_conteudo(a: &Bloco, b: &Bloco) -> bool {
    match (a, b) {
        (Bloco::Texto { texto: ta }, Bloco::Texto { texto: tb }) => {
            normalizar_texto(ta) == normalizar_texto(tb)
        }
        (Bloco::Titulo { texto: ta, .. }, Bloco::Titulo { texto: tb, .. }) => {
            normalizar_texto(ta) == normalizar_texto(tb)
        }
        (Bloco::Imagem { caminho: ca, .. }, Bloco::Imagem { caminho: cb, .. }) => ca == cb,
        (Bloco::Tabela { markdown: ma, .. }, Bloco::Tabela { markdown: mb, .. }) => {
            normalizar_texto(ma) == normalizar_texto(mb)
        }
        (Bloco::Equacao { latex: la }, Bloco::Equacao { latex: lb }) => la == lb,
        _ => false,
    }
}

/// Converte blocos ordenados em pedaços modais com seção e numeração.
pub fn pedacos_modais(doc_id: &str, blocos: &[BlocoNaPagina]) -> Vec<PedacoModal> {
    let mut pilha_secoes: Vec<(u8, String)> = Vec::new();
    let mut contadores = [0usize; 4]; // Texto, Figura, Tabela, Equacao
    let mut resultado: Vec<PedacoModal> = Vec::new();

    // Buffer para juntar textos consecutivos da mesma seção
    let mut buffer_texto: Option<(String, Option<usize>)> = None;

    let flush_texto = |buffer: &mut Option<(String, Option<usize>)>,
                       resultado: &mut Vec<PedacoModal>,
                       doc_id: &str,
                       secao: &str,
                       contador: &mut [usize; 4]| {
        if let Some((texto, pagina)) = buffer.take() {
            if !texto.trim().is_empty() {
                contador[0] += 1;
                let id = modal_chunk_id(doc_id, Modalidade::Texto, texto.as_bytes());
                resultado.push(PedacoModal {
                    id,
                    modalidade: Modalidade::Texto,
                    secao: secao.to_string(),
                    pagina,
                    texto,
                    origem: None,
                });
            }
        }
    };

    for bloco_na_pagina in blocos {
        let secao_atual = montar_secao(&pilha_secoes);

        match &bloco_na_pagina.bloco {
            Bloco::Titulo { nivel, texto } => {
                // Flush texto pendente antes de mudar seção
                flush_texto(
                    &mut buffer_texto,
                    &mut resultado,
                    doc_id,
                    &secao_atual,
                    &mut contadores,
                );

                // Atualiza pilha de seções
                while let Some(&(n, _)) = pilha_secoes.last() {
                    if n >= *nivel {
                        pilha_secoes.pop();
                    } else {
                        break;
                    }
                }
                pilha_secoes.push((*nivel, texto.clone()));
            }
            Bloco::Texto { texto } => {
                if texto.trim().is_empty() {
                    continue;
                }
                if let Some((ref mut buf, ref mut pag)) = buffer_texto {
                    if *pag == Some(bloco_na_pagina.pagina) {
                        buf.push(' ');
                        buf.push_str(texto);
                    } else {
                        // Página diferente: flush e reinicia
                        flush_texto(
                            &mut buffer_texto,
                            &mut resultado,
                            doc_id,
                            &secao_atual,
                            &mut contadores,
                        );
                        buffer_texto = Some((texto.clone(), Some(bloco_na_pagina.pagina)));
                    }
                } else {
                    buffer_texto = Some((texto.clone(), Some(bloco_na_pagina.pagina)));
                }
            }
            Bloco::Imagem { caminho, legendas } => {
                flush_texto(
                    &mut buffer_texto,
                    &mut resultado,
                    doc_id,
                    &secao_atual,
                    &mut contadores,
                );
                contadores[1] += 1;
                let num = contadores[1];
                let legenda_unida = legendas.join(" ");
                let texto = if legenda_unida.is_empty() {
                    format!("[Figura {}]", num)
                } else {
                    format!("[Figura {}] {}", num, legenda_unida)
                };
                let id = modal_chunk_id(doc_id, Modalidade::Figura, texto.as_bytes());
                resultado.push(PedacoModal {
                    id,
                    modalidade: Modalidade::Figura,
                    secao: secao_atual,
                    pagina: Some(bloco_na_pagina.pagina),
                    texto,
                    origem: Some(caminho.clone()),
                });
            }
            Bloco::Tabela { markdown, legenda } => {
                flush_texto(
                    &mut buffer_texto,
                    &mut resultado,
                    doc_id,
                    &secao_atual,
                    &mut contadores,
                );
                contadores[2] += 1;
                let num = contadores[2];
                let texto = match legenda {
                    Some(lg) => format!("[Tabela {}] {}\n{}", num, lg, markdown),
                    None => format!("[Tabela {}]\n{}", num, markdown),
                };
                let id = modal_chunk_id(doc_id, Modalidade::Tabela, texto.as_bytes());
                resultado.push(PedacoModal {
                    id,
                    modalidade: Modalidade::Tabela,
                    secao: secao_atual,
                    pagina: Some(bloco_na_pagina.pagina),
                    texto,
                    origem: None,
                });
            }
            Bloco::Equacao { latex } => {
                flush_texto(
                    &mut buffer_texto,
                    &mut resultado,
                    doc_id,
                    &secao_atual,
                    &mut contadores,
                );
                contadores[3] += 1;
                let num = contadores[3];
                let texto = format!("[Equação {}] $${}$$", num, latex);
                let id = modal_chunk_id(doc_id, Modalidade::Equacao, texto.as_bytes());
                resultado.push(PedacoModal {
                    id,
                    modalidade: Modalidade::Equacao,
                    secao: secao_atual,
                    pagina: Some(bloco_na_pagina.pagina),
                    texto,
                    origem: None,
                });
            }
        }
    }

    // Flush final
    let secao_final = montar_secao(&pilha_secoes);
    flush_texto(
        &mut buffer_texto,
        &mut resultado,
        doc_id,
        &secao_final,
        &mut contadores,
    );

    resultado
}

fn montar_secao(pilha: &[(u8, String)]) -> String {
    if pilha.is_empty() {
        return String::new();
    }
    pilha
        .iter()
        .map(|(_, nome)| nome.as_str())
        .collect::<Vec<_>>()
        .join(" > ")
}

/// Converte pedaços modais para o formato genérico do índice.
pub fn para_pedacos(modais: &[PedacoModal]) -> Vec<Pedaco> {
    modais
        .iter()
        .enumerate()
        .map(|(i, m)| Pedaco {
            posicao: i,
            secao: m.secao.clone(),
            texto: m.texto.clone(),
            pagina: m.pagina,
            contexto: String::new(),
        })
        .collect()
}

/// Extrai IDs de pedaços não-texto citados na resposta.
pub fn citacoes(resposta: &str, modais: &[PedacoModal]) -> Vec<String> {
    let resp_lower = resposta.to_lowercase();
    // (posição da primeira menção, id): a lista sai na ordem em que a resposta cita.
    let mut achados: Vec<(usize, String)> = Vec::new();

    for modal in modais {
        let nomes: &[&str] = match modal.modalidade {
            Modalidade::Figura => &["figura"],
            Modalidade::Tabela => &["tabela"],
            Modalidade::Equacao => &["equação", "equacao"],
            Modalidade::Texto => continue,
        };
        let prefixo = match modal.modalidade {
            Modalidade::Figura => "[Figura ",
            Modalidade::Tabela => "[Tabela ",
            _ => "[Equação ",
        };
        let mut pos: Option<usize> = None;
        if let Some(num) = extrair_numero(&modal.texto, prefixo) {
            for nome in nomes {
                if let Some(p) = mencao(&resp_lower, &format!("{nome} {num}")) {
                    pos = Some(pos.map_or(p, |q: usize| q.min(p)));
                }
            }
        }
        if let Some(p) = resp_lower.find(modal.id.to_lowercase().as_str()) {
            pos = Some(pos.map_or(p, |q| q.min(p)));
        }
        if let Some(p) = pos {
            if !achados.iter().any(|(_, id)| id == &modal.id) {
                achados.push((p, modal.id.clone()));
            }
        }
    }

    achados.sort_by_key(|(p, _)| *p);
    achados.into_iter().map(|(_, id)| id).collect()
}

/// Primeira posição de `padrao` em `texto` que não continua com outro dígito
/// ("figura 2" não casa com "figura 21").
fn mencao(texto: &str, padrao: &str) -> Option<usize> {
    let mut inicio = 0;
    while let Some(rel) = texto[inicio..].find(padrao) {
        let p = inicio + rel;
        let fim = p + padrao.len();
        if !texto[fim..].starts_with(|c: char| c.is_ascii_digit()) {
            return Some(p);
        }
        inicio = fim;
    }
    None
}

fn extrair_numero(texto: &str, prefixo: &str) -> Option<String> {
    let lower = texto.to_lowercase();
    let pref_lower = prefixo.to_lowercase();
    if let Some(pos) = lower.find(pref_lower.as_str()) {
        let resto = &lower[pos + pref_lower.len()..];
        let num: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !num.is_empty() {
            return Some(num);
        }
    }
    None
}

/// Converte subconjunto de OMML para LaTeX.
pub fn omml_para_latex(omml: &str) -> String {
    let mut saida = String::new();
    parse_omml_node(omml, &mut saida);
    saida
}

fn parse_omml_node(xml: &str, saida: &mut String) {
    let mut resto = xml;

    while !resto.is_empty() {
        if let Some(pos) = resto.find('<') {
            // Texto antes da tag
            if pos > 0 {
                let texto = &resto[..pos];
                if !texto.trim().is_empty() {
                    saida.push_str(texto);
                }
            }

            if resto[pos..].starts_with("</") {
                // Tag de fechamento: avança até '>'
                if let Some(fim) = resto[pos..].find('>') {
                    resto = &resto[pos + fim + 1..];
                } else {
                    break;
                }
                continue;
            }

            // Tag de abertura
            if let Some(fim_tag) = resto[pos..].find('>') {
                let tag_content = &resto[pos + 1..pos + fim_tag];
                let (nome_tag, _auto_fechante) = if let Some(sem) = tag_content.strip_suffix('/') {
                    let nome = sem.trim();
                    let nome = nome.split_whitespace().next().unwrap_or("");
                    (nome, true)
                } else {
                    let nome = tag_content.split_whitespace().next().unwrap_or("");
                    (nome, false)
                };

                let apos_tag = &resto[pos + fim_tag + 1..];

                match nome_tag {
                    "m:f" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:f");
                        let num = extrair_subtag(&conteudo, "m:num");
                        let den = extrair_subtag(&conteudo, "m:den");
                        saida.push_str("\\frac{");
                        parse_omml_node(&num, saida);
                        saida.push('}');
                        saida.push('{');
                        parse_omml_node(&den, saida);
                        saida.push('}');
                        resto = depois;
                    }
                    "m:sSup" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:sSup");
                        let base = extrair_subtag(&conteudo, "m:e");
                        let sup = extrair_subtag(&conteudo, "m:sup");
                        parse_omml_node(&base, saida);
                        saida.push_str("^{");
                        parse_omml_node(&sup, saida);
                        saida.push('}');
                        resto = depois;
                    }
                    "m:sSub" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:sSub");
                        let base = extrair_subtag(&conteudo, "m:e");
                        let sub = extrair_subtag(&conteudo, "m:sub");
                        parse_omml_node(&base, saida);
                        saida.push_str("_{");
                        parse_omml_node(&sub, saida);
                        saida.push('}');
                        resto = depois;
                    }
                    "m:rad" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:rad");
                        let deg = extrair_subtag(&conteudo, "m:deg");
                        let e = extrair_subtag(&conteudo, "m:e");
                        if deg.trim().is_empty() {
                            saida.push_str("\\sqrt{");
                            parse_omml_node(&e, saida);
                            saida.push('}');
                        } else {
                            saida.push_str("\\sqrt[");
                            parse_omml_node(&deg, saida);
                            saida.push_str("]{");
                            parse_omml_node(&e, saida);
                            saida.push('}');
                        }
                        resto = depois;
                    }
                    "m:nary" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:nary");
                        let chr = extrair_subtag_attr(&conteudo, "m:naryPr", "m:chr", "val");
                        let sub = extrair_subtag(&conteudo, "m:sub");
                        let sup = extrair_subtag(&conteudo, "m:sup");
                        let cmd = match chr.as_str() {
                            "∑" => "\\sum",
                            "∫" => "\\int",
                            "∏" => "\\prod",
                            outro if !outro.is_empty() => outro,
                            _ => "\\sum",
                        };
                        saida.push_str(cmd);
                        if !sub.trim().is_empty() || !sup.trim().is_empty() {
                            if !sub.trim().is_empty() {
                                saida.push_str("_{");
                                parse_omml_node(&sub, saida);
                                saida.push('}');
                            }
                            if !sup.trim().is_empty() {
                                saida.push_str("^{");
                                parse_omml_node(&sup, saida);
                                saida.push('}');
                            }
                        }
                        let e = extrair_subtag(&conteudo, "m:e");
                        parse_omml_node(&e, saida);
                        resto = depois;
                    }
                    "m:d" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:d");
                        let e = extrair_subtag(&conteudo, "m:e");
                        saida.push('(');
                        parse_omml_node(&e, saida);
                        saida.push(')');
                        resto = depois;
                    }
                    "m:r" => {
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:r");
                        let t = extrair_subtag(&conteudo, "m:t");
                        let texto = traduzir_grego(&t);
                        saida.push_str(&texto);
                        resto = depois;
                    }
                    "m:t" => {
                        // m:t fora de m:r: trata como texto direto
                        let (conteudo, depois) = extrair_conteudo_tag(apos_tag, "m:t");
                        let texto = traduzir_grego(&conteudo);
                        saida.push_str(&texto);
                        resto = depois;
                    }
                    _ => {
                        // Tag desconhecida: pula e continua processando o conteúdo.
                        resto = apos_tag;
                    }
                }
            } else {
                break;
            }
        } else {
            // Resto é texto puro
            if !resto.trim().is_empty() {
                saida.push_str(resto);
            }
            break;
        }
    }
}

fn extrair_conteudo_tag<'a>(xml: &'a str, tag: &str) -> (String, &'a str) {
    let fecha = format!("</{}>", tag);
    if let Some(pos) = xml.find(fecha.as_str()) {
        let conteudo = xml[..pos].to_string();
        let depois = &xml[pos + fecha.len()..];
        (conteudo, depois)
    } else {
        (String::new(), xml)
    }
}

fn extrair_subtag(xml: &str, tag: &str) -> String {
    let abre = format!("<{}", tag);
    let fecha = format!("</{}>", tag);

    if let Some(pos_abre) = xml.find(abre.as_str()) {
        // Encontra o fim da tag de abertura
        if let Some(fim_abre) = xml[pos_abre..].find('>') {
            let inicio_conteudo = pos_abre + fim_abre + 1;
            if let Some(pos_fecha) = xml[inicio_conteudo..].find(fecha.as_str()) {
                return xml[inicio_conteudo..inicio_conteudo + pos_fecha].to_string();
            }
        }
    }
    String::new()
}

fn extrair_subtag_attr(xml: &str, parent: &str, child: &str, attr: &str) -> String {
    let parent_content = extrair_subtag(xml, parent);
    // Procura <child attr="valor"/> ou <child attr="valor">
    let procura = format!("<{}", child);
    if let Some(pos) = parent_content.find(procura.as_str()) {
        let resto = &parent_content[pos..];
        if let Some(fim) = resto.find('>') {
            let tag_str = &resto[..fim];
            let attr_procura = format!("{}=\"", attr);
            if let Some(ap) = tag_str.find(attr_procura.as_str()) {
                let valor_inicio = ap + attr_procura.len();
                if let Some(valor_fim) = tag_str[valor_inicio..].find('"') {
                    return tag_str[valor_inicio..valor_inicio + valor_fim].to_string();
                }
            }
        }
    }
    String::new()
}

fn traduzir_grego(texto: &str) -> String {
    let t = texto.trim();
    match t {
        "α" => "\\alpha".to_string(),
        "β" => "\\beta".to_string(),
        "γ" => "\\gamma".to_string(),
        "δ" => "\\delta".to_string(),
        "ε" => "\\epsilon".to_string(),
        "ζ" => "\\zeta".to_string(),
        "η" => "\\eta".to_string(),
        "θ" => "\\theta".to_string(),
        "ι" => "\\iota".to_string(),
        "κ" => "\\kappa".to_string(),
        "λ" => "\\lambda".to_string(),
        "μ" => "\\mu".to_string(),
        "ν" => "\\nu".to_string(),
        "ξ" => "\\xi".to_string(),
        "π" => "\\pi".to_string(),
        "ρ" => "\\rho".to_string(),
        "σ" => "\\sigma".to_string(),
        "τ" => "\\tau".to_string(),
        "υ" => "\\upsilon".to_string(),
        "φ" => "\\phi".to_string(),
        "χ" => "\\chi".to_string(),
        "ψ" => "\\psi".to_string(),
        "ω" => "\\omega".to_string(),
        "Γ" => "\\Gamma".to_string(),
        "Δ" => "\\Delta".to_string(),
        "Θ" => "\\Theta".to_string(),
        "Λ" => "\\Lambda".to_string(),
        "Ξ" => "\\Xi".to_string(),
        "Π" => "\\Pi".to_string(),
        "Σ" => "\\Sigma".to_string(),
        "Φ" => "\\Phi".to_string(),
        "Ψ" => "\\Psi".to_string(),
        "Ω" => "\\Omega".to_string(),
        _ => t.to_string(),
    }
}

/// Extrai equações OMML de XML de documento DOCX e converte para LaTeX.
pub fn equacoes_docx(document_xml: &str) -> Vec<String> {
    let mut resultados = Vec::new();
    let mut resto = document_xml;

    loop {
        // Procura <m:oMath> ou <m:oMathPara>
        let pos_math = resto.find("<m:oMath>");
        let pos_math_para = resto.find("<m:oMathPara>");

        let (pos, tag_abre, tag_fecha) = match (pos_math, pos_math_para) {
            (Some(a), Some(b)) if a <= b => (a, "<m:oMath>", "</m:oMath>"),
            (Some(a), None) => (a, "<m:oMath>", "</m:oMath>"),
            (None, Some(b)) => (b, "<m:oMathPara>", "</m:oMathPara>"),
            (Some(_), Some(b)) => (b, "<m:oMathPara>", "</m:oMathPara>"),
            (None, None) => break,
        };

        let inicio_conteudo = pos + tag_abre.len();
        if let Some(pos_fecha) = resto[inicio_conteudo..].find(tag_fecha) {
            let omml = &resto[inicio_conteudo..inicio_conteudo + pos_fecha];
            let latex = omml_para_latex(omml);
            if !latex.trim().is_empty() {
                resultados.push(latex);
            }
            resto = &resto[inicio_conteudo + pos_fecha + tag_fecha.len()..];
        } else {
            break;
        }
    }

    resultados
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_modal_chunk_id_evita_colisao_cross_doc() {
        let id1 = modal_chunk_id("doc-a", Modalidade::Figura, b"mesmo conteudo");
        let id2 = modal_chunk_id("doc-b", Modalidade::Figura, b"mesmo conteudo");
        assert_ne!(id1, id2);
        assert!(id1.starts_with("fig-"));
        assert!(id2.starts_with("fig-"));

        // Mesmo doc, mesmo conteúdo → mesmo ID
        let id3 = modal_chunk_id("doc-a", Modalidade::Figura, b"mesmo conteudo");
        assert_eq!(id1, id3);
    }

    #[test]
    fn test_ordem_de_leitura_duas_colunas() {
        let blocos = vec![
            // Título largo no topo
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 200.0,
                    y1: 20.0,
                },
                bloco: Bloco::Titulo {
                    nivel: 1,
                    texto: "Introdução".into(),
                },
            },
            // Coluna esquerda
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 30.0,
                    x1: 90.0,
                    y1: 100.0,
                },
                bloco: Bloco::Texto {
                    texto: "Esquerda cima".into(),
                },
            },
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 110.0,
                    x1: 90.0,
                    y1: 180.0,
                },
                bloco: Bloco::Texto {
                    texto: "Esquerda baixo".into(),
                },
            },
            // Coluna direita
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 110.0,
                    y0: 30.0,
                    x1: 200.0,
                    y1: 100.0,
                },
                bloco: Bloco::Texto {
                    texto: "Direita cima".into(),
                },
            },
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 110.0,
                    y0: 110.0,
                    x1: 200.0,
                    y1: 180.0,
                },
                bloco: Bloco::Texto {
                    texto: "Direita baixo".into(),
                },
            },
        ];

        let ordenado = ordem_de_leitura(blocos);
        let textos: Vec<&str> = ordenado
            .iter()
            .map(|b| match &b.bloco {
                Bloco::Titulo { texto, .. } => texto.as_str(),
                Bloco::Texto { texto } => texto.as_str(),
                _ => "",
            })
            .collect();

        assert_eq!(textos[0], "Introdução");
        // Esquerda inteira antes da direita
        let pos_esq_cima = textos.iter().position(|t| *t == "Esquerda cima").unwrap();
        let pos_esq_baixo = textos.iter().position(|t| *t == "Esquerda baixo").unwrap();
        let pos_dir_cima = textos.iter().position(|t| *t == "Direita cima").unwrap();
        let pos_dir_baixo = textos.iter().position(|t| *t == "Direita baixo").unwrap();

        assert!(pos_esq_cima < pos_esq_baixo);
        assert!(pos_esq_baixo < pos_dir_cima);
        assert!(pos_dir_cima < pos_dir_baixo);
    }

    #[test]
    fn test_sem_duplicatas() {
        let blocos = vec![
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 100.0,
                    y1: 50.0,
                },
                bloco: Bloco::Texto {
                    texto: "  Olá   Mundo  ".into(),
                },
            },
            // Duplicata exata (mesma caixa, texto normalizado igual)
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 100.0,
                    y1: 50.0,
                },
                bloco: Bloco::Texto {
                    texto: "olá mundo".into(),
                },
            },
            // Sobreposição parcial mas IoU < 0.8 → mantém
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 50.0,
                    y0: 0.0,
                    x1: 150.0,
                    y1: 50.0,
                },
                bloco: Bloco::Texto {
                    texto: "olá mundo".into(),
                },
            },
            // Imagem duplicada pelo caminho
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 60.0,
                    x1: 80.0,
                    y1: 100.0,
                },
                bloco: Bloco::Imagem {
                    caminho: "/img/a.png".into(),
                    legendas: vec![],
                },
            },
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 60.0,
                    x1: 80.0,
                    y1: 100.0,
                },
                bloco: Bloco::Imagem {
                    caminho: "/img/a.png".into(),
                    legendas: vec!["legenda".into()],
                },
            },
        ];

        let limpo = sem_duplicatas(blocos);
        // Primeiro texto mantido, segundo removido (IoU=1.0, texto normalizado igual)
        // Terceiro texto mantido (IoU < 0.8)
        // Primeira imagem mantida, segunda removida
        assert_eq!(limpo.len(), 3);
    }

    #[test]
    fn test_secao_e_numeracao() {
        let blocos = vec![
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 200.0,
                    y1: 20.0,
                },
                bloco: Bloco::Titulo {
                    nivel: 1,
                    texto: "Resultados".into(),
                },
            },
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 25.0,
                    x1: 200.0,
                    y1: 40.0,
                },
                bloco: Bloco::Titulo {
                    nivel: 2,
                    texto: "Medidas".into(),
                },
            },
            BlocoNaPagina {
                pagina: 1,
                caixa: Caixa {
                    x0: 0.0,
                    y0: 50.0,
                    x1: 100.0,
                    y1: 100.0,
                },
                bloco: Bloco::Imagem {
                    caminho: "/fig/medida.png".into(),
                    legendas: vec!["Gráfico de barras".into()],
                },
            },
        ];

        let pedacos = pedacos_modais("doc-teste", &blocos);
        let fig = pedacos
            .iter()
            .find(|p| p.modalidade == Modalidade::Figura)
            .unwrap();

        assert_eq!(fig.secao, "Resultados > Medidas");
        assert_eq!(fig.texto, "[Figura 1] Gráfico de barras");
        assert!(fig.id.starts_with("fig-"));
    }

    #[test]
    fn test_figura_citada_na_resposta() {
        let modais = vec![
            PedacoModal {
                id: "txt-abc123".into(),
                modalidade: Modalidade::Texto,
                secao: "Intro".into(),
                pagina: Some(1),
                texto: "Texto introdutório".into(),
                origem: None,
            },
            PedacoModal {
                id: "fig-def456".into(),
                modalidade: Modalidade::Figura,
                secao: "Resultados".into(),
                pagina: Some(2),
                texto: "[Figura 2] Gráfico de desempenho".into(),
                origem: Some("/fig/desempenho.png".into()),
            },
            PedacoModal {
                id: "tab-ghi789".into(),
                modalidade: Modalidade::Tabela,
                secao: "Resultados".into(),
                pagina: Some(3),
                texto: "[Tabela 1] Dados brutos\n| A | B |\n|---|---|\n| 1 | 2 |".into(),
                origem: None,
            },
        ];

        let resposta = "Como mostra a Figura 2 e a tabela 1, os resultados são positivos.";
        let citas = citacoes(resposta, &modais);

        assert_eq!(citas.len(), 2);
        assert!(citas.contains(&"fig-def456".to_string()));
        assert!(citas.contains(&"tab-ghi789".to_string()));
        // Texto não deve aparecer
        assert!(!citas.iter().any(|c| c.starts_with("txt-")));
    }

    #[test]
    fn test_omml_fracao_e_potencia() {
        // x² em OMML
        let omml_sup = r#"<m:sSup><m:e><m:r><m:t>x</m:t></m:r></m:e><m:sup><m:r><m:t>2</m:t></m:r></m:sup></m:sSup>"#;
        let latex_sup = omml_para_latex(omml_sup);
        assert_eq!(latex_sup, "x^{2}");

        // a/b em OMML
        let omml_frac = r#"<m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f>"#;
        let latex_frac = omml_para_latex(omml_frac);
        assert_eq!(latex_frac, "\\frac{a}{b}");
    }

    #[test]
    fn test_equacoes_docx() {
        let xml = r#"
<w:document>
  <w:p>
    <m:oMath>
      <m:f><m:num><m:r><m:t>x</m:t></m:r></m:num><m:den><m:r><m:t>y</m:t></m:r></m:den></m:f>
    </m:oMath>
  </w:p>
  <w:p>
    <m:oMathPara>
      <m:oMath>
        <m:sSup><m:e><m:r><m:t>e</m:t></m:r></m:e><m:sup><m:r><m:t>i</m:t></m:r></m:sup></m:sSup>
      </m:oMath>
    </m:oMathPara>
  </w:p>
</w:document>"#;

        let eqs = equacoes_docx(xml);
        assert_eq!(eqs.len(), 2);
        assert_eq!(eqs[0], "\\frac{x}{y}");
        assert_eq!(eqs[1], "e^{i}");
    }

    #[test]
    fn figura_2_nao_casa_com_figura_21() {
        assert_eq!(mencao("veja a figura 21", "figura 2"), None);
        assert_eq!(mencao("figura 21 e figura 2.", "figura 2"), Some(12));
    }
}
