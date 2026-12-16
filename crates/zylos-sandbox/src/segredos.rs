use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Representa a configuração de um segredo e seus hosts permitidos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segredo {
    /// Nome da variável de ambiente (ex: OPENAI_API_KEY).
    pub nome: String,
    /// Lista de hosts permitidos para injeção do valor real.
    pub hosts: Vec<String>,
}

/// Estrutura interna que associa um marcador ao valor real e metadados.
#[derive(Clone)]
struct EntradaCofre {
    marcador: String,
    valor_real: Vec<u8>,
    hosts: Vec<String>,
}

/// Cofre seguro que gerencia segredos, marcadores e injeção/mascaramento.
/// O valor real nunca é exposto via Debug.
pub struct Cofre {
    entradas: Vec<(String, EntradaCofre)>,
}

impl fmt::Debug for Cofre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for (nome, entrada) in &self.entradas {
            map.entry(nome, &entrada.marcador);
        }
        map.finish()
    }
}

/// Registro de tentativa de uso de segredo em host não permitido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tentativa {
    /// Nome do segredo tentado.
    pub segredo: String,
    /// Host onde a tentativa ocorreu.
    pub host: String,
}

impl Cofre {
    /// Cria um novo cofre vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self {
            entradas: Vec::new(),
        }
    }

    /// Guarda o valor real e devolve o marcador gerado.
    /// Marcador formato: zylos-seg-<nome_minusculo>-<24_aleatorios>
    pub fn guardar(&mut self, s: Segredo, valor_real: String) -> String {
        let mut rng = thread_rng();
        let sufixo: String = (&mut rng)
            .sample_iter(&Alphanumeric)
            .take(24)
            .map(char::from)
            .collect();

        let nome_lower = s.nome.to_lowercase();
        let marcador = format!("zylos-seg-{nome_lower}-{sufixo}");

        let entrada = EntradaCofre {
            marcador: marcador.clone(),
            valor_real: valor_real.into_bytes(),
            hosts: s.hosts,
        };

        self.entradas.push((s.nome, entrada));
        marcador
    }

    /// Retorna pares (nome, marcador) para configurar o ambiente do sandbox.
    #[must_use]
    pub fn ambiente_do_sandbox(&self) -> Vec<(String, String)> {
        self.entradas
            .iter()
            .map(|(nome, e)| (nome.clone(), e.marcador.clone()))
            .collect()
    }

    /// Injeta valores reais em cabeçalhos e corpo apenas para hosts permitidos.
    /// Retorna lista de tentativas negadas (marcador presente mas host não autorizado).
    pub fn injetar(
        &self,
        host: &str,
        cabecalhos: &mut [(String, String)],
        corpo: &mut Vec<u8>,
    ) -> Vec<Tentativa> {
        let mut tentativas_negadas = Vec::new();

        for (nome, entrada) in &self.entradas {
            let marcador_bytes = entrada.marcador.as_bytes();
            let permitido = entrada.hosts.iter().any(|h| host_casa(h, host));

            if permitido {
                // Substitui marcador pelo valor real nos cabeçalhos
                // Segurança: valores reais são armazenados como UTF-8 válido na criação
                // O valor veio de uma String em `guardar`, então é UTF-8; sem pânico mesmo assim.
                let valor_str = String::from_utf8_lossy(&entrada.valor_real);
                for (_, v) in cabecalhos.iter_mut() {
                    if v.contains(&entrada.marcador) {
                        *v = v.replace(&entrada.marcador, &valor_str);
                    }
                }
                // Substitui marcador pelo valor real no corpo (binário seguro)
                substituir_bytes(corpo, marcador_bytes, &entrada.valor_real);
            } else {
                // Verifica se o marcador está presente em cabeçalhos ou corpo
                let presente_em_cabecalho = cabecalhos
                    .iter()
                    .any(|(_, v)| v.contains(&entrada.marcador));
                let presente_em_corpo = encontrar_bytes(corpo, marcador_bytes).is_some();

                if presente_em_cabecalho || presente_em_corpo {
                    tentativas_negadas.push(Tentativa {
                        segredo: nome.clone(),
                        host: host.to_string(),
                    });
                }
            }
        }

        tentativas_negadas
    }

    /// Mascara qualquer ocorrência de valores reais na resposta, trocando pelo marcador.
    pub fn mascarar_resposta(&self, corpo: &mut Vec<u8>) {
        for (_, entrada) in &self.entradas {
            if entrada.valor_real.len() >= 8 {
                substituir_bytes(corpo, &entrada.valor_real, entrada.marcador.as_bytes());
            }
        }
    }

    /// Detecta vazamentos: retorna nomes dos segredos cujo valor real (>=8 bytes) aparece no texto.
    #[must_use]
    pub fn vazamentos(&self, texto: &[u8]) -> Vec<String> {
        self.entradas
            .iter()
            .filter(|(_, e)| {
                e.valor_real.len() >= 8 && encontrar_bytes(texto, &e.valor_real).is_some()
            })
            .map(|(nome, _)| nome.clone())
            .collect()
    }
}

