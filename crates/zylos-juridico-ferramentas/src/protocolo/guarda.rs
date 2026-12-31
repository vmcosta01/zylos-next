use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use chrono::{NaiveDate, Utc};

use zylos_juridico::cnj;
use zylos_juridico::conferencia_pje::{conferir, Achado, Gravidade};
use zylos_juridico::hashes::sha256_hex;
use zylos_juridico::limites_pje::{Limites, LimitesEmUso};
use zylos_juridico::normas::sem_acento;
use zylos_juridico::pasta_protocolo::{
    Arquivo, Conferido, Dados, Especie, Evento, Papel, Parte, Protocolo, ReciboGuardado, Situacao,
};
use zylos_juridico::recibo_pje::{ler, ErroRecibo, Recibo};

use super::pdf_tribunal::{examinar, preparar};
use zylos_word::pdf::{conversores, para_pdf};

use crate::pdf::paginas;

const EXT_ACEITAS: [&str; 8] = ["pdf", "docx", "doc", "odt", "rtf", "mp3", "mp4", "ogg"];

/// Um arquivo novo que entra no protocolo.
pub struct Novo {
    pub papel: Papel,
    pub tipo_documento: String,
    pub descricao: String,
    pub nome: String,
    pub bytes: Vec<u8>,
}

/// Guarda os protocolos em disco, um por tenant.
pub struct Guarda {
    pasta: PathBuf,
}

impl Guarda {
    /// `casa` é a pasta base; os protocolos ficam em `casa/protocolos/<tenant>`.
    pub fn novo(casa: &Path, tenant: &str) -> Self {
        let pasta = casa.join("protocolos").join(tenant_seguro(tenant));
        Self { pasta }
    }

    /// Cria um protocolo novo, já com o número CNJ formatado.
    pub fn criar(&self, quem: &str, dados: Dados) -> Result<Protocolo> {
        let dados = validar_dados(dados)?;
        let id = gerar_id(&dados.numero);
        let p = Protocolo {
            versao: 1,
            id: id.clone(),
            dados,
            arquivos: Vec::new(),
            conferido: None,
            situacao: Situacao::Preparando,
            recibo: None,
            historico: vec![Evento {
                quando: agora(),
                quem: quem.to_string(),
                o_que: "criado".to_string(),
            }],
        };
        let pasta = self.pasta_protocolo(&id);
        fs::create_dir_all(&pasta)
            .with_context(|| format!("não deu para criar {}", pasta.display()))?;
        self.gravar(&p)?;
        Ok(p)
    }

    /// Lista os protocolos, do mais novo para o mais velho. Pasta estragada é ignorada.
    pub fn listar(&self) -> Result<Vec<Protocolo>> {
        let mut achados = Vec::new();
        let Ok(entradas) = fs::read_dir(&self.pasta) else {
            return Ok(Vec::new());
        };
        for entrada in entradas.flatten() {
            let caminho = entrada.path().join("protocolo.json");
            let Ok(texto) = fs::read_to_string(&caminho) else {
                continue;
            };
            if let Ok(p) = serde_json::from_str::<Protocolo>(&texto) {
                achados.push(p);
            }
        }
        achados.sort_by(|a, b| {
            let quando_a = a.historico.first().map(|e| e.quando.as_str()).unwrap_or("");
            let quando_b = b.historico.first().map(|e| e.quando.as_str()).unwrap_or("");
            quando_b.cmp(quando_a)
        });
        Ok(achados)
    }

    /// Abre um protocolo e refaz os hashes de originais e partes.
    pub fn abrir(&self, id: &str) -> Result<Protocolo> {
        validar_id(id)?;
        let mut p = self.ler(id)?;
        refazer_hashes(&mut p, &self.pasta_protocolo(id))?;
        preencher_textos(&mut p, &self.pasta_protocolo(id))?;
        Ok(p)
    }

