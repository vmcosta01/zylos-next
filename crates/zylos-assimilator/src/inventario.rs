//! Inventário de arquivos por conteúdo: renomear e mover não viram
//! "sumiu + novo" quando o conteúdo (ou quase todo ele) continua o mesmo.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Teto de arquivos por inventário.
const MAX_ARQUIVOS: usize = 20_000;
/// Acima deste tamanho, não se guarda o hash das linhas.
const MAX_LINHAS_BYTES: u64 = 1_048_576;
/// Semelhança mínima de linhas para considerar o mesmo arquivo alterado.
const SEMELHANCA_MINIMA: f64 = 0.6;
/// Acima deste número de pares (antes x depois), a etapa de semelhança é pulada.
const MAX_PARES_SEMELHANCA: usize = 250_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Caminho relativo à raiz, sempre com `/`.
    pub caminho: String,
    /// SHA-256 do conteúdo, em hexadecimal.
    pub hash: String,
    /// Tamanho em bytes.
    pub bytes: u64,
    /// Hash de 64 bits de cada linha não vazia, sem espaços nas pontas.
    /// Em ordem crescente. Só em arquivos de texto de até 1 MB.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linhas: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mudanca {
    Igual,
    Movido {
        de: String,
        para: String,
    },
    Alterado {
        caminho: String,
    },
    MovidoEAlterado {
        de: String,
        para: String,
        semelhanca: f64,
    },
    Novo {
        caminho: String,
    },
    Sumiu {
        caminho: String,
    },
}

/// Inventaria `raiz` recursivamente, sem seguir links, pulando `.git`, `target`
/// e `node_modules`. Ordenado por caminho. Erro se passar de 20 mil arquivos.
pub fn inventariar(raiz: &Path) -> io::Result<Vec<Item>> {
    let mut itens = Vec::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        let mut entradas: Vec<PathBuf> = Vec::new();
        for entrada in std::fs::read_dir(&dir)? {
            let entrada = entrada?;
            let caminho = entrada.path();
            if entrada.file_type()?.is_dir() {
                if caminho
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|nome| matches!(nome, ".git" | "target" | "node_modules"))
                {
                    continue;
                }
                entradas.push(caminho);
            } else if entrada.file_type()?.is_file() {
                if itens.len() >= MAX_ARQUIVOS {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("mais de {MAX_ARQUIVOS} arquivos em {}", raiz.display()),
                    ));
                }
                itens.push(ler_item(raiz, &caminho)?);
            }
        }
        entradas.sort();
        pilha.extend(entradas.into_iter().rev());
    }
    itens.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(itens)
}

fn ler_item(raiz: &Path, caminho: &Path) -> io::Result<Item> {
    let mut hasher = Sha256::new();
    let mut bytes = 0_u64;
    let mut texto = Vec::new();
    let mut arquivo = std::fs::File::open(caminho)?;
    let mut buffer = [0_u8; 8192];
    loop {
        let lidos = arquivo.read(&mut buffer)?;
        if lidos == 0 {
            break;
        }
        hasher.update(&buffer[..lidos]);
        bytes += lidos as u64;
        if bytes <= MAX_LINHAS_BYTES {
            texto.extend_from_slice(&buffer[..lidos]);
        }
    }
    let hash = hex::encode(hasher.finalize());
    let linhas = if bytes <= MAX_LINHAS_BYTES {
        hashes_de_linhas(&texto)
    } else {
        Vec::new()
    };
    let relativo = caminho.strip_prefix(raiz).unwrap_or(caminho);
    let caminho = relativo
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    Ok(Item {
        caminho,
        hash,
        bytes,
        linhas,
    })
}

fn hashes_de_linhas(texto: &[u8]) -> Vec<u64> {
    let Ok(texto) = std::str::from_utf8(texto) else {
        return Vec::new();
    };
    let mut linhas: Vec<u64> = texto
        .lines()
        .filter_map(|linha| {
            let linha = linha.trim();
            if linha.is_empty() {
                None
            } else {
                let mut hasher = DefaultHasher::new();
                linha.hash(&mut hasher);
                Some(hasher.finish())
            }
        })
        .collect();
    linhas.sort_unstable();
    linhas
}

