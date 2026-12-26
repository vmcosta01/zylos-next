use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_ELEMENTOS: usize = 512;
pub const MAX_EXECUCOES: usize = 8;
pub const POR_PAGINA: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Elemento {
    pub papel: String,
    pub nome: String,
    pub x: i32,
    pub y: i32,
    pub largura: u32,
    pub altura: u32,
    pub habilitado: bool,
}

impl Elemento {
    pub fn centro(&self) -> (i32, i32) {
        // Meio do retângulo; divisão inteira trunca para o canto superior-esquerdo.
        (
            self.x + (self.largura as i32) / 2,
            self.y + (self.altura as i32) / 2,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geracao {
    pub pid: u32,
    pub criado_em: u64,
}

#[derive(Debug, Clone)]
pub struct Guardado {
    pub janela: u32,
    pub geracao: Geracao,
    pub elemento: Elemento,
}

/// O número da leitura é único na tabela, então o cursor já vale para uma execução só.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Cursor {
    leitura: u64,
    posicao: usize,
}

#[derive(Debug, Clone)]
struct Leitura {
    id: u64,
    janela: u32,
    geracao: Geracao,
    elementos: Vec<(String, Elemento)>,
}

pub struct Tabela {
    chave: [u8; 32],
    proximo_id: u64,
    // Ordem de inserção: o primeiro é o mais antigo.
    leituras: Vec<(String, Leitura)>,
}

impl Tabela {
    pub fn nova() -> Self {
        let mut chave = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut chave);
        Self {
            chave,
            proximo_id: 1,
            leituras: Vec::new(),
        }
    }

    pub fn guardar(
        &mut self,
        execucao: &str,
        janela: u32,
        geracao: Geracao,
        elementos: Vec<Elemento>,
    ) {
        // Uma leitura nova da mesma execução substitui a anterior. O elemento que continua igual
        // no mesmo lugar fica com o token que o modelo já viu: cada print traz uma leitura nova,
        // e o segundo clique de uma sequência ainda usa a lista do primeiro.
        let mut antigos = Vec::new();
        self.leituras.retain_mut(|(e, l)| {
            if e != execucao {
                return true;
            }
            if l.janela == janela && l.geracao == geracao {
                antigos = std::mem::take(&mut l.elementos);
            }
            false
        });
        let id = self.proximo_id;
        self.proximo_id = self.proximo_id.wrapping_add(1);
        let mut guardados = Vec::with_capacity(elementos.len().min(MAX_ELEMENTOS));
        for elemento in elementos.into_iter().take(MAX_ELEMENTOS) {
            let token = match antigos.iter().position(|(_, e)| *e == elemento) {
                Some(i) => antigos.swap_remove(i).0,
                None => {
                    let mut bytes = [0u8; 4];
                    rand::thread_rng().fill_bytes(&mut bytes);
                    format!("e-{}", hex(&bytes))
                }
            };
            guardados.push((token, elemento));
        }
        self.leituras.push((
            execucao.to_string(),
            Leitura {
                id,
                janela,
                geracao,
                elementos: guardados,
            },
        ));
        // Sai a mais antiga quando passa do limite de execuções.
        while self.leituras.len() > MAX_EXECUCOES {
            self.leituras.remove(0);
        }
    }

    fn leitura_de(&self, execucao: &str) -> Option<&Leitura> {
        let achada = self.leituras.iter().rev().find(|(e, _)| e == execucao);
        achada.map(|(_, l)| l)
    }

    /// Todos os elementos da última leitura da execução, na ordem da tela.
    pub fn todos(&self, execucao: &str) -> &[(String, Elemento)] {
        self.leitura_de(execucao)
            .map(|l| l.elementos.as_slice())
            .unwrap_or(&[])
    }

    pub fn pagina(&self, execucao: &str, cursor: Option<&str>) -> Result<Pagina, String> {
        let leitura = self.leitura_de(execucao).ok_or_else(|| {
            format!("execução {execucao} sem leitura; use computador.ler_elementos de novo")
        })?;
        let posicao = match cursor {
            None => 0,
            Some(c) => self.validar_cursor(leitura.id, c)?,
        };
        if posicao > leitura.elementos.len() {
            return Err("cursor inválido".to_string());
        }
        let fim = (posicao + POR_PAGINA).min(leitura.elementos.len());
        let itens = leitura.elementos[posicao..fim].to_vec();
        let proximo = if fim < leitura.elementos.len() {
            Some(self.fazer_cursor(leitura.id, fim))
        } else {
            None
        };
        Ok(Pagina {
            janela: leitura.janela,
            itens,
            total: leitura.elementos.len(),
            proximo,
        })
    }

    /// `None` = não há leitura com elementos dessa janela; `Some(None)` = nenhum contém o
    /// ponto; `Some(Some(e))` = o de menor área que contém.
    pub fn no_ponto(
        &self,
        execucao: &str,
        janela: u32,
        x: i32,
        y: i32,
    ) -> Option<Option<&Elemento>> {
        let leitura = self.leitura_de(execucao)?;
        if leitura.janela != janela || leitura.elementos.is_empty() {
            return None;
        }
        let contem = |e: &&Elemento| {
            (e.x..e.x.saturating_add_unsigned(e.largura)).contains(&x)
                && (e.y..e.y.saturating_add_unsigned(e.altura)).contains(&y)
        };
        Some(
            leitura
                .elementos
                .iter()
                .map(|(_, e)| e)
                .filter(contem)
                .min_by_key(|e| u64::from(e.largura) * u64::from(e.altura)),
        )
    }

    pub fn resolver(&self, execucao: &str, token: &str) -> Result<Guardado, String> {
        let leitura = self.leitura_de(execucao).ok_or_else(|| {
            "este elemento é de uma leitura antiga; use computador.ler_elementos de novo"
                .to_string()
        })?;
        let elemento = leitura
            .elementos
            .iter()
            .find(|(t, _)| t == token)
            .map(|(_, e)| e.clone())
            .ok_or_else(|| {
                "este elemento é de uma leitura antiga; use computador.ler_elementos de novo"
                    .to_string()
            })?;
        Ok(Guardado {
            janela: leitura.janela,
            geracao: leitura.geracao,
            elemento,
        })
    }

    pub fn esquecer(&mut self, execucao: &str) {
        self.leituras.retain(|(e, _)| e != execucao);
    }

    fn fazer_cursor(&self, leitura: u64, posicao: usize) -> String {
        let dados = serde_json::to_string(&Cursor { leitura, posicao })
            .unwrap_or_else(|_| "{}".to_string());
        let assinatura = hmac_sha256(&self.chave, dados.as_bytes());
        format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(dados.as_bytes()),
            URL_SAFE_NO_PAD.encode(assinatura)
        )
    }