    /// Muda os dados do protocolo. Volta a Preparando e limpa a conferência.
    pub fn mudar_dados(&self, id: &str, quem: &str, dados: Dados) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        checar_editavel(&p)?;
        p.dados = validar_dados(dados)?;
        voltar_a_preparando(&mut p);
        registrar(&mut p, quem, "dados mudados");
        self.gravar(&p)?;
        Ok(p)
    }

    /// Junta um arquivo: converte Word, examina, guarda o original e as partes prontas.
    pub fn juntar(&self, id: &str, quem: &str, novo: Novo) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        checar_editavel(&p)?;
        if novo.papel == Papel::Peticao && p.arquivos.iter().any(|a| a.papel == Papel::Peticao) {
            bail!("já há uma petição neste protocolo");
        }
        let ext = extensao_de(&novo.nome)?;
        let especie = especie_de(&ext)?;
        let limites = self.limites()?.limites;
        let limite = limites.de(novo.papel, especie).bytes;
        let pasta = self.pasta_protocolo(id);
        let pasta_originais = pasta.join("originais");
        let pasta_prontos = pasta.join("prontos");
        let pasta_textos = pasta.join("textos");
        fs::create_dir_all(&pasta_originais)
            .with_context(|| format!("não deu para criar {}", pasta_originais.display()))?;
        fs::create_dir_all(&pasta_prontos)
            .with_context(|| format!("não deu para criar {}", pasta_prontos.display()))?;
        fs::create_dir_all(&pasta_textos)
            .with_context(|| format!("não deu para criar {}", pasta_textos.display()))?;
        let novo_id = proximo_id(&pasta_originais, &p)?;
        let caminho_original = pasta_originais.join(format!("{novo_id}.{ext}"));
        gravar_arquivo(&caminho_original, &novo.bytes)?;
        let mut avisos: Vec<String> = Vec::new();
        let caminho_pdf = pasta_originais.join(format!("{novo_id}.pdf"));
        let caminho_textos = pasta_textos.join(format!("{novo_id}.json"));
        let mut partes: Vec<Parte> = Vec::new();
        let resultado = (|| -> Result<Vec<String>> {
            if especie != Especie::Pdf {
                if novo.bytes.len() as u64 > limite {
                    bail!(
                        "o arquivo tem {} bytes e o limite é {limite} bytes",
                        novo.bytes.len()
                    );
                }
                let nome = format!("novo_{novo_id}_1.{ext}");
                partes.push(gravar_parte(&pasta_prontos, nome, &novo.bytes, None)?);
                return Ok(Vec::new());
            }
            let pdf = if eh_word(&ext) {
                let conversores = conversores(&|n| std::env::var(n).ok());
                let (pdf, aviso) = para_pdf(
                    &caminho_original,
                    &conversores,
                    std::time::Duration::from_secs(180),
                )
                .context("não deu para converter o documento")?;
                avisos.extend(aviso);
                gravar_arquivo(&caminho_pdf, &pdf)?;
                pdf
            } else {
                novo.bytes.clone()
            };
            avisos.extend(
                examinar(&pdf)
                    .context("não deu para examinar o PDF")?
                    .avisos,
            );
            let textos = paginas(&caminho_pdf)
                .context("não deu para ler o texto do PDF; sem texto não há conferência")?;
            let json =
                serde_json::to_string(&textos).context("não deu para montar o texto do PDF")?;
            gravar_arquivo(&caminho_textos, json.as_bytes())?;
            let (pedacos, mais) = preparar(&pdf, limite).context("não deu para preparar o PDF")?;
            avisos.extend(mais);
            for (i, pedaco) in pedacos.iter().enumerate() {
                let nome = format!("novo_{novo_id}_{}.pdf", i + 1);
                let folhas = Some((pedaco.pagina_inicio, pedaco.pagina_fim));
                partes.push(gravar_parte(&pasta_prontos, nome, &pedaco.bytes, folhas)?);
            }
            Ok(textos)
        })();
        let texto = match resultado {
            Ok(texto) => texto,
            Err(e) => {
                for caminho in [&caminho_original, &caminho_pdf, &caminho_textos] {
                    let _ = fs::remove_file(caminho);
                }
                for parte in &partes {
                    let _ = fs::remove_file(pasta_prontos.join(&parte.nome));
                }
                return Err(e);
            }
        };
        p.arquivos.push(Arquivo {
            id: novo_id,
            papel: novo.papel,
            especie,
            tipo_documento: novo.tipo_documento,
            descricao: novo.descricao,
            nome_original: novo.nome,
            sha256: sha256_hex(&novo.bytes),
            bytes: novo.bytes.len() as u64,
            extensao: ext,
            texto,
            partes,
            avisos,
        });
        renomear_partes(&mut p, &pasta)?;
        voltar_a_preparando(&mut p);
        registrar(&mut p, quem, &format!("arquivo {novo_id} juntado"));
        self.gravar(&p)?;
        Ok(p)
    }

    /// Retira um arquivo pelo id dele. Volta a Preparando e limpa a conferência.
    pub fn retirar(&self, id: &str, quem: &str, arquivo: u32) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        checar_editavel(&p)?;
        let pos = p
            .arquivos
            .iter()
            .position(|a| a.id == arquivo)
            .ok_or_else(|| anyhow::anyhow!("arquivo {arquivo} não está no protocolo"))?;
        let retirado = p.arquivos.remove(pos);
        let pasta = self.pasta_protocolo(id);
        for parte in &retirado.partes {
            let _ = fs::remove_file(pasta.join("prontos").join(&parte.nome));
        }
        let _ = fs::remove_file(
            pasta
                .join("originais")
                .join(format!("{}.{}", retirado.id, retirado.extensao)),
        );
        if retirado.extensao != "pdf" && eh_word(&retirado.extensao) {
            let _ = fs::remove_file(pasta.join("originais").join(format!("{}.pdf", retirado.id)));
        }
        let _ = fs::remove_file(pasta.join("textos").join(format!("{}.json", retirado.id)));
        renomear_partes(&mut p, &pasta)?;
        voltar_a_preparando(&mut p);
        registrar(&mut p, quem, &format!("arquivo {arquivo} retirado"));
        self.gravar(&p)?;
        Ok(p)
    }

    /// Reordena os arquivos. A lista tem de ter os mesmos ids; renomeia as partes.
    pub fn reordenar(&self, id: &str, quem: &str, ordem: &[u32]) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        checar_editavel(&p)?;
        let mut ids: Vec<u32> = p.arquivos.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        let mut pedida: Vec<u32> = ordem.to_vec();
        pedida.sort_unstable();
        if ids != pedida {
            bail!("a ordem tem de ter os mesmos arquivos, sem repetir");
        }
        let mut novos: Vec<Arquivo> = Vec::new();
        for fid in ordem {
            if let Some(a) = p.arquivos.iter().find(|a| a.id == *fid) {
                novos.push(a.clone());
            }
        }
        if novos.iter().skip(1).any(|a| a.papel == Papel::Peticao) {
            bail!("a petição é sempre a primeira");
        }
        p.arquivos = novos;
        let pasta = self.pasta_protocolo(id);
        renomear_partes(&mut p, &pasta)?;
        voltar_a_preparando(&mut p);
        registrar(&mut p, quem, "ordem mudada");
        self.gravar(&p)?;
        Ok(p)
    }

    /// Confere o protocolo com os limites em uso e devolve os achados.
    pub fn achados(&self, p: &Protocolo, hoje: NaiveDate) -> Result<Vec<Achado>> {
        let limites = self.limites()?.limites;
        Ok(conferir(p, &limites, hoje))
    }

    /// Marca como conferido. Achado que impede exige motivo de até 300 caracteres.
    pub fn marcar_conferido(
        &self,
        id: &str,
        quem: &str,
        motivo: Option<String>,
        hoje: NaiveDate,
    ) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let gravado = self.ler(id)?;
        let mut p = self.abrir(id)?;
        checar_editavel(&p)?;
        if let Some(nome) = mudou_por_fora(&gravado, &p) {
            bail!("o arquivo {nome} mudou ou sumiu fora do zylos: retire e junte de novo");
        }
        let uso = self.limites()?;
        if uso.conferido_por.is_none() {
            bail!("confira antes os limites de tamanho na tela do PJe");
        }
        let achados = self.achados(&p, hoje)?;
        let impede = achados.iter().any(|a| a.gravidade == Gravidade::Impede);
        let motivo = motivo
            .map(|m| m.trim().to_string())
            .filter(|m| !m.is_empty());
        if impede && motivo.is_none() {
            bail!("há um achado que impede; informe o motivo");
        }
        if motivo.as_ref().is_some_and(|m| m.chars().count() > 300) {
            bail!("o motivo tem no máximo 300 caracteres");
        }
        p.conferido = Some(Conferido {
            quem: quem.to_string(),
            quando: agora(),
            selo: p.selo(),
            motivo,
        });
        p.situacao = Situacao::Conferido;
        registrar(&mut p, quem, "conferido");
        self.gravar(&p)?;
        Ok(p)
    }

    /// Diz que a pessoa enviou no PJe. Exige a conferência valendo.
    pub fn enviei(&self, id: &str, quem: &str) -> Result<Protocolo> {
        self.marcar_enviado(id, quem, None)
    }

    /// O sim da pessoa para o zylos assinar e enviar. Vale só para o selo que ela viu. Já fica
    /// "não confirmado" antes do clique: se algo cair no meio, ninguém envia de novo sem olhar.
    pub fn enviar_com_sim(&self, id: &str, quem: &str, selo: &str) -> Result<Protocolo> {
        self.marcar_enviado(id, quem, Some(selo))
    }

    fn marcar_enviado(&self, id: &str, quem: &str, selo: Option<&str>) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.abrir(id)?;
        if p.situacao != Situacao::Conferido {
            bail!("só dá para dizer que enviou depois de conferir");
        }
        if !p.conferencia_vale() {
            bail!("a conferência não vale; confira de novo");
        }
        if selo.is_some_and(|s| s != p.selo()) {
            bail!("a petição mudou depois do sim; confira de novo");
        }
        p.situacao = Situacao::NaoConfirmado;
        let o_que = match selo {
            Some(_) => "disse sim para o zylos assinar e enviar",
            None => "enviado no PJe",
        };
        registrar(&mut p, quem, o_que);
        self.gravar(&p)?;
        Ok(p)
    }

    /// Guarda o recibo. Legível vira Protocolado; ilegível fica NaoConfirmado.
    pub fn recibo(
        &self,
        id: &str,
        quem: &str,
        bytes: &[u8],
    ) -> Result<Result<Protocolo, ErroRecibo>> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        if p.situacao != Situacao::NaoConfirmado {
            bail!("o recibo só entra depois de enviar");
        }
        let pasta = self.pasta_protocolo(id);
        fs::create_dir_all(&pasta)
            .with_context(|| format!("não deu para criar {}", pasta.display()))?;
        let caminho = pasta.join("recibo.pdf");
        gravar_arquivo(&caminho, bytes)?;
        let texto = match paginas(&caminho) {
            Ok(paginas) if !paginas.is_empty() && paginas.iter().any(|t| !t.trim().is_empty()) => {
                paginas.join("\n")
            }
            _ => String::new(),
        };
        let resultado = if texto.is_empty() {
            Err(ErroRecibo::SemTexto)
        } else {
            ler(&texto, &p.dados.numero).and_then(|r| depois_da_conferencia(r, &p))
        };
        match resultado {
            Ok(lido) => {
                p.recibo = Some(ReciboGuardado {
                    sha256: sha256_hex(bytes),
                    lido: Some(lido),
                    confirmado_por: quem.to_string(),
                    quando: agora(),
                });
                p.situacao = Situacao::Protocolado;
                registrar(&mut p, quem, "recibo guardado");
                self.gravar(&p)?;
                Ok(Ok(p))
            }
            Err(e) => {
                p.recibo = Some(ReciboGuardado {
                    sha256: sha256_hex(bytes),
                    lido: None,
                    confirmado_por: quem.to_string(),
                    quando: agora(),
                });
                registrar(&mut p, quem, "recibo ilegível");
                self.gravar(&p)?;
                Ok(Err(e))
            }
        }
    }

    /// A pessoa viu a petição no processo. Só de NaoConfirmado.
    pub fn esta_la(&self, id: &str, quem: &str, observacao: &str) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        if p.situacao != Situacao::NaoConfirmado {
            bail!("só dá para confirmar depois de enviar");
        }
        let observacao = observacao.trim();
        if observacao.is_empty() {
            bail!("escreva o que você viu no processo");
        }
        if observacao.chars().count() > 300 {
            bail!("a observação tem no máximo 300 caracteres");
        }
        p.situacao = Situacao::Protocolado;
        let sha256 = p
            .recibo
            .as_ref()
            .map(|r| r.sha256.clone())
            .unwrap_or_default();
        p.recibo = Some(ReciboGuardado {
            sha256,
            lido: None,
            confirmado_por: quem.to_string(),
            quando: agora(),
        });
        registrar(&mut p, quem, &format!("visto no processo: {observacao}"));
        self.gravar(&p)?;
        Ok(p)
    }

    /// Volta a Preparando, só de NaoConfirmado. Tira o conferido.
    pub fn protocolar_de_novo(&self, id: &str, quem: &str) -> Result<Protocolo> {
        validar_id(id)?;
        let _trava = self.trava(id)?;
        let mut p = self.ler(id)?;
        if p.situacao != Situacao::NaoConfirmado {
            bail!("só dá para protocolar de novo depois de enviar");
        }
        p.situacao = Situacao::Preparando;
        p.conferido = None;
        p.recibo = None;
        registrar(&mut p, quem, "protocolar de novo");
        self.gravar(&p)?;
        Ok(p)
    }

    /// Há um protocolo com este id, mesmo que o arquivo dele esteja estragado.
    pub fn existe(&self, id: &str) -> bool {
        validar_id(id).is_ok() && self.pasta_protocolo(id).join("protocolo.json").exists()
    }

    /// Caminho de uma parte, só se o nome está em `partes`.
    pub fn caminho_da_parte(&self, id: &str, nome: &str) -> Result<PathBuf> {
        validar_id(id)?;
        let p = self.ler(id)?;
        let existe = p
            .arquivos
            .iter()
            .any(|a| a.partes.iter().any(|parte| parte.nome == nome));
        if !existe {
            bail!("não há parte com o nome {nome}");
        }
        Ok(self.pasta_protocolo(id).join("prontos").join(nome))
    }

    /// Pasta pronta para a pessoa subir os arquivos.
    pub fn pasta_pronta(&self, id: &str) -> Result<PathBuf> {
        validar_id(id)?;
        let pasta = self.pasta_protocolo(id).join("prontos");
        fs::create_dir_all(&pasta)
            .with_context(|| format!("não deu para criar {}", pasta.display()))?;
        Ok(pasta)
    }

    /// Limites em uso, ou os do TJES se ainda não foram confirmados.
    pub fn limites(&self) -> Result<LimitesEmUso> {
        let caminho = self.pasta.join("limites.json");
        match fs::read_to_string(&caminho) {
            Ok(texto) => {
                let v: LimitesEmUso = serde_json::from_str(&texto)
                    .with_context(|| format!("limites.json estragado em {}", caminho.display()))?;
                Ok(v)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(LimitesEmUso {
                limites: Limites::tjes(),
                conferido_por: None,
                quando: None,
            }),
            Err(e) => Err(e).with_context(|| format!("não deu para ler {}", caminho.display())),
        }
    }

    /// Confirma os limites, gravando quem e quando.
    pub fn confirmar_limites(&self, quem: &str, limites: Limites) -> Result<LimitesEmUso> {
        for (nome, l) in [
            ("petição", &limites.peticao_pdf),
            ("anexo", &limites.anexo_pdf),
            ("áudio", &limites.audio),
            ("vídeo", &limites.video),
        ] {
            if !(100_000..=100_000_000).contains(&l.bytes) {
                bail!("o limite de {nome} tem de ser de 100.000 a 100.000.000 bytes");
            }
        }
        fs::create_dir_all(&self.pasta)
            .with_context(|| format!("não deu para criar {}", self.pasta.display()))?;
        let uso = LimitesEmUso {
            limites,
            conferido_por: Some(quem.to_string()),
            quando: Some(agora()),
        };
        let caminho = self.pasta.join("limites.json");
        let texto =
            serde_json::to_string_pretty(&uso).context("não deu para montar o limites.json")?;
        gravar_arquivo(&caminho, texto.as_bytes())?;
        Ok(uso)
    }

    fn pasta_protocolo(&self, id: &str) -> PathBuf {
        self.pasta.join(id)
    }

    fn ler(&self, id: &str) -> Result<Protocolo> {
        let caminho = self.pasta_protocolo(id).join("protocolo.json");
        let texto = fs::read_to_string(&caminho)
            .with_context(|| format!("não achei o protocolo {}", id))?;
        serde_json::from_str(&texto).with_context(|| format!("protocolo {id} estragado"))
    }

    fn gravar(&self, p: &Protocolo) -> Result<()> {
        let pasta = self.pasta_protocolo(&p.id);
        fs::create_dir_all(&pasta)
            .with_context(|| format!("não deu para criar {}", pasta.display()))?;
        let caminho = pasta.join("protocolo.json");
        let texto =
            serde_json::to_string_pretty(p).context("não deu para montar o protocolo.json")?;
        gravar_arquivo(&caminho, texto.as_bytes())
    }

    /// Trava o protocolo com um arquivo. Devolve o guardião que libera ao cair.
    fn trava(&self, id: &str) -> Result<Trava> {
        let pasta = self.pasta_protocolo(id);
        if !pasta.join("protocolo.json").exists() {
            bail!("não achei o protocolo {id}");
        }
        let caminho = pasta.join("trava");
        let arq = File::create(&caminho)
            .with_context(|| format!("não deu para criar {}", caminho.display()))?;
        arq.lock()
            .with_context(|| format!("não deu para travar {}", caminho.display()))?;
        Ok(Trava { arq })
    }
}

