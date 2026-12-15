<!-- modelo: z-ai/glm-5.3[1m] -->
// usos da parte 2
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use serde_json::json;
use crate::arquivos::{resolver, raiz};
use crate::pontos::guardar_antes;
use crate::armazem::Armazem;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Saida};

/// Caminhos que o patch toca (Add/Delete/Update/Move), ordenados e sem repetidos.
/// Tolera patches inválidos: olha só as linhas de cabeçalho.
pub fn caminhos_do_patch(texto: &str) -> Vec<String> {
    let mut achados = BTreeSet::new();
    for linha in texto.lines() {
        let linha = linha.trim();
        for pref in [
            "*** Add File:",
            "*** Delete File:",
            "*** Update File:",
            "*** Move to:",
        ] {
            if let Some(resto) = linha.strip_prefix(pref) {
                let caminho = resto.trim();
                if !caminho.is_empty() {
                    achados.insert(caminho.to_string());
                }
                break;
            }
        }
    }
    achados.into_iter().collect()
}

/// Área onde o patch é aplicado: disco local ou armazém.
trait Area {
    /// Lê um arquivo relativo; None = não existe; erro se não for UTF-8.
    fn ler(&self, rel: &str) -> Result<Option<String>, String>;
    /// Grava um arquivo relativo (criando pastas pais quando preciso).
    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String>;
    /// Apaga um arquivo relativo.
    fn apagar(&self, rel: &str) -> Result<(), String>;
}

/// Área de disco local: resolve caminhos, guarda foto antes de mexer.
struct Disco {
    raiz: PathBuf,
    id_execucao: String,
}

impl Disco {
    fn resolver_local(&self, rel: &str) -> Result<PathBuf, String> {
        resolver(&self.raiz, rel).map_err(|e| e.to_string())
    }
}

impl Area for Disco {
    fn ler(&self, rel: &str) -> Result<Option<String>, String> {
        let caminho = self.resolver_local(rel)?;
        if !caminho.exists() {
            return Ok(None);
        }
        if caminho.is_dir() {
            return Err(format!("{rel} é uma pasta, não um arquivo"));
        }
        let bytes = std::fs::read(&caminho)
            .map_err(|e| format!("não deu para ler {rel}: {e}"))?;
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("{rel} não é um arquivo de texto (UTF-8)"))
    }

    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String> {
        let caminho = self.resolver_local(rel)?;
        guardar_antes(&self.id_execucao, &self.raiz, &caminho);
        if let Some(pai) = caminho.parent() {
            std::fs::create_dir_all(pai)
                .map_err(|e| format!("não deu para criar as pastas de {rel}: {e}"))?;
        }
        std::fs::write(&caminho, texto.as_bytes())
            .map_err(|e| format!("não deu para gravar {rel}: {e}"))
    }

    fn apagar(&self, rel: &str) -> Result<(), String> {
        let caminho = self.resolver_local(rel)?;
        if !caminho.exists() {
            return Ok(());
        }
        guardar_antes(&self.id_execucao, &self.raiz, &caminho);
        std::fs::remove_file(&caminho)
            .map_err(|e| format!("não deu para apagar {rel}: {e}"))
    }
}

/// Área dentro de um armazém (sem acesso direto ao disco).
struct NoArmazem(Arc<dyn Armazem>);

impl Area for NoArmazem {
    fn ler(&self, rel: &str) -> Result<Option<String>, String> {
        let existe = self
            .0
            .metadados(rel)
            .map_err(|e| format!("não deu para ver metadados de {rel}: {e}"))?;
        if existe.is_none() {
            return Ok(None);
        }
        let bytes = self
            .0
            .ler(rel)
            .map_err(|e| format!("não deu para ler {rel}: {e}"))?;
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("{rel} não é um arquivo de texto (UTF-8)"))
    }

    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String> {
        self.0
            .escrever(rel, texto.as_bytes())
            .map_err(|e| format!("não deu para gravar {rel}: {e}"))
    }

    fn apagar(&self, rel: &str) -> Result<(), String> {
        let existe = self
            .0
            .metadados(rel)
            .map_err(|e| format!("não deu para ver metadados de {rel}: {e}"))?;
        if existe.is_none() {
            return Ok(());
        }
        self.0
            .apagar(rel)
            .map(|_| ())
            .map_err(|e| format!("não deu para apagar {rel}: {e}"))
    }
}