/// Compara dois inventários. Primeiro casa por caminho; depois, entre os que
/// sobraram, por hash (mesmo conteúdo); depois por semelhança de linhas.
/// O resto é `Novo` ou `Sumiu`. `Igual` não carrega caminho e pode ser omitido.
pub fn comparar(antes: &[Item], depois: &[Item]) -> Vec<Mudanca> {
    let mut resultado = Vec::new();
    let mut livres: BTreeMap<&str, &Item> =
        depois.iter().map(|d| (d.caminho.as_str(), d)).collect();

    let mut sobras_antes: Vec<&Item> = Vec::new();
    for item in antes {
        match livres.remove(item.caminho.as_str()) {
            Some(d) if d.hash == item.hash => resultado.push(Mudanca::Igual),
            Some(_) => resultado.push(Mudanca::Alterado {
                caminho: item.caminho.clone(),
            }),
            None => sobras_antes.push(item),
        }
    }

    // Mesmo hash: Movido. Com cópias repetidas, prefere o mesmo nome de
    // arquivo e depois a ordem alfabética; cada item é usado uma vez.
    let mut por_hash: HashMap<&str, Vec<&Item>> = HashMap::new();
    for d in livres.values().filter(|d| d.bytes > 0) {
        por_hash.entry(d.hash.as_str()).or_default().push(d);
    }
    sobras_antes.retain(|item| {
        let Some(candidatos) = por_hash.get_mut(item.hash.as_str()) else {
            return true;
        };
        if candidatos.is_empty() {
            return true;
        }
        let i = candidatos
            .iter()
            .position(|d| nome(&d.caminho) == nome(&item.caminho))
            .unwrap_or(0);
        let d = candidatos.remove(i);
        livres.remove(d.caminho.as_str());
        resultado.push(Mudanca::Movido {
            de: item.caminho.clone(),
            para: d.caminho.clone(),
        });
        false
    });

    // Semelhança de linhas (Jaccard em multiconjunto), maior primeiro.
    if sobras_antes.len().saturating_mul(livres.len()) <= MAX_PARES_SEMELHANCA {
        let mut pares: Vec<(f64, &Item, &Item)> = Vec::new();
        for a in &sobras_antes {
            for d in livres.values() {
                let semelhanca = semelhanca_linhas(&a.linhas, &d.linhas);
                if semelhanca >= SEMELHANCA_MINIMA {
                    pares.push((semelhanca, a, d));
                }
            }
        }
        pares.sort_by(|x, y| {
            y.0.total_cmp(&x.0)
                .then_with(|| x.1.caminho.cmp(&y.1.caminho))
                .then_with(|| x.2.caminho.cmp(&y.2.caminho))
        });
        let mut casados: HashSet<&str> = HashSet::new();
        for (semelhanca, a, d) in pares {
            if casados.contains(a.caminho.as_str()) || !livres.contains_key(d.caminho.as_str()) {
                continue;
            }
            casados.insert(&a.caminho);
            livres.remove(d.caminho.as_str());
            resultado.push(Mudanca::MovidoEAlterado {
                de: a.caminho.clone(),
                para: d.caminho.clone(),
                semelhanca,
            });
        }
        sobras_antes.retain(|a| !casados.contains(a.caminho.as_str()));
    }

    resultado.extend(sobras_antes.iter().map(|a| Mudanca::Sumiu {
        caminho: a.caminho.clone(),
    }));
    resultado.extend(livres.values().map(|d| Mudanca::Novo {
        caminho: d.caminho.clone(),
    }));
    resultado
}

fn nome(caminho: &str) -> &str {
    caminho.rsplit('/').next().unwrap_or(caminho)
}

/// Interseção sobre união de duas listas já ordenadas. Tamanhos distantes nem são comparados.
fn semelhanca_linhas(a: &[u64], b: &[u64]) -> f64 {
    let (menor, maior) = (a.len().min(b.len()), a.len().max(b.len()));
    if menor == 0 || (menor as f64) < SEMELHANCA_MINIMA * maior as f64 {
        return 0.0;
    }
    let (mut i, mut j, mut comuns) = (0, 0, 0_usize);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                comuns += 1;
                i += 1;
                j += 1;
            }
        }
    }
    comuns as f64 / (a.len() + b.len() - comuns) as f64
}

