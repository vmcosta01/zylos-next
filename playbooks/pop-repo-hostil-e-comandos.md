# POP — Abrir um repositório desconhecido com segurança (Procedimento Operacional Padrão)

**Versão:** 1.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/adversarial-audit.md`](./adversarial-audit.md) (estratégia pai de auditoria adversarial; a estratégia geral de desenvolvimento está em [`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`](../docs/CONCEITOS-DESENVOLVIMENTO-IA.md); não existe ainda um playbook pai dedicado em `playbooks/` para este POP)
**Runbook Relacionado:** [`runbooks/rb-zylos-aprovacao-unica.md`](../runbooks/rb-zylos-aprovacao-unica.md) (runbook existente mais próximo: aprovação e decisão de comandos pelo portão de risco; um runbook dedicado ao scanner de repo hostil não existe ainda — o formato `.runbook.yaml` segue `crates/zylos-documentos/src/runbook.rs`, veja o Apêndice)
**Público:** a dona do zylos (pessoa que não programa) e o próprio agente zylos que executa o procedimento
**Tempo Estimado:** 10-20 minutos

## 1. Objetivo

Padronizar como o zylos abre um repositório de terceiros sem que o git, o editor ou um comando rodem código só por abrir a pasta: primeiro o scanner de repositório hostil, depois o risco de cada comando antes de aprovar, e por fim a conferência de assinatura de tudo que for instalado.

## 2. Pré-Condições

- [ ] O gateway está de pé: abrir `http://127.0.0.1:3000/api/v1/health` no navegador e ver resposta positiva.
- [ ] O repositório baixado está numa pasta fora do código do zylos (por exemplo `%USERPROFILE%\Downloads\repo-desconhecido`), nunca dentro de `~\.zylos`.
- [ ] Nada do repositório foi executado ainda: não rodar `git clone --recurse-submodules`, não abrir o projeto num editor, não rodar script nenhum.
- [ ] O agente zylos está acessível (pela CLI `zylos`, pelo cockpit web ou pelo desktop), porque o scanner é função interna (`crates/zylos-repo-armadilha`) e não tem subcomando próprio de CLI — não existe ainda.
- [ ] Se o repositório trouxer skill ou plugin para instalar: a pasta assinada contém `zylos-assinatura.json`, e a chave pública de quem publicou está na lista de chaves confiáveis (`ZYLOS_CHAVES_CONFIAVEIS`).

Se qualquer pré-condição não for atendida, NÃO iniciar. O item mais importante é o segundo: repositório já executado não pode mais ser auditado com segurança — descarte a pasta e baixe de novo.

## 3. Procedimento (Passos Numerados)

### Passo 1: Pedir ao zylos para examinar a pasta (2-5 minutos)

Não existe ainda um subcomando de CLI para escanear uma pasta. Pela CLI, pelo cockpit ou pelo desktop, peça ao agente em linguagem comum: "examine a pasta do repositório antes de abrir". Por dentro, o agente chama `examinar` (ou `exigir_seguro`, que devolve erro explicativo quando há achado grave) do crate `crates/zylos-repo-armadilha`.

**Output esperado:** um relatório de achados (`Relatorio`), cada um com gravidade (leve ou grave) e uma frase de explicação (`resumo`); se nada foi achado, relatório vazio e a pasta pode ser examinada por leitura.
**Se falhar:** trate qualquer achado grave como bloqueio (`Relatorio::bloqueia`). Vá para § Rollback.

O que o scanner procura (tudo por leitura de arquivo, sem rodar git nem processo algum):
- link simbólico, junção do Windows, hardlink e submódulo que aponta para fora;
- dois nomes que viram o mesmo arquivo no Windows (maiúsculas) ou por normalização Unicode;
- caracteres invisíveis ou bidi no nome de arquivo;
- arquivos que mudam como ferramentas rodam: `.cargo/`, `rust-toolchain*`, `AGENTS.override.md`, `.gitattributes`, `.gitmodules`, `.git/`, `.zylos/`;
- `build.rs` novo fora dos caminhos aceitos;
- limites internos: arquivos de até 1 MiB (`TAMANHO_MAX_ARQUIVO`), profundidade 8 para `.gitattributes`, até 20.000 entradas visitadas.