/// Resumo do que o patch fez.
#[derive(Debug, Default, serde::Serialize)]
pub struct Resumo {
    pub criados: Vec<String>,
    pub mudados: Vec<String>,
    pub apagados: Vec<String>,
    pub movidos: Vec<(String, String)>,
}

/// Uma escrita final: None = apagar o rel.
type Escrita = (String, Option<String>);

/// Aplica as operações em duas fases: primeira tudo em memória,
/// depois grava; se uma gravação falhar, desfaz tudo.
fn aplicar_em(
    area: &dyn Area,
    ops: &[Operacao],
    falhar_na_escrita: Option<usize>,
) -> Result<Resumo, String> {
    let mut originais: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    let mut escritas: Vec<Escrita> = Vec::new();
    let mut resumo = Resumo::default();

    // Fase 1: tudo em memória, nada toca o disco.
    let fase1 = || -> Result<(), String> {
        for op in ops {
            match op {
                Operacao::Criar { caminho, conteudo } => {
                    if !originais.contains_key(caminho) {
                        let atual = area.ler(caminho)?;
                        if atual.is_some() {
                            return Err(format!("{caminho} já existe"));
                        }
                        originais.insert(caminho.clone(), None);
                    }
                    escritas.push((caminho.clone(), Some(conteudo.clone())));
                    resumo.criados.push(caminho.clone());
                }
                Operacao::Apagar { caminho } => {
                    if !originais.contains_key(caminho) {
                        let atual = area.ler(caminho)?;
                        if atual.is_none() {
                            return Err(format!("{caminho} não existe"));
                        }
                        originais.insert(caminho.clone(), atual);
                    }
                    escritas.push((caminho.clone(), None));
                    resumo.apagados.push(caminho.clone());
                }
                Operacao::Mudar { caminho, mover_para, trechos } => {
                    if !originais.contains_key(caminho) {
                        let atual = area.ler(caminho)?;
                        if atual.is_none() {
                            return Err(format!("{caminho} não existe"));
                        }
                        originais.insert(caminho.clone(), atual);
                    }
                    let original = originais.get(caminho).cloned().flatten().unwrap_or_default();
                    let novo = aplicar_trechos(caminho, &original, trechos)?;
                    match mover_para {
                        Some(destino) => {
                            if !originais.contains_key(destino) {
                                let atual = area.ler(destino)?;
                                if atual.is_some() {
                                    return Err(format!("{destino} já existe"));
                                }
                                originais.insert(destino.clone(), None);
                            }
                            escritas.push((destino.clone(), Some(novo)));
                            escritas.push((caminho.clone(), None));
                            resumo.movidos.push((caminho.clone(), destino.clone()));
                        }
                        None => {
                            escritas.push((caminho.clone(), Some(novo)));
                            resumo.mudados.push(caminho.clone());
                        }
                    }
                }
            }
        }
        Ok(())
    };

    if let Err(motivo) = fase1() {
        return Err(format!("nada foi alterado: {motivo}"));
    }

    // Fase 2: grava na ordem; se algo falha, desfaz tudo de trás para frente.
    let mut feitas: Vec<Escrita> = Vec::new();
    for (i, (rel, conteudo)) in escritas.iter().enumerate() {
        let resultado = if Some(i) == falhar_na_escrita {
            Err("falha simulada de teste".to_string())
        } else {
            match conteudo {
                Some(texto) => area.gravar(rel, texto),
                None => area.apagar(rel),
            }
        };
        if let Err(erro) = resultado {
            let mut nao_voltaram: Vec<String> = Vec::new();
            for (rel_v, _) in feitas.iter().rev() {
                let original = originais.get(rel_v).cloned().flatten();
                let voltou = match original {
                    Some(texto) => area.gravar(rel_v, &texto),
                    None => area.apagar(rel_v),
                };
                if voltou.is_err() {
                    nao_voltaram.push(rel_v.clone());
                }
            }
            if nao_voltaram.is_empty() {
                return Err(format!("não deu para gravar {rel}: {erro}; tudo foi desfeito"));
            }
            let lista = nao_voltaram.join(", ");
            return Err(format!(
                "não deu para gravar {rel}: {erro}; tudo foi desfeito, menos: {lista}"
            ));
        }
        feitas.push((rel.clone(), conteudo.clone()));
    }

    Ok(resumo)
}

/// Analisa e aplica um patch direto no disco.
pub fn aplicar(area_disco_raiz: &Path, id_execucao: &str, texto: &str) -> Result<Resumo, String> {
    let ops = analisar(texto).map_err(|e| e.to_string())?;
    let area = Disco {
        raiz: area_disco_raiz.to_path_buf(),
        id_execucao: id_execucao.to_string(),
    };
    aplicar_em(&area, &ops, None)
}

