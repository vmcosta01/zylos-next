//! Retrato compacto da árvore de acessibilidade com refs estáveis.

use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Papéis que geram ref e linha interativa.
pub const PAPEIS_INTERATIVOS: &[&str] = &[
    "button",
    "link",
    "textbox",
    "searchbox",
    "checkbox",
    "radio",
    "combobox",
    "listbox",
    "option",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "switch",
    "tab",
    "slider",
    "spinbutton",
    "treeitem",
];

/// Os que mostram um texto que pode ser outro, diferente do nome (`aria-label`).
const PAPEIS_COM_TEXTO: &[&str] = &["button", "link", "menuitem", "tab"];

/// Papéis de conteúdo estrutural ou semântico.
pub const PAPEIS_DE_CONTEUDO: &[&str] = &[
    "heading",
    "img",
    "cell",
    "columnheader",
    "rowheader",
    "listitem",
    "article",
    "region",
    "main",
    "navigation",
    "dialog",
    "alert",
    "status",
    "paragraph",
];

/// Mapeamento durável entre `backendDOMNodeId` e ref textual.
#[derive(Default, Debug, Clone)]
pub struct Refs {
    /// Nó DOM -> ref.
    pub por_no: HashMap<i64, String>,
    /// Ref -> nó DOM.
    pub por_ref: HashMap<String, i64>,
    /// Próximo índice livre.
    pub proximo: u32,
}

impl Refs {
    /// Resolve `"e3"` ou `"@e3"` para o nó DOM correspondente.
    pub fn no_da_ref(&self, r: &str) -> Option<i64> {
        let chave = r.strip_prefix('@').unwrap_or(r);
        self.por_ref.get(chave).copied()
    }

    /// Quantidade de refs ativas.
    pub fn len(&self) -> usize {
        self.por_ref.len()
    }

    /// Se não há refs registradas.
    pub fn is_empty(&self) -> bool {
        self.por_ref.is_empty()
    }

    fn obter_ou_criar(&mut self, id: i64) -> String {
        if let Some(existente) = self.por_no.get(&id) {
            return existente.clone();
        }
        self.proximo += 1;
        let idx = self.proximo;
        let nome = format!("e{idx}");
        self.por_no.insert(id, nome.clone());
        self.por_ref.insert(nome.clone(), id);
        nome
    }
}

/// Opções de formatação do retrato.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Emite apenas linhas interativas (e headings como contexto).
    pub so_interativos: bool,
    /// Limite de linhas emitidas.
    pub max_linhas: usize,
    /// Tamanho máximo do nome antes de cortar.
    pub max_nome: usize,
}

impl Default for Opcoes {
    fn default() -> Self {
        Self {
            so_interativos: false,
            max_linhas: 400,
            max_nome: 100,
        }
    }
}