    fn validar_cursor(&self, leitura: u64, cursor: &str) -> Result<usize, String> {
        let (dados_b64, assinatura_b64) = cursor
            .split_once('.')
            .ok_or_else(|| "cursor inválido".to_string())?;
        let dados = URL_SAFE_NO_PAD
            .decode(dados_b64)
            .map_err(|_| "cursor inválido".to_string())?;
        let assinatura = URL_SAFE_NO_PAD
            .decode(assinatura_b64)
            .map_err(|_| "cursor inválido".to_string())?;
        if assinatura.len() != 32 {
            return Err("cursor inválido".to_string());
        }
        let esperada = hmac_sha256(&self.chave, &dados);
        if !tempo_constante(&assinatura, &esperada) {
            return Err("cursor inválido".to_string());
        }
        let cursor: Cursor =
            serde_json::from_slice(&dados).map_err(|_| "cursor inválido".to_string())?;
        if cursor.leitura != leitura {
            return Err(
                "este cursor é de uma leitura antiga; use computador.ler_elementos de novo"
                    .to_string(),
            );
        }
        Ok(cursor.posicao)
    }
}

pub struct Pagina {
    pub janela: u32,
    pub itens: Vec<(String, Elemento)>,
    pub total: usize,
    pub proximo: Option<String>,
}

