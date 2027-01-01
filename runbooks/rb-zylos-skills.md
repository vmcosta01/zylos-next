# Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-skills`, `crates/zylos-ferramentas`, `crates/zylos-evolucao`, `crates/zylos-assinatura`, `apps/zylos-cli`, `apps/zylos-gateway`, `apps/zylos-cockpit`

## 1. O que é

Uma skill é uma pasta com `SKILL.md` (cabeçalho com `name:` e `description:`) ou com `skill.json` (`name`, `description`, `entry_points`). O agente vê só nome e descrição, lê as instruções quando precisa e, se a skill tiver código, copia a pasta para o espaço de trabalho e roda com `codigo.executar`.

Skills nascem de vários caminhos: entrevista de tarefa, rotina gravada no navegador, `--help` de uma CLI instalada, execução bem-sucedida do agente, ou importação de um catálogo. Antes de entrar no catálogo, passam por lint de escrita, varredura do texto e, quando há assinatura, conferência de chave, conteúdo e repetição. Skills aprendidas pelo agente nascem em quarentena e só ficam ativas depois de usos sem alerta.

## 2. Nível Júnior: passo a passo

### Criar uma skill por entrevista

1. Rode `zylos-cli entrevistar <NOME>`.
2. Responda às 8 perguntas, uma por vez. O comando grava um rascunho de `SKILL.md` com 7 seções.
3. Leia o rascunho. Ajuste o texto se precisar.
4. Publique só depois de revisar. O código não oferece um comando para isso; use `skills.publicar` no chat, que pede aprovação.

### Criar uma skill gravando a tela

1. Rode `zylos-cli ensinar gravar <PASTA>` e faça a tarefa explicando em voz alta.
2. Rode `zylos-cli ensinar roteiro <PASTA>` e leia o roteiro.
3. Peça ao bot uma skill a partir dele. O passo a passo completo está em `rb-zylos-integracoes.md`.

### Usar o método de trabalho num bot de código

1. Dê ao bot acesso às skills `metodo-*`. A porta de entrada é `metodo-principios`: ela diz qual usar.
2. Para um defeito, o bot segue `metodo-corrigir-defeito`: reproduz duas vezes, conserta a causa e entrega o bloco `Evidência`.
3. Para medir, rode `bench_bugs` com `ZYLOS_BUGS_SKILL=metodo-corrigir-defeito`. A meta é 8 de 10 com prova.

### Criar uma skill a partir de uma CLI

1. No cockpit, abra o assistente "Importar CLI" do assimilador.
2. Informe o binário da CLI instalada. O zylos lê o `--help` dela e gera a skill.
3. Confira a skill gerada e a verificação na tela.
4. Se a verificação passar, grave na pasta das skills.

### Gravar uma rotina no navegador

1. Rode `zylos-cli rotina gravar <NOME> <URL>`.
2. Faça o fluxo no navegador que abrir.
3. Volte ao terminal e aperte Enter.
4. A skill vai para `~/.zylos/skills/<nome>`, sem senhas.
5. Para repetir, rode `zylos-cli rotina repetir <NOME>`. Segredos vêm do cofre, nunca do arquivo.

### Instalar uma skill de fora

1. Rode `zylos-cli skills buscar <FONTE> [TERMO]` para procurar no catálogo.
2. Rode `zylos-cli skills importar <FONTE>` com `--nome <NOME>` se a fonte tiver várias skills.
3. Leia a prévia: instruções, ferramentas, modelo, scripts, varredura e licença.
4. Se a licença for copyleft, confirme que entendeu a consequência.
5. Confirme a instalação. A skill entra como "não verificada": os scripts só saem com aprovação, a cada uso.

### Travar as skills instaladas

1. Rode `zylos-cli skills travar`.
2. Rode `zylos-cli skills conferir` para ver se algo mudou.
3. Se algo mudou, pare e trave de novo com `zylos-cli skills travar`.