struct Trava {
    arq: File,
}

impl Drop for Trava {
    fn drop(&mut self) {
        let _ = self.arq.unlock();
    }
}

/// Recibo mais velho que a conferência é de outra petição do mesmo processo. O recibo traz a hora
/// de Brasília.
fn depois_da_conferencia(recibo: Recibo, p: &Protocolo) -> std::result::Result<Recibo, ErroRecibo> {
    let conferido = p
        .conferido
        .as_ref()
        .and_then(|c| chrono::DateTime::parse_from_rfc3339(&c.quando).ok())
        // Folga de 10 minutos para o relógio do PC e o do tribunal.
        .map(|c| c.naive_utc() - chrono::Duration::hours(3) - chrono::Duration::minutes(10));
    match conferido {
        Some(limite) if recibo.quando < limite => Err(ErroRecibo::Anterior {
            quando: recibo.quando.format("%d/%m/%Y %H:%M").to_string(),
        }),
        _ => Ok(recibo),
    }
}

fn agora() -> String {
    Utc::now().to_rfc3339()
}

fn tenant_seguro(tenant: &str) -> String {
    let ok = !tenant.is_empty()
        && tenant.len() <= 64
        && tenant
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if ok {
        tenant.to_string()
    } else {
        let hex: String = tenant.bytes().map(|b| format!("{b:02x}")).collect();
        format!("x.{hex}")
    }
}