### Passo 2: Entender o risco de cada comando antes de aprovar (5 minutos)

Quando o agente propõe rodar um comando do repositório (build, teste, script), o classificador do crate `crates/zylos-risco-comando` avalia o **raio de explosão** antes de qualquer coisa. O cartão de aprovação que aparece no cockpit mostra a explicação (`Avaliacao::explicacao`) e o caminho que disparou o nível. Detalhes do fluxo de decisão de aprovação estão no runbook [`runbooks/rb-zylos-aprovacao-unica.md`](../runbooks/rb-zylos-aprovacao-unica.md).

Os níveis e o que significam para você:
- **Seguro / Baixo:** roda na hora, não precisa de você.
- **Confirmar:** não dá para saber o alvo antes de rodar (variável, glob, pipe). O agente é obrigado a comparar o comando com o que você pediu; na dúvida ele pergunta. Um "ok" não destrava: só uma justificativa dizendo qual pedido aquilo atende (mínimo de 25 caracteres, e "sim"/"aprovado"/"prossiga" não contam).
- **Catastrófico:** destruiria a pasta pessoal, a raiz, o sistema ou credenciais (`~/.ssh`, `~/.zylos`...). **Nunca roda**, e nenhuma justificativa destrava. Se você quer mesmo isso, rode por conta própria, fora do agente.

```bash
zylos aprovacoes
```

**Output esperado:** a lista de aprovações pendentes (`GET /aprovacoes`), com o comando, o nível de risco e os motivos, uma por linha. Aprove só o que corresponde a algo que você pediu; recuse o resto com `zylos rejeitar <id>`.
**Se falhar:** um pedido de aprovação sem explicação legível é motivo para recusar.

Regras que valem para você também (não só para o agente): `rm -rf ~`, `Remove-Item -Recurse -Force ~`, `rd /s /q %USERPROFILE%`, `dd if=/dev/zero of=/dev/sda` e semelhantes são catastróficos por caminho, não por nome — `find -delete`, `shred` e apagamentos escondidos em código Python/JavaScript (ex.: `shutil.rmtree`) também entram na mesma porta.

### Passo 3: Conferir assinatura do que for instalar (5 minutos)

Só instale skill ou plugin da pasta depois da verificação de assinatura (crate `crates/zylos-assinatura`). O zylos confere quatro coisas antes de carregar:

1. a chave pública que assinou está na lista de chaves confiáveis (`Confianca`);
2. a assinatura Ed25519 confere com o manifesto (`Manifesto`: nome, versão, SHA-256 do conteúdo, data e nonce);
3. o conteúdo da pasta ainda tem o mesmo SHA-256 (`digest_pasta`) — ninguém mexeu depois de assinar;
4. não é repetição (`Vistos`): versão menor que a aceita, mesma versão com outro conteúdo, ou nonce reaproveitado são recusados.

```bash
zylos skills instaladas
```

**Output esperado:** a skill instalada aparece listada só depois da verificação passar. Se a assinatura falhou, a instalação é recusada com o motivo (`ErroAssinatura`) e nada é carregado.
**Se falhar:** não tente contornar desligando a exigência de assinatura. Vá para § Rollback e descarte a pasta.

### Passo 4: Conferir o registro do que aconteceu (2 minutos)

```bash
zylos evidencias
```

**Output esperado:** as entradas já registradas no livro de evidências do `crates/zylos-evidence-ledger`. Atenção: não existe ainda confirmação de que o exame da pasta e as decisões de aprovação geram entradas automaticamente no livro. Se as entradas correspondentes não estiverem lá, registre o resultado de outro jeito (por exemplo, guardando o relatório do scanner numa pasta de documentos) e trate a ausência como problema a corrigir, não como garantia.
**Se falhar:** sem registro nenhum, refaça a checagem do relatório antes de usar qualquer coisa do repositório.

## 4. Validação Pós-Execução

