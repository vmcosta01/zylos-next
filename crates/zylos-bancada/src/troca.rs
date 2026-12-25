//! Item 84.6, segunda metade: troca de versão interrompida no meio se conserta sozinha.
//!
//! Ideia do MakazhanAlpamys/Soup (Apache-2.0): um único arquivo decide qual
//! versão vale; os demais são avisos e histórico, refazíveis a partir dele.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::arquivo::{gravar_atomico, gravar_json};

const ATUAL: &str = "atual.json";
const TROCA: &str = "troca.json";
const HISTORICO: &str = "historico.jsonl";
const MEXERAM: &str = "atual.json, troca.json e historico.jsonl não combinam: alguém mexeu nos arquivos, confira antes de trocar de versão";

/// A versão que está valendo. O número cresce a cada troca, também quando se volta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Atual {
    pub numero: u64,
    pub rotulo: String,
    pub anterior: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub numero: u64,
    pub rotulo: String,
    pub causa: Causa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Causa {
    Promocao,
    Volta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Intencao {
    de: Option<u64>,
    numero: u64,
    rotulo: String,
    anterior: Option<String>,
    causa: Causa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Etapa {
    Intencao,
    Atual,
    Historico,
    Limpeza,
}

#[derive(Debug)]
pub struct Vitrine {
    pasta: PathBuf,
}

impl Vitrine {
    pub fn abrir(pasta: &Path) -> Result<(Vitrine, Option<String>), String> {
        fs::create_dir_all(pasta)
            .map_err(|e| format!("não consegui criar a pasta {}: {e}", pasta.display()))?;
        let vitrine = Vitrine {
            pasta: pasta.to_path_buf(),
        };
        let _trava = vitrine.pegar_trava()?;
        let frase = vitrine.consertar()?;
        Ok((vitrine, frase))
    }

    pub fn atual(&self) -> Result<Option<Atual>, String> {
        self.ler(ATUAL)
    }

    pub fn historico(&self) -> Result<Vec<Registro>, String> {
        let caminho = self.pasta.join(HISTORICO);
        let bytes = match fs::read(&caminho) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("não consegui ler {}: {e}", caminho.display())),
        };
        let texto = String::from_utf8_lossy(&bytes);
        let mut linhas: Vec<&str> = texto.split('\n').collect();
        // Pedaço final sem `\n`: só vale se for JSON completo; senão é resto de queda.
        if let Some(ultima) = linhas.last() {
            if !ultima.is_empty() && serde_json::from_str::<Registro>(ultima).is_err() {
                linhas.pop();
            }
        }
        let mut registros = Vec::new();
        for (i, linha) in linhas.iter().enumerate() {
            if linha.trim().is_empty() {
                continue;
            }
            match serde_json::from_str::<Registro>(linha) {
                Ok(r) => registros.push(r),
                Err(_) => return Err(format!("linha {} do histórico inválida", i + 1)),
            }
        }
        Ok(registros)
    }

    pub fn promover(&self, rotulo: &str) -> Result<Atual, String> {
        let _trava = self.pegar_trava()?;
        self.consertar()?;
        self.trocar(rotulo, Causa::Promocao, None)
    }

    pub fn voltar(&self) -> Result<Atual, String> {
        let _trava = self.pegar_trava()?;
        self.consertar()?;
        let atual = self
            .atual()?
            .ok_or_else(|| "não há versão valendo para voltar".to_string())?;
        let anterior = atual
            .anterior
            .clone()
            .ok_or_else(|| "não há versão anterior para voltar".to_string())?;
        self.trocar(&anterior, Causa::Volta, None)
    }

    // Supõe a trava pega e o estado já consertado.
    fn trocar(
        &self,
        rotulo: &str,
        causa: Causa,
        parar_depois: Option<Etapa>,
    ) -> Result<Atual, String> {
        if rotulo.trim().is_empty() {
            return Err("rótulo vazio".to_string());
        }
        let atual = self.atual()?;
        if let Some(a) = &atual {
            if a.rotulo == rotulo {
                return Err(format!("o rótulo {rotulo} já vale"));
            }
        }
        let numero = atual.as_ref().map_or(1, |a| a.numero + 1);
        let anterior = atual.as_ref().map(|a| a.rotulo.clone());
        let intencao = Intencao {
            de: atual.as_ref().map(|a| a.numero),
            numero,
            rotulo: rotulo.to_string(),
            anterior: anterior.clone(),
            causa,
        };
        gravar_json(&self.pasta.join(TROCA), &intencao)?;
        if parar_depois == Some(Etapa::Intencao) {
            return Err("interrompido".to_string());
        }
        let nova = Atual {
            numero,
            rotulo: rotulo.to_string(),
            anterior,
        };
        gravar_json(&self.pasta.join(ATUAL), &nova)?;
        if parar_depois == Some(Etapa::Atual) {
            return Err("interrompido".to_string());
        }
        self.acrescentar_historico(&Registro {
            numero,
            rotulo: rotulo.to_string(),
            causa,
        })?;
        if parar_depois == Some(Etapa::Historico) {
            return Err("interrompido".to_string());
        }
        self.apagar(TROCA)?;
        if parar_depois == Some(Etapa::Limpeza) {
            return Err("interrompido".to_string());
        }
        Ok(nova)
    }

    fn consertar(&self) -> Result<Option<String>, String> {
        let mut frases: Vec<String> = Vec::new();
        self.consertar_historico_cortado(&mut frases)?;
        let intencao: Option<Intencao> = self.ler(TROCA)?;
        let atual: Option<Atual> = self.ler(ATUAL)?;
        if let Some(intencao) = intencao {
            let ultimo = self.historico()?.last().map_or(0, |r| r.numero);
            let de = intencao.de.unwrap_or(0);
            let trocou = atual
                .as_ref()
                .is_some_and(|a| a.numero == intencao.numero && a.rotulo == intencao.rotulo);
            let nao_trocou = atual.as_ref().map(|a| a.numero) == intencao.de
                && atual.as_ref().map(|a| &a.rotulo) == intencao.anterior.as_ref();
            if trocou && (ultimo == de || ultimo == intencao.numero) {
                if ultimo == de {
                    self.acrescentar_historico(&Registro {
                        numero: intencao.numero,
                        rotulo: intencao.rotulo.clone(),
                        causa: intencao.causa,
                    })?;
                }
                frases.push(format!("terminei a troca para {}", intencao.rotulo));
            } else if nao_trocou && ultimo == de {
                frases.push(format!("desfiz a troca para {}", intencao.rotulo));
            } else {
                return Err(MEXERAM.to_string());
            }
            self.apagar(TROCA)?;
            return Ok(Some(frases.join("; ")));
        }
        // sem intenção, falta no máximo a linha da troca que já vale
        let ultimo = self.historico()?.last().map_or(0, |r| r.numero);
        match atual {
            Some(a) if a.numero == ultimo + 1 => {
                self.acrescentar_historico(&Registro {
                    numero: a.numero,
                    rotulo: a.rotulo,
                    causa: Causa::Promocao,
                })?;
                frases.push("completei o histórico".to_string());
            }
            atual if atual.as_ref().map_or(0, |a| a.numero) != ultimo => {
                return Err(MEXERAM.to_string());
            }
            _ => {}
        }
        Ok((!frases.is_empty()).then(|| frases.join("; ")))
    }

    // Queda durante a escrita do histórico: última linha sem `\n` e sem JSON
    // completo é resto de escrita; descarta só ela, regravando o arquivo.
    fn consertar_historico_cortado(&self, frases: &mut Vec<String>) -> Result<(), String> {
        let caminho = self.pasta.join(HISTORICO);
        let bytes = match fs::read(&caminho) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("não consegui ler {}: {e}", caminho.display())),
        };
        if bytes.is_empty() || bytes.last() == Some(&b'\n') {
            return Ok(());
        }
        let pos = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
        let resto = &bytes[pos..];
        if serde_json::from_slice::<Registro>(resto).is_ok() {
            // JSON completo, só falta o `\n`.
            let mut arq = OpenOptions::new()
                .append(true)
                .open(&caminho)
                .map_err(|e| format!("não consegui abrir {}: {e}", caminho.display()))?;
            arq.write_all(b"\n")
                .map_err(|e| format!("não consegui completar o histórico: {e}"))?;
            arq.sync_all()
                .map_err(|e| format!("não consegui sincronizar o histórico: {e}"))?;
            frases.push("histórico completado com a quebra de linha que faltava".to_string());
            return Ok(());
        }
        let texto = String::from_utf8_lossy(&bytes[..pos]).into_owned();
        gravar_atomico(&caminho, &texto)?;
        frases.push("pedaço cortado do histórico descartado".to_string());
        Ok(())
    }

    fn acrescentar_historico(&self, registro: &Registro) -> Result<(), String> {
        let mut arq = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join(HISTORICO))
            .map_err(|e| format!("não consegui abrir o histórico: {e}"))?;
        arq.write_all(
            serde_json::to_string(registro)
                .map_err(|e| e.to_string())?
                .as_bytes(),
        )
        .and_then(|()| arq.write_all(b"\n"))
        .map_err(|e| format!("não consegui escrever no histórico: {e}"))?;
        arq.sync_all()
            .map_err(|e| format!("não consegui sincronizar o histórico: {e}"))
    }

    fn ler<T: DeserializeOwned>(&self, nome: &str) -> Result<Option<T>, String> {
        let caminho = self.pasta.join(nome);
        match fs::read_to_string(&caminho) {
            Ok(texto) => serde_json::from_str(&texto)
                .map(Some)
                .map_err(|e| format!("{nome} inválido: {e}")),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("não consegui ler {}: {e}", caminho.display())),
        }
    }

    fn apagar(&self, nome: &str) -> Result<(), String> {
        match fs::remove_file(self.pasta.join(nome)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("não consegui apagar {nome}: {e}")),
        }
    }

    fn pegar_trava(&self) -> Result<File, String> {
        let arq = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.pasta.join("trava"))
            .map_err(|e| format!("não consegui abrir a trava: {e}"))?;
        arq.lock()
            .map_err(|e| format!("não consegui pegar a trava: {e}"))?;
        Ok(arq)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "zylos-bancada-{nome}-{}-{}",
            std::process::id(),
            nome
        ));
        let _ = fs::remove_dir_all(&p);
        p
    }

    fn abrir(p: &Path) -> Vitrine {
        Vitrine::abrir(p).unwrap().0
    }

    const ETAPAS: [Etapa; 4] = [
        Etapa::Intencao,
        Etapa::Atual,
        Etapa::Historico,
        Etapa::Limpeza,
    ];

    /// Interrompe a troca, reabre a pasta e devolve o que ficou valendo.
    fn interromper(v: &Vitrine, rotulo: &str, causa: Causa, etapa: Etapa) -> Option<Atual> {
        let erro = v.trocar(rotulo, causa, Some(etapa)).unwrap_err();
        assert_eq!(erro, "interrompido");
        let (reaberta, frase) = Vitrine::abrir(&v.pasta).unwrap();
        // depois da limpeza a troca já acabou: não há o que consertar
        assert_eq!(frase.is_some(), etapa != Etapa::Limpeza);
        assert!(!v.pasta.join(TROCA).exists());
        let atual = reaberta.atual().unwrap();
        let numeros: Vec<u64> = v.historico().unwrap().iter().map(|r| r.numero).collect();
        let ultimo = atual.as_ref().map_or(0, |a| a.numero);
        assert_eq!(numeros, (1..=ultimo).collect::<Vec<_>>());
        atual
    }

    #[test]
    fn interromper_promocao_em_cada_etapa() {
        for etapa in ETAPAS {
            let p = pasta_teste(&format!("promocao-{:?}", etapa));
            let v = abrir(&p);
            v.promover("A").unwrap();
            let atual = interromper(&v, "B", Causa::Promocao, etapa).unwrap();
            let esperado = if etapa == Etapa::Intencao { "A" } else { "B" };
            assert_eq!(atual.rotulo, esperado);
            assert!(!p.join("troca.json").exists());
            let hist = v.historico().unwrap();
            assert_eq!(hist.len(), if etapa == Etapa::Intencao { 1 } else { 2 });
            assert_eq!(hist.last().unwrap().rotulo, esperado);
            // Uma nova promoção funciona em seguida.
            v.promover("C").unwrap();
            assert_eq!(v.atual().unwrap().unwrap().rotulo, "C");
            let _ = fs::remove_dir_all(&p);
        }
    }

    #[test]
    fn interromper_volta_em_cada_etapa() {
        for etapa in ETAPAS {
            let p = pasta_teste(&format!("volta-{:?}", etapa));
            let v = abrir(&p);
            v.promover("A").unwrap();
            v.promover("B").unwrap();
            let atual = interromper(&v, "A", Causa::Volta, etapa).unwrap();
            let esperado = if etapa == Etapa::Intencao { "B" } else { "A" };
            assert_eq!(atual.rotulo, esperado);
            assert!(!p.join("troca.json").exists());
            let hist = v.historico().unwrap();
            assert_eq!(hist.len(), if etapa == Etapa::Intencao { 2 } else { 3 });
            assert_eq!(hist.last().unwrap().rotulo, esperado);
            v.promover("C").unwrap();
            assert_eq!(v.atual().unwrap().unwrap().rotulo, "C");
            let _ = fs::remove_dir_all(&p);
        }
    }

    #[test]
    fn interromper_primeira_versao_em_cada_etapa() {
        for etapa in ETAPAS {
            let p = pasta_teste(&format!("primeira-{:?}", etapa));
            let v = abrir(&p);
            let atual = interromper(&v, "A", Causa::Promocao, etapa);
            let esperado = (etapa != Etapa::Intencao).then_some("A");
            assert_eq!(atual.map(|a| a.rotulo).as_deref(), esperado);
            v.promover("B").unwrap();
            assert_eq!(v.atual().unwrap().unwrap().rotulo, "B");
            let _ = fs::remove_dir_all(&p);
        }
    }

    #[test]
    fn abrir_duas_vezes_nao_muda_nada() {
        let p = pasta_teste("duas-vezes");
        let v = abrir(&p);
        v.promover("A").unwrap();
        let antes = fs::read_to_string(p.join("historico.jsonl")).unwrap();
        let (_, frase) = Vitrine::abrir(&p).unwrap();
        assert_eq!(frase, None);
        assert_eq!(
            fs::read_to_string(p.join("historico.jsonl")).unwrap(),
            antes
        );
        let _ = fs::remove_dir_all(&p);
    }

    #[test]
    fn historico_cortado_em_cada_byte() {
        let linha = serde_json::to_string(&Registro {
            numero: 2,
            rotulo: "Bé".to_string(),
            causa: Causa::Promocao,
        })
        .unwrap()
            + "\n";
        for corte in 0..=linha.len() {
            let p = pasta_teste("cortado");
            let v = abrir(&p);
            v.promover("A").unwrap();
            v.trocar("Bé", Causa::Promocao, Some(Etapa::Atual))
                .unwrap_err();
            let mut bytes = fs::read(p.join(HISTORICO)).unwrap();
            bytes.extend_from_slice(&linha.as_bytes()[..corte]);
            fs::write(p.join(HISTORICO), &bytes).unwrap();

            let (v, frase) = Vitrine::abrir(&p).unwrap();
            assert!(frase.is_some(), "corte {corte}");
            assert!(!p.join(TROCA).exists());
            let rotulos: Vec<String> = v
                .historico()
                .unwrap()
                .into_iter()
                .map(|r| r.rotulo)
                .collect();
            assert_eq!(rotulos, ["A", "Bé"], "corte {corte}");
            assert_eq!(v.atual().unwrap().unwrap().rotulo, "Bé");
            let _ = fs::remove_dir_all(&p);
        }
    }

    #[test]
    fn estado_impossivel_devolve_erro_e_nao_altera() {
        let p = pasta_teste("impossivel");
        let v = abrir(&p);
        v.promover("A").unwrap();
        gravar_atomico(
            &p.join("atual.json"),
            &serde_json::to_string(&Atual {
                numero: 2,
                rotulo: "B".into(),
                anterior: Some("A".into()),
            })
            .unwrap(),
        )
        .unwrap();
        gravar_atomico(
            &p.join("troca.json"),
            &serde_json::to_string(&Intencao {
                de: Some(1),
                numero: 3,
                rotulo: "C".into(),
                anterior: Some("A".into()),
                causa: Causa::Promocao,
            })
            .unwrap(),
        )
        .unwrap();
        let antes_atual = fs::read(p.join("atual.json")).unwrap();
        let antes_troca = fs::read(p.join("troca.json")).unwrap();
        let antes_hist = fs::read(p.join("historico.jsonl")).unwrap();
        assert!(Vitrine::abrir(&p).is_err());
        assert_eq!(fs::read(p.join("atual.json")).unwrap(), antes_atual);
        assert_eq!(fs::read(p.join("troca.json")).unwrap(), antes_troca);
        assert_eq!(fs::read(p.join("historico.jsonl")).unwrap(), antes_hist);
        let _ = fs::remove_dir_all(&p);
    }

    #[test]
    fn rotulo_mexido_no_meio_da_troca_e_erro() {
        let p = pasta_teste("rotulo-mexido");
        let v = abrir(&p);
        let a = v.promover("A").unwrap();
        v.trocar("B", Causa::Promocao, Some(Etapa::Intencao))
            .unwrap_err();
        let mexido = Atual {
            rotulo: "Z".to_string(),
            ..a
        };
        gravar_json(&p.join(ATUAL), &mexido).unwrap();
        assert_eq!(Vitrine::abrir(&p).unwrap_err(), MEXERAM);
        assert!(p.join(TROCA).exists());
        let _ = fs::remove_dir_all(&p);
    }

    #[test]
    fn voltar_depois_de_promover_a_e_b() {
        let p = pasta_teste("voltar-ab");
        let v = abrir(&p);
        v.promover("A").unwrap();
        v.promover("B").unwrap();
        let a = v.voltar().unwrap();
        assert_eq!(a.rotulo, "A");
        assert_eq!(a.anterior, Some("B".to_string()));
        let b = v.voltar().unwrap();
        assert_eq!(b.rotulo, "B");
        assert_eq!(b.anterior, Some("A".to_string()));
        let _ = fs::remove_dir_all(&p);
    }

    #[test]
    fn dois_processos_promovendo() {
        let p = pasta_teste("threads");
        let v = abrir(&p);
        let mut handles = Vec::new();
        for rotulo in ["X", "Y"] {
            let pasta = p.clone();
            handles.push(std::thread::spawn(move || {
                let v2 = Vitrine::abrir(&pasta).unwrap().0;
                v2.promover(rotulo).unwrap()
            }));
        }
        let mut numeros: Vec<u64> = handles
            .into_iter()
            .map(|h| h.join().unwrap().numero)
            .collect();
        numeros.sort();
        assert_eq!(numeros, vec![1, 2]);
        assert_eq!(v.historico().unwrap().len(), 2);
        let _ = fs::remove_dir_all(&p);
    }

    #[test]
    fn erros_basicos() {
        let p = pasta_teste("basicos");
        let v = abrir(&p);
        assert!(v.promover("").is_err());
        assert!(v.promover("  ").is_err());
        assert!(v.voltar().is_err());
        v.promover("A").unwrap();
        assert!(v.promover("A").is_err());
        assert!(v.voltar().is_err());
        let _ = fs::remove_dir_all(&p);
    }
}