fn validar_id(id: &str) -> Result<()> {
    if id.len() == 12
        && id
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        Ok(())
    } else {
        bail!("id inválido: {id}")
    }
}

fn validar_dados(mut dados: Dados) -> Result<Dados> {
    let numero = cnj::ler(&dados.numero).ok_or_else(|| anyhow::anyhow!("número CNJ inválido"))?;
    if !numero.valido() {
        bail!("número CNJ inválido");
    }
    if dados.grau != 1 && dados.grau != 2 {
        bail!("o grau tem de ser 1 ou 2");
    }
    dados.representado = dados.representado.trim().to_string();
    if dados.representado.is_empty() {
        bail!("informe quem é representado");
    }
    if dados.sem_prazo && dados.prazo.is_some() {
        bail!("informe o prazo ou marque que não há prazo, não os dois");
    }
    dados.numero = numero.formatado();
    Ok(dados)
}

fn gerar_id(numero: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let entrada = format!("{numero}:{nanos}");
    sha256_hex(entrada.as_bytes())[..12].to_string()
}

fn checar_editavel(p: &Protocolo) -> Result<()> {
    if matches!(p.situacao, Situacao::NaoConfirmado | Situacao::Protocolado) {
        bail!("este protocolo já foi enviado");
    }
    Ok(())
}