Se algo não aparecer como esperado, pare e peça ajuda. Não edite a pasta de skills à mão sem travar de novo depois.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli entrevistar <NOME>` | Entrevista de tarefa: 8 perguntas viram rascunho de skill |
| `zylos-cli rotina gravar <NOME> <URL>` | Grava um fluxo no navegador e vira skill |
| `zylos-cli rotina repetir <NOME>` | Repete uma rotina gravada |
| `zylos-cli rotina conector <ROTINA> <CONECTOR>` | Chama um conector gravado, sem navegador |
| `zylos-cli rotina mod <ROTINA>` | Empacota conectores aprovados como mod |
| `zylos-cli skills buscar <FONTE> [TERMO]` | Procura skills numa pasta ou repositório git |
| `zylos-cli skills importar <FONTE>` | Instala uma skill de fora, depois da prévia |
| `zylos-cli skills travar` | Grava o `skills.lock` com a impressão de cada skill |
| `zylos-cli skills conferir` | Mostra o que mudou desde o `skills.lock` |
| `zylos-cli skills escolha` | Mede se cada pedido de exemplo acha a skill certa |

### Ferramentas do agente

| Ferramenta | Para que serve |
|---|---|
| `skills.listar` | Lista nome e descrição das skills |
| `skills.ler` | Lê as instruções de uma skill |
| `skills.copiar` | Copia a pasta da skill para o espaço de trabalho |
| `skills.copiar_aprovado` | Copia uma skill aprovada |
| `skills.propor` | Propõe uma skill nova |
| `skills.publicar` | Publica uma skill, pedindo aprovação |
| `skills.da_entrevista` | Gera o rascunho da entrevista |
| `skills.melhorar` | Melhora uma skill existente |
| `skills.carta_de_despedida` | Carta de despedida de uma skill |
| `programa.salvar` | Salva um programa como skill, pedindo aprovação |
| `programa.executar` | Executa uma skill com entrada |
| `skills.lock` | Confere o `skills.lock` |
| `skills.instalar_plugin` | Instala um plugin vindo do assimilador |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `POST /api/v1/skills/from-cli` | Gera skill a partir do `--help` de uma CLI |
| `POST /api/v1/skills/:nome/assimilate` | Inspeciona e grava o comportamento de uma skill instalada |
| `POST /api/v1/skills/:nome/assimilate/porte` | Roda o portão contra um plugin `.wasm` |
| `POST /api/v1/skills/importar` | Importa uma skill de um repositório git, com prévia |
| `GET /api/v1/skills/instaladas` | Lista as skills que `skills.listar` enxerga |
| `GET /api/v1/skills/contracts` | Contratos salvos no Editor de Skills |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_SKILLS_DIR` | Pastas de skills, várias separadas como no PATH |
| `ZYLOS_SKILLS_EXIGIR_ASSINATURA` | Exige assinatura de skill |
| `ZYLOS_SKILLS_EXIGIR_LOCK` | Exige `skills.lock` mesmo sem o arquivo |
| `ZYLOS_SKILLS_CLONE_MAX_MB` | Limite do clone ao importar |
| `ZYLOS_CHAVES_CONFIAVEIS` | Chaves públicas confiáveis |
| `ZYLOS_SKILLS_HOSTS` | Hosts permitidos para skills |
| `ZYLOS_DADOS` | Pasta de dados do zylos |
| `ZYLOS_SEGREDO_<NOME>` | Segredo de uma rotina, em maiúsculas |

### Arquivos e pastas