/// Gera o retrato textual da árvore de acessibilidade.
pub fn montar(arvore: &Value, refs: &mut Refs, op: &Opcoes) -> String {
    let nos = match arvore.get("nodes").and_then(Value::as_array) {
        Some(lista) => lista,
        None => return String::new(),
    };

    let mut indice: HashMap<&str, &Value> = HashMap::with_capacity(nos.len());
    for no in nos {
        if let Some(id) = no.get("nodeId").and_then(Value::as_str) {
            indice.insert(id, no);
        }
    }

    let mut raizes: Vec<&Value> = Vec::new();
    for no in nos {
        let tem_pai_valido = no
            .get("parentId")
            .and_then(Value::as_str)
            .map(|pid| indice.contains_key(pid))
            .unwrap_or(false);
        if !tem_pai_valido {
            raizes.push(no);
        }
    }

    let mut saida = String::new();
    let mut linhas_emitidas: usize = 0;
    let mut cortadas: usize = 0;
    let mut visitados: HashSet<String> = HashSet::new();

    // Pilha iterativa: (nó, nível de indentação lógico)
    let mut pilha: Vec<(&Value, usize)> = raizes.iter().rev().map(|n| (*n, 0)).collect();

    while let Some((no, nivel)) = pilha.pop() {
        let node_id = match no.get("nodeId").and_then(Value::as_str) {
            Some(id) => id,
            None => continue,
        };

        if !visitados.insert(node_id.to_string()) {
            continue;
        }

        let ignorado = no.get("ignored").and_then(Value::as_bool).unwrap_or(false);
        let papel = extrair_papel(no);
        let eh_none = matches!(
            papel.as_deref(),
            Some("none" | "generic" | "presentation" | "InlineTextBox" | "LineBreak")
        );

        let filhos: Vec<&Value> = no
            .get("childIds")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(|v| v.as_str())
                    .filter_map(|cid| indice.get(cid).copied())
                    .collect()
            })
            .unwrap_or_default();

        if ignorado || eh_none {
            // Filhos sobem um nível: mantêm a indentação do avô.
            for filho in filhos.into_iter().rev() {
                pilha.push((filho, nivel));
            }
            continue;
        }

        let nome = extrair_nome(no);
        let backend_id = no.get("backendDOMNodeId").and_then(Value::as_i64);
        let desabilitado = propriedade_bool(no, "disabled").unwrap_or(false);
        let checado = propriedade_bool(no, "checked").unwrap_or(false);
        let expandido = propriedade_bool(no, "expanded");
        let selecionado = propriedade_bool(no, "selected").unwrap_or(false);
        let valor = extrair_valor(no);
        let level = propriedade_i64(no, "level");

        let eh_interativo = papel
            .as_deref()
            .map(|p| PAPEIS_INTERATIVOS.contains(&p))
            .unwrap_or(false);
        let eh_conteudo = papel
            .as_deref()
            .map(|p| PAPEIS_DE_CONTEUDO.contains(&p))
            .unwrap_or(false);
        let eh_static_text = papel.as_deref() == Some("StaticText");
        let tem_nome = nome.as_ref().map(|n| !n.is_empty()).unwrap_or(false);

        let mut linha: Option<String> = None;

        if eh_static_text {
            if !op.so_interativos {
                if let Some(ref txt) = nome {
                    if !txt.is_empty() {
                        // Evita repetir o nome do pai imediato.
                        let repete_pai = no
                            .get("parentId")
                            .and_then(Value::as_str)
                            .and_then(|pid| indice.get(pid))
                            .and_then(|pai| extrair_nome(pai))
                            .as_ref()
                            .map(|pn| pn == txt)
                            .unwrap_or(false);
                        if !repete_pai {
                            linha = Some(format!(
                                "{}- texto \"{}\"",
                                indentacao(nivel),
                                formatar_nome(txt, op.max_nome)
                            ));
                        }
                    }
                }
            }
        } else if eh_interativo {
            let mut attrs: Vec<String> = Vec::new();
            if checado {
                attrs.push("[checked]".to_string());
            }
            if desabilitado {
                attrs.push("[disabled]".to_string());
            }
            if let Some(exp) = expandido {
                if exp {
                    attrs.push("[expanded]".to_string());
                } else {
                    attrs.push("[collapsed]".to_string());
                }
            }
            if selecionado {
                attrs.push("[selected]".to_string());
            }
            if let Some(ref v) = valor {
                attrs.push(format!("[value=\"{}\"]", escapar_aspas(v)));
            }

            let ref_tag = if !desabilitado {
                backend_id.map(|bid| {
                    let r = refs.obter_ou_criar(bid);
                    format!("[ref={r}]")
                })
            } else {
                None
            };

            let nome_fmt = nome
                .as_ref()
                .map(|n| format!("\"{}\"", formatar_nome(n, op.max_nome)))
                .unwrap_or_else(|| "\"\"".to_string());

            let papel_str = papel.as_deref().unwrap_or("unknown");
            let mut partes = vec![format!("{}- {} {}", indentacao(nivel), papel_str, nome_fmt)];
            if op.so_interativos && PAPEIS_COM_TEXTO.contains(&papel_str) {
                if let Some(t) = texto_fora_do_nome(&filhos, &indice, nome.as_deref()) {
                    partes.push(format!("texto \"{}\"", formatar_nome(&t, op.max_nome)));
                }
            }
            if let Some(rt) = ref_tag {
                partes.push(rt);
            }
            partes.extend(attrs);
            linha = Some(partes.join(" "));
        } else if eh_conteudo {
            if op.so_interativos {
                // Heading sempre aparece; outros conteúdos só se tiverem descendente interativo.
                let manter = papel.as_deref() == Some("heading")
                    || possui_descendente_interativo(no, &indice, &mut HashSet::new());
                if !manter {
                    for filho in filhos.into_iter().rev() {
                        pilha.push((filho, nivel + 1));
                    }
                    continue;
                }
            }
            let papel_str = papel.as_deref().unwrap_or("unknown");
            let mut base = if tem_nome {
                format!(
                    "{}- {} \"{}\"",
                    indentacao(nivel),
                    papel_str,
                    formatar_nome(nome.as_ref().unwrap(), op.max_nome)
                )
            } else {
                format!("{}- {}", indentacao(nivel), papel_str)
            };
            if papel.as_deref() == Some("heading") {
                if let Some(lv) = level {
                    base.push_str(&format!(" [level={lv}]"));
                }
            }
            linha = Some(base);
        } else if tem_nome {
            let papel_str = papel.as_deref().unwrap_or("unknown");
            linha = Some(format!(
                "{}- {} \"{}\"",
                indentacao(nivel),
                papel_str,
                formatar_nome(nome.as_ref().unwrap(), op.max_nome)
            ));
        } else {
            // Sem nome e não categorizado: filhos sobem.
            for filho in filhos.into_iter().rev() {
                pilha.push((filho, nivel));
            }
            continue;
        }

        if let Some(txt) = linha {
            if linhas_emitidas >= op.max_linhas {
                cortadas += 1;
            } else {
                if !saida.is_empty() {
                    saida.push('\n');
                }
                saida.push_str(&txt);
                linhas_emitidas += 1;
            }
        }

        for filho in filhos.into_iter().rev() {
            pilha.push((filho, nivel + 1));
        }
    }

    if cortadas > 0 {
        if !saida.is_empty() {
            saida.push('\n');
        }
        saida.push_str(&format!("… ({cortadas} linhas a mais cortadas)"));
    }

    saida
}