/// F56.12: o proxy de saída usa o cofre para trocar marcador por valor real.
impl zylos_egress::saida::Injetor for Cofre {
    fn trocar(
        &self,
        host: &str,
        cabecalhos: &mut [(String, String)],
        corpo: &mut Vec<u8>,
    ) -> Vec<String> {
        self.injetar(host, cabecalhos, corpo)
            .into_iter()
            .map(|t| t.segredo)
            .collect()
    }

    fn negados(&self, cabecalhos: &[(String, String)], corpo: &[u8]) -> Vec<String> {
        self.entradas
            .iter()
            .filter(|(_, e)| {
                cabecalhos.iter().any(|(_, v)| v.contains(&e.marcador))
                    || encontrar_bytes(corpo, e.marcador.as_bytes()).is_some()
            })
            .map(|(nome, _)| nome.clone())
            .collect()
    }

    fn mascarar(&self, corpo: &mut Vec<u8>) {
        self.mascarar_resposta(corpo);
    }

    fn segredos(&self) -> Vec<String> {
        self.entradas.iter().map(|(nome, _)| nome.clone()).collect()
    }
}

/// Verifica se um padrão de host casa com o host fornecido.
/// Suporta curinga "*.x.com", ignora porta e diferença de maiúsculas.
#[must_use]
pub fn host_casa(padrao: &str, host: &str) -> bool {
    let padrao = padrao.trim().to_lowercase();
    let host_limpo = host.split(':').next().unwrap_or(host).trim().to_lowercase();

    if padrao.starts_with("*.") {
        let sufixo = &padrao[1..]; // inclui o ponto: ".x.com"
                                   // `*.` sozinho (ou com rótulo vazio) não vale: liberaria qualquer host com ponto.
        let dominio = &sufixo[1..];
        if dominio.is_empty()
            || dominio
                .split('.')
                .any(|r| r.is_empty() || !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        {
            return false;
        }
        host_limpo.ends_with(sufixo) && host_limpo.len() > sufixo.len()
    } else {
        padrao == host_limpo
    }
}

/// Substitui todas as ocorrências de `busca` por `substituto` em `dados`.
fn substituir_bytes(dados: &mut Vec<u8>, busca: &[u8], substituto: &[u8]) {
    if busca.is_empty() {
        return;
    }
    let mut resultado = Vec::with_capacity(dados.len());
    let mut i = 0;
    while i + busca.len() <= dados.len() {
        if &dados[i..i + busca.len()] == busca {
            resultado.extend_from_slice(substituto);
            i += busca.len();
        } else {
            resultado.push(dados[i]);
            i += 1;
        }
    }
    // Copia o restante caso sobre algum byte
    if i < dados.len() {
        resultado.extend_from_slice(&dados[i..]);
    }
    *dados = resultado;
}

/// Encontra a primeira ocorrência de `agulha` em `palheiro`.
fn encontrar_bytes(palheiro: &[u8], agulha: &[u8]) -> Option<usize> {
    if agulha.is_empty() || agulha.len() > palheiro.len() {
        return None;
    }
    palheiro
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_segredo_nao_vaza_para_dentro() {
        let mut cofre = Cofre::novo();
        let seg = Segredo {
            nome: "OPENAI_API_KEY".into(),
            hosts: vec!["api.openai.com".into()],
        };
        let chave_real = "sk-chave-super-secreta-1234567890";
        let _marcador = cofre.guardar(seg, chave_real.to_string());

        let env = cofre.ambiente_do_sandbox();
        for (_nome, valor) in &env {
            assert_ne!(valor, chave_real);
            assert!(valor.starts_with("zylos-seg-openai_api_key-"));
        }

        // Simula /proc/1/environ com os valores do sandbox
        let mut env_bytes = Vec::new();
        for (k, v) in &env {
            env_bytes.extend_from_slice(k.as_bytes());
            env_bytes.push(b'=');
            env_bytes.extend_from_slice(v.as_bytes());
            env_bytes.push(0);
        }

        let vazamentos = cofre.vazamentos(&env_bytes);
        assert!(vazamentos.is_empty());
    }

    #[test]
    fn injeta_so_no_host_permitido() {
        let mut cofre = Cofre::novo();
        let seg = Segredo {
            nome: "OPENAI_API_KEY".into(),
            hosts: vec!["api.openai.com".into()],
        };
        let chave_real = "sk-chave-real-abcdef1234567890";
        let marcador = cofre.guardar(seg, chave_real.to_string());

        // Host permitido
        let mut cab = vec![("Authorization".into(), format!("Bearer {}", marcador))];
        let mut corpo = vec![];
        let negadas = cofre.injetar("api.openai.com", &mut cab, &mut corpo);
        assert!(negadas.is_empty());
        assert_eq!(cab[0].1, format!("Bearer {}", chave_real));

        // Host não permitido
        let mut cab2 = vec![("Authorization".into(), format!("Bearer {}", marcador))];
        let mut corpo2 = vec![];
        let negadas2 = cofre.injetar("evil.com", &mut cab2, &mut corpo2);
        assert_eq!(negadas2.len(), 1);
        assert_eq!(negadas2[0].segredo, "OPENAI_API_KEY");
        assert_eq!(negadas2[0].host, "evil.com");
        assert_eq!(cab2[0].1, format!("Bearer {}", marcador));
    }

    #[test]
    fn curinga_de_host() {
        assert!(host_casa("*.openai.com", "api.openai.com"));
        assert!(host_casa("*.openai.com", "sub.api.openai.com"));
        assert!(!host_casa("*.openai.com", "openai.com"));
        assert!(!host_casa("*.openai.com", "notopenai.com"));
        assert!(host_casa("API.OPENAI.COM", "api.openai.com"));
        assert!(host_casa("api.openai.com", "API.OPENAI.COM:443"));
        assert!(!host_casa("*.", "qualquer.coisa"));
        // Rótulo vazio ou com caractere estranho também não vale (F58.8).
        assert!(!host_casa("*.a..com", "x.a..com"));
        assert!(!host_casa("*.a b.com", "x.a b.com"));
        assert!(!host_casa("*. ", "qualquer.coisa"));
        assert!(!host_casa("*..com", "x..com"));
    }

    #[test]
    fn injeta_no_corpo_binario() {
        let mut cofre = Cofre::novo();
        let seg = Segredo {
            nome: "BIN_KEY".into(),
            hosts: vec!["bin.example.com".into()],
        };
        let chave = "chave-binaria-segura-xyz123456";
        let marcador = cofre.guardar(seg, chave.to_string());

        let prefixo = b"\x00\x01\x02";
        let sufixo = b"\xff\xfe\xfd";
        let mut corpo = Vec::new();
        corpo.extend_from_slice(prefixo);
        corpo.extend_from_slice(marcador.as_bytes());
        corpo.extend_from_slice(sufixo);

        let mut cab = vec![];
        cofre.injetar("bin.example.com", &mut cab, &mut corpo);

        let mut esperado = Vec::new();
        esperado.extend_from_slice(prefixo);
        esperado.extend_from_slice(chave.as_bytes());
        esperado.extend_from_slice(sufixo);
        assert_eq!(corpo, esperado);
    }

    #[test]
    fn mascara_resposta_que_ecoa_a_chave() {
        let mut cofre = Cofre::novo();
        let seg = Segredo {
            nome: "ECHO_KEY".into(),
            hosts: vec!["echo.example.com".into()],
        };
        let chave = "chave-ecoada-segura-abc123456789";
        let marcador = cofre.guardar(seg, chave.to_string());

        let mut corpo = format!("resposta: {} fim", chave).into_bytes();
        cofre.mascarar_resposta(&mut corpo);

        let corpo_str = String::from_utf8_lossy(&corpo);
        assert!(corpo_str.contains(&marcador));
        assert!(!corpo_str.contains(chave));
    }

    #[test]
    fn debug_nao_mostra_chave() {
        let mut cofre = Cofre::novo();
        let seg = Segredo {
            nome: "SECRET".into(),
            hosts: vec!["x.com".into()],
        };
        let chave = "valor-ultra-secreto-que-nao-pode-vazar";
        cofre.guardar(seg, chave.to_string());

        let debug = format!("{:?}", cofre);
        assert!(!debug.contains(chave));
        assert!(debug.contains("zylos-seg-secret-"));
    }

    #[test]
    fn marcadores_sao_distintos() {
        let mut cofre = Cofre::novo();
        let seg1 = Segredo {
            nome: "A".into(),
            hosts: vec![],
        };
        let seg2 = Segredo {
            nome: "B".into(),
            hosts: vec![],
        };
        let m1 = cofre.guardar(seg1, "val1-abcdefghij1234567890".into());
        let m2 = cofre.guardar(seg2, "val2-abcdefghij1234567890".into());
        assert_ne!(m1, m2);
    }
}