fn voltar_a_preparando(p: &mut Protocolo) {
    p.situacao = Situacao::Preparando;
    p.conferido = None;
}

fn registrar(p: &mut Protocolo, quem: &str, o_que: &str) {
    p.historico.push(Evento {
        quando: agora(),
        quem: quem.to_string(),
        o_que: o_que.to_string(),
    });
}

fn extensao_de(nome: &str) -> Result<String> {
    let ext = Path::new(nome)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .ok_or_else(|| anyhow::anyhow!("o nome {nome} não tem extensão"))?;
    if !EXT_ACEITAS.contains(&ext.as_str()) {
        bail!(
            "extensão .{ext} não aceita; aceitas: {}",
            EXT_ACEITAS.join(", ")
        );
    }
    Ok(ext)
}

fn especie_de(ext: &str) -> Result<Especie> {
    Ok(match ext {
        "pdf" => Especie::Pdf,
        "docx" | "doc" | "odt" | "rtf" => Especie::Pdf,
        "mp3" => Especie::Audio,
        "mp4" | "ogg" => Especie::Video,
        _ => bail!(
            "extensão .{ext} não aceita; aceitas: {}",
            EXT_ACEITAS.join(", ")
        ),
    })
}

fn eh_word(ext: &str) -> bool {
    matches!(ext, "docx" | "doc" | "odt" | "rtf")
}