/// O texto que se vê dentro de um link ou botão, quando o nome dele não o diz.
fn texto_fora_do_nome(
    filhos: &[&Value],
    indice: &HashMap<&str, &Value>,
    nome: Option<&str>,
) -> Option<String> {
    let mut textos: Vec<String> = Vec::new();
    let mut vistos: HashSet<&str> = HashSet::new();
    let mut pilha: Vec<&Value> = filhos.iter().rev().copied().collect();
    while let Some(no) = pilha.pop() {
        let id = no.get("nodeId").and_then(Value::as_str).unwrap_or_default();
        let papel = extrair_papel(no).unwrap_or_default();
        // O que há dentro de outro botão ou link sai na linha dele.
        if !vistos.insert(id) || PAPEIS_INTERATIVOS.contains(&papel.as_str()) {
            continue;
        }
        if papel == "StaticText" {
            textos.extend(extrair_nome(no));
            continue;
        }
        let ids = no.get("childIds").and_then(Value::as_array);
        let abaixo = ids.into_iter().flatten().filter_map(Value::as_str);
        pilha.extend(abaixo.rev().filter_map(|c| indice.get(c).copied()));
    }
    let texto = textos.join(" ");
    // Só letras e números: espaço, seta e ícone não fazem um texto ser outro.
    let so_letras = |t: &str| -> String {
        t.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let visto = so_letras(&texto);
    (!visto.is_empty() && !so_letras(nome.unwrap_or_default()).contains(&visto)).then_some(texto)
}

fn extrair_papel(no: &Value) -> Option<String> {
    no.get("role")
        .and_then(|r| r.get("value"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn extrair_nome(no: &Value) -> Option<String> {
    no.get("name")
        .and_then(|n| n.get("value"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn extrair_valor(no: &Value) -> Option<String> {
    no.get("value")
        .and_then(|v| v.get("value"))
        .and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        })
}

fn propriedade_bool(no: &Value, nome: &str) -> Option<bool> {
    no.get("properties")
        .and_then(Value::as_array)
        .and_then(|props| {
            props.iter().find(|p| {
                p.get("name")
                    .and_then(Value::as_str)
                    .map(|n| n == nome)
                    .unwrap_or(false)
            })
        })
        .and_then(|p| p.get("value"))
        .and_then(|v| v.get("value"))
        // `checked` e `pressed` são tristate e vêm como texto ("true", "false", "mixed").
        .and_then(|v| {
            v.as_bool()
                .or_else(|| v.as_str().map(|t| t == "true" || t == "mixed"))
        })
}

fn propriedade_i64(no: &Value, nome: &str) -> Option<i64> {
    no.get("properties")
        .and_then(Value::as_array)
        .and_then(|props| {
            props.iter().find(|p| {
                p.get("name")
                    .and_then(Value::as_str)
                    .map(|n| n == nome)
                    .unwrap_or(false)
            })
        })
        .and_then(|p| p.get("value"))
        .and_then(|v| v.get("value"))
        .and_then(Value::as_i64)
}

fn possui_descendente_interativo(
    no: &Value,
    indice: &HashMap<&str, &Value>,
    vistos: &mut HashSet<String>,
) -> bool {
    let node_id = match no.get("nodeId").and_then(Value::as_str) {
        Some(id) => id,
        None => return false,
    };
    if !vistos.insert(node_id.to_string()) {
        return false;
    }

    let papel = extrair_papel(no);
    if papel
        .as_deref()
        .map(|p| PAPEIS_INTERATIVOS.contains(&p))
        .unwrap_or(false)
    {
        return true;
    }

    if let Some(filhos) = no.get("childIds").and_then(Value::as_array) {
        for cid in filhos {
            if let Some(id) = cid.as_str() {
                if let Some(filho) = indice.get(id) {
                    if possui_descendente_interativo(filho, indice, vistos) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn indentacao(nivel: usize) -> String {
    "  ".repeat(nivel)
}

fn formatar_nome(nome: &str, max: usize) -> String {
    let colapsado: String = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    let escapado = escapar_aspas(&colapsado);
    if escapado.chars().count() > max {
        let truncado: String = escapado.chars().take(max).collect();
        format!("{truncado}…")
    } else {
        escapado
    }
}

fn escapar_aspas(s: &str) -> String {
    s.replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn arvore_exemplo() -> Value {
        json!({
            "nodes": [
                {
                    "nodeId": "1",
                    "ignored": false,
                    "role": {"type": "role", "value": "RootWebArea"},
                    "name": {"value": "Loja"},
                    "childIds": ["2", "3", "4", "8", "9", "11"]
                },
                {
                    "nodeId": "2",
                    "ignored": false,
                    "role": {"type": "role", "value": "heading"},
                    "name": {"value": "Bem-vindo"},
                    "properties": [{"name": "level", "value": {"value": 1}}],
                    "parentId": "1"
                },
                {
                    "nodeId": "3",
                    "ignored": false,
                    "role": {"type": "role", "value": "link"},
                    "name": {"value": "Entrar"},
                    "backendDOMNodeId": 100,
                    "parentId": "1"
                },
                {
                    "nodeId": "4",
                    "ignored": false,
                    "role": {"type": "role", "value": "generic"},
                    "name": {"value": ""},
                    "childIds": ["5", "6", "7"],
                    "parentId": "1"
                },
                {
                    "nodeId": "5",
                    "ignored": false,
                    "role": {"type": "role", "value": "textbox"},
                    "name": {"value": "E-mail"},
                    "value": {"value": "teste@exemplo.com"},
                    "backendDOMNodeId": 101,
                    "parentId": "4"
                },
                {
                    "nodeId": "6",
                    "ignored": false,
                    "role": {"type": "role", "value": "checkbox"},
                    "name": {"value": "Lembrar"},
                    "properties": [{"name": "checked", "value": {"value": true}}],
                    "backendDOMNodeId": 102,
                    "parentId": "4"
                },
                {
                    "nodeId": "7",
                    "ignored": false,
                    "role": {"type": "role", "value": "button"},
                    "name": {"value": "Enviar"},
                    "properties": [{"name": "disabled", "value": {"value": true}}],
                    "backendDOMNodeId": 103,
                    "parentId": "4"
                },
                {
                    "nodeId": "8",
                    "ignored": false,
                    "role": {"type": "role", "value": "button"},
                    "name": {"value": "Comprar"},
                    "backendDOMNodeId": 104,
                    "parentId": "1"
                },
                {
                    "nodeId": "9",
                    "ignored": true,
                    "role": {"type": "role", "value": "generic"},
                    "childIds": ["10"],
                    "parentId": "1"
                },
                {
                    "nodeId": "10",
                    "ignored": false,
                    "role": {"type": "role", "value": "button"},
                    "name": {"value": "Ajuda"},
                    "backendDOMNodeId": 105,
                    "parentId": "9"
                },
                {
                    "nodeId": "11",
                    "ignored": false,
                    "role": {"type": "role", "value": "StaticText"},
                    "name": {"value": "Texto solto"},
                    "parentId": "1"
                }
            ]
        })
    }

    #[test]
    fn interactive_roles_ganham_ref() {
        let arvore = arvore_exemplo();
        let mut refs = Refs::default();
        let op = Opcoes::default();
        let texto = montar(&arvore, &mut refs, &op);

        assert!(texto.contains("[ref=e1]"), "link deve ter ref");
        assert!(texto.contains("[ref=e2]"), "textbox deve ter ref");
        assert!(texto.contains("[ref=e3]"), "checkbox deve ter ref");
        assert!(texto.contains("[ref=e4]"), "Comprar deve ter ref");
        assert!(texto.contains("[ref=e5]"), "Ajuda deve ter ref");
        assert!(texto.contains("[disabled]"), "Enviar deve estar disabled");
        assert!(
            !texto.contains("Enviar")
                || !texto
                    .lines()
                    .any(|l| l.contains("Enviar") && l.contains("[ref=")),
            "botão disabled não pode ter ref"
        );
        // heading não deve ganhar ref
        for linha in texto.lines() {
            if linha.contains("heading") {
                assert!(!linha.contains("[ref="), "heading não pode ter ref");
            }
        }
    }

    #[test]
    fn refs_duraveis_entre_snapshots() {
        let arvore1 = arvore_exemplo();
        let mut refs = Refs::default();
        let op = Opcoes::default();
        let _t1 = montar(&arvore1, &mut refs, &op);

        // Segunda árvore com botão novo no começo.
        let mut arvore2 = arvore_exemplo();
        if let Some(nodes) = arvore2.get_mut("nodes").and_then(Value::as_array_mut) {
            nodes.insert(
                1,
                json!({
                    "nodeId": "99",
                    "ignored": false,
                    "role": {"type": "role", "value": "button"},
                    "name": {"value": "Novo"},
                    "backendDOMNodeId": 200,
                    "parentId": "1"
                }),
            );
            // Atualiza childIds da raiz para incluir o novo nó.
            if let Some(raiz) = nodes.iter_mut().find(|n| {
                n.get("nodeId")
                    .and_then(Value::as_str)
                    .map(|id| id == "1")
                    .unwrap_or(false)
            }) {
                if let Some(children) = raiz.get_mut("childIds").and_then(Value::as_array_mut) {
                    children.insert(0, json!("99"));
                }
            }
        }

        let t2 = montar(&arvore2, &mut refs, &op);

        // Refs antigas devem persistir.
        assert_eq!(refs.no_da_ref("@e1"), Some(100));
        assert_eq!(refs.no_da_ref("@e2"), Some(101));
        assert_eq!(refs.no_da_ref("@e3"), Some(102));
        assert_eq!(refs.no_da_ref("@e4"), Some(104));
        assert_eq!(refs.no_da_ref("@e5"), Some(105));
        // Novo botão recebe a próxima ref.
        assert_eq!(refs.no_da_ref("@e6"), Some(200));
        assert!(t2.contains("[ref=e6]"));
    }

    #[test]
    fn retrato_curto_mostra_o_texto_que_o_nome_esconde() {
        let no = |id: &str, papel: &str, nome: &str, filhos: &[&str]| {
            json!({"nodeId": id, "ignored": papel == "none", "role": {"value": papel},
                "name": {"value": nome}, "childIds": filhos, "backendDOMNodeId": 1})
        };
        let arvore = json!({"nodes": [
            no("1", "RootWebArea", "", &["2", "5", "7"]),
            no("2", "link", "Navigation category", &["3"]),
            no("3", "none", "", &["4"]),
            no("4", "StaticText", " Computers ", &[]),
            no("5", "link", "Carrinho com 2 itens", &["6"]),
            no("6", "StaticText", "CARRINHO \u{203a}", &[]),
            no("7", "button", "Fechar", &["8"]),
            no("8", "StaticText", "\u{00d7}", &[]),
        ]});
        let op = Opcoes {
            so_interativos: true,
            ..Default::default()
        };
        let curto = montar(&arvore, &mut Refs::default(), &op);
        let linhas: Vec<&str> = curto.lines().map(str::trim).collect();
        assert_eq!(
            linhas,
            [
                r#"- link "Navigation category" texto "Computers" [ref=e1]"#,
                r#"- link "Carrinho com 2 itens" [ref=e1]"#,
                r#"- button "Fechar" [ref=e1]"#,
            ]
        );
    }

    #[test]
    fn ignorado_sobe_os_filhos() {
        let arvore = arvore_exemplo();
        let mut refs = Refs::default();
        let op = Opcoes::default();
        let texto = montar(&arvore, &mut refs, &op);

        // "Ajuda" deve estar no mesmo nível que "Comprar" (ambos filhos diretos da raiz após ignored subir).
        let linhas: Vec<&str> = texto.lines().collect();
        let linha_comprar = linhas.iter().find(|l| l.contains("Comprar")).unwrap();
        let linha_ajuda = linhas.iter().find(|l| l.contains("Ajuda")).unwrap();
        let indent_comprar = linha_comprar.len() - linha_comprar.trim_start().len();
        let indent_ajuda = linha_ajuda.len() - linha_ajuda.trim_start().len();
        assert_eq!(
            indent_comprar, indent_ajuda,
            "filho de ignored deve subir nível"
        );
    }

    #[test]
    fn so_interativos_encolhe() {
        let arvore = arvore_exemplo();
        let mut refs_full = Refs::default();
        let op_full = Opcoes::default();
        let texto_full = montar(&arvore, &mut refs_full, &op_full);

        let mut refs_inter = Refs::default();
        let op_inter = Opcoes {
            so_interativos: true,
            ..Opcoes::default()
        };
        let texto_inter = montar(&arvore, &mut refs_inter, &op_inter);

        assert!(
            texto_inter.lines().count() < texto_full.lines().count(),
            "modo interativo deve ter menos linhas"
        );
        assert!(
            texto_inter.contains("heading"),
            "heading deve permanecer no modo interativo"
        );
        assert!(
            !texto_inter.contains("- texto"),
            "StaticText não deve aparecer no modo interativo"
        );
    }

    #[test]
    fn corta_em_max_linhas() {
        let arvore = arvore_exemplo();
        let mut refs = Refs::default();
        let op = Opcoes {
            max_linhas: 3,
            ..Opcoes::default()
        };
        let texto = montar(&arvore, &mut refs, &op);
        let ultima = texto.lines().last().unwrap();
        assert!(
            ultima.starts_with("… ("),
            "deve terminar com aviso de corte"
        );
        assert!(ultima.contains("linhas a mais cortadas"));
    }

    #[test]
    fn escapa_aspas_e_corta_nome() {
        let arvore = json!({
            "nodes": [
                {
                    "nodeId": "1",
                    "ignored": false,
                    "role": {"type": "role", "value": "button"},
                    "name": {"value": "Botão \"grande\" com nome muito longo que deve ser cortado"},
                    "backendDOMNodeId": 300
                }
            ]
        });
        let mut refs = Refs::default();
        let op = Opcoes {
            max_nome: 20,
            ..Opcoes::default()
        };
        let texto = montar(&arvore, &mut refs, &op);
        assert!(texto.contains("\\\""), "aspas devem ser escapadas");
        assert!(texto.contains("…"), "nome longo deve ser cortado");
    }

    #[test]
    fn tolera_ciclo() {
        let arvore = json!({
            "nodes": [
                {
                    "nodeId": "A",
                    "ignored": false,
                    "role": {"type": "role", "value": "generic"},
                    "childIds": ["B"]
                },
                {
                    "nodeId": "B",
                    "ignored": false,
                    "role": {"type": "role", "value": "generic"},
                    "childIds": ["A"]
                }
            ]
        });
        let mut refs = Refs::default();
        let op = Opcoes::default();
        // Não deve travar nem entrar em loop infinito.
        let _texto = montar(&arvore, &mut refs, &op);
    }

    #[test]
    fn economia_contra_html() {
        let arvore = arvore_exemplo();
        let mut refs = Refs::default();
        let op = Opcoes::default();
        let retrato = montar(&arvore, &mut refs, &op);
        let tokens_retrato = zylos_tokens::estimar(&retrato);

        let html = r#"<!DOCTYPE html>
<html lang="pt-BR">
<head><meta charset="UTF-8"><title>Loja</title></head>
<body>
  <h1>Bem-vindo</h1>
  <a href="/entrar">Entrar</a>
  <form>
    <label for="email">E-mail</label>
    <input type="email" id="email" name="email" value="teste@exemplo.com" />
    <label><input type="checkbox" name="lembrar" checked /> Lembrar</label>
    <button type="submit" disabled>Enviar</button>
  </form>
  <button type="button">Comprar</button>
  <div style="display:none"><button type="button">Ajuda</button></div>
  <p>Texto solto</p>
</body>
</html>"#;
        let tokens_html = zylos_tokens::estimar(html);

        assert!(
            tokens_retrato < tokens_html,
            "retrato ({tokens_retrato}) deve usar menos tokens que HTML ({tokens_html})"
        );
    }
}