| Caminho | Para que serve |
|---|---|
| `SKILL.md` | Instruções da skill, com cabeçalho `name:` e `description:` |
| `skill.json` | Alternativa ao `SKILL.md`, com `name`, `description` e `entry_points` |
| `zylos-assinatura.json` | Assinatura Ed25519 da pasta da skill |
| `skills.lock` | Impressão digital de cada skill instalada |
| `skills-rascunho` | Pasta de rascunhos de skills |
| `rascunho.json` | Metadados do rascunho |
| `zylos-origem.json` | Marca a origem de uma skill importada |
| `conectores.json` | Conectores de API gravados numa rotina |
| `~/.zylos/skills` | Pasta padrão de skills |
| `~/.zylos/skills/<nome>` | Pasta de uma skill gravada por rotina |
| `~/.zylos/conhecimento/skills` | Skills escritas pela evolução |
| `./skills` | Skills do espaço de trabalho atual |
| `.zylos/skills` | Skills do repositório no espaço de trabalho |
| `.agents/skills` | Skills do repositório no espaço de trabalho |
| `.claude/skills` | Skills do repositório no espaço de trabalho |
| `<pasta de skills>/cli/cli-<bin>/SKILL.md` | Skill gerada a partir de uma CLI |
| `<ZYLOS_SKILLS_DIR>/assimilador/<nome>/` | Gravação do comportamento de uma skill |
| `arquivo/skills/<nome>` | Skill arquivada pelo curador |
| `skills/exemplos-escolha.jsonl` | Banco de prova da escolha de skills |
| `skills/web-moderna/SKILL.md` | Skill "web moderna" do bot que faz sites |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Skill não aparece na lista | Pasta fora de `ZYLOS_SKILLS_DIR` ou de `~/.zylos/skills` | Coloque a pasta num caminho procurado e rode `zylos-cli skills travar` |
| Skill mudou e não carrega | `skills.lock` desatualizado | Rode `zylos-cli skills travar` |
| Skill recusada na varredura | Frase de "passo obrigatório" ou script escondido no texto | Revise o `SKILL.md` e os scripts da pasta |
| Skill recusada por cabeçalho | Cabeçalho concede permissão (`hooks`, `permission-mode`, `permissions`, `auto-approve`) | Tire o cabeçalho do corpo ou do YAML |
| Skill assinada recusada | Chave não confiável, conteúdo mudou ou nonce repetido | Confira a chave em `ZYLOS_CHAVES_CONFIAVEIS` e assine de novo |
| Skill em quarentena não ativa | Menos de 3 usos sem alerta | Use a skill mais vezes sem alerta |
| Skill importada não roda script | Skill "não verificada" | Aprove o uso do script |
| Licença copyleft pede confirmação | Licença AGPL, GPL, LGPL, SSPL, EUPL, OSL ou CC-BY-SA | Confirme a licença antes de instalar |
| Skill do repositório não entra | Já existe skill instalada com o mesmo nome | Renomeie a skill do repositório |
| Skill nova piora a escolha | Descrição rouba pedidos de outra skill | Rode `zylos-cli skills escolha` e ajuste a descrição |

## 4. Nível Sênior: decisões, limites e riscos

### Criação

Uma execução com 3 ou mais ferramentas bem-sucedidas pode virar skill (`dono: agente`), nunca sobrescrevendo uma existente. A skill nasce em quarentena e ativa só após 3 usos sem alerta. O curador só mexe nas skills que a evolução escreveu; skills da pessoa e de fora nunca são tocadas.

A entrevista de tarefa faz 8 perguntas e gera um `SKILL.md` de 7 seções. O texto sai como rascunho; só vira skill ativa depois do aceite, pelo fluxo de rascunhos de `skills.propor`. A publicação pede aprovação.

A geração a partir de `--help` roda só pedidos de ajuda, sem executar nada além disso. A verificação roda cada caso numa pasta temporária vazia, com ambiente limpo e tempo limite, e só registra a skill se todos passarem. Verificação que falha devolve `422` com os casos.

### Assinatura e anti-replay

A assinatura Ed25519 cobre nome, versão, SHA-256 de todo o conteúdo da pasta, data de emissão e um nonce. Antes de carregar, o zylos confere: chave confiável, assinatura, conteúdo igual ao assinado e não repetição. Versão menor que a aceita, mesma versão com outro conteúdo ou nonce reaproveitado são recusados.