/// Resumo em uma linha: contagens por tipo de mudança.
pub fn resumo(mudancas: &[Mudanca]) -> String {
    let mut iguais = 0;
    let mut movidos = 0;
    let mut alterados = 0;
    let mut movidos_alterados = 0;
    let mut novos = 0;
    let mut sumiram = 0;
    for mudanca in mudancas {
        match mudanca {
            Mudanca::Igual => iguais += 1,
            Mudanca::Movido { .. } => movidos += 1,
            Mudanca::Alterado { .. } => alterados += 1,
            Mudanca::MovidoEAlterado { .. } => movidos_alterados += 1,
            Mudanca::Novo { .. } => novos += 1,
            Mudanca::Sumiu { .. } => sumiram += 1,
        }
    }
    format!( "{iguais} iguais, {movidos} movidos, {alterados} alterados, {movidos_alterados} movidos e alterados, {novos} novos, {sumiram} sumiram" )
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn escrever(raiz: &Path, caminho: &str, conteudo: &str) {
        let destino = raiz.join(caminho);
        if let Some(pai) = destino.parent() {
            fs::create_dir_all(pai).unwrap();
        }
        fs::write(&destino, conteudo).unwrap();
    }
    fn inventariar_ok(raiz: &Path) -> Vec<Item> {
        inventariar(raiz).unwrap()
    }
    #[test]
    fn renomear_eh_movido() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "a.txt", "conteudo\n");
        let antes = inventariar_ok(dir.path());
        fs::rename(dir.path().join("a.txt"), dir.path().join("b.txt")).unwrap();
        let depois = inventariar_ok(dir.path());
        let mudancas = comparar(&antes, &depois);
        assert_eq!(
            mudancas,
            vec![Mudanca::Movido {
                de: "a.txt".into(),
                para: "b.txt".into()
            }]
        );
    }
    #[test]
    fn mover_de_pasta_eh_movido() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "sub/a.txt", "conteudo\n");
        let antes = inventariar_ok(dir.path());
        fs::rename(dir.path().join("sub/a.txt"), dir.path().join("a.txt")).unwrap();
        let depois = inventariar_ok(dir.path());
        assert_eq!(
            comparar(&antes, &depois),
            vec![Mudanca::Movido {
                de: "sub/a.txt".into(),
                para: "a.txt".into()
            }]
        );
    }
    #[test]
    fn mover_e_mudar_uma_linha_eh_movido_e_alterado() {
        let dir = tempfile::tempdir().unwrap();
        let mut texto = String::new();
        for i in 0..10 {
            texto.push_str(&format!("linha {i}\n"));
        }
        escrever(dir.path(), "a.txt", &texto);
        let antes = inventariar_ok(dir.path());
        let mut novo = texto.clone();
        novo.replace_range(0..6, "linha X");
        escrever(dir.path(), "b.txt", &novo);
        fs::remove_file(dir.path().join("a.txt")).unwrap();
        let depois = inventariar_ok(dir.path());
        let mudancas = comparar(&antes, &depois);
        assert_eq!(mudancas.len(), 1);
        match &mudancas[0] {
            Mudanca::MovidoEAlterado {
                de,
                para,
                semelhanca,
            } => {
                assert_eq!(de, "a.txt");
                assert_eq!(para, "b.txt");
                assert!((0.6..=1.0).contains(semelhanca));
            }
            outro => panic!("esperava MovidoEAlterado, veio {outro:?}"),
        }
    }
    #[test]
    fn trocar_dois_arquivos_de_lugar_eh_dois_alterados() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "a.txt", "conteudo A\n");
        escrever(dir.path(), "b.txt", "conteudo B\n");
        let antes = inventariar_ok(dir.path());
        escrever(dir.path(), "a.txt", "conteudo B\n");
        escrever(dir.path(), "b.txt", "conteudo A\n");
        let depois = inventariar_ok(dir.path());
        let mudancas = comparar(&antes, &depois);
        assert_eq!(
            mudancas,
            vec![
                Mudanca::Alterado {
                    caminho: "a.txt".into()
                },
                Mudanca::Alterado {
                    caminho: "b.txt".into()
                },
            ]
        );
    }
    #[test]
    fn copias_repetidas_prefere_mesmo_nome() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "x/a.txt", "mesmo\n");
        escrever(dir.path(), "y/a.txt", "mesmo\n");
        let antes = inventariar_ok(dir.path());
        fs::remove_file(dir.path().join("x/a.txt")).unwrap();
        escrever(dir.path(), "z/a.txt", "mesmo\n");
        let depois = inventariar_ok(dir.path());
        let mudancas = comparar(&antes, &depois);
        assert_eq!(
            mudancas,
            vec![
                Mudanca::Igual,
                Mudanca::Movido {
                    de: "x/a.txt".into(),
                    para: "z/a.txt".into()
                },
            ]
        );
    }
    #[test]
    fn vazio_nunca_casa_por_conteudo() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "a.txt", "");
        let antes = inventariar_ok(dir.path());
        fs::remove_file(dir.path().join("a.txt")).unwrap();
        escrever(dir.path(), "b.txt", "");
        let depois = inventariar_ok(dir.path());
        assert_eq!(
            comparar(&antes, &depois),
            vec![
                Mudanca::Sumiu {
                    caminho: "a.txt".into()
                },
                Mudanca::Novo {
                    caminho: "b.txt".into()
                },
            ]
        );
    }
    #[test]
    fn resultado_estavel_em_duas_chamadas() {
        let dir = tempfile::tempdir().unwrap();
        escrever(dir.path(), "a.txt", "um\n");
        escrever(dir.path(), "b.txt", "dois\n");
        let antes = inventariar_ok(dir.path());
        escrever(dir.path(), "c.txt", "um\n");
        fs::remove_file(dir.path().join("a.txt")).unwrap();
        escrever(dir.path(), "b.txt", "dois alterado\n");
        let depois = inventariar_ok(dir.path());
        assert_eq!(comparar(&antes, &depois), comparar(&antes, &depois));
    }
    #[test]
    fn resumo_em_uma_linha() {
        let mudancas = vec![
            Mudanca::Igual,
            Mudanca::Movido {
                de: "a".into(),
                para: "b".into(),
            },
            Mudanca::Alterado {
                caminho: "c".into(),
            },
            Mudanca::Novo {
                caminho: "d".into(),
            },
            Mudanca::Sumiu {
                caminho: "e".into(),
            },
        ];
        assert_eq!(
            resumo(&mudancas),
            "1 iguais, 1 movidos, 1 alterados, 0 movidos e alterados, 1 novos, 1 sumiram"
        );
    }
}