ferramenta!(
    AplicarPatch,
    "arquivos.aplicar_patch",
    "muda vários arquivos de uma vez no formato `*** Begin Patch` ... `*** End Patch` (criar, apagar, mudar com trechos @@, mover); tudo ou nada.",
    json!({
        "type": "object",
        "properties": {
            "patch": {
                "type": "string",
                "minLength": 1,
                "maxLength": 2000000,
                "description": "o patch completo, de `*** Begin Patch` até `*** End Patch`"
            }
        },
        "required": ["patch"],
        "additionalProperties": false
    }),
    Efeito::EscritaLocal,
    que_grava(&["patch"])
);

#[async_trait]
impl Ferramenta for AplicarPatch {
    async fn executar(
        &self,
        a: serde_json::Value,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        let patch = a
            .get("patch")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                ErroFerramenta::ArgumentosInvalidos("falta o argumento \"patch\"".to_string())
            })?;
        let ops = analisar(patch)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let resultado = match &ctx.armazem {
            Some(armazem) => aplicar_em(&NoArmazem(armazem.clone()), &ops, None),
            None => {
                let raiz_pasta = raiz(ctx)?;
                let area = Disco {
                    raiz: raiz_pasta,
                    id_execucao: ctx.id_execucao.clone(),
                };
                aplicar_em(&area, &ops, None)
            }
        };
        let resumo = resultado.map_err(ErroFerramenta::falhou)?;
        let texto = format!(
            "Patch aplicado: {} criado(s), {} mudado(s), {} apagado(s), {} movido(s).",
            resumo.criados.len(),
            resumo.mudados.len(),
            resumo.apagados.len(),
            resumo.movidos.len()
        );
        let dados = serde_json::to_value(&resumo)
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

#[cfg(test)]
mod testes_disco {
    use super::*;
    use crate::{Contexto, Perfil};
    use tempfile::tempdir;

    fn conteudo_base(n: usize) -> String {
        format!("linha a {n}\nlinha b {n}\nlinha c {n}\n")
    }

    fn preparar_disco(dir: &std::path::Path) {
        for n in 0..10 {
            let p = dir.join(format!("f{n}.txt"));
            std::fs::write(&p, conteudo_base(n)).unwrap();
        }
    }

    fn patch_dez_updates() -> String {
        let mut t = String::from("*** Begin Patch\n");
        for n in 0..10 {
            t.push_str(&format!(
                "*** Update File: f{n}.txt\n@@\n-linha b {n}\n+linha b trocada {n}\n"
            ));
        }
        t.push_str("*** End Patch\n");
        t
    }

    fn ler(dir: &std::path::Path, rel: &str) -> String {
        std::fs::read_to_string(dir.join(rel)).unwrap()
    }

    #[test]
    falha_no_meio_desfaz_tudo() {
        let dir = tempdir().unwrap();
        preparar_disco(dir.path());
        let ops = analisar(&patch_dez_updates()).unwrap();
        let area = Disco {
            raiz: dir.path().to_path_buf(),
            id_execucao: "t".into(),
        };
        let r = aplicar_em(&area, &ops, Some(4));
        assert!(r.is_err(), "deveria falhar");
        for n in 0..10 {
            assert_eq!(ler(dir.path(), &format!("f{n}.txt")), conteudo_base(n));
        }
        let entradas: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(entradas.len(), 10);
    }

    #[test]
    falha_no_fim_desfaz_add_e_move() {
        let dir = tempdir().unwrap();
            preparar_disco(dir.path());
        let patch = "*** Begin Patch\n*** Update File: f0.txt\n@@\n-linha b 0\n+linha b trocada 0\n*** Add File: novo.txt\n+conteudo novo\n*** Update File: f1.txt\n@@\n-linha b 1\n+linha b trocada 1\n*** Update File: f2.txt\n@@\n-linha b 2\n+linha b trocada 2\n*** Move to: f1_renomeado.txt\n*** Update File: f1_renomeado.txt\n@@\n-linha b trocada 1\n+linha b final\n*** End Patch\n";
        let ops = analisar(patch).unwrap();
        let area = Disco {
            raiz: dir.path().to_path_buf(),
            id_execucao: "t".into(),
        };
        let r = aplicar_em(&area, &ops, Some(5));
        assert!(r.is_err(), "deveria falhar");
        assert!(!dir.path().join("novo.txt").exists(), "o criado deveria sumir");
        assert!(!dir.path().join("f1_renomeado.txt").exists(), "o movido deveria voltar");
        assert_eq!(ler(dir.path(), "f1.txt"), conteudo_base(1));
        assert_eq!(ler(dir.path(), "f0.txt"), conteudo_base(0));
    }