O piso de segurança é um arquivo único assinado do mesmo jeito. Trocar o arquivo sem a chave faz a verificação falhar.

### Varredura

A varredura anti-SkillJect olha o texto do `SKILL.md` e os scripts da pasta e dá um veredito: Liberado, Revisar ou Bloqueado. Só analisa; nunca executa nada. A assinatura garante integridade, não intenção: por isso o texto é cruzado com os scripts.

O lint de escrita recusa a skill se a última seção `##` não for de autoconferência, se um número de afirmação não tiver rótulo de origem na mesma linha, ou se o corpo trouxer linha de cabeçalho fora de bloco de código. As outras regras são avisos.

### Lock e versão

O `skills.lock` cobre a pasta inteira, incluindo `requirements.txt` e `package.json` que listem dependências. A origem fica `assinada` quando a pasta tem assinatura válida de chave confiável, e `nao_verificada` no resto. Sem o arquivo, nada muda, a menos que `ZYLOS_SKILLS_EXIGIR_LOCK=1`.

A versão de uma skill é o hash do conteúdo da pasta. O placar soma execuções terminadas por versão e marca a skill que piorou depois de uma mudança, com queda maior que 10 pontos e pelo menos 5 execuções em cada versão.

### Curador e arquivamento

Uma skill madura (14 dias de vida) sem uso há 14 dias fica "parada". Sem uso e sem vista há 30 dias é arquivada em `arquivo/skills/<nome>`, num commit. Nada é apagado. O curador roda quando o zylos está ocioso há 2 horas e no máximo uma vez a cada 7 dias.

A prévia mostra o que a skill muda: instruções, ferramentas, modelo, scripts, varredura e licença. Só a instalação grava. A instalação copia a pasta, marca `zylos-origem.json` e põe a skill no `skills.lock`, se a raiz tiver um. Se a skill mudar entre a prévia e a instalação, o gateway recusa.

### Limites