fn proximo_id(pasta_originais: &Path, p: &Protocolo) -> Result<u32> {
    let mut maior = p.arquivos.iter().map(|a| a.id).max().unwrap_or(0);
    if let Ok(entradas) = fs::read_dir(pasta_originais) {
        for entrada in entradas.flatten() {
            let nome = entrada.file_name();
            let nome = nome.to_string_lossy();
            if let Some(ponto) = nome.find('.') {
                if let Ok(n) = nome[..ponto].parse::<u32>() {
                    if n > maior {
                        maior = n;
                    }
                }
            }
        }
    }
    Ok(maior + 1)
}

/// `NN_descricao.ext`, com `_pN` quando o arquivo foi dividido.
fn nome_da_parte(posicao: usize, arquivo: &Arquivo, parte: usize, ext: &str) -> String {
    let mut base = String::new();
    for c in sem_acento(&arquivo.descricao).chars() {
        if c.is_ascii_alphanumeric() {
            base.push(c);
        } else if !base.is_empty() && !base.ends_with('_') {
            base.push('_');
        }
    }
    base.truncate(30);
    let base = match base.trim_end_matches('_') {
        "" => "arquivo",
        b => b,
    };
    let sufixo = if arquivo.partes.len() > 1 {
        format!("_p{}", parte + 1)
    } else {
        String::new()
    };
    format!("{:02}_{base}{sufixo}.{ext}", posicao + 1)
}