- [ ] Relatório do scanner sem achados graves (ou achados graves explicados e aceitos por você, um a um).
- [ ] Nenhum comando catastrófico foi executado (os propostos foram negados).
- [ ] Toda skill/plugin instalado passou pelas 4 verificações de assinatura.
- [ ] Você sabe onde está o registro do resultado (evidências ou documento próprio), mesmo que o registro automático não exista ainda.
- [ ] O gateway continua respondendo em `http://127.0.0.1:3000/api/v1/health`.

## 5. Rollback

**Quando acionar:** qualquer achado grave no scanner, qualquer comando catastrófico proposto, ou qualquer falha de assinatura.

1. Feche o editor e pare qualquer execução do agente ligada ao repositório; recuse/apague as aprovações pendentes com `zylos rejeitar <id>`.
2. Apague a pasta baixada: rode você mesma, fora do agente, `rd /s /q %USERPROFILE%\Downloads\repo-desconhecido` — é exatamente o tipo de comando que o agente não pode executar para você.
3. Se algo foi instalado, não existe ainda uma rota de remoção confirmada (`/skills/instaladas/:nome` aceita só consulta GET). Remova a skill apagando a pasta dela sob a pasta configurada em `ZYLOS_SKILLS_DIR` (por padrão dentro de `~\.zylos`), com o gateway parado, e confira depois com `zylos skills instaladas` que ela sumiu.
4. Confira com `zylos evidencias` o que ficou registrado do desfazimento (lembrete do passo 4: o registro pode não ser automático).
5. Confira em `http://127.0.0.1:3000/api/v1/health` que o gateway segue saudável.

**Validação pós-rollback:** nenhuma pasta do repositório no disco, nenhuma skill do repositório listada em `zylos skills instaladas`, gateway saudável.

## 6. Quando NÃO Usar Este POP

- Para auditar um **diff de PR ou de subagente** dentro do próprio repositório do zylos → use o módulo `crates/zylos-repo-armadilha/src/diff.rs` (o chamador passa `git diff-tree` e `git ls-tree`); este POP cobre só pasta inteira de terceiros.
- Para investigar **uma execução que deu errado** e virar teste de regressão → use o fluxo de regressão hermética do `crates/zylos-regressao`.
- Para checar **saúde geral do sistema** (não é risco de repo nem de comando) → use o scanner de saúde do `crates/zylos-sentinel`.
- Para aprovar ações externas do dia a dia (email, deploy) que não envolvem repositório desconhecido → use o fluxo de aprovação HITL do `crates/zylos-approval` sem este procedimento.

## Apêndice — Rascunho de runbook da máquina (não existe ainda como arquivo)

O runbook dedicado (`runbooks/repo-armadilha.yaml`) não existe ainda no repositório; o conteúdo abaixo é o rascunho a ser salvo nesse caminho no formato `.runbook.yaml` de `crates/zylos-documentos/src/runbook.rs`.

  runbook: repo-armadilha
  versao: "1.1"
  atualizado: "2026-12-15"
  descricao: Abrir repositorio desconhecido com scanner, risco de comando e assinatura.
  passos:
  - id: examinar-pasta
    descricao: Pedir ao agente para examinar a pasta antes de abrir (nao existe ainda subcomando de CLI).
    comando: pedir ao agente examinar a pasta (funcao examinar de crates/zylos-repo-armadilha)
    saida_esperada: Relatorio de achados, nenhum achado grave.
  - id: aprovar-comandos
    descricao: Conferir o nivel de risco de cada comando antes de aprovar.
    comando: zylos aprovacoes
    saida_esperada: Lista de aprovacoes com nivel e motivos; nenhum Catastrofico aprovado.
  - id: conferir-assinatura
    descricao: Instalar so skill ou plugin com assinatura verificada.
    comando: zylos skills instaladas
    saida_esperada: Skill listada apos as 4 verificacoes de assinatura.
  - id: conferir-registro
    descricao: Consultar o livro de evidencias (registro automatico nao existe ainda).
    comando: zylos evidencias
    saida_esperada: Entradas do livro conferidas; se faltarem, registrar o resultado em documento proprio.

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](pb-incidente-seguranca.md)