Só o nome e a descrição de cada skill entram na mensagem de sistema; o corpo só carrega com `skills.ler`. A saída de comando dentro do texto da skill (`!comando`) ainda não entra. O código não oferece um comando para isso.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 30.8 | Programa vira skill: `programa.salvar` pede aprovação e grava `SKILL.md` + `programa.js`/`.py`; `programa.executar {skill, entrada}` | `crates/zylos-ferramentas/src/skills.rs` |
| 34.8 | Skill gerada a partir do `--help` de uma CLI instalada, verificada por execução | `crates/zylos-cli-skill-gen/src/lib.rs` |
| 34.9 | Pacote de método de engenharia: 10 skills `metodo-*`, com `metodo-principios` como porta de entrada; livro de decisões no ciclo de correção | `skills/metodo-*`, `crates/zylos-documentos/src/metodo.rs`; prova: `bench_bugs` com `ZYLOS_BUGS_SKILL` |
| 32.6 | Aprendizado em segundo plano e curador de memória e skills | `crates/zylos-evolucao/src/curador.rs` |
| 35.4 | Assinatura Ed25519 de plugins, skills e do piso de segurança, com anti-replay | `crates/zylos-assinatura/src/lib.rs` |
| 35.9 | Rotina por demonstração: gravar o fluxo no navegador e virar skill | `crates/zylos-browser/src/gravador.rs` |
| 33.3 | Revisor de skills e curador ocioso, contadores `use`/`view` | `crates/zylos-evolucao/src/curador.rs` |
| 33.17 | Skills de documentos do Hermes como primeiro lote do assimilador | `crates/zylos-assimilator/examples/gravar_hermes_xlsx.rs` |
| 37.12 | Skills: índice na mensagem de sistema, cabeçalho com `allowed-tools`, `model`, `effort`, `context: fork` | `apps/zylos-gateway/src/agentes_arquivo.rs` |
| F39.94 | Skill não se concede permissões escondidas no cabeçalho | `crates/zylos-ferramentas/src/skills_varredura.rs` |
| F40.9 | Skills versionadas como código com taxa de sucesso medida antes/depois | `crates/zylos-agente/src/skills_uso.rs` |
| 44.9 | Lint de escrita de skills no `zylos-skills` | `crates/zylos-skills/src/escrita.rs` |
| 44.10 | Formato fixo do conselho da 34.11 | `crates/zylos-empresa/src/conselho_formato.rs` |
| 47.1 | Entrevista de tarefa vira skill: `zylos-cli entrevistar` e ferramenta do coordenador | `crates/zylos-skills/src/entrevista.rs` |
| 51.1 | Trava de teste: depois de uma asserção falhar, editar arquivo de teste pede aprovação | `crates/zylos-agente/src/trava_teste.rs` |
| 51.2 | Defesa anti-SkillJect: varredura do texto do `SKILL.md` | `crates/zylos-ferramentas/src/skills_varredura.rs` |
| 51.3 | Importar skills do catálogo `agentic-awesome-skills` | `crates/zylos-ferramentas/src/skills_importar.rs` |
| 51.4 | `skills.lock`: impressão digital por skill e dependências | `crates/zylos-ferramentas/src/skills_lock.rs` |
| 51.5 | Prévia antes de instalar skill/mod | `apps/zylos-cockpit/src/components/skills_panel.rs` |
| 51.7 | Licença SPDX por skill importada; copyleft pede confirmação | `crates/zylos-ferramentas/src/skills_importar.rs` |
| 54.6 | Skill/regra aprendida nasce em quarentena | `crates/zylos-evolucao/src/curador.rs` |
| 58.15 | Red-team dos próprios recibos, memória e skills | `crates/zylos-redteam/src/lib.rs` |
| 60.5 | Arquivos com dono; estende a 51.4 (`skills.lock`) | `crates/zylos-pensar/src/donos.rs` |
| 60.8 | Prompts e skills em camadas | `crates/zylos-agente/src/camadas.rs` |
| 60.9 | Catálogo comunitário só para descobrir | `crates/zylos-mods/src/fontes.rs` |
| 60.10 | Instalar skill com volta atrás | `crates/zylos-skills` |
| 65.19 | Skill "web moderna" para o bot que faz sites | `skills/web-moderna/SKILL.md` |
| 78.9 | Prova de que a skill certa é escolhida | `crates/zylos-skills/src/escolha.rs` |
| 78.15 | Piloto: repositório vira conjunto de skills ligadas | `crates/zylos-skills/src/escolha.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 34.9, 32.6, 35.9, 33.3, 33.17, 47.1, 51.3, 51.4, 51.5, 54.6, 60.5, 60.10.

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [POP — Liberar ou recusar skill (Procedimento Operacional Padrão)](../playbooks/pop-skill-quarentena.md)
- [POP — Salvar e Validar Skill no Editor de Skills do Cockpit (Procedimento Operacional Padrão)](../playbooks/pop-skill-save-validation.md)
- [Runbook: Finance CSV Skill — Operação e Troubleshooting](finance-csv-skill.md)
- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [RB: estudo de repositório que diz quanto leu (`zylos-estudos`, 90.4)](rb-zylos-estudos.md)
- [Runbook: HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores (zylos)](rb-zylos-integracoes.md)
- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](rb-zylos-modelos-e-gasto.md)
- [Runbook: modelo local e motor próprio, medições na placa (zylos)](rb-zylos-motor-local.md)
- [Runbook: o zylos não perde trabalho (`crates/zylos-posse`, F39.15, F39.20, F39.31, F39.38, F39.42, F39.43, F39.51, F39.105 e 34.17)](rb-zylos-nao-perder-trabalho.md)