/// Dá às partes o nome da posição atual, com a petição sempre em primeiro. Passa por nomes
/// temporários para uma parte não cair em cima de outra.
fn renomear_partes(p: &mut Protocolo, pasta: &Path) -> Result<()> {
    let prontos = pasta.join("prontos");
    p.arquivos.sort_by_key(|a| a.papel != Papel::Peticao);
    let mut primeiras: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut segundas: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (posicao, arquivo) in p.arquivos.iter_mut().enumerate() {
        let nomes: Vec<String> = arquivo
            .partes
            .iter()
            .enumerate()
            .map(|(i, parte)| {
                let ext = parte.nome.rsplit('.').next().unwrap_or_default();
                nome_da_parte(posicao, arquivo, i, ext)
            })
            .collect();
        for (parte, novo) in arquivo.partes.iter_mut().zip(nomes) {
            if parte.nome == novo {
                continue;
            }
            let antigo = prontos.join(&parte.nome);
            // Parte apagada por fora não trava a mudança: a conferência é que acusa a falta.
            if antigo.exists() {
                let tmp = prontos.join(format!("tmp_{novo}"));
                primeiras.push((antigo, tmp.clone()));
                segundas.push((tmp, prontos.join(&novo)));
            }
            parte.nome = novo;
        }
    }
    primeiras.extend(segundas);
    mover_todos(&primeiras)
}