pub fn reencontrar<'a>(antigo: &Elemento, agora: &'a [Elemento]) -> Result<&'a Elemento, String> {
    let candidatos: Vec<&Elemento> = agora
        .iter()
        .filter(|e| e.papel == antigo.papel && e.nome == antigo.nome)
        .collect();
    let unico = match candidatos.as_slice() {
        [] => return Err("o elemento sumiu".into()),
        [unico] => *unico,
        // Vários: só o que está exatamente no mesmo lugar e tamanho vale.
        varios => {
            let lugar = |e: &Elemento| (e.x, e.y, e.largura, e.altura);
            let mut exatos = varios.iter().filter(|e| lugar(e) == lugar(antigo));
            match (exatos.next(), exatos.next()) {
                (Some(unico), None) => *unico,
                (None, _) => {
                    return Err(
                        "vários elementos com o mesmo papel e nome; nenhum no mesmo lugar".into(),
                    )
                }
                _ => return Err("vários elementos idênticos no mesmo lugar".into()),
            }
        }
    };
    if !unico.habilitado {
        return Err("o elemento está desabilitado".into());
    }
    Ok(unico)
}

fn hmac_sha256(chave: &[u8], mensagem: &[u8]) -> [u8; 32] {
    // RFC 2104: chave maior que o bloco é reduzida; menor é completada com zeros.
    let mut bloco = [0u8; 64];
    if chave.len() > 64 {
        let reduzida = Sha256::digest(chave);
        bloco[..32].copy_from_slice(&reduzida);
    } else {
        bloco[..chave.len()].copy_from_slice(chave);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = bloco[i] ^ 0x36;
        opad[i] = bloco[i] ^ 0x5c;
    }
    let mut interno = Sha256::new();
    interno.update(ipad);
    interno.update(mensagem);
    let interno = interno.finalize();
    let mut externo = Sha256::new();
    externo.update(opad);
    externo.update(interno);
    let mut saida = [0u8; 32];
    saida.copy_from_slice(&externo.finalize());
    saida
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn tempo_constante(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod testes {
    use super::*;

    fn elemento(papel: &str, nome: &str, x: i32, y: i32, largura: u32, altura: u32) -> Elemento {
        Elemento {
            papel: papel.to_string(),
            nome: nome.to_string(),
            x,
            y,
            largura,
            altura,
            habilitado: true,
        }
    }

    fn geracao() -> Geracao {
        Geracao {
            pid: 42,
            criado_em: 1_700_000_000,
        }
    }

    #[test]
    fn centro_calcula_meio() {
        let e = elemento("botão", "OK", 10, 20, 100, 40);
        assert_eq!(e.centro(), (60, 40));
    }

    #[test]
    fn hmac_rfc4231_caso_2() {
        let assinatura = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        let hex = hex(&assinatura);
        assert_eq!(
            hex,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn pagina_e_cursor() {
        let mut tabela = Tabela::nova();
        let elementos: Vec<Elemento> = (0..130)
            .map(|i| elemento("botão", &format!("botão {i}"), i, 0, 10, 10))
            .collect();
        tabela.guardar("exec-1", 7, geracao(), elementos);
        let primeira = tabela.pagina("exec-1", None).unwrap();
        assert_eq!(primeira.itens.len(), POR_PAGINA);
        assert_eq!(primeira.total, 130);
        assert!(primeira.proximo.is_some());
        let cursor = primeira.proximo.unwrap();
        let segunda = tabela.pagina("exec-1", Some(&cursor)).unwrap();
        assert_eq!(segunda.itens.len(), POR_PAGINA);
        assert_eq!(segunda.total, 130);
        let terceira = tabela
            .pagina("exec-1", Some(&segunda.proximo.unwrap()))
            .unwrap();
        assert_eq!(terceira.itens.len(), 10);
        assert!(terceira.proximo.is_none());
    }

    #[test]
    fn cursor_mexido_e_de_outra_execucao() {
        let mut tabela = Tabela::nova();
        let elementos: Vec<Elemento> = (0..70)
            .map(|i| elemento("botão", &format!("botão {i}"), i, 0, 10, 10))
            .collect();
        tabela.guardar("exec-1", 7, geracao(), elementos);
        let primeira = tabela.pagina("exec-1", None).unwrap();
        let cursor = primeira.proximo.unwrap();
        let mut mexido = cursor.clone();
        let ultimo = mexido.pop().unwrap();
        mexido.push(if ultimo == 'A' { 'B' } else { 'A' });
        assert!(tabela.pagina("exec-1", Some(&mexido)).is_err());
        assert!(tabela.pagina("exec-2", Some(&cursor)).is_err());
    }

    #[test]
    fn resolver_token_antigo_e_de_outra_execucao() {
        let mut tabela = Tabela::nova();
        tabela.guardar(
            "exec-1",
            7,
            geracao(),
            vec![elemento("botão", "OK", 10, 20, 100, 40)],
        );
        let primeira = tabela.pagina("exec-1", None).unwrap();
        let token = primeira.itens[0].0.clone();
        assert!(tabela.resolver("exec-2", &token).is_err());
        tabela.guardar(
            "exec-1",
            8,
            geracao(),
            vec![elemento("botão", "Novo", 0, 0, 10, 10)],
        );
        let erro = tabela.resolver("exec-1", &token).unwrap_err();
        assert!(erro.contains("leitura antiga"));
    }

    #[test]
    fn guardar_limita_e_substitui() {
        let mut tabela = Tabela::nova();
        let muitos: Vec<Elemento> = (0..600)
            .map(|i| elemento("botão", &format!("botão {i}"), i, 0, 10, 10))
            .collect();
        tabela.guardar("exec-1", 7, geracao(), muitos);
        let pagina = tabela.pagina("exec-1", None).unwrap();
        assert_eq!(pagina.total, MAX_ELEMENTOS);
        tabela.guardar(
            "exec-1",
            9,
            geracao(),
            vec![elemento("botão", "Só um", 0, 0, 10, 10)],
        );
        let pagina = tabela.pagina("exec-1", None).unwrap();
        assert_eq!(pagina.total, 1);
    }

    #[test]
    fn esquecer_remove() {
        let mut tabela = Tabela::nova();
        tabela.guardar(
            "exec-1",
            7,
            geracao(),
            vec![elemento("botão", "OK", 10, 20, 100, 40)],
        );
        tabela.esquecer("exec-1");
        assert!(tabela.pagina("exec-1", None).is_err());
    }

    #[test]
    fn reencontrar_casos() {
        let antigo = elemento("botão", "OK", 10, 20, 100, 40);
        let mesmo = elemento("botão", "OK", 10, 20, 100, 40);
        assert_eq!(reencontrar(&antigo, &[mesmo]).unwrap().nome, "OK");
        let movido = elemento("botão", "OK", 50, 60, 100, 40);
        assert_eq!(reencontrar(&antigo, &[movido]).unwrap().x, 50);
        let outro = elemento("botão", "Cancelar", 10, 20, 100, 40);
        assert_eq!(
            reencontrar(&antigo, &[outro]).unwrap_err(),
            "o elemento sumiu"
        );
        let desabilitado = Elemento {
            habilitado: false,
            ..antigo.clone()
        };
        assert!(reencontrar(&antigo, &[desabilitado]).is_err());
        let a = elemento("botão", "OK", 10, 20, 100, 40);
        let b = elemento("botão", "OK", 50, 60, 100, 40);
        // Dois iguais: vale o que ficou no lugar; se nenhum ficou, não dá para saber qual é.
        assert_eq!(reencontrar(&antigo, &[a, b.clone()]).unwrap().x, 10);
        let c = elemento("botão", "OK", 90, 60, 100, 40);
        assert!(reencontrar(&antigo, &[b, c]).is_err());
    }
}
