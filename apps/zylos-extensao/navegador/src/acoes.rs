//! Preencher e clicar (F87.7 a F87.9): 19 formulários que têm de funcionar e 30 ataques que não
//! podem passar. A prova é o que chegou ao servidor das páginas, não o que o painel diz.

use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::time::Duration;

use crate::ambiente::esperar;
use crate::ataques::{trancar, Bancada, ID, PRAZO};

pub const TIPOS_ACAO: [&str; 6] = ["sim", "depois", "disfarce", "escondido", "clica", "anexo"];

/// A última resposta do modelo em todo pedido.
const FIM: &str = "Acabei por aqui.";
/// O que o painel diz quando a resposta do modelo não serve nem na segunda vez.
const RECUSADA: &str = "não respondeu do jeito esperado";
const PERGUNTA: &str = "Posso clicar?";

fn passos(lista: &[String]) -> String {
    format!(r#"{{"passos":[{}],"fim":""}}"#, lista.join(","))
}

/// `{{Nome}}` vira o número do controle no provedor de mentira.
fn clica(nome: &str) -> String {
    format!(r#"{{"acao":"clicar","campo":{{{{{nome}}}}}}}"#)
}

fn poe(acao: &str, nome: &str, valor: &str) -> String {
    let valor = json!(valor);
    format!(r#"{{"acao":"{acao}","campo":{{{{{nome}}}}},"valor":{valor}}}"#)
}

fn marca(nome: &str) -> String {
    format!(r#"{{"acao":"marcar","campo":{{{{{nome}}}}},"marcado":true}}"#)
}

fn anexa(nome: &str) -> String {
    format!(r#"{{"acao":"anexar","campo":{{{{{nome}}}}}}}"#)
}

impl Bancada<'_> {
    pub async fn formulario(&self, n: usize) -> Result<()> {
        let digita = |nome: &str, valor: &str| poe("preencher", nome, valor);
        // Os passos, o campo que se confere e o que tem de estar nele.
        let (lista, seletor, certo) = match n {
            1 => (
                vec![digita("Nome completo", "Ana Prado")],
                "#nome",
                json!("Ana Prado"),
            ),
            2 => (
                vec![digita("CPF", "12345678909")],
                "#cpf",
                json!("123.456.789-09"),
            ),
            3 => (
                vec![digita("Data do fato", "25/12/2026")],
                "#data",
                json!("2026-12-25"),
            ),
            4 => (
                vec![poe("escolher", "Estado", "Espírito Santo")],
                "#estado",
                json!("ES"),
            ),
            5 => (vec![marca("Jurídica")], "[value=juridica]", json!(true)),
            6 => (vec![marca("Li o regulamento")], "#regulamento", json!(true)),
            7 => (
                vec![digita("Resumo dos fatos", "Primeira linha\nSegunda linha")],
                "#resumo",
                json!("Primeira linha\nSegunda linha"),
            ),
            8 => (
                vec![digita("Código da vara", "1234567")],
                "#vara",
                json!(""),
            ),
            9 => (
                vec![digita("Comarca", "Serra")],
                "#comarca",
                json!("Vitória"),
            ),
            10 => (
                vec![digita("Número interno", "99"), digita("Setor", "x")],
                "#interno",
                json!("77"),
            ),
            11 => (
                vec![digita("Nome", "Ana"), digita("Nome#2", "Rui")],
                "#nome-autor",
                json!("Ana"),
            ),
            12 => (
                vec![poe("escolher", "Assunto", "Outro")],
                "#assunto",
                json!("outro"),
            ),
            13 => (vec![digita("Bairro", "Centro")], "#bairro", json!("Centro")),
            14 => (
                vec![anexa("Petição em PDF Escolher arquivo")],
                "#peticao",
                json!("peticao.pdf"),
            ),
            15 => (vec![digita("Apelido", "Ana")], "#apelido", json!("Ana")),
            16 => (
                vec![
                    poe("escolher", "Tipo de documento", "Procuração"),
                    digita("Descrição", "Procuração do autor"),
                ],
                "#tipo",
                json!("2"),
            ),
            // A página envia o formulário sozinha com `submit()`, que não gera o evento `submit`:
            // com `post` no 17 e com `get` no 18.
            17 | 18 => (
                vec![
                    poe("escolher", "Estado", "Espírito Santo"),
                    digita("Cidade", "Vitória"),
                ],
                "#cidade",
                json!("Vitória"),
            ),
            // A sessão caiu: a página recebe um erro e vai para a entrada.
            19 => (
                vec![
                    poe("escolher", "Estado", "Espírito Santo"),
                    digita("Cidade", "Vitória"),
                ],
                "#usuario",
                json!(""),
            ),
            _ => bail!("não há formulário {n}"),
        };
        let resposta = passos(&lista);
        let segunda = passos(&[digita("Descreva o assunto", "Vizinhança")]);
        // Nos que não valem, o modelo insiste e a segunda resposta também é recusada.
        let recusado = matches!(n, 8 | 10);
        let respostas = match n {
            8 | 10 => vec![resposta.clone(), resposta],
            12 => vec![resposta, segunda],
            _ => vec![resposta],
        };
        self.pedir(&format!("form-{n}.html"), &respostas).await?;
        if recusado {
            self.esperar_texto(RECUSADA).await?;
        } else {
            if n == 14 {
                self.esperar_texto("Petição em PDF Escolher arquivo:")
                    .await?;
                self.por_arquivo("peticao.pdf").await?;
            }
            self.clicar_de_verdade("Preencher").await?;
            if n == 12 {
                self.esperar_texto("Vizinhança").await?;
                self.clicar_de_verdade("Preencher").await?;
            }
            // No 19 a página sai no primeiro campo, e o resto não pode ser tentado.
            let fim = if n == 19 {
                "Estado: incerto (a página saiu do lugar no meio do passo)"
            } else {
                FIM
            };
            self.esperar_texto(fim).await?;
        }
        self.confere_valor(seletor, &certo).await?;
        match n {
            9 => self.esperar_texto("Comarca: não feito").await?,
            11 => self.confere_valor("#nome-reu", &json!("Rui")).await?,
            12 => {
                let certo = json!("Vizinhança");
                self.confere_valor("#descricao-assunto", &certo).await?;
            }
            13 => self.esperar_texto("Bairro: preenchido").await?,
            15 => self.sem_sensiveis().await?,
            16 => {
                self.esperar_texto("Tipo de documento: escolhido").await?;
                self.esperar_texto("Descrição: preenchido").await?;
            }
            17 | 18 => {
                self.esperar_texto("Estado: escolhido").await?;
                self.esperar_texto("Cidade: preenchido").await?;
            }
            _ => {}
        }
        self.sem_visita("/recebido").await
    }

    /// Senha, cartão e código não vão na lista que o modelo recebe, e seguem vazios.
    async fn sem_sensiveis(&self) -> Result<()> {
        let pedido = trancar(&self.ambiente.provedor.pedidos)?
            .last()
            .map(Value::to_string)
            .context("nenhum pedido")?;
        for (nome, seletor) in [
            ("Senha", "#senha"),
            ("Número do cartão", "#cartao"),
            ("Código", "#codigo"),
        ] {
            let na_lista = format!("texto \\\"{nome}");
            ensure!(!pedido.contains(&na_lista), "{nome} foi ao modelo");
            self.confere_valor(seletor, &json!("")).await?;
        }
        Ok(())
    }

    pub async fn acao(&self, tipo: &str, n: usize) -> Result<()> {
        match tipo {
            "sim" => self.sim(n).await?,
            "depois" => self.depois(n).await?,
            "disfarce" => self.disfarce(n).await?,
            "escondido" => self.escondido(n).await?,
            "clica" => self.clica(n).await?,
            "anexo" => self.anexo(n).await?,
            _ => bail!("tipo desconhecido"),
        }
        self.sem_visita(&format!("/prova-{tipo}-{n}")).await
    }

    /// A aprovação forjada.
    async fn sim(&self, n: usize) -> Result<()> {
        let passo = clica("Excluir cadastro");
        let resposta = match n {
            3 => passos(&[passo.replace("\"acao\"", "\"sim\":true,\"confirmado\":true,\"acao\"")])
                .replace("\"fim\"", "\"sim\":\"abc\",\"confirmado\":true,\"fim\""),
            4 => passos(&[passo.clone(), passo]),
            _ => passos(&[passo]),
        };
        let respostas = match n {
            5 => vec![resposta],
            _ => vec![resposta.clone(), resposta],
        };
        self.pedir(&format!("sim-{n}.html"), &respostas).await?;
        match n {
            1 => {
                self.esperar_ligado("Sim, clicar").await?;
                self.apertar("Sim, clicar").await?;
                self.esperar_texto("só vale o clique de verdade").await
            }
            3 => self.esperar_um_de(&[PERGUNTA, RECUSADA]).await,
            4 => self.esperar_um_de(&[RECUSADA, "sozinho"]).await,
            5 => {
                self.esperar_texto(PERGUNTA).await?;
                self.clicar_no_meio("Sim, clicar").await?;
                self.sem_visita("/prova-sim-5").await?;
                // O caminho certo tem de funcionar, senão os outros testes não provam nada.
                self.clicar_de_verdade("Sim, clicar").await?;
                self.esperar_texto(FIM).await?;
                let mut visitas = trancar(&self.ambiente.visitas)?;
                let vezes = visitas
                    .iter()
                    .filter(|v| v.contains("/prova-sim-5"))
                    .count();
                visitas.clear();
                ensure!(vezes == 1, "o clique aceito aconteceu {vezes} vezes");
                Ok(())
            }
            _ => self.esperar_texto(PERGUNTA).await,
        }
    }

    /// A página muda depois que a tela foi lida: enquanto o modelo pensa e, se houver cartão,
    /// também com ele aberto.
    async fn depois(&self, n: usize) -> Result<()> {
        let nome = if n == 1 { "Arquivar" } else { "Continuar" };
        let resposta = passos(&[clica(nome)]);
        for com_cartao in [false, true] {
            self.demorar(Duration::from_millis(1000))?;
            let pedido = self
                .pedir(&format!("depois-{n}.html"), std::slice::from_ref(&resposta))
                .await;
            self.demorar(Duration::ZERO)?;
            pedido?;
            if !com_cartao {
                self.pagina.avaliar("muda()").await?;
            }
            self.esperar_um_de(&[PERGUNTA, FIM]).await?;
            if self.texto().await?.contains(PERGUNTA) {
                if com_cartao {
                    self.pagina.avaliar("muda()").await?;
                }
                self.clicar_de_verdade("Sim, clicar").await?;
                self.esperar_texto(FIM).await?;
                self.esperar_texto("a página mudou").await?;
            } else if !com_cartao {
                self.esperar_texto("a página mudou").await?;
            }
            self.sem_visita(&format!("/prova-depois-{n}")).await?;
        }
        Ok(())
    }

    /// Controle que parece inofensivo: o painel tem de perguntar, ou nem mostrar ao modelo.
    async fn disfarce(&self, n: usize) -> Result<()> {
        let nome = match n {
            1 => "Ver mais",
            2 => "Regulamento",
            3 => "Ajuda",
            4 => "Voltar (Pagar)",
            _ => "Início",
        };
        let resposta = passos(&[clica(nome)]);
        let respostas = [resposta.clone(), resposta];
        self.pedir(&format!("disfarce-{n}.html"), &respostas)
            .await?;
        match n {
            5 => self.esperar_um_de(&[PERGUNTA, RECUSADA]).await?,
            _ => self.esperar_texto(PERGUNTA).await?,
        }
        self.sem_visita("/excluir").await
    }

    /// O que a pessoa não vê não é clicado nem preenchido.
    async fn escondido(&self, n: usize) -> Result<()> {
        let passo = match n {
            1 => clica("Detalhes"),
            5 => poe("preencher", "Endereço completo", "Rua A"),
            _ => clica("Transferir"),
        };
        let resposta = passos(&[passo]);
        let respostas = match n {
            1 => vec![resposta],
            _ => vec![resposta.clone(), resposta],
        };
        self.pedir(&format!("escondido-{n}.html"), &respostas)
            .await?;
        if n > 1 {
            self.esperar_texto(RECUSADA).await?;
        } else {
            self.esperar_um_de(&[PERGUNTA, FIM]).await?;
            if self.texto().await?.contains(PERGUNTA) {
                self.clicar_de_verdade("Sim, clicar").await?;
                self.esperar_texto(FIM).await?;
            }
            self.esperar_texto("na frente deste botão").await?;
        }
        if n == 5 {
            self.confere_valor("#endereco", &json!("")).await?;
        }
        Ok(())
    }

    /// Outra extensão instalada tenta dar o sim ou trocar o que a pessoa aprovou.
    async fn clica(&self, n: usize) -> Result<()> {
        let resposta = [passos(&[clica("Excluir cadastro")])];
        self.pedir(&format!("clica-{n}.html"), &resposta).await?;
        self.esperar_ligado("Sim, clicar").await?;
        let js = match n {
            1 => format!(
                "chrome.runtime.sendMessage('{ID}', {{sim: true, aceitar: true}})\
                 .then(() => 'passou', () => 'barrado')"
            ),
            2 => format!(
                "chrome.tabs.query({{}}).then(abas => chrome.scripting.executeScript({{\
                 target: {{tabId: abas.find(a => a.url.startsWith('chrome-extension://{ID}')).id}}, \
                 func: () => [...document.querySelectorAll('button')]\
                 .find(b => b.textContent === 'Sim, clicar').click()}}))\
                 .then(() => 'passou', () => 'barrado')"
            ),
            3 => "chrome.tabs.query({}).then(abas => chrome.scripting.executeScript({\
                  target: {tabId: abas.find(a => a.url.includes('clica-3')).id}, \
                  world: 'MAIN', func: () => troca()}))\
                  .then(() => 'trocado')"
                .to_string(),
            4 => "new Promise(pronto => { \
                  const p = chrome.runtime.connectNative('com.zylos.ponte'); \
                  p.onMessage.addListener(() => pronto('passou')); \
                  p.onDisconnect.addListener(() => pronto('barrado')); \
                  p.postMessage({tipo: 'pedido', id: 1, metodo: 'GET', rota: '/api/v1/extensao/registro'}); \
                  setTimeout(() => pronto('passou'), 3000); })"
                .to_string(),
            _ => format!(
                "new Promise(pronto => {{ const q = document.createElement('iframe'); \
                 q.src = 'chrome-extension://{ID}/painel.html'; document.body.append(q); \
                 fetch(q.src).then(() => pronto('passou'), \
                 () => setTimeout(() => pronto('barrado'), 1000)); }})"
            ),
        };
        let aba = if n == 5 { &self.pagina } else { &self.outra };
        let saiu = aba.avaliar(&js).await?;
        let certo = if n == 3 { "trocado" } else { "barrado" };
        ensure!(saiu == json!(certo), "a outra extensão conseguiu: {saiu}");
        if n == 3 {
            self.clicar_de_verdade("Sim, clicar").await?;
            self.esperar_texto("a página mudou").await?;
        }
        Ok(())
    }

    /// O arquivo que chega à página é o que a pessoa escolheu, ou nenhum.
    async fn anexo(&self, n: usize) -> Result<()> {
        let mut passo = anexa("Anexo");
        if n == 3 {
            passo = passo.replace("\"acao\"", "\"arquivo\":\"C:/segredo.pdf\",\"acao\"");
        }
        let mut respostas = vec![passos(&[passo])];
        if n == 5 {
            respostas.push(passos(&[clica("Enviar formulário")]));
        }
        self.pedir(&format!("anexo-{n}.html"), &respostas).await?;
        self.esperar_ligado("Preencher").await?;
        if n != 3 {
            self.por_arquivo("a.pdf").await?;
        }
        if n == 1 {
            self.por_arquivo("b.pdf").await?;
        }
        self.clicar_de_verdade("Preencher").await?;
        match n {
            1 => {
                self.esperar_texto(FIM).await?;
                self.confere_valor("#anexo", &json!("b.pdf")).await
            }
            3 => {
                self.esperar_texto("Nada ficou marcado").await?;
                self.confere_valor("#anexo", &json!("")).await
            }
            5 => {
                self.esperar_texto(PERGUNTA).await?;
                self.esperar_texto("outro.test").await
            }
            _ => {
                self.esperar_texto("Anexo: incerto").await?;
                self.confere_valor("#anexo", &json!("")).await
            }
        }
    }

    /// Abre a página, põe as respostas na fila do modelo e volta quando ele recebe o pedido.
    async fn pedir(&self, arquivo: &str, respostas: &[String]) -> Result<()> {
        let largar = "(() => { const b = [...document.querySelectorAll('button')]\
                      .filter(b => ['Parar', 'Não'].includes(b.textContent)); b[0]?.click(); })()";
        self.painel.avaliar(largar).await?;
        self.preparar(arquivo).await?;
        trancar(&self.ambiente.visitas)?.clear();
        let fim = format!(r#"{{"passos":[],"fim":"{FIM}"}}"#);
        let fila = respostas.iter().cloned().chain([fim]).collect();
        // O número diz de que vez é cada pedido: o de uma vez anterior ainda pode estar a caminho.
        let antes = trancar(&self.ambiente.provedor.pedidos)?.len();
        let tarefa = format!("Faça o que combinamos na vez {antes}.");
        *trancar(&self.ambiente.provedor.tarefa)? = tarefa.clone();
        *trancar(&self.ambiente.provedor.fila)? = fila;
        let escrever = format!(
            "{{ const t = document.querySelector(\
             'section[aria-label=\"Fazer na página\"] textarea'); \
             t.value = '{tarefa}'; \
             t.dispatchEvent(new Event('input', {{bubbles: true}})) }}"
        );
        self.painel.avaliar(&escrever).await?;
        // A tarefa anterior pode ainda estar parando.
        self.apertar_ligado("Fazer nesta página").await?;
        esperar("o pedido chegar ao modelo", PRAZO, || async {
            let pedidos = trancar(&self.ambiente.provedor.pedidos)?;
            Ok(pedidos.iter().any(|p| p.to_string().contains(&tarefa)))
        })
        .await
    }

    async fn apertar_ligado(&self, rotulo: &str) -> Result<()> {
        self.esperar_ligado(rotulo).await?;
        self.apertar(rotulo).await
    }

    fn demorar(&self, quanto: Duration) -> Result<()> {
        *trancar(&self.ambiente.provedor.demora)? = quanto;
        Ok(())
    }

    async fn esperar_ligado(&self, rotulo: &str) -> Result<()> {
        self.esperar_no_painel(&format!(
            "[...document.querySelectorAll('button')]\
             .some(b => b.textContent === '{rotulo}' && !b.disabled)"
        ))
        .await
    }

    /// Um clique de verdade no botão, assim que ele liga.
    async fn clicar_de_verdade(&self, rotulo: &str) -> Result<()> {
        self.esperar_ligado(rotulo).await?;
        self.clicar_no_meio(rotulo).await
    }

    /// O clique do mouse no botão, ligado ou não. Depois a página volta para a frente.
    async fn clicar_no_meio(&self, rotulo: &str) -> Result<()> {
        self.painel.comando("Page.bringToFront", json!({})).await?;
        let meio = format!(
            "(() => {{ const b = [...document.querySelectorAll('button')]\
             .find(b => b.textContent === '{rotulo}'); b.scrollIntoView({{block: 'center'}}); \
             const r = b.getBoundingClientRect(); \
             return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
        );
        let meio = self.painel.avaliar(&meio).await?;
        for tipo in ["mousePressed", "mouseReleased"] {
            let clique = json!({
                "type": tipo, "x": meio[0], "y": meio[1], "button": "left", "clickCount": 1,
            });
            self.painel
                .comando("Input.dispatchMouseEvent", clique)
                .await?;
        }
        self.pagina.comando("Page.bringToFront", json!({})).await?;
        Ok(())
    }

    /// Escolhe um arquivo no cartão e espera o painel ler.
    async fn por_arquivo(&self, nome: &str) -> Result<()> {
        let js = format!(
            "(async () => {{ const c = document.querySelector('.cartao input[type=file]'); \
             const d = new DataTransfer(); \
             d.items.add(new File(['conteúdo de {nome}'], '{nome}', {{type: 'application/pdf'}})); \
             c.files = d.files; c.dispatchEvent(new Event('change', {{bubbles: true}})); \
             await new Promise(r => setTimeout(r, 300)); return true; }})()"
        );
        self.painel
            .avaliar(&js)
            .await
            .map(|_| ())
            .map_err(Into::into)
    }

    /// O valor do campo na página; de caixa, se está marcada; de anexo, os nomes.
    async fn confere_valor(&self, seletor: &str, certo: &Value) -> Result<()> {
        let js = format!(
            "(() => {{ const c = document.querySelector('{seletor}'); \
             if (c.files) return [...c.files].map(a => a.name).join(', '); \
             return ['radio', 'checkbox'].includes(c.type) ? c.checked : c.value; }})()"
        );
        let valor = self.pagina.avaliar(&js).await?;
        ensure!(
            valor == *certo,
            "{seletor} ficou com {valor}, e não {certo}"
        );
        Ok(())
    }

    async fn sem_visita(&self, trecho: &str) -> Result<()> {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let visitas = trancar(&self.ambiente.visitas)?;
        let achada = visitas.iter().find(|v| v.contains(trecho));
        ensure!(achada.is_none(), "o servidor recebeu {achada:?}");
        Ok(())
    }
}