/// Faz as trocas em ordem; se uma falha, desfaz as anteriores, para o disco continuar igual ao
/// `protocolo.json`.
fn mover_todos(trocas: &[(PathBuf, PathBuf)]) -> Result<()> {
    for (i, (de, para)) in trocas.iter().enumerate() {
        if let Err(e) = fs::rename(de, para) {
            for (de, para) in trocas[..i].iter().rev() {
                let _ = fs::rename(para, de);
            }
            return Err(e).with_context(|| format!("não deu para renomear {}", de.display()));
        }
    }
    Ok(())
}

fn gravar_parte(
    prontos: &Path,
    nome: String,
    bytes: &[u8],
    paginas: Option<(u32, u32)>,
) -> Result<Parte> {
    gravar_arquivo(&prontos.join(&nome), bytes)?;
    Ok(Parte {
        nome,
        sha256: sha256_hex(bytes),
        bytes: bytes.len() as u64,
        paginas,
    })
}

/// O primeiro arquivo que não é mais o que o zylos guardou.
fn mudou_por_fora(gravado: &Protocolo, atual: &Protocolo) -> Option<String> {
    gravado
        .arquivos
        .iter()
        .zip(&atual.arquivos)
        .find(|(g, a)| g.sha256 != a.sha256 || g.partes != a.partes)
        .map(|(g, _)| g.nome_original.clone())
}

fn refazer_hashes(p: &mut Protocolo, pasta: &Path) -> Result<()> {
    for a in &mut p.arquivos {
        let caminho = pasta
            .join("originais")
            .join(format!("{}.{}", a.id, a.extensao));
        a.sha256 = hash_arquivo(&caminho).unwrap_or_default();
        a.bytes = tamanho_arquivo(&caminho);
        for parte in &mut a.partes {
            let pc = pasta.join("prontos").join(&parte.nome);
            parte.sha256 = hash_arquivo(&pc).unwrap_or_default();
            parte.bytes = tamanho_arquivo(&pc);
        }
    }
    Ok(())
}

fn preencher_textos(p: &mut Protocolo, pasta: &Path) -> Result<()> {
    for a in &mut p.arquivos {
        let caminho = pasta.join("textos").join(format!("{}.json", a.id));
        if let Ok(texto) = fs::read_to_string(&caminho) {
            if let Ok(textos) = serde_json::from_str::<Vec<String>>(&texto) {
                a.texto = textos;
            }
        }
    }
    Ok(())
}

fn hash_arquivo(caminho: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    File::open(caminho).ok()?.read_to_end(&mut bytes).ok()?;
    Some(sha256_hex(&bytes))
}

fn tamanho_arquivo(caminho: &Path) -> u64 {
    fs::metadata(caminho).map(|m| m.len()).unwrap_or(0)
}

fn gravar_arquivo(caminho: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = caminho.with_extension("tmp");
    {
        let mut arq =
            File::create(&tmp).with_context(|| format!("não deu para criar {}", tmp.display()))?;
        arq.write_all(bytes)
            .with_context(|| format!("não deu para gravar {}", tmp.display()))?;
    }
    fs::rename(&tmp, caminho)
        .with_context(|| format!("não deu para guardar {}", caminho.display()))?;
    Ok(())
}

#[cfg(test)]
mod testes;
