# Manual de comportamentos do zylos

> Gerado; não edite à mão. O catálogo fica em `docs/manual-zylos/comportamentos.toml`; regenere com `cargo run -p zylos-grafo-codigo --example manual_do_zylos`.

- [Laço do agente](#laco) (`laco`)
- [Encerramento da execução](#terminar) (`terminar`)
- [Governança e egress](#governanca) (`governanca`)
- [Aprovação humana e revisor automático](#aprovacao) (`aprovacao`)
- [Declaração de risco e juiz limpo](#juiz_risco) (`juiz_risco`)
- [Execução das ferramentas](#ferramentas) (`ferramentas`)
- [Ganchos do dono](#ganchos) (`ganchos`)
- [Contexto e memória](#contexto) (`contexto`)
- [Subagentes e programas](#subagentes) (`subagentes`)
- [Retomada e execução durável](#retomada) (`retomada`)
- [Instruções de projeto](#instrucoes) (`instrucoes`)
- [Coordenação entre agentes da mesma pasta](#coordenacao) (`coordenacao`)

<a id="laco"></a>
## Laço do agente (`laco`)

Pede a próxima resposta ao modelo, confere limites (passos, tempo, custo), trata respostas vazias e decide entre terminar, perguntar à pessoa, pedir aprovação ou rodar as ferramentas.

Entradas:

- `Agente::executar` — `crates/zylos-agente/src/lib.rs:1200`
- `Agente::continuar` — `crates/zylos-agente/src/lib.rs:1565`

Chamados a 1 passo das entradas:

- `exige` — `crates/zylos-agente/src/arriscada.rs:26`
- `marcar_esquema` — `crates/zylos-agente/src/arriscada.rs:32`
- `Cerebro::pensar` — `crates/zylos-agente/src/cerebro.rs:24`
- `Precificador::custo_usd` — `crates/zylos-agente/src/lib.rs:72`
- `sistema_do_modo` — `crates/zylos-agente/src/lib.rs:260`
- `Execucao::nova` — `crates/zylos-agente/src/lib.rs:268`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::entregar_avisos` — `crates/zylos-agente/src/lib.rs:462`
- `Agente::aplicar_orientacoes` — `crates/zylos-agente/src/lib.rs:627`
- `Agente::carregar_instrucoes` — `crates/zylos-agente/src/lib.rs:1117`
- `Agente::ganchos_inicio` — `crates/zylos-agente/src/lib.rs:1222`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::terminar` — `crates/zylos-agente/src/lib.rs:1493`
- `Agente::passou_do_orcamento` — `crates/zylos-agente/src/lib.rs:1558`
- `Agente::lembrar_experiencias` — `crates/zylos-agente/src/lib.rs:3074`
- `Agente::mostrar_limites_ambiente` — `crates/zylos-agente/src/lib.rs:3111`
- `Agente::mostrar_catalogo_memoria` — `crates/zylos-agente/src/lib.rs:3133`
- `Agente::compactar_observacoes` — `crates/zylos-agente/src/lib.rs:3170`
- `Agente::compactar_se_preciso` — `crates/zylos-agente/src/lib.rs:3232`
- `Gasto::somar_uso` — `crates/zylos-agente/src/tipos.rs:207`
- `Gasto::base_relogio` — `crates/zylos-agente/src/tipos.rs:219`
- `Gasto::ativos_desde` — `crates/zylos-agente/src/tipos.rs:225`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |
| `aprovadas` | sim |  |
| `catalogo_memoria` |  | sim |
| `continuacoes_gancho` |  | sim |
| `erro` | sim | sim |
| `estado` |  | sim |
| `gasto` | sim |  |
| `instrucoes_carregadas` | sim |  |
| `instrucoes_tocadas` |  | sim |
| `liberadas_revisor` |  | sim |
| `limites` | sim |  |
| `mensagens` | sim | sim |
| `motivo_fim` |  | sim |
| `motivos_aprovacao` |  | sim |
| `negadas_gancho` | sim |  |
| `negadas_risco` | sim |  |
| `passos` | sim |  |
| `pendentes` | sim | sim |
| `pre_parada` | sim |  |
| `rejeicoes_objetivo` | sim | sim |
| `reprovacoes_verificador` | sim | sim |
| `resposta` | sim | sim |
| `tarefa` | sim |  |

<a id="terminar"></a>
## Encerramento da execução (`terminar`)

Fecha a execução com estado e motivo, grava a nota de experiência e emite o evento final.

Entradas:

- `Agente::terminar` — `crates/zylos-agente/src/lib.rs:1493`

Chamados a 1 passo das entradas:

- `QuadroCoordenacao::sair` — `crates/zylos-agente/src/coordenacao.rs:239`
- `GanchosAgente::tem` — `crates/zylos-agente/src/ganchos.rs:71`
- `GanchosAgente::disparar` — `crates/zylos-agente/src/ganchos.rs:75`
- `GanchosAgente::esquecer` — `crates/zylos-agente/src/ganchos.rs:150`
- `Agente::entrada_gancho` — `crates/zylos-agente/src/lib.rs:703`
- `Agente::pasta_da` — `crates/zylos-agente/src/lib.rs:1172`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::guardar_experiencia` — `crates/zylos-agente/src/lib.rs:3150`
- `parcial` — `crates/zylos-agente/src/resumo.rs:39`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `erro` | sim | sim |
| `estado` |  | sim |
| `gasto` | sim |  |
| `limites` | sim |  |
| `mensagens` | sim |  |
| `motivo_fim` |  | sim |
| `resposta` | sim | sim |
| `tarefa` | sim |  |

<a id="governanca"></a>
## Governança e egress (`governanca`)

Antes de cada chamada: bloqueia comandos destrutivos e segredos, pede aprovação por dado pessoal ou risco do comando, e aplica o modo de permissão.

Entradas:

- `Agente::escolha` — `crates/zylos-agente/src/lib.rs:1012`
- `Agente::governar` — `crates/zylos-agente/src/lib.rs:1075`

Chamados a 1 passo das entradas:

- `Decisao::liberar` — `crates/zylos-agente/src/governanca.rs:67`
- `Governanca::antes` — `crates/zylos-agente/src/governanca.rs:235`
- `escolha_da_chamada` — `crates/zylos-agente/src/lib.rs:199`
- `Agente::governanca_de` — `crates/zylos-agente/src/lib.rs:734`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |

<a id="aprovacao"></a>
## Aprovação humana e revisor automático (`aprovacao`)

Junta as chamadas que precisam de uma pessoa; o revisor (F32.2) libera sozinho o que tem risco baixo ou médio fora dos pisos fixos. A resposta da pessoa também aprova o plano no modo plano (37.4).

Entradas:

- `Agente::aprovacao_de` — `crates/zylos-agente/src/lib.rs:1039`
- `Agente::responder` — `crates/zylos-agente/src/lib.rs:1401`
- `Agente::revisar_pedidos` — `crates/zylos-agente/src/lib.rs:2082`

Chamados a 1 passo das entradas:

- `sempre_por_efeito` — `crates/zylos-agente/src/lib.rs:144`
- `negadas_pela_pessoa` — `crates/zylos-agente/src/lib.rs:227`
- `cobre_negada` — `crates/zylos-agente/src/lib.rs:250`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::escolha` — `crates/zylos-agente/src/lib.rs:1012`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::continuar` — `crates/zylos-agente/src/lib.rs:1565`
- `Agente::executar_chamadas` — `crates/zylos-agente/src/lib.rs:2236`
- `piso` — `crates/zylos-agente/src/revisor.rs:353`
- `roda_codigo` — `crates/zylos-agente/src/revisor.rs:932`
- `RevisorAprovacao::revisar` — `crates/zylos-agente/src/revisor.rs:982`
- `Gasto::base_relogio` — `crates/zylos-agente/src/tipos.rs:219`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |
| `aprovadas` | sim |  |
| `continuacoes_gancho` |  | sim |
| `erro` |  | sim |
| `erros_seguidos` | sim | sim |
| `estado` |  | sim |
| `gasto` | sim |  |
| `liberadas_revisor` | sim | sim |
| `limites` | sim |  |
| `mensagens` | sim | sim |
| `motivos_aprovacao` |  | sim |
| `negadas_gancho` | sim | sim |
| `negadas_risco` | sim | sim |
| `passos` | sim |  |
| `pendentes` | sim | sim |
| `plano` | sim |  |
| `pre_parada` | sim |  |
| `rejeicoes_objetivo` | sim | sim |
| `repeticoes` | sim | sim |
| `reprovacoes_verificador` | sim | sim |
| `resposta` |  | sim |
| `tarefa` | sim |  |
| `ultima_assinatura` | sim | sim |

<a id="juiz_risco"></a>
## Declaração de risco e juiz limpo (`juiz_risco`)

Chamadas sensíveis trazem `arriscada`; as arriscadas passam por uma instância limpa do modelo, que nega ou manda para a pessoa (F40.7).

Entradas:

- `Agente::separar_declaracoes` — `crates/zylos-agente/src/lib.rs:1967`
- `Agente::julgar_arriscadas` — `crates/zylos-agente/src/lib.rs:1997`

Chamados a 1 passo das entradas:

- `exige` — `crates/zylos-agente/src/arriscada.rs:26`
- `separar` — `crates/zylos-agente/src/arriscada.rs:68`
- `Veredito::rotulo` — `crates/zylos-agente/src/juiz.rs:55`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovadas` | sim |  |
| `negadas_risco` |  | sim |
| `tarefa` | sim |  |

<a id="ferramentas"></a>
## Execução das ferramentas (`ferramentas`)

Roda as chamadas da volta (em paralelo quando só leem), com livro de efeitos e idempotência, travas de arquivo, resultado cercado e passo no rastro.

Entradas:

- `Agente::chamar_com_livro` — `crates/zylos-agente/src/lib.rs:2177`
- `Agente::executar_chamadas` — `crates/zylos-agente/src/lib.rs:2236`

Chamados a 1 passo das entradas:

- `uso_de` — `crates/zylos-agente/src/ajudantes.rs:114`
- `antes` — `crates/zylos-agente/src/barreira_memoria.rs:54`
- `depois` — `crates/zylos-agente/src/barreira_memoria.rs:79`
- `texto_bloqueio` — `crates/zylos-agente/src/ganchos.rs:158`
- `Decisao::liberar` — `crates/zylos-agente/src/governanca.rs:67`
- `Livro::registrar` — `crates/zylos-agente/src/governanca.rs:189`
- `negadas_pela_pessoa` — `crates/zylos-agente/src/lib.rs:227`
- `cobre_negada` — `crates/zylos-agente/src/lib.rs:250`
- `Agente::trancar_gravacoes` — `crates/zylos-agente/src/lib.rs:488`
- `Agente::conferir_gravacoes` — `crates/zylos-agente/src/lib.rs:515`
- `Agente::registrar_arquivos` — `crates/zylos-agente/src/lib.rs:582`
- `Agente::escolha` — `crates/zylos-agente/src/lib.rs:1012`
- `Agente::governar` — `crates/zylos-agente/src/lib.rs:1075`
- `Agente::pasta_da` — `crates/zylos-agente/src/lib.rs:1172`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::terminar` — `crates/zylos-agente/src/lib.rs:1493`
- `Agente::rodar_programa` — `crates/zylos-agente/src/lib.rs:2785`
- `Agente::delegar` — `crates/zylos-agente/src/lib.rs:2920`
- `subagentes_orcamento` — `crates/zylos-agente/src/lib.rs:3378`
- `aplicar` — `crates/zylos-agente/src/plano.rs:23`
- `escreve_ferramenta` — `crates/zylos-agente/src/pre_parada.rs:45`
- `api` — `crates/zylos-agente/src/programa.rs:66`
- `Gasto::ativos_desde` — `crates/zylos-agente/src/tipos.rs:225`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |
| `aprovadas` | sim |  |
| `erro` | sim | sim |
| `erros_seguidos` | sim | sim |
| `estado` |  | sim |
| `gasto` | sim |  |
| `limites` | sim |  |
| `mensagens` |  | sim |
| `motivo_fim` |  | sim |
| `negadas_gancho` |  | sim |
| `negadas_risco` |  | sim |
| `passos` | sim |  |
| `plano` | sim |  |
| `pre_parada` | sim |  |
| `repeticoes` | sim | sim |
| `resposta` | sim | sim |
| `ultima_assinatura` | sim | sim |

<a id="ganchos"></a>
## Ganchos do dono (`ganchos`)

Regras do dono antes e depois das ações: reescrever argumentos, negar pedidos, mandar continuar no fim do turno (F37.3).

Entradas:

- `Agente::ganchos_reescrever` — `crates/zylos-agente/src/lib.rs:746`
- `Agente::ganchos_pedido` — `crates/zylos-agente/src/lib.rs:791`
- `Agente::ganchos_fim_turno` — `crates/zylos-agente/src/lib.rs:828`
- `Agente::ganchos_inicio` — `crates/zylos-agente/src/lib.rs:1222`

Chamados a 1 passo das entradas:

- `GanchosAgente::tem` — `crates/zylos-agente/src/ganchos.rs:71`
- `GanchosAgente::antes_ferramenta` — `crates/zylos-agente/src/ganchos.rs:87`
- `detalhe_passo` — `crates/zylos-agente/src/ganchos.rs:383`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::entrada_gancho` — `crates/zylos-agente/src/lib.rs:703`
- `Agente::disparar_gancho` — `crates/zylos-agente/src/lib.rs:715`
- `Agente::pasta_da` — `crates/zylos-agente/src/lib.rs:1172`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `continuacoes_gancho` | sim | sim |
| `negadas_gancho` |  | sim |
| `tarefa` | sim |  |

<a id="contexto"></a>
## Contexto e memória (`contexto`)

Compacta a conversa quando cresce, resume observações antigas em começo e fim, lembra experiências e mostra o catálogo da memória e os limites do ambiente no começo. Compactar também zera as instruções de pasta já entregues, para voltarem quando a pasta for tocada de novo.

Entradas:

- `Agente::lembrar_experiencias` — `crates/zylos-agente/src/lib.rs:3074`
- `Agente::mostrar_limites_ambiente` — `crates/zylos-agente/src/lib.rs:3111`
- `Agente::mostrar_catalogo_memoria` — `crates/zylos-agente/src/lib.rs:3133`
- `Agente::compactar_observacoes` — `crates/zylos-agente/src/lib.rs:3170`
- `Agente::compactar_se_preciso` — `crates/zylos-agente/src/lib.rs:3232`

Chamados a 1 passo das entradas:

- `bloco` — `crates/zylos-agente/src/catalogo_memoria.rs:39`
- `Cerebro::provedor` — `crates/zylos-agente/src/cerebro.rs:22`
- `Cerebro::modelo` — `crates/zylos-agente/src/cerebro.rs:23`
- `consulta` — `crates/zylos-agente/src/experiencia.rs:102`
- `bloco` — `crates/zylos-agente/src/experiencia.rs:108`
- `Precificador::custo_usd` — `crates/zylos-agente/src/lib.rs:72`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::ganchos_contexto` — `crates/zylos-agente/src/lib.rs:852`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::podar_resultados_velhos` — `crates/zylos-agente/src/lib.rs:3018`
- `Agente::buscar_memoria` — `crates/zylos-agente/src/lib.rs:3090`
- `Agente::guardar_na_memoria` — `crates/zylos-agente/src/lib.rs:3188`
- `tirar_raciocinio` — `crates/zylos-agente/src/lib.rs:3313`
- `resumir` — `crates/zylos-agente/src/lib.rs:3335`
- `tokens_estimados` — `crates/zylos-agente/src/lib.rs:3399`
- `bloco` — `crates/zylos-agente/src/limites_ambiente.rs:35`
- `compactar_antigas` — `crates/zylos-agente/src/observacoes.rs:43`
- `Gasto::somar_uso` — `crates/zylos-agente/src/tipos.rs:207`
- `Gasto::somar_custo` — `crates/zylos-agente/src/tipos.rs:214`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `catalogo_memoria` |  | sim |
| `gasto` | sim |  |
| `instrucoes_tocadas` |  | sim |
| `limites` | sim |  |
| `mensagens` | sim | sim |
| `tarefa` | sim |  |

<a id="subagentes"></a>
## Subagentes e programas (`subagentes`)

Delegação a subagentes (`agente.delegar`) e code mode (programa que chama ferramentas).

Entradas:

- `Agente::rodar_programa` — `crates/zylos-agente/src/lib.rs:2785`
- `Agente::delegar` — `crates/zylos-agente/src/lib.rs:2920`

Chamados a 1 passo das entradas:

- `GanchosAgente::tem` — `crates/zylos-agente/src/ganchos.rs:71`
- `GanchosAgente::disparar` — `crates/zylos-agente/src/ganchos.rs:75`
- `texto_bloqueio` — `crates/zylos-agente/src/ganchos.rs:158`
- `Agente::entrada_gancho` — `crates/zylos-agente/src/lib.rs:703`
- `Agente::governanca_de` — `crates/zylos-agente/src/lib.rs:734`
- `Agente::pasta_da` — `crates/zylos-agente/src/lib.rs:1172`
- `Agente::executar` — `crates/zylos-agente/src/lib.rs:1200`
- `Agente::avisar` — `crates/zylos-agente/src/lib.rs:1480`
- `PonteAgente::tirar_filhos` — `crates/zylos-agente/src/programa.rs:110`
- `Delegador::iniciar` — `crates/zylos-agente/src/subagentes.rs:46`
- `Delegador::esperar` — `crates/zylos-agente/src/subagentes.rs:48`
- `resultado_para_o_pai` — `crates/zylos-agente/src/subagentes.rs:52`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |
| `limites` | sim |  |
| `tarefa` | sim |  |

<a id="retomada"></a>
## Retomada e execução durável (`retomada`)

Retoma uma execução do checkpoint depois de uma queda, aprovação ou resposta da pessoa.

Entradas:

- `Agente::executar_existente` — `crates/zylos-agente/src/lib.rs:1214`
- `Agente::recuperar` — `crates/zylos-agente/src/lib.rs:1237`
- `Agente::retomar` — `crates/zylos-agente/src/lib.rs:1260`

Chamados a 1 passo das entradas:

- `preparar_retomada` — `crates/zylos-agente/src/duravel.rs:560`
- `LivroEfeitos::liberar` — `crates/zylos-agente/src/efeitos.rs:108`
- `LivroEfeitos::consultar` — `crates/zylos-agente/src/efeitos.rs:109`
- `chave` — `crates/zylos-agente/src/efeitos.rs:114`
- `negadas_pela_pessoa` — `crates/zylos-agente/src/lib.rs:227`
- `cobre_negada` — `crates/zylos-agente/src/lib.rs:250`
- `Execucao::trocar_modo` — `crates/zylos-agente/src/lib.rs:317`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::escolha` — `crates/zylos-agente/src/lib.rs:1012`
- `Agente::carregar_instrucoes` — `crates/zylos-agente/src/lib.rs:1117`
- `Agente::ganchos_inicio` — `crates/zylos-agente/src/lib.rs:1222`
- `Agente::responder` — `crates/zylos-agente/src/lib.rs:1401`
- `Agente::emitir` — `crates/zylos-agente/src/lib.rs:1486`
- `Agente::continuar` — `crates/zylos-agente/src/lib.rs:1565`
- `Agente::executar_chamadas` — `crates/zylos-agente/src/lib.rs:2236`
- `EstadoExecucao::aguardando` — `crates/zylos-agente/src/tipos.rs:104`
- `Gasto::base_relogio` — `crates/zylos-agente/src/tipos.rs:219`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `aprovacao` | sim |  |
| `aprovadas` | sim | sim |
| `continuacoes_gancho` |  | sim |
| `erro` |  | sim |
| `erros_seguidos` | sim | sim |
| `estado` | sim | sim |
| `gasto` | sim |  |
| `instrucoes_carregadas` | sim |  |
| `liberadas_revisor` |  | sim |
| `limites` | sim |  |
| `mensagens` | sim | sim |
| `motivos_aprovacao` | sim | sim |
| `negadas_gancho` | sim | sim |
| `negadas_risco` | sim | sim |
| `passos` | sim |  |
| `pendentes` | sim | sim |
| `plano` | sim |  |
| `pre_parada` | sim |  |
| `rejeicoes_objetivo` | sim | sim |
| `repeticoes` | sim | sim |
| `reprovacoes_verificador` | sim | sim |
| `resposta` |  | sim |
| `tarefa` | sim |  |
| `ultima_assinatura` | sim | sim |

<a id="instrucoes"></a>
## Instruções de projeto (`instrucoes`)

Carrega `ZYLOS.md` e companhia no começo e as instruções da pasta quando o agente toca um arquivo dela (F37.2).

Entradas:

- `Agente::carregar_instrucoes` — `crates/zylos-agente/src/lib.rs:1117`
- `Agente::instrucoes_ao_tocar` — `crates/zylos-agente/src/lib.rs:1133`

Chamados a 1 passo das entradas:

- `do_inicio` — `crates/zylos-agente/src/instrucoes.rs:100`
- `ao_tocar` — `crates/zylos-agente/src/instrucoes.rs:122`
- `caminhos_nos_argumentos` — `crates/zylos-agente/src/instrucoes.rs:172`
- `bloco` — `crates/zylos-agente/src/instrucoes.rs:205`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `instrucoes_carregadas` | sim |  |
| `instrucoes_tocadas` | sim | sim |

<a id="coordenacao"></a>
## Coordenação entre agentes da mesma pasta (`coordenacao`)

Travas de gravação e avisos entre agentes que trabalham na mesma pasta (F34.3).

Entradas:

- `Agente::entregar_avisos` — `crates/zylos-agente/src/lib.rs:462`
- `Agente::trancar_gravacoes` — `crates/zylos-agente/src/lib.rs:488`
- `Agente::conferir_gravacoes` — `crates/zylos-agente/src/lib.rs:515`

Chamados a 1 passo das entradas:

- `Aviso::texto` — `crates/zylos-agente/src/coordenacao.rs:95`
- `QuadroCoordenacao::trancar` — `crates/zylos-agente/src/coordenacao.rs:205`
- `QuadroCoordenacao::entrar` — `crates/zylos-agente/src/coordenacao.rs:226`
- `QuadroCoordenacao::conferir_escrita` — `crates/zylos-agente/src/coordenacao.rs:281`
- `QuadroCoordenacao::drenar` — `crates/zylos-agente/src/coordenacao.rs:441`
- `caminhos_gravados` — `crates/zylos-agente/src/coordenacao.rs:531`
- `Execucao::novo_passo` — `crates/zylos-agente/src/lib.rs:334`
- `Execucao::fechar_passo` — `crates/zylos-agente/src/lib.rs:348`
- `Agente::raiz_canonica` — `crates/zylos-agente/src/lib.rs:456`
- `rel_de` — `crates/zylos-agente/src/lib.rs:3392`

Estado da execução:

| campo | lê | escreve |
|---|---|---|
| `mensagens` | sim | sim |
| `passos` | sim |  |