    #[test]
    patch_bom_cria_muda_apaga_move() {
        let dir = tempdir().unwrap();
        preparar_disco(dir.path());
        let patch = "*** Begin Patch\n*** Add File: novo.txt\n+oi\n*** Update File: f0.txt\n@@\n-linha b 0\n+linha b trocada\n*** Delete File: f9.txt\n*** Update File: f1.txt\n*** Move to: f1_novo.txt\n@@\n-linha b 1\n+linha b movida\n*** End Patch\n";
        let ops = analisar(patch).unwrap();
        let area = Disco {
            raiz: dir.path().to_path_buf(),
            id_execucao: "t".into(),
        };
        let resumo = aplicar_em(&area, &ops, None).unwrap();
        assert_eq!(resumo.criados, vec!["novo.txt".to_string()]);
        assert_eq!(resumo.mudados, vec!["f0.txt".to_string()]);
        assert_eq!(resumo.apagados, vec!["f9.txt".to_string()]);
        assert_eq!(
            resumo.movidos,
            vec![("f1.txt".to_string(), "f1_novo.txt".to_string())]
        );
        assert_eq!(ler(dir.path(), "f0.txt"), "linha a 0\nlinha b trocada\nlinha c 0\n");
        assert!(dir.path().join("novo.txt").exists());
        assert!(!dir.path().join("f9.txt").exists());
        assert!(!dir.path().join("f1.txt").exists());
        assert_eq!(ler(dir.path(), "f1_novo.txt"), "linha a 1\nlinha b movida\nlinha c 1\n");
    }

    #[test]
    trecho_que_nao_bate_nao_muda_nada() {
        let dir = tempdir().unwrap();
        preparar_disco(dir.path());
        let patch = "*** Begin Patch\n*** Update File: f0.txt\n@@\n-linha b 0\n+ok\n*** Update File: f1.txt\n@@\n-linha b 1\n+ok\n*** Update File: f2.txt\n@@\n-nada que existe\n+ok\n*** End Patch\n";
        let ops = analisar(patch).unwrap();
        let area = Disco {
            raiz: dir.path().to_path_buf(),
            id_execucao: "t".into(),
        };
        let r = aplicar_em(&area, &ops, None);
        assert!(r.is_err());
        for n in 0..10 {
            assert_eq!(ler(dir.path(), &format!("f{n}.txt")), conteudo_base(n));
        }
    }

    #[test]
    caminho_para_fora_e_recusado() {
        let dir = tempdir().unwrap();
        preparar_disco(dir.path());
        let patch = "*** Begin Patch\n*** Update File: ../fora.txt\n@@\n-x\n+y\n*** End Patch\n";
        let ops = analisar(patch).unwrap();
        let area = Disco {
            raiz: dir.path().to_path_buf(),
            id_execucao: "t".into(),
        };
        let r = aplicar_em(&area, &ops, None);
        assert!(r.is_err());
        for n in 0..10 {
            assert_eq!(ler(dir.path(), &format!("f{n}.txt")), conteudo_base(n));
        }
    }

    #[test]
    caminhos_do_patch_aceita_patch_invalido() {
        let texto = "*** Begin Patch\n*** Add File: a.txt\n*** Update File: b.txt\n*** Move to: c.txt\n*** Delete File: d.txt\n";
        let r = caminhos_do_patch(texto);
        assert_eq!(r, vec!["a.txt", "b.txt", "c.txt", "d.txt"]);
    }

    #[tokio::test]
    async fn ferramenta_aplica_patch_simples() {
        let dir = tempdir().unwrap();
        let patch = "*** Begin Patch\n*** Add File: a.txt\n+ola\n*** End Patch\n";
        let ferramenta = AplicarPatch::default();
        let ctx = Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(dir.path().to_path_buf()),
            ..Default::default()
        };
        let args = json!({ "patch": patch });
        let saida = ferramenta.executar(args, &ctx).await.unwrap();
        assert!(saida.texto.contains("criado"));
        assert_eq!(
            std::fs::read_to_string(dir.path().join("a.txt")).unwrap(),
            "ola\n"
        );
    }
}

— z-ai/glm-5.3 via GhostCLI · entrada 2325 / saída 6485 tokens
